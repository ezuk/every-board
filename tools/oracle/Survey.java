import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.util.stream.*;

import compiler.Compiler;
import game.Game;
import game.rules.play.moves.Moves;
import main.grammar.Call;
import main.grammar.Description;
import manager.utils.game_logs.MatchRecord;
import other.action.Action;
import other.context.Context;
import other.move.Move;
import other.trial.Trial;

/** Compiles each game, replays one recorded trial, and lists the ludeme classes written in its text or created along the way. */
public class Survey
{
	static final long REPLAY_CAP_MS = Long.parseLong(System.getProperty("cap", "3000"));

	static void collect(final Call c, final Set<String> out)
	{
		if (c == null) return;
		if (c.type() == Call.CallType.Class && c.cls() != null) out.add((c.object() != null ? c.object().getClass() : c.cls()).getName());
		for (final Call a : c.args()) collect(a, out);
	}

	static String flags(final Game g)
	{
		final List<String> f = new ArrayList<>();
		if (g.hasSubgames()) return "match";
		if (g.isStochasticGame()) f.add("stochastic");
		if (g.hiddenInformation()) f.add("hidden");
		if (g.isSimultaneousMoveGame()) f.add("simultaneous");
		if (g.isSimulationMoveGame()) f.add("simulation");
		if (g.isDeductionPuzzle()) f.add("deduction");
		if (g.isStacking()) f.add("stacking");
		if (g.requiresCount()) f.add("count");
		if (g.hasTrack()) f.add("track");
		if (g.hasCard()) f.add("cards");
		if (g.hasDominoes()) f.add("dominoes");
		if (g.hasLargePiece()) f.add("largepiece");
		if (g.isBoardless()) f.add("boardless");
		if (g.requiresTeams()) f.add("teams");
		if (g.usesVote()) f.add("vote");
		if (g.requiresBet()) f.add("bet");
		return f.isEmpty() ? "-" : String.join(",", f);
	}

	static String replay(final Game game, final Path trialFile) throws Exception
	{
		final MatchRecord rec = MatchRecord.loadMatchRecordFromTextFile(trialFile.toFile(), game);
		final Trial loaded = rec.trial();
		final List<Move> moves = loaded.generateCompleteMovesList();
		final Trial trial = new Trial(game);
		final Context context = new Context(game, trial);
		context.rng().restoreState(rec.rngState());
		game.start(context);
		final int init = context.currentInstanceContext().trial().numInitialPlacementMoves();
		for (int i = 0; i < init; ++i)
			if (!moves.get(i).equals(trial.getMove(i))) return "DIVERGE:init@" + i;
		final long t0 = System.currentTimeMillis();
		int idx = trial.numMoves();
		while (idx < moves.size())
		{
			if (System.currentTimeMillis() - t0 > REPLAY_CAP_MS) return "CAPPED@" + idx + "/" + moves.size();
			if (trial.over()) return "DIVERGE:over@" + idx;
			final Moves legal = game.moves(context);
			final int want = loaded.auxilTrialData().legalMovesHistorySizes().getQuick(idx - init);
			if (legal.moves().size() != want) return "DIVERGE:legal@" + idx + ":" + legal.moves().size() + "!=" + want;
			final Move lm = moves.get(idx);
			final List<Move> cand = new ArrayList<>();
			for (final Move m : legal.moves())
				if (m.from() == lm.from() && m.to() == lm.to()) cand.add(m);
			Move pick = null;
			final List<Action> la = lm.getActionsWithConsequences(context);
			if (Traces.isSimultaneous(context))
			{
				final List<Move> all = new ArrayList<>();
				legal.moves().forEach(all::add);
				final List<Integer> chosen = Traces.findCombined(context, all, la);
				if (chosen == null) return "DIVERGE:nomatch@" + idx;
				pick = Traces.combine(context, all, chosen);
			}
			else
				for (final Move m : cand)
					if (m.getActionsWithConsequences(context).equals(la)) { pick = m; break; }
			if (pick == null)
				for (final Move m : legal.moves())
					if (m.getActionsWithConsequences(context).equals(la)) { pick = m; break; }
			if (pick == null && lm.isPass() && legal.moves().isEmpty()) pick = lm;
			if (pick == null) return "DIVERGE:nomatch@" + idx;
			game.apply(context, pick);
			Traces.endSimulation(context);
			idx = trial.numMoves();
		}
		if (trial.over() != (loaded.status() != null)) return "DIVERGE:status";
		if (trial.over() && trial.status().winner() != loaded.status().winner()) return "DIVERGE:winner";
		if (!Arrays.equals(trial.ranking(), loaded.ranking())) return "DIVERGE:ranking";
		return "OK:" + moves.size();
	}

	public static void main(final String[] a) throws Exception
	{
		final Path lud = Paths.get(a[0]), trials = Paths.get(a[1]);
		final int shard = Integer.parseInt(a[2]), n = Integer.parseInt(a[3]);
		final long deadline = System.currentTimeMillis() + Long.parseLong(a[4]) * 1000;
		final Set<String> skip = new HashSet<>(Arrays.asList("test", "wip", "wishlist", "WishlistDLP", "reconstruction"));
		final Set<String> only = new HashSet<>(); if (System.getProperty("only") != null) only.addAll(Files.readAllLines(Paths.get(System.getProperty("only"))));
		final List<Path> files;
		try (Stream<Path> s = Files.walk(lud))
		{
			files = s.filter(p -> p.toString().endsWith(".lud"))
				.filter(p -> !skip.contains(lud.relativize(p).getName(0).toString()))
				.filter(p -> only.isEmpty() || only.contains(lud.relativize(p).toString().replace(".lud", ""))).sorted().collect(Collectors.toList());
		}
		final PrintStream out = new PrintStream(new FileOutputStream(a[5]), true, "UTF-8");
		System.setOut(new PrintStream(OutputStream.nullOutputStream()));
		for (int i = shard; i < files.size(); i += n)
		{
			final Path p = files.get(i);
			final String rel = lud.relativize(p).toString().replace(".lud", "");
			if (System.currentTimeMillis() > deadline) { out.println(rel + "\tNOT_REACHED"); continue; }
			Game game = null; String err = ""; final long t = System.nanoTime();
			Recorder.clear();
			try { game = (Game) Compiler.compileTest(new Description(Files.readString(p)), false); }
			catch (final Throwable e) { err = e.getClass().getSimpleName(); }
			final long ms = (System.nanoTime() - t) / 1000000;
			if (game == null) { out.println(rel + "\tCOMPILE_FAIL " + err + "\t" + ms); continue; }
			final Set<String> used = new TreeSet<>();
			collect(game.description().callTree(), used);
			String r = "no-trial";
			final Path tf = trials.resolve(rel).resolve("RandomTrial_" + System.getProperty("trial", "0") + ".txt");
			if (REPLAY_CAP_MS > 0 && Files.exists(tf))
			{
				if (game.isDeductionPuzzle()) r = "skipped-kind";
				else try { r = replay(game, tf); } catch (final Throwable e) { r = "ERROR:" + e.getClass().getSimpleName(); }
			}
			Recorder.addTo(used);
			out.println(rel + "\tOK\t" + ms + "\t" + flags(game) + "\t" + game.players().count() + "\t"
				+ (game.hasSubgames() ? 0 : game.board().topology().cells().size()) + "\t" + r + "\t" + String.join(",", used));
		}
		out.close();
		System.exit(0);
	}
}
