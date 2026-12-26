package cc112.net.minecraft.util.math;

/** 1.12.2 MathHelper subset (SRG names). Uses exact Java math so animations match the original. */
public final class MathHelper {
    private MathHelper() {}
    public static float func_76126_a(float v) { return (float) Math.sin(v); }   // sin
    public static float func_76134_b(float v) { return (float) Math.cos(v); }   // cos
    public static float func_76129_c(float v) { return (float) Math.sqrt(v); }  // sqrt
    public static float func_76135_e(float v) { return v >= 0.0F ? v : -v; }    // abs
    public static int func_76128_c(double v) { int i = (int) v; return v < (double) i ? i - 1 : i; } // floor(double)
    public static int func_76141_d(float v) { int i = (int) v; return v < (float) i ? i - 1 : i; }   // floor(float)
    public static int func_76123_f(float v) { int i = (int) v; return v > (float) i ? i + 1 : i; }   // ceil
    public static double func_181159_b(double y, double x) { return Math.atan2(y, x); }              // atan2
    public static float func_76131_a(float v, float lo, float hi) { return v < lo ? lo : (v > hi ? hi : v); } // clamp
    public static float func_76142_g(float v) { v = v % 360.0F; if (v >= 180.0F) v -= 360.0F; if (v < -180.0F) v += 360.0F; return v; } // wrapDegrees
}
