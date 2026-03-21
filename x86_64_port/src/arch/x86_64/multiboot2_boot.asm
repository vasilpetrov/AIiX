; x86_64 Multiboot2 boot assembly for AIiX kernel
; BIOS boot with Multiboot2 header

bits 32
section .multiboot_header
header_start:
    dd 0xe85250d6                ; magic number (multiboot2)
    dd 0                         ; architecture 0 (protected mode i386)
    dd header_end - header_start ; header length
    ; checksum
    dd 0x100000000 - (0xe85250d6 + 0 + (header_end - header_start))

    ; required end tag
    dw 0    ; type
    dw 0    ; flags
    dd 8    ; size
header_end:

section .text
global _start
extern kernel_main

_start:
    ; Save multiboot info (passed in ebx in 32-bit mode)
    mov dword [multiboot_info], ebx
    ; Also save to 64-bit location (zero-extend)
    mov dword [multiboot_info_64], ebx
    mov dword [multiboot_info_64 + 4], 0
    
    ; Set up stack
    mov esp, stack_top_32
    
    ; Clear direction flag
    cld
    
    ; Test serial output early (32-bit mode)
    mov dx, 0x3F8  ; COM1 port
    mov al, 'B'
    out dx, al
    mov al, 'O'
    out dx, al
    mov al, 'O'
    out dx, al
    mov al, 'T'
    out dx, al
    mov al, 0x0A   ; Newline
    out dx, al
    mov al, 0x0D   ; Carriage return
    out dx, al
    
    ; Check if CPU supports long mode
    call check_long_mode
    jc .no_long_mode
    
    ; Set up paging (simplified - just enough to enter long mode)
    call setup_paging
    
    ; Enable PAE
    mov eax, cr4
    or eax, 1 << 5
    mov cr4, eax
    
    ; Set up long mode
    mov ecx, 0xC0000080
    rdmsr
    or eax, 1 << 8
    wrmsr
    
    ; Enable paging
    mov eax, cr0
    or eax, 1 << 31
    mov cr0, eax
    
    ; Load 64-bit GDT
    lgdt [gdt64.pointer]
    
    ; Far jump to 64-bit mode
    jmp gdt64.code:long_mode_start
    
.no_long_mode:
    ; Print error message
    mov esi, no_long_mode_msg
    call print_string_32
    cli
.hang32:
    hlt
    jmp .hang32

bits 64
long_mode_start:
    ; Set up 64-bit stack
    mov rsp, stack_top_64
    
    ; Clear segment registers
    mov ax, gdt64.data
    mov ds, ax
    mov es, ax
    mov fs, ax
    mov gs, ax
    mov ss, ax
    
    ; Call kernel main (multiboot info is in rbx now)
    mov rbx, [multiboot_info_64]
    call kernel_main
    
    ; If kernel returns, halt
    cli
.hang64:
    hlt
    jmp .hang64

; 32-bit functions
bits 32
check_long_mode:
    ; Check for CPUID
    pushfd
    pop eax
    mov ecx, eax
    xor eax, 1 << 21
    push eax
    popfd
    pushfd
    pop eax
    push ecx
    popfd
    xor eax, ecx
    jz .no_cpuid
    
    ; Check for extended CPUID
    mov eax, 0x80000000
    cpuid
    cmp eax, 0x80000001
    jb .no_long_mode
    
    ; Check for long mode
    mov eax, 0x80000001
    cpuid
    test edx, 1 << 29
    jz .no_long_mode
    
    clc
    ret
    
.no_cpuid:
.no_long_mode:
    stc
    ret

setup_paging:
    ; Simple identity paging for first 2MB
    mov edi, 0x1000
    mov cr3, edi
    
    ; Clear page tables
    xor eax, eax
    mov ecx, 4096
    rep stosd
    
    mov edi, cr3
    
    ; PML4 entry 0 -> PDP
    mov dword [edi], 0x2000 | 0x03
    add edi, 0x1000
    
    ; PDP entry 0 -> PD
    mov dword [edi], 0x3000 | 0x03
    add edi, 0x1000
    
    ; PD entry 0 -> 2MB page
    mov dword [edi], 0x83  ; 2MB page, present, writable
    
    ret

print_string_32:
    mov edx, 0x3F8
.loop:
    lodsb
    test al, al
    jz .done
    out dx, al
    jmp .loop
.done:
    ret

; Data
bits 32
no_long_mode_msg: db "Error: CPU does not support 64-bit mode", 0

; GDT for 64-bit mode
align 8
gdt64:
    dq 0  ; null descriptor
.code: equ $ - gdt64
    dq (1 << 43) | (1 << 44) | (1 << 47) | (1 << 53)  ; code segment
.data: equ $ - gdt64
    dq (1 << 41) | (1 << 44) | (1 << 47)  ; data segment
.pointer:
    dw $ - gdt64 - 1
    dq gdt64

section .bss
align 4
stack_bottom_32:
    resb 4096  ; 4KB 32-bit stack
stack_top_32:

align 16
stack_bottom_64:
    resb 16384 ; 16KB 64-bit stack
stack_top_64:

multiboot_info:
    resd 1
multiboot_info_64:
    resq 1