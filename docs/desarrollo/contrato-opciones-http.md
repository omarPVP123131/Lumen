# Opciones explícitas de HTTP

Extensión acotada del [contrato HTTP](contrato-http-nativo.md) y del [contrato HTTPS](contrato-confianza-https.md). No incorpora servidores, sockets públicos, cabeceras ni una respuesta estructurada. VERSION sigue en 3.100.0; las revisiones de Drive son snapshots de desarrollo, no releases.

## API pública

```text
importar red;

// Constructor con valores predeterminados: 10000 ms, 1048576 bytes.
sea opciones = red_opciones_http(2000, 65536);
imprimir(red_http_obtener_con_opciones("https://example.com/", opciones));
imprimir(red_http_enviar_con_opciones("https://example.com/", "hola", opciones));
```

El ejemplo muestra la API; las pruebas funcionales usan servidores locales, no ese dominio.

- `OpcionesHTTP` tiene campos `plazo_ms: entero` y `limite_bytes: entero`.
- `opciones_http(plazo_ms = 10000, limite_bytes = 1048576)` y `http_options(timeout_ms = 10000, response_limit_bytes = 1048576)` construyen el mismo valor. El constructor no realiza E/S ni valida los rangos; se validan al solicitar HTTP, incluidos campos modificados después de construirlo.
- `http_obtener_con_opciones(url, opciones)` / `http_get_with_options(url, options)`.
- `http_enviar_con_opciones(url, cuerpo, opciones)` / `http_post_with_options(url, body, options)`.
- Todas las operaciones devuelven `resultado<texto,texto>`: `exito(cuerpo)` o `error(descripción)`. Con `importar red`, el compilador aplica el prefijo `red_` a las funciones importadas.
- `http_obtener` y `http_enviar` conservan las firmas y valores predeterminados anteriores. No cambia su contrato por construir otras opciones.

## Validación y límites

| Campo | Rango inclusivo | Significado |
|---|---|---|
| `plazo_ms` | 1–300000 | Plazo total solicitado al cliente, en milisegundos. |
| `limite_bytes` | 0–16777216 | Máximo de bytes del cuerpo descomprimido; no caracteres ni bytes comprimidos. |

Los intrínsecos internos configurados exigen enteros reales: no convierten booleanos, decimales ni textos. Aridad/tipos URL-cuerpo incorrectos producen `HTTP_ARGUMENTOS`; opciones inválidas, `HTTP_OPCIONES`, sin realizar una petición. El API público es tipado: los errores de tipos pueden rechazarse antes por el compilador.

- Límite cero admite únicamente una respuesta vacía. El valor exacto se admite; un byte adicional produce `HTTP_LIMITE`. No existe un valor «ilimitado».
- Se mide el cuerpo obtenido después de descomprimir gzip, incluso sin Content-Length. No se entrega un texto truncado como éxito.
- Un plazo vencido no devuelve éxito vacío: puede producir `HTTP_TRANSPORTE` o `HTTP_LECTURA` según la fase/backend. No se promete igualdad literal de los detalles del error.
- El plazo no es una garantía de tiempo real. La resolución DNS del sistema puede excederlo; también existen preparación TLS/CA, planificación y costes del proceso fuera de la transferencia. No hay cancelación pública, defensa SSRF ni presupuesto global entre varias peticiones.
- El límite no es un máximo de memoria total del proceso ni incluye cabeceras, buffers del transporte o el cuerpo enviado. La biblioteca puede recibir un bloque adicional para detectar exceso.

## Motores, confianza y dependencias

VM y modo JIT usan el cliente ureq/rustls. C, Cranelift (`--aot rust`) y LLVM usan el mismo runtime libcurl, ahora con opciones por petición. Los cinco modos de CLI se prueban sin afirmar que cada instrucción se ejecutó en código JIT: no se instrumentó fallback.

Persisten las reglas anteriores: solo HTTP/HTTPS, sin proxy ambiental ni redirecciones automáticas, éxito solo 2xx, cuerpo UTF-8 válido sin NUL, CA explícita mediante `LUMEN_HTTP_CA_FILE` sin desactivar verificación de cadena/nombre. La dependencia nativa sigue siendo opcional por programa; sin libcurl de desarrollo >= 7.85 o cross HTTP sin configurar se rechaza con E094, antes de generar archivos. Una función propia del mismo nombre no es el intrínseco ni debe imponer libcurl.

## Reproducción

```sh
cargo test --workspace -j1
python3 tests/red/verificar_opciones_http.py --lumen /ruta/al/lumen --out /ruta/temporal/opciones
```

Para exigir dependencias nativas durante los tests Rust: `LUMEN_REQUIRE_HTTP_NATIVE=1`. El runner Python considera un fallo de compilación como FAIL, no como una prueba omitida. Los resultados y el entorno realmente ejecutados constan en el [informe](reporte-opciones-http.md).

La continuación [respuesta HTTP tipada](contrato-respuesta-http.md) incorpora estado/cuerpo. Pendientes separados: cabeceras, cancelación, TCP opaco y servidores, Windows/macOS reales, CI remoto y suite externa de 37 secciones. Esta extensión no los declara resueltos.
