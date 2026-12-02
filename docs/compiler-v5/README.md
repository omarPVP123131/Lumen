# Lumen Compiler v5 — Self-Hosted (Release Experimental)

> ⚠️ **Estado: Experimental / MVP**
>
> Este es el compilador autocompilado v5 de Lumen, escrito en el propio lenguaje
> Lumen. Es un producto mínimo viable (MVP) funcional que cumple el criterio de
> aceptación de auto-compilación y ejecución de bytecode. Incluye optimizaciones
> de const folding (numérico y texto), dead code elimination, y rope optimization
> para strings. Puede compilarse a sí mismo (fixpoint byte-IDENTICAL) y el bytecode
> resultante ejecuta correctamente en la VM de Lumen.

## ¿Qué es?

El compilador v5 es un compilador **self-hosting** de Lumen: lee código fuente
`.nv`, genera AST, aplica código y emite bytecode `.nvc` ejecutable en la VM de
Lumen usando el builtin nativo `__codegen_a_nvc()`. Puede compilarse a sí mismo
(fixpoint) y el bytecode resultante ejecuta correctamente sin "Stack underflow".

## Optimizaciones incluidas

| Optimización | Descripción | Estado |
|--------------|-------------|--------|
| **Const folding numérico** | `2 + 3` → `5`, `10 == 10` → `verdadero`, `6 * 7` → `42` | ✅ Implementado |
| **Const folding de texto** | `"A" ++ "B" ++ "C"` → `"ABC"` | ✅ Implementado |
| **Dead Code Elimination (local)** | Elimina instrucciones después de `Ret`/`Halt` hasta el próximo salto | ✅ Implementado |
| **Rope optimization** | Detecta cadenas `a ++ b ++ c ++ ...` y optimiza la concatenación | ✅ Implementado |
| **DCE Global** | Reemplaza cuerpos de funciones no llamadas con RET simple (preserva entry points) | ✅ ACTIVO — 18/18 smoke tests + fixpoint OK |
| **Inlining** | Inserta cuerpo de funciones llamadas una sola vez en el sitio de llamada | ✅ ACTIVO — verificado vía disassembly (`obtener_cero()` → `PushInt @0`) |
| **Backend C nativo** | Genera código C compilable con gcc (`lumen build --native` / `--aot c`) | ✅ Implementado — Structs, StructInit, Index con escaping correcto |
| **Fixpoint byte-IDENTICAL** | Dos compilaciones de la misma fuente producen bytes idénticos | ✅ Verificado — determinismo total |

## Contenido del paquete

| Archivo | Descripción |
|---------|-------------|
| `compiler_v5.nv` | Fuente del compilador v5 (Lumen) |
| `compiler_v5.nvc` | Bytecode ejecutable del compilador |
| `compiler_v5_fixpoint.nvc` | Fixpoint: compilador compilado por sí mismo |
| `README.md` | Este documento |
| `USAGE.md` | Guía rápida de uso |
| `MANIFEST.txt` | Metadatos del release |

## Requisitos

- **Lumen runtime** (`lumen` CLI) — versión 3.102.33 o superior
- Sistema operativo: Linux, macOS o Windows
- Para compilar desde fuente: Rust 1.100.0+

## Instalación rápida

### Desde release (recomendado)

Descarga el paquete `lumen-compiler-v5-<version>.tar.gz` (o `.zip` en Windows)
desde la sección de releases y descomprímelo:

```bash
tar -xzf lumen-compiler-v5-0.1.0.tar.gz
cd lumen-compiler-v5-0.1.0/
```

### Desde fuente

```bash
# 1. Compilar el runtime de Lumen
cargo build --bin lumen --release

# 2. Compilar el compilador v5 a bytecode
./target/release/lumen build stdlib/compiler/compiler_v5.nv -o compiler_v5.nvc

# 3. Verificar fixpoint (autocompilación)
./target/release/lumen run compiler_v5.nvc stdlib/compiler/compiler_v5.nv -o compiler_v5_self.nvc
```

## Uso

### Compilar un programa Lumen a bytecode

```bash
# Sintaxis básica
./compiler_v5.nvc entrada.nv -o salida.nvc

# Sin -o, genera salida.nvc automáticamente
./compiler_v5.nvc entrada.nv

# Usar el fixpoint (recomendado para pruebas del compilador)
./compiler_v5_fixpoint.nvc entrada.nv -o salida.nvc
```

### Ejecutar bytecode

```bash
# Con el runtime de Lumen
lumen run salida.nvc

# Con argumentos al programa
lumen run salida.nvc arg1 arg2
```

### Ejemplo completo

