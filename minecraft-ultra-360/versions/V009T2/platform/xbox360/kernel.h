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
void DbgPrint(const char *, const char *);
uint32_t KeDelayExecutionThread(uint32_t modo, uint32_t alerta, const int64_t *);
void *MmAllocatePhysicalMemoryEx(uint32_t flags, uint32_t n, uint32_t prot, uint32_t min, uint32_t max, uint32_t alinha);
uint32_t MmGetPhysicalAddress(const void *);
int32_t NtAllocateVirtualMemory(void **, uint32_t *n, uint32_t tipo, uint32_t prot, uint32_t depuracao);
int32_t NtClose(uint32_t);
int32_t NtCreateFile(uint32_t *h, uint32_t acesso, const Objeto *, EstadoIO *, const int64_t *, uint32_t atrib, uint32_t partilha, uint32_t modo, uint32_t opcoes);
int32_t NtFlushBuffersFile(uint32_t h, EstadoIO *);
int32_t NtFreeVirtualMemory(void **, uint32_t *n, uint32_t tipo, uint32_t depuracao);
int32_t NtReadFile(uint32_t h, uint32_t evento, void *apc, void *ctx, EstadoIO *, void *, uint32_t n, const int64_t *);
uint32_t KeQueryPerformanceFrequency(void);
int32_t NtWriteFile(uint32_t h, uint32_t evento, void *apc, void *ctx, EstadoIO *, const void *, uint32_t n, const int64_t *);
void VdEnableRingBufferRPtrWriteBack(uint32_t fis, uint32_t log2);
void VdGetSystemCommandBuffer(void *, uint32_t *);
uint32_t VdInitializeEngines(uint32_t, void *, void *, const void *pfp, const void *me);
void VdInitializeRingBuffer(uint32_t fis, uint32_t log2);
void VdQueryVideoMode(uint32_t *);
void VdSetGraphicsInterruptCallback(void (*)(void), void *);
void VdSetSystemCommandBufferGpuIdentifierAddress(void *); /* endereço da CPU, não o físico */
void VdSwap(uint32_t *cmd, const uint32_t *textura, uint32_t *retorno, void *sistema, uint32_t sistema2, uint32_t *tela, uint32_t *formato, uint32_t *cor, uint32_t *larg, uint32_t *alt);
void KeEnterCriticalRegion(void);
void KeLeaveCriticalRegion(void);
void MmFreePhysicalMemory(uint32_t tipo, void *);
void RtlEnterCriticalSection(void *);
void RtlLeaveCriticalSection(void *);
void VdGetCurrentDisplayInformation(void *);
uint32_t VdInitializeScalerCommandBuffer(uint32_t orig_xy, uint32_t orig_wh, uint32_t sai_xy, uint32_t sai_wh, uint32_t tela_wh, uint32_t tipo_v, const void *par_v, uint32_t tipo_h, const void *par_h, const void *hw, uint32_t *cmd, uint32_t n);
uint32_t VdPersistDisplay(void *, void **);
uint32_t VdQueryVideoFlags(void);
uint32_t VdRetrainEDRAM(uint32_t, uint32_t **cmd, uint32_t n, uint32_t *, void *, uint32_t);
void VdRetrainEDRAMWorker(uint32_t);
void VdSetDisplayMode(uint32_t);
extern uint8_t *const __imp_KeTimeStampBundle;
extern const uint32_t *const __imp_VdGpuClockInMHz;
extern void *const __imp_VdHSIOCalibrationLock;
static inline uint32_t agora_ms(void) { return *(volatile uint32_t *)(__imp_KeTimeStampBundle + 16); }
static inline void espera_ms(uint32_t ms) { int64_t t = -10000ll * ms; KeDelayExecutionThread(0, 0, &t); }
#endif
