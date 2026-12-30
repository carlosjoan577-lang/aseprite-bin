import java.util.function.IntBinaryOperator;

/** Exercita o que um mod usa. rodar(semente) devolve um número que tem de ser igual no Java e no PowerPC. */
public class Prova {
    static final String NOME = "prova";
    static int contador = 7;
    static final int[] TAB = new int[64];
    static { for (int i = 0; i < 64; i++) TAB[i] = i * i ^ 0x5a; contador += 3; }

    interface Alvo { int dano(int base); default int dobro(int b) { return dano(b) * 2; } }
    static abstract class Bicho implements Alvo {
        double x, y, z; float giro; int vida = 20; long tick;
        final int id;
        Bicho(int id) { this.id = id; }
        abstract void ia(Mundo m);
        void passo(Mundo m) { tick++; ia(m); giro = giro * 0.91f + (float) (x * 0.1); if (y < m.chao(x, z)) y = m.chao(x, z); }
        public int dano(int b) { return b - (vida >> 2); }
    }
    static class Freddy extends Bicho {
        Freddy(int i) { super(i); vida = 100; }
        void ia(Mundo m) {
            Bicho a = m.perto(this);
            if (a == null) { x += 0.05; return; }
            double dx = a.x - x, dz = a.z - z, d = Math.sqrt(dx * dx + dz * dz);
            if (d < 1.5) a.vida -= dobro(9) & 3; else { x += dx / d * 0.23; z += dz / d * 0.23; }
        }
        public int dano(int b) { return super.dano(b) + 30; }
    }
    static class Foxy extends Freddy {
        Foxy(int i) { super(i); }
        void ia(Mundo m) { super.ia(m); if ((tick & 7) == 0) super.ia(m); y -= 0.08 * 0.98; }
    }
    static class Slime extends Bicho {
        Slime(int i) { super(i); }
        void ia(Mundo m) { y += m.sorte(10) == 0 ? 0.42 : -0.08; x += (m.sorte(3) - 1) * 0.1; z += Math.floor(x) * 0.01; }
    }
    static class Mundo {
        long s; Bicho[] b; byte[][] alt = new byte[16][16];
        Mundo(int semente, int n) {
            s = (semente ^ 0x5DEECE66DL) & ((1L << 48) - 1);
            for (int i = 0; i < 256; i++) alt[i >> 4][i & 15] = (byte) (sorte(300) - 150);
            b = new Bicho[n];
            for (int i = 0; i < n; i++) {
                switch (sorte(3)) { case 0: b[i] = new Freddy(i); break; case 1: b[i] = new Foxy(i); break; default: b[i] = new Slime(i); }
                b[i].x = sorte(160) / 10.0; b[i].z = sorte(160) / 10.0;
            }
        }
        /** java.util.Random */
        int sorte(int n) { s = s * 0x5DEECE66DL + 0xBL & (1L << 48) - 1; int r = (int) (s >>> 17); return r % n; }
        double chao(double x, double z) { return alt[(int) Math.floor(x) & 15][(int) Math.floor(z) & 15] / 32.0; }
        Bicho perto(Bicho e) {
            Bicho r = null; double m = 1e9;
            for (Bicho o : b) if (o != e && !(o instanceof Freddy)) { double d = (o.x - e.x) * (o.x - e.x) + (o.z - e.z) * (o.z - e.z); if (d < m) { m = d; r = o; } }
            return r;
        }
    }

    static int excecoes(int n) {
        int r = 0;
        for (int i = -2; i < 3; i++) {
            try {
                try { r += 100 / i; r += TAB[n + i * 40]; }
                catch (ArithmeticException e) { r += 1000; }
                finally { r ^= 0x33; }
                Object o = i == 1 ? (Object) TAB : null;
                r += ((int[]) o).length;
            } catch (ArrayIndexOutOfBoundsException e) { r += 7; }
            catch (NullPointerException e) { r *= 3; }
        }
        return r;
    }

    static int borda(int s) {
        double nan = 0.0 / (s & 0), g = 1e30 * (s | 1);
        long l = Long.MIN_VALUE;
        int r = (int) nan + (int) g + (int) (long) g + Integer.MIN_VALUE / (s | -1) + (int) (l / -1) + (int) (l % 7);
        r += (nan > 1 ? 1 : 2) + (nan < 1 ? 4 : 8) + (s << 33) + (s >>> 37) + (int) ((long) s << 65) + (byte) s + (char) s + (short) (s * 77);
        float f = s * 1.1f;
        return r + (int) (f % 3.7f * 1000) + (int) (-7.5 % 2 * 10) + -7 / 2 + -7 % 3;
    }

    static int lambdas(int s) {
        int k = s & 15;
        IntBinaryOperator f = (a, b) -> a * k + b, g = Math::max;
        Alvo t = b -> b + k;
        long acc = 0; int i = 0;
        do { acc += f.applyAsInt(i, 3) ^ g.applyAsInt(i, k) ^ t.dobro(i); i++; if (i == 9) continue; acc <<= 1; } while (i < 20);
        return (int) (acc ^ acc >>> 32);
    }

    public static int rodar(int semente) {
        Mundo m = new Mundo(semente, 24);
        for (int t = 0; t < 100; t++) for (Bicho b : m.b) b.passo(m);
        int h = contador + excecoes(semente & 63) * 31 + borda(semente) * 17 + lambdas(semente);
        for (Bicho b : m.b) {
            long x = Double.doubleToRawLongBits(b.x) ^ Double.doubleToRawLongBits(b.y) * 31 ^ Double.doubleToRawLongBits(b.z) * 17;
            h = h * 31 + (int) (x ^ x >>> 32) + b.vida + Float.floatToRawIntBits(b.giro) + b.dano(5);
        }
        return h + (NOME + semente + 'c' + (long) h).hashCode();
    }

    public static void main(String[] a) { for (int i = 0; i < Integer.parseInt(a[0]); i++) System.out.println(rodar(i * 7919 - 3000)); }
}
