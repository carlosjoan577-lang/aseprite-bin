/* Entrada do XEX e pontes para o kernel.
   O kernel usa a ABI de 64 bits da Microsoft; o gcc -m32 usa a SysV. A ponte abre a área que o kernel
   pode sobrescrever (o chamado guarda r3-r10 acima de r1) e zera a metade alta dos argumentos. */
.machine "power4"
.section .bss
.balign 16
.globl g_pilha_base
g_pilha_base: .long 0
.text
.globl _start
_start:
    lis 11, g_pilha_base@ha
    stw 1, g_pilha_base@l(11)
    stwu 1, -64(1)
    bl principal
1:  b 1b

/* interrupção de vídeo: r3 = 0 no retorno vertical. Só usa registradores voláteis. */
.globl video_interrupcao
video_interrupcao:
    cmplwi 3, 0
    bnelr
    lis 11, 0x7FC8      /* o tratador também é chamado pela outra saída de vídeo: só conta a nossa */
    lwz 10, 0x6544(11)
    andi. 10, 10, 1
    beqlr
    lis 11, g_vblank@ha
    lwz 10, g_vblank@l(11)
    addi 10, 10, 1
    stw 10, g_vblank@l(11)
    blr

/* o sistema chama ao encerrar o jogo: deixa a GPU como a encontrou */
.globl video_encerra
video_encerra:
    lis 11, 0x7FC8
    li 10, 7
    stw 10, 0x3214(11)
    eieio
    li 10, 0x800
    stw 10, 0x3408(11)
    eieio
    blr

.macro PONTE nome, lib, ord
.section .rodata.imp, "a"
.globl __imp_\nome
__imp_\nome: .long (\lib << 16) | \ord
.section .text.thk, "ax"
.globl __thk_\nome
__thk_\nome: .long 0x01000000 | (\lib << 16) | \ord, 0x02000000 | (\lib << 16) | \ord
    mtctr 11
    bctr
.text
.globl \nome
\nome:
    mflr 0
    stw 0, 4(1)
    lwz 11, 8(1)        /* 9º ao 12º argumentos na SysV; quem recebe menos ignora o resto */
    lwz 12, 12(1)
    stwu 1, -176(1)
    stw 11, 0x54(1)     /* os mesmos na ABI do kernel */
    stw 12, 0x5C(1)
    lwz 11, 192(1)
    lwz 12, 196(1)
    stw 11, 0x64(1)
    stw 12, 0x6C(1)
    clrldi 3, 3, 32
    clrldi 4, 4, 32
    clrldi 5, 5, 32
    clrldi 6, 6, 32
    clrldi 7, 7, 32
    clrldi 8, 8, 32
    clrldi 9, 9, 32
    clrldi 10, 10, 32
    bl __thk_\nome
    lwz 0, 180(1)
    addi 1, 1, 176
    mtlr 0
    blr
.endm
.macro VARIAVEL nome, lib, ord
.section .rodata.imp, "a"
.globl __imp_\nome
__imp_\nome: .long (\lib << 16) | \ord
.endm
/* bibliotecas na ordem de tools/xex.py: 0 xam.xex, 1 xboxkrnl.exe */
PONTE XamInputGetState, 0, 0x191
PONTE XamInputSetState, 0, 0x192
PONTE XamLoaderLaunchTitle, 0, 0x1A4
PONTE DbgPrint, 1, 0x03
PONTE KeDelayExecutionThread, 1, 0x5A
PONTE KeQueryPerformanceFrequency, 1, 0x83
PONTE MmAllocatePhysicalMemoryEx, 1, 0xBA
PONTE MmGetPhysicalAddress, 1, 0xBE
PONTE NtAllocateVirtualMemory, 1, 0xCC
PONTE NtClose, 1, 0xCF
PONTE NtCreateFile, 1, 0xD2
PONTE NtFlushBuffersFile, 1, 0xDB
PONTE NtFreeVirtualMemory, 1, 0xDC
PONTE NtReadFile, 1, 0xF0
PONTE NtWriteFile, 1, 0xFF
PONTE VdEnableRingBufferRPtrWriteBack, 1, 0x1B6
PONTE VdGetSystemCommandBuffer, 1, 0x1BD
PONTE VdInitializeEngines, 1, 0x1C2
PONTE VdInitializeRingBuffer, 1, 0x1C3
PONTE VdQueryVideoMode, 1, 0x1CA
PONTE VdSetGraphicsInterruptCallback, 1, 0x1D5
PONTE VdSetSystemCommandBufferGpuIdentifierAddress, 1, 0x1D9
PONTE VdSwap, 1, 0x25B
PONTE KeEnterCriticalRegion, 1, 0x5F
PONTE KeLeaveCriticalRegion, 1, 0x7D
PONTE MmFreePhysicalMemory, 1, 0xBD
PONTE RtlEnterCriticalSection, 1, 0x125
PONTE RtlLeaveCriticalSection, 1, 0x130
PONTE VdGetCurrentDisplayInformation, 1, 0x1BA
PONTE VdInitializeScalerCommandBuffer, 1, 0x1C5
PONTE VdPersistDisplay, 1, 0x1C7
PONTE VdQueryVideoFlags, 1, 0x1C9
PONTE VdSetDisplayMode, 1, 0x1D3
PONTE VdRetrainEDRAM, 1, 0x269
PONTE VdRetrainEDRAMWorker, 1, 0x26A
VARIAVEL KeTimeStampBundle, 1, 0xAD
VARIAVEL VdGpuClockInMHz, 1, 0x1C0
VARIAVEL VdHSIOCalibrationLock, 1, 0x1C1
.section .note.GNU-stack, "", @progbits
