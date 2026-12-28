import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import java.util.function.Supplier;
import java.util.stream.*;

import game.Game;
import game.equipment.component.Component;
import game.equipment.container.Container;
import game.equipment.container.board.Track;
import game.types.board.SiteType;
import game.types.play.ModeType;
import game.types.state.GameType;
import other.context.Context;
import other.state.State;
import other.state.container.ContainerState;
import other.state.owned.Owned;
import other.state.puzzle.ContainerDeductionPuzzleState;
import other.state.puzzle.ContainerDeductionPuzzleStateLarge;
import other.state.track.OnTrackIndices;
import other.topology.Cell;
import other.trial.Trial;

/**
 * Applies seeded random operations to the Java state of real games and records what can be seen.
 *
 *   StateProbe LUD_DIR OUT_DIR SEQUENCES OPS SEED [GAME ...]     (GAME may end in "|CHOICE LABEL")
 *   StateProbe LUD_DIR --survey OUT [PART PARTS]    (records how Java stores each game and choice)
 *
 * One file per game. A survey file holds, per game and choice of options, "game NAME", "choice LABEL",
 * the layout lines and then "storage", "owned" and "predicates" lines; "match" for matches of several
 * games. Its last line is "end CHOICES". A game's file has, in order:
 *   layout KEY VALUES...     what the storage is made from
 *   q QUERY...               the observables, numbered from 0 in this order
 *   seq                      starts a sequence on a fresh state, followed by its initial values
 *   op NAME ARGS...          an operation; "r N" is what it returned
 *   v QUERY VALUE            an observable that changed; "!" where Java throws
 *   H STATE FULL STORED      Java's stateHash, fullHash and storedState
 *   threw CLASS              the operation threw, which ends the sequence
 *   end SEQUENCES STEPS      the last line
 * One sequence more than asked for comes first. It is not random: it goes past the end of every table
 * of hashes. The sample in fixtures/state was made with "1 60 1296" for SEQUENCES OPS SEED.
 */
public class StateProbe
{
	/** Games covering every combination of storage and optional fields that the finished games have. */
	static final String[] GAMES =
	{
		"board/space/line/Tic-Tac-Toe",
		"board/war/replacement/checkmate/chess/Chess",
		"board/space/line/Gomoku",
		"board/war/leaping/diagonal/English Draughts",
		"board/sow/two_rows/Oware",
		"board/sow/two_rows/O An Quan",
		"board/sow/two_rows/Laomuzhu",
		"dominoes/Block",
		"board/war/replacement/checkmate/chess/Kriegspiel (Chess)",
		"board/war/replacement/eliminate/target/L'attaque",
		"board/war/replacement/eliminate/all/Battleships",
		"board/war/replacement/checkmate/chess/Chex",
		"board/space/connection/Trax",
		"board/space/line/Andantino",
		"board/space/blocking/Pentomino",
		"board/hunt/Komikan",
		"board/war/replacement/eliminate/all/Surakarta",
		"math/hand/Morra",
		"board/war/custodial/Ludus Latrunculorum",
		"experimental/Mutant Y^3",
		"experimental/Tri-It-Out",
		"experimental/Faraday",
		"puzzle/deduction/Sudoku",
		"puzzle/deduction/Slitherlink",
		"puzzle/deduction/Kakuro",
		"puzzle/deduction/Magic Hexagon",
		"experimental/graph_theory/CrossGeo",
		"board/hunt/Sher Bakar",
		"board/race/escape/Romavoa",
		"board/race/escape/Bargese",
		"board/race/reach/Patol",
		"board/war/replacement/eliminate/all/Aj Sayil",
		"board/sow/two_rows/Ceelkoqyuqkoqiji",
		"board/space/connection/Bipartisan Y",
		"board/space/line/Ringo",
		"puzzle/planning/Minesweeper",
		"board/war/replacement/eliminate/target/Kriegsspiel",
		"board/war/direction/linear/Fanorona",
		"board/race/reach/Ashere",
		"board/space/group/Vigilance",
		// One for each remaining combination of storage, ownership and stored fields.
		"board/hunt/Demala Diviyan Keliya",
		"board/hunt/Jeu de Renard",
		"board/race/escape/Baralie",
		"board/space/line/Quixo",
		"board/space/territory/Residuel",
		"board/sow/three_rows/Selus",
		"board/space/connection/Spire",
		"board/race/escape/Pahada Keliya",
		"board/race/fill/Tablan",
		"board/space/line/Tic-Tac-Die",
		"board/space/group/Abande",
		"board/race/escape/Ghingskoot",
		"experimental/graph_theory/Ciri Amber",
		"board/space/connection/Resolve",
		"board/space/blocking/Ex Nihilo",
		"board/hunt/Merimueng-rimueng",
		"board/war/replacement/eliminate/all/Triple Tangle",
		"board/space/blocking/Pong Hau K'i",
		"board/sow/four_rows/Misoro Tsoro",
		"board/space/connection/ConHex",
		"board/space/line/Gobblet Gobblers",
		"board/space/territory/SupplierSabotage",
		"board/war/replacement/checkmate/chaturanga/Rumi Shatranj",
		"board/war/replacement/checkmate/chaturanga/Shatranj al-Kabir",
		"experimental/Polypods",
		"board/space/group/Brood",
		"board/space/line/Callanish",
		"board/war/replacement/eliminate/all/MensaSpiel",
		"experimental/Netted",
		"experimental/The SmallHolder",
		"math/So Long Sucker",
		"board/race/fill/Cascades",
		"math/nim/Fibonacci Nim",
		"board/race/reach/Setichch",
		"board/race/reach/Sneakthrough",
		"board/race/reach/There and Back",
		"board/sow/two_rows/Adidada",
		"board/space/connection/Bide",
		"board/space/line/Plotto",
		"board/space/territory/Paintscape",
		"board/war/replacement/eliminate/all/Tank Tactics",
		"board/war/replacement/eliminate/target/Ploy",
		"board/space/blocking/Banqi",
		"board/war/leaping/lines/Pasang",
		"board/war/leaping/orthogonal/Fenix",
		"board/war/replacement/checkmate/chess/Beirut Chess",
		"board/war/replacement/checkmate/xiangqi/Loop Xiangqi",
		"experimental/OffShore",
		"experimental/Watershed",
		"puzzle/deduction/Futoshiki",
		"puzzle/planning/Chase",
		"puzzle/planning/Monty Hall Problem",
		"board/hunt/Sher Bakr",
		"board/race/reach/Geister",
		"board/race/reach/Murus Gallicus",
		"board/space/line/Quarto",
		"board/space/territory/Phantom Go",
		"board/war/replacement/checkmate/chess/Nodal Chess",
		"board/war/replacement/eliminate/target/Mini Wars",
		"board/war/replacement/eliminate/target/Shogun",
		"experimental/Ecosys",
		"experimental/Or Thella",
		"board/race/escape/Thaayam",
		"board/race/reach/Tsaydithl",
		"board/war/leaping/lines/Dablot Prejjesne",
		"experimental/Zombego",
		"math/Mastermind",
		// Storage that only options lead to, and games without a player to move.
		"puzzle/deduction/Latin Square|option Board Size/32x32",
		"puzzle/deduction/Tridoku",
		"board/war/leaping/diagonal/Lasca|option Board/Lasca",
		"board/war/replacement/eliminate/all/Sig (Mauritania)|option Players/10",
		"board/war/replacement/eliminate/target/Mini Wars|option Fog of War/On",
		"experimental/Zombego|option Rulesets/Stratego Style with Zombies",
		"simulation/Game of Life",
		"math/hand/Rock-Paper-Scissors",
	};

