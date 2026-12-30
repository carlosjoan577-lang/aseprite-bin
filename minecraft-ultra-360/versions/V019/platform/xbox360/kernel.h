/* Funções do kernel do Xbox 360 usadas pelo jogo (números de ordem em inicio.S). */
#ifndef KERNEL_H
#define KERNEL_H
#include <stdint.h>
typedef struct { uint16_t len, max; const char *s; } NomeA;
typedef struct { uint32_t raiz; NomeA *nome; uint32_t atributos; } Objeto;
typedef struct { uint32_t estado, info; } EstadoIO;
typedef struct { uint32_t pacote; uint16_t botoes; uint8_t lt, rt; int16_t lx, ly, rx, ry; } Controle;
uint32_t XamInputGetState(uint32_t usuario, uint32_t flags, Controle *);
uint32_t XamInputSetState(uint32_t usuario, uint32_t flags, const uint16_t motores[2], uint32_t, uint32_t, uint32_t); /* os três últimos vão zerados */
void XamLoaderLaunchTitle(const char *, uint32_t);
uint32_t XamUserGetName(uint32_t usuario, char *, uint32_t n); /* até 15 letras e o zero; sem perfil devolve erro */
/* O pedido volta na hora com 997 e termina depois: resultado e texto só valem quando `resultado` deixa de ser 997. */
typedef struct { volatile uint32_t resultado, tamanho; uint32_t contexto, evento, rotina, dado; volatile uint32_t erro; } Pedido;
uint32_t XamShowKeyboardUI(uint32_t usuario, uint32_t flags, const uint16_t *padrao, const uint16_t *titulo, const uint16_t *sobre, uint16_t *texto, uint32_t n, Pedido *);
int32_t NtCreateEvent(uint32_t *h, const Objeto *, uint32_t tipo, uint32_t aceso);
void DbgPrint(const char *, const char *);
uint32_t KeDelayExecutionThread(uint32_t modo, uint32_t alerta, const int64_t *);
void *MmAllocatePhysicalMemoryEx(uint32_t flags, uint32_t n, uint32_t prot, uint32_t min, uint32_t max, uint32_t alinha);
uint32_t MmGetPhysicalAddress(const void *);
int32_t NtAllocateVirtualMemory(void **, uint32_t *n, uint32_t tipo, uint32_t prot, uint32_t depuracao);
int32_t NtClose(uint32_t);
int32_t NtCreateFile(uint32_t *h, uint32_t acesso, const Objeto *, EstadoIO *, const int64_t *, uint32_t atrib, uint32_t partilha, uint32_t modo, uint32_t opcoes);
int32_t NtFlushBuffersFile(uint32_t h, EstadoIO *);
int32_t NtFreeVirtualMemory(void **, uint32_t *n, uint32_t tipo, uint32_t depuracao);
typedef struct { uint32_t proxima, indice; uint64_t datas[4], fim, ocupa; uint32_t atributos, letras; char nome[]; } Entrada;
int32_t NtQueryDirectoryFile(uint32_t h, uint32_t evento, void *apc, void *ctx, EstadoIO *, void *, uint32_t n, const NomeA *padrao, uint32_t recomeca);
int32_t NtReadFile(uint32_t h, uint32_t evento, void *apc, void *ctx, EstadoIO *, void *, uint32_t n, const int64_t *);
uint32_t KeQueryPerformanceFrequency(void);
int32_t ExCreateThread(uint32_t *h, uint32_t pilha, uint32_t *id, void *partida, void *rotina, void *dado, uint32_t modo /* no byte de cima, em qual das seis linhas do processador */);
void ExTerminateThread(uint32_t);
int32_t NtWriteFile(uint32_t h, uint32_t evento, void *apc, void *ctx, EstadoIO *, const void *, uint32_t n, const int64_t *);
void VdEnableRingBufferRPtrWriteBack(uint32_t fis, uint32_t log2);
void VdGetSystemCommandBuffer(void *, uint32_t *);
uint32_t VdInitializeEngines(uint32_t, void *, void *, const void *pfp, const void *me);
void VdInitializeRingBuffer(uint32_t fis, uint32_t log2);
void VdQueryVideoMode(uint32_t *);
void VdSetGraphicsInterruptCallback(void (*)(void), void *);
void VdSetSystemCommandBufferGpuIdentifierAddress(void *); /* endereço da CPU, não o físico */
void VdSwap(uint32_t *cmd, const uint32_t *textura, uint32_t *retorno, void *sistema, uint32_t sistema2, uint32_t *tela, uint32_t *formato, uint32_t *cor, uint32_t *larg, uint32_t *alt);
void VdCallGraphicsNotificationRoutines(uint32_t evento, const void *);
void VdShutdownEngines(void);
uint32_t XAudioRegisterRenderDriverClient(const void *cliente, uint32_t *driver);
uint32_t XAudioUnregisterRenderDriverClient(uint32_t driver);
extern uint8_t *const __imp_KeTimeStampBundle;
static inline uint32_t agora_ms(void) { return *(volatile uint32_t *)(__imp_KeTimeStampBundle + 16); }
static inline void espera_ms(uint32_t ms) { int64_t t = -10000ll * ms; KeDelayExecutionThread(0, 0, &t); }
#endif
