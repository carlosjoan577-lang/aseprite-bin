package net.minecraft.client.renderer;
import baker.GL;
public class GlStateManager {
    public static void func_179094_E() { GL.push(); }
    public static void func_179121_F() { GL.pop(); }
    public static void func_179109_b(float x, float y, float z) { GL.translate(x, y, z); }
    public static void func_179137_b(double x, double y, double z) { GL.translate(x, y, z); }
    public static void func_179152_a(float x, float y, float z) { GL.scale(x, y, z); }
    public static void func_179139_a(double x, double y, double z) { GL.scale(x, y, z); }
    public static void func_179114_b(float a, float x, float y, float z) { GL.rotate(a, x, y, z); }
    public static void func_179096_D() { GL.identity(); }
    public static void func_179131_c(float r, float g, float b, float a) { GL.color(r, g, b, a); }
    public static void func_179124_c(float r, float g, float b) { GL.color(r, g, b, 1); }
    public static void func_179117_G() { GL.color(1, 1, 1, 1); }
    public static void func_179147_l() { GL.blend(true); }
    public static void func_179084_k() { GL.blend(false); }
    public static void func_179112_b(int s, int d) { GL.blendFunc(s, d); }
    public static void func_179145_e() { GL.lighting(true); }
    public static void func_179140_f() { GL.lighting(false); }
    public static void func_179089_o() { GL.cull(true); }
    public static void func_179129_p() { GL.cull(false); }
    public static void func_179148_o(int l) { GL.call(l); }
    public static void func_187423_f(int l, int m) { GL.newList(l); }
    public static void func_187415_K() { GL.endList(); }
}
