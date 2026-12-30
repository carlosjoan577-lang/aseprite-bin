/* Som: fila de quadros que o kernel busca a cada 5,33 ms (audio_volta, em inicio.S). O laço do jogo enche o que estiver vago.
   Um quadro são 256 amostras de 6 canais a 48 kHz, um canal depois do outro: esquerda, direita, centro, grave, trás. */
#include "audio.h"
#include "kernel.h"
enum { QUADROS = 32 /* potência de dois, usada também em inicio.S */, ADIANTE = 14 /* 75 ms */, ADIANTE_MAX = 30 /* os outros o kernel ainda pode ler */, FLOATS = 6 * 256 };
float *g_audio_quadros; /* QUADROS e mais um de silêncio */
volatile uint32_t g_audio_driver, g_audio_prontos, g_audio_tomados, g_audio_mudos;
void audio_volta(void);
int audio_abre(void) {
    static struct { void (*volta)(void); uint32_t contexto; } cliente = {audio_volta, 0};
    if (g_audio_driver) return 0;
    if (!g_audio_quadros) {
        float *q = MmAllocatePhysicalMemoryEx(0, (QUADROS + 1) * FLOATS * 4, 4, 0, 0xFFFFFFFF, 0); if (!q) return 1;
        for (uint32_t i = 0; i < (QUADROS + 1) * FLOATS; i++) q[i] = 0;
        g_audio_quadros = q;
    }
    g_audio_prontos = g_audio_tomados = g_audio_mudos = 0;
    uint32_t d = 0; if (XAudioRegisterRenderDriverClient(&cliente, &d)) return 2;
    __asm__ volatile("sync"); g_audio_driver = d; return 0;
}
/* Próximo quadro vago, ou nada. Só esquerda e direita são usados. */
static uint32_t g_adiante = ADIANTE;
float *audio_vago(void) { return g_audio_driver && g_audio_prontos - g_audio_tomados < g_adiante ? g_audio_quadros + g_audio_prontos % QUADROS * FLOATS : 0; }
/* Uma vez por quadro do jogo: a fila cresce se houve falha e encolhe depois de cinco segundos sem nenhuma. */
void audio_ritmo(void) {
    static uint32_t mudos, desde; uint32_t m = g_audio_mudos, t = g_audio_tomados;
    if (m != mudos) { mudos = m; desde = t; g_adiante = g_adiante + 4 > ADIANTE_MAX ? ADIANTE_MAX : g_adiante + 4; }
    else if (t - desde > 940) { desde = t; if (g_adiante > ADIANTE) g_adiante--; }
}
void audio_manda(void) { __asm__ volatile("sync"); g_audio_prontos++; }
uint32_t audio_conta(uint32_t qual) { return qual ? g_audio_mudos : g_audio_tomados; }
void audio_fecha(void) { uint32_t d = g_audio_driver; if (!d) return; XAudioUnregisterRenderDriverClient(d); g_audio_driver = 0; espera_ms(20); }
