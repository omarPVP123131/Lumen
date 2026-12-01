# Auditoría de herramientas, proyectos y paquetes

> Continuación 0006: el productor `pack`, el staging Git, el rollback de instalación y SemVer se sustituyen por el [contrato de paquetes transaccionales](contrato-paquetes-transaccionales.md). Las tablas de abajo conservan los hallazgos y resultados históricos de 0005. El lock nuevo usa SHA-256 del payload, sin afirmar autenticidad ni resolución transitiva.


## Alcance de esta pasada

Se revisaron rutas activas de `fmt`, `fix`, `lint`, `test`, creación/carga de proyectos e instalación/descompresión de paquetes. Las correcciones se hacen antes de abrir TCP/servidores, clases/interfaces o GUI. **Esto no declara terminado todo el gestor de paquetes ni toda la Torture Suite.**

## Fallos corregidos

| Hallazgo | Corrección | Evidencia específica |
|---|---|---|
| `fix` trataba `//` de una URL como comentario y podía alterar una cadena. | No toca fuentes ya válidas. Un candidato inválido se rechaza sin escribir; para escribir debe parsear y conservar todos los tokens salvo puntos y coma. | `tests/herramientas/verificar_auditoria.py`: fuente válida byte a byte, URL con fallo sintáctico y rechazo sin escritura. |
| `lumen test` saltaba la inicialización global al renombrar una función de prueba como entry. | Compone una entrada nueva en IR con inicialización del módulo y llamada al test; regenera offsets. Cada prueba usa una VM nueva. No ejecuta automáticamente `main`. | Globales, aislamiento entre pruebas, `main` que fallaría, retorno falso, error de sintaxis y test correcto. |
| El recorrido de proyectos seguía enlaces y podía recursar sobre un ciclo; ocultaba errores de lectura. | Rechaza enlaces en el recorrido, propaga errores y limita profundidad a 128 y entradas a 100 000. Ignora ocultos, `target` y `node_modules`. | Caso de ciclo symlink con `fmt`; mecanismo compartido por recorridos de proyecto. |
| El nombre del proyecto se interpolaba sin escape TOML. | Serialización TOML del nombre, no concatenación de comillas manual. | Crear proyecto con comillas, empaquetarlo y extraerlo. |
| Extracción externa sin política explícita de entradas. | Extracción interna acotada a staging privado, validación y publicación posterior. | Tests Rust de entradas maliciosas, duplicados, CRC/truncación, límites de cantidad y rollback. |
| Copia local seguía enlaces, mezclaba destinos y ocultaba errores. | Copia acotada a staging; rechaza enlaces/especiales/destinos existentes y destino dentro del origen; propaga fallos hasta exit no cero del CLI. | Copia real, repetición sin sobrescribir, ciclo symlink y rollback. |
| Instalación desconocida/errores de Git podían salir con código de éxito. | Resultados propagados al CLI y `lumen-pkg`; Git recibe `--` antes de URL/destino. | Paquete desconocido debe fallar. Git remoto no se ejecutó en esta pasada. |
| Manifest/lock se editaban concatenando TOML sin escape y lock no actualizaba versiones existentes. | Se parsea/serializa TOML, se actualiza la entrada y se propagan fallos de escritura. | Nombre/ruta con comillas y barras, actualización de versión sin duplicado. |
| Checksum recursivo podía seguir enlaces y acumular datos sin límite. | Recorrido rechaza enlaces/especiales; profundidad 128, hasta 4096 nodos y contenido acotado. | Usa el mismo rechazo de tipos de archivo; pendiente ampliar pruebas específicas de repositorios Git. |

Además, las pruebas HTTP expusieron una colisión de resolución: un identificador local con el mismo nombre que una función global se convertía en referencia de función. El IR ahora sigue bindings léxicos de valores, incluidos parámetros y bloques, antes de resolver una referencia/llamada de función. Regresión: `fuzz/estabilizacion/sombreado_funcion.nv`, matriz base y caso de consulta de cabeceras.

