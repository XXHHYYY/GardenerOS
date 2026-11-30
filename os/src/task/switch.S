    .altmacro

    .macro SAVE_SN n
        sd s\n, (\n+1)*8(sp)
    .endm

    .macro LOAD_SN n
        ld s\n, (\n+1)*8(sp)
    .endm

    .section .text
    .globl __switch
    .align 2

__switch:
    # 保存当前任务的上下文地址
    addi sp, sp, -13*8
    sd sp, 0(a0)

    sd ra, 0(sp)

    .set n, 0
    .rept 12
        SAVE_SN %n
        .set n, n+1
    .endr

    # 切换到下一任务的内核栈
    ld sp, 0(a1)

    ld ra, 0(sp)

    .set n, 0
    .rept 12
        LOAD_SN %n
        .set n, n+1
    .endr

    addi sp, sp, 13*8

    ret
