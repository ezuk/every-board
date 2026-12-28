import java.io.*;
import java.lang.reflect.Field;
import java.lang.reflect.Method;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import java.util.concurrent.Callable;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.FutureTask;
import java.util.concurrent.ThreadLocalRandom;
import java.util.function.LongFunction;
import java.util.function.Supplier;
import java.util.stream.IntStream;

import org.apache.commons.rng.core.RandomProviderDefaultState;
import org.apache.commons.rng.core.source64.SplitMix64;

import game.Game;
import game.equipment.component.Component;
import game.equipment.container.Container;
import game.equipment.other.Regions;
import game.functions.region.RegionFunction;
import game.rules.play.moves.Moves;
import game.types.board.SiteType;
import game.types.play.ModeType;
import game.types.state.GameType;
import gnu.trove.list.array.TIntArrayList;
import gnu.trove.map.TIntObjectMap;
import gnu.trove.map.hash.TIntObjectHashMap;
import main.Status;
import manager.utils.game_logs.MatchRecord;
import other.action.Action;
import other.action.others.ActionPass;
import other.context.Context;
import other.location.Location;
import other.move.Move;
import other.state.State;
import other.state.container.*;
import other.state.puzzle.ContainerDeductionPuzzleState;
import other.state.stacking.*;
import other.trial.Trial;
import search.mcts.MCTS;

/**
 * Writes complete game traces as JSON Lines: a header, one "turn" line per decision with the state and every
 * legal move, and an "end" line. A replay that leaves the recording stops with a "diverge" line. A turn whose
 * move the recording writes differently, as older versions did, also holds that text under "recorded".
 *
 * The state of a turn is read after its legal moves are found, because finding them can draw from the random
 * generator. "index" is the place of the applied move in "legal". In a simultaneous game it is a list with one
 * place per active player, and -1 is a pass by a player without moves. With "values:" a deduction puzzle is
 * given these values, one a turn, and the trace ends when the game does or the values run out. With "choices:" any
 * game is played with these places in "legal", turns separated by spaces and players that move at once by commas.
 *
 * "randomMap" in the header marks a game with named regions that Java picks by chance when it compiles the game,
 * from generators that start from the clock. No other program, and no second run, has the same game.
 *
 *   Traces replay lud-dir game choice recording out
 *   Traces play   lud-dir game choice seed cap random|uct:N|values:site=value,...|choices:place... out
 *   Traces batch  job-file shard shards          (each job line: the arguments above, separated by tabs)
 */
public class Traces
{
	private static final class Diverged extends Exception
	{
		Diverged(final String why) { super(why); }
	}

	//------------------------------------------------------------------------- JSON

	private static Map<String, Object> obj(final Object... pairs)
	{
		final Map<String, Object> m = new LinkedHashMap<>();
		for (int i = 0; i < pairs.length; i += 2) put(m, (String) pairs[i], pairs[i + 1]);
		return m;
	}

	/** Adds a key unless its value is null. */
	private static void put(final Map<String, Object> m, final String key, final Object value)
	{
		if (value != null) m.put(key, value);
	}

	static void json(final Object v, final StringBuilder sb)
	{
		if (v instanceof String s)
		{
			sb.append('"');
			for (int i = 0; i < s.length(); ++i)
			{
				final char c = s.charAt(i);
				if (c == '"' || c == '\\') sb.append('\\').append(c);
				else if (c < 0x20) sb.append(String.format("\\u%04x", (int) c));
				else sb.append(c);
			}
			sb.append('"');
		}
		else if (v instanceof Map<?, ?> m)
		{
			sb.append('{');
			String sep = "";
			for (final Map.Entry<?, ?> e : m.entrySet())
			{
				sb.append(sep);
				json(e.getKey().toString(), sb);
				sb.append(':');
				json(e.getValue(), sb);
				sep = ",";
			}
			sb.append('}');
		}
		else if (v instanceof List<?> l)
		{
			sb.append('[');
			for (int i = 0; i < l.size(); ++i)
			{
				if (i > 0) sb.append(',');
				json(l.get(i), sb);
			}
			sb.append(']');
		}
		else if (v instanceof Double d && !Double.isFinite(d)) json(d.toString(), sb);
		else sb.append(v);
	}

	private static void line(final Writer out, final Map<String, Object> m) throws IOException
	{
		final StringBuilder sb = new StringBuilder();
		json(m, sb);
		out.write(sb.append('\n').toString());
	}

	private static List<Object> list(final TIntArrayList a)
	{
		if (a == null) return null;
		final List<Object> out = new ArrayList<>(a.size());
		for (int i = 0; i < a.size(); ++i) out.add(a.getQuick(i));
		return out;
	}

	private static List<Object> list(final int[] a)
	{
		if (a == null) return null;
		final List<Object> out = new ArrayList<>(a.length);
		for (final int x : a) out.add(x);
		return out;
	}

	private static List<Object> bytes(final byte[] a)
	{
		final List<Object> out = new ArrayList<>(a.length);
		for (final byte x : a) out.add((int) x);
		return out;
	}

