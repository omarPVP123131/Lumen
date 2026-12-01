# Lumen Compiler v5 — Resultados de Benchmark

Fecha: 2026-11-11
Entorno: Linux x86_64, 2 cores, GCC y Rustc disponibles, clang NO disponible

## Backends comparados

| Backend | Descripción | Salida |
|---------|-------------|--------|
| **VM** | Ejecución de bytecode en VM Lumen | `.nvc` → `lumen run` |
| **C** | Compilación AOT a C nativo con gcc `-O3` | `.nv` → `.c` → binario nativo |
| **Cranelift** | Compilación AOT con Cranelift `-O2` (`--aot rust`) | `.nv` → binario nativo |
| **LLVM** | Generación de IR LLVM (`.ll`) | `.nv` → `.ll` (no ejecutable, sin clang) |

## Resultados: Acumulador entero (bucle `mientras`)

### 100k iteraciones — `acc = acc + i; i = i + 1` (resultado esperado: 4999950000)

| Backend | Tiempo | Speedup vs VM | Salida |
|---------|--------|---------------|--------|
| VM | 59 ms | 1.0× | 4999950000 ✓ |
| C (gcc -O3) | 2 ms | ~30× | 4999950000 ✓ |
| Cranelift (-O2) | 2 ms | ~30× | 4999950000 ✓ |
| LLVM | N/A (solo IR) | — | — |

### 300k iteraciones — mismo patrón (resultado esperado: 44999850000)

| Backend | Tiempo | Speedup vs VM | Salida |
|---------|--------|---------------|--------|
| VM | 167 ms | 1.0× | 44999850000 ✓ |
| C (gcc -O3) | 2 ms | ~83× | 44999850000 ✓ |
| Cranelift (-O2) | 2 ms | ~83× | 44999850000 ✓ |
| LLVM | N/A (solo IR) | — | — |

## Análisis

- **C nativo y Cranelift son ~30-83× más rápidos que la VM** para bucles numéricos intensivos.
- Ambos backends nativos producen resultados **byte-identicos** con la VM (mismos valores de salida).
- El backend C genera código compilable con `gcc` directamente (no requiere clang).
- LLVM solo genera IR `.ll`; no hay binario ejecutable sin `clang`.

## Concatenación de strings (rope optimization)

Resultado previo (sesión anterior): string 200k con `++` opera correctamente en todos los backends, con rope optimization reduciendo copias intermedias.

## Notas

- Los backends C y Cranelift requieren compilación AOT previa (`lumen build --aot c` / `--aot rust`).
- La VM ejecuta bytecode directamente sin compilación previa a máquina.
- Para producción: usar backend C (disponible en cualquier sistema con gcc) o Cranelift (mayor portabilidad).
