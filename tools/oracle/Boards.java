import java.io.*;
import java.lang.reflect.Field;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import java.util.function.Consumer;
import java.util.function.Function;
import java.util.stream.*;

import game.Game;
import game.equipment.component.Component;
import game.equipment.component.tile.Path;
import game.equipment.container.Container;
import game.equipment.container.board.Track;
import game.types.board.RelationType;
import game.types.board.SiteType;
import game.types.board.StepType;
import game.util.directions.AbsoluteDirection;
import game.util.directions.CompassDirection;
import game.util.directions.DirectionFacing;
import game.util.graph.Graph;
import game.util.graph.GraphElement;
import game.util.graph.Radial;
import game.util.graph.Radials;
import game.util.graph.Step;
import game.util.graph.Trajectories;
import other.GameLoader;
import other.topology.Cell;
import other.topology.Edge;
import other.topology.Topology;
import other.topology.TopologyElement;
import other.topology.Vertex;

/**
 * Dumps the numbering and geometry of boards, containers, tracks and components.
 *
 * Boards one <lud dir> <game name> <choice label> <file>     full text of one game
 * Boards all <lud dir> <out dir> <shard> <shards>            out dir/boards-<shard>.tsv, one line per game and choice:
 *     game, choice label, then section=16 hex digits for every section, or "FAIL" and the exception.
 *     -Donly=<file> limits it to the games named in that file, one per line.
 * Boards text <equipment> <file>                             full text of a board that no game has
 * Boards texts <equipment file> <out file>                   one line for every line of the equipment file: the equipment,
 *     then its sections as above, or "FAIL" and the exception. Equipment is written as in (equipment {...}).
 * A match is dumped once for every round, and the label of each round after the first ends in " (round N)".
 *
 * Coordinates come from Math.sin and Math.cos, which HotSpot replaces with faster ones that can differ in the last bit
 * from StrictMath and between processors. Boards refuses to run until they equal StrictMath: use tools/oracle/boards.sh,
 * or pass java the options in STRICT.
 *
 * TEXT FORMAT. UTF-8. Every line ends with "\n". Fields are separated by one tab. The first field is the section name.
 * Sections come in the order below. The board is as compiled, before any start rule has run: (set Cost ..) and
 * (set Phase ..) change cost and phase later. A section's hash is FNV-1a-64 (offset cbf29ce484222325, prime 100000001b3)
 * over the bytes of all its lines, newlines included. An empty section hashes to the offset.
 *
 * LIST   values joined by ",", or "-" when empty. Lists keep Java's stored order.
 * TYPE   Cell, Vertex or Edge. Where all three are written, the order is Vertex, Edge, Cell (Java's SiteType order).
 * REF    C, V or E followed by the element index.
 * DIR    AbsoluteDirection name, taken in enum order. FACING is DirectionFacing.uniqueName().
 * NUM    Java Double.toString: shortest digits that round trip (of several, the closest to the exact value, and of two
 *        equally close, the one ending in an even digit), always with ".0" or a fraction, "-0.0" kept,
 *        and "d.dddE-n" form when the magnitude is below 1e-3 or at least 1e7.
 * null   written "-" for single values. Booleans are 0 or 1.
 *
 * Sections size to tracks describe container 0, the board. Element i of a TYPE always has index i.
 *
 * size        size TYPE count                        one per TYPE
 *             size numEdges n                        edges per tile of a regular tiling, else -1
 *             size defaultSite TYPE
 *             size graph basis shape dimLIST
 *             size duplicateCoordinates TYPE bool    one per TYPE
 * cells       cells i x y z label row col layer properties phase cost basis shape cellsLIST edgesLIST verticesLIST
 * vertices    vertices (same fields) pivot           pivot is a vertex index or -
 * edges       edges (same fields) tangentA tangentB crossesLIST
 *             (vertices is vA,vB. A tangent is "x,y" or -. crosses are the edges this one crosses, ascending.)
 *             properties is the signed decimal of game.util.graph.Properties. x y z are NUM.
 * neighbours  neighbours TYPE i orthogonal diagonal off adjacent neighbours        (five LISTs of indices)
 * directions  directions TYPE - all orthogonal diagonal adjacent off               (five LISTs of FACING, whole board)
 *             directions TYPE i all orthogonal diagonal adjacent off               (one element)
 *             directions total LIST                  DIRs that any trajectory step uses, enum order
 * regions     regions TYPE name LIST                 name in the order: corners cornersConvex cornersConcave major
 *                                                    minor outer perimeter inner interlayer top bottom left right
 *                                                    centre axial horizontal vertical angled slash slosh
 *             regions TYPE name k LIST               name: rows columns layers diagonals phases; k from 0.
 *                                                    Always six phases, empty ones too. A boardless game has no
 *                                                    layers lines
 *             regions TYPE sides CompassDirection LIST      all sixteen, enum order (what (sites Side ..) reads)
 *             All lines of one TYPE come together: flat lists, then nested lists, then sides.
 * distances   distances TYPE corners|sides|centre LIST      one value per element, or "null" for a boardless game
 *                                                    and for a TYPE without elements, where Java computes none
 *             distances TYPE Relation = Relation     the neighbour lists equal those of the earlier relation
 *             distances TYPE Relation i LIST         otherwise: Java's distance from i to every element,
 *                                                    0 for i itself and for unreachable ones
 *             Relations in order: Adjacent All(=neighbours) Diagonal Off Orthogonal. All five are always written,
 *             each from Topology.preGenerateDistanceToEachElementToEachOther, although a game's rules ask for one.
 * reach       reach TYPE Relation = Relation         as in distances
 *             reach TYPE Relation LIST               the greatest distance in sitesAtDistance of every element, which is
 *                                                    all that (sites Distance ..) finds. It holds the element alone at
 *                                                    distance 0, then the elements at each distance up to the reach, in
 *                                                    index order. Java raises the reach by at most one per value of the
 *                                                    distances line, from left to right, so it is often less than the
 *                                                    greatest value there
 * steps       steps TYPE i all LIST                  every step, each as REF:DIR+DIR+.. (to, and its directions)
 *             steps TYPE i DIR LIST                  REFs in that direction; only non empty directions
 *             steps TYPE i to TYPE LIST              only when steps(from,i,toType) is not "all" filtered by toType
 *             steps TYPE i to TYPE DIR LIST          only when steps(from,i,toType,DIR) is not the DIR line
 *                                                    filtered by toType (also written when "-" differs from it).
 *                                                    Round boards have these for Rotational, which Java empties in
 *                                                    the plain list only
 *             Per element: "all", then DIR lines, then for each toType its "to" line and "to DIR" lines.
 * radials     radials TYPE i k DIR path opposites    radial k of radials(TYPE,i), path as element indices
 *                                                    starting with i (REF if of another type), opposites as LIST of k
 *             radials TYPE i in DIR LIST             inDirection(DIR) as LIST of k; only non empty
 *             radials TYPE i distinct DIR LIST       distinctInDirection(DIR) as LIST of k; only non empty
 *             Per element: all radial lines, then all "in" lines, then all "distinct" lines.
 * tracks      tracks k name owner looped directed internalLoop trackIdx
 *             tracks k elem j site prev prevIndex next nextIndex bump
 *             tracks owned p LIST                    track indices of ownedTracks(p), p from 0 to players+1.
 *                                                    Nothing at all when the board has no track
 * components  components index name nameWithoutNumber class owner role dirn value value2 maxState maxCount maxValue
 *             walk bias largePiece die faces numFaces card rank suit trumpRank trumpValue cardType
 *             tile numSides numTerminus terminus domino doubleDomino paths flips
 *             (one line per component from index 1; none for a deduction puzzle, as Java drops them.
 *             die, card, tile, domino are bools, each followed by its values.
 *             walk: turns as strings of F, L, R joined by ",". paths: side1:slot1:side2:slot2:colour joined by ",".
 *             flips: "a,b" or -.)
 * containers  containers c name class numSites sitesFrom defaultSite owner role cells vertices edges   (counts)
 *             containers c TYPE n index x y z        element n of container c > 0; types Vertex, Edge, Cell
 *             containers total totalDefaultSites
 *             containers containerId LIST
 *             containers offset LIST
 */
