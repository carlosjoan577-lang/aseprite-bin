package net.minecraft.util.math;
public class MathHelper {
    public static float func_76126_a(float f) { return (float) Math.sin(f); } public static float func_76134_b(float f) { return (float) Math.cos(f); }
    public static float func_76129_c(float f) { return (float) Math.sqrt(f); } public static float func_76133_a(double d) { return (float) Math.sqrt(d); }
    public static int func_76141_d(float f) { return (int) Math.floor(f); } public static int func_76128_c(double d) { return (int) Math.floor(d); } public static int func_76123_f(float f) { return (int) Math.ceil(f); } public static int func_76143_f(double d) { return (int) Math.ceil(d); }
    public static float func_76135_e(float f) { return Math.abs(f); } public static int func_76125_a(int v, int a, int b) { return Math.max(a, Math.min(b, v)); } public static float func_76131_a(float v, float a, float b) { return Math.max(a, Math.min(b, v)); } public static double func_151237_a(double v, double a, double b) { return Math.max(a, Math.min(b, v)); }
    public static double func_151238_b(double a, double b, double t) { return t < 0 ? a : t > 1 ? b : a + (b - a) * t; } public static double func_181159_b(double a, double b) { return Math.atan2(a, b); }
    public static float func_76142_g(float f) { f %= 360; return f >= 180 ? f - 360 : f < -180 ? f + 360 : f; } public static double func_76138_g(double f) { f %= 360; return f >= 180 ? f - 360 : f < -180 ? f + 360 : f; }
}
