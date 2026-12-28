import java.io.*;
import java.lang.classfile.*;
import java.lang.classfile.instruction.InvokeInstruction;
import java.lang.constant.*;
import java.lang.invoke.*;
import java.lang.reflect.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;

import compiler.Arg;
import game.Game;
import game.functions.booleans.BooleanConstant;
import game.functions.dim.DimConstant;
import game.functions.floats.FloatConstant;
import game.functions.ints.IntConstant;
import grammar.Grammar;
import main.grammar.Call;
import main.grammar.Report;
import main.grammar.Token;

/**
 * Records how Java resolved each game's text into constructor calls, one line per tree.
 * Usage: CallTrees all lud-dir out-dir shard shards
 *        CallTrees one lud-dir game-name choice-label file
 *
 * Text of a call:
 *   class     (fqcn arg...)         each arg is [label:]text
 *   null      -
 *   array     {element element}
 *   enum      fqcn.CONSTANT
 *   string    a JSON string
 *   number    fqcn-or-primitive=value, booleans too
 *   AI data   ai
 *
 * Columns of calls-shard.tsv: game, choice, game tree hash, metadata tree hash, game tree bytes,
 * metadata tree bytes, expanded text hash, expanded metadata hash. A missing text is "-".
 * A failed compile has "FAIL" and the error after the choice.
 *
 * Constructors are tried in the order of the source (see pinOrder). When several of a class work, the
 * tree holds the first, but Java builds the object with the last. In an array, each one that works adds
 * an element, so (union {(sites Top) (sites {})}) has more elements in the tree than in the text.
 */
public class CallTrees
{
	private static final Map<Class<?>, List<String>> DECLARED = new HashMap<>();
	private static final Map<Class<?>, Constructor<?>[]> CONSTRUCTORS = new HashMap<>();
	private static final Map<Class<?>, Method[]> METHODS = new HashMap<>();

	/**
	 * Reflection lists constructors in an order that changes from run to run, and the compiler tries them in
	 * that order. This loads a copy of the compiler's ArgClass that calls the two methods below instead of
	 * reflection. It must run before anything else uses the compiler, or Java throws a LinkageError.
	 */
	static void pinOrder() throws Exception
	{
		final ClassFile file = ClassFile.of();
		final byte[] original;
		try (InputStream in = Arg.class.getResourceAsStream("ArgClass.class")) { original = in.readAllBytes(); }
		final Set<String> pinned = new HashSet<>();
		final byte[] changed = file.transformClass(file.parse(original), ClassTransform.transformingMethodBodies((code, e) ->
		{
			if (e instanceof InvokeInstruction i && i.owner().asInternalName().equals("java/lang/Class")
				&& i.name().stringValue().startsWith("getDeclared"))
			{
				pinned.add(i.name().stringValue());
				code.invokestatic(ClassDesc.of("CallTrees"), i.name().stringValue(),
					MethodTypeDesc.of(i.typeSymbol().returnType(), ConstantDescs.CD_Class));
			}
			else code.with(e);
		}));
		if (!pinned.equals(Set.of("getDeclaredConstructors", "getDeclaredMethods"))) throw new IllegalStateException("Pinned " + pinned);
		MethodHandles.privateLookupIn(Arg.class, MethodHandles.lookup()).defineClass(changed);
	}

	/** Called by the changed ArgClass. */
	public static Constructor<?>[] getDeclaredConstructors(final Class<?> c)
	{
		return CONSTRUCTORS.computeIfAbsent(c, k -> declaredOrder(k, k.getDeclaredConstructors()));
	}

	/** Called by the changed ArgClass. */
	public static Method[] getDeclaredMethods(final Class<?> c)
	{
		return METHODS.computeIfAbsent(c, k -> declaredOrder(k, k.getDeclaredMethods()));
	}

	/** Sorts constructors or methods into the order of the class file, which is the order of the source. */
	static <E extends Executable> E[] declaredOrder(final Class<?> c, final E[] executables)
	{
		final List<String> declared = DECLARED.computeIfAbsent(c, CallTrees::declared);
		Arrays.sort(executables, Comparator.comparingInt(e ->
		{
			final boolean method = e instanceof Method;
			final int at = declared.indexOf((method ? e.getName() : "<init>") + MethodType.methodType(
				method ? ((Method) e).getReturnType() : void.class, e.getParameterTypes()).descriptorString());
			if (at < 0) throw new IllegalStateException("Not in the class file: " + e);
			return at;
		}));
		return executables;
	}

	/** The name and descriptor of every method in the class file. */
	static List<String> declared(final Class<?> c)
	{
		try (InputStream in = c.getClassLoader().getResourceAsStream(c.getName().replace('.', '/') + ".class"))
		{
			return ClassFile.of().parse(in.readAllBytes()).methods().stream()
				.map(m -> m.methodName().stringValue() + m.methodType().stringValue()).toList();
		}
		catch (final IOException e) { throw new UncheckedIOException(e); }
	}

	/** The game tree, metadata tree, expanded text and expanded metadata of one compiled choice. */
	record Trees(String game, String metadata, String expanded, String expandedMetadata) {}

	static Trees trees(final Game g) throws Exception
	{
		final String md = g.description().metadata();
		final Call game = Objects.requireNonNull(g.description().callTree(), "No call tree");
		return new Trees(line(game), line(metadataTree(md)), g.description().expanded(),
			md == null || md.isEmpty() ? "-" : md);
	}