public class Boards
{
	static final String[] SECTIONS = { "size", "cells", "vertices", "edges", "neighbours", "directions", "regions",
		"distances", "reach", "steps", "radials", "tracks", "components", "containers" };
	static final String[] RELATIONS = { "Adjacent", "All", "Diagonal", "Off", "Orthogonal" };
	static final RelationType[] TYPES = { RelationType.Adjacent, RelationType.All, RelationType.Diagonal,
		RelationType.OffDiagonal, RelationType.Orthogonal };
	static final List<Function<TopologyElement, List<? extends TopologyElement>>> NEIGHBOURS = List.of(
		TopologyElement::adjacent, TopologyElement::neighbours, TopologyElement::diagonal, TopologyElement::off,
		TopologyElement::orthogonal);
	static final String STRICT = "-XX:+UnlockDiagnosticVMOptions -XX:DisableIntrinsic=_dsin,_dcos,_dtan,_dexp,_dlog,_dlog10,_dpow";

	final Game game;
	final Container board;
	final Topology topo;
	Consumer<String> sink;
	String section;
	private final Map<String, Table> tables = new HashMap<>();

	Boards(final Game compiled)
	{
		game = compiled;
		board = game.equipment().containers()[0];
		topo = board.topology();
	}

	// Output helpers

