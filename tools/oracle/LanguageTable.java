import java.io.*;
import java.lang.classfile.ClassFile;
import java.lang.classfile.MethodModel;
import java.lang.invoke.MethodType;
import java.lang.reflect.Modifier;
import java.lang.reflect.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import java.util.stream.*;

import javax.lang.model.element.*;
import javax.lang.model.type.*;
import javax.tools.*;

import com.sun.source.tree.*;
import com.sun.source.util.*;

import annotations.*;
import annotations.Name;
import compiler.ArgClass;
import compiler.ArgTerminal;
import grammar.Grammar;
import main.StringRoutines;
import main.grammar.Instance;
import main.grammar.Report;
import main.grammar.Symbol;

/**
 * Writes the table that matches game text to constructors the way Java does.
 * Usage: LanguageTable out.txt
 */
public class LanguageTable
{
	static final String HEADER = """
		# The Ludii language as the Java compiler sees it. Written by tools/oracle/LanguageTable.java, do not edit.
		# Upstream commit %s. Tab separated. Class names are Java binary names (Outer$Inner).
		#
		# constant  Name  value            application constant
		# symbol    Name  class,class,...  candidates for "(name ...)", in the order tried. The first that works is used.
		# terminal  Name  Enum.CONSTANT,.. enum values for the bare word "name", in the order tried
		#     Repeated entries in these lists are removed: trying one twice changes nothing.
		# tostring  Enum.CONSTANT  text    enum constants whose toString() differs from their name
		# class     class  flags  supertypes
		#     flags: hidden, abstract, enum, or "-". Hidden classes are never built from "(name ...)".
		#     supertypes: every parameter or root type in this file that the class can fill, itself included.
		# exec      construct|new  hidden|-  name;type;flags|...   (or "-" for no parameters)
		#     Follows its class line: construct lines, then new lines. Hidden ones are never tried. Within each kind
		#     the order is the source's. Java's own order among overloads changes from run to run.
		#     Java tries every line of a kind and keeps the LAST object built, but a line without parameters that
		#     works ends the search. It tries the new lines only if no construct line worked.
		#     flags: n @Name, o @Opt, a @Or, b @Or2, d @And. A parameter may be left out if it has o, a or b.
		#     Names have a lower case initial, as authors write them before an n parameter ("If" in Java is "if:").
		#     Two parameters of an exec can share a name. They exclude each other.
		# check     kind  detail           follows its exec, which builds nothing if violated
		#     exactly-one, at-most-one, at-least-one: detail lists parameters; counts those given.
		#     never: Java can never call it (detail: abstract or inaccessible).
		#     other: a throw in the source (path under Core/src, line) that may apply; it has to be read.
		#     Exceptions other than explicit throws, such as a null dereference, are not listed. Those found are in
		#     docs/java/02-grammar-matching.md, sections 8.5 and 8.6.
		#
		# Names: look up "Name", the written word with an upper case initial.
		# Bare words: a quoted string is a java.lang.String. Application constants (exact case) and integers give
		# IntConstant, DimConstant, Integer, int in that order. true and false (any case) give BooleanConstant,
		# Boolean, boolean. Whatever Float.parseFloat reads, so integers and "Infinity" too, gives FloatConstant,
		# Float, float, after any others. Anything else uses "terminal". So "Off" is -1, but "off" is not an
		# application constant and uses the terminal line for Off.
		# Root types: game.Game for a game or match, metadata.Metadata for its metadata.
		# Left out: classes and enums of metadata.ai other than metadata.ai.Ai (only their class lines remain,
		# where used as a type, so the contents of "(ai ...)" cannot be matched), and enum constructors.
		# java.lang candidates have no exec lines.
		""";

	static boolean inLanguage(final Class<?> c)
	{
		return c.getName().startsWith("game.") || c.getName().startsWith("metadata.");
	}

	static boolean leftOut(final Class<?> c)
	{
		return c.getName().startsWith("metadata.ai.") && !c.getName().equals("metadata.ai.Ai");
	}

	/** The word that is looked up as this name. A lower case initial keeps "Off" and "End" from being constants. */
	static String word(final String name)
	{
		return Character.toLowerCase(name.charAt(0)) + name.substring(1);
	}

