/* x86_64 boot assembly - handles 32-bit to 64-bit transition */
/* Multiboot2 compliant */

.code32
.section .multiboot_header
.align 8

header_start:
    .long 0xe85250d6                /* magic number (multiboot2) */
    .long 0                         /* architecture 0 (i386 protected mode) */
    .long header_end - header_start /* header length */
    .long 0x100000000 - (0xe85250d6 + 0 + (header_end - header_start)) /* checksum */
    
    /* Required end tag */
    .word 0    /* type */
    .word 0    /* flags */
    .long 8    /* size */
header_end:

.section .bss
.align 4096

/* Page tables for 64-bit mode */
.global boot_page_directory
boot_page_directory:
    .skip 4096
.global boot_page_table1
boot_page_table1:
    .skip 4096

.section .data
.align 4096

/* GDT for 64-bit mode */
.global gdt64
gdt64:
    .quad 0x0000000000000000    /* NULL descriptor */
    .quad 0x0020980000000000    /* Kernel code descriptor */
    .quad 0x0000920000000000    /* Kernel data descriptor */

.global gdt64_pointer
gdt64_pointer:
    .word gdt64_pointer - gdt64 - 1
    .quad gdt64

.section .text
.code32
.global _start
.type _start, @function

_start:
    /* Save multiboot info */
    movl %ebx, multiboot_info_ptr
    movl %eax, multiboot_magic_ptr
    
    /* Set up stack */
    movl $stack_top, %esp
    movl %esp, %ebp
    
    /* Clear direction flag */
    cld
    
    /* Check if CPU supports long mode */
    call check_long_mode
    
    /* Set up early page tables */
    call setup_page_tables
    
    /* Enable PAE (Physical Address Extension) */
    movl %cr4, %eax
    orl $(1 << 5), %eax  /* Set PAE bit */
    movl %eax, %cr4
    
    /* Set up long mode */
    movl $0xC0000080, %ecx
    rdmsr
    orl $(1 << 8), %eax  /* Set LME bit */
    wrmsr
    
    /* Enable paging */
    movl %cr0, %eax
    orl $(1 << 31), %eax  /* Set PG bit */
    movl %eax, %cr0
    
    /* Load GDT and jump to 64-bit code */
    lgdt (gdt64_pointer)
    
    /* Far jump to 64-bit code segment */
    ljmp $0x08, $start64

/* Check if CPU supports long mode */
check_long_mode:
    /* Check for CPUID */
    pushfl
    popl %eax
    movl %eax, %ecx
    xorl $(1 << 21), %eax
    pushl %eax
    popfl
    pushfl
    popl %eax
    pushl %ecx
    popfl
    xorl %ecx, %eax
    jz no_long_mode
    
    /* Check for extended CPUID */
    movl $0x80000000, %eax
    cpuid
    cmpl $0x80000001, %eax
    jb no_long_mode
    
    /* Check for long mode */
    movl $0x80000001, %eax
    cpuid
    testl $(1 << 29), %edx
    jz no_long_mode
    ret

no_long_mode:
    /* Print error message (simplified) */
    movl $0xb8000, %edi
    movl $error_msg, %esi
    movl $(error_msg_end - error_msg), %ecx
    movb $0x0F, %ah
1:
    lodsb
    stosw
    loop 1b
    cli
1:  hlt
    jmp 1b

error_msg: .asciz "Error: CPU doesn't support 64-bit mode"
error_msg_end:

/* Set up simple identity page tables */
setup_page_tables:
    /* Clear page directory */
    movl $boot_page_directory, %edi
    xorl %eax, %eax
    movl $1024, %ecx
    rep stosl
    
    /* Clear first page table */
    movl $boot_page_table1, %edi
    xorl %eax, %eax
    movl $1024, %ecx
    rep stosl
    
    /* Map first 4MB identity */
    movl $boot_page_table1, %edi
    movl $0x00000003, %eax  /* Present + Writeable */
    movl $1024, %ecx
1:
    movl %eax, (%edi)
    addl $0x1000, %eax
    addl $4, %edi
    loop 1b
    
    /* Map page table to directory */
    movl $boot_page_directory, %edi
    movl $boot_page_table1, %eax
    orl $0x00000003, %eax  /* Present + Writeable */
    movl %eax, (%edi)
    
    /* Set CR3 to page directory */
    movl $boot_page_directory, %eax
    movl %eax, %cr3
    ret

.code64
.global start64
.type start64, @function

start64:
    /* Set up 64-bit segment registers */
    movw $0x10, %ax
    movw %ax, %ds
    movw %ax, %es
    movw %ax, %fs
    movw %ax, %gs
    movw %ax, %ss
    
    /* Set up 64-bit stack */
    movq $stack_top64, %rsp
    movq %rsp, %rbp
    
    /* Clear direction flag again */
    cld
    
    /* Call kernel main */
    call kernel_main
    
    /* Hang if kernel returns */
    cli
1:  hlt
    jmp 1b

.section .bss
.align 16
stack_bottom:
    .skip 16384  /* 16KB stack for 32-bit mode */
stack_top:

.align 16
stack_bottom64:
    .skip 16384  /* 16KB stack for 64-bit mode */
stack_top64:

/* Multiboot info storage */
.global multiboot_info_ptr
multiboot_info_ptr:
    .skip 8
.global multiboot_magic_ptr
multiboot_magic_ptr:
    .skip 8