# Kernel imports, entry point and audio callback for the XEX build.
#
# Each import emits what the XEX loader patches (a descriptor word and a 16-byte thunk), a record for tools/mkxex.py
# in the non-loaded .xeimp section, and a C-callable wrapper. The wrapper is needed because our code uses the SysV
# frame layout while the kernel uses Microsoft's: the callee stores LR at -8(r1), may spill its register arguments
# from 0x14(r1) up in the caller's frame, and takes arguments 9 and 10 at 0x54(r1) and 0x5C(r1).

    .set LIB_XAM, 0
    .set LIB_KRNL, 1

.macro IMPORT name, lib, ordinal
    .section .xedesc, "aw", @progbits
    .balign 4
1:  .long (\lib << 16) | \ordinal

    .section .xethunk, "ax", @progbits
    .balign 16
2:  .long 0x01000000 | (\lib << 16) | \ordinal
    .long 0x02000000 | (\lib << 16) | \ordinal
    mtctr 11
    bctr

    .section .xeimp, "", @progbits
    .long \lib, \ordinal, 1b, 2b

    .section .text.\name, "ax", @progbits
    .globl \name
    .type \name, @function
    .balign 4
\name:
    mflr 0
    stw 0, 4(1)
    stwu 1, -0x80(1)
    lwz 11, 0x88(1)
    stw 11, 0x54(1)
    lwz 11, 0x8C(1)
    stw 11, 0x5C(1)
    bl 2b
    addi 1, 1, 0x80
    lwz 0, 4(1)
    mtlr 0
    blr
    .size \name, . - \name
.endm

    IMPORT XamInputGetState,                 LIB_XAM,  0x191
    IMPORT XamLoaderTerminateTitle,          LIB_XAM,  0x1A9
    IMPORT DbgPrint,                         LIB_KRNL, 0x003
    IMPORT ExCreateThread,                   LIB_KRNL, 0x00D
    IMPORT KeDelayExecutionThread,           LIB_KRNL, 0x05A
    IMPORT KeInitializeSemaphore,            LIB_KRNL, 0x074
    IMPORT KeQueryPerformanceFrequency,      LIB_KRNL, 0x083
    IMPORT KeReleaseSemaphore,               LIB_KRNL, 0x088
    IMPORT KeWaitForSingleObject,            LIB_KRNL, 0x0B0
    IMPORT MmAllocatePhysicalMemoryEx,       LIB_KRNL, 0x0BA
    IMPORT MmGetPhysicalAddress,             LIB_KRNL, 0x0BE
    IMPORT NtAllocateVirtualMemory,          LIB_KRNL, 0x0CC
    IMPORT NtClose,                          LIB_KRNL, 0x0CF
    IMPORT NtCreateFile,                     LIB_KRNL, 0x0D2
    IMPORT NtQueryInformationFile,           LIB_KRNL, 0x0E8
    IMPORT NtReadFile,                       LIB_KRNL, 0x0F0
    IMPORT NtWriteFile,                      LIB_KRNL, 0x0FF
    IMPORT VdInitializeRingBuffer,           LIB_KRNL, 0x1C3
    IMPORT XAudioRegisterRenderDriverClient, LIB_KRNL, 0x1F3
    IMPORT XAudioSubmitRenderDriverFrame,    LIB_KRNL, 0x1F5
    IMPORT VdSwap,                           LIB_KRNL, 0x25B

    .section .text._start, "ax", @progbits
    .globl _start
_start:
    clrrwi 1, 1, 4
    li 0, 0
    stwu 0, -0x80(1)
    bl xex_main
    bl XamLoaderTerminateTitle
3:  b 3b

# Runs on the kernel's audio thread. Hand written so that it touches volatile registers only: the kernel keeps
# 64-bit values in r14-r31 and 32-bit compiled code would save just their low halves.
    .section .text.audio_callback, "ax", @progbits
    .globl audio_callback
audio_callback:
    mflr 0
    stw 0, -8(1)
    stwu 1, -0x80(1)
    lis 3, audio_ready@ha
    addi 3, 3, audio_ready@l
    li 4, 0
    li 5, 1
    li 6, 0
    bl KeReleaseSemaphore
    addi 1, 1, 0x80
    lwz 0, -8(1)
    mtlr 0
    blr

    .section .note.GNU-stack, "", @progbits