	/** The generator that Java shares between all copies of a context. Java starts it from the clock. */
	static SplitMix64 sharedRng() throws ReflectiveOperationException
	{
		final Field shared = Context.class.getDeclaredField("sharedRNG");
		shared.setAccessible(true);
		return (SplitMix64) shared.get(null);
	}

	private static List<Object> rng(final Context context)
	{
		return bytes(((RandomProviderDefaultState) context.rng().saveState()).getState());
	}

	//------------------------------------------------------------------------- State

	/** Values for players 1 to n. */
	private static List<Object> perPlayer(final int n, final java.util.function.IntFunction<Object> f)
	{
		final List<Object> out = new ArrayList<>(n);
		for (int p = 1; p <= n; ++p) out.add(f.apply(p));
		return out;
	}

	private static List<Object> playersWhere(final int n, final java.util.function.IntPredicate f)
	{
		final List<Object> out = new ArrayList<>();
		for (int p = 1; p <= n; ++p) if (f.test(p)) out.add(p);
		return out;
	}

	/** Result and score fields of one context. */
	private static void outcome(final Context c, final Map<String, Object> m)
	{
		final int n = c.game().players().count();
		put(m, "active", perPlayer(n, p -> c.active(p)));
		if (c.scores() != null) put(m, "scores", perPlayer(n, p -> c.scores()[p]));
		if (c.payoffs() != null) put(m, "payoffs", perPlayer(n, p -> c.payoffs()[p]));
		put(m, "ranking", perPlayer(n, p -> c.trial().ranking()[p]));
		put(m, "over", c.trial().over());
		put(m, "winners", list(c.winners()));
		put(m, "losers", list(c.losers()));
		if (c.trial().status() != null)
		{
			put(m, "winner", c.trial().status().winner());
			put(m, "endType", String.valueOf(c.trial().status().endType()));
		}
	}

	/** Adds the whole state. For a match this is the current game, with the match itself under "match". */
	private static void state(final Context whole, final Map<String, Object> m)
	{
		final Context c = whole.currentInstanceContext();
		if (whole.isAMatch())
		{
			final Map<String, Object> match = obj("instance", whole.currentSubgameIdx(),
				"completed", whole.completedTrials().size(), "instanceMoves", c.trial().numMoves());
			outcome(whole, match);
			put(m, "match", match);
		}
		final Game g = c.game();
		final State s = c.state();
		final int n = g.players().count();

		put(m, "mover", s.mover());
		put(m, "next", s.next());
		put(m, "prev", s.prev());
		put(m, "phases", perPlayer(n, p -> s.currentPhase(p)));
		outcome(c, m);
		put(m, "counter", s.counter());
		put(m, "tempValue", s.temp());
		if (s.pendingValues() != null)
		{
			final int[] pending = s.pendingValues().toArray();
			Arrays.sort(pending);
			put(m, "pendingValues", list(pending));
		}
		if (g.requiresBet())
		{
			put(m, "pot", s.pot());
			put(m, "amounts", perPlayer(n, p -> s.amount(p)));
		}
		if (playersWhere(n, p -> s.getValue(p) != -1).size() > 0) put(m, "playerValues", perPlayer(n, p -> s.getValue(p)));
		if (g.requiresTeams()) put(m, "teams", perPlayer(n, p -> s.getTeam(p)));
		put(m, "agents", perPlayer(n, p -> s.playerToAgent(p)));
		if (g.hasHandDice())
		{
			final List<Object> dice = new ArrayList<>();
			for (final int[] d : s.currentDice()) dice.add(list(d));
			put(m, "currentDice", dice);
			put(m, "sumDice", list(s.sumDice()));
			put(m, "diceAllEqual", s.isDiceAllEqual());
		}
		if (g.usesVote())
		{
			put(m, "votes", list(s.votes()));
			put(m, "propositions", list(s.propositions()));
			put(m, "isDecided", s.isDecided());
		}
		put(m, "remembered", list(s.rememberingValues()));
		if (s.mapRememberingValues() != null)
		{
			final Map<String, Object> named = new LinkedHashMap<>();
			new TreeMap<>(s.mapRememberingValues()).forEach((k, v) -> named.put(k, list(v)));
			put(m, "rememberedNamed", named);
		}
		if (s.getValueMap() != null)
		{
			final Map<String, Object> values = new LinkedHashMap<>();
			final String[] keys = s.getValueMap().keys(new String[0]);
			Arrays.sort(keys);
			for (final String k : keys) values.put(k, s.getValueMap().get(k));
			put(m, "valueMap", values);
		}
		if (s.getNotes() != null)
		{
			final List<Object> notes = new ArrayList<>();
			final int[] moves = s.getNotes().keys();
			Arrays.sort(moves);
			for (final int move : moves)
			{
				final int[] players = s.getNotes().get(move).keys();
				Arrays.sort(players);
				for (final int p : players) notes.add(obj("move", move, "player", p, "note", s.getNotes().get(move).get(p)));
			}
			put(m, "notes", notes);
		}
		if (s.visited() != null) put(m, "visited", list(s.visited().stream().toArray()));
		if (g.hasCard()) put(m, "trump", s.trumpSuit());
		put(m, "numTurn", s.numTurn());
		put(m, "numTurnSamePlayer", s.numTurnSamePlayer());
		put(m, "numConsecutivePasses", s.numConsecutivesPasses());
		put(m, "stalemated", playersWhere(n, p -> s.isStalemated(p)));
		put(m, "triggered", playersWhere(n, p -> s.isTriggered("", p)));
		put(m, "sitesToRemove", list(s.sitesToRemove()));
		put(m, "remainingDominoes", list(s.remainingDominoes()));
		if (s.storedState() != 0) put(m, "storedStateMatches", s.storedState() == s.stateHash());
		put(m, "owned", owned(c));
		put(m, "onTrack", onTrack(s));
		put(m, "containers", containers(c));
	}