	static Class<?> element(Class<?> c)
	{
		while (c.isArray()) c = c.getComponentType();
		return c;
	}

	static String typeName(final Class<?> c)
	{
		return c.isArray() ? typeName(c.getComponentType()) + "[]" : c.getName();
	}

	/**
	 * Static construct() methods, then constructors, as ArgClass.compile lists them. Java's reflection returns
	 * overloads in an order that changes between runs, so each group is put in declaration order.
	 */
	static List<Executable> executables(final Class<?> c)
	{
		final List<Executable> out = new ArrayList<>();
		if (!inLanguage(c) || leftOut(c)) return out;
		final List<String> declared = new ArrayList<>();
		try (InputStream in = c.getClassLoader().getResourceAsStream(c.getName().replace('.', '/') + ".class"))
		{
			for (final MethodModel m : ClassFile.of().parse(in.readAllBytes()).methods())
				declared.add(m.methodName().stringValue() + m.methodType().stringValue());
		}
		catch (final IOException e) { throw new UncheckedIOException(e); }
		final Comparator<Executable> order = Comparator.comparingInt(e -> {
			final boolean method = e instanceof Method;
			final int at = declared.indexOf((method ? e.getName() : "<init>") + MethodType.methodType(
				method ? ((Method) e).getReturnType() : void.class, e.getParameterTypes()).descriptorString());
			if (at < 0) throw new IllegalStateException("Not in the class file: " + e);
			return at;
		});
		Arrays.stream(c.getDeclaredMethods())
			.filter(m -> m.getName().equals("construct") && Modifier.isStatic(m.getModifiers())).sorted(order).forEach(out::add);
		if (!c.isEnum()) Arrays.stream(c.getDeclaredConstructors()).sorted(order).forEach(out::add);
		return out;
	}

	static String param(final Parameter p)
	{
		final Executable e = p.getDeclaringExecutable();
		// Java aborts the whole compile when it reaches a List, so none may be reachable.
		if (p.getType() == List.class && !e.isAnnotationPresent(Hide.class) && !e.getDeclaringClass().isAnnotationPresent(Hide.class))
			throw new IllegalStateException("List parameter: " + e);
		if (p.isAnnotationPresent(And2.class)) throw new IllegalStateException("@And2: " + e);
		String f = "";
		if (p.isAnnotationPresent(Name.class)) f += "n";
		if (p.isAnnotationPresent(Opt.class)) f += "o";
		if (p.isAnnotationPresent(Or.class)) f += "a";
		if (p.isAnnotationPresent(Or2.class)) f += "b";
		if (p.isAnnotationPresent(And.class)) f += "d";
		return word(p.getName()) + ";" + typeName(p.getType()) + ";" + (f.isEmpty() ? "-" : f);
	}

	static boolean accessible(final Executable e)
	{
		if (!Modifier.isPublic(e.getModifiers())) return false;
		for (Class<?> c = e.getDeclaringClass(); c != null; c = c.getEnclosingClass())
			if (!Modifier.isPublic(c.getModifiers())) return false;
		return true;
	}

	public static void main(final String[] a) throws Exception
	{
		final Path out = Paths.get(a[0]).toAbsolutePath();
		final Path ludii = Paths.get(System.getenv("LUDII"));
		final Process git = new ProcessBuilder("git", "-C", ludii.toString(), "rev-parse", "HEAD").start();
		final String commit = new String(git.getInputStream().readAllBytes()).trim();
		System.setOut(new PrintStream(OutputStream.nullOutputStream()));

		final Grammar grammar = Grammar.grammar();
		final SortedSet<String> names = new TreeSet<>();
		for (final Symbol s : grammar.symbols())
			for (final String n : new String[] { s.name(), s.token() })
				if (n.equals(StringRoutines.upperCaseInitial(n))) names.add(n);

		// Candidates come in the order of the classes in the jar.
		final List<String> order = grammar.symbols().stream().map(Symbol::cls).filter(LanguageTable::inLanguage)
			.map(Class::getName).filter(n -> !n.contains("$")).distinct().toList();
		if (!order.equals(order.stream().sorted().toList())) throw new IllegalStateException("The jar is not in alphabetical order");

		final List<String> lines = new ArrayList<>();
		for (final String[] c : Grammar.ApplicationConstants) lines.add("constant\t" + c[0] + "\t" + c[3]);

		final Set<Class<?>> classes = new HashSet<>(), types = new HashSet<>();
		types.add(Class.forName("game.Game"));
		types.add(Class.forName("metadata.Metadata"));
		classes.addAll(types);

		// symbol lines
		for (final String n : names)
		{
			if (grammar.symbolListFromClassName(n) == null) continue;
			final ArgClass arg = new ArgClass(word(n), null);
			arg.matchSymbols(grammar, new Report());
			final Set<String> found = new LinkedHashSet<>();
			for (final Instance i : arg.instances())
				if (i.cls() != null && !leftOut(i.cls())) { found.add(i.cls().getName()); classes.add(i.cls()); }
			if (!found.isEmpty()) lines.add("symbol\t" + n + "\t" + String.join(",", found));
		}

		// terminal lines
		final SortedSet<String> renamed = new TreeSet<>();
		for (final String n : names)
		{
			final ArgTerminal arg = new ArgTerminal(word(n), null);
			arg.matchSymbols(grammar, new Report());
			final Set<String> found = new LinkedHashSet<>();
			for (final Instance i : arg.instances())
			{
				if (!(i.object() instanceof Enum<?> e) || leftOut(i.cls())) continue;
				final String id = i.cls().getName() + "." + e.name();
				found.add(id);
				classes.add(i.cls());
				if (!e.toString().equals(e.name())) renamed.add("tostring\t" + id + "\t" + e);
			}
			if (!found.isEmpty()) lines.add("terminal\t" + n + "\t" + String.join(",", found));
		}
		lines.addAll(renamed);

		// Classes that bare words turn into.
		for (final String n : new String[] { "game.functions.ints.IntConstant", "game.functions.dim.DimConstant",
				"game.functions.booleans.BooleanConstant", "game.functions.floats.FloatConstant",
				"java.lang.Integer", "java.lang.Boolean", "java.lang.Float", "java.lang.String" })
			classes.add(Class.forName(n));
		classes.addAll(List.of(int.class, boolean.class, float.class));

		// Follow parameter types until nothing new appears.
		final Deque<Class<?>> todo = new ArrayDeque<>(classes);
		while (!todo.isEmpty())
			for (final Executable e : executables(todo.pop()))
				for (final Class<?> p : e.getParameterTypes())
				{
					types.add(element(p));
					if (classes.add(element(p))) todo.add(element(p));
				}

		final List<Class<?>> sorted = new ArrayList<>(classes);
		sorted.sort(Comparator.comparing(Class::getName));
		final Checks checks = new Checks(ludii.resolve("Core/src"), sorted.stream().filter(c -> inLanguage(c)).toList());

		int execs = 0, others = 0, counts = 0;
		for (final Class<?> c : sorted)
		{
			final List<String> flags = new ArrayList<>();
			if (c.isAnnotationPresent(Hide.class)) flags.add("hidden");
			if (Modifier.isAbstract(c.getModifiers()) && !c.isPrimitive()) flags.add("abstract");
			if (c.isEnum()) flags.add("enum");
			final String supers = Stream.concat(types.stream().filter(t -> t.isAssignableFrom(c)), Stream.of(c))
				.map(Class::getName).distinct().sorted().collect(Collectors.joining(","));
			lines.add("class\t" + c.getName() + "\t" + (flags.isEmpty() ? "-" : String.join(",", flags)) + "\t" + supers);
			for (final Executable e : executables(c))
			{
				++execs;
				final String params = Arrays.stream(e.getParameters()).map(LanguageTable::param).collect(Collectors.joining("|"));
				lines.add("exec\t" + (e instanceof Method ? "construct" : "new") + "\t"
					+ (e.isAnnotationPresent(Hide.class) ? "hidden" : "-") + "\t" + (params.isEmpty() ? "-" : params));
				if (e instanceof Constructor && Modifier.isAbstract(c.getModifiers())) lines.add("check\tnever\tabstract");
				else if (!accessible(e)) lines.add("check\tnever\tinaccessible");
				else
					for (final Checks.Check k : checks.of(e))
					{
						final String detail = k.kind().equals("other") ? k.where()
							: k.args().stream().map(v -> word(e.getParameters()[v.param()].getName())).collect(Collectors.joining(","));
						final String line = "check\t" + k.kind() + "\t" + detail;
						if (lastExecHas(lines, line)) continue;
						lines.add(line);
						if (k.kind().equals("other")) ++others; else ++counts;
					}
			}
		}

		Files.createDirectories(out.getParent());
		Files.writeString(out, HEADER.formatted(commit) + String.join("\n", lines) + "\n", StandardCharsets.UTF_8);
		System.err.println(sorted.size() + " classes, " + execs + " execs, " + counts + " count checks, " + others + " other checks");
		System.exit(0);
	}

