import java.awt.*;
import java.awt.image.BufferedImage;
import java.io.*;
import java.lang.reflect.Field;
import java.nio.file.*;
import java.util.*;
import java.util.List;
import javax.imageio.ImageIO;

import org.apache.commons.rng.RandomProviderState;
import org.apache.commons.rng.core.source64.SplitMix64;

import app.PlayerApp;
import app.utils.MVCSetup;
import app.views.BoardView;
import app.views.View;
import app.views.players.PlayerView;
import game.Game;
import game.types.board.SiteType;
import game.types.play.ModeType;
import main.Constants;
import manager.ai.AIDetails;
import manager.utils.game_logs.MatchRecord;
import other.action.Action;
import other.context.Context;
import other.location.FullLocation;
import other.move.Move;
import other.state.State;
import other.state.container.ContainerState;
import other.topology.Topology;
import other.trial.Trial;

/**
 * Draws positions with the desktop player's own board and player views.
 * One: Images one luddir game choice recording|- move|start|middle|end pixels png
 * Batch: Images batch jobs shard shards, where each job line holds the arguments of "one", tab separated.
 * The png is 3/2 pixels wide and pixels high, with the board on the left as in the desktop window.
 * Moves are counted after the initial placement.
 */
public class Images
{
	/** A player number above every real player, which Ludii treats as a spectator. */
	private static final int SPECTATOR = Constants.MAX_PLAYERS + 1;

	public static void main(final String[] a) throws Exception
	{
		final PrintStream out = System.out;
		System.setOut(new PrintStream(OutputStream.nullOutputStream()));
		final boolean batch = a.length == 4 && a[0].equals("batch");
		if (!batch && !(a.length == 8 && a[0].equals("one")))
		{
			System.err.println("Usage: Images one luddir game choice recording|- move|start|middle|end pixels png");
			System.err.println("       Images batch jobs shard shards");
			System.exit(2);
		}
		final List<String[]> jobs = new ArrayList<>();
		if (batch)
		{
			final List<String> lines = Files.readAllLines(path(a[1]));
			final int shard = Integer.parseInt(a[2]), shards = Integer.parseInt(a[3]);
			if (shard < 0 || shard >= shards) throw new IllegalArgumentException("No shard " + shard + " of " + shards);
			for (int i = shard; i < lines.size(); i += shards)
				if (!lines.get(i).isBlank()) jobs.add(lines.get(i).split("\t"));
		}
		else jobs.add(Arrays.copyOfRange(a, 1, a.length));

		int failed = 0;
		for (final String[] j : jobs)
		{
			try
			{
				final String drawErrors = draw(j);
				if (!drawErrors.isEmpty()) ++failed;
				out.println((drawErrors.isEmpty() ? "OK\t" : "DRAW_ERROR " + drawErrors + "\t") + String.join("\t", j));
			}
			catch (final Throwable e)
			{
				++failed;
				out.println("FAIL " + e.getClass().getSimpleName() + ": " + String.valueOf(e.getMessage()).replace('\n', ' ') + "\t" + String.join("\t", j));
				e.printStackTrace();
			}
		}
		System.exit(failed == 0 ? 0 : 1);
	}

	/** Relative names start from the folder the script was called in. Java itself runs in an empty one. */
	private static Path path(final String name)
	{
		return Paths.get(System.getProperty("from", "")).resolve(name);
	}

