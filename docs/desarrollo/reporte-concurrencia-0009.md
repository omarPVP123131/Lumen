# 0009 — Concurrencia acotada y diferencias entre motores

Revisión `3.100.0-dev.0009-concurrencia`. VERSION permanece en **3.100.0**; no release ni certificación de toda la concurrencia. [Alcance inicial](alcance-concurrencia-0009.md) y [contrato/límites](contrato-hilos-0009.md).

## Trabajo realizado

Doce programas × cinco motores = **60 ejecuciones nuevas**: 2/4/8/16 workers, joins intercalados, cola/copia de compuestos, productores/consumidores, tareas compartiendo canales, resultados de error, callbacks anidados y canales creados dentro de workers. Oráculos escritos antes de ejecutar; el orden del scheduler no se adopta como salida esperada.

Módulo aditivo **`stdlib/hilos.nv`**, ES/EN: mismos wrappers de hilos/tareas nombradas/canales/mutex, sin arrastrar los demás modelos del módulo histórico. Se conserva `concurrencia.nv`, cuyo import completo aún no tiene soporte uniforme AOT. No se quita una funcionalidad operativa para conseguir un PASS ni se rebautiza como implementado un prototipo.

## Fallos y correcciones

| Hallazgo | Corrección |
|---|---|
| VM genera IDs a partir del tamaño del mapa; un join seguido de spawn pisa un handle vivo | Contador monótono por contexto; fixture con cuatro resultados distintos y join consumido. |
| Join nativo repetido vuelve a usar pthread/resultado consumido | Estado de reclamación/consumo protegido por cerrojo; el segundo intento devuelve error. |
| VM extrae temporalmente el receiver del registro y rechaza al segundo consumidor | Receiver compartido con mutex por canal; el registro se libera antes de esperar y los envíos no usan ese candado. |
| Tareas VM no comparten canales/mutexes con el padre | Comparten los mismos registros que los hilos del bloque. |
| Error runtime del worker o callback mata el proceso nativo, pero VM devuelve error | Frontera runtime independiente: convierte error no atrapado en `error(texto)` sin consumir handlers de usuario; restaura estado exterior al volver del callback. |
| VM libera el mutex antes del callback | Guard vivo durante todo el callback. Test Rust con señales/`try_lock`, sin sleep; comprueba también liberación tras error. |
| Callbacks anidados pisan staging/estado exterior y VM pierde su salida de texto | Guardar/restaurar staging nativo; buffer/echo de callback síncrono VM coherentes. |
| Tipado de join/await/recv/callback presupone entero/texto fijo e impide recuperar estructuras | Resultado dinámico compatible con tipo receptor explícito; fixtures de estructura con texto/lista. No añade inferencia genérica nueva. |
| El nombre del worker C depende de un string del heap del padre | Copia independiente antes de lanzar; liberación en el worker o al fallar su creación. |
| Nativo publica canal/mutex antes de inicializar y consulta contadores sin sincronización | Registro/consulta bajo el mismo cerrojo; publicación tras inicializar. |
| Wrapper público con nombre de callback en parámetro produce ceros en C y crash en Cranelift | Análisis compartido del ABI: nombre no demostrablemente literal implica firma boxed conservadora para los posibles destinos. Dos unitarias, literal/no literal. |
| Runner de RAM intenta indexar un archivo GNU time vacío tras terminar un proceso | Registrar RAM desconocida (`null`) sin perder el transcript por IndexError. No convierte el proceso fallido en PASS. |

La pasada original también usaba nombres importados sin prefijo dentro de expresiones que el loader no resolvía y tipos inferidos incorrectamente para compuestos dinámicos. Los fixtures finales usan nombres públicos prefijados y receptores tipados; no se inventa soporte para todo el módulo antiguo ni se baja la exigencia del resultado esperado.

## Fallo intermitente de recursos conservado

La repetición inicial obtuvo **498 PASS / 2 FAIL**. Ambos fallos aparecieron en Cranelift al crear 16 workers con canales bajo RLIMIT_AS 768 MiB. Un shim instrumentado confirmó `pthread_create` → **11/EAGAIN**, seguido del error de join del handle inválido. Las arenas glibc podían reservar grandes rangos virtuales por contención sin ocupar esa RAM física.

Se conserva el diagnóstico con y sin límites y el transcript fallido original. No se declaró una carrera corregida sin demostrarla, ni se subió la memoria a escondidas. El runner normal declara ahora **`MALLOC_ARENA_MAX=2`**, manteniendo CPU/espacio virtual/plazo. Con ese ajuste se repitieron los cinco programas en cinco motores veinte veces. No es garantía de arranque bajo OOM, cierre completo de fallos de recursos ni prueba de race-freedom.

## Validación del cierre

- **12 programas de concurrencia: 60 PASS / 0 FAIL**, VM/JIT/C/Cranelift/LLVM.
- Torture conjunto: **255 ejecuciones PASS / 0 FAIL**: 65 base + 40 numéricas + 90 compuestas + 60 de concurrencia.
- Catálogo de 584: **141 PASS, 0 FAIL, 39 NO SOPORTADO, 42 NO APLICA y 362 NO EJECUTADO**. Once casillas nuevas con evidencia; ni 60 ni 500 casillas nuevas.
- Repeticiones configuradas: **500 PASS / 0 FAIL**; cinco programas × cinco modos × veinte, contabilizados aparte. No se infiere ausencia de carreras a partir de ellas.
- C ASan/UBSan: **38 PASS / 0 FAIL**, ocho numéricos + 18 compuestos + 12 concurrentes. Sin detección de leaks, sin RLIMIT_AS; no ThreadSanitizer.
- Workspace Rust: **1297 PASS / 0 FAIL / 0 ignorados**. Incluye doce regresiones AOT, dos unitarias del análisis ABI y una prueba directa del guard mutex VM añadidas en 0009.
- Paquetes CLI 17, herramientas 27, base 55, cabeceras HTTP 145, respuesta HTTP 165, opciones HTTP 130 y HTTPS 55 PASS.
- Formato, Clippy y separación exit 0; quedan avisos de manifiesto Cargo registrados. Cuatro tests Python de empaquetado PASS.
- CLI congelado: SHA-256 **`f4c3465b3772f2ed5bf1f59d5c48ab856934316703d74aea0bd6b3154ff414ac`**. Las pasadas usan esa copia, independiente de los reenlaces Cargo del workspace.

## Entrega y pendientes

Evidencia en [resultados-concurrencia-0009](resultados-concurrencia-0009/README.md), con logs/JSON, fuentes y diagnósticos separados. Snapshot propio en Drive `lumen`, ZIP/manifiesto/CRC/hashes verificados localmente y metadatos remotos contrastados; 0001–0008 no se sobrescriben.

**No está certificado todo el subsistema.** Quedan 64/100 hilos, 1000 tareas, recursos/agotamiento uniformes, cierre/deadlines/cancelación, handles tipados, fairness, stdout global de workers, otras primitivas/prototipos, sintaxis async/await completa y otras plataformas. Los registros nativos conservan su límite histórico de 256 creaciones por tipo; este bloque no lo transforma en soporte de cargas ilimitadas.

Pruebas en Linux x86_64, CLI debug; no ausencia de fugas/carreras, cota global de memoria, rendimiento release o CI remoto. Swap permitido pero no necesario ni habilitado.

Siguiente bloque: **fuzz y cargas acotadas**; después TCP opaco y servidores TCP/HTTP mínimo. OOM/1 GB/una hora siguen requiriendo entorno dedicado. Clases/interfaces/GUI diferidas. No se ha añadido TCP ni servidor en 0009.