	/** Whether the exec being written already has this check line. */
	static boolean lastExecHas(final List<String> lines, final String line)
	{
		for (int i = lines.size() - 1; i >= 0 && lines.get(i).startsWith("check\t"); --i)
			if (lines.get(i).equals(line)) return true;
		return false;
	}

	/** Finds, in the source, the throws that running a constructor or construct() method can reach. */
	static class Checks
	{
		/** What a caller passes: its own parameter, or a value known to be null or not. */
		record Val(int param, Boolean given)
		{
			static final Val NULL = new Val(-1, false), SET = new Val(-1, true), UNKNOWN = new Val(-1, null);
		}

		/** kind is "other" or a count; fixed is the number of arguments already known to be given. */
		record Check(String kind, List<Val> args, String where)
		{
			Check other() { return new Check("other", List.of(), where); }
		}

		private final Path root;
		private final Trees trees;
		private final javax.lang.model.util.Elements elements;
		private final javax.lang.model.util.Types types;
		private final Map<String, ExecutableElement> byKey = new HashMap<>();
		private final Map<ExecutableElement, List<Check>> memo = new HashMap<>();

		Checks(final Path root, final List<Class<?>> classes) throws IOException
		{
			this.root = root;
			final JavaCompiler javac = ToolProvider.getSystemJavaCompiler();
			final StandardJavaFileManager files = javac.getStandardFileManager(null, null, StandardCharsets.UTF_8);
			final List<Path> sources;
			try (Stream<Path> s = Files.walk(root)) { sources = s.filter(p -> p.toString().endsWith(".java")).sorted().toList(); }
			final DiagnosticCollector<JavaFileObject> problems = new DiagnosticCollector<>();
			final JavacTask task = (JavacTask) javac.getTask(null, files, problems,
				List.of("-proc:none", "-parameters", "-classpath", System.getProperty("java.class.path")),
				null, files.getJavaFileObjectsFromPaths(sources));
			trees = Trees.instance(task);
			elements = task.getElements();
			types = task.getTypes();
			task.parse();
			task.analyze();
			for (final Diagnostic<?> d : problems.getDiagnostics())
				if (d.getKind() == Diagnostic.Kind.ERROR) throw new IllegalStateException(d.toString());
			for (final Class<?> c : classes)
			{
				final TypeElement t = elements.getTypeElement(c.getCanonicalName());
				if (t == null) throw new IllegalStateException("No source for " + c);
				for (final Element m : t.getEnclosedElements())
					if (m instanceof ExecutableElement x) byKey.put(key(c.getName(), x), x);
			}
		}

		private String key(final String cls, final ExecutableElement x)
		{
			return cls + "#" + x.getSimpleName() + x.getParameters().stream()
				.map(p -> types.erasure(p.asType()).toString().replaceAll("@\\S+ ", "")).toList();
		}

		List<Check> of(final Executable e)
		{
			final String name = e instanceof Constructor ? "<init>" : e.getName();
			final String k = e.getDeclaringClass().getName() + "#" + name
				+ Arrays.stream(e.getParameterTypes()).map(Class::getCanonicalName).toList();
			final ExecutableElement x = byKey.get(k);
			if (x != null) return analyse(x);
			// Only the compiler's default constructor has no source.
			if (e instanceof Constructor && e.getParameterCount() == 0) return List.of();
			throw new IllegalStateException("No source for " + e);
		}

		private List<Check> analyse(final ExecutableElement x)
		{
			final List<Check> done = memo.get(x);
			if (done != null) return done;
			final TreePath path = trees.getPath(x);
			if (path == null || ((MethodTree) path.getLeaf()).getBody() == null) return List.of();
			memo.put(x, List.of());   // cuts recursion
			final Body body = new Body(x, path);
			body.run();
			memo.put(x, body.found);
			return body.found;
		}

