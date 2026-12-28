import java.lang.classfile.ClassFile;
import java.lang.classfile.ClassModel;
import java.lang.classfile.ClassTransform;
import java.lang.classfile.CodeModel;
import java.lang.classfile.MethodModel;
import java.lang.classfile.instruction.ReturnInstruction;
import java.lang.constant.ClassDesc;
import java.lang.constant.ConstantDescs;
import java.lang.constant.MethodTypeDesc;
import java.lang.instrument.ClassFileTransformer;
import java.lang.instrument.Instrumentation;
import java.lang.reflect.AccessFlag;
import java.lang.reflect.Modifier;
import java.security.ProtectionDomain;
import java.util.*;
import java.util.concurrent.ConcurrentHashMap;
import java.util.jar.JarFile;

/**
 * Java agent that records every language object Ludii creates, and every one whose rule is carried out. It changes
 * classes in memory only.
 */
public class Recorder
{
	private static final Set<Class<?>> SEEN = ConcurrentHashMap.newKeySet();
	private static final Set<String> WATCHED = ConcurrentHashMap.newKeySet();
	/** Classes that have been carried out, and all that can be: they have a method that looks at a position. */
	private static final Set<Class<?>> RAN = ConcurrentHashMap.newKeySet();
	private static final Set<String> CAN_RUN = ConcurrentHashMap.newKeySet();
	private static volatile boolean active;

	public static void hit(final Object o) { SEEN.add(o.getClass()); }

	/** Called very often, so it only writes what is new. */
	public static void ran(final Object o)
	{
		if (!RAN.contains(o.getClass())) RAN.add(o.getClass());
	}

	static void clear()
	{
		if (!active) throw new IllegalStateException("Start Java with -javaagent:recorder.jar");
		SEEN.clear();
		RAN.clear();
	}

	private static boolean isPart(final Class<?> c)
	{
		return other.Ludeme.class.isAssignableFrom(c) && !Modifier.isAbstract(c.getModifiers()) && !c.isAnonymousClass();
	}

	/** Adds the names of the language classes created since the last clear. */
	static void addTo(final Set<String> out)
	{
		for (final Class<?> c : SEEN)
			if (isPart(c)) out.add(c.getName());
	}

	/** Whether a class or one it is made from has a rule that can be carried out. */
	private static boolean canRun(final Class<?> c)
	{
		return c != null && (CAN_RUN.contains(c.getName()) || canRun(c.getSuperclass()));
	}

	/**
	 * Adds the names of the parts that were carried out since the last clear, and of those that were created, could
	 * have been carried out and were not. Java creates some parts only once for all games.
	 */
	static void addCarriedOut(final Set<String> ran, final Set<String> not)
	{
		for (final Class<?> c : RAN)
			if (isPart(c)) ran.add(c.getName());
		for (final Class<?> c : SEEN)
			if (isPart(c) && canRun(c) && !RAN.contains(c)) not.add(c.getName());
	}

	private static boolean isLanguage(final String name) { return name.startsWith("game.") || name.startsWith("metadata."); }

	/** Whether a method belongs to an object and is given a game in progress. */
	private static boolean looksAtAPosition(final MethodModel m)
	{
		return m.code().isPresent() && !m.flags().has(AccessFlag.STATIC) && !m.methodName().equalsString("<init>")
			&& m.methodTypeSymbol().parameterList().contains(ClassDesc.of("other.context.Context"));
	}

	/** Loads every language class in the reference jar and stops Java if any of them is not watched. */
	public static void premain(final String jar, final Instrumentation inst) throws Exception
	{
		final MethodTypeDesc type = MethodTypeDesc.of(ConstantDescs.CD_void, ConstantDescs.CD_Object);
		final ClassTransform record = ClassTransform.transformingMethodBodies(m -> m.methodName().equalsString("<init>"), (code, e) ->
		{
			if (e instanceof ReturnInstruction) code.aload(0).invokestatic(ClassDesc.of("Recorder"), "hit", type);
			code.with(e);
		});
		final ClassTransform run = ClassTransform.transformingMethods(Recorder::looksAtAPosition, (method, e) ->
		{
			if (e instanceof final CodeModel code) method.withCode(b ->
			{
				b.aload(0).invokestatic(ClassDesc.of("Recorder"), "ran", type);
				code.forEach(b::with);
			});
			else method.with(e);
		});
		inst.addTransformer(new ClassFileTransformer()
		{
			@Override
			public byte[] transform(final ClassLoader loader, final String name, final Class<?> c, final ProtectionDomain d, final byte[] bytes)
			{
				if (name == null || !isLanguage(name.replace('/', '.'))) return null;
				try
				{
					final ClassFile f = ClassFile.of();
					final ClassModel model = f.parse(bytes);
					if (model.methods().stream().anyMatch(Recorder::looksAtAPosition)) CAN_RUN.add(name.replace('/', '.'));
					final byte[] changed = f.transformClass(f.parse(f.transformClass(model, record)), run);
					WATCHED.add(name.replace('/', '.'));
					return changed;
				}
				catch (final Throwable e) { e.printStackTrace(); Runtime.getRuntime().halt(3); return null; }
			}
		}, true);
		try (JarFile file = new JarFile(jar))
		{
			for (final String entry : (Iterable<String>) file.stream().map(e -> e.getName()).filter(n -> n.endsWith(".class"))::iterator)
			{
				final String name = entry.substring(0, entry.length() - 6).replace('/', '.');
				if (isLanguage(name)) Class.forName(name, false, ClassLoader.getSystemClassLoader());
			}
		}
		// Java skips transformers for classes loaded while another class is being transformed.
		for (int pass = 0; pass < 2; ++pass)
			for (final Class<?> c : inst.getAllLoadedClasses())
				if (isLanguage(c.getName()) && !WATCHED.contains(c.getName()))
				{
					if (pass == 1) throw new IllegalStateException("Not watched: " + c.getName());
					inst.retransformClasses(c);
				}
		active = true;
	}
}