	/** Draws one job and returns the errors found while drawing, or "". */
	private static String draw(final String[] j) throws Exception
	{
		if (j.length != 7) throw new IllegalArgumentException("A job needs 7 fields, not " + j.length);
		final Path lud = path(j[0]), png = path(j[6]);
		final int pixels = Integer.parseInt(j[5]);
		// A failed job must not leave an earlier image behind
		Files.deleteIfExists(png);
		final Game game = Games.compile(Games.text(lud, j[1]), Games.choice(lud, j[1], j[2]));

		final Window app = new Window(pixels * 3 / 2, pixels);
		app.manager().ref().setGame(app.manager(), game);
		app.loadGameSpecificPreferences();
		position(app.manager().ref().context(), j[3], j[4]);

		// Ludii prints the exceptions it catches while drawing
		final ByteArrayOutputStream printed = new ByteArrayOutputStream();
		final PrintStream out = System.out, err = System.err, log = new PrintStream(printed, true);
		final BufferedImage image;
		System.setOut(log);
		System.setErr(log);
		try
		{
			// A watcher sees what the mover sees, used dice included, except for hidden information
			if (game.hiddenInformation()) app.manager().settingsNetwork().setNetworkPlayerNumber(SPECTATOR);
			app.bridge().settingsVC().setDisplayFont(new Font("Arial", Font.BOLD, 12));
			app.bridge().settingsVC().setSelectedFromLocation(new FullLocation(Constants.UNDEFINED));
			app.contextSnapshot().setContext(app);
			if (game.hiddenInformation()) hideFromSpectator(app.contextSnapshot().getContext(app));
			MVCSetup.setMVC(app);
			app.bridge().setGraphicsRenderer(app);
			// The offsets of large pieces are only known once their images exist, so the first painting misplaces them
			app.paint();
			image = app.paint();
		}
		finally
		{
			System.setOut(out);
			System.setErr(err);
		}

		if (png.getParent() != null) Files.createDirectories(png.getParent());
		ImageIO.write(image, "png", png.toFile());
		String errors = app.bridge().settingsVC().errorReport() + app.contextSnapshot().getContext(app).game().metadata().graphics().getErrorReport();
		if (printed.size() > 0) errors += printed.toString().strip().split("\n")[0] + "\n";
		err.print(printed);
		if (app.graphicsCache().allDrawnComponents().stream().anyMatch(d -> d.pieceImage() == null)) errors += "A piece has no image\n";
		return String.join("; ", new LinkedHashSet<>(Arrays.asList(errors.strip().replace('\t', ' ').split("\n"))));
	}

	/**
	 * Hides whatever is hidden from any player. The desktop drawing code always asks what the mover can see,
	 * so this adds everyone's hidden flags to the mover's, in the copy that is drawn.
	 */
	private static void hideFromSpectator(final Context context)
	{
		final State state = context.state();
		final int mover = state.mover(), players = context.game().players().count();
		if (mover < 1 || mover > players) return;
		for (int c = 0; c < state.containerStates().length; ++c)
		{
			final ContainerState cs = state.containerStates()[c];
			final Topology topology = context.containers()[c].topology();
			for (final SiteType type : SiteType.values())
			{
				// Only the cells of later containers are numbered after the board's
				if (c > 0 && type != SiteType.Cell) continue;
				final int first = type == SiteType.Cell ? context.sitesFrom()[c] : 0;
				for (int site = first; site < first + topology.getGraphElements(type).size(); ++site)
					for (int level = 0; level < cs.sizeStack(site, type); ++level)
						for (int p = 1; p <= players; ++p)
						{
							if (cs.isHidden(p, site, level, type)) cs.setHidden(state, mover, site, level, type, true);
							if (cs.isHiddenWhat(p, site, level, type)) cs.setHiddenWhat(state, mover, site, level, type, true);
							if (cs.isHiddenWho(p, site, level, type)) cs.setHiddenWho(state, mover, site, level, type, true);
							if (cs.isHiddenState(p, site, level, type)) cs.setHiddenState(state, mover, site, level, type, true);
							if (cs.isHiddenValue(p, site, level, type)) cs.setHiddenValue(state, mover, site, level, type, true);
							if (cs.isHiddenCount(p, site, level, type)) cs.setHiddenCount(state, mover, site, level, type, true);
							if (cs.isHiddenRotation(p, site, level, type)) cs.setHiddenRotation(state, mover, site, level, type, true);
						}
			}
		}
	}