	void line(final Object... fields)
	{
		final StringBuilder b = new StringBuilder(section);
		for (final Object f : fields) b.append('\t').append(f == null ? "-" : f instanceof Boolean ? ((Boolean) f ? "1" : "0") : f.toString());
		sink.accept(b.append('\n').toString());
	}

	static String list(final Stream<?> s)
	{
		final String r = s.map(String::valueOf).collect(Collectors.joining(","));
		return r.isEmpty() ? "-" : r;
	}

	static String list(final int[] a) { return a == null ? "-" : list(Arrays.stream(a).boxed()); }
	static String ids(final List<? extends TopologyElement> l) { return list(l.stream().map(TopologyElement::index)); }
	static String facings(final List<DirectionFacing> l) { return list(l.stream().map(DirectionFacing::uniqueName)); }
	static String ref(final SiteType t, final int id) { return t.name().charAt(0) + "" + id; }
	static String ref(final GraphElement e) { return ref(e.siteType(), e.id()); }

	static Object field(final Object o, final Class<?> c, final String name)
	{
		try
		{
			final Field f = c.getDeclaredField(name);
			f.setAccessible(true);
			return f.get(o);
		}
		catch (final ReflectiveOperationException e) { throw new IllegalStateException(e); }
	}

	// Sections

	void size()
	{
		for (final SiteType t : SiteType.values()) line(t, topo.getGraphElements(t).size());
		line("numEdges", topo.numEdges());
		line("defaultSite", board.defaultSite());
		final Graph g = topo.graph();
		line("graph", g.basis(), g.shape(), list(g.dim()));
		for (final SiteType t : SiteType.values()) line("duplicateCoordinates", t, g.duplicateCoordinates(t));
	}