	static boolean flag(final Game game, final long bit)
	{
		return (game.gameFlags() & bit) != 0;
	}

	static String flags(final Game g)
	{
		final List<String> f = new ArrayList<>();
		final BiAdd add = (on, name) -> { if (on) f.add(name); };
		add.add(flag(g, GameType.Cell), "cell");
		add.add(flag(g, GameType.Vertex), "vertex");
		add.add(flag(g, GameType.Edge), "edge");
		add.add(flag(g, GameType.Graph), "graph");
		add.add(flag(g, GameType.Stacking), "stacking");
		add.add(g.hasCard(), "card");
		add.add(g.board().largeStack(), "large_stack");
		add.add(flag(g, GameType.Count), "count");
		add.add(g.requiresLocalState(), "local_state");
		add.add(g.requiresRotation(), "rotation");
		add.add(g.requiresPieceValue(), "piece_value");
		add.add(g.hiddenInformation(), "hidden");
		add.add(g.isBoardless(), "boardless");
		add.add(g.isDeductionPuzzle(), "puzzle");
		add.add(g.usesPendingValues(), "pending");
		add.add(g.requiresBet(), "bet");
		add.add(g.requiresVisited(), "visited");
		add.add(g.hasSequenceCapture(), "sequence_capture");
		add.add(g.usesVote(), "vote");
		add.add(g.usesValueMap(), "value_map");
		add.add(g.requiresTeams(), "team");
		add.add(g.usesRememberingValues(), "remembering");
		add.add(flag(g, GameType.HashScores), "scores");
		add.add(g.mode().mode() == ModeType.Simulation, "simulation");
		return String.join(" ", f);
	}

	interface BiAdd
	{
		void add(boolean on, String name);
	}

	static boolean looping(final Game g)
	{
		return g.hasTrack() && g.hasInternalLoopInTrack();
	}

	static String join(final IntStream values)
	{
		return values.mapToObj(Integer::toString).collect(Collectors.joining(" "));
	}

	static void layout(final PrintStream out, final Game g, final Context context)
	{
		out.println("layout players " + g.players().count());
		for (final Container c : g.equipment().containers())
			out.println("layout container " + c.numSites() + " " + g.equipment().sitesFrom()[c.index()] + " "
				+ (c.isHand() ? 1 : 0));
		final var board = g.board().topology();
		out.println("layout board " + board.cells().size() + " " + board.vertices().size() + " " + board.edges().size()
			+ " " + g.equipment().totalDefaultSites());
		final Component[] components = g.equipment().components();
		out.println("layout owners " + join(IntStream.range(0, components.length)
			.map(i -> components[i] == null ? 0 : components[i].owner())));
		out.println("layout flags " + flags(g));
		out.println("layout limits " + g.maxCount() + " " + g.maximalLocalStates() + " " + g.maximalRotationStates()
			+ " " + g.maximalValue());
		if (g.isBoardless())
		{
			for (final Cell cell : board.cells())
				out.println("layout adjacent " + cell.index() + " "
					+ join(cell.adjacent().stream().mapToInt(a -> a.index())));
			out.println("layout centre " + board.centre(SiteType.Cell).get(0).index());
		}
		if (looping(g))
			for (final Track t : g.board().tracks())
				out.println("layout track " + join(Arrays.stream(t.elems()).mapToInt(e -> e.site)));
		if (g.hasHandDice())
			out.println("layout dice " + join(g.handDice().stream().mapToInt(d -> d.numLocs())));
		if (g.rules().phases() != null)
			out.println("layout phases " + join(IntStream.range(0, g.players().count() + 1)
				.map(p -> p == 0 ? 0 : context.state().currentPhase(p))));
		if (g.isDeductionPuzzle())
		{
			final var b = g.board();
			out.println("layout ranges " + b.cellRange().min(context) + " " + b.cellRange().max(context) + " "
				+ b.vertexRange().min(context) + " " + b.vertexRange().max(context) + " "
				+ b.edgeRange().min(context) + " " + b.edgeRange().max(context));
		}
	}

	// ------------------------------------------------------------------------

	static final String[] FIELDS = { "what", "who", "state", "rotation", "value" };
	static final String[] KINDS = { "cell", "vertex", "edge" };
	static final String[] SECRETS = { "all", "what", "who", "state", "count", "rotation", "value" };

	static SiteType kind(final String k)
	{
		return k.equals("cell") ? SiteType.Cell : k.equals("vertex") ? SiteType.Vertex
			: k.equals("edge") ? SiteType.Edge : null;
	}

	/** The sites that operations and queries concentrate on, per container and kind. */
	static final class Sites
	{
		final int[][][] hot;
		final int[][] size;

		Sites(final Game g, final Random rng)
		{
			final Container[] containers = g.equipment().containers();
			hot = new int[containers.length][3][];
			size = new int[containers.length][3];
			final var board = g.board().topology();
			for (int c = 0; c < containers.length; ++c)
				for (int k = 0; k < 3; ++k)
				{
					final int first = k == 0 ? g.equipment().sitesFrom()[c] : 0;
					final int n = c == 0
						? (k == 0 ? board.cells().size() : k == 1 ? board.vertices().size() : board.edges().size())
						: (k == 0 ? containers[c].numSites() : 0);
					size[c][k] = n;
					final LinkedHashSet<Integer> set = new LinkedHashSet<>();
					if (n > 0)
					{
						if (c == 0 && g.isBoardless())
						{
							final int centre = board.centre(SiteType.Cell).get(0).index();
							set.add(centre);
							for (final var a : board.cells().get(centre).adjacent())
								if (set.size() < 4)
									set.add(a.index());
						}
						while (set.size() < Math.min(n, c == 0 ? 6 : 3))
							set.add(first + rng.nextInt(n));
						set.add(first + n - 1);
					}
					hot[c][k] = set.stream().mapToInt(Integer::intValue).toArray();
				}
			// Some boards have no cells: borrow numbers from the vertices for calls that name one.
			if (hot[0][0].length == 0)
				hot[0][0] = hot[0][1].length > 0 ? hot[0][1] : hot[0][2];
		}
	}

	static game.functions.range.Range range(final Game g, final String kind)
	{
		return kind.equals("cell") ? g.board().cellRange()
			: kind.equals("vertex") ? g.board().vertexRange() : g.board().edgeRange();
	}

	/** Kinds that actions can name for a container. */
	static List<String> kinds(final Game g, final int c)
	{
		final List<String> k = new ArrayList<>();
		if (c != 0)
			return List.of("cell");
		if (g.isDeductionPuzzle())
			return List.of(KINDS);
		// Only types that the board has: Java's flat sets would quietly grow for others.
		final var board = g.board().topology();
		if (g.isGraphGame())
		{
			if (flag(g, GameType.Cell) && !board.cells().isEmpty()) k.add("cell");
			if (flag(g, GameType.Vertex)) k.add("vertex");
			if (flag(g, GameType.Edge)) k.add("edge");
		}
		if (k.isEmpty())
			k.add(flag(g, GameType.Vertex) && !flag(g, GameType.Cell) ? "vertex"
				: flag(g, GameType.Edge) && !flag(g, GameType.Cell) ? "edge" : "cell");
		return k;
	}