	/** Starts the game and plays the recording up to the requested move. */
	private static void position(final Context context, final String recording, final String at) throws Exception
	{
		final Game game = context.game();
		final Trial trial = context.trial();
		if (recording.equals("-"))
		{
			if (!at.equals("start") && !at.equals("0")) throw new IllegalArgumentException("Only the start can be drawn without a recording");
			// A fixed seed, so that games with chance always start the same way
			seed(context, new SplitMix64(1L).saveState());
			game.start(context);
			game.moves(context);
			return;
		}

		final MatchRecord record = MatchRecord.loadMatchRecordFromTextFile(path(recording).toFile(), game);
		final List<Move> moves = record.trial().generateCompleteMovesList();
		seed(context, record.rngState());
		game.start(context);
		final int placed = trial.numMoves(), total = moves.size() - placed;
		for (int i = 0; i < placed; ++i)
			if (!trial.getMove(i).equals(moves.get(i))) throw new IllegalStateException("The recording does not match at placement " + i);
		final int count = at.equals("start") ? 0 : at.equals("middle") ? total / 2 : at.equals("end") ? total : Integer.parseInt(at);
		if (count < 0 || count > total) throw new IllegalArgumentException("Move " + count + " is outside 0.." + total);

		while (trial.numMoves() < placed + count)
		{
			final int i = trial.numMoves();
			if (trial.over()) throw new IllegalStateException("The replay is over at move " + (i - placed));
			// Simultaneous players are recorded as one combined move, which is not among the legal ones
			final Move move = game.mode().mode() == ModeType.Alternating ? recorded(context, moves.get(i)) : moves.get(i);
			if (move == null) throw new IllegalStateException("The recording does not match at move " + (i - placed));
			game.apply(context, move);
		}
		if (trial.numMoves() != placed + count) throw new IllegalStateException("Move " + count + " is in the middle of a turn");
		// Upstream does not verify replays of simulations, whose recordings can stop before the rules end them
		if (count == total && !game.isSimulationMoveGame() && (trial.over() != (record.trial().status() != null)
			|| trial.over() && trial.status().winner() != record.trial().status().winner() || !Arrays.equals(trial.ranking(), record.trial().ranking())))
			throw new IllegalStateException("The replay does not end as the recording does");
		// Rolls the dice of the coming turn, which every copy of this position then shares
		game.moves(context);
	}

	/** Sets the generator of this game, and the one Java shares between all copies, which starts from the clock. */
	private static void seed(final Context context, final RandomProviderState state) throws ReflectiveOperationException
	{
		context.rng().restoreState(state);
		final Field shared = Context.class.getDeclaredField("sharedRNG");
		shared.setAccessible(true);
		((SplitMix64) shared.get(null)).restoreState(state);
	}

	/** The legal move that was recorded, or null. Java calls moves equal that remove different levels of a stack, so the text decides. */
	private static Move recorded(final Context context, final Move wanted)
	{
		final List<Move> legal = new ArrayList<>();
		context.game().moves(context).moves().forEach(legal::add);
		if (legal.isEmpty() && wanted.isPass()) return wanted;
		final List<Action> actions = wanted.getActionsWithConsequences(context);
		Move pick = null;
		for (final Move m : legal)
		{
			if (m.from() != wanted.from() || m.to() != wanted.to()) continue;
			final Move full = m.getMoveWithConsequences(context);
			if (!full.actions().equals(actions)) continue;
			if (full.toTrialFormat(null).equals(wanted.toTrialFormat(null))) return m;
			if (pick == null) pick = m;
		}
		return pick != null ? pick : legal.stream().filter(m -> m.getActionsWithConsequences(context).equals(actions)).findFirst().orElse(null);
	}

	/** The desktop window without its tool buttons, tabs and overlay. */
	private static class Window extends PlayerApp
	{
		private final int width, height;
		private final List<View> panels = new ArrayList<>();
		private final Rectangle[] swatches = new Rectangle[Constants.MAX_PLAYERS + 1];
		private final Rectangle[] names = new Rectangle[Constants.MAX_PLAYERS + 1];
		private final boolean[] swatchHover = new boolean[Constants.MAX_PLAYERS + 1];
		private final boolean[] nameHover = new boolean[Constants.MAX_PLAYERS + 1];

		Window(final int width, final int height)
		{
			this.width = width;
			this.height = height;
			for (int i = 0; i <= Constants.MAX_PLAYERS; ++i)
			{
				swatches[i] = new Rectangle();
				names[i] = new Rectangle();
				manager().aiSelected()[i] = new AIDetails(manager(), null, i, "Human");
			}
		}

