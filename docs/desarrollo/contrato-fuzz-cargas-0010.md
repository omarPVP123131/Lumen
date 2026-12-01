# Contrato de validación 0010 — fuzz acotado y cargas mayores

Esto es una ampliación de QA, no una API nueva ni una declaración de seguridad universal. VERSION 3.100.0; el runtime de 0009 se mantiene salvo correcciones que se documenten explícitamente en el informe de cierre.

## Corpus de frontend

`verificar_fuzz_acotado.py` genera 108 entradas deterministas con semilla inicial 10001:

- 48 secuencias de tokens y 32 textos aleatorios (incluyen Unicode, escapes, NUL y delimitadores).
- 20 prefijos truncados de una función recursiva válida.
- Cuatro fuentes con aceptación/rechazo conocido: programa vacío y Unicode válidos; expresión incompleta y bloque de función abierto inválidos.
- Cuatro profundidades de paréntesis: 8, 32, 96 y 192, con aceptación esperada.

Cada fuente se comprueba con **`check`**, no se ejecuta como programa. Para las 100 entradas sin oráculo sintáctico solo se exige terminar normalmente con exit 0 o 1, sin panic ni timeout. Un input aleatorio aceptado no es por sí solo un bug, y uno rechazado no demuestra diagnóstico correcto. Las ocho fuentes con oráculo explícito además deben cumplir su aceptación/rechazo esperado.

Este corpus no introduce bytes UTF-8 inválidos, no fuzzifica bytecode ni opcodes y no usa libFuzzer. Profundidad 192 no equivale al «nesting extremo» del catálogo: esa casilla permanece pendiente.

## Programas generados y oráculo

`fuzz_cargas.py` genera dieciséis semillas consecutivas 10001..10016. Cada una incluye:

- Doce expresiones integer i64, árboles de hasta cuatro niveles, aritmética/bits/shifts/división/módulo, incluidos enteros cercanos a los extremos.
- Lista con copia y mutación aislada; closure con captura por valor; préstamo mutable y write-back al salir por error; control de bucle con break/continue.

El evaluador Python calcula i64 con precisión arbitraria y wrap explícito; división entera truncada hacia cero sin convertir a float; módulo euclídeo incluso con divisor negativo; desplazamientos 0..63. No se eligen divisores cero dentro de las expresiones generadas; los errores se ejercitan en un bloque capturado independiente. No es un intérprete completo de LÚMEN.

Se exige stdout exacto del oráculo, exit 0 y stderr vacío en VM/JIT/C/Cranelift/LLVM. Cinco motores coincidiendo en un mismo fallo no pueden convertirlo en PASS. Los tests Python fijan vectores de wrap/división/módulo/bits, forma y reproducción del corpus y resultados independientes de las cargas.

Las fuentes finales en `fuzz/regresiones0010/` son material reproducible, no un corpus minimizado por cobertura. El generador y la semilla siguen siendo la fuente del oráculo; no se actualizan los expected copiando salidas de los motores.

## Nueve cargas

| Nombre | Tamaño y oráculo |
|---|---|
| `loop_millon` | 1 000 000 iteraciones; contador y suma aritmética. |
| `llamadas_millon` | 1 000 000 invocaciones en la fuente a función integer; suma de residuos calculada por Python. Puede ser optimizada por un backend; no mide llamadas físicas tras optimizar. |
| `recursion_100` | Descenso 100..0; resultado 5050. No stack overflow ni profundidad ilimitada. |
| `criba_2000` | Criba hasta 2000; 303 primos y suma 277050 contrastados por división de prueba en Python. |
| `ordenaciones_128` | Bubble/insertion/selection sort sobre 128 valores; se compara cada elemento de las tres salidas con `sorted`, y se verifica original no mutado. |
| `busquedas_1024` | Linear/binary search en 1024 valores; incluye ausentes y extremos. |
| `matriz_16` | Dos matrices 16×16; se comparan los 256 productos escalares, no solo checksum. |
| `rangos_valores_copias` | Rangos vacíos, negativos e inclusivos, copia/mutación, rango local recursivo, filas anidadas y error capturado. |
| `fuente_1000_lineas` | Exactamente 1000 líneas no vacías; acumulación de 998 sentencias. No se denomina programa enorme ni 10 000 líneas. |

La corrección de rangos es de construcción/coste, no una redefinición de sus límites. No se certifican aquí límites dinámicos con efectos, rangos que alcanzan i64 MAX ni terminación ante overflow del contador.

La matriz Torture integra estas cargas. La excepción explícita para `1000 líneas` sustituye el antiguo bloqueo incondicional de toda sección 28: las demás cargas de esa sección permanecen sin ejecutar. Medidas de tiempo/RSS son observaciones de CLI debug, no benchmark release ni comparación pura de ejecución entre motores.

## Aislamiento y reproducción

```sh
python3 -m unittest discover -s tests/torture -v
python3 tests/torture/verificar_fuzz_acotado.py --lumen /ruta/lumen --out /tmp/fuzz0010 --seed 10001 --n 16
python3 tests/torture/ejecutar.py --bloque cargas --lumen /ruta/lumen --out /tmp/cargas0010
python3 tests/torture/verificar_sanitizadores.py --bloque fuzz_cargas --lumen /ruta/lumen --out /tmp/asan0010
```

El directorio `--out` del runner fuzz debe ser nuevo: no sobrescribe una pasada anterior. `--n` admite 1..64. Fuentes/check/build/run, semilla, expected, hashes y estados quedan en JSON incremental, útil incluso si el runner se interrumpe. No interpretar un JSON parcial como una pasada completa: comprobar block, n y cantidad de casos/motores.

Runner normal: CPU 30 s, espacio virtual 768 MiB, archivo 32 MiB, wall-clock 35 s **por subproceso**; `MALLOC_ARENA_MAX=2` explícito. Timeout mata el grupo, incluidos compiladores hijos; una prueba Python verifica captura de salida y timeout. Un caso tiene límite de construcción y otro de ejecución: no hay deadline global de toda la suite. Varios runners pueden sumar recursos; no se promete una cota global de RAM ni se instala swap como sustituto del aislamiento.

ASan/UBSan usa el runner separado de 90 s sin RLIMIT_AS por su gran reserva virtual, detección de leaks desactivada y opciones heredadas del bloque 0008 para forzar GC. Su bloque `fuzz_cargas` contiene las 16 semillas fijas y nueve cargas; no cambia con el `--seed` de otro runner. `todos` incluye además 38 fixtures anteriores. No es ThreadSanitizer.

Se conserva el CLI congelado durante las pasadas para evitar el reenlace por feature-unification Cargo. En una sesión nueva se reconstruye desde fuentes, se registra su nuevo hash y se usa ese mismo binario para todos los resultados; no se atribuyen resultados al hash del CLI de otro entorno.

## Fuera del cierre

Ausencia universal de crash/wrong-code/leaks/races, fuzzer de bytecode, diagnósticos semánticos exhaustivos, OOM/1 GB/una hora, release/performance, otras plataformas y CI remoto. No se elimina una semilla que falla para lograr verde. TCP opaco y servidores son incrementos posteriores; clases/interfaces/GUI siguen diferidas.
