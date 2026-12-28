import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.util.stream.*;

import compiler.Compiler;
import game.Game;
import main.grammar.Description;
import main.grammar.Report;
import main.options.*;

/** Compiles every option choice and ruleset of every game, one at a time, and lists the rules each uses. */
public class OptionRules
{
	static void compile(final PrintStream out, final String game, final String text, final String what, final List<String> options, final int ruleset)
	{
		final UserSelections pick = new UserSelections(new ArrayList<>(options));
		if (ruleset >= 0) pick.setRuleset(ruleset);
		Recorder.clear();
		try
		{
			final Game g = (Game) Compiler.compile(new Description(text), pick, new Report(), false);
			final Set<String> used = new TreeSet<>();
			Survey.collect(g.description().callTree(), used);
			Recorder.addTo(used);
			out.println(game + "\t" + what + "\tOK\t" + String.join(",", used));
		}
		catch (final Throwable e)
		{
			out.println(game + "\t" + what + "\tFAIL " + e.getClass().getSimpleName() + "\t");
		}
	}

	public static void main(final String[] a) throws Exception
	{
		final Path lud = Paths.get(a[0]);
		final int shard = Integer.parseInt(a[1]), n = Integer.parseInt(a[2]);
		final long deadline = System.currentTimeMillis() + Long.parseLong(a[3]) * 1000;
		final Set<String> skip = new HashSet<>(Arrays.asList("test", "wip", "wishlist", "WishlistDLP", "reconstruction"));
		final List<Path> files;
		try (Stream<Path> s = Files.walk(lud))
		{
			files = s.filter(p -> p.toString().endsWith(".lud"))
				.filter(p -> !skip.contains(lud.relativize(p).getName(0).toString())).sorted().collect(Collectors.toList());
		}
		final PrintStream out = new PrintStream(new FileOutputStream(a[4]), true, "UTF-8");
		System.setOut(new PrintStream(OutputStream.nullOutputStream()));
		for (final Path p : files)
		{
			final String text = Files.readString(p);
			if (!text.contains("(option ") && !text.contains("(ruleset ")) continue;
			final String rel = lud.relativize(p).toString().replace(".lud", "");
			if (Math.floorMod(rel.hashCode(), n) != shard) continue;
			final Description base = new Description(text);
			try { Compiler.compileTest(base, false); }
			catch (final Throwable e) { out.println(rel + "\tdefault\tFAIL\t"); continue; }
			final List<Runnable> jobs = new ArrayList<>();
			for (int c = 0; c < base.gameOptions().numCategories(); ++c)
				for (final Option o : base.gameOptions().categories().get(c).options())
				{
					final String name = String.join("/", o.menuHeadings());
					jobs.add(() -> compile(out, rel, text, "option " + name, Arrays.asList(name), -1));
				}
			for (int r = 0; r < base.rulesets().size(); ++r)
			{
				final Ruleset set = base.rulesets().get(r);
				final int index = r;
				jobs.add(() -> compile(out, rel, text, "ruleset " + set.heading(), set.optionSettings(), index));
			}
			for (final Runnable j : jobs)
				if (System.currentTimeMillis() > deadline) out.println(rel + "\t?\tNOT_REACHED\t"); else j.run();
		}
		out.close();
		System.exit(0);
	}
}