		/** One method body, read statement by statement. */
		private class Body
		{
			final ExecutableElement method;
			final TreePath path;
			final List<Check> found = new ArrayList<>();
			final Map<Element, List<Val>> counters = new HashMap<>();
			final Set<Element> assigned = new HashSet<>();
			boolean mayHaveReturned = false;

			Body(final ExecutableElement method, final TreePath path)
			{
				this.method = method;
				this.path = path;
			}

			Element element(final Tree t)
			{
				return trees.getElement(TreePath.getPath(path, t));
			}

			String where(final Tree t)
			{
				final CompilationUnitTree unit = path.getCompilationUnit();
				final long at = trees.getSourcePositions().getStartPosition(unit, t);
				return root.relativize(Paths.get(unit.getSourceFile().toUri())) + ":" + unit.getLineMap().getLineNumber(at);
			}

			void run()
			{
				final BlockTree block = ((MethodTree) path.getLeaf()).getBody();
				new TreeScanner<Void, Void>()
				{
					@Override public Void visitAssignment(final AssignmentTree t, final Void v)
					{
						assigned.add(element(t.getVariable()));
						return super.visitAssignment(t, v);
					}
				}.scan(block, null);
				for (final StatementTree s : block.getStatements()) statement(s);
			}

			void statement(final StatementTree s)
			{
				// "int n = 0;" starts a counter and "n = 0;" starts it again.
				if (s instanceof VariableTree v && zero(v.getInitializer()))
				{
					counters.put(element(v), new ArrayList<>());
					return;
				}
				if (s instanceof ExpressionStatementTree e && e.getExpression() instanceof AssignmentTree x
					&& zero(x.getExpression()) && counters.containsKey(element(x.getVariable())))
				{
					counters.put(element(x.getVariable()), new ArrayList<>());
					return;
				}
				if (s instanceof IfTree i && i.getElseStatement() == null)
				{
					final Tree then = only(i.getThenStatement());
					if (count(i.getCondition(), then)) return;
					if (then instanceof ThrowTree)
					{
						final Check k = classify(strip(i.getCondition()), where(then));
						found.add(k == null || mayHaveReturned ? new Check("other", List.of(), where(then)) : k);
						return;
					}
				}
				scan(s, mayHaveReturned);
				spoil(s);
				if (returns(s)) mayHaveReturned = true;
			}

			boolean zero(final ExpressionTree e)
			{
				return e instanceof LiteralTree l && Integer.valueOf(0).equals(l.getValue());
			}

			/** A counter changed in any other way cannot be trusted. */
			void spoil(final Tree s)
			{
				new TreeScanner<Void, Void>()
				{
					void changed(final Tree t)
					{
						final List<Val> list = counters.get(element(t));
						if (list != null) list.add(Val.UNKNOWN);
					}
					@Override public Void visitAssignment(final AssignmentTree t, final Void v)
					{
						changed(t.getVariable());
						return super.visitAssignment(t, v);
					}
					@Override public Void visitCompoundAssignment(final CompoundAssignmentTree t, final Void v)
					{
						changed(t.getVariable());
						return super.visitCompoundAssignment(t, v);
					}
					@Override public Void visitUnary(final UnaryTree t, final Void v)
					{
						if (t.getKind().name().endsWith("CREMENT")) changed(t.getExpression());
						return super.visitUnary(t, v);
					}
				}.scan(s, null);
			}

			/** "if (p != null) n++;" adds p to the counter n. */
			boolean count(final ExpressionTree condition, final Tree then)
			{
				if (!(then instanceof ExpressionStatementTree e) || !(e.getExpression() instanceof UnaryTree u)
					|| (u.getKind() != Tree.Kind.POSTFIX_INCREMENT && u.getKind() != Tree.Kind.PREFIX_INCREMENT)) return false;
				final List<Val> list = counters.get(element(u.getExpression()));
				if (list == null) return false;
				final Val v = nullTest(strip(condition), Tree.Kind.NOT_EQUAL_TO);
				list.add(v == null ? Val.UNKNOWN : v);
				return true;
			}

			Tree only(final StatementTree s)
			{
				return s instanceof BlockTree b && b.getStatements().size() == 1 ? b.getStatements().get(0) : s;
			}

