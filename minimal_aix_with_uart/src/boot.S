.section .text.boot
.global _start

_start:
    // Check if we're the primary CPU
    mrs x0, mpidr_el1
    and x0, x0, #0xFF
    cbz x0, primary_cpu
    
secondary_cpu:
    // Secondary CPUs wait forever
    wfe
    b secondary_cpu
    
primary_cpu:
    // Clear BSS section
    ldr x0, =__bss_start
    ldr x1, =__bss_end
    sub x1, x1, x0
    cbz x1, zero_bss_done
    
zero_bss:
    str xzr, [x0], #8
    subs x1, x1, #8
    b.gt zero_bss
    
zero_bss_done:
    // Set up stack
    ldr x0, =stack_top
    mov sp, x0
    
    // Test UART immediately (write 'A' to 0x09000000)
    mov x1, #0x09000000
    mov w2, #'A'
    strb w2, [x1]
    
    // Jump to Rust code
    bl rust_start
    
    // If rust_start returns, hang
    b .

.section .bss
.align 12
stack_bottom:
    .space 65536
stack_top: