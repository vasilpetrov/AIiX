; Minimal multiboot2 kernel test
bits 32

section .multiboot_header
align 8
header_start:
    dd 0xe85250d6                ; magic number
    dd 0                         ; architecture
    dd header_end - header_start ; header length
    dd 0x100000000 - (0xe85250d6 + 0 + (header_end - header_start)) ; checksum
    dw 0    ; type
    dw 0    ; flags
    dd 8    ; size
header_end:

section .text
global _start
_start:
    ; Set up stack
    mov esp, stack_top
    
    ; Test serial output - send 'H' to COM1
    mov dx, 0x3F8
    mov al, 'H'
    out dx, al
    mov al, 'i'
    out dx, al
    mov al, '!'
    out dx, al
    mov al, 0x0A  ; Newline
    out dx, al
    
    ; Hang
    cli
.hang:
    hlt
    jmp .hang

section .bss
align 16
stack_bottom:
    resb 16384
stack_top: