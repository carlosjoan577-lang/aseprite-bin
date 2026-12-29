/** Interface de teste: recebe o controle a cada quadro e guarda o estado que a tela mostra. Não aloca por quadro. */
public class Painel {
    static final int L = 1200, A = 190, RASTRO = 48;
    static class Cursor {
        float x = L / 2, y = A / 2;
        void move(int lx, int ly, int botoes) {
            float dx = zona(lx), dy = -zona(ly);
            if ((botoes & 1) != 0) dy -= 1; if ((botoes & 2) != 0) dy += 1; if ((botoes & 4) != 0) dx -= 1; if ((botoes & 8) != 0) dx += 1;
            x = limita(x + dx * 9, L - 1); y = limita(y + dy * 9, A - 1);
        }
        static float zona(int v) { return Math.abs(v) < 7849 ? 0 : v / 32768f; }
        static float limita(float v, int m) { return v < 0 ? 0 : v > m ? m : v; }
    }
    static final Cursor cursor = new Cursor();
    static final int[] rastro = new int[RASTRO];
    static int quadros, toques, antes, rodadas = 1;

    /** Devolve 1 se A foi apertado agora (rodar os testes de novo), 2 se BACK+START, senão 0. */
    static int passo(int botoes, int lx, int ly) {
        int novos = botoes & ~antes;
        antes = botoes; toques += Integer.bitCount(novos);
        cursor.move(lx, ly, botoes);
        rastro[quadros++ % RASTRO] = (int) cursor.x << 16 | (int) cursor.y;
        if ((botoes & 0x30) == 0x30) return 2;
        if ((novos & 0x1000) == 0) return 0;
        rodadas++;
        return 1;
    }
    static int ponto(int i) { return quadros > i ? rastro[(quadros - 1 - i) % RASTRO] : -1; }
    static int toques() { return toques; }
    static int rodadas() { return rodadas; }
}