## Contrato de extracción de paquetes

- Archivo comprimido hasta 64 MiB, presupuesto de flujo descomprimido tar de 72 MiB, payload total hasta 64 MiB y 4096 entradas.
- Archivos regulares y directorios solamente. Rechaza enlaces simbólicos/duros, dispositivos, FIFOs, registros de extensión PAX/GNU, archivos duplicados y rutas absolutas/con `..`/barra inversa/dos puntos/NUL/no UTF-8.
- Límite de nombre 4096 bytes; el filesystem puede imponer límites más estrictos.
- Destino inexistente; no mezcla ni sobrescribe instalaciones. Staging temporal al lado del destino, limpieza ante fallo antes de publicación.
- Valida errores de gzip/CRC al consumir el flujo, incluso después del fin del tar.
- Los registros de extensión se rechazan usando iteración raw, antes de interpretar payloads de nombres extendidos. Es un subconjunto deliberado de tar, no compatibilidad universal con cualquier archivo tar.gz.
- Copia local: límite de 64 MiB/4096 entradas/profundidad 128; archivos y carpetas reales. No importa modos, propietarios ni enlaces.

Estas comprobaciones **no son un sandbox resistente a cambios concurrentes adversarios del filesystem**. No se promete ausencia de TOCTOU, reemplazo de ancestros, ni publicación exclusiva atómica frente a otro proceso hostil. Usar directorios de proyecto/caché controlados por el usuario. Tampoco se promete rollback de toda una instalación multi-destino si falla después de copiar un destino o después de editar uno de los metadatos.

## Estado y pendientes concretos

| Área | Estado de cierre |
|---|---|
| `fmt` | Formato/idempotencia/preservación de literal y rechazo de fuente inválida comprobados. No se afirma preservación semántica de cualquier AST ni transacción de un directorio entero. |
| `fix` | Guardas conservadoras; puede rechazar reparaciones posibles. Inserta puntos y coma, no corrige arbitrariamente la semántica. |
| `lint` | Se comprobó fallo por archivo ausente/sintaxis inválida; advertencias no son análisis exhaustivo de seguridad ni error por defecto. |
| `test` | Inicialización y aislamiento corregidos; no añade timeout interno ni paralelismo. La salida de asserts sigue el mecanismo existente. |
| Proyectos | Creación/carga/default y escape TOML comprobados. No se certifican todas las plantillas ni transacción de creación ante disco lleno. |
| `pack` | Round-trip de un proyecto pequeño comprobado; continúa dependiendo de `tar` del sistema. Falta sustituirlo por productor portátil acotado, excluir artefactos/enlaces de forma simétrica y comprobar salida dentro del origen. |
| Instalación local / unpack | Endurecimiento y pruebas específicas realizados con las limitaciones anteriores. |
| Git remoto | No probado; falta staging de clone, timeout/progreso/cancelación, rollback y validación de repositorios reales. No ejecutar repositorios no confiables como si fueran paquetes auditados. |
| Integridad / resolución | FNV64 solo indica cambios locales, **no integridad criptográfica ni autenticidad**. Sin firmas, lock verificado contra descargas ni resolvedor transitivo completo. SemVer actual requiere revisión de prereleases/restricciones compuestas. |
| Metadatos | TOML se reserializa y puede perder comentarios; no hay transacción de varios archivos ni sustitución atómica garantizada. |
| Plataformas | Linux local; Windows/macOS y CI remoto no ejecutados aquí. |

## Reproducción

```sh
cargo test -p lumen-pkg
python3 tests/herramientas/verificar_auditoria.py --lumen /ruta/lumen --out /tmp/herramientas
```

El runner usa un HOME temporal y no modifica los proyectos/cachés reales del usuario. No hace clones remotos. Los compilados, paquetes de prueba y certificados efímeros se mantienen fuera del repositorio.
