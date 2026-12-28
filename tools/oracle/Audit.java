import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;

import org.apache.commons.rng.core.RandomProviderDefaultState;
import org.json.JSONArray;
import org.json.JSONObject;

import game.Game;
import other.move.Move;

/**
 * Plays complete traces again with Java's own playouts, which get the recorded choices for random numbers, and
 * compares every position, legal move, applied move and random state. Java then works out no consequences of moves
 * that are not applied, and starts the generator that copies share from the clock. So a difference means that
 * recording changed the game, that the trace tool plays by other rules than Java, or that the game does not repeat.
 *
 *   Audit lud-dir trace-list shard shards
 */
public class Audit
{
	/** Keys of a line that say what was chosen, or that need work which a playout does not do. */
	private static final Set<String> NOT_COMPARED = Set.of("legal", "move", "index", "applied", "result", "added",
		"recorded", "turns", "capped", "stuck");

	/** Gives the recorded choices of one turn in place of random numbers. */
	private static final class Choices extends Random
	{
		private final Deque<int[]> left = new ArrayDeque<>();

		void add(final int choice, final int of) { left.add(new int[] {choice, of}); }

		boolean allTaken() { return left.isEmpty(); }

		@Override
		public int nextInt(final int bound)
		{
			final int[] next = left.remove();
			if (next[1] != bound) throw new IllegalStateException("Java chooses from " + bound + " moves, not " + next[1]);
			return next[0];
		}
	}

	public static void main(final String[] a) throws Exception
	{
		final PrintStream report = System.out;
		System.setOut(new PrintStream(OutputStream.nullOutputStream()));
		final List<String> files = Files.readAllLines(Paths.get(a[1]));
		boolean failed = false;
		for (int i = Integer.parseInt(a[2]); i < files.size(); i += Integer.parseInt(a[3]))
		{
			String result;
			try { result = audit(Paths.get(a[0]), Paths.get(files.get(i))); }
			catch (final Throwable e) { result = "ERROR " + e; }
			failed |= !result.startsWith("OK");
			report.println(result + " " + files.get(i));
		}
		System.exit(failed ? 1 : 0);
	}

	private static String audit(final Path lud, final Path file) throws Exception
	{
		try (BufferedReader in = Files.newBufferedReader(file, StandardCharsets.UTF_8))
		{
			final JSONObject header = new JSONObject(in.readLine());
			final Traces.Run run = new Traces.Run(lud, header.getString("game"), header.getString("choice"));
			run.context.rng().restoreState(new RandomProviderDefaultState(bytes(header.getJSONArray("rng"))));
			run.game.start(run.context);
			if (header.has("randomMap")) return "DIFFER always, because Java draws the map when it compiles the game,";
			if (!same(run.movesSince(0), header.get("setup"))) return "DIFFER setup";
			for (String text = in.readLine(); text != null; text = in.readLine())
			{
				final JSONObject line = new JSONObject(text);
				final boolean end = line.getString("kind").equals("end");
				final String differs = end ? compareEnd(run, line) : line.getString("kind").equals("turn")
					? isNextRound(line) ? compareResult(run, line) : follow(run, line) : "no turn";
				if (differs != null) return "DIFFER at move " + line.optInt("n") + ": " + differs;
				if (end) return in.readLine() == null ? "OK" : "DIFFER lines after the end";
			}
			return "SHORT";
		}
	}

	private static byte[] bytes(final JSONArray numbers)
	{
		final byte[] out = new byte[numbers.length()];
		for (int i = 0; i < out.length; ++i) out[i] = (byte) numbers.getInt(i);
		return out;
	}

	/** Whether this turn only goes on to the next game of a match, which Java's playout does together with the last move. */
	private static boolean isNextRound(final JSONObject turn)
	{
		return turn.getString("result").contains("[NextInstance:");
	}

	private static String compareEnd(final Traces.Run run, final JSONObject line)
	{
		if (run.game.isSimulationMoveGame())
		{
			run.findLegal();
			// Java's playout of a simulation takes one more step to see that nothing changes any more
			if (run.legal.isEmpty()) playout(run.game, run, new Choices());
		}
		return compare(run.position("end"), line);
	}

	/** Compares a position and its legal moves, and lets Java make the recorded choice. */
	private static String follow(final Traces.Run run, final JSONObject line)
	{
		run.findLegal();
		String differs = compare(run.position("turn"), line);
		final JSONArray legal = line.getJSONArray("legal");
		if (legal.length() != run.legal.size()) return "number of legal moves";
		for (int i = 0; differs == null && i < legal.length(); ++i)
			differs = compare(Traces.legal(run.legal.get(i)), legal.getJSONObject(i));
		if (differs != null) return differs;

		final Choices choices = new Choices();
		if (Traces.isSimultaneous(run.context))
			for (final Object i : line.getJSONArray("index")) chooseTogether(run.legal, (Integer) i, choices);
		else if (!run.game.isSimulationMoveGame()) choices.add(line.getInt("index"), run.legal.size());
		else if (line.getInt("index") != 0) return "index";
		playout(run.game, run, choices);
		return choices.allTaken() ? compareResult(run, line) : "number of players who choose";
	}

	/** One player's choice in a simultaneous game, counted among that player's own moves. */
	private static void chooseTogether(final List<Move> legal, final int index, final Choices choices)
	{
		if (index < 0) { choices.add(0, 1); return; }
		final int player = legal.get(index).mover();
		choices.add((int) legal.subList(0, index).stream().filter(m -> m.mover() == player).count(),
			(int) legal.stream().filter(m -> m.mover() == player).count());
	}

	/** Lets Java play one turn. Shortcuts that some games have for faster playouts choose in other ways. */
	private static void playout(final Game game, final Traces.Run run, final Choices choices)
	{
		run.context.currentInstanceContext().game().disableCustomPlayouts();
		game.playout(run.context, null, 1.0, null, -1, 1, choices);
	}

	/** Compares the moves that a turn added. A move to the next round of a match is a turn of its own in the trace. */
	private static String compareResult(final Traces.Run run, final JSONObject line)
	{
		final int n = line.getInt("n");
		if (run.trial.numMoves() <= n) return "no move was made";
		if (!run.trial.getMove(n).toTrialFormat(null).equals(line.getString("result"))) return "result";
		if (run.context.isAMatch()) return null;
		final List<Object> added = run.movesSince(n);
		return (added.size() == 1 ? !line.has("added") : same(added, line.opt("added"))) ? null : "added moves";
	}

	/** Names the first field that only one side has, or that differs. */
	private static String compare(final Map<String, Object> mine, final JSONObject recorded)
	{
		final Set<String> names = new TreeSet<>(mine.keySet());
		names.addAll(recorded.keySet());
		names.removeAll(NOT_COMPARED);
		for (final String name : names)
			if (!mine.containsKey(name) || !same(mine.get(name), recorded.opt(name))) return name;
		return null;
	}

	/** Whether a value is written as it was recorded. */
	private static boolean same(final Object mine, final Object recorded)
	{
		final StringBuilder sb = new StringBuilder("[");
		Traces.json(mine, sb);
		return new JSONArray(sb.append(']').toString()).similar(new JSONArray(Collections.singletonList(recorded)));
	}
}
