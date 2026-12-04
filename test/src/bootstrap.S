.pushsection .text.bootstrap, "ax"
.arm
.global _bootstrap

_bootstrap:
    // Capture initial CPU registers
    mov r4, pc
    mov r5, lr
    mov r6, sp
    // Initialize stack
    ldr sp, =__stack_top
    // Initialize .data (ROM -> EWRAM)
    ldr r0, =__data_load_start
    ldr r1, =__data_start
    ldr r2, =__data_end

data_copy_loop:
    cmp r1, r2
    bhs data_copy_done

    ldrb r3, [r0], #1
    strb r3, [r1], #1

    b data_copy_loop

data_copy_done:
    // Zero .bss
    ldr     r0, =__bss_start
    ldr     r1, =__bss_end
    mov     r2, #0

zero_bss:
    cmp     r0, r1
    strlo   r2, [r0], #4          @ store only if r0 < r1, then post-increment
    blo     zero_bss

    // Call gba_main
    // Prepare arguments for gba_main(r15, r14, r13)
    mov     r0, r4
    mov     r1, r5
    mov     r2, r6
    bl      gba_main

    b gba_halt


.global gba_halt
.type gba_halt, %function

gba_halt:
    b gba_halt

.popsection