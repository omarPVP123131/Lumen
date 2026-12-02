# 0010 — Fuzz reproducible y cargas acotadas

Estado: **validado localmente, no release**. Revisión `3.100.0-dev.0010-fuzz-cargas`. VERSION permanece **3.100.0**, no release.

[Alcance previo](alcance-fuzz-cargas-0010.md) · [Contrato, oráculos y límites](contrato-fuzz-cargas-0010.md)

## Qué se añadió

- Corpus determinista de **108 entradas frontend**: 48 de tokens, 32 de texto/Unicode, 20 prefijos truncados y ocho con oráculo explícito de aceptación/rechazo (cuatro de ellos de nesting 8/32/96/192). `check` solamente; las entradas aleatorias no se ejecutan.
- **16 semillas × cinco motores** con oráculo Python independiente: expresiones i64 con wrap/bits/división/módulo, listas/copia, closures, errores y write-back de préstamos. No se toma consenso de VM/AOT como verdad.
- **Nueve cargas × cinco motores**: millón de iteraciones, millón de llamadas en la fuente, recursión 100 niveles, criba 2000, tres ordenaciones sobre 128 valores, búsquedas sobre 1024, matriz 16×16, fuente de exactamente 1000 líneas y rangos con copia/recursión/anidamiento/error.
- Generador/oráculo/runner con ocho tests Python; 25 fuentes válidas durables en `fuzz/regresiones0010/`.
- Nuevas regresiones Rust: una IR sobre append del rango, una sobre delta de pila AOT y dos diferenciales AOT (rangos/copia y millón de llamadas). CI actualizado; no se afirma ejecución remota.

## Primer fallo y corrección

La primera pasada completa obtuvo **225 PASS / 3 FAIL**. VM/JIT terminaron el millón de llamadas; **C, Cranelift y LLVM agotaron wall-clock 35 s**. No se redujo el tamaño ni se aumentó el timeout para ocultarlo.

El IR materializaba `0..1000000` sobre la pila con `ArrayPush` genérico. Ese operador preserva semántica por valor copiando todos los elementos en cada agregado en los nativos. La construcción era **cuadrática**, antes incluso de empezar las llamadas. El C generado confirma el bucle `_arr_push`, y sus fuentes/transcript se conservan.

Se usa ahora un **temporal local exclusivo** para el rango y el operador existente `ArrayPushVar`, con crecimiento amortizado. Al terminar se carga el valor construido; no se cambia `ArrayPush` genérico ni se expone memoria o ownership nuevos. Se corrige el delta del simulador AOT para ese operador a **-2**, coherente con los dos operandos ya consumidos por VM y nativos (receptor y valor; no retorna un tercer valor).

La regresión nueva exige rangos vacíos/negativos/inclusivos, copia y mutación aislada, temporales locales recursivos, rangos anidados en listas y error capturado. Pasada dirigida después de corregir: **10/10 PASS** (dos programas × cinco modos). El millón se mantuvo completo; los tiempos observados de ejecución nativa en esa pasada fueron aproximadamente **0.29 / 8.24 / 10.65 s** (C/Cranelift/LLVM), frente al timeout de 35 s de cada uno antes de corregir. CLI debug y entorno compartido: no son cifras de benchmark release ni garantías de rendimiento.

## Validación final

| Pasada final | Resultado |
|---|---|
| Workspace Rust | **1301 PASS / 0 FAIL / 0 ignorados**. |
| Corpus/frontend + semillas + cargas | **233 PASS / 0 FAIL**: 108 checks frontend + 80 ejecuciones generadas + 45 cargas. |
| Torture integrado | **300 PASS / 0 FAIL**: 65 base + 40 numéricas + 90 compuestas + 60 concurrentes + 45 cargas. |
| C ASan/UBSan | **63 PASS / 0 FAIL**: 38 previos + 25 nuevos programas. Sin detectar leaks. |
| Paquetes / herramientas / base | **17 / 27 / 55 PASS**. |
| Cabeceras / respuesta / opciones / HTTPS | **145 / 165 / 130 / 55 PASS**. |
| Python | **8 tests de oráculos/runner + 4 empaquetado PASS**. |
| Formato / Clippy / separación | Exit **0**; avisos Cargo de manifiestos conservados. |