	/** Games whose tracks loop inwards: for each track and component, its [index on the track, count] pairs. */
	private static List<Object> onTrack(final State s)
	{
		if (s.onTrackIndices() == null) return null;
		final List<Object> out = new ArrayList<>();
		for (int track = 0; track < s.onTrackIndices().onTrackIndices().length; ++track)
			for (int what = 0; what < s.onTrackIndices().whats(track).size(); ++what)
			{
				final List<Object> at = new ArrayList<>();
				final TIntArrayList counts = s.onTrackIndices().whats(track, what);
				for (int i = 0; i < counts.size(); ++i)
					if (counts.getQuick(i) != 0) at.add(List.of(i, counts.getQuick(i)));
				if (!at.isEmpty()) out.add(obj("track", track, "component", what, "at", at));
			}
		return out;
	}

	/** Sites of each player's components, in stored order. */
	private static List<Object> owned(final Context c)
	{
		if (c.state().owned() == null) return null;
		final List<Object> out = new ArrayList<>();
		final Component[] components = c.components();
		for (int p = 0; p <= c.game().players().count() + 1; ++p)
			for (int comp = 1; comp < components.length; ++comp)
			{
				final List<? extends Location> at = c.state().owned().positions(p, comp);
				if (at.isEmpty()) continue;
				final List<Object> sites = new ArrayList<>(at.size());
				for (final Location l : at) sites.add(Arrays.asList(l.site(), l.level(), String.valueOf(l.siteType())));
				out.add(obj("player", p, "component", comp, "at", sites));
			}
		return out;
	}

	private static List<SiteType> siteTypes(final ContainerState cs)
	{
		if (cs instanceof ContainerGraphState || cs instanceof ContainerGraphStateStacks
				|| cs instanceof ContainerGraphStateStacksLarge || cs instanceof ContainerDeductionPuzzleState)
			return cs.container().index() == 0 ? List.of(SiteType.Cell, SiteType.Vertex, SiteType.Edge) : List.of(SiteType.Cell);
		if (cs instanceof ContainerFlatVertexState) return List.of(SiteType.Vertex);
		if (cs instanceof ContainerFlatEdgeState) return List.of(SiteType.Edge);
		return List.of(SiteType.Cell);
	}

	private static List<Object> containers(final Context c)
	{
		final List<Object> out = new ArrayList<>();
		final Game g = c.game();
		for (int i = 0; i < c.state().containerStates().length; ++i)
		{
			final ContainerState cs = c.state().containerStates()[i];
			final Container container = c.containers()[i];
			final Map<String, Object> m = obj("container", i, "name", container.name());
			if (i == 0 && !g.isDeductionPuzzle())
			{
				final Map<String, Object> empty = new LinkedHashMap<>();
				for (final SiteType type : siteTypes(cs))
					if (!c.topology().getGraphElements(type).isEmpty())
						empty.put(type.name(), list(cs.emptyRegion(type).sites()));
				put(m, "empty", empty);
				if (g.isBoardless())
					put(m, "playable", list(IntStream.range(0, container.numSites()).filter(cs::isPlayable).toArray()));
			}
			for (final SiteType type : siteTypes(cs))
			{
				final int from = i == 0 ? 0 : c.sitesFrom()[i];
				final int count = i == 0 ? c.topology().getGraphElements(type).size() : container.numSites();
				final List<Object> found = new ArrayList<>();
				for (int site = from; site < from + count; ++site)
				{
					if (g.isDeductionPuzzle())
					{
						final BitSet values = cs.values(type, site);
						found.add(obj("site", site, "resolved", cs.isResolved(site, type), "values", list(values.stream().toArray())));
						continue;
					}
					final int size = g.isStacking() ? cs.sizeStack(site, type) : 1;
					for (int level = 0; level < size; ++level)
					{
						final int who = cs.who(site, level, type), what = cs.what(site, level, type);
						final int number = cs.count(site, type), local = cs.state(site, level, type);
						final int rotation = cs.rotation(site, level, type), value = cs.value(site, level, type);
						final Map<String, Object> hidden = g.hiddenInformation() ? hidden(c, cs, site, level, type) : Map.of();
						if (!g.isStacking() && who == 0 && what == 0 && number == 0 && local == 0 && rotation == 0
								&& value == 0 && hidden.isEmpty())
							continue;
						final Map<String, Object> e = obj("site", site, "level", level, "who", who, "what", what,
							"count", number, "state", local, "rotation", rotation, "value", value);
						if (!hidden.isEmpty()) put(e, "hidden", hidden);
						found.add(e);
					}
				}
				if (!found.isEmpty()) put(m, type.name(), found);
			}
			out.add(m);
		}
		return out;
	}

