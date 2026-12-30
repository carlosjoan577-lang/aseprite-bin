package net.minecraft.client.renderer;
import baker.GL;
import java.util.*;
public class BufferBuilder {
    private final ArrayList<float[]> v = new ArrayList<>(); private float[] c = new float[5]; private int mode = 7; private double ox, oy, oz;
    public void func_181668_a(int m, net.minecraft.client.renderer.vertex.VertexFormat f) { mode = m; v.clear(); }
    public BufferBuilder func_181662_b(double x, double y, double z) { c[0] = (float) (x + ox); c[1] = (float) (y + oy); c[2] = (float) (z + oz); return this; }
    public BufferBuilder func_187315_a(double u, double w) { c[3] = (float) u; c[4] = (float) w; return this; }
    public BufferBuilder func_181663_c(float x, float y, float z) { return this; }
    public BufferBuilder func_181666_a(float r, float g, float b, float a) { return this; }
    public BufferBuilder func_181669_b(int r, int g, int b, int a) { return this; }
    public BufferBuilder func_187314_a(int a, int b) { return this; }
    public void func_178969_c(double x, double y, double z) { ox = x; oy = y; oz = z; }
    public void func_181675_d() { v.add(c); c = new float[5]; }
    public void quad(GL.Quad q) { for (int i = 0; i < 4; i++) v.add(Arrays.copyOfRange(q.v, i * 5, i * 5 + 5)); }
    void flush() {
        ArrayList<GL.Quad> out = new ArrayList<>(); int n = v.size();
        if (mode == 7) for (int i = 0; i + 3 < n; i += 4) out.add(q(i, i + 1, i + 2, i + 3));
        else if (mode == 4) for (int i = 0; i + 2 < n; i += 3) out.add(q(i, i + 1, i + 2, i + 2));
        else if (mode == 5) for (int i = 0; i + 2 < n; i++) out.add((i & 1) == 0 ? q(i, i + 1, i + 2, i + 2) : q(i + 1, i, i + 2, i + 2));
        else if (mode == 6) for (int i = 1; i + 1 < n; i++) out.add(q(0, i, i + 1, i + 1));
        v.clear(); GL.quads(out);
    }
    private GL.Quad q(int... i) { GL.Quad q = new GL.Quad(); for (int k = 0; k < 4; k++) System.arraycopy(v.get(i[k]), 0, q.v, k * 5, 5); return q; }
}
