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
    lis 11, g_vblank@ha
    lwz 10, g_vblank@l(11)
    addi 10, 10, 1
    stw 10, g_vblank@l(11)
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
    lwz 11, 8(1)        /* 9º e 10º argumentos na SysV */
    lwz 12, 12(1)
    stwu 1, -176(1)
    stw 11, 0x54(1)     /* os mesmos na ABI do kernel */
    stw 12, 0x5C(1)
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
VARIAVEL KeTimeStampBundle, 1, 0xAD
.section .note.GNU-stack, "", @progbits
