// Hello world for arm64 (AArch64) Linux, GNU as syntax, no libc.
        .section .rodata
msg:
        .ascii  "Hello from arm64\n"
        .set    msg_len, . - msg

        .text
        .globl  _start
_start:
        mov     x0, #1              // fd = stdout
        adrp    x1, msg             // buf
        add     x1, x1, :lo12:msg
        mov     x2, #msg_len        // count
        mov     x8, #64             // __NR_write
        svc     #0

        mov     x0, #0              // status = 0
        mov     x8, #93             // __NR_exit
        svc     #0
