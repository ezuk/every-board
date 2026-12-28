import java.io.*;
import java.util.*;

/** Writes angles with their StrictMath sine and cosine as hexadecimal bits, for the Rust maths test. */
public class MathVectors
{
	public static void main(final String[] a) throws Exception
	{
		final Random r = new Random(7);
		try (PrintStream out = new PrintStream(a[0]))
		{
			out.println("# angle, sine, cosine: Java StrictMath, written by tools/oracle/MathVectors.java");
			for (int i = 0; i < 6000; ++i)
			{
				final double x = i >= 4000 ? nearTurn(r) : switch (i % 4)
				{
					case 0 -> (r.nextDouble() * 2 - 1) * 7;
					case 1 -> Math.PI * (r.nextInt(97) - 48) / (1 + r.nextInt(24));
					case 2 -> Math.toRadians(r.nextInt(1441) - 720);
					default -> (r.nextDouble() * 2 - 1) * 5000;
				};
				out.println(hex(x) + " " + hex(StrictMath.sin(x)) + " " + hex(StrictMath.cos(x)));
			}
		}
	}

	/** An angle next to a multiple of an eighth of a turn, where fdlibm changes its way of working. */
	static double nearTurn(final Random r)
	{
		final double turn = Math.PI / 4 * (r.nextInt(161) - 80);
		if (r.nextInt(3) == 0)
			return turn * (1 + Math.scalb(r.nextDouble() - 0.5, -r.nextInt(50)));
		return turn + (r.nextInt(2001) - 1000) * Math.ulp(turn);
	}

	static String hex(final double d) { return Long.toHexString(Double.doubleToRawLongBits(d)); }
}
