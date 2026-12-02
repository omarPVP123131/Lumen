# 0011 — Cliente TCP opaco

**Estado: validado localmente; cierre técnico 0011.** VERSION sigue en **3.100.0**. Esta revisión es desarrollo local, no una release certificada.

## Contrato entregado

`stdlib/tcp.nv` ofrece conectar, enviar/recibir bytes y cerrar, con nombres naturales en español y sus alias en inglés. La conexión es un recurso compartido opaco `<ConexionTCP>`: no expone descriptores, punteros, FFI ni liberación manual. Las copias comparten identidad y estado de cierre; el cierre es idempotente. La memoria/finalización sigue siendo automática, sin prometer recolección inmediata.

- IPv4/IPv6 numéricas; puerto 1–65535. Sin DNS ni TLS.
- Deadline 1–300000 ms, predeterminado 10000 ms, incluida la espera del mutex.
- Bloques de hasta 65536 bytes, cada byte 0–255; envío parcial explícito.
- Recepción de 1–65536 bytes; lista vacía significa EOF, no timeout.
- `TCP_ARGUMENTOS`, `TCP_DIRECCION`, `TCP_CONEXION`, `TCP_PLAZO`, `TCP_IO`, `TCP_CERRADA`, `TCP_OCUPADA` y `TCP_RECURSOS` son errores explícitos.
- Linux validado localmente en VM, JIT y nativos C/Rust/LLVM. No se extiende esta evidencia a Windows o macOS.

El alcance previo está en `alcance-tcp-opaco-0011.md` y `alcance-cierre-tcp-0011.md`. El ajuste E096 rechaza NUL real en literales que no se pueden representar coherentemente entre backends; **no** es una solución general a texto binario dinámico. Los datos TCP binarios se transportan como listas de bytes.

## Transición sin romper HTTP

La API HTTP cliente, `RespuestaHTTP` y `RespuestaHTTPCompleta` se conservan. Las cuatro fachadas históricas de TCP/servidor se archivaron en `legacy/stdlib/red_prototipos.nv`; seis ejemplos se movieron sin alterar sus bytes a `legacy/examples/red_prototipos/`. `legacy/migracion.json` conserva procedencia y hashes.

Diez intrínsecos TCP/servidor históricos se rechazan con E097 en la superficie estándar, incluso como referencia, declaración o alias; existe también defensa VM. Sus implementaciones históricas siguen disponibles sólo con legacy: no cuentan como servidores nuevos ni como API TCP estándar. El verificador de separación impide reintroducirlos en stdlib/examples activos.

Se contrastó con el snapshot inmutable 0010: HTTP idéntico excepto la retirada del falso servidor, los seis ejemplos archivados idénticos, Cargo.lock sin cambios y hashes de 0001–0010 intactos. No se alteraron snapshots anteriores.

## Evidencia final de esta continuación

CLI congelado SHA-256:
`10b62d2bbdca8bde8b8c4e961572e8a5d1ba59decb3c0355dab2f0bfd8cc8f0c`.

Se usa el mismo ejecutable para todas las baterías CLI; los tests Rust se compilan aparte. La última adición posterior al congelado es una prueba `#[cfg(test)]` de contención VM, sin modificar el código ejecutable del producto.

| Batería | Resultado observado |
|---|---:|
| TCP funcional/frontera en cinco motores | 325 PASS, 0 FAIL |
| Retirada de prototipos, 16 casos × 5 motores | 80 PASS, 0 FAIL |
| Presión de recursos/GC, cinco motores | 5 PASS, 0 FAIL |
| TCP C con ASan/UBSan | 65 PASS, 0 FAIL |
| Presión TCP C con ASan/UBSan | 1 PASS, 0 FAIL |
| Base estable | 55 PASS |
| HTTPS/CA explícita | 55 PASS |
| Respuesta HTTP completa | 165 PASS |
| Opciones HTTP | 130 PASS |
| Cabeceras HTTP | 145 PASS |
| Herramientas CLI | 27 PASS |
| Paquetes CLI | 17 PASS |
| Fuzz/cargas acotadas | 233 PASS, 0 FAIL |
| Torture acotado | 300 ejecuciones PASS, 0 FAIL |
| C ASan/UBSan previo (numérico/compuestos/hilos/fuzz) | 63 PASS, 0 FAIL |
| Core TCP C, normal + ASan/UBSan | 1 unittest PASS |
| Oráculo/runner Python | 8 PASS |
| Empaquetado | 4 PASS |
| Workspace Rust | 1306 PASS, 0 FAIL, 0 ignorados; 53 grupos |
| Formato, Clippy y separación | Exit 0 |

