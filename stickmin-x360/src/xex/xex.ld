/* Title image at 0x82000000. Every output section starts on a 64 KB page because the XEX page table gives one
   protection per page. The first page is left for the PE headers that tools/mkxex.py writes. */
OUTPUT_ARCH(powerpc:common)
ENTRY(_start)
SECTIONS
{
    . = 0x82010000;
    .text   : { *(.text._start) *(.xethunk) *(.text .text.*) }
    . = ALIGN(0x10000);
    .rodata : { *(.rodata .rodata.*)
                . = ALIGN(4);
                __init_begin = .; KEEP(*(SORT_BY_INIT_PRIORITY(.init_array.*))) KEEP(*(.init_array)) __init_end = .; }
    . = ALIGN(0x10000);
    .data   : { *(.xedesc) *(.data .data.*) *(.sdata .sdata.*) }
    .bss    : { *(.sbss .sbss.*) *(.bss .bss.*) *(COMMON) }
    .xeimp 0 : { KEEP(*(.xeimp)) }
    /DISCARD/ : { *(.eh_frame .eh_frame_hdr .comment .note.* .gnu.attributes) }
}
