# Cabeceras HTTP y cierre acotado del cliente

Este contrato amplía el de [respuesta HTTP](contrato-respuesta-http.md). VERSION sigue en **3.100.0**. Las revisiones anteriores describen su snapshot, no todos los cambios posteriores.

## Compatibilidad estricta y API aditiva

`RespuestaHTTP { estado: entero, cuerpo: texto }` y las operaciones anteriores mantienen su forma y firmas. No hay que añadir `cabeceras: []` a los literales existentes.

```text
estructura RespuestaHTTPCompleta {
    estado: entero,
    cuerpo: texto,
    cabeceras: lista<(texto, texto)>
}
```

Después de `importar red`, las funciones importadas tienen prefijo `red_`:

- `http_obtener_completo(url, opciones)` / `http_get_complete(url, options)`.
- `http_enviar_completo(url, cuerpo, opciones)` / `http_post_complete(url, body, options)`.
- Las cuatro devuelven `resultado<RespuestaHTTPCompleta, texto>`.
- `http_cabeceras(respuesta, nombre)` / `http_headers(response, name)` devuelven `lista<texto>` con **todos** los valores del nombre buscado, sin distinguir mayúsculas ASCII. Ausencia: lista vacía.

Los nuevos intrínsecos configurados son `__http_obtener_completo`, `__http_get_complete` (tres argumentos) y `__http_enviar_completo`, `__http_post_complete` (cuatro argumentos). Los intrínsecos son la frontera de implementación; se recomienda usar las funciones tipadas.

## Semántica de las cabeceras

- Solo se expone el bloque **final** de la respuesta, no los bloques provisionales 100/103 ni los trailers de chunked.
- Nombres canónicos en minúsculas, valores UTF-8, sin NUL ni controles ASCII salvo HTAB. Se quitan SP/HTAB exteriores, no los interiores.
- Se conserva cada ocurrencia repetida y su orden para un mismo nombre. **Nunca se unen valores con comas**: `Set-Cookie`, incluida una fecha con comas, conserva sus límites.
- El orden entre nombres distintos no es contractual: VM/JIT ordenan por nombre; los nativos conservan el orden recibido.
- Se rechazan nombres malformados, líneas sin dos puntos, espacios en el nombre y folding obsoleto. Los errores del parser de transporte pueden llegar como `HTTP_TRANSPORTE` o `HTTP_LECTURA`; los de la validación pública como `HTTP_CABECERAS`. Se exige rechazo, no identidad literal del mensaje entre bibliotecas.
- **Máximo 64 campos finales**, contando cada repetición. **Máximo 16 384 bytes normalizados**: suma UTF-8 de `nombre + valor_recortado + 4` por ocurrencia, equivalente a `nombre: valor\r\n`. No mide el bloque crudo ni la memoria total del proceso.
- Estos límites públicos son del bloque final. Un bloque provisional con 65 campos y un bloque final válido es admisible, sujeto a los límites internos del parser de transporte.
- C/Cranelift/LLVM añaden un límite crudo de 32 KiB por bloque. Reqwest/Hyper tiene sus propios límites internos; **no se promete el mismo límite crudo de 32 KiB para VM/JIT**. Entradas que excedan los límites del parser pueden rechazarse antes de aplicar el contrato público.
- La lista describe metadatos de la respuesta recibida. Tras descomprimir gzip, `Content-Encoding` y `Content-Length` siguen siendo los originales; no describen necesariamente el texto decodificado.

## Cliente admitido

| Área | Contrato |
|---|---|
| Métodos | GET y POST de texto UTF-8; POST `text/plain; charset=utf-8`. |
| Transporte | HTTP/1.1 y HTTPS, sin redirecciones ni proxy implícitos. |
| TLS | Verificación de cadena y nombre, mínimo TLS 1.2; CA explícita mediante `LUMEN_HTTP_CA_FILE`, sin fallback ante configuración inválida. |
| Estado | API de respuesta/completa: 200–599 es respuesta, no fallo de transporte. API antigua de solo cuerpo: estados ≥300 son error. |
| Cuerpo | Texto UTF-8 sin NUL, limitado después de descomprimir. Chunked admitido por la biblioteca de transporte. |
| Content-Encoding | Ausente, `identity` o un único `gzip`; otros valores, listas o campos repetidos se rechazan. No se ofrece Brotli/deflate como capacidad pública. |
| Opciones | Por defecto 10 000 ms y 1 MiB; enteros estrictos, plazo 1–300 000 ms, cuerpo 0–16 MiB. |
| Implementación | VM/JIT: reqwest bloqueante, rustls y flate2 manual para conservar metadatos. C/Cranelift/LLVM: runtime común libcurl ≥7.85. |
| Dependencia nativa | HTTP alcanzable sin libcurl o cross HTTP no configurado: E094 antes de emitir artefactos. |

El cambio de ureq a reqwest evita la aceptación silenciosa de líneas de cabecera inválidas. Las opciones estrictas del parser HTTP/1 están activadas explícitamente.

## Fuera del cierre y límites de seguridad

No hay streaming público, cuerpo binario, cabeceras de petición configurables, cookies persistentes, multipart, WebSocket, HTTP/2 contractual, autenticación avanzada ni política automática de redirecciones. TCP con identificadores opacos y servidores corresponden a incrementos separados; no se reintroducen sockets como enteros/punteros públicos.

El plazo es un presupuesto de la biblioteca, **no una garantía absoluta de cancelación**: resolución DNS del sistema, planificación y bibliotecas pueden introducir latencias adicionales. Tampoco se promete una cota global de RAM.

El cliente **no es una barrera SSRF**: una URL autorizada por el programa puede acceder a direcciones locales/privadas. La ausencia de proxy/redirección automática no sustituye una política de destinos ni aislamiento de red.

Las pruebas son locales y en Linux; no certifican servicios externos, Windows/macOS, resistencia a todos los mensajes HTTP adversarios ni ausencia de fallos de las dependencias.

## Verificación reproducible

```sh
python3 tests/red/verificar_cabeceras_http.py --lumen /ruta/lumen --out /tmp/cabeceras
python3 tests/red/verificar_respuesta_http.py --lumen /ruta/lumen --out /tmp/respuesta
python3 tests/red/verificar_opciones_http.py --lumen /ruta/lumen --out /tmp/opciones
python3 tests/red/verificar_confianza_tls.py --lumen /ruta/lumen --out /tmp/tls
```

La prueba de cabeceras incluye aliases GET/POST bilingües, literales antiguos, duplicados, Set-Cookie con fecha, valores vacíos/Unicode, límites exactos y excedidos, bloques provisionales, trailers, gzip y entradas malformadas/truncadas. Un build fallido es FAIL. Que la ejecución use `--jit` no demuestra por sí solo que cada función haya sido compilada por todos los niveles del JIT.