	static List<String> queries(final Game g, final Sites sites)
	{
		final List<String> q = new ArrayList<>();
		final int players = g.players().count();
		final Container[] containers = g.equipment().containers();
		final boolean stacking = g.isStacking();
		final boolean puzzle = g.isDeductionPuzzle();
		for (int c = 0; c < containers.length; ++c)
		{
			for (int k = 0; k < 3; ++k)
			{
				final String kind = KINDS[k];
				// A container answers for every kind, so each is asked at the cell sites too.
				final int[] here = sites.size[c][k] > 0 ? sites.hot[c][k] : sites.hot[c][0];
				final boolean own = k == 0 || (c == 0 && sites.size[c][k] > 0);
				if (!own)
					continue;
				q.add("e " + c + " " + kind);
				for (final int s : here)
				{
					for (final String f : FIELDS)
						q.add("g " + c + " " + f + " " + kind + " " + s);
					for (final String f : new String[] { "count", "size", "empty" })
						q.add("g " + c + " " + f + " " + kind + " " + s);
				}
				if (stacking)
					for (int i = 0; i < Math.min(3, here.length); ++i)
						for (int level = 0; level < 6; ++level)
							for (final String f : FIELDS)
								q.add("l " + c + " " + f + " " + kind + " " + here[i] + " " + level);
				if (g.hiddenInformation())
					for (int i = 0; i < Math.min(2, here.length); ++i)
						for (int level = 0; level < (stacking ? 3 : 1); ++level)
							for (int p = 1; p <= players; ++p)
								for (final String secret : SECRETS)
									q.add("h " + c + " " + kind + " " + here[i] + " " + level + " " + p + " " + secret);
				if (puzzle && c == 0)
					for (int i = 0; i < Math.min(4, here.length); ++i)
					{
						q.add("d " + c + " " + kind + " " + here[i] + " " + (range(g, kind).max(null) + 1));
						q.add("resolved " + c + " " + kind + " " + here[i]);
					}
			}
			if (g.isBoardless() && c == 0)
				for (int s = 0; s < sites.size[0][0]; ++s)
					q.add("p " + c + " " + s);
			else
				for (final int s : sites.hot[c][0])
					q.add("p " + c + " " + s);
			// Questions with no site type, and hands asked about types they do not have.
			for (final String kind : c == 0 ? new String[] { "none" } : new String[] { "none", "vertex", "edge" })
			{
				for (final String f : FIELDS)
					q.add("g " + c + " " + f + " " + kind + " " + sites.hot[c][0][0]);
				for (final String f : new String[] { "count", "size", "empty" })
					q.add("g " + c + " " + f + " " + kind + " " + sites.hot[c][0][0]);
			}
			// Sites and levels that do not exist. Java throws for most of them.
			final int first = g.equipment().sitesFrom()[c], beyond = first + Math.max(1, sites.size[c][0]);
			for (final String f : new String[] { "what", "count", "size", "empty" })
				for (final int s : new int[] { first - 1, beyond, beyond + 200 })
					q.add("g " + c + " " + f + " cell " + s);
			if (stacking)
				for (final String f : FIELDS)
					q.add("l " + c + " " + f + " cell " + sites.hot[c][0][0] + " 40");
		}
		for (final String s : new String[] { "mover", "next", "prev", "counter", "temp", "pending", "ispending", "pot",
			"allequal", "passes", "numturn", "sameturn", "trump", "decided", "votes", "propositions", "remember",
			"names", "dominoes", "toremove", "changed" })
			q.add("s " + s);
		for (int p = 1; p <= players; ++p)
			for (final String s : new String[] { "active", "triggered", "stalemated", "amount", "phase", "value",
				"order", "original", "agent", "team" })
				q.add("s " + s + " " + p);
		if (g.hasHandDice())
			for (int i = 0; i < g.handDice().size(); ++i)
			{
				q.add("s sum " + i);
				q.add("s die " + i);
			}
		for (final String name : NAMES)
		{
			q.add("s named " + name);
			q.add("s mapvalue " + name);
		}
		for (int p = 1; p <= players; ++p)
			q.add("s note 1 " + p);
		for (int i = 0; i < Math.min(4, sites.hot[0][0].length); ++i)
			q.add("s visited " + sites.hot[0][0][i]);
		for (int p = 0; p <= players + 1; ++p)
		{
			q.add("o " + p);
			for (final int comp : owned(g, p))
			{
				q.add("oc " + p + " " + comp);
				q.add("op " + p + " " + comp);
				if (stacking)
					for (int i = 0; i < Math.min(2, sites.hot[0][0].length); ++i)
						q.add("ol " + p + " " + comp + " " + sites.hot[0][0][i]);
			}
		}
		if (looping(g))
			for (int t = 0; t < g.board().tracks().size(); ++t)
			{
				for (int w = 1; w < Math.min(4, g.equipment().components().length); ++w)
					q.add("t " + t + " " + w);
				for (int i = 0; i < 3; ++i)
					q.add("tl " + t + " " + g.board().tracks().get(t).elems()[i].site + " " + i);
			}
		return q;
	}

	/**
	 * Names whose hashes land in different, and in equal, buckets of a small HashMap. Twelve at most,
	 * so that the map never grows: its order then does not depend on its history.
	 */
	static final String[] NAMES = { "a", "q", "Alpha", "Kills", "b", "Moves", "r", "Zz", "n1", "n2", "n6", "n8" };

	static int[] owned(final Game g, final int player)
	{
		final Component[] components = g.equipment().components();
		return IntStream.range(1, components.length).filter(i -> components[i].owner() == player).toArray();
	}

	static String list(final gnu.trove.list.array.TIntArrayList l)
	{
		return l.size() == 0 ? "-" : join(Arrays.stream(l.toArray())).replace(' ', ',');
	}

	static String text(final String s)
	{
		return s == null ? "-" : s.isEmpty() ? "-" : s;
	}

	static String read(final Context context, final String[] a)
	{
		final State state = context.state();
		final Game game = context.game();
		switch (a[0])
		{
			case "g":
			{
				final ContainerState cs = state.containerStates()[num(a[1])];
				final int s = num(a[4]);
				final SiteType t = kind(a[3]);
				switch (a[2])
				{
					case "what": return "" + cs.what(s, t);
					case "who": return "" + cs.who(s, t);
					case "state": return "" + cs.state(s, t);
					case "rotation": return "" + cs.rotation(s, t);
					case "value": return "" + cs.value(s, t);
					case "count": return "" + cs.count(s, t);
					case "size": return "" + cs.sizeStack(s, t);
					case "empty": return "" + (cs.isEmpty(s, t) ? 1 : 0);
					default: throw new IllegalStateException(a[2]);
				}
			}
			case "l":
			{
				final ContainerState cs = state.containerStates()[num(a[1])];
				final int s = num(a[4]), l = num(a[5]);
				final SiteType t = kind(a[3]);
				switch (a[2])
				{
					case "what": return "" + cs.what(s, l, t);
					case "who": return "" + cs.who(s, l, t);
					case "state": return "" + cs.state(s, l, t);
					case "rotation": return "" + cs.rotation(s, l, t);
					case "value": return "" + cs.value(s, l, t);
					default: throw new IllegalStateException(a[2]);
				}
			}
			case "e":
			{
				final ContainerState cs = state.containerStates()[num(a[1])];
				final int[] sites = cs.emptyRegion(kind(a[2])).sites();
				return sites.length == 0 ? "-" : join(Arrays.stream(sites)).replace(' ', ',');
			}
			case "p":
				return state.containerStates()[num(a[1])].isPlayable(num(a[2])) ? "1" : "0";
			case "h":
			{
				final ContainerState cs = state.containerStates()[num(a[1])];
				final SiteType t = kind(a[2]);
				final int s = num(a[3]), l = num(a[4]), p = num(a[5]);
				final boolean on;
				switch (a[6])
				{
					case "all": on = cs.isHidden(p, s, l, t); break;
					case "what": on = cs.isHiddenWhat(p, s, l, t); break;
					case "who": on = cs.isHiddenWho(p, s, l, t); break;
					case "state": on = cs.isHiddenState(p, s, l, t); break;
					case "count": on = cs.isHiddenCount(p, s, l, t); break;
					case "rotation": on = cs.isHiddenRotation(p, s, l, t); break;
					default: on = cs.isHiddenValue(p, s, l, t); break;
				}
				return on ? "1" : "0";
			}
			case "d":
			{
				final ContainerState cs = state.containerStates()[num(a[1])];
				final List<String> values = new ArrayList<>();
				// Java reads on into the next variable past the last value, so stop there.
				for (int v = 0; v < num(a[4]); ++v)
					if (cs.bit(num(a[3]), v, kind(a[2])))
						values.add("" + v);
				return text(String.join(",", values));
			}
			case "resolved":
				return state.containerStates()[num(a[1])].isResolved(num(a[3]), kind(a[2])) ? "1" : "0";
			case "o":
				return list(state.owned().sites(num(a[1])));
			case "oc":
				return list(state.owned().sites(num(a[1]), num(a[2])));
			case "op":
				return text(state.owned().positions(num(a[1]), num(a[2])).stream()
					.map(x -> x.site() + ":" + x.level()).collect(Collectors.joining(",")));
			case "ol":
				return list(state.owned().levels(num(a[1]), num(a[2]), num(a[3])));
			case "t":
			{
				final OnTrackIndices t = state.onTrackIndices();
				final int track = num(a[1]), what = num(a[2]);
				final StringBuilder b = new StringBuilder();
				final var where = t.indicesWithWhat(track, what);
				for (int i = 0; i < where.size(); ++i)
					b.append(i == 0 ? "" : ",").append(where.getQuick(i)).append(':')
						.append(t.whats(track, what, where.getQuick(i)));
				return text(b.toString());
			}
			case "tl":
			{
				final OnTrackIndices t = state.onTrackIndices();
				final var all = t.locToIndex(num(a[1]), num(a[2]));
				final var after = t.locToIndexFrom(num(a[1]), num(a[2]), num(a[3]));
				return (all == null ? "-" : list(new gnu.trove.list.array.TIntArrayList(all.toArray()))) + "/"
					+ (after == null ? "-" : list(new gnu.trove.list.array.TIntArrayList(after.toArray())));
			}
			case "s":
				return scalar(context, a);
			default:
				throw new IllegalStateException(a[0]);
		}
	}

	static String scalar(final Context context, final String[] a)
	{
		final State s = context.state();
		final int p = a.length > 2 && !a[1].equals("named") && !a[1].equals("mapvalue") ? num(a[2]) : 0;
		switch (a[1])
		{
			case "mover": return "" + s.mover();
			case "next": return "" + s.next();
			case "prev": return "" + s.prev();
			case "counter": return "" + s.counter();
			case "temp": return "" + s.temp();
			case "pending":
			{
				if (s.pendingValues() == null)
					return "-";
				final int[] values = s.pendingValues().toArray();
				Arrays.sort(values);
				return values.length == 0 ? "-" : join(Arrays.stream(values)).replace(' ', ',');
			}
			case "ispending": return s.isPending() ? "1" : "0";
			case "pot": return "" + s.pot();
			case "allequal": return s.isDiceAllEqual() ? "1" : "0";
			case "passes": return "" + s.numConsecutivesPasses();
			case "numturn": return "" + s.numTurn();
			case "sameturn": return "" + s.numTurnSamePlayer();
			case "trump": return "" + s.trumpSuit();
			case "decided": return "" + s.isDecided();
			case "votes": return s.votes() == null ? "-" : list(s.votes());
			case "propositions": return s.propositions() == null ? "-" : list(s.propositions());
			case "remember": return list(new gnu.trove.list.array.TIntArrayList(s.rememberingValues().toArray()));
			case "names":
				return s.mapRememberingValues() == null ? "-" : text(String.join(",", s.mapRememberingValues().keySet()));
			case "named":
			{
				final var l = s.mapRememberingValues() == null ? null : s.mapRememberingValues().get(a[2]);
				return l == null ? "-" : list(new gnu.trove.list.array.TIntArrayList(l.toArray()));
			}
			case "mapvalue": return "" + (s.getValueMap() == null ? -1 : s.getValue(a[2]));
			case "note": return text(s.getNote(num(a[2]), num(a[3])));
			case "dominoes":
				return s.remainingDominoes() == null ? "-"
					: list(new gnu.trove.list.array.TIntArrayList(s.remainingDominoes().toArray()));
			case "toremove": return s.sitesToRemove() == null ? "-" : list(s.sitesToRemove());
			case "changed": return s.orderHasChanged() ? "1" : "0";
			case "active": return context.active(p) ? "1" : "0";
			case "triggered": return s.isTriggered("", p) ? "1" : "0";
			case "stalemated": return s.isStalemated(p) ? "1" : "0";
			case "amount": return "" + s.amount(p);
			case "phase": return "" + s.currentPhase(p);
			case "value": return "" + s.getValue(p);
			case "order": return "" + s.currentPlayerOrder(p);
			case "original": return "" + s.originalPlayerOrder(p);
			case "agent": return "" + s.playerToAgent(p);
			case "team": return "" + s.getTeam(p);
			case "sum": return "" + s.sumDice(p);
			case "die": return join(Arrays.stream(s.currentDice(p))).replace(' ', ',');
			case "visited": return s.visited() != null && s.isVisited(p) ? "1" : "0";
			default: throw new IllegalStateException(a[1]);
		}
	}

	static int num(final String s)
	{
		return Integer.parseInt(s);
	}

	// ------------------------------------------------------------------------

	/** Chooses and applies random operations. */
	static final class Ops
	{
		final Game game;
		final Sites sites;
		final Random rng;
		final int players, components;
		final boolean stacking, puzzle, large;
		/** Operations that put back what an earlier one changed, so that positions come up again. */
		final Deque<String> undo = new ArrayDeque<>();
		/**
		 * Whether this sequence copies states. A large stack that got a piece below its top can show
		 * leftovers, which Java's copies lose, so a sequence either copies or does that.
		 */
		final boolean copies;

		Ops(final Game game, final Sites sites, final Random rng)
		{
			this.game = game;
			this.sites = sites;
			this.rng = rng;
			players = game.players().count();
			components = game.equipment().components().length;
			stacking = game.isStacking();
			puzzle = game.isDeductionPuzzle();
			large = game.board().largeStack() || game.hasCard();
			copies = !large || rng.nextBoolean();
		}

		int in(final int low, final int high)
		{
			return high <= low ? low : low + rng.nextInt(high - low + 1);
		}

		/** -1 (leave alone) or a value up to the limit, favouring small ones. */
		int field(final int high)
		{
			final int roll = rng.nextInt(10);
			return roll < 3 ? -1 : roll < 5 ? 0 : in(0, Math.max(0, high));
		}

		<T> T pick(final List<T> list)
		{
			return list.get(rng.nextInt(list.size()));
		}

		int site(final int c, final String kind)
		{
			final int k = kind.equals("vertex") ? 1 : kind.equals("edge") ? 2 : 0;
			final int[] hot = sites.hot[c][sites.size[c][k] > 0 ? k : 0];
			final int[] range = sites.size[c][k] > 0 ? sites.hot[c][k] : hot;
			if (rng.nextInt(8) == 0 && sites.size[c][k] > 0)
				return (k == 0 ? game.equipment().sitesFrom()[c] : 0) + rng.nextInt(sites.size[c][k]);
			return range[rng.nextInt(Math.min(range.length, rng.nextBoolean() ? 2 : range.length))];
		}