Las 23 etapas de regresión terminaron con exit 0, sin timeout. Permanecen avisos Cargo de manifiestos/dependencias no utilizadas, preservados en los logs; no son errores de Clippy. La prueba VM de contención real también pasó en el workspace. HTTPS negativo con CA local pasó en cinco motores.

Catálogo: **584 casillas = 171 PASS, 0 FAIL, 39 NO SOPORTADO, 42 NO APLICA, 332 NO EJECUTADO**. Frente a 0010 sólo cambian once casillas: `15.001`, `15.003`, `15.005`, `15.006`, `15.007`, `15.018`, `15.019`, `16.003`, `22.005`, `24.013`, `30.007`. Ninguna celda servidor/accept/UDP/DNS se marca PASS. Las 45 cargas de fuzz ya forman parte de las 300 ejecuciones Torture; no sumar como cobertura independiente. Las casillas del catálogo tampoco equivalen al número de ejecuciones.

La evidencia final se conserva en `resultados-cierre-tcp-0011/`: JSON originales con su hash de CLI y rutas de ejecución, fuentes `.nv` exactas, logs, orquestación, entorno y manifiesto SHA-256. Se excluyen binarios, temporales nativos, cachés y certificados.

### Recursos vivos, GC y contención

El fixture Python independiente abre 100 conexiones simultáneas y verifica 200 ecos binarios, los 100 EOF del peer y los cierres/errores posteriores exactos. El programa conserva los recursos en estructuras/listas mientras asigna 51200 textos temporales; en nativos se fuerza GC con umbral 64 KiB. Salida exacta: `100`, `200`, `100`, `error(TCP_CERRADA)`.

Recolecciones observadas en esta corrida: C 52 del runtime; Rust 1584 del runtime y 1584 de cajas; LLVM 1771 del runtime y 1771 de cajas. Esos contadores no son benchmarks ni una garantía universal de ausencia de fugas. VM/JIT usan gestión Rust y no declaran contadores del GC C.

El harness del core C ejecuta contención real con pthread: el holder recibe sin datos hasta 1000 ms; el padre observa adquisición del mutex, comprueba `TCP_OCUPADA` al cerrar y deadline de 20 ms al intentar otra recepción (menos de 500 ms), y espera join/cierre/GC. Se ejecuta normal y con ASan/UBSan. Hay una prueba equivalente dirigida en VM. No se presenta esto como prueba exhaustiva de concurrencia/async.

### Diagnósticos preservados

La evidencia histórica en `resultados-tcp-opaco-0011/` conserva el CLI y resultados originales, incluidos fallos y correcciones; no se reatribuye al CLI final. En el cierre hubo dos fallos del harness de presión, preservados antes de corregirlos: lista vacía inferida como Numero (se tipó `lista<CajaTCP>`) y rechazo de trazas legítimas `[lw-gc]` (se aceptan ambos formatos estrictos de GC). No se redujeron conexiones, cargas, timeout, salida esperada ni verificación del peer.

## Límites y siguiente incremento

No hay servidor TCP nuevo, HTTP servidor mínimo, TLS TCP, framing, half-close, UDP ni DNS en esta revisión. Primero se abordará servidor TCP con recurso listener opaco y límites explícitos, luego HTTP mínimo en incremento separado. Los prototipos legacy no cumplen ese contrato.

ASan/UBSan se ejecuta sin detector de leaks y sin el límite virtual incompatible con ASan. Se usa `MALLOC_ARENA_MAX=2` en QA; no constituye una cota global de memoria. Swap de 2 GiB habilitado para compilación, no para afirmar una capacidad del lenguaje. OOM, 1 GB y pruebas de una hora requieren entorno dedicado. CI remoto no se ha ejecutado; clases/interfaces/GUI permanecen diferidas.

La regresión y la auditoría técnica están terminadas. El sellado y la comprobación de cargas se registran en el índice vivo después de producir el ZIP/manifiesto; este informe no contiene IDs ni hashes de un archivo futuro y no supone por sí solo una subida. No hay autorreferencias dentro del ZIP.