	/** Compiles the metadata text as Compiler.compileTask does, keeping the call tree. Null if there is none. */
	static Call metadataTree(final String text) throws Exception
	{
		if (text == null || text.isEmpty()) return null;
		final Report report = new Report();
		final Token token = new Token(text, report);
		if (token.type() == null) return null;
		final Arg root = Arg.createFromToken(Grammar.grammar(), token);
		if (!root.matchSymbols(Grammar.grammar(), report)) throw new IllegalStateException("Unmatched metadata symbols");
		final Call dummy = new Call(Call.CallType.Null);
		if (root.compile(Class.forName("metadata.Metadata"), -1, report, dummy, new HashMap<>()) == null)
			throw new IllegalStateException("Metadata did not compile");
		return dummy.args().get(0);
	}

	static String line(final Call call)
	{
		if (call == null) return "-";
		final StringBuilder sb = new StringBuilder();
		write(call, sb);
		return sb.toString();
	}

	static void write(final Call c, final StringBuilder sb)
	{
		switch (c.type())
		{
		case Null -> sb.append('-');
		case Array ->
		{
			sb.append('{');
			for (int i = 0; i < c.args().size(); ++i)
			{
				if (i > 0) sb.append(' ');
				labelled(c.args().get(i), sb);
			}
			sb.append('}');
		}
		case Class ->
		{
			if (c.cls().getName().equals("metadata.ai.Ai")) { sb.append("ai"); return; }
			sb.append('(').append(c.cls().getName());
			for (final Call a : c.args())
			{
				sb.append(' ');
				labelled(a, sb);
			}
			sb.append(')');
		}
		case Terminal -> terminal(c, sb);
		}
	}

	static void labelled(final Call c, final StringBuilder sb)
	{
		if (c.label() != null) sb.append(c.label()).append(':');
		write(c, sb);
	}

	static void terminal(final Call c, final StringBuilder sb)
	{
		final Object o = c.object();
		if (o instanceof Enum<?> e) sb.append(e.getDeclaringClass().getName()).append('.').append(e.name());
		else if (o instanceof String s) quote(s, sb);
		else
		{
			final Object value;
			if (o instanceof IntConstant i) value = i.eval(null);
			else if (o instanceof DimConstant d) value = d.eval();
			else if (o instanceof BooleanConstant b) value = b.eval(null);
			else if (o instanceof FloatConstant f) value = f.eval(null);
			else if (o instanceof Integer || o instanceof Float || o instanceof Boolean) value = o;
			else throw new IllegalStateException("Unknown terminal " + o.getClass().getName());
			sb.append(c.cls().getName()).append('=').append(value);
		}
	}

	static void quote(final String s, final StringBuilder sb)
	{
		sb.append('"');
		for (final char ch : s.toCharArray())
		{
			if (ch == '"' || ch == '\\') sb.append('\\').append(ch);
			else if (ch == '\n') sb.append("\\n");
			else if (ch == '\r') sb.append("\\r");
			else if (ch == '\t') sb.append("\\t");
			else if (ch < 0x20) sb.append(String.format("\\u%04x", (int) ch));
			else sb.append(ch);
		}
		sb.append('"');
	}

	static int bytes(final String s)
	{
		return s.getBytes(StandardCharsets.UTF_8).length;
	}

	/** FNV-1a, 64 bit, of the UTF-8 bytes. */
	static String hash(final String s)
	{
		long h = 0xcbf29ce484222325L;
		for (final byte b : s.getBytes(StandardCharsets.UTF_8))
			h = (h ^ (b & 0xff)) * 0x100000001b3L;
		return String.format("%016x", h);
	}

	static void save(final Path file, final String content) throws IOException
	{
		Files.createDirectories(file.toAbsolutePath().getParent());
		Files.writeString(file, content);
	}

	static void all(final Path lud, final Path out, final int shard, final int shards) throws Exception
	{
		final List<String> names = Games.names(lud);
		Files.createDirectories(out);
		try (PrintStream tsv = new PrintStream(out.resolve("calls-" + shard + ".tsv").toFile(), "UTF-8"))
		{
			for (int i = shard; i < names.size(); i += shards)
			{
				final String name = names.get(i);
				final List<Games.Choice> choices = new ArrayList<>(List.of(Games.DEFAULT));
				for (int c = 0; c < choices.size(); ++c)
				{
					final Games.Choice choice = choices.get(c);
					try
					{
						final Game game = Games.compile(Games.text(lud, name), choice);
						if (c == 0) choices.addAll(Games.choices(game));
						final Trees t = trees(game);
						if (c == 0)
						{
							save(out.resolve("calls/" + name + ".txt"), t.game + "\n" + t.metadata + "\n");
							save(out.resolve("expanded/" + name + ".txt"), t.expanded + "\n=====\n" + t.expandedMetadata + "\n");
						}
						tsv.println(String.join("\t", name, choice.label(), hash(t.game), hash(t.metadata),
							"" + bytes(t.game), "" + bytes(t.metadata), hash(t.expanded), hash(t.expandedMetadata)));
					}
					catch (final Throwable e)
					{
						e.printStackTrace();
						tsv.println(String.join("\t", name, choice.label(), "FAIL", e.getClass().getSimpleName()));
					}
					if (tsv.checkError()) throw new IOException("Cannot write the results");
				}
			}
		}
	}

	public static void main(final String[] a) throws Exception
	{
		System.setOut(new PrintStream(OutputStream.nullOutputStream()));
		pinOrder();
		final Path lud = Paths.get(a[1]);
		if (a[0].equals("all")) all(lud, Paths.get(a[2]), Integer.parseInt(a[3]), Integer.parseInt(a[4]));
		else if (a[0].equals("one"))
		{
			final Trees t = trees(Games.compile(Games.text(lud, a[2]), Games.choice(lud, a[2], a[3])));
			save(Paths.get(a[4]), t.game + "\n" + t.metadata + "\n");
		}
		else throw new IllegalArgumentException("Mode must be all or one");
		System.exit(0);
	}
}