			ExpressionTree strip(ExpressionTree e)
			{
				while (e instanceof ParenthesizedTree p) e = p.getExpression();
				return e;
			}

			/** The value tested by "x != null" or "x == null", else null. */
			Val nullTest(final ExpressionTree e, final Tree.Kind kind)
			{
				if (e.getKind() != kind || !(e instanceof BinaryTree b)) return null;
				if (strip(b.getRightOperand()).getKind() != Tree.Kind.NULL_LITERAL) return null;
				final Val v = value(b.getLeftOperand());
				return v.param() >= 0 ? v : null;
			}

			/** "a != null && b != null", or the same with ==. */
			boolean chain(final ExpressionTree e, final Tree.Kind kind, final List<Val> out)
			{
				if (e.getKind() == Tree.Kind.CONDITIONAL_AND && e instanceof BinaryTree b)
					return chain(strip(b.getLeftOperand()), kind, out) && chain(strip(b.getRightOperand()), kind, out);
				final Val v = nullTest(e, kind);
				if (v != null) out.add(v);
				return v != null;
			}

			/** The count rule that a throwing condition enforces, or null. */
			Check classify(final ExpressionTree e, final String where)
			{
				final List<Val> list = new ArrayList<>();
				if (chain(e, Tree.Kind.NOT_EQUAL_TO, list) && list.size() == 2) return new Check("at-most-one", list, where);
				list.clear();
				if (chain(e, Tree.Kind.EQUAL_TO, list)) return new Check("at-least-one", list, where);
				if (!(e instanceof BinaryTree b) || !(strip(b.getRightOperand()) instanceof LiteralTree l)
					|| !(l.getValue() instanceof Integer n)) return null;
				final List<Val> counted = counters.get(element(strip(b.getLeftOperand())));
				if (counted == null || counted.contains(Val.UNKNOWN) || new HashSet<>(counted).size() != counted.size()) return null;
				final String kind = switch (e.getKind())
				{
					case NOT_EQUAL_TO -> n == 1 ? "exactly-one" : null;
					case GREATER_THAN -> n == 1 ? "at-most-one" : null;
					case GREATER_THAN_EQUAL -> n == 2 ? "at-most-one" : null;
					case LESS_THAN -> n == 1 ? "at-least-one" : null;
					case EQUAL_TO -> n == 0 ? "at-least-one" : null;
					default -> null;
				};
				return kind == null ? null : new Check(kind, List.copyOf(counted), where);
			}

			Val value(ExpressionTree e)
			{
				e = strip(e);
				if (e.getKind() == Tree.Kind.NULL_LITERAL) return Val.NULL;
				if (e instanceof LiteralTree || e instanceof NewClassTree || e instanceof NewArrayTree) return Val.SET;
				final TypeMirror type = trees.getTypeMirror(TreePath.getPath(path, e));
				if (type != null && type.getKind().isPrimitive() && !(e instanceof ConditionalExpressionTree)) return Val.SET;
				if (e instanceof ConditionalExpressionTree c)
					return value(c.getTrueExpression()).equals(Val.SET) && value(c.getFalseExpression()).equals(Val.SET)
						? Val.SET : Val.UNKNOWN;
				final Element x = element(e);
				if (x != null && x.getKind() == ElementKind.ENUM_CONSTANT) return Val.SET;
				final int i = x == null ? -1 : method.getParameters().indexOf(x);
				return i >= 0 && !assigned.contains(x) ? new Val(i, null) : Val.UNKNOWN;
			}