		int container()
		{
			return rng.nextInt(3) == 0 ? rng.nextInt(game.equipment().containers().length) : 0;
		}

		/** Whether calls that only take a cell number can be made on a container. */
		boolean hasCells(final int c)
		{
			return sites.size[c][0] > 0;
		}

		String site()
		{
			final int c = container();
			final String kind = pick(kinds(game, c));
			return c + " " + kind + " " + site(c, kind);
		}

		/** The largest component number a container can store. */
		int whats(final int c)
		{
			final boolean hand = game.equipment().containers()[c].isHand();
			return stacking || hand || game.requiresItemIndices() ? components - 1 : players;
		}

		String piece(final int c)
		{
			return in(0, whats(c)) + " " + in(0, players + 1);
		}

		/** A field the game may not store: then only "leave alone" or 0 are accepted. */
		int optional(final boolean stored, final int high)
		{
			return stored ? field(high) : rng.nextBoolean() ? -1 : 0;
		}

		String attributes(final int c)
		{
			final boolean hand = game.equipment().containers()[c].isHand();
			return optional(stacking || hand || game.requiresLocalState(), game.maximalLocalStates()) + " "
				+ optional(game.requiresRotation(), game.maximalRotationStates()) + " "
				+ optional(game.requiresPieceValue(), value());
		}

		/** The largest value to try: now and then the largest that Java stores. */
		int value()
		{
			return rng.nextInt(6) == 0 ? game.maximalValue() : Math.min(game.maximalValue(), 40);
		}

		int count()
		{
			return game.requiresCount() ? field(game.maxCount()) : rng.nextInt(3) - 1;
		}

		String change(final int c)
		{
			return field(players + 1) + " " + field(whats(c)) + " " + count() + " " + attributes(c);
		}

		int level()
		{
			return rng.nextInt(12) == 0 ? in(5, 8) : rng.nextInt(5);
		}

		String container_op()
		{
			if (puzzle && rng.nextInt(10) < 7)
			{
				final String kind = pick(List.of(KINDS));
				final int var = site(0, kind);
				final var range = range(game, kind);
				final int max = range.max(null);
				final int value = in(range.min(null), max);
				switch (rng.nextInt(4))
				{
					case 0: return "decide 0 " + kind + " " + var + " " + value;
					case 1: return "reset 0 " + kind + " " + var + " " + in(0, max + 1);
					default: return "toggle 0 " + kind + " " + var + " " + value;
				}
			}
			final int roll = rng.nextInt(100);
			if (puzzle)
				return roll < 50 ? "empty " + site() + " " + rng.nextInt(2) : "rem " + site();
			final int c = container();
			final String kind = pick(kinds(game, c));
			final String here = c + " " + kind + " " + site(c, kind);
			final int cell = site(c, "cell");
			// Calls that take a cell number.
			final boolean cellCall = stacking ? roll >= 66 && roll < 70 || roll >= 72 && roll < 80
				: roll >= 60 && roll < 72;
			if (cellCall && !hasCells(c))
				return "rem " + here;
			if (roll < 22)
				return "set " + (rng.nextInt(20) == 0 ? c + " none " + site(c, kinds(game, c).get(0)) : here) + " "
					+ change(c);
			if (stacking)
			{
				if (roll < 34) return "addp " + here + " " + piece(c) + " " + in(0, game.maximalLocalStates()) + " "
					+ in(0, Math.max(0, game.maximalRotationStates())) + " " + in(0, 20);
				if (roll < 40) return "add " + here + " " + piece(c);
				if (roll < 52) return "insert " + here + " " + level() + " " + piece(c) + " " + attributes(c);
				if (roll < 58) return "rem " + here;
				if (roll < 66) return "remat " + here + " " + level();
				if (roll < 70) return "remc " + c + " " + cell + " " + level();
				// Large stacks cannot be restarted once removed, so that ends a sequence before long.
				if (roll < 72 && (!large || rng.nextInt(20) == 0)) return "remstack " + here;
				if (roll < 80) return "setl " + c + " " + cell + " " + level() + " " + change(c);
			}
			else
			{
				if (roll < 45) return "set " + here + " " + change(c);
				if (roll < 55) return "rem " + here;
				if (roll < 60) return "remat " + here + " " + level();
				if (roll < 66) return "setcount " + c + " " + cell + " " + count();
				if (roll < 72)
					return "setvalue " + c + " " + cell + " "
						+ optional(game.requiresPieceValue(), value());
				if (roll < 74) return "remstack " + here;
				// Calls meant for stacks: a flat site ignores them, or their level.
				if (roll < 75) return "add " + here + " " + piece(c);
				if (roll < 76) return "insert " + here + " " + level() + " " + piece(c) + " 0 0 0";
				final List<String> kinds = kinds(game, c);
				if (roll < 78 && (kinds.contains("cell") || kinds.size() == 1))
				{
					final int only = site(c, kinds.contains("cell") ? "cell" : kinds.get(0));
					return rng.nextBoolean() ? "remc " + c + " " + only + " " + level()
						: "setl " + c + " " + only + " " + level() + " " + change(c);
				}
			}
			if (roll < 86) return "empty " + here + " " + rng.nextInt(2);
			if (game.isBoardless() && roll < 90) return "playable 0 " + site(0, "cell") + " " + rng.nextInt(2);
			if (game.hiddenInformation())
				return "hide " + here + " " + level() % 3 + " " + in(1, players) + " "
					+ SECRETS[rng.nextInt(SECRETS.length)] + " " + rng.nextInt(2);
			return "set " + here + " " + change(c);
		}

		String owned_op()
		{
			final List<Integer> with = new ArrayList<>();
			for (int p = 0; p <= players + 1; ++p)
				if (owned(game, p).length > 0)
					with.add(p);
			if (with.isEmpty())
				return null;
			final int p = pick(with);
			final int[] mine = owned(game, p);
			final int comp = mine[rng.nextInt(mine.length)];
			final String kind = pick(kinds(game, 0));
			final int c = rng.nextInt(4) == 0 ? container() : 0;
			final int s = hasCells(c) ? site(c, "cell") : site(0, kind);
			final int site = kind.equals("cell") ? s : site(0, kind);
			final int level = stacking ? rng.nextInt(4) : 0;
			final int roll = rng.nextInt(100);
			final String head = p + " " + comp + " " + site + " ";
			if (roll < 25) return "oadd " + head + "-1 " + kind;
			if (roll < 55) return "oadd " + head + level + " " + kind;
			if (roll < 68) return "orem " + head + "-1 " + (rng.nextInt(5) == 0 ? "none" : kind);
			if (roll < 90) return "oremat " + head + level + " " + (rng.nextInt(5) == 0 ? "none" : kind);
			return "oremq " + head + level + " " + kind;
		}

