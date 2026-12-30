ENTRY(_start)
PHDRS { ro PT_LOAD FLAGS(4); rx PT_LOAD FLAGS(5); rw PT_LOAD FLAGS(6); }
SECTIONS {
  . = 0x82000400; /* o cabeçalho PE entra antes, por tools/xex.py */
  .rodata : { *(.rodata.imp) *(.rodata .rodata.* .sdata2* .data.rel.ro*) } :ro
  . = ALIGN(0x10000);
  .text : { *(.text .text.*) } :rx
  . = ALIGN(0x10000);
  .data : { *(.data .data.* .sdata* .got* .fixup) } :rw
  .bss : { *(.sbss* .bss .bss.* COMMON) } :rw
  /DISCARD/ : { *(.comment) *(.note*) *(.eh_frame*) *(.gnu*) }
}