	/** For each kind of hidden information, the players it is hidden from. */
	private static Map<String, Object> hidden(final Context c, final ContainerState cs, final int site, final int level,
			final SiteType type)
	{
		final int n = c.game().players().count();
		final Map<String, Object> m = new LinkedHashMap<>();
		final List<List<Object>> flags = List.of(
			playersWhere(n, p -> cs.isHidden(p, site, level, type)),
			playersWhere(n, p -> cs.isHiddenWhat(p, site, level, type)),
			playersWhere(n, p -> cs.isHiddenWho(p, site, level, type)),
			playersWhere(n, p -> cs.isHiddenState(p, site, level, type)),
			playersWhere(n, p -> cs.isHiddenRotation(p, site, level, type)),
			playersWhere(n, p -> cs.isHiddenValue(p, site, level, type)),
			playersWhere(n, p -> cs.isHiddenCount(p, site, level, type)));
		final String[] names = {"all", "what", "who", "state", "rotation", "value", "count"};
		for (int i = 0; i < names.length; ++i)
			if (!flags.get(i).isEmpty()) m.put(names[i], flags.get(i));
		return m;
	}

	//------------------------------------------------------------------------- Moves

	/**
	 * Does something on copies of the context, which is left as it was. Copies share the notes of past moves with
	 * the original, so those are put back.
	 */
	private static <T> T onCopy(final Context context, final Supplier<T> work)
	{
		final TIntObjectMap<TIntObjectMap<String>> notes = context.state().getNotes();
		if (notes == null) return work.get();
		final TIntObjectMap<TIntObjectMap<String>> kept = new TIntObjectHashMap<>();
		for (final int move : notes.keys()) kept.put(move, new TIntObjectHashMap<>(notes.get(move)));
		final T result = work.get();
		notes.putAll(kept);
		return result;
	}

	/** The move as a recording would hold it, consequences included. */
	private static Move resolve(final Context context, final Move move)
	{
		return onCopy(context, () -> move.getMoveWithConsequences(context));
	}

	/** A legal move as it was generated. The text follows when its consequences are known. */
	static Map<String, Object> legal(final Move m)
	{
		return obj("move", "", "from", m.from(), "to", m.to(), "levelFrom", m.levelFrom(), "levelTo", m.levelTo(),
			"fromType", String.valueOf(m.fromType()), "toType", String.valueOf(m.toType()), "mover", m.mover());
	}

	static boolean isSimultaneous(final Context context)
	{
		return context.currentInstanceContext().game().mode().mode() == ModeType.Simultaneous;
	}

	/** For each active player, the places of that player's moves in the legal list, or -1 (a pass) if there are none. */
	static List<List<Integer>> byPlayer(final Context context, final List<Move> legal)
	{
		final List<List<Integer>> out = new ArrayList<>();
		for (int p = 1; p <= context.game().players().count(); ++p)
		{
			final List<Integer> own = new ArrayList<>();
			for (int i = 0; i < legal.size(); ++i) if (legal.get(i).mover() == p) own.add(i);
			if (own.isEmpty()) own.add(-1);
			if (context.active(p)) out.add(own);
		}
		return out;
	}

	/** Joins one move per player into a single turn, as Java's simultaneous model does. */
	static Move combine(final Context context, final List<Move> legal, final List<Integer> chosen)
	{
		final List<Action> actions = new ArrayList<>();
		final List<Moves> after = new ArrayList<>();
		for (final int i : chosen)
		{
			if (i < 0)
			{
				final Action pass = new ActionPass(true);
				pass.setDecision(true);
				actions.add(new Move(pass));
				continue;
			}
			final Move part = new Move(legal.get(i).actions());
			actions.add(part);
			for (final Moves then : legal.get(i).then()) (then.applyAfterAllMoves() ? after : part.then()).add(then);
		}
		final Move combined = new Move(actions);
		combined.setMover(context.game().players().count() + 1);
		combined.then().addAll(after);
		return combined;
	}

	/** Finds one move per player that together have these actions. Returns their places, or null. */
	static List<Integer> findCombined(final Context context, final List<Move> legal, final List<Action> wanted)
	{
		final List<List<Integer>> players = byPlayer(context, legal);
		final int[] at = new int[players.size()];
		while (true)
		{
			final List<Integer> chosen = new ArrayList<>(at.length);
			for (int p = 0; p < at.length; ++p) chosen.add(players.get(p).get(at[p]));
			if (resolve(context, combine(context, legal, chosen)).actions().equals(wanted)) return chosen;
			int p = at.length - 1;
			while (p >= 0 && ++at[p] == players.get(p).size()) at[p--] = 0;
			if (p < 0) return null;
		}
	}

