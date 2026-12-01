# Cabeceras HTTP, auditoría y primera matriz Torture 0–36

**Revisión de desarrollo 3.100.0-dev.0005-cabeceras-auditoria. VERSION permanece en 3.100.0. No es un release ni la finalización de toda la suite solicitada.**

## Resultado entregado

1. Se conserva exactamente la estructura pública de dos campos `RespuestaHTTP` y sus operaciones. La nueva `RespuestaHTTPCompleta` añade las cabeceras mediante operaciones GET/POST independientes, con aliases españoles e ingleses.
2. Búsqueda sin distinguir mayúsculas, valores repetidos separados —sin mezclar Set-Cookie con comas—, límites finales de 64 campos y 16 384 bytes normalizados, y rechazo de entradas malformadas. Provisionales/trailers no aparecen como cabeceras finales.
3. VM/JIT cambian de ureq a reqwest/rustls con parser HTTP/1 estricto; los nativos conservan libcurl y comparten validación/representación. Se mantiene decodificación gzip acotada sin borrar metadatos originales.
4. Se corrigen fallos de herramientas y base encontrados durante la auditoría; se endurecen extracción/copia local y edición de metadatos de paquetes.
5. Se registra cada casilla normalizada de las secciones 0–36 con uno de los cinco estados solicitados, fuentes, oráculos y evidencia. No se disfraza una prueba omitida como PASS.

Contratos: [HTTP](contrato-cabeceras-http.md) y [auditoría de herramientas/paquetes](auditoria-herramientas-paquetes.md).

## Verificación final ejecutada

Linux x86_64, CLI estándar **debug**, Rust 1.100.0. Todas las siguientes pasadas finalizaron con exit 0. El hash del binario coincide entre las matrices específicas y la matriz Torture.

| Grupo | PASS | FAIL | Alcance |
|---|---:|---:|---|
| `cargo test --workspace -j1` | 1254 | 0 | Pruebas Rust, integración y doctests del workspace estándar. |
| Cabeceras HTTP | 145 | 0 | 29 casos × VM/JIT/C/Cranelift/LLVM. |
| Respuesta HTTP previa | 165 | 0 | Regresión de estado/cuerpo, HTTP/HTTPS y errores. |
| Opciones HTTP | 130 | 0 | Plazos, límites y controles de tipos/aridad anteriores. |
| Confianza HTTPS | 55 | 0 | PKI efímera local, CA, nombre y configuración inválida. |
| Herramientas/proyectos/paquetes CLI | 27 | 0 | Fuentes temporales y HOME aislado; incluye round-trip pequeño de paquete. |
| Base general | 55 | 0 | Diez regresiones positivas × cinco modos y cinco rechazos negativos. |
| Casos concretos Torture | 65 | 0 | Trece programas pequeños × cinco modos. |
| Empaquetado estándar | 4 | 0 | Tests Python de selección/validación del paquete. |

`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -j1 -- -D warnings` y separación estándar/legacy: exit 0. Los logs conservan los avisos de dependencias de manifiesto emitidos por Cargo; no se afirma que toda salida esté vacía. Los diez tests Rust de `lumen-pkg` están **incluidos** en el total de workspace; no se suman otra vez como si fueran diez ejecuciones nuevas.

Hash SHA-256 del CLI comprobado:

`7934ff52a9e3a5e39755fd69d2543555834b4a729047cb8b579d99d2ba1931b8`

### Cabeceras: qué se probó

GET/POST bilingües, preservación del literal antiguo, repeticiones con distinto case, cookies con fecha, valor vacío y trimming de SP/HTAB, UTF-8, límites exactos 64/16384 y excesos 65/16385, 100/103 antes de la final, provisional sin final, provisional con 65 campos y final válida, trailers no expuestos, gzip con metadatos intactos, 404 con cabeceras y rechazo de nombres/líneas/folding/controles/NUL/UTF-8 inválidos/Content-Length conflictivo/cabecera truncada. Content-Encoding desconocido o repetido se rechaza.

Se exige el mismo resultado de contrato entre los cinco modos, no mensajes idénticos de librerías diferentes ni idénticos límites internos de parsing crudo. No se infiere cobertura de todos los niveles JIT por usar `--jit`.

## Torture & Compatibility: clasificación de 584 casillas

| Estado | Casillas |
|---|---:|
| PASS | 79 |
| FAIL | 0 |
| NO SOPORTADO | 29 |
| NO APLICA | 42 |
| NO EJECUTADO | 434 |

**65 ejecuciones no equivalen a 584 pruebas ejecutadas.** Una casilla puede estar cubierta por varios motores, y un programa pequeño puede cubrir varias casillas. Las clasificaciones se vinculan a las entradas concretas, no a todos los tamaños ni a toda una característica. Cuatro casillas de cliente HTTP/TLS/importación de std se vinculan a matrices locales con hash de binario coincidente.

