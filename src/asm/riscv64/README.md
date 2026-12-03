# riscv64 assembly example

`hello.S` writes `Hello from riscv64` to stdout and exits, using raw Linux
system calls (no libc).

Needs `riscv64-linux-gnu-as` and `riscv64-linux-gnu-ld`
(`binutils-riscv64-linux-gnu`), and `qemu-riscv64` (`qemu-user`) to run.

    make -C src/asm/riscv64          # builds build/hello_riscv64
    make -C src/asm/riscv64 run      # runs it under qemu-riscv64
    make -C src/asm/riscv64 CROSS=other-prefix-   # use another toolchain prefix
