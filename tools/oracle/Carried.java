import java.io.FileOutputStream;
import java.io.OutputStream;
import java.io.PrintStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.List;
import java.util.Set;
import java.util.TreeSet;
import java.util.stream.Stream;

import compiler.Compiler;
import game.Game;
import main.grammar.Description;

/**
 * Plays the jobs of Traces again and notes which parts of the language were carried out, not only named. A game
 * with its default choices also replays its recordings.
 *
 * Usage: Carried jobs.tsv part parts recordings-dir out   with -javaagent:recorder.jar and -Dcap=60000
 * Writes the game, the choice, how the play went, what was carried out and what was created but never used.
 */
public class Carried
{
	private static List<Path> recordings(final Path folder) throws Exception
	{
		if (!Files.isDirectory(folder)) return List.of();
		try (Stream<Path> files = Files.list(folder))
		{
			return files.filter(p -> p.toString().endsWith(".txt")).sorted().toList();
		}
	}

	/** Replays the recordings of a game, on a thread of its own as Traces does. */
	private static String replay(final Path lud, final List<Path> recordings) throws InterruptedException
	{
		final List<String> results = new ArrayList<>();
		final Thread thread = new Thread(() ->
		{
			for (final Path recording : recordings)
				try
				{
					final Game game = (Game) Compiler.compileTest(new Description(Files.readString(lud)), false);
					results.add(Survey.replay(game, recording).split("[:@]")[0]);
				}
				catch (final Throwable e) { results.add(e.getClass().getSimpleName()); }
		});
		thread.start();
		thread.join();
		return String.join(" ", results);
	}

	public static void main(final String[] a) throws Exception
	{
		final List<String> jobs = Files.readAllLines(Paths.get(a[0]));
		System.setOut(new PrintStream(OutputStream.nullOutputStream()));
		try (PrintStream out = new PrintStream(new FileOutputStream(a[4]), true, "UTF-8"))
		{
			for (int i = Integer.parseInt(a[1]); i < jobs.size(); i += Integer.parseInt(a[2]))
			{
				final String[] job = jobs.get(i).split("\t");
				final String game = job[2], choice = job[3];
				job[job.length - 1] = "/dev/null";
				Recorder.clear();
				String result = Traces.onItsOwn(job).split(" ")[0];
				if (choice.equals("default"))
					result += " " + replay(Paths.get(job[1]).resolve(game + ".lud"), recordings(Paths.get(a[3]).resolve(game)));
				final Set<String> ran = new TreeSet<>(), not = new TreeSet<>();
				Recorder.addCarriedOut(ran, not);
				out.println(String.join("\t", game, choice, result, String.join(",", ran), String.join(",", not)));
			}
		}
		System.exit(0);
	}
}