	void elements(final SiteType type)
	{
		final List<? extends TopologyElement> all = topo.getGraphElements(type);
		for (int i = 0; i < all.size(); i++)
		{
			final TopologyElement e = all.get(i);
			final GraphElement g = topo.graph().elements(type).get(i);
			if (e.index() != i || g.id() != i) throw new IllegalStateException(type + " " + i + " is out of place");
			final List<Object> f = new ArrayList<>(Arrays.<Object>asList(e.index(), e.centroid3D().x(), e.centroid3D().y(),
				e.centroid3D().z(), e.label(), e.row(), e.col(), e.layer(), e.properties().get(), e.phase(), e.cost(),
				g.basis(), g.shape(), ids(e.cells()), ids(e.edges()), ids(e.vertices())));
			if (e instanceof Vertex)
				f.add(((Vertex) e).pivot() == null ? null : ((Vertex) e).pivot().index());
			if (e instanceof Edge)
			{
				final Edge edge = (Edge) e;
				f.add(edge.tangentA() == null ? null : edge.tangentA().x() + "," + edge.tangentA().y());
				f.add(edge.tangentB() == null ? null : edge.tangentB().x() + "," + edge.tangentB().y());
				f.add(list(IntStream.range(0, all.size()).filter(edge::doesCross).boxed()));
			}
			line(f.toArray());
		}
	}

	void neighbours()
	{
		for (final SiteType t : SiteType.values())
			for (final TopologyElement e : topo.getGraphElements(t))
				line(t, e.index(), ids(e.orthogonal()), ids(e.diagonal()), ids(e.off()), ids(e.adjacent()), ids(e.neighbours()));
	}

	void directions()
	{
		for (final SiteType t : SiteType.values())
		{
			line(t, "-", facings(topo.supportedDirections(t)), facings(topo.supportedOrthogonalDirections(t)),
				facings(topo.supportedDiagonalDirections(t)), facings(topo.supportedAdjacentDirections(t)),
				facings(topo.supportedOffDirections(t)));
			for (final TopologyElement e : topo.getGraphElements(t))
				line(t, e.index(), facings(e.supportedDirections()), facings(e.supportedOrthogonalDirections()),
					facings(e.supportedDiagonalDirections()), facings(e.supportedAdjacentDirections()),
					facings(e.supportedOffDirections()));
		}
		line("total", list(topo.trajectories().totalDirections().stream().mapToObj(d -> AbsoluteDirection.values()[d])));
	}

	void regions()
	{
		for (final SiteType t : SiteType.values())
		{
			final Map<String, List<TopologyElement>> flat = new LinkedHashMap<>();
			flat.put("corners", topo.corners(t));
			flat.put("cornersConvex", topo.cornersConvex(t));
			flat.put("cornersConcave", topo.cornersConcave(t));
			flat.put("major", topo.major(t));
			flat.put("minor", topo.minor(t));
			flat.put("outer", topo.outer(t));
			flat.put("perimeter", topo.perimeter(t));
			flat.put("inner", topo.inner(t));
			flat.put("interlayer", topo.interlayer(t));
			flat.put("top", topo.top(t));
			flat.put("bottom", topo.bottom(t));
			flat.put("left", topo.left(t));
			flat.put("right", topo.right(t));
			flat.put("centre", topo.centre(t));
			flat.put("axial", topo.axial(t));
			flat.put("horizontal", topo.horizontal(t));
			flat.put("vertical", topo.vertical(t));
			flat.put("angled", topo.angled(t));
			flat.put("slash", topo.slash(t));
			flat.put("slosh", topo.slosh(t));
			flat.forEach((name, l) -> line(t, name, ids(l)));
			final Map<String, List<List<TopologyElement>>> nested = new LinkedHashMap<>();
			nested.put("rows", topo.rows(t));
			nested.put("columns", topo.columns(t));
			nested.put("layers", topo.layers(t));
			nested.put("diagonals", topo.diagonals(t));
			nested.put("phases", topo.phases(t));
			nested.forEach((name, l) ->
			{
				for (int k = 0; k < l.size(); k++) line(t, name, k, ids(l.get(k)));
			});
			for (final CompassDirection d : CompassDirection.values()) line(t, "sides", d, ids(topo.sides(t).get(d)));
		}
	}

	/** Java's own distance table of one relation, and the furthest distance it keeps for every element. */
	record Table(int[][] distances, int[] reach) {}

	/** Has Java build its table for a relation afresh, replacing any table the game's rules asked for. */
	@SuppressWarnings("unchecked")
	Table table(final SiteType t, final RelationType relation)
	{
		return tables.computeIfAbsent(t + " " + relation, key ->
		{
			((Map<SiteType, int[][]>) field(topo, Topology.class, "distanceToOtherSite")).remove(t);
			topo.preGenerateDistanceToEachElementToEachOther(t, relation);
			return new Table(topo.distancesToOtherSite(t),
				topo.getGraphElements(t).stream().mapToInt(e -> e.sitesAtDistance().size() - 1).toArray());
		});
	}

	/** Neighbour indices of every element, one table per relation. */
	int[][][] neighbourTables(final SiteType t)
	{
		return NEIGHBOURS.stream().map(relation -> topo.getGraphElements(t).stream()
			.map(e -> relation.apply(e).stream().mapToInt(TopologyElement::index).toArray()).toArray(int[][]::new)).toArray(int[][][]::new);
	}

	/** The first relation with the same neighbours as relation r. */
	static int firstEqual(final int[][][] tables, final int r)
	{
		return IntStream.rangeClosed(0, r).filter(k -> Arrays.deepEquals(tables[k], tables[r])).findFirst().getAsInt();
	}

	void distances()
	{
		for (final SiteType t : SiteType.values())
		{
			line(t, "corners", topo.distancesToCorners(t) == null ? "null" : list(topo.distancesToCorners(t)));
			line(t, "sides", topo.distancesToSides(t) == null ? "null" : list(topo.distancesToSides(t)));
			line(t, "centre", topo.distancesToCentre(t) == null ? "null" : list(topo.distancesToCentre(t)));
			final int[][][] next = neighbourTables(t);
			for (int r = 0; r < RELATIONS.length; r++)
			{
				final int first = firstEqual(next, r);
				if (first < r)
				{
					line(t, RELATIONS[r], "=", RELATIONS[first]);
					continue;
				}
				final int[][] distances = table(t, TYPES[r]).distances();
				for (int i = 0; i < distances.length; i++) line(t, RELATIONS[r], i, list(distances[i]));
			}
		}
	}

	void reach()
	{
		for (final SiteType t : SiteType.values())
		{
			final int[][][] next = neighbourTables(t);
			for (int r = 0; r < RELATIONS.length; r++)
			{
				final int first = firstEqual(next, r);
				if (first < r) line(t, RELATIONS[r], "=", RELATIONS[first]);
				else line(t, RELATIONS[r], list(table(t, TYPES[r]).reach()));
			}
		}
	}

	void steps()
	{
		final Trajectories tr = topo.trajectories();
		for (final SiteType t : SiteType.values())
			for (int i = 0; i < topo.getGraphElements(t).size(); i++)
			{
				final List<Step> all = new ArrayList<>();
				for (final SiteType to : SiteType.values()) all.addAll(tr.steps(t, i, to));
				// The complete sorted list is only reachable through the graph element's own record.
				final game.util.graph.Steps record = ((game.util.graph.Steps[][]) field(tr, Trajectories.class, "steps"))[t.ordinal()][i];
				if (record.steps().size() != all.size()) throw new IllegalStateException("step lists disagree");
				line(t, i, "all", list(record.steps().stream().map(s -> ref(s.to()) + ":"
					+ s.directions().stream().mapToObj(d -> AbsoluteDirection.values()[d].name()).collect(Collectors.joining("+")))));
				for (final AbsoluteDirection d : AbsoluteDirection.values())
					if (!tr.steps(t, i, d).isEmpty()) line(t, i, d, targets(tr.steps(t, i, d), null));
				for (final SiteType to : SiteType.values())
				{
					final String typed = targets(tr.steps(t, i, to), null);
					if (!typed.equals(targets(record.steps(), to))) line(t, i, "to", to, typed);
					for (final AbsoluteDirection d : AbsoluteDirection.values())
					{
						final String s = targets(tr.steps(t, i, to, d), null);
						if (!s.equals(targets(tr.steps(t, i, d), to))) line(t, i, "to", to, d, s);
					}
				}
			}
	}