		/** Paints as MainWindowDesktop does. */
		BufferedImage paint()
		{
			final BufferedImage image = new BufferedImage(width, height, BufferedImage.TYPE_INT_ARGB);
			final Graphics2D g2d = image.createGraphics();
			g2d.setRenderingHint(RenderingHints.KEY_ANTIALIASING, RenderingHints.VALUE_ANTIALIAS_ON);
			g2d.setRenderingHint(RenderingHints.KEY_RENDERING, RenderingHints.VALUE_RENDER_QUALITY);
			g2d.setRenderingHint(RenderingHints.KEY_INTERPOLATION, RenderingHints.VALUE_INTERPOLATION_BICUBIC);
			g2d.setRenderingHint(RenderingHints.KEY_COLOR_RENDERING, RenderingHints.VALUE_COLOR_RENDER_QUALITY);
			g2d.setRenderingHint(RenderingHints.KEY_ALPHA_INTERPOLATION, RenderingHints.VALUE_ALPHA_INTERPOLATION_QUALITY);
			g2d.setRenderingHint(RenderingHints.KEY_TEXT_ANTIALIASING, RenderingHints.VALUE_TEXT_ANTIALIAS_ON);
			g2d.setColor(Color.white);
			g2d.fillRect(0, 0, width, height);
			g2d.setClip(0, 0, width, height);

			panels.clear();
			graphicsCache().allDrawnComponents().clear();
			final BoardView board = new BoardView(this, false);
			panels.add(board);
			panels.add(new PlayerView(this, false, false));
			for (final View panel : panels)
				if (g2d.getClipBounds().intersects(panel.placement()))
					panel.paint(g2d);
			g2d.dispose();
			return image;
		}

		@Override public int width() { return width; }
		@Override public int height() { return height; }
		@Override public List<View> getPanels() { return panels; }
		@Override public Rectangle[] playerSwatchList() { return swatches; }
		@Override public Rectangle[] playerNameList() { return names; }
		@Override public boolean[] playerSwatchHover() { return swatchHover; }
		@Override public boolean[] playerNameHover() { return nameHover; }

		// Nothing below is reached when only drawing
		@Override public tournament.Tournament tournament() { return null; }
		@Override public void setTournament(final tournament.Tournament t) {}
		@Override public void reportError(final String error) { System.err.println(error); }
		@Override public void repaintComponentBetweenPoints(final Context context, final other.location.Location from, final Point start, final Point end) {}
		@Override public void showPuzzleDialog(final int site) {}
		@Override public void showPossibleMovesDialog(final Context context, final main.collections.FastArrayList<Move> moves) {}
		@Override public void saveTrial() {}
		@Override public void playSound(final String name) {}
		@Override public void setVolatileMessage(final String text) {}
		@Override public void writeTextToFile(final String file, final String text) {}
		@Override public void resetMenuGUI() {}
		@Override public void showSettingsDialog() {}
		@Override public void showOtherDialog(final main.collections.FastArrayList<Move> moves) {}
		@Override public void showInfoDialog() {}
		@Override public org.json.JSONObject getNameFromJar() { return null; }
		@Override public org.json.JSONObject getNameFromJson() { return null; }
		@Override public org.json.JSONObject getNameFromAiDef() { return null; }
		@Override public void loadGameFromName(final String name, final List<String> options, final boolean debug) {}
		@Override public void addTextToStatusPanel(final String text) {}
		@Override public void addTextToAnalysisPanel(final String text) {}
		@Override public void selectAnalysisTab() {}
		@Override public void repaint() {}
		@Override public void reportForfeit(final int player) {}
		@Override public void reportTimeout(final int player) {}
		@Override public void reportDrawAgreed() {}
		@Override public void updateFrameTitle(final boolean menu) {}
		@Override public void updateTabs(final Context context) {}
		@Override public void repaintTimerForPlayer(final int player) {}
		@Override public void setTemporaryMessage(final String text) {}
		@Override public void refreshNetworkDialog() {}
		@Override public void actionPerformed(final java.awt.event.ActionEvent e) {}
		@Override public void itemStateChanged(final java.awt.event.ItemEvent e) {}
		@Override public void repaint(final Rectangle area) {}
	}
}