	//------------------------------------------------------------------------- Driving

	private static String commit() throws Exception
	{
		final String ludii = Objects.requireNonNullElse(System.getenv("LUDII"), "/Users/ezuk/Documents/GitHub/Ludii");
		final Process p = new ProcessBuilder("git", "-C", ludii, "rev-parse", "HEAD").start();
		final String out = new String(p.getInputStream().readAllBytes(), StandardCharsets.UTF_8).trim();
		if (p.waitFor() != 0) throw new IOException("Cannot read the commit of " + ludii);
		return out;
	}

	private static String fnv(final String text)
	{
		long h = 0xcbf29ce484222325L;
		for (final byte b : text.getBytes(StandardCharsets.UTF_8)) h = (h ^ (b & 0xff)) * 0x100000001b3L;
		return String.format("%016x", h);
	}

	/** One game being traced. */
	static final class Run
	{
		final String source;
		final Game game;
		final Trial trial;
		final Context context;

		/** The legal moves of the current turn, the same with their consequences, and the text of those. */
		final List<Move> legal = new ArrayList<>(), resolved = new ArrayList<>();
		final List<String> texts = new ArrayList<>();

		/** Moves that the recording writes differently. */
		int differently = 0;

		Run(final Path lud, final String name, final String label) throws IOException
		{
			source = Games.text(lud, name);
			game = Games.compile(source, Games.choice(lud, name, label));
			trial = new Trial(game);
			context = new Context(game, trial);
		}

		/** Starts the game from this random state and returns the header. */
		Map<String, Object> start(final String name, final String label, final RandomProviderDefaultState state,
				final Object... policy) throws Exception
		{
			context.rng().restoreState(state);
			sharedRng().restoreState(state);
			game.start(context);
			endSimulation(context);
			final Map<String, Object> header = obj("kind", "header", "v", 1, "engine", commit(), "game", name,
				"choice", label, "source", fnv(source), "rng", bytes(state.getState()), "players", game.players().count());
			for (int i = 0; i < policy.length; i += 2) put(header, (String) policy[i], policy[i + 1]);
			put(header, "randomMap", hasRandomMap(game) ? true : null);
			put(header, "setup", movesSince(0));
			return header;
		}

		/** Whether a named region of the game is picked by chance. Of a match only the first game is known at the start. */
		private static boolean hasRandomMap(final Game game)
		{
			if (game.hasSubgames()) return hasRandomMap(game.instances()[0].getGame());
			for (final Regions named : game.equipment().regions())
				if (named.region() != null)
					for (final RegionFunction region : named.region())
						if ((region.gameFlags(game) & GameType.Stochastic) != 0) return true;
			return false;
		}

		List<Object> movesSince(final int from)
		{
			final List<Object> out = new ArrayList<>();
			for (int i = from; i < trial.numMoves(); ++i) out.add(trial.getMove(i).toTrialFormat(null));
			return out;
		}

		void findLegal()
		{
			legal.clear();
			game.moves(context).moves().forEach(legal::add);
		}

		/** Starts a turn line: everything known before a move is chosen. */
		Map<String, Object> turn()
		{
			final Map<String, Object> m = position("turn");
			resolved.clear();
			texts.clear();
			// Applying a move, even on a copy, can change the levels it holds. So all moves are described first.
			final List<Map<String, Object>> described = new ArrayList<>();
			for (final Move move : legal) described.add(legal(move));
			for (int i = 0; i < legal.size(); ++i)
			{
				resolved.add(resolve(context, legal.get(i)));
				texts.add(resolved.getLast().toTrialFormat(null));
				put(described.get(i), "move", texts.getLast());
			}
			put(m, "legal", described);
			return m;
		}

		/** Applies the move and completes the turn line, which the caller writes. */
		void apply(final Map<String, Object> turn, final Object index, final String applied, final Move move)
		{
			final int before = trial.numMoves();
			final Move result = game.apply(context, move);
			endSimulation(context);
			put(turn, "index", index);
			put(turn, "applied", applied);
			put(turn, "result", result.toTrialFormat(null));
			if (trial.numMoves() != before + 1) put(turn, "added", movesSince(before));
		}

		/** A line with the position as it is now. */
		Map<String, Object> position(final String kind)
		{
			final Map<String, Object> m = obj("kind", kind, "n", trial.numMoves());
			state(context, m);
			put(m, "rng", rng(context));
			return m;
		}

		void end(final Writer out, final Object... extra) throws IOException
		{
			final Map<String, Object> m = position("end");
			for (int i = 0; i < extra.length; i += 2) put(m, (String) extra[i], extra[i + 1]);
			line(out, m);
		}
	}

	private static void replay(final Run run, final Writer out, final String name, final String label, final Path file)
			throws Exception
	{
		final Game game = run.game;
		final Trial trial = run.trial;
		final Context context = run.context;
		final MatchRecord record = MatchRecord.loadMatchRecordFromTextFile(file.toFile(), game);
		final Trial loaded = record.trial();
		final List<Move> moves = loaded.generateCompleteMovesList();
		final TIntArrayList counts = loaded.auxilTrialData().legalMovesHistorySizes();
		final List<String> lines = Files.readAllLines(file);
		final List<String> texts = lines.stream().filter(l -> l.startsWith("Move=")).map(l -> l.substring(5)).toList();
		if (texts.size() != moves.size()) throw new Diverged("unreadable move lines");
		final Map<String, Object> header = run.start(name, label, record.rngState(), "policy", "replay");
		check(run, texts, 0, header);
		line(out, header);
		final int init = context.currentInstanceContext().trial().numInitialPlacementMoves();
		final String setup = "numInitialPlacementMoves=";
		if (lines.stream().anyMatch(l -> l.startsWith(setup) && !l.equals(setup + trial.numInitialPlacementMoves())))
			throw new Diverged("number of setup moves is " + trial.numInitialPlacementMoves());
		// The recording of a simulation also counts the moves after the last one: none.
		final int turns = moves.size() - init + (game.isSimulationMoveGame() ? 1 : 0);
		if (counts.size() != turns)
			throw new Diverged("there are " + counts.size() + " numbers of legal moves, expected " + turns);

		while (trial.numMoves() < moves.size())
		{
			final int idx = trial.numMoves();
			if (trial.over()) throw new Diverged("over too early");
			run.findLegal();
			final List<Move> legal = run.legal;
			if (legal.size() != counts.getQuick(idx - init))
				throw new Diverged("number of legal moves is " + legal.size() + ", recorded " + counts.getQuick(idx - init));

			final Map<String, Object> turn = run.turn();
			final Move recorded = moves.get(idx);
			final List<Action> wanted = resolve(context, recorded).actions();
			Object index = null;
			Move pick = null;
			if (isSimultaneous(context))
			{
				final List<Integer> chosen = findCombined(context, legal, wanted);
				if (chosen != null) pick = combine(context, legal, chosen);
				index = chosen;
			}
			else
			{
				// Java's test takes any move with the same actions, and it ignores some fields such as the level of
				// a removal. So a move written like the recorded one is preferred: exactly, then as older versions did.
				int best = -1;
				for (int i = 0; i < legal.size() && best < 2; ++i)
				{
					if (!run.resolved.get(i).actions().equals(wanted)) continue;
					final String got = run.texts.get(i);
					final int rank = got.equals(texts.get(idx)) ? 2 : sameText(got, texts.get(idx)) ? 1 : 0;
					if (rank > best) { pick = legal.get(i); index = i; best = rank; }
				}
				if (pick == null && recorded.isPass() && legal.isEmpty()) pick = recorded;
			}
			if (pick == null) throw new Diverged("no legal move matches the recorded one");
			run.apply(turn, index, resolve(context, pick).toTrialFormat(null), pick);
			check(run, texts, idx, turn);
			line(out, turn);
		}

		if (trial.over() != (loaded.status() != null)) throw new Diverged("status");
		if (trial.over() && trial.status().winner() != loaded.status().winner()) throw new Diverged("winner");
		if (trial.over() && trial.status().endType() != loaded.status().endType()) throw new Diverged("end type");
		if (!Arrays.equals(trial.ranking(), loaded.ranking())) throw new Diverged("ranking");
		run.end(out);
	}

	/** Fields that older recordings lack, and fields that only they have. */
	private static final Set<String> NEWER = Set.of("heading.state", "heading.oriented", "heading.edge", "Remove.type"),
		OLDER = Set.of("heading.levelMin", "heading.levelMax", "Add.level");

	/** Whether a move is written as the recording has it, apart from those fields. Fields that both have must agree. */
	private static boolean sameText(final String got, final String recorded)
	{
		if (got.equals(recorded)) return true;
		final String[] a = got.split("[\\[\\]:,]+"), b = recorded.split("[\\[\\]:,]+");
		String part = "heading";
		int i = 0, j = 0;
		while (i < a.length || j < b.length)
		{
			final String x = i < a.length ? a[i] : "", y = j < b.length ? b[j] : "";
			final String keyX = x.split("=")[0], keyY = y.split("=")[0];
			if (x.equals(y))
			{
				if (x.equals("actions=")) part = "";
				else if (!x.contains("=") && !part.equals("heading")) part = x;
				++i;
				++j;
			}
			else if (keyX.equals(keyY)) return false;
			else if (NEWER.contains(part + "." + keyX)) ++i;
			else if (OLDER.contains(part + "." + keyY)) ++j;
			else return false;
		}
		return true;
	}

	/** Compares the moves added since "from" with the recording's text. Moves written differently go in the line. */
	private static void check(final Run run, final List<String> texts, final int from, final Map<String, Object> line)
			throws Diverged
	{
		int differently = 0;
		for (int i = from; i < run.trial.numMoves(); ++i)
		{
			if (i >= texts.size()) throw new Diverged("more moves than recorded");
			final String got = run.trial.getMove(i).toTrialFormat(null);
			if (!sameText(got, texts.get(i))) throw new Diverged("move " + i + " is " + got + ", recorded " + texts.get(i));
			if (!got.equals(texts.get(i))) ++differently;
		}
		if (differently > 0) put(line, "recorded", new ArrayList<>(texts.subList(from, run.trial.numMoves())));
		run.differently += differently;
	}