	static String targets(final List<Step> steps, final SiteType only)
	{
		return list(steps.stream().filter(s -> only == null || s.to().siteType() == only).map(s -> ref(s.to())));
	}

	void radials()
	{
		final Trajectories tr = topo.trajectories();
		for (final SiteType t : SiteType.values())
			for (int i = 0; i < topo.getGraphElements(t).size(); i++)
			{
				final Radials record = tr.radials(t, i);
				final Map<Radial, Integer> number = new IdentityHashMap<>();
				for (final Radial r : record.radials()) number.put(r, number.size());
				final Function<List<Radial>, String> numbers = l -> list(l.stream().map(r -> Objects.requireNonNull(number.get(r))));
				for (int k = 0; k < record.radials().size(); k++)
				{
					final Radial r = record.radials().get(k);
					line(t, i, k, r.direction(),
						list(Arrays.stream(r.steps()).map(e -> e.siteType() == t ? String.valueOf(e.id()) : ref(e))),
						r.opposites() == null ? "-" : numbers.apply(r.opposites()));
				}
				for (final AbsoluteDirection d : AbsoluteDirection.values())
					if (!record.inDirection(d).isEmpty()) line(t, i, "in", d, numbers.apply(record.inDirection(d)));
				for (final AbsoluteDirection d : AbsoluteDirection.values())
					if (!record.distinctInDirection(d).isEmpty()) line(t, i, "distinct", d, numbers.apply(record.distinctInDirection(d)));
			}
	}

	void tracks()
	{
		final List<Track> tracks = board.tracks();
		for (int k = 0; k < tracks.size(); k++)
		{
			final Track t = tracks.get(k);
			line(k, t.name(), t.owner(), t.islooped(), (Boolean) field(t, Track.class, "direct"), t.hasInternalLoop(), t.trackIdx());
			for (int j = 0; j < t.elems().length; j++)
			{
				final Track.Elem e = t.elems()[j];
				line(k, "elem", j, e.site, e.prev, e.prevIndex, e.next, e.nextIndex, e.bump);
			}
		}
		if (field(board, Container.class, "ownedTracks") != null)
			for (int p = 0; p <= game.players().count() + 1; p++)
				line("owned", p, list(Arrays.stream(board.ownedTracks(p)).map(tracks::indexOf)));
	}

	void components()
	{
		final Component[] all = game.equipment().components();
		for (int i = 1; i < all.length; i++)
		{
			final Component c = all[i];
			final StepType[][] walk = c.walk();
			final Path[] paths = c.paths();
			line(c.index(), c.name(), c.getNameWithoutNumber(), c.getClass().getSimpleName(), c.owner(), c.role(),
				c.getDirn() == null ? null : c.getDirn().uniqueName(), c.getValue(), c.getValue2(), c.maxState(),
				c.maxCount(), c.maxValue(),
				walk == null ? null : list(Arrays.stream(walk).map(w -> Arrays.stream(w).map(StepType::name).collect(Collectors.joining()))),
				list(c.getBias()), c.isLargePiece(), c.isDie(), list(c.getFaces()), c.getNumFaces(), c.isCard(), c.rank(),
				c.suit(), c.trumpRank(), c.trumpValue(), c.cardType(), c.isTile(), c.numSides(), c.numTerminus(),
				list(c.terminus()), c.isDomino(), c.isDoubleDomino(),
				paths == null ? null : list(Arrays.stream(paths).map(p -> p.side1() + ":" + p.terminus1() + ":" + p.side2() + ":" + p.terminus2() + ":" + p.colour())),
				c.getFlips() == null ? null : c.getFlips().flipA() + "," + c.getFlips().flipB());
		}
	}

