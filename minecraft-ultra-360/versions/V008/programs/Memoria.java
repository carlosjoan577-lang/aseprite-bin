import java.util.function.IntSupplier;

/** Exercita a memória da runtime. sonda() é do teste: conta os objetos vivos com a fase de marcação do futuro coletor. */
public class Memoria {
    static class No { No prox; int v; No(int v, No p) { this.v = v; prox = p; } }
    static class Filho extends No { Object[] extra; String nome; Filho(int v, No p) { super(v, p); extra = new Object[]{new int[3], new No(v, null)}; nome = "n" + v; } }
    static No raiz;
    static IntSupplier fn;

    static native int sonda();

    /** Cada Filho traz 5 objetos: ele, extra, int[3], No e o texto. */
    static void monta(int n) { for (int i = 0; i < n; i++) raiz = new Filho(i, raiz); }
    static void solta() { raiz = null; }
    static int soma() { int s = 0; for (No x = raiz; x != null; x = x.prox) s += x.v + ((No) ((Filho) x).extra[1]).v; return s; }

    /** A lista só existe em variável local enquanto sonda() roda. */
    static int local(int n) { No a = null; for (int i = 0; i < n; i++) a = new No(i, a); int v = sonda(); int c = 0; for (No x = a; x != null; x = x.prox) c++; return c == n ? v : -1; }
    /** O vetor só é alcançado pela captura de uma lambda. */
    static void captura(int n) { No[] t = new No[n]; for (int i = 0; i < n; i++) t[i] = new No(i, null); fn = () -> t.length; }
    static int chama() { return fn.getAsInt(); }
    static boolean mesmoTexto() { String a = "igual", b = "igual"; return a == b; }
    /** Enche o heap até a runtime recusar. */
    static int esgota() { Object[] t = new Object[4096]; int n = 0; try { for (;;) t[n++ & 4095] = new byte[40000]; } catch (OutOfMemoryError e) { return n; } }
}
