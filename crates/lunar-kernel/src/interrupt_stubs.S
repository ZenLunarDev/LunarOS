.code64
.section .text.interrupt_stubs

.global interrupt_stub_0
interrupt_stub_0:
    pushq $0
    jmp common_interrupt_handler

.global interrupt_stub_1
interrupt_stub_1:
    pushq $1
    jmp common_interrupt_handler

.global interrupt_stub_2
interrupt_stub_2:
    pushq $2
    jmp common_interrupt_handler

.global interrupt_stub_3
interrupt_stub_3:
    pushq $3
    jmp common_interrupt_handler

.global interrupt_stub_4
interrupt_stub_4:
    pushq $4
    jmp common_interrupt_handler

.global interrupt_stub_5
interrupt_stub_5:
    pushq $5
    jmp common_interrupt_handler

.global interrupt_stub_6
interrupt_stub_6:
    pushq $6
    jmp common_interrupt_handler

.global interrupt_stub_7
interrupt_stub_7:
    pushq $7
    jmp common_interrupt_handler

.global interrupt_stub_8
interrupt_stub_8:
    pushq $8
    jmp common_interrupt_handler

.global interrupt_stub_9
interrupt_stub_9:
    pushq $9
    jmp common_interrupt_handler

.global interrupt_stub_10
interrupt_stub_10:
    pushq $10
    jmp common_interrupt_handler

.global interrupt_stub_11
interrupt_stub_11:
    pushq $11
    jmp common_interrupt_handler

.global interrupt_stub_12
interrupt_stub_12:
    pushq $12
    jmp common_interrupt_handler

.global interrupt_stub_13
interrupt_stub_13:
    pushq $13
    jmp common_interrupt_handler

.global interrupt_stub_14
interrupt_stub_14:
    pushq $14
    jmp common_interrupt_handler

.global interrupt_stub_15
interrupt_stub_15:
    pushq $15
    jmp common_interrupt_handler

.global interrupt_stub_16
interrupt_stub_16:
    pushq $16
    jmp common_interrupt_handler

.global interrupt_stub_17
interrupt_stub_17:
    pushq $17
    jmp common_interrupt_handler

.global interrupt_stub_18
interrupt_stub_18:
    pushq $18
    jmp common_interrupt_handler

.global interrupt_stub_19
interrupt_stub_19:
    pushq $19
    jmp common_interrupt_handler

.global interrupt_stub_20
interrupt_stub_20:
    pushq $20
    jmp common_interrupt_handler

.global interrupt_stub_21
interrupt_stub_21:
    pushq $21
    jmp common_interrupt_handler

.global interrupt_stub_22
interrupt_stub_22:
    pushq $22
    jmp common_interrupt_handler

.global interrupt_stub_23
interrupt_stub_23:
    pushq $23
    jmp common_interrupt_handler

.global interrupt_stub_24
interrupt_stub_24:
    pushq $24
    jmp common_interrupt_handler

.global interrupt_stub_25
interrupt_stub_25:
    pushq $25
    jmp common_interrupt_handler

.global interrupt_stub_26
interrupt_stub_26:
    pushq $26
    jmp common_interrupt_handler

.global interrupt_stub_27
interrupt_stub_27:
    pushq $27
    jmp common_interrupt_handler

.global interrupt_stub_28
interrupt_stub_28:
    pushq $28
    jmp common_interrupt_handler

.global interrupt_stub_29
interrupt_stub_29:
    pushq $29
    jmp common_interrupt_handler

.global interrupt_stub_30
interrupt_stub_30:
    pushq $30
    jmp common_interrupt_handler

.global interrupt_stub_31
interrupt_stub_31:
    pushq $31
    jmp common_interrupt_handler

.global interrupt_stub_32
interrupt_stub_32:
    pushq $32
    jmp common_interrupt_handler

.global interrupt_stub_33
interrupt_stub_33:
    pushq $33
    jmp common_interrupt_handler

.global interrupt_stub_34
interrupt_stub_34:
    pushq $34
    jmp common_interrupt_handler

.global interrupt_stub_35
interrupt_stub_35:
    pushq $35
    jmp common_interrupt_handler

.global interrupt_stub_36
interrupt_stub_36:
    pushq $36
    jmp common_interrupt_handler

.global interrupt_stub_37
interrupt_stub_37:
    pushq $37
    jmp common_interrupt_handler

.global interrupt_stub_38
interrupt_stub_38:
    pushq $38
    jmp common_interrupt_handler

.global interrupt_stub_39
interrupt_stub_39:
    pushq $39
    jmp common_interrupt_handler

.global interrupt_stub_40
interrupt_stub_40:
    pushq $40
    jmp common_interrupt_handler

.global interrupt_stub_41
interrupt_stub_41:
    pushq $41
    jmp common_interrupt_handler

.global interrupt_stub_42
interrupt_stub_42:
    pushq $42
    jmp common_interrupt_handler

.global interrupt_stub_43
interrupt_stub_43:
    pushq $43
    jmp common_interrupt_handler

.global interrupt_stub_44
interrupt_stub_44:
    pushq $44
    jmp common_interrupt_handler

.global interrupt_stub_45
interrupt_stub_45:
    pushq $45
    jmp common_interrupt_handler

.global interrupt_stub_46
interrupt_stub_46:
    pushq $46
    jmp common_interrupt_handler

.global interrupt_stub_47
interrupt_stub_47:
    pushq $47
    jmp common_interrupt_handler

common_interrupt_handler:
    /* Save all general-purpose registers */
    pushq %rax
    pushq %rcx
    pushq %rdx
    pushq %rbx
    pushq %rbp
    pushq %rsi
    pushq %rdi
    pushq %r8
    pushq %r9
    pushq %r10
    pushq %r11
    pushq %r12
    pushq %r13
    pushq %r14
    pushq %r15

    /* Move vector number to first argument register (RDI) */
    movq 16(%rsp), %rdi

    /* Call Rust handler */
    callq interrupt_dispatch

    /* Restore all general-purpose registers */
    popq %r15
    popq %r14
    popq %r13
    popq %r12
    popq %r11
    popq %r10
    popq %r9
    popq %r8
    popq %rdi
    popq %rsi
    popq %rbp
    popq %rbx
    popq %rdx
    popq %rcx
    popq %rax

    /* Remove vector number from stack */
    addq $8, %rsp

    /* Return from interrupt */
    iretq
