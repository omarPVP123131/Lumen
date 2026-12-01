# LÚMEN 3.99.0 — cierre de optimizaciones y fuzzing profundo

Fecha de release: 2026-11-11.

## Resultado

Se completaron ambos frentes de esta versión: optimizaciones de enteros,
arrays y matemática nativa en Cranelift, y ampliación del fuzzing diferencial
antes de v4.0. Esto no declara cerradas todas las brechas de rendimiento.

### Cambios principales

- Propagación de tipos de división/resto enteros; escrituras de arrays
  promovidos y reconocimiento de arrays privados del nivel superior.
- Matemática Cranelift nativa sobre i64/f64: raíz, piso, techo, redondeo,
  absoluto y potencia decimal. Las conversiones de matemática saturan a i64.
- Análisis LLVM más robusto para escrituras de arrays en scopes anidados.
- Línea de traza correcta antes de escrituras genéricas que pueden lanzar.
- Escrituras promovidas C: rama de error sin store posterior y valores i64
  exactos por encima de 2^53 (sin conversión intermedia a double).
- Errores síncronos de lectura/escritura de archivos estables entre motores.
- C y LLVM convierten resultados de piso/techo/redondeo con saturación y
  NaN → 0, en vez de depender de casts fuera de rango.
- Inicialización segura de bindings locales Cranelift. El fixpoint detectó
  un segfault por bytes antiguos de pila interpretados como un `T_PTR`;
  las declaraciones limpian el tag antes del store, conservando deep-copy
  y COW. Las asignaciones conservan el write-through de `prestado mut`.

## Validación del árbol final

| Control | Resultado |
|---|---|
| `cargo test --workspace -j 1` | 1208 aprobados, 0 fallos |
| `cargo fmt --all -- --check` | exit 0 |
| Clippy workspace/all-targets con `-D warnings` | exit 0; avisos Cargo de dependencias de manifiesto conservados en el log |
| Paridad estricta VM/C/Cranelift/LLVM | 24/24 |
| Regresión QA | 20/20 |
| CI gate | 299/303; 4 fallos esperados; 0 crashes/fallos no permitidos |
| Fuzz profundo debug | 200 semillas únicas validadas en VM sin JIT, JIT, C, Cranelift y LLVM |
| Fuzz adicional release final | 30 semillas nuevas × 5 motores, 0 fallos |
| Regresiones nuevas Rust | 5 tests, aprobados |
| Fixpoint | VM/C/Cranelift/LLVM byte-idéntico, 172,163 B |

SHA-256 del bytecode del fixpoint:
`f8096f46ae6135a278a0f63a1e9b38117e397b32973dae355c793e409416ba5e`.

La primera corrida de 200 semillas no terminó limpia: una compilación
release simultánea produjo presión de memoria y timeouts en 23 semillas.
Esas 23 se repitieron sin esa carga y todas pasaron. No se cuentan los
timeouts como éxitos ni se oculta el resultado original. La evidencia
está en `fuzz-v3.99.0.json` y en `verificacion-v3.99.0/`.
Las 30 semillas de release corresponden al árbol con la corrección final
de bindings; las 200 de desarrollo preceden a esa última corrección.

## Rendimiento

Mediciones finales de la suite oficial, milisegundos. Son observaciones
locales, no garantías; véanse el CSV y el script para conocer el método.

| Tarea | VM | C AOT | Cranelift | LLVM | C nativo |
|---|---:|---:|---:|---:|---:|
| decimal 2M | 452.03 | 12.33 | 8.01 | 4.30 | 4.23 |
| sieve 50k | 38.48 | 4.48 | 2.60 | 22.18 | 1.68 |
| suma 5M | 861.64 | 25.47 | 26.40 | 7.61 | 8.65 |
| fib30 | 14.14 | 30.37 | 19.67 | 13.98 | 2.90 |

Todas las salidas coinciden con la referencia C. Para las optimizaciones
individuales hay probes reproducibles en `benchmarks/probes-v3.99.0/`.
No se deben comparar ratios de corridas distintas como si fueran un
benchmark aislado antes/después.

## Pendientes conocidos

- Promoción decimal general del emisor C: el probe de matemática sigue
  boxeando gran parte del bucle; añadir más atajos de llamadas no lo resuelve.
- Promoción entera LLVM en algunos scopes anidados: la criba todavía paga
  operaciones genéricas. La mejora del análisis de arrays no cierra ese frente.
- Los mensajes estables de E/S documentados son síncronos; no se extiende
  aquí ese contrato a todas las variantes asíncronas.

## Reproducción

```bash
cargo build --release -p lumen-cli -j 1
LUMEN="$PWD/target/release/lumen" python3 scripts/fuzz_diferencial.py --seed 399001 --n 200 --jobs 2
LUMEN="$PWD/target/release/lumen" bash scripts/paridad_decimal.sh
LUMEN="$PWD/target/release/lumen" python3 scripts/bench_oficial.py --runs 5
FIXPOINT_REPORT_PATH=/tmp/fixpoint.md bash scripts/verificar_fixpoint.sh
```

En entornos de 2 GiB no ejecutar el build release y el fuzz pesado a la vez.
El fuzzer compara stdout y stderr por separado como bytes y exige el mismo
exit; no normaliza rutas ni mensajes. Conserva automáticamente los casos
fallidos con fuente, comandos, salidas y códigos de salida.
