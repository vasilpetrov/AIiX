/* Simplified boot assembly for Rust global_asm! */
/* AT&T syntax */

.section .multiboot_header
.align 8

header_start:
    .long 0xe85250d6                /* magic */
    .long 0                         /* architecture */
    .long header_end - header_start /* length */
    .long 0x100000000 - (0xe85250d6 + 0 + (header_end - header_start)) /* checksum */
    .word 0                         /* type */
    .word 0                         /* flags */
    .long 8                         /* size */
header_end:

.section .text
.global _start
_start:
    /* Simple start - just call kernel_main directly */
    /* This assumes we're already in a usable state */
    movl $0x90000, %esp
    cld
    call kernel_main
    cli
1:  hlt
    jmp 1b