		String state_op()
		{
			final int p = in(1, players);
			final int board = sites.hot[0][0][rng.nextInt(Math.min(4, sites.hot[0][0].length))];
			final String name = NAMES[rng.nextInt(NAMES.length)];
			final int total = game.equipment().totalDefaultSites();
			final int roll = rng.nextInt(40);
			// Simulations may have no players at all.
			if (players == 0 && (roll < 7 || roll == 14 || roll == 15 || roll == 18 || roll > 37))
				return "countup";
			switch (roll)
			{
				case 0: return "mover " + p;
				case 1: return "next " + p;
				case 2: return "prev " + in(0, players);
				case 3: return "active " + p + " " + rng.nextInt(2);
				case 4: return "trigger " + p + " " + rng.nextInt(2);
				case 5: return rng.nextInt(5) == 0 ? "cleartriggers" : "stalemate " + p + " " + rng.nextInt(2);
				case 6: return rng.nextInt(5) == 0 ? "clearstalemates" : "inactive";
				case 7:
				{
					final int count = stacking ? 1 : Math.max(1, game.maxCount());
					return "temp " + (rng.nextBoolean() ? in(-1, 3) : in(-5, total * count - 1));
				}
				case 8:
				case 9: return "pending " + (rng.nextBoolean() ? in(-1, 3) : in(0, total + 4));
				case 10: return game.usesPendingValues() ? "unpend " + in(0, 3) : "countup";
				case 11:
					if (!game.usesPendingValues())
						return "countdown";
					return rng.nextBoolean() ? "reboot" : "restore " + in(0, 3) + " " + in(0, total + 4);
				case 12: return "pot " + in(0, 100);
				case 13: return "trump " + in(-1, 4);
				case 14: return game.requiresBet() ? "amount " + p + " " + in(0, 100) : "counter " + in(-1, 50);
				case 15: return game.rules().phases() != null ? "phase " + p + " " + in(0, game.rules().phases().length - 1) : "countup";
				case 16: return "value " + p + " " + in(-1, 100);
				case 17: return game.usesValueMap() ? "mapvalue " + name + " " + in(-1, 100) : "countdown";
				case 18: return game.usesNote() ? "note 1 " + p + " " + name : "countup";
				case 19: return game.requiresVisited() ? (rng.nextInt(6) == 0 ? "clearvisited" : (rng.nextBoolean() ? "visit " : "unvisit ") + board) : "pot 1";
				case 20: return game.hasSequenceCapture() ? (rng.nextInt(6) == 0 ? "cleartoremove" : (rng.nextInt(3) == 0 ? "keep " : "toremove ") + board) : "pot 2";
				case 21: return game.requiresTeams() ? "team " + p + " " + in(1, players) : "pot 3";
				case 22: return players > 1 ? "swap " + p + " " + (p % players + 1) : "pot 4";
				case 23: return "numturn " + in(1, 100);
				case 24: return rng.nextInt(8) == 0 ? "sameturn0" : "sameturn";
				case 25: return rng.nextInt(8) == 0 ? "pass 0" : "pass 1";
				case 26: return game.hasHandDice() ? "sumdice " + in(1, 6) + " " + rng.nextInt(game.handDice().size()) : "pot 5";
				case 27:
				{
					if (!game.hasHandDice())
						return "pot 6";
					final int hand = rng.nextInt(game.handDice().size());
					return "die " + in(0, 6) + " " + rng.nextInt(game.handDice().get(hand).numLocs()) + " " + hand;
				}
				case 28: return "allequal " + rng.nextInt(2);
				case 29: return game.usesVote() ? "vote " + in(0, 5) : "pot 7";
				case 30: return game.usesVote() ? (rng.nextInt(6) == 0 ? "clearvotes" : "propose " + in(0, 5)) : "pot 8";
				case 31: return game.usesVote() ? "decided " + in(-1, 5) : "pot 9";
				case 32: return "remember " + in(0, 4);
				case 33: return "forget " + in(0, 4);
				case 34: return game.usesRememberingValues() ? "rememberin " + name + " " + in(0, 3) : "remember " + in(0, 4);
				case 35: return game.usesRememberingValues() ? "forgetin " + name + " " + in(0, 3) : "forget " + in(0, 4);
				case 36: return flag(game, GameType.HashScores)
					? "score " + p + " " + (rng.nextInt(4) == 0 ? in(-2100, 2100) : in(-2, 5)) : "pot 10";
				case 37: return "store";
				case 38: return "mover " + p;
				default: return "next " + p;
			}
		}

		/** Notes how to put back what an operation is about to change. */
		void noteUndo(final State state, final String[] a)
		{
			final boolean flat = !stacking && !puzzle;
			if (a[0].equals("set") && flat && !a[2].equals("none"))
			{
				final ContainerState cs = state.containerStates()[num(a[1])];
				final int s = num(a[3]);
				final SiteType t = kind(a[2]);
				undo.push(String.join(" ", a[0], a[1], a[2], a[3]) + " " + cs.who(s, t) + " " + cs.what(s, t) + " "
					+ cs.count(s, t) + " " + cs.state(s, t) + " " + cs.rotation(s, t) + " " + cs.value(s, t));
			}
			else if (a[0].equals("add") || a[0].equals("addp"))
				undo.push("rem " + a[1] + " " + a[2] + " " + a[3]);
			else if (a[0].equals("hide"))
				undo.push("hide " + String.join(" ", Arrays.copyOfRange(a, 1, 7)) + " " + (a[7].equals("1") ? 0 : 1));
			else if (a[0].equals("swap"))
				undo.push(String.join(" ", a));
		}

		/** Whether an operation would put a piece below the top of a stack. */
		static boolean buries(final State state, final String[] a)
		{
			return a[0].equals("insert")
				&& num(a[4]) < state.containerStates()[num(a[1])].sizeStack(num(a[3]), kind(a[2]));
		}

		/** Counts up past every point where Java's hash tables start over. */
		List<String> sweep()
		{
			final List<String> ops = new ArrayList<>();
			ops.addAll(Collections.nCopies(50, "sameturn"));
			ops.add("sameturn0");
			ops.addAll(Collections.nCopies(6 * players + 6, "pass 1"));
			ops.add("pass 0");
			final int total = game.equipment().totalDefaultSites();
			for (final int first : new int[] { 0, Math.max(0, total - 4) })
				for (int value = first; value < first + 12; ++value)
					ops.addAll(List.of("pending " + value, "pending " + value));
			for (int temp = -5; temp < Math.min(total, 20); ++temp)
				ops.add("temp " + temp);
			ops.add("temp -1");
			if (flag(game, GameType.HashScores))
				for (final int near : new int[] { -2048, -1024, 0, 1024, 2048 })
					for (int score = near - 3; score <= near + 3; ++score)
						ops.add("score 1 " + score);
			return ops;
		}

		String choose(final boolean canBack, final boolean canFork)
		{
			final int roll = rng.nextInt(100);
			if (!undo.isEmpty() && rng.nextInt(6) == 0) return undo.pop();
			if (roll < 3 && canFork && copies) return "fork";
			if (roll < 5 && canBack) return "back";
			if (roll < 55) return container_op();
			if (roll < 75 && !puzzle)
			{
				final String o = owned_op();
				if (o != null)
					return o;
			}
			if (roll < 80 && looping(game))
			{
				final int t = rng.nextInt(game.board().tracks().size());
				final int length = game.board().tracks().get(t).elems().length;
				return (rng.nextBoolean() ? "tadd " : "trem ") + t + " " + in(1, Math.min(3, components - 1)) + " "
					+ in(1, 3) + " " + rng.nextInt(Math.min(length, rng.nextBoolean() ? 4 : length));
			}
			return state_op();
		}
	}

