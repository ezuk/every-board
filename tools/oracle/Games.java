import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.util.stream.*;

import compiler.Compiler;
import game.Game;
import main.grammar.Description;
import main.grammar.Report;
import main.options.*;

/** The 1,296 finished games, and each way of choosing their options. Shared by the reference tools. */
public class Games
{
	private static final Set<String> UNFINISHED = Set.of("test", "wip", "wishlist", "WishlistDLP", "reconstruction");

	/** One way to compile a game. The label is "default", "option Heading/Item" or "ruleset Heading". */
	public record Choice(String label, List<String> options, int ruleset) {}

	public static final Choice DEFAULT = new Choice("default", List.of(), -1);

	/** Names such as "board/space/line/Tic-Tac-Toe", sorted by path as survey.sh sorts them. */
	public static List<String> names(final Path lud) throws IOException
	{
		try (Stream<Path> s = Files.walk(lud))
		{
			return s.filter(p -> p.toString().endsWith(".lud"))
				.filter(p -> !UNFINISHED.contains(lud.relativize(p).getName(0).toString())).sorted()
				.map(p -> { final String r = lud.relativize(p).toString(); return r.substring(0, r.length() - 4); })
				.collect(Collectors.toList());
		}
	}

	public static String text(final Path lud, final String name) throws IOException
	{
		return Files.readString(lud.resolve(name + ".lud"));
	}

	public static Game compile(final String text, final Choice choice)
	{
		final UserSelections pick = new UserSelections(new ArrayList<>(choice.options));
		if (choice.ruleset >= 0) pick.setRuleset(choice.ruleset);
		return (Game) Compiler.compile(new Description(text), pick, new Report(), false);
	}

	/** Every option item and every ruleset, one at a time. The default choice is not included. */
	public static List<Choice> choices(final Game game)
	{
		final Description d = game.description();
		final List<Choice> out = new ArrayList<>();
		for (int c = 0; c < d.gameOptions().numCategories(); ++c)
			for (final Option o : d.gameOptions().categories().get(c).options())
			{
				final String name = String.join("/", o.menuHeadings());
				out.add(new Choice("option " + name, List.of(name), -1));
			}
		for (int r = 0; r < d.rulesets().size(); ++r)
			out.add(new Choice("ruleset " + d.rulesets().get(r).heading(), d.rulesets().get(r).optionSettings(), r));
		return out;
	}

	/** Finds one choice by label. "default" always works. */
	public static Choice choice(final Path lud, final String name, final String label) throws IOException
	{
		if (label.equals("default")) return DEFAULT;
		return choices(compile(text(lud, name), DEFAULT)).stream().filter(c -> c.label.equals(label)).findFirst()
			.orElseThrow(() -> new IllegalArgumentException("No choice \"" + label + "\" in " + name));
	}
}
