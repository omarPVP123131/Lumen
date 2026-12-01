# Respuesta HTTP tipada — cierre de desarrollo 0004

## Alcance del incremento

Se añadió `RespuestaHTTP { estado: entero, cuerpo: texto }` y GET/POST `*_respuesta`/`*_response` con las opciones existentes. Las nuevas funciones devuelven `resultado<RespuestaHTTP,texto>` para estados 200–599. Un 404/500 con cuerpo válido es una respuesta recibida, no un fallo de transporte. Las operaciones de texto anteriores conservan su rechazo de no-2xx mediante `HTTP_ESTADO`.

No se añadieron cabeceras, TCP ni servidores. El [contrato](contrato-respuesta-http.md) documenta la distinción entre recibir una respuesta y aceptar su estado como éxito de aplicación.

VM/JIT y el runtime compartido C/Cranelift/LLVM conservan UTF-8 estricto sin NUL, no redirecciones/proxy ambiental, límites de cuerpo descomprimido, plazo por petición y validación TLS/CA explícita. En las nuevas operaciones, esas reglas también se aplican a cuerpos de error HTTP.

## Hallazgo y corrección de JIT

La primera matriz detectó un fallo real al entrar en una función caliente: `intentar error(...)` retornaba del frame VM pero el cuerpo JIT Tier-1 seguía ejecutando la instrucción siguiente. La conversión de la tupla HTTP a estructura fallaba entonces con `TupleAccess requires a tuple value`.

Se corrigió el protocolo del helper y del cuerpo nativo para terminar ese cuerpo cuando el handler ya propagó el error. No se ejecuta un segundo `Ret`, no se usa una excepción de ejecución para un `resultado` y no se oculta el problema desactivando JIT.

La regresión unitaria fuerza el umbral JIT a una llamada, alterna éxito/error 25 veces a través de dos envolturas y comprueba que ambas tengan código compilado. Compara también con el intérprete. Esa instrumentación es específica del test; no certifica ausencia de fallback para todo programa.

Otro fallo inicial era del fixture: emitía `Transfer-Encoding: chunked` sobre la versión HTTP/1.0 predeterminada de Python. Se corrigió el servidor de pruebas a HTTP/1.1 y se repitió la matriz, sin relajar el límite ni el oráculo.

## Validación

Ejecución completa local Linux x86_64; CLI estándar debug y `LUMEN_REQUIRE_HTTP_NATIVE=1`:

| Grupo | Resultado |
|---|---|
| Workspace | **1247 PASS**, 0 FAIL, 0 ignorados; incluye las dos nuevas regresiones unitarias HTTP/JIT. |
| Respuesta HTTP tipada | **165 PASS**, 0 FAIL, 0 NO EJECUTADO. |
| Opciones HTTP anteriores | **130 PASS**, sin fallos ni omitidos. |
| Confianza HTTPS anterior | **55 PASS**, sin fallos ni omitidos. |
| TLS negativo local | **5 PASS**, todos rechazos correctos. |
| Regresión de base | **50 PASS**, sin fallos ni omitidos. |
| Clippy estándar/legacy, formato, separación | **PASS**, exit 0; se conservan avisos de manifiesto Cargo. |
| Legacy seleccionado | **17 PASS**; no es la ejecución de todo legacy. |
| Empaquetado | **4 PASS**; no nueva entrega binaria release. |

CLI SHA-256: `5d1c75c213a717040b6ca8d4046c3b58b504f406304441a9577fbb8218c8384d`. Versiones del host en `resultados-respuesta-http/entorno.json`.


La matriz específica final pasó **165 comprobaciones**, 33 casos por cinco modos, sin omisiones. Incluye:

- 200, 204, 304, 404, 500, 503 y 302 sin seguir el destino `Location` (contador de peticiones redirigidas debe ser cero).
- Cuerpo no-2xx conservado, POST 201 en español/inglés y HTTPS GET 404/POST 201 con CA local efímera.
- Límite cero para respuestas vacías; límites exactos/excedidos sobre UTF-8, gzip y chunked, también con estado 4xx/5xx.
- Límite configurable superior a 1 MiB admitido y el predeterminado de 1 MiB rechazando el mismo cuerpo.
- Truncamiento, UTF-8 inválido, NUL, timeout de cabeceras y timeout de cuerpo 404: errores, nunca éxito parcial.
- Opciones inválidas, aridad incorrecta, tipos estrictos, los cuatro intrínsecos nuevos y compatibilidad de `HTTP_ESTADO` en APIs anteriores.

## Reproducción y trazabilidad

Runner: `tests/red/verificar_respuesta_http.py`, incorporado al workflow Linux junto con su artefacto JSON. Usa HTTP/HTTPS locales y certificados efímeros; no depende de sitios externos. Añadir el workflow no equivale a haberlo ejecutado remotamente.

Los tests CLI agrupados se ampliaron con E094 para intrínsecos/funciones nuevas y prioridad de una función propia homónima sin exigir libcurl. No se cuentan sus aserciones como tests Rust individuales adicionales.

Las evidencias finales se conservaron en `resultados-respuesta-http/`, con logs, matrices, identidad del CLI y hashes. Snapshot de este cierre: `3.100.0-dev.0004-respuesta-http`, fuentes y manifiesto SHA-256 en Drive `lumen`, sin sobrescribir revisiones previas. Los índices vivos se actualizan después del ZIP, sin modificarlo para insertar sus propios hashes/IDs.

## Límites honestos

VERSION permanece en **3.100.0**; no es release ni nueva entrega binaria. No ejecutados Windows/macOS, CI remoto ni suite externa completa de 37 secciones/84 aserciones. No se instrumentaron todos los fallbacks JIT.

Pendientes: cabeceras, cancelación, políticas ampliadas de destinos/credenciales, TCP opaco y servidor HTTP. DNS puede exceder el plazo; el límite del cuerpo no es un límite global de memoria. No se certifica toda combinación de TLS/PKI/libcurl ni independencia de runtime/libc/dependencias.
