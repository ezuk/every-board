import java.io.*;
import java.lang.reflect.Field;
import java.nio.file.*;
import java.util.*;
import java.util.stream.*;

import game.Game;
import game.rules.phase.Phase;
import game.types.state.GameType;
import other.context.Context;
import other.trial.Trial;

/**
 * Lists what Java works out about each game before it starts: its flags and limits.
 *
 * Features <lud dir> <out dir> <shard> <shards>      writes out dir/features-<shard>.tsv, one line per game and choice.
 * Fields, separated by tabs, each after the first two as name=value:
 *     game, choice label, or then "FAIL" and the exception
 *     mode, players
 *     flags      names of the GameType bits, in order of value, joined by ","
 *     stacking, count, items   isStacking, requiresCount and requiresItemIndices, as 0 or 1
 *     maxCount, maxState, maxRotation, maxValue
 *     turns, moves             the turn and move limits
 *     phases     name|owner|mode of each phase, joined by "," (mode is "-" if the phase has none)
 *     starts     the phase each player starts in, from player 0, joined by ","
 * A match is listed as its first subgame.
 */
public class Features
{
	static final Map<Long, String> NAMES = new TreeMap<>();

	static
	{
		for (final Field f : GameType.class.getFields())
			try
			{
				if (f.getType() == long.class) NAMES.put(f.getLong(null), f.getName());
			}
			catch (final IllegalAccessException e) { throw new AssertionError(e); }
	}

	static int bit(final boolean b) { return b ? 1 : 0; }

	static String line(final Game compiled)
	{
		final Game g = compiled.hasSubgames() ? compiled.instances()[0].getGame() : compiled;
		final long flags = g.gameFlags();
		final Phase[] phases = g.rules().phases();
		final Context context = new Context(g, new Trial(g));
		return String.join("\t",
			"mode=" + g.mode().mode(), "players=" + g.players().count(),
			"flags=" + NAMES.entrySet().stream().filter(e -> (flags & e.getKey()) != 0).map(Map.Entry::getValue).collect(Collectors.joining(",")),
			"stacking=" + bit(g.isStacking()), "count=" + bit(g.requiresCount()), "items=" + bit(g.requiresItemIndices()),
			"maxCount=" + g.maxCount(), "maxState=" + g.maximalLocalStates(),
			"maxRotation=" + g.maximalRotationStates(), "maxValue=" + g.maximalValue(),
			"turns=" + g.getMaxTurnLimit(), "moves=" + g.getMaxMoveLimit(),
			"phases=" + Arrays.stream(phases).map(p -> p.name() + "|" + p.owner() + "|" + (p.mode() == null ? "-" : p.mode().mode())).collect(Collectors.joining(",")),
			"starts=" + IntStream.rangeClosed(0, g.players().count()).map(p -> context.state().currentPhase(p)).mapToObj(String::valueOf).collect(Collectors.joining(",")));
	}

	public static void main(final String[] a) throws Exception
	{
		System.setOut(new PrintStream(OutputStream.nullOutputStream()));
		final Path lud = Paths.get(a[0]);
		final int shard = Integer.parseInt(a[2]), shards = Integer.parseInt(a[3]);
		final List<String> names = Games.names(lud);
		Files.createDirectories(Paths.get(a[1]));
		try (PrintStream out = new PrintStream(Files.newOutputStream(Paths.get(a[1], "features-" + shard + ".tsv")), true, "UTF-8"))
		{
			for (int i = shard; i < names.size(); i += shards)
			{
				final String text = Games.text(lud, names.get(i));
				final List<Games.Choice> choices = new ArrayList<>(List.of(Games.DEFAULT));
				for (int c = 0; c < choices.size(); c++)
				{
					final String key = names.get(i) + "\t" + choices.get(c).label() + "\t";
					try
					{
						final Game game = Games.compile(text, choices.get(c));
						if (c == 0) choices.addAll(Games.choices(game));
						out.println(key + line(game));
					}
					catch (final Throwable e) { out.println(key + "FAIL\t" + e.getClass().getSimpleName()); }
				}
			}
		}
		System.exit(0);
	}
}
