# LÚMEN 3.100.0 — cierre de dos brechas de rendimiento

Fecha de release: 2026-11-11.

## Qué se resolvió

### 1. Decimales nativos en el backend C

El emisor XE ahora representa constantes y expresiones decimales como
`double` (kind 5), con locales promovidas por key léxica. Aritmética mixta,
comparaciones y negación no necesitan construir un `Val` en cada operación.
Los builtins raíz, piso, techo, redondeo, absoluto y potencia decimal
mantienen esa cadena nativa. Los bordes con llamadas genéricas, impresión,
listas y otros contenedores convierten de nuevo a `Val`.

No se cambió la ABI de las funciones C. Parámetros, referencias, capturas,
nombres con sombreado y globales compartidas conservan sus celdas. La
optimización no promete eliminar todo el boxing decimal de todo programa.

Se impide la contracción FMA mediante pragmas GCC/Clang: la VM redondea
multiplicación y suma como operaciones separadas. Sin esta protección, el
probe `fbench` divergía en el último bit al compilar con `-O3 -march=native`.

### 2. Enteros LLVM en bucles anidados

El backend excluía todas las declaraciones de scopes internos. Ahora puede
promover una declaración única aunque se ejecute varias veces dentro de
un bucle; cada declaración reinicializa el slot nativo. Nombres repetidos,
sombreado de parámetros, referencias y capturas quedan excluidos.

Los globales privados de entrada también pueden promoverse si ninguna
otra función referencia ese nombre. Las globales compartidas siguen en
celdas visibles por el resto del programa.

### Corrección adicional detectada por la regresión

En el camino XE de C, una asignación podía modificar su destino antes de
comprobar que su RHS había lanzado. Esto ya ocurría en 3.99.0. Ahora se
evalúa el RHS una sola vez en un temporal, se comprueba el error y solo
entonces se escribe el destino. La división f64 nativa también comprueba
cero y propaga al handler antes de asignar.

## Mediciones

### Diagnóstico antes/después

Mismo entorno, probes conservados en `benchmarks/probes-v3.99.0/`, mínimo
de tres ejecuciones de cada ejecutable AOT. CLI debug en ambos lados;
el código AOT se compila optimizado. La medición posterior corresponde a
la fase de desarrollo tras las mejoras de promoción y el control FMA;
no se presenta como una mediana de la suite oficial ni como garantía.

| Probe / backend | Antes (ms) | Después (ms) | Factor observado |
|---|---:|---:|---:|
| `mb` / C | 593.858 | 19.114 | 31.07× |
| `mb2` / C | 607.582 | 18.243 | 33.30× |
| `sv3` / LLVM | 49.487 | 2.587 | 19.13× |
| `sieve` / LLVM | 24.148 | 2.335 | 10.34× |

Las salidas fueron idénticas antes/después y entre motores. El CSV completo,
con los tres backends y no solo los mejores casos, está en
`benchmarks/diagnostico-v3.100.0.csv`.

### Suite oficial sobre la release

CSV: `benchmarks/resultados-v3.100.0.csv`; cinco ejecuciones solicitadas
al script. El script conserva su método original: algunas mediciones VM
usan una única ejecución; las columnas se denominan `ms_mediana` en el CSV.
No se comparan mediciones de sesiones distintas como un antes/después aislado.

| Tarea | VM | C AOT | Cranelift | LLVM | C nativo |
|---|---:|---:|---:|---:|---:|
| decimal 2M | 493.78 | 3.44 | 7.94 | 2.85 | 2.83 |
| sieve 50k | 36.47 | 4.42 | 2.49 | 1.61 | 1.31 |
| suma 5M | 825.50 | 25.37 | 30.90 | 7.55 | 9.14 |
| fib30 | 12.05 | 31.50 | 21.03 | 14.18 | 2.74 |

Todas las salidas coinciden con la referencia C. El control C nativo y los
binarios AOT tienen sobrecostes de arranque distintos; los ratios son
observaciones de esta máquina, no promesas de velocidad universal.

## Verificación

- `cargo test --workspace -j 1`: **1210 aprobados, 0 fallos**.
- Clippy workspace/all-targets con `-D warnings`: exit 0. Cargo conserva
  avisos de dependencias de manifiesto, detallados en el log; no se afirma
  que el comando haya producido cero mensajes de advertencia.
- `cargo fmt --all -- --check`: exit 0.
- Paridad estricta VM/C/Cranelift/LLVM: **24/24**.
- QA: **20/20**.
- CI gate: **299/303**, con cuatro fallos esperados, cero crashes y cero
  fallos no permitidos.
- Dos regresiones nuevas permanentes: decimales nativos y sus fronteras,
  división sin mutar destino al lanzar, FMA, préstamos, closures y sombreado;
  enteros LLVM en scopes internos, reinicialización y globales compartidas.
- Fixpoint VM/C/Cranelift/LLVM: **byte-idéntico, 172,163 B**.

SHA-256 del bytecode del fixpoint:
`f8096f46ae6135a278a0f63a1e9b38117e397b32973dae355c793e409416ba5e`.

Campaña sobre la release final: **200 semillas × 5 motores, 0 diferencias,
0 timeouts, exit 0**, semillas 3100101–3100300. Esta corrida no requirió
repeticiones por presión de memoria.

Los resultados de la campaña diferencial de release se registran por
separado en `verificacion-v3.100.0/fuzz-release.json` y su log. El fuzzer
compara stdout y stderr por separado como bytes y exige el mismo exit,
con VM sin JIT como referencia. Los otros motores son JIT, C, Cranelift
y LLVM. No se normalizan mensajes ni rutas.

## Camino a v4.0

Esta entrega cierra los dos casos de rendimiento seleccionados, no toda
posible oportunidad de especialización. Siguen siendo genéricos los bordes
no demostrados por los análisis y parte de la aritmética dinámica.

Antes de declarar v4.0: campaña de **1,000 semillas sobre el candidato de
release**, repetir batería completa y fixpoint, y congelar/documentar el
contrato estable de lenguaje y biblioteca. Esa campaña de 1,000 semillas
no se presenta como completada por esta versión.

## Reproducción

```bash
cargo build --release -p lumen-cli -j 1
LUMEN="$PWD/target/release/lumen" python3 scripts/fuzz_diferencial.py --seed 3100101 --n 200 --jobs 2
LUMEN="$PWD/target/release/lumen" bash scripts/paridad_decimal.sh
LUMEN="$PWD/target/release/lumen" python3 scripts/bench_oficial.py --runs 5
FIXPOINT_REPORT_PATH=/tmp/fixpoint.md bash scripts/verificar_fixpoint.sh
```

No compilar la release en paralelo con el fuzz pesado en entornos de 2 GiB.