	/** Applies one operation and returns what it returned, or null. */
	static String apply(final Context context, final String[] a)
	{
		final State s = context.state();
		final Game g = context.game();
		switch (a[0])
		{
			case "set": s.containerStates()[num(a[1])].setSite(s, num(a[3]), num(a[4]), num(a[5]), num(a[6]), num(a[7]),
				num(a[8]), num(a[9]), kind(a[2])); return null;
			case "setl": s.containerStates()[num(a[1])].setSite(s, num(a[2]), num(a[3]), num(a[4]), num(a[5]), num(a[6]),
				num(a[7]), num(a[8]), num(a[9])); return null;
			case "add": s.containerStates()[num(a[1])].addItemGeneric(s, num(a[3]), num(a[4]), num(a[5]), g, kind(a[2]));
				return null;
			case "addp": s.containerStates()[num(a[1])].addItemGeneric(s, num(a[3]), num(a[4]), num(a[5]), num(a[6]),
				num(a[7]), num(a[8]), g, kind(a[2])); return null;
			case "insert": s.containerStates()[num(a[1])].insert(s, kind(a[2]), num(a[3]), num(a[4]), num(a[5]), num(a[6]),
				num(a[7]), num(a[8]), num(a[9]), g); return null;
			case "rem": return "" + s.containerStates()[num(a[1])].remove(s, num(a[3]), kind(a[2]));
			case "remat": return "" + s.containerStates()[num(a[1])].remove(s, num(a[3]), num(a[4]), kind(a[2]));
			case "remc": return "" + s.containerStates()[num(a[1])].remove(s, num(a[2]), num(a[3]));
			case "remstack": s.containerStates()[num(a[1])].removeStackGeneric(s, num(a[3]), kind(a[2])); return null;
			case "setcount": s.containerStates()[num(a[1])].setCount(s, num(a[2]), num(a[3])); return null;
			case "setvalue": s.containerStates()[num(a[1])].setValueCell(s, num(a[2]), num(a[3])); return null;
			case "playable": s.containerStates()[num(a[1])].setPlayable(s, num(a[2]), a[3].equals("1")); return null;
			case "empty":
			{
				final ContainerState cs = s.containerStates()[num(a[1])];
				if (a[4].equals("1")) cs.addToEmpty(num(a[3]), kind(a[2]));
				else cs.removeFromEmpty(num(a[3]), kind(a[2]));
				return null;
			}
			case "hide":
			{
				final ContainerState cs = s.containerStates()[num(a[1])];
				final SiteType t = kind(a[2]);
				final int site = num(a[3]), level = num(a[4]), p = num(a[5]);
				final boolean on = a[7].equals("1");
				switch (a[6])
				{
					case "all": cs.setHidden(s, p, site, level, t, on); break;
					case "what": cs.setHiddenWhat(s, p, site, level, t, on); break;
					case "who": cs.setHiddenWho(s, p, site, level, t, on); break;
					case "state": cs.setHiddenState(s, p, site, level, t, on); break;
					case "count": cs.setHiddenCount(s, p, site, level, t, on); break;
					case "rotation": cs.setHiddenRotation(s, p, site, level, t, on); break;
					default: cs.setHiddenValue(s, p, site, level, t, on); break;
				}
				return null;
			}
			case "decide": s.containerStates()[num(a[1])].set(num(a[3]), num(a[4]), kind(a[2])); return null;
			case "toggle":
			case "reset":
			{
				final ContainerState cs = s.containerStates()[num(a[1])];
				final int var = num(a[3]), value = num(a[4]);
				final SiteType t = kind(a[2]);
				if (cs instanceof ContainerDeductionPuzzleState)
				{
					final ContainerDeductionPuzzleState p = (ContainerDeductionPuzzleState) cs;
					if (a[0].equals("reset")) p.resetVariable(t, var, value);
					else if (t == SiteType.Cell) p.toggleCells(var, value);
					else if (t == SiteType.Vertex) p.toggleVerts(var, value);
					else p.toggleEdges(var, value);
				}
				else
				{
					final ContainerDeductionPuzzleStateLarge p = (ContainerDeductionPuzzleStateLarge) cs;
					if (a[0].equals("reset")) p.resetVariable(t, var, value);
					else if (t == SiteType.Cell) p.toggleCells(var, value);
					else if (t == SiteType.Vertex) p.toggleVerts(var, value);
					else p.toggleEdges(var, value);
				}
				return null;
			}
			case "oadd":
				if (num(a[4]) < 0) s.owned().add(num(a[1]), num(a[2]), num(a[3]), kind(a[5]));
				else s.owned().add(num(a[1]), num(a[2]), num(a[3]), num(a[4]), kind(a[5]));
				return null;
			case "orem": s.owned().remove(num(a[1]), num(a[2]), num(a[3]), kind(a[5])); return null;
			case "oremat": s.owned().remove(num(a[1]), num(a[2]), num(a[3]), num(a[4]), kind(a[5])); return null;
			case "oremq": s.owned().removeNoUpdate(num(a[1]), num(a[2]), num(a[3]), num(a[4]), kind(a[5])); return null;
			case "tadd": s.onTrackIndices().add(num(a[1]), num(a[2]), num(a[3]), num(a[4])); return null;
			case "trem": s.onTrackIndices().remove(num(a[1]), num(a[2]), num(a[3]), num(a[4])); return null;
			case "mover": s.setMover(num(a[1])); return null;
			case "next": s.setNext(num(a[1])); return null;
			case "prev": s.setPrev(num(a[1])); return null;
			case "active": context.setActive(num(a[1]), a[2].equals("1")); return null;
			case "inactive": context.setAllInactive(); return null;
			case "trigger": s.triggers(num(a[1]), a[2].equals("1")); return null;
			case "cleartriggers": s.clearTriggers(); return null;
			case "stalemate": s.setStalemated(num(a[1]), a[2].equals("1")); return null;
			case "clearstalemates": s.clearStalemates(); return null;
			case "temp": s.setTemp(num(a[1])); return null;
			case "pending": s.setPending(num(a[1])); return null;
			case "unpend": s.removePendingValue(num(a[1])); return null;
			case "reboot": s.rebootPending(); return null;
			case "restore":
			{
				final gnu.trove.set.hash.TIntHashSet set = new gnu.trove.set.hash.TIntHashSet();
				set.add(num(a[1]));
				set.add(num(a[2]));
				s.restorePending(set);
				return null;
			}
			case "pot": s.setPot(num(a[1])); return null;
			case "trump": s.setTrumpSuit(num(a[1])); return null;
			case "amount": s.setAmount(num(a[1]), num(a[2])); return null;
			case "counter": s.setCounter(num(a[1])); return null;
			case "countup": s.incrCounter(); return null;
			case "countdown": s.decrCounter(); return null;
			case "phase": s.setPhase(num(a[1]), num(a[2])); return null;
			case "value": s.setValueForPlayer(num(a[1]), num(a[2])); return null;
			case "mapvalue": s.setValue(a[1], num(a[2])); return null;
			case "note": s.addNote(num(a[1]), num(a[2]), a[3]); return null;
			case "visit": s.visit(num(a[1])); return null;
			case "unvisit": s.unvisit(num(a[1])); return null;
			case "clearvisited": s.reInitVisited(); return null;
			case "toremove": s.addSitesToRemove(num(a[1])); return null;
			case "keep": s.removeSitesToRemove(num(a[1])); return null;
			case "cleartoremove": s.reInitCapturedPiece(); return null;
			case "team": s.setPlayerToTeam(num(a[1]), num(a[2])); return null;
			case "swap": s.swapPlayerOrder(num(a[1]), num(a[2])); return null;
			case "numturn": s.setNumTurn(num(a[1])); return null;
			case "sameturn": s.incrementNumTurnSamePlayer(); return null;
			case "sameturn0": s.reinitNumTurnSamePlayer(); return null;
			case "pass": s.updateNumConsecutivePasses(a[1].equals("1")); return null;
			case "sumdice": s.updateSumDice(num(a[1]), num(a[2])); return null;
			case "die": s.updateCurrentDice(num(a[1]), num(a[2]), num(a[3])); return null;
			case "allequal": s.setDiceAllEqual(a[1].equals("1")); return null;
			case "vote": s.votes().add(num(a[1])); return null;
			case "propose": s.propositions().add(num(a[1])); return null;
			case "clearvotes": s.clearVotes(); s.clearPropositions(); return null;
			case "decided": s.setIsDecided(num(a[1])); return null;
			case "remember": s.rememberingValues().add(num(a[1])); return null;
			case "forget": s.rememberingValues().remove(num(a[1])); return null;
			case "rememberin":
			{
				// get and put, as ActionRememberValue does: computeIfAbsent would order a bucket differently.
				main.collections.FastTIntArrayList l = s.mapRememberingValues().get(a[1]);
				if (l == null)
				{
					l = new main.collections.FastTIntArrayList();
					s.mapRememberingValues().put(a[1], l);
				}
				l.add(num(a[2]));
				return null;
			}
			case "forgetin":
			{
				final var l = s.mapRememberingValues().get(a[1]);
				if (l != null)
				{
					l.remove(num(a[2]));
					if (l.isEmpty())
						s.mapRememberingValues().remove(a[1]);
				}
				return null;
			}
			case "score": context.setScore(num(a[1]), num(a[2])); return null;
			case "store": s.storeCurrentState(s); return null;
			default: throw new IllegalStateException(a[0]);
		}
	}

