# 0006 — Paquetes y herramientas: cierre acotado

**Revisión `3.100.0-dev.0006-paquetes-transaccionales`; VERSION 3.100.0, no release.** Es el primer bloque del encargo amplio: no acredita que la ampliación de la suite, TCP opaco y servidores estén terminados.

## Implementado

- `pack` produce gzip/ustar internamente, sin invocar tar ni shell. Bytes deterministas, límites explícitos, salida fuera del origen y sin sobrescritura. Excluye artefactos conocidos y rechaza symlinks/especiales del payload.
- Local, archivo `.lmp`/`.tgz`/`.tar.gz`, catálogo y Git preparan el payload temporal antes de publicar.
- Clone Git temporal con plazo, sin prompts/submódulos recursivos; registra commit resuelto y omite `.git` del payload. Prueba con repositorio local real, no con servicios externos.
- Coordinador de instalación: staging por destino, locks cooperativos, preparación de metadatos y rollback de errores ordinarios. Ante un fallo no confirma un destino con metadatos nuevos mientras deja otro a medias. Se prueba restauración incluso tras mover un backup.
- SemVer usa parser estricto, prereleases, caret 0.x, tilde, comodines e intersecciones. No aproxima requisitos inválidos. La versión completa sin operador mantiene coincidencia exacta.
- Lock formato 2: SHA-256 de una representación tipada y delimitada del payload. Git incluye commit. **Huella de contenido no equivale a autenticidad**, firma ni implementación de `--locked`.

El [contrato completo](contrato-paquetes-transaccionales.md) documenta límites y comportamiento, incluyendo los aspectos que no se garantizan.

## Verificación final

Linux x86_64; CLI estándar debug; Rust 1.100.0. Hash del CLI:

`9a10670a84a5c3478c97ff61f4b162b171285f99fda4c40dca5f0b3a13f98e86`

| Grupo | PASS | FAIL |
|---|---:|---:|
| Workspace estándar Rust | 1265 | 0 |
| Tests de lumen-pkg, incluidos en workspace | 21 | 0 |
| Contrato CLI de paquetes 0006 | 17 | 0 |
| Auditoría CLI anterior | 27 | 0 |
| Regresión base en cinco motores | 55 | 0 |
| Cabeceras HTTP en cinco motores | 145 | 0 |
| Respuesta HTTP anterior | 165 | 0 |
| Opciones HTTP | 130 | 0 |
| Confianza HTTPS | 55 | 0 |
| Casos concretos Torture | 65 | 0 |
| Tests Python de empaquetado estándar | 4 | 0 |

Workspace: cero ignorados. Formato, Clippy con `-D warnings` y separación estándar/legacy: exit 0. Se conservan los avisos de manifiesto Cargo en los logs, sin presentarlos como salida vacía. Todos los JSON específicos y la matriz Torture identifican el mismo binario comprobado.

Las 21 pruebas de lumen-pkg agrupan varias aserciones; no son 21 pruebas de redes remotas ni se suman dos veces al total del workspace. Incluyen límites, entradas maliciosas, bytes de round-trip, determinismo, hash sensible a nombre/contenido, SemVer, competencia de locks, rollback en cada paso, fallo real de I/O después de backup, clone local y timeout controlado de grupo Unix.

Las 17 comprobaciones del CLI prueban, entre otras cosas, que pack funciona con PATH vacío (sin tar), no incluye el paquete previo ni compilados, no se sobrescribe, rechaza salida dentro del origen y symlinks; manifest/lock inválidos no publican destinos; instalación confirma caché/proyecto y no altera metadatos al repetirla; Git fallido no publica nada; no quedan directorios de staging.

## Estado de la suite y del resto del encargo

La regresión repite los casos ya existentes, no añade artificialmente cobertura nueva a las casillas pendientes. El catálogo 0–36 mantiene **584 casillas: 79 PASS, 0 FAIL, 29 NO SOPORTADO, 42 NO APLICA y 434 NO EJECUTADO**. Las 65 ejecuciones concretas no equivalen a haber ejecutado toda la suite.

Después de este incremento siguen autorizados, en orden:

1. Bloque numérico: límites, overflow/underflow, conversiones y errores, con oráculos independientes y cinco motores.
2. Arrays/strings/scopes/referencias/errores.
3. Concurrencia y diferencias entre motores.
4. Fuzzing y cargas acotadas; OOM/1 GB/una hora solo en entorno dedicado.
5. TCP opaco: valor no falsificable por enteros, enviar/recibir bytes, EOF, plazos y cierre; sin punteros públicos.
6. Listeners/servidor TCP y después servidor HTTP mínimo con framing y límites propios.

No se abre la implementación de TCP/servidores como atajo para omitir fallos de los bloques previos. Clases/interfaces y GUI siguen diferidas, no eliminadas del alcance.

## Límites que permanecen explícitos

- Rollback de errores, **no** durabilidad transaccional frente a pérdida de energía, SIGKILL, corrupción de filesystem o cambios concurrentes hostiles de rutas. Sin journal de recuperación ni aislamiento de lectores no cooperantes.
- Si fallara también la restauración de un backup, se conserva para recuperación manual y se informa; no se promete recuperación automática infalible.
- Git: plazo de cliente, no tiempo real ni cuota estricta de espacio durante descarga. En Unix se termina el grupo; no se promete lo mismo para todos los descendientes Windows.
- Windows/macOS, servidores Git externos y autenticación real no ejecutados aquí.
- Sin solver transitivo, firmas, registry confiable, verificación automática en cada ejecución ni reinstalación reproducible desde lock. Los registros FNV antiguos no se convierten retroactivamente en SHA-256.
- La selección de archivos no detecta todo binario o secreto posible. El productor normaliza permisos y no es un archivador general de metadatos del filesystem.

## Evidencias y entrega

[Resultados persistidos](resultados-paquetes-0006/README.md), con logs, comandos, stdout/stderr/exit, hash del CLI, entorno y matriz. Los temporales de clone/paquetes/ejecutables/certificados quedan fuera del repositorio.

Snapshot nuevo en Drive, sin sobrescribir 0001–0005: carpeta `3.100.0-dev.0006-paquetes-transaccionales`. ZIP con fuentes y manifiesto externo SHA-256 por archivo. El índice vivo se actualiza después de sellar el snapshot para evitar autorreferencias; Drive no reemplaza Git ni CI.