```bash
# 1. Crear un programa de prueba
cat > hello.nv << 'EOF'
texto nombre = "Mundo";
imprimir("Hola, ", nombre);
EOF

# 2. Compilar a bytecode
./compiler_v5.nvc hello.nv -o hello.nvc

# 3. Ejecutar
lumen run hello.nvc
# Salida: Hola, Mundo
```

### Autocompilación (fixpoint)

El compilador puede compilarse a sí mismo:

```bash
# El compilador compila su propio fuente
./compiler_v5.nvc compiler_v5.nv -o compiler_v5_self.nvc

# El resultado es funcionalmente idéntico
./compiler_v5_self.nvc hello.nv -o hello_self.nvc
lumen run hello_self.nvc
```

### Benchmark: VM vs C nativo vs Cranelift

**Acumulador entero: `acc = acc + i` en bucle `mientras`**

| Iteraciones | VM | C (gcc -O3) | Cranelift (-O2) | Speedup C vs VM |
|-------------|-----|-------------|-----------------|-----------------|
| 100k | 59 ms | 2 ms | 2 ms | ~30× |
| 300k | 167 ms | 2 ms | 2 ms | ~83× |

Ambos backends nativos producen resultados **byte-identicos** con la VM:
- 100k → `4999950000` ✓
- 300k → `44999850000` ✓

**Ejemplo de uso del backend C:**

```bash
# Compilar a C nativo con gcc
./compiler_v5.nvc programa.nv --aot c -o programa_c

# O directamente a binario (lumen build --aot c)
lumen build programa.nv --aot c -o programa

# Ejecutar binario nativo
./programa
```

### Ejemplos de optimizaciones

**Const folding numérico:**
```nv
imprimir(2 + 3);        // → genera PushInt 5 (una sola instrucción)
imprimir(10 == 10);     // → genera PushBool 1 (una sola instrucción)
```

**Const folding de texto (3+ literales):**
```nv
imprimir("A" ++ "B" ++ "C");  // → genera PushStr "ABC" (una sola instrucción)
```

**Rope optimization (variables):**
```nv
texto a = "Hola"; texto b = " "; texto c = "Mundo";
imprimir(a ++ b ++ c);  // → detecta cadena de 3 partes, genera código optimizado
```

**Dead Code Elimination:**
```nv
funcion entero foo() {
    retornar 42;
    imprimir("nunca se ejecuta");  // ← eliminado por DCE
}
```

## Pruebas de humo incluidas

El paquete incluye pruebas básicas que puedes ejecutar:

```bash
# VarDecl
echo 'texto hola = "Hola, Mundo";' > test_vardecl.nv
./compiler_v5.nvc test_vardecl.nv -o test_vardecl.nvc
lumen run test_vardecl.nv

# Comparación ==
echo 'entero y = 42; si (y == 42) { imprimir("IGUAL: ", y); }' > test_eq.nv
./compiler_v5.nvc test_eq.nv -o test_eq.nvc
lumen run test_eq.nvc
# Salida esperada: IGUAL: 42

# Asignación
echo 'texto x = "Hola"; x = "Mundo"; imprimir(x);' > test_assign.nv
./compiler_v5.nvc test_assign.nv -o test_assign.nvc
lumen run test_assign.nvc
# Salida esperada: Mundo

# DCE
echo 'funcion entero foo() { retornar 42; imprimir("muere"); } imprimir(foo());' > test_dce.nv
./compiler_v5.nvc test_dce.nv -o test_dce.nvc
lumen run test_dce.nvc
# Salida esperada: 42

# Const folding de strings
echo 'imprimir("A" ++ "B" ++ "C");' > test_rope.nv
./compiler_v5.nvc test_rope.nv -o test_rope.nvc
lumen run test_rope.nvc
# Salida esperada: ABC
```

## Limitaciones conocidas (MVP)

- **Strings COW reales** (Copy-On-Write en el runtime) requiere cambios en la VM de Lumen (código Rust)
- **Backend C nativo**: requiere gcc; `clang` no disponible; LLVM solo genera `.ll` IR (no binario ejecutable)
- **Funciones anónimas inline** no soportadas como argumentos de orden superior

## Próximos pasos (roadmap)

1. **Strings COW/Ropes en la VM**: Copy-On-Write y rope structures en el runtime de Lumen (código Rust)
2. **Mejoras al backend C**: soporte para arrays, más tipos de datos en el runtime C
3. **Benchmark automatizado**: suite CI que compare VM vs C vs Cranelift en cada commit
4. **Inlining interprocedural**: extender inlining a funciones recursivas y mutuamente recursivas

## Licencia

GPL-3.0 — mismo que el proyecto Lumen principal.
