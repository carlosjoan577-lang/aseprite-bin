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

/* interrupção de vídeo, dentro do tratador do kernel: só registradores voláteis e sem pilha.
   Conta o retorno vertical e, se a GPU já terminou o quadro que espera, mostra a tela dele. */
.globl video_interrupcao
video_interrupcao:
    cmplwi 3, 0
    bnelr
    lis 11, 0x7FC8
    lwz 10, 0x6544(11)  /* vem duas vezes por quadro; só a do retorno vertical tem o bit 0 */
    andi. 10, 10, 1
    beqlr
    lis 9, g_vblank@ha
    lwz 10, g_vblank@l(9)
    addi 10, 10, 1
    stw 10, g_vblank@l(9)
    lis 9, g_mostra@ha
    lwz 10, g_mostra@l(9)
    cmplwi 10, 0
    beqlr
    lis 8, g_volta@ha
    lwz 8, g_volta@l(8)
    lwz 8, 0(8)
    lis 7, g_mostra_q@ha
    lwz 7, g_mostra_q@l(7)
    subf 8, 7, 8
    cmpwi 8, 0
    bltlr
    stw 10, 0x2840(11)
    eieio
    stw 10, 0x6110(11)
    eieio
    li 8, 1
    stw 8, 0x60EC(11)
    eieio
    li 8, 1000
    mtctr 8
1:  lwz 8, 0x60EC(11)
    cmplwi 8, 0
    beq 2f
    bdnz 1b
2:  li 8, 0
    stw 8, 0x60EC(11)
    eieio
    stw 8, g_mostra@l(9)
    blr

/* o kernel chama a cada 5,33 ms, na linha de execução de som dele e na ABI dele: só registradores voláteis e inteiros.
   Entrega o próximo quadro da fila, ou silêncio se o jogo se atrasou (audio.c). */
.globl audio_volta
audio_volta:
    lis 9, g_audio_driver@ha
    lwz 3, g_audio_driver@l(9)
    cmplwi 3, 0         /* chamada antes de o registro terminar */
    beqlr
    mflr 12
    stw 12, -8(1)
    stwu 1, -112(1)
    lis 9, g_audio_prontos@ha
    lwz 10, g_audio_prontos@l(9)
    lwsync
    lis 8, g_audio_tomados@ha
    lwz 11, g_audio_tomados@l(8)
    lis 7, g_audio_quadros@ha
    lwz 4, g_audio_quadros@l(7)
    cmplw 10, 11
    beq 1f
    rlwinm 6, 11, 0, 27, 31   /* % 32 */
    mulli 6, 6, 6144
    add 4, 4, 6
    addi 11, 11, 1
    stw 11, g_audio_tomados@l(8)
    b 2f
1:  addis 4, 4, 3             /* 32 * 6144: o de silêncio */
    lis 8, g_audio_mudos@ha
    lwz 11, g_audio_mudos@l(8)
    addi 11, 11, 1
    stw 11, g_audio_mudos@l(8)
2:  clrldi 3, 3, 32
    clrldi 4, 4, 32
    bl __thk_XAudioSubmitRenderDriverFrame
    addi 1, 1, 112
    lwz 12, -8(1)
    mtlr 12
    blr

/* VdShutdownEngines chama esta; não há o que limpar */
.globl video_nada
video_nada:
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
PONTE XamUserGetName, 0, 0x20E
PONTE XamShowKeyboardUI, 0, 0x2C1
PONTE NtCreateEvent, 1, 0x0D1
PONTE DbgPrint, 1, 0x03
PONTE KeDelayExecutionThread, 1, 0x5A
PONTE ExCreateThread, 1, 0x0D
PONTE ExTerminateThread, 1, 0x19
PONTE KeQueryPerformanceFrequency, 1, 0x83
PONTE MmAllocatePhysicalMemoryEx, 1, 0xBA
PONTE MmGetPhysicalAddress, 1, 0xBE
PONTE NtAllocateVirtualMemory, 1, 0xCC
PONTE NtClose, 1, 0xCF
PONTE NtCreateFile, 1, 0xD2
PONTE NtFlushBuffersFile, 1, 0xDB
PONTE NtFreeVirtualMemory, 1, 0xDC
PONTE NtQueryDirectoryFile, 1, 0xE4
PONTE NtReadFile, 1, 0xF0
PONTE NtWriteFile, 1, 0xFF
PONTE VdEnableRingBufferRPtrWriteBack, 1, 0x1B6
PONTE VdGetSystemCommandBuffer, 1, 0x1BD
PONTE VdInitializeEngines, 1, 0x1C2
PONTE VdInitializeRingBuffer, 1, 0x1C3
PONTE VdQueryVideoMode, 1, 0x1CA
PONTE VdSetGraphicsInterruptCallback, 1, 0x1D5
PONTE VdSetSystemCommandBufferGpuIdentifierAddress, 1, 0x1D9
PONTE VdCallGraphicsNotificationRoutines, 1, 0x1B1
PONTE VdShutdownEngines, 1, 0x1DC
PONTE VdSwap, 1, 0x25B
PONTE XAudioRegisterRenderDriverClient, 1, 0x1F3
PONTE XAudioUnregisterRenderDriverClient, 1, 0x1F4
PONTE XAudioSubmitRenderDriverFrame, 1, 0x1F5
VARIAVEL KeTimeStampBundle, 1, 0xAD
.section .note.GNU-stack, "", @progbits
