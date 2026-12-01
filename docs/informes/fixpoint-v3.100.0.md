# Fixpoint self-hosting — Fri Nov 13 04:46:31 UTC 2026
host: Linux e2b.local 6.1.189+ #1 SMP PREEMPT_DYNAMIC Mon Nov  2 21:08:28 UTC 2026 x86_64 GNU/Linux
binario: LÚMEN v3.100.0
## Paso 1: compiler_v4.nvc (compilado por Rust)...
Bytecode generado: stdlib/compiler/compiler_v4.nvc
## Paso 2 (STAGE 1): autocompilar compiler_v4.nv (~5 s con lexer nativo)...
ENTRADA: stdlib/compiler/compiler_v4.nv
SALIDA: /tmp/v4_self.nvc
Source: 151024 bytes
Tokens: 30788
AST: Programa
[codegen] 0%  funcion 0/115
[codegen] 6%  funcion 8/115
[codegen] 13%  funcion 16/115
[codegen] 20%  funcion 24/115
[codegen] 27%  funcion 32/115
[codegen] 34%  funcion 40/115
[codegen] 41%  funcion 48/115
[codegen] 83%  funcion 96/115
[codegen] 90%  funcion 104/115
[codegen] 97%  funcion 112/115
Instrs: 18669
OK: /tmp/v4_self.nvc (172163 bytes)
v4_self.nvc: 172163 bytes
funciones duplicadas en v4_self: [NINGUNA ✔]
total funciones: 66
## Paso 3 (PROBE): v4_self.nvc compila selfhost_probe.nv (esperado: 42)...
probe via SELF-COMPILED = [42] (esperado 42)
## Paso 4 (STAGE 2): v4_self.nvc recompila compiler_v4.nv (~2.5 s con lexer nativo)...
ENTRADA: stdlib/compiler/compiler_v4.nv
SALIDA: /tmp/v4_self2.nvc
Source: 151024 bytes
Tokens: 30788
AST: Programa
[codegen] 0%  funcion 0/115
[codegen] 6%  funcion 8/115
[codegen] 13%  funcion 16/115
[codegen] 20%  funcion 24/115
[codegen] 27%  funcion 32/115
[codegen] 34%  funcion 40/115
[codegen] 41%  funcion 48/115
[codegen] 83%  funcion 96/115
[codegen] 90%  funcion 104/115
[codegen] 97%  funcion 112/115
Instrs: 18669
OK: /tmp/v4_self2.nvc (172163 bytes)
## Paso 5 (AOT NATIVO): compilando compiler_v4.nv a ELF nativo (Cranelift + LLVM)...
✓ Binario nativo (Cranelift -O2): /tmp/compiler_v4_cl_bin
ENTRADA: stdlib/compiler/compiler_v4.nv
SALIDA: /tmp/v4_aot_cl.nvc
Source: 151024 bytes
Tokens: 30788
AST: Programa
[codegen] 0%  funcion 0/115
[codegen] 6%  funcion 8/115
[codegen] 13%  funcion 16/115
[codegen] 20%  funcion 24/115
[codegen] 27%  funcion 32/115
[codegen] 34%  funcion 40/115
[codegen] 41%  funcion 48/115
[codegen] 83%  funcion 96/115
[codegen] 90%  funcion 104/115
[codegen] 97%  funcion 112/115
Instrs: 18669
OK: /tmp/v4_aot_cl.nvc (172163 bytes)
✓ Binario optimizado con LLVM (-O3): /tmp/compiler_v4_ll_bin
ENTRADA: stdlib/compiler/compiler_v4.nv
SALIDA: /tmp/v4_aot_ll.nvc
Source: 151024 bytes
Tokens: 30788
AST: Programa
[codegen] 0%  funcion 0/115
[codegen] 6%  funcion 8/115
[codegen] 13%  funcion 16/115
[codegen] 20%  funcion 24/115
[codegen] 27%  funcion 32/115
[codegen] 34%  funcion 40/115
[codegen] 41%  funcion 48/115
[codegen] 83%  funcion 96/115
[codegen] 90%  funcion 104/115
[codegen] 97%  funcion 112/115
Instrs: 18669
OK: /tmp/v4_aot_ll.nvc (172163 bytes)
## Paso 5c (AOT C): compilando compiler_v4.nv con el backend C...
lto-wrapper: warning: using serial compilation of 29 LTRANS jobs
lto-wrapper: note: see the '-flto' option documentation for more information
✓ Binario nativo (C -O3): /tmp/compiler_v4_c_bin
ENTRADA: stdlib/compiler/compiler_v4.nv
SALIDA: /tmp/v4_aot_c.nvc
Source: 151024 bytes
Tokens: 30788
AST: Programa
[codegen] 0%  funcion 0/115
[codegen] 6%  funcion 8/115
[codegen] 13%  funcion 16/115
[codegen] 20%  funcion 24/115
[codegen] 27%  funcion 32/115
[codegen] 34%  funcion 40/115
[codegen] 41%  funcion 48/115
[codegen] 83%  funcion 96/115
[codegen] 90%  funcion 104/115
[codegen] 97%  funcion 112/115
Instrs: 18669
OK: /tmp/v4_aot_c.nvc (172163 bytes)
## ✅ FIXPOINT VM: v4_self.nvc y v4_self2.nvc BYTE-IDENTICAL (172163 B)
sha256: f8096f46ae6135a278a0f63a1e9b38117e397b32973dae355c793e409416ba5e
## ✅ FIXPOINT AOT CRANELIFT: BYTE-IDENTICAL (172163 B)
## ✅ FIXPOINT AOT LLVM: BYTE-IDENTICAL (172163 B)
## ✅ FIXPOINT AOT C (v3.98.0): BYTE-IDENTICAL (172163 B)
fin: Fri Nov 13 04:50:42 UTC 2026