	/**
	 * A simulation ends when nothing changes any more, which can be at its start. Java's simulation model sets this
	 * outside Game.apply.
	 */
	static void endSimulation(final Context context)
	{
		if (context.game().isSimulationMoveGame() && !context.trial().over() && context.game().moves(context).moves().isEmpty())
			context.trial().setStatus(new Status(0));
	}

	private static void play(final Run run, final Writer out, final String name, final String label, final long seed,
			final int cap, final String policy) throws Exception
	{
		final Game game = run.game;
		final Trial trial = run.trial;
		final Context context = run.context;
		int iterations = 0;
		final String[] values = policy.startsWith("values:") ? policy.substring(7).split(",") : null;
		final String[] choices = policy.startsWith("choices:") ? policy.substring(8).split(" ") : null;
		if (policy.startsWith("uct:")) iterations = Integer.parseInt(policy.substring(4));
		else if (values == null && choices == null && !policy.equals("random")) throw new IllegalArgumentException("Unknown policy " + policy);

		// UCT cannot search every kind of game. Those are played at random and the header says so.
		MCTS[] players = null;
		String fallback = null;
		if (iterations > 0)
		{
			if (game.isDeductionPuzzle() || game.isSimulationMoveGame() || !MCTS.createUCT().supportsGame(game))
				fallback = "random";
			else
			{
				players = new MCTS[game.players().count() + 1];
				for (int p = 1; p < players.length; ++p)
				{
					players[p] = MCTS.createUCT();
					players[p].initAI(game, p);
				}
			}
		}
		line(out, run.start(name, label, (RandomProviderDefaultState) new SplitMix64(seed).saveState(),
			"policy", policy, "fallback", fallback, "seed", seed, "cap", cap));

		// The chooser has its own generator, so choosing never changes the game's.
		final SplitMix64 chooser = new SplitMix64(~seed);
		int turns = 0;
		boolean stuck = false;
		while (!trial.over() && turns < cap && (values == null || turns < values.length)
				&& (choices == null || turns < choices.length))
		{
			run.findLegal();
			if (run.legal.isEmpty())
			{
				// Java's model ends a game without players when it stands still.
				if (game.isSimulationMoveGame()) trial.setStatus(new Status(0));
				else stuck = true;
				break;
			}
			final Map<String, Object> turn = run.turn();
			if (isSimultaneous(context))
			{
				final List<Integer> chosen = new ArrayList<>();
				if (choices != null) for (final String place : choices[turns].split(",")) chosen.add(Integer.valueOf(place));
				else for (final List<Integer> own : byPlayer(context, run.legal)) chosen.add(own.get(below(chooser, own.size())));
				final Move move = combine(context, run.legal, chosen);
				run.apply(turn, chosen, resolve(context, move).toTrialFormat(null), move);
			}
			else
			{
				final int i = game.isSimulationMoveGame() ? 0 : values != null ? settling(run, values[turns])
					: choices != null ? Integer.parseInt(choices[turns])
					: players == null ? below(chooser, run.legal.size())
					: search(players, run, iterations, chooser.nextLong());
				run.apply(turn, i, run.texts.get(i), run.legal.get(i));
			}
			line(out, turn);
			++turns;
		}
		final boolean capped = !trial.over() && !stuck;
		// Looking for moves can change the position, and our engine has done it by now.
		if (capped) run.findLegal();
		run.end(out, "turns", turns, "capped", capped ? true : null, "stuck", stuck ? true : null);
		if (players != null)
			for (int p = 1; p < players.length; ++p) players[p].closeAI();
	}

	/** The index of the legal move that sets a puzzle's variable to a value, both written "site=value". */
	private static int settling(final Run run, final String pair)
	{
		final String[] p = pair.split("=");
		for (int i = 0; i < run.legal.size(); ++i)
			if (run.legal.get(i).from() == Integer.parseInt(p[0]) && run.texts.get(i).contains("[Set:") && run.texts.get(i).contains(",value=" + p[1] + ","))
				return i;
		throw new IllegalStateException("No legal move sets " + pair);
	}

	/** Numbers for the threads of a search, far above those Java gives out. */
	private static final long FIRST_THREAD = 1L << 40;

	static int below(final SplitMix64 rng, final int n)
	{
		return (int) Long.remainderUnsigned(rng.nextLong(), n);
	}

	/** The index of the move Ludii's UCT player picks. The game and its random state are left as they were. */
	private static int search(final MCTS[] players, final Run run, final int iterations, final long seed)
			throws Exception
	{
		final Context context = run.context;
		final int player = context.state().playerToAgent(context.state().mover());
		final MCTS ai = players[player];
		final RandomProviderDefaultState kept = (RandomProviderDefaultState) context.rng().saveState();
		seed(ai, player, seed);
		final Move found = onCopy(context, () -> ai.selectAction(run.game, new Context(context), -1, iterations, -1));
		context.rng().restoreState(kept);
		final int i = run.texts.indexOf(resolve(context, found).toTrialFormat(null));
		if (i < 0) throw new IllegalStateException("UCT chose a move that is not legal");
		return i;
	}