	void containers()
	{
		final Container[] all = game.equipment().containers();
		final int[] from = game.equipment().sitesFrom();
		for (int c = 0; c < all.length; c++)
		{
			final Container k = all[c];
			final Topology g = k.topology();
			line(c, k.name(), k.getClass().getSimpleName(), k.numSites(), from[c], k.defaultSite(), k.owner(), k.role(),
				g.cells().size(), g.vertices().size(), g.edges().size());
			if (c == 0) continue;
			for (final SiteType t : SiteType.values())
			{
				int n = 0;
				for (final TopologyElement e : g.getGraphElements(t))
					line(c, t, n++, e.index(), e.centroid3D().x(), e.centroid3D().y(), e.centroid3D().z());
			}
		}
		line("total", game.equipment().totalDefaultSites());
		line("containerId", list(game.equipment().containerId()));
		line("offset", list(game.equipment().offset()));
	}

	/** Writes one section into the sink. */
	void write(final String name, final Consumer<String> to)
	{
		section = name;
		sink = to;
		switch (name)
		{
			case "size" -> size();
			case "cells" -> elements(SiteType.Cell);
			case "vertices" -> elements(SiteType.Vertex);
			case "edges" -> elements(SiteType.Edge);
			case "neighbours" -> neighbours();
			case "directions" -> directions();
			case "regions" -> regions();
			case "distances" -> distances();
			case "reach" -> reach();
			case "steps" -> steps();
			case "radials" -> radials();
			case "tracks" -> tracks();
			case "components" -> components();
			default -> containers();
		}
	}

	// Modes

	static final class Fnv implements Consumer<String>
	{
		long hash = 0xcbf29ce484222325L;

		@Override
		public void accept(final String s)
		{
			for (final byte b : s.getBytes(StandardCharsets.UTF_8)) hash = (hash ^ (b & 0xff)) * 0x100000001b3L;
		}
	}

	String hashes()
	{
		final StringBuilder b = new StringBuilder();
		for (final String s : SECTIONS)
		{
			final Fnv fnv = new Fnv();
			write(s, fnv);
			b.append('\t').append(s).append('=').append(String.format("%016x", fnv.hash));
		}
		return b.toString();
	}

	/** The games whose boards a compiled game uses: itself, or every round of a match. */
	static List<Game> rounds(final Game compiled)
	{
		if (!compiled.hasSubgames()) return List.of(compiled);
		return Arrays.stream(compiled.instances()).map(instance ->
		{
			if (instance.getGame() == null) GameLoader.compileInstance(instance);
			return Objects.requireNonNull(instance.getGame(), instance.gameName());
		}).toList();
	}

	/** The label of a choice, with the round of a match after the first. */
	static String label(final String choice, final int round)
	{
		return round == 0 ? choice : choice + " (round " + (round + 1) + ")";
	}

	static void one(final java.nio.file.Path lud, final String name, final String label, final java.nio.file.Path file) throws IOException
	{
		final int at = label.endsWith(")") ? label.lastIndexOf(" (round ") : -1;
		final String choice = at < 0 ? label : label.substring(0, at);
		final int round = at < 0 ? 0 : Integer.parseInt(label.substring(at + 8, label.length() - 1)) - 1;
		dump(rounds(Games.compile(Games.text(lud, name), Games.choice(lud, name, choice))).get(round), file);
	}

	static void dump(final Game game, final java.nio.file.Path file) throws IOException
	{
		final Boards boards = new Boards(game);
		try (BufferedWriter w = Files.newBufferedWriter(file))
		{
			for (final String s : SECTIONS)
				boards.write(s, line ->
				{
					try { w.write(line); }
					catch (final IOException e) { throw new UncheckedIOException(e); }
				});
		}
	}

	/** A game with the given equipment and rules that do not matter. */
	static Game around(final String equipment)
	{
		return Games.compile("(game \"Board\" (players 2) (equipment {" + equipment + "}) (rules (play (move Pass)) (end (if (no Moves Next) (result Next Loss)))))",
			Games.DEFAULT);
	}

	/** Goes on after the boards that the results already hold. A board that takes too long ends the run with status 3. */
	static void texts(final java.nio.file.Path in, final java.nio.file.Path file) throws Exception
	{
		final int done = Files.exists(file) ? Files.readAllLines(file).size() : 0;
		final Timer clock = new Timer(true);
		try (PrintStream out = new PrintStream(new FileOutputStream(file.toFile(), true), true, "UTF-8"))
		{
			for (final String equipment : Files.readAllLines(in).stream().skip(done).toList())
			{
				final TimerTask late = new TimerTask()
				{
					@Override public void run()
					{
						out.println(equipment + "\tFAIL\tTooSlow");
						Runtime.getRuntime().halt(3);
					}
				};
				clock.schedule(late, 20000);
				String result;
				try { result = new Boards(around(equipment)).hashes(); }
				catch (final Throwable e)
				{
					result = "\tFAIL\t" + e.getClass().getSimpleName();
					System.err.println("FAIL " + equipment + ": " + e);
				}
				if (!late.cancel()) Thread.currentThread().join();
				out.println(equipment + result);
			}
			if (out.checkError()) throw new IOException("could not write the results");
		}
	}

	static void all(final java.nio.file.Path lud, final java.nio.file.Path dir, final int shard, final int shards) throws IOException
	{
		final Set<String> only = System.getProperty("only") == null ? null
			: new HashSet<>(Files.readAllLines(Paths.get(System.getProperty("only"))));
		final List<String> names = Games.names(lud);
		if (only != null && !names.containsAll(only)) throw new IllegalArgumentException("-Donly names an unknown game");
		Files.createDirectories(dir);
		try (PrintStream out = new PrintStream(Files.newOutputStream(dir.resolve("boards-" + shard + ".tsv")), true, "UTF-8"))
		{
			for (int i = shard; i < names.size(); i += shards)
			{
				final String name = names.get(i);
				if (only != null && !only.contains(name)) continue;
				final String text = Games.text(lud, name);
				final List<Games.Choice> choices = new ArrayList<>(List.of(Games.DEFAULT));
				for (int c = 0; c < choices.size(); c++)
				{
					final Games.Choice choice = choices.get(c);
					final String key = name + "\t" + choice.label();
					final long t0 = System.currentTimeMillis();
					try
					{
						final Game game = Games.compile(text, choice);
						if (c == 0) choices.addAll(Games.choices(game));
						final List<Game> rounds = rounds(game);
						for (int round = 0; round < rounds.size(); round++)
							out.println(name + "\t" + label(choice.label(), round) + new Boards(rounds.get(round)).hashes());
					}
					catch (final Throwable e)
					{
						out.println(key + "\tFAIL\t" + e.getClass().getSimpleName());
						System.err.println("FAIL " + key + ": " + e);
					}
					final long ms = System.currentTimeMillis() - t0;
					if (ms > 10000) System.err.println("SLOW " + ms + " ms " + key);
				}
			}
			if (out.checkError()) throw new IOException("could not write the results");
		}
	}

	public static void main(final String[] a) throws Exception
	{
		final PrintStream err = System.err;
		if (!IntStream.range(0, 100000).mapToDouble(i -> i * 0.001).allMatch(x -> Math.sin(x) == StrictMath.sin(x)
			&& Math.cos(x) == StrictMath.cos(x) && Math.tan(x) == StrictMath.tan(x)))
			throw new IllegalStateException("Math differs from StrictMath. Pass java " + STRICT);
		System.setOut(new PrintStream(OutputStream.nullOutputStream()));
		switch (a[0])
		{
			case "one" -> one(Paths.get(a[1]), a[2], a[3], Paths.get(a[4]));
			case "text" -> dump(around(a[1]), Paths.get(a[2]));
			case "texts" -> texts(Paths.get(a[1]), Paths.get(a[2]));
			default -> all(Paths.get(a[1]), Paths.get(a[2]), Integer.parseInt(a[3]), Integer.parseInt(a[4]));
		}
		err.flush();
		System.exit(0);
	}
}
