# Hello world for riscv64 Linux, GNU as syntax, no libc.
        .section .rodata
msg:
        .ascii  "Hello from riscv64\n"
        .set    msg_len, . - msg

        .text
        .globl  _start
_start:
        li      a0, 1               # fd = stdout
        la      a1, msg             # buf
        li      a2, msg_len         # count
        li      a7, 64              # __NR_write
        ecall

        li      a0, 0               # status = 0
        li      a7, 93              # __NR_exit
        ecall
