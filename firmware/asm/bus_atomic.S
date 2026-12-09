@ ARMv7-A LDREX / STREX 原子令牌操作基线
@ 【可信基线：禁止修改逻辑，仅可增加注释】
.global bus_token_atomic_load
.global bus_token_atomic_try_acquire
.global bus_dmb
.global bus_dsb

bus_token_atomic_load:
    ldrex r0, [r0]
    bx lr

bus_token_atomic_try_acquire:
    strex r2, r1, [r0]
    mov r0, r2
    bx lr

bus_dmb:
    dmb sy
    bx lr

bus_dsb:
    dsb sy
    bx lr