Catálogo de **584 casillas: 160 PASS, 0 FAIL, 39 NO SOPORTADO, 42 NO APLICA y 343 NO EJECUTADO**. Son **19 casillas nuevas**: catorce asociadas a las cargas y cinco del corpus de fuzz acotado. No 233 ni 300 casillas nuevas. Los 45 casos de cargas también están en la pasada fuzz: no sumarlos dos veces como cobertura distinta. Las 100 entradas frontend sin oráculo sintáctico solo certifican la robustez observada en ese corpus.

En la pasada final compartida, el millón de llamadas tardó aproximadamente VM/JIT/C/Cranelift/LLVM **20.14 / 19.57 / 0.68 / 22.70 / 25.58 s** (wall observado, sin construcción). La contención con otros runners explica que no sean los tiempos de la pasada dirigida. Se conservan ambos conjuntos, sin elegir el más rápido como supuesto benchmark.

Evidencia en [resultados-fuzz-cargas-0010](resultados-fuzz-cargas-0010/README.md). Los JSON incrementales y logs interrumpidos no se consideran cierre; se verificó el corpus completo, hashes y oráculos antes del sellado.

El CLI anterior reconstruido al iniciar tenía SHA-256 `a48ba997dfeda71e85dcf2086262dffb1507d45658188cece72d563708e0aa11`. La copia corregida y congelada para el cierre tiene SHA-256 **`40a9e489b891d0046899aa8b21010411fc8d8fdf619af9ab458d9ee7c1b85c3e`**. Son builds de este entorno; no se reatribuyen las pasadas iniciales al hash nuevo ni al CLI de 0009.

## Límites que siguen vigentes

Los 100 inputs frontend sin oráculo de validez prueban terminación normal/sin panic, no diagnósticos correctos. Profundidad 192 no certifica nesting extremo. Fuentes válidas: resultado exacto Python, exit 0 y stderr vacío; 45 ejecuciones de cargas aparecen también en Torture, por lo que no se suman dos veces como cobertura distinta.

Límites normales: CPU 30 s, AS 768 MiB, archivo 32 MiB y wall 35 s por proceso; `MALLOC_ARENA_MAX=2`. GNU time no estaba instalado durante el diagnóstico inicial: RSS `null` no significa memoria cero; se instaló para el cierre. ASan/UBSan usa 90 s y no RLIMIT_AS, sin detección de leaks ni ThreadSanitizer. Se registró un build focalizado con features distintos terminado en SIGKILL y se limpió el hijo de una pasada sanitizer interrumpida; la evidencia de cierre es la pasada workspace final, no aquel build.

No libFuzzer prolongado, bytecode malicioso, validez exhaustiva de diagnósticos, stack overflow, OOM/1 GB/una hora, ausencia universal de fugas/carreras/wrong-code, memoria global acotada, otras plataformas o CI remoto. Swap no habilitado. Las exclusiones de alcance no convierten automáticamente casos pendientes en NO SOPORTADO.

## Entrega y siguiente bloque

Entrega separada **0010**: ZIP de fuentes/manifiesto y evidencia propia, con CRC y SHA-256 por archivo verificados localmente; tamaños/MD5 de las cargas contrastados en Drive. No se descargó nuevamente el ZIP remoto. **0001–0009 intactos**. Índice vivo actualizado después de sellar, sin hashes futuros autorreferenciales dentro del ZIP.

Después: **TCP opaco**, bytes/EOF/timeout/cierre sin sockets o punteros expuestos como enteros; servidor TCP y después HTTP mínimo. Clases/interfaces/GUI siguen diferidas. No se ha añadido TCP ni servidor en este incremento.
