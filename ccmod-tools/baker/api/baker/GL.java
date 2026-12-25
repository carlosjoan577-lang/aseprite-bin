package baker;
import java.util.*;
/** Gravador de GL: pilha de matrizes e lista de desenhos, com a cadeia pai->filho de cada desenho. */
public final class GL {
    public static final class Quad { public final float[] v = new float[20]; }            // 4 x (x,y,z,u,v)
    public static final class Draw {
        public int mesh, parent = -1; public List<Quad> quads; public double[] m; public List<double[]> ops;   // ops desde o pai: {tipo, args...}
        public String tex; public float[] color; public boolean blend, additive, fullbright, cull;
    }
    private static final class Level { double[] m; int last; ArrayList<double[]> ops; Level(double[] m, int last, ArrayList<double[]> o) { this.m = m; this.last = last; ops = o; } }
    public static final int T = 1, R = 2, S = 3, M = 4;
    private static ArrayDeque<Level> stack = new ArrayDeque<>();
    public static List<Draw> draws = new ArrayList<>();
    private static final Map<Integer, List<Quad>> lists = new HashMap<>();
    private static List<Quad> compiling; private static double[] compileBase;
    private static int nextList = 1, immediate = 1 << 20;
    public static String tex = ""; private static float[] color = {1, 1, 1, 1}; private static boolean blend, additive, light = true, cull = true;
    public static double[] ident() { return new double[]{1,0,0,0, 0,1,0,0, 0,0,1,0, 0,0,0,1}; }
    static { reset(); }
    public static void reset() { stack.clear(); stack.push(new Level(ident(), -1, new ArrayList<>())); draws = new ArrayList<>(); tex = ""; color = new float[]{1, 1, 1, 1}; blend = additive = false; light = true; cull = true; bright = false; }
    public static double[] mul(double[] a, double[] b) {                                       // linha x coluna, vetor coluna
        double[] r = new double[16];
        for (int i = 0; i < 4; i++) for (int j = 0; j < 4; j++) { double s = 0; for (int k = 0; k < 4; k++) s += a[i * 4 + k] * b[k * 4 + j]; r[i * 4 + j] = s; }
        return r;
    }
    private static void op(double[] m, double... o) { Level l = stack.peek(); l.m = mul(l.m, m); l.ops.add(o); }
    public static void push() { Level l = stack.peek(); stack.push(new Level(l.m, l.last, new ArrayList<>(l.ops))); }
    public static void pop() { if (stack.size() > 1) stack.pop(); }
    public static void translate(double x, double y, double z) { double[] m = ident(); m[3] = x; m[7] = y; m[11] = z; op(m, T, x, y, z); }
    public static void scale(double x, double y, double z) { double[] m = ident(); m[0] = x; m[5] = y; m[10] = z; op(m, S, x, y, z); }
    public static void rotate(double deg, double x, double y, double z) {
        double n = Math.sqrt(x * x + y * y + z * z); if (n == 0) return; x /= n; y /= n; z /= n;
        double a = Math.toRadians(deg), c = Math.cos(a), s = Math.sin(a), t = 1 - c;
        op(new double[]{t*x*x+c, t*x*y-s*z, t*x*z+s*y, 0, t*x*y+s*z, t*y*y+c, t*y*z-s*x, 0, t*x*z-s*y, t*y*z+s*x, t*z*z+c, 0, 0,0,0,1}, R, a, x, y, z);
    }
    public static void identity() { stack.peek().m = ident(); }
    public static double[] matrix() { return stack.peek().m; }
    public static int genList() { return nextList++; }
    public static void newList(int id) { compiling = new ArrayList<>(); lists.put(id, compiling); compileBase = stack.peek().m; push(); }
    public static void endList() { compiling = null; pop(); }
    public static void call(int id) { List<Quad> q = lists.get(id); if (q != null && !q.isEmpty()) emit(id, q); }
    public static void quads(List<Quad> q) { if (q.isEmpty()) return; if (compiling != null) compiling.addAll(q); else emit(immediate++, q); }
    public static boolean bright;
    private static void emit(int id, List<Quad> q) {
        Level l = stack.peek(); Draw d = new Draw(); d.mesh = id; d.quads = q; d.m = l.m; d.parent = l.last; d.ops = l.ops; d.tex = tex; d.color = color.clone();
        d.blend = blend; d.additive = additive; d.fullbright = bright || !light; d.cull = cull; draws.add(d); l.last = draws.size() - 1; l.ops = new ArrayList<>();
    }
    public static void color(float r, float g, float b, float a) { color = new float[]{r, g, b, a}; }
    public static void blend(boolean b) { blend = b; if (!b) additive = false; }
    public static void blendFunc(int s, int d) { additive = d == 1; }
    public static void lighting(boolean b) { light = b; }
    public static void cull(boolean b) { cull = b; }
    public static void lightmap(float u, float v) { bright = u >= 200 && v >= 200; }
}
