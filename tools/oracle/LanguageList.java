import java.lang.reflect.*;
import java.nio.file.*;

/** Lists every concrete ludeme class in the language: name, rule or factory, hidden or not. */
public class LanguageList
{
	public static void main(final String[] a) throws Exception
	{
		final Path root = Paths.get(a[0]);
		try (var files = Files.walk(root.resolve("game")))
		{
			for (final Path p : (Iterable<Path>) files.sorted()::iterator)
			{
				final String rel = root.relativize(p).toString();
				if (!rel.endsWith(".class")) continue;
				final Class<?> c;
				try { c = Class.forName(rel.substring(0, rel.length() - 6).replace('/', '.'), false, LanguageList.class.getClassLoader()); }
				catch (final Throwable e) { System.err.println("not loaded: " + rel); continue; }
				if (Modifier.isAbstract(c.getModifiers()) || c.isInterface() || c.isEnum() || c.isAnonymousClass() || c.isMemberClass()) continue;
				if (!other.Ludeme.class.isAssignableFrom(c)) continue;
				boolean factory = false;
				for (final Method m : c.getMethods())
					if (m.getName().equals("construct") && Modifier.isStatic(m.getModifiers())) factory = true;
				System.out.println(c.getName() + "\t" + (factory ? "factory" : "rule") + "\t" + (c.isAnnotationPresent(annotations.Hide.class) ? "hidden" : "-"));
			}
		}
	}
}