	static void observe(final PrintStream out, final Context context, final List<String[]> queries, final String[] last)
	{
		for (int i = 0; i < queries.size(); ++i)
		{
			String value;
			try { value = read(context, queries.get(i)); }
			catch (final Throwable e) { value = "!"; }
			if (!value.equals(last[i]))
			{
				out.println("v " + i + " " + value);
				last[i] = value;
			}
		}
		out.println("H " + context.state().stateHash() + " " + context.state().fullHash() + " "
			+ context.state().storedState());
	}

	static void probe(final PrintStream out, final Game game, final int sequences, final int ops, final long seed)
	{
		final Random rng = new Random(seed);
		final Sites sites = new Sites(game, rng);
		final Context first = new Context(game, new Trial(game));
		first.reset();
		layout(out, game, first);
		final List<String> names = queries(game, sites);
		names.forEach(q -> out.println("q " + q));
		final List<String[]> queries = names.stream().map(q -> q.split(" ")).collect(Collectors.toList());
		int steps = 0;
		// The first sequence is the sweep.
		for (int sequence = 0; sequence <= sequences; ++sequence)
		{
			Context context = new Context(game, new Trial(game));
			context.reset();
			final Deque<Context> saved = new ArrayDeque<>();
			final Deque<String[]> seen = new ArrayDeque<>();
			String[] last = new String[queries.size()];
			out.println("seq");
			observe(out, context, queries, last);
			final Ops chooser = new Ops(game, sites, rng);
			final List<String> sweep = sequence == 0 ? chooser.sweep() : null;
			for (int n = 0; n < (sweep == null ? ops : sweep.size()); ++n)
			{
				final String op = sweep == null ? chooser.choose(!saved.isEmpty(), saved.size() < 3) : sweep.get(n);
				// A copy of a Java state shares the notes of each move with the original.
				if (op.startsWith("note ") && !saved.isEmpty())
					continue;
				if (chooser.large && chooser.copies && Ops.buries(context.state(), op.split(" ")))
					continue;
				if (rng.nextInt(4) == 0)
					chooser.noteUndo(context.state(), op.split(" "));
				if (op.equals("fork"))
				{
					final Context copy;
					try { copy = new Context(context); }
					catch (final Throwable e) { continue; }
					saved.push(context);
					seen.push(last.clone());
					context = copy;
					++steps;
					out.println("op fork");
				}
				else if (op.equals("back"))
				{
					context = saved.pop();
					last = seen.pop();
					++steps;
					out.println("op back");
				}
				else
				{
					++steps;
					out.println("op " + op);
					try
					{
						final String returned = apply(context, op.split(" "));
						if (returned != null)
							out.println("r " + returned);
					}
					catch (final NullPointerException e)
					{
						// Java has no stack to hide yet, or a graph state gets no site type. Either way
						// it throws before changing anything.
						if (!op.startsWith("hide ") && !op.contains(" none "))
						{
							out.println("threw NullPointerException");
							break;
						}
					}
					catch (final Throwable e)
					{
						out.println("threw " + e.getClass().getSimpleName());
						break;
					}
				}
				observe(out, context, queries, last);
			}
		}
		out.println("end " + (sequences + 1) + " " + steps);
	}

	/** What a layout should decide: the layout lines, then Java's classes and predicates. */
	static void survey(final PrintStream out, final Game g)
	{
		if (g.hasSubgames())
		{
			out.println("match");
			return;
		}
		final Context context = new Context(g, new Trial(g));
		context.reset();
		layout(out, g, context);
		out.println("storage " + Arrays.stream(context.state().containerStates())
			.map(cs -> cs.getClass().getSimpleName()).collect(Collectors.joining(" ")));
		out.println("owned " + context.state().owned().getClass().getSimpleName());
		out.println("predicates " + g.isStacking() + " " + g.requiresCount() + " " + g.requiresItemIndices());
	}

	public static void main(final String[] a) throws Exception
	{
		final Path lud = Paths.get(a[0]);
		if (a[1].equals("--survey"))
		{
			final PrintStream out = new PrintStream(new BufferedOutputStream(Files.newOutputStream(Paths.get(a[2]))),
				false, StandardCharsets.UTF_8);
			System.setOut(new PrintStream(OutputStream.nullOutputStream()));
			final int part = a.length > 3 ? num(a[3]) : 0, parts = a.length > 4 ? num(a[4]) : 1;
			final List<String> names = Games.names(lud);
			int count = 0;
			for (int i = part; i < names.size(); i += parts)
			{
				final String text = Games.text(lud, names.get(i));
				final List<Games.Choice> choices = new ArrayList<>(List.of(Games.DEFAULT));
				choices.addAll(Games.choices(Games.compile(text, Games.DEFAULT)));
				for (final Games.Choice choice : choices)
				{
					out.println("game " + names.get(i));
					out.println("choice " + choice.label());
					try { survey(out, Games.compile(text, choice)); }
					catch (final Throwable e) { out.println("failed " + e.getClass().getSimpleName()); }
					++count;
				}
			}
			out.println("end " + count);
			out.close();
			System.exit(0);
		}
		final Path dir = Paths.get(a[1]);
		Files.createDirectories(dir);
		final int sequences = num(a[2]), ops = num(a[3]);
		final long seed = Long.parseLong(a[4]);
		final String[] games = a.length > 5 ? Arrays.copyOfRange(a, 5, a.length) : GAMES;
		final PrintStream console = System.out;
		System.setOut(new PrintStream(OutputStream.nullOutputStream()));
		for (final String entry : games)
		{
			final String[] parts = entry.split("\\|");
			final String name = parts[0], label = parts.length > 1 ? parts[1] : "default";
			final String choice = parts.length > 1 ? ", " + label.replace('/', ' ') : "";
			final Path file = dir.resolve(name.substring(name.lastIndexOf('/') + 1) + choice + ".txt");
			try (PrintStream out = new PrintStream(new BufferedOutputStream(Files.newOutputStream(file)), false,
				StandardCharsets.UTF_8))
			{
				out.println("game " + entry);
				final Game game = Games.compile(Games.text(lud, name), Games.choice(lud, name, label));
				probe(out, game, sequences, ops, seed + entry.hashCode());
			}
			console.println("wrote " + file.getFileName());
		}
		System.exit(0);
	}
}