			/** Collects throws and calls anywhere inside one statement. */
			void scan(final Tree s, final boolean conditional)
			{
				new TreeScanner<Void, Boolean>()
				{
					@Override public Void visitThrow(final ThrowTree t, final Boolean c)
					{
						found.add(new Check("other", List.of(), where(t)));
						return super.visitThrow(t, c);
					}
					@Override public Void visitNewClass(final NewClassTree t, final Boolean c)
					{
						super.visitNewClass(t, c);
						if (t.getClassBody() == null && element(t) instanceof ExecutableElement x) call(x, t.getArguments(), c);
						return null;
					}
					@Override public Void visitMethodInvocation(final MethodInvocationTree t, final Boolean c)
					{
						super.visitMethodInvocation(t, c);
						if (element(t.getMethodSelect()) instanceof ExecutableElement x && followed(x)) call(x, t.getArguments(), c);
						return null;
					}
					@Override public Void visitIf(final IfTree t, final Boolean c)
					{
						scan(t.getCondition(), c);
						scan(t.getThenStatement(), true);
						return scan(t.getElseStatement(), true);
					}
					@Override public Void visitConditionalExpression(final ConditionalExpressionTree t, final Boolean c)
					{
						scan(t.getCondition(), c);
						scan(t.getTrueExpression(), true);
						return scan(t.getFalseExpression(), true);
					}
					@Override public Void visitBinary(final BinaryTree t, final Boolean c)
					{
						scan(t.getLeftOperand(), c);
						return scan(t.getRightOperand(), c || t.getKind() == Tree.Kind.CONDITIONAL_AND
							|| t.getKind() == Tree.Kind.CONDITIONAL_OR);
					}
					@Override public Void visitSwitch(final SwitchTree t, final Boolean c)
					{
						scan(t.getExpression(), c);
						return scan(t.getCases(), true);
					}
					@Override public Void visitSwitchExpression(final SwitchExpressionTree t, final Boolean c)
					{
						scan(t.getExpression(), c);
						return scan(t.getCases(), true);
					}
					@Override public Void visitForLoop(final ForLoopTree t, final Boolean c) { return super.visitForLoop(t, true); }
					@Override public Void visitEnhancedForLoop(final EnhancedForLoopTree t, final Boolean c) { return super.visitEnhancedForLoop(t, true); }
					@Override public Void visitWhileLoop(final WhileLoopTree t, final Boolean c) { return super.visitWhileLoop(t, true); }
					@Override public Void visitDoWhileLoop(final DoWhileLoopTree t, final Boolean c) { return super.visitDoWhileLoop(t, true); }
					@Override public Void visitLambdaExpression(final LambdaExpressionTree t, final Boolean c) { return null; }
					@Override public Void visitClass(final ClassTree t, final Boolean c) { return null; }
				}.scan(s, conditional);
			}

			/** Constructors, static methods and the class's own or inherited helpers. */
			boolean followed(final ExecutableElement x)
			{
				if (x.getKind() == ElementKind.CONSTRUCTOR || x.getModifiers().contains(javax.lang.model.element.Modifier.STATIC)) return true;
				return types.isSubtype(types.erasure(method.getEnclosingElement().asType()),
					types.erasure(x.getEnclosingElement().asType()));
			}

			/** Restates the callee's checks in terms of this method's parameters. */
			void call(final ExecutableElement x, final List<? extends ExpressionTree> args, final boolean conditional)
			{
				for (final Check k : analyse(x))
				{
					if (k.kind().equals("other") || x.isVarArgs())
					{
						found.add(k.other());
						continue;
					}
					final List<Val> mapped = new ArrayList<>();
					int given = 0, unknown = 0;
					for (final Val v : k.args())
					{
						final Val w = v.param() >= 0 ? value(args.get(v.param())) : v;
						if (w.param() >= 0) mapped.add(w);
						else if (w.given() == null) ++unknown;
						else if (w.given()) ++given;
					}
					if (holds(k.kind(), given, mapped.size() + unknown)) continue;
					final boolean exact = !conditional && unknown == 0 && given == 0 && !mapped.isEmpty()
						&& new HashSet<>(mapped).size() == mapped.size();
					found.add(exact ? new Check(k.kind(), mapped, k.where()) : k.other());
				}
			}

			/** Whether a count rule holds whatever the remaining arguments are. */
			boolean holds(final String kind, final int given, final int free)
			{
				return switch (kind)
				{
					case "at-least-one" -> given > 0;
					case "at-most-one" -> given + free <= 1;
					default -> given == 1 && free == 0;
				};
			}

			boolean returns(final Tree s)
			{
				final boolean[] r = { false };
				new TreeScanner<Void, Void>()
				{
					@Override public Void visitReturn(final ReturnTree t, final Void v) { r[0] = true; return null; }
					@Override public Void visitLambdaExpression(final LambdaExpressionTree t, final Void v) { return null; }
					@Override public Void visitClass(final ClassTree t, final Void v) { return null; }
				}.scan(s, null);
				return r[0];
			}
		}
	}
}