	/**
	 * Seeds the randomness a search uses: the generator shared by copied contexts, and the thread-local generator
	 * of this thread and of the player's search thread. Java adds the number of the thread to each step of the
	 * latter, and that number depends on what ran before, so both threads get a fixed one. Unsafe is reached by
	 * reflection, which needs no JVM flags.
	 */
	private static void seed(final MCTS ai, final int player, final long seed) throws Exception
	{
		sharedRng().restoreState(new SplitMix64(seed).saveState());

		final Class<?> type = Class.forName("sun.misc.Unsafe");
		final Field instance = type.getDeclaredField("theUnsafe");
		instance.setAccessible(true);
		final Object unsafe = instance.get(null);
		final Method offset = type.getMethod("objectFieldOffset", Field.class);
		final Object seedAt = offset.invoke(unsafe, Thread.class.getDeclaredField("threadLocalRandomSeed"));
		final Object numberAt = offset.invoke(unsafe, Thread.class.getDeclaredField("tid"));
		final Method putLong = type.getMethod("putLong", Object.class, long.class, long.class);
		final LongFunction<Callable<Object>> set = number -> () ->
		{
			ThreadLocalRandom.current();
			putLong.invoke(unsafe, Thread.currentThread(), numberAt, number);
			return putLong.invoke(unsafe, Thread.currentThread(), seedAt, seed);
		};
		set.apply(FIRST_THREAD).call();
		final Field pool = MCTS.class.getDeclaredField("threadPool");
		pool.setAccessible(true);
		((ExecutorService) pool.get(ai)).submit(set.apply(FIRST_THREAD + player)).get();
	}

	//------------------------------------------------------------------------- Jobs

	/** Runs one job and returns a one-line report that starts with OK, DIVERGE or ERROR. */
	private static String job(final String[] a)
	{
		final boolean replaying = a.length == 6 && a[0].equals("replay");
		if (!replaying && !(a.length == 8 && a[0].equals("play"))) return "ERROR bad arguments " + String.join(" ", a);
		final Path out = Paths.get(a[a.length - 1]);
		final String what = a[0] + " " + a[2] + " [" + a[3] + "] " + out;
		try
		{
			if (out.getParent() != null) Files.createDirectories(out.getParent());
			try (Writer w = Files.newBufferedWriter(out, StandardCharsets.UTF_8))
			{
				Run run = null;
				try
				{
					run = new Run(Paths.get(a[1]), a[2], a[3]);
					if (replaying) replay(run, w, a[2], a[3], Paths.get(a[4]));
					else play(run, w, a[2], a[3], Long.parseLong(a[4]), Integer.parseInt(a[5]), a[6]);
					return "OK " + run.trial.numMoves() + " " + what
						+ (run.differently > 0 ? ": " + run.differently + " moves written differently" : "");
				}
				catch (final Diverged e)
				{
					line(w, obj("kind", "diverge", "n", run.trial.numMoves(), "why", e.getMessage()));
					return "DIVERGE " + what + ": " + e.getMessage();
				}
				catch (final Throwable e)
				{
					// Messages can hold object addresses, so the file keeps only the class.
					line(w, obj("kind", "error", "n", run == null ? null : run.trial.numMoves(),
						"error", e.getClass().getSimpleName()));
					e.printStackTrace();
					return "ERROR " + what + ": " + e;
				}
			}
		}
		catch (final IOException e)
		{
			return "ERROR " + what + ": " + e;
		}
	}

	/**
	 * Does a job on a new thread. Ludii marks a thread while it looks for threats or for moves that are left, and
	 * a game that crashes there leaves the mark for all later games of the thread.
	 */
	static String onItsOwn(final String[] job) throws InterruptedException
	{
		final String[] result = new String[1];
		final Thread thread = new Thread(() -> result[0] = job(job));
		thread.start();
		thread.join();
		return result[0];
	}

	public static void main(final String[] a) throws Exception
	{
		final PrintStream report = System.out;
		System.setOut(new PrintStream(OutputStream.nullOutputStream()));
		final List<String[]> jobs = new ArrayList<>();
		if (a.length == 4 && a[0].equals("batch"))
		{
			final List<String> lines = Files.readAllLines(Paths.get(a[1])).stream().filter(l -> !l.isBlank()).toList();
			for (int i = Integer.parseInt(a[2]); i < lines.size(); i += Integer.parseInt(a[3]))
				jobs.add(lines.get(i).split("\t"));
		}
		else jobs.add(a);
		boolean failed = false;
		for (final String[] job : jobs)
		{
			final String result = onItsOwn(job);
			failed |= !result.startsWith("OK");
			report.println(result);
		}
		System.exit(failed ? 1 : 0);
	}
}