- Catálogo: `tests/torture/catalogo.py`, secciones 0–36.
- Casos y oráculos: `tests/torture/casos.py`.
- Runner: `tests/torture/ejecutar.py`.
- [Informe por sección](resultados-cabeceras-auditoria/torture/reporte.md).
- [Matriz completa CSV](resultados-cabeceras-auditoria/torture/matriz.csv) y [JSON](resultados-cabeceras-auditoria/torture/matriz.json).
- [Ejecuciones y métricas](resultados-cabeceras-auditoria/torture/ejecuciones.json).

Las ejecuciones están limitadas por subproceso a CPU 30 s, RAM virtual 768 MiB, archivos 32 MiB y timeout 35 s. Los tiempos observados incluyen startup y frontend del CLI debug cuando corresponde; no son benchmarks de release. Pico RAM de GNU time y tamaño del ejecutable se guardan donde están disponibles. No se ejecutaron cargas de 1 GB/OOM/una hora ni se certificó recuperación de OOM.

FFI arbitraria y ABI público de bajo nivel no se reintroducen para satisfacer casillas fuera del alcance acordado. Ausencia de `free` público vuelve no aplicables sus pruebas de uso directo, pero **no prueba ausencia de errores internos de memoria**.

## Fallos reales detectados y corregidos

| Capa / gravedad de trabajo | Hallazgo | Corrección |
|---|---|---|
| STD / P2 | Helper de cabeceras asignaba el resultado Void de `agregar`. | Mutación de lista mediante método, sin asignación de Void. |
| IR / P1 | Variable local con nombre de función global se resolvía como cierre; VM fallaba y nativos podían producir salida equivocada. | Resolución de bindings léxicos de valor antes de referencia/llamada de función; regresión en los cinco motores. |
| Runtime nativo / P1 | Cabecera truncada sin cierre del bloque podía aceptarse como respuesta vacía. | Se exige terminación del bloque final antes de producir éxito. |
| Runtime nativo / P2 | Límite público de campos aplicado al bloque provisional, a diferencia de VM. | Se aplica al bloque final; caso 100 con 65 campos se conserva como regresión. |
| CLI test / P1 | Test omitía inicialización global. | Entrada de prueba compuesta en IR, VM nueva por test, sin llamada automática a main. |
| CLI fix / P1 | Heurística podía corromper un literal URL. | Validación previa y preservación de tokens; rechazo seguro sin escritura. |
| CLI recorrido / P1 | Recursión mediante enlaces y errores de lectura ocultos. | Rechazo de symlinks, límites y errores explícitos. |
| Proyecto / P2 | Nombre con comillas invalidaba manifest TOML. | Escape mediante serialización TOML. |
| Paquetes / P1 | Extracción/copia sin política suficiente y errores ocultos. | Staging, límites, rechazo de enlaces/traversal/especiales, fallos propagados y metadatos parseados/serializados. |

También hubo un error del fixture de la matriz pequeña: se usaron palabras no admitidas como sintaxis de constante/operador booleano. Se corrigió el caso al lenguaje real; no se cambió el compilador para aceptar la prueba incorrecta. Los primeros fallos y logs intermedios no se presentan como resultados finales.

## Pendientes: el encargo amplio sigue abierto

- **434 casillas NO EJECUTADO**, con razón por punto. Quedan fuzzing específico adicional, algoritmos/cargas extensas, benchmarks diferenciales con otros lenguajes, concurrencia exhaustiva, bootstrap y validaciones de seguridad de más profundidad.
- Paquetes: productor `pack` aún depende del tar externo; Git remoto sin timeout/staging transaccional/cancelación; sin resolución transitiva completa ni autenticidad criptográfica del lock. Metadatos sin transacción multiarchivo. Ver la auditoría para límites de TOCTOU y rollback.
- No hay garantía absoluta de cancelación DNS/plazo, cota global de RAM, protección SSRF ni ausencia de fugas.
- TCP de conexiones opacas y servidores deben implementarse en **incrementos separados**, después de cerrar los pendientes de base elegidos. No están implementados por esta revisión.
- Clases/interfaces y GUI siguen diferidos; no se eliminan del alcance del lenguaje.
- Windows/macOS, CI remoto y servicios de Internet reales no ejecutados en este entorno.

## Evidencia y versionado

Los [resultados persistidos](resultados-cabeceras-auditoria/README.md) incluyen stdout/stderr/códigos de salida, logs, fuentes de casos, entorno e identificación del CLI. No contienen compilados, claves ni certificados efímeros.

Se crea una revisión **nueva** `3.100.0-dev.0005-cabeceras-auditoria`, con ZIP de fuentes y manifiesto SHA-256, sin sustituir las revisiones 0001–0004. Drive es almacenamiento de snapshots, no Git ni CI. El estado de publicación y enlaces se registran en [gestión de revisiones](gestion-versiones-drive.md).
