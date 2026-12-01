# Respuesta HTTP tipada: estado y cuerpo

> Nota de continuación: este documento conserva el alcance del incremento de estado/cuerpo. La implementación VM actual pasa de ureq a reqwest y añade una API distinta, `RespuestaHTTPCompleta`; ver [contrato vigente de cabeceras](contrato-cabeceras-http.md). Las cifras de su informe son históricas de 0004.


Extensión acotada de [HTTP de texto](contrato-http-nativo.md), [opciones por petición](contrato-opciones-http.md) y [confianza HTTPS](contrato-confianza-https.md). No incorpora cabeceras, un servidor ni conexiones TCP públicas. VERSION permanece en 3.100.0; la revisión de desarrollo no es una release.

## API pública

`RespuestaHTTP` es una estructura ordinaria de alto nivel:

```text
estructura RespuestaHTTP {
    estado: entero,
    cuerpo: texto
}
```

Operaciones que devuelven `resultado<RespuestaHTTP,texto>`:

- `http_obtener_respuesta(url, opciones)` / `http_get_response(url, options)`.
- `http_enviar_respuesta(url, cuerpo, opciones)` / `http_post_response(url, body, options)`.

Las opciones son `OpcionesHTTP`, las mismas de la revisión anterior, y son obligatorias en estas firmas. Para usar los valores predeterminados: `opciones_http()` / `http_options()`. Las funciones importadas desde `red` reciben el prefijo `red_`; el nombre del tipo importado es `red_RespuestaHTTP`. Los campos son siempre `estado` y `cuerpo`, sin duplicar el dato con nombres alternativos.

Ejemplo (ilustra la API; no es el destino de las pruebas):

```text
importar red;
sea solicitud = red_http_obtener_respuesta("https://example.com/", red_opciones_http(2000, 65536));
si sea exito(respuesta) = solicitud {
    imprimir(respuesta.estado);
    imprimir(respuesta.cuerpo);
}
si sea error(descripcion) = solicitud {
    imprimir(descripcion);
}
```

## Dos contratos explícitos, sin romper el anterior

| Operación | Respuesta completa con estado 404/500 |
|---|---|
| `http_obtener`, `http_enviar` y variantes `*_con_opciones`/`*_with_options` anteriores | `error(HTTP_ESTADO: código)`, como antes. No prometen conservar el cuerpo del error. |
| Nuevas operaciones `*_respuesta`/`*_response` | `exito(RespuestaHTTP)` con estado y cuerpo, si se obtienen completamente y cumplen las reglas de texto/límite. |

En el segundo contrato, `exito` significa **respuesta HTTP recibida y decodificada correctamente**, no éxito de negocio ni código 2xx. La aplicación decide si acepta `200 <= estado < 300` u otro estado.

- Se exponen estados finales **200–599**. Las respuestas provisionales 1xx no son respuestas de aplicación; un intercambio incompleto no fabrica un éxito.
- Una respuesta 3xx se devuelve con su estado/cuerpo sin seguir `Location`. No se añade una nueva política de redirecciones.
- 204 y 304 son válidos con cuerpo vacío, incluido límite cero.
- No se conserva una respuesta parcial como éxito: truncamiento, timeout, descompresión fallida, cuerpo demasiado grande o texto inválido siguen siendo errores. Un 404 con cuerpo inválido produce error de lectura/texto/límite, no una `RespuestaHTTP` incompleta.
- El cuerpo es texto UTF-8 válido **sin NUL**, no bytes arbitrarios. No se ofrecen cabeceras, motivo textual, URL final ni una vista del cuerpo antes de validarlo.

## Presupuestos y confianza

Sin cambios en las opciones: plazo entero 1–300000 ms, límite entero 0–16777216 bytes descomprimidos. Predeterminados: 10000 ms y 1048576 bytes. El límite se aplica también a cuerpos 3xx/4xx/5xx, gzip y chunked; es un límite del cuerpo, no del consumo total de memoria. El plazo puede ser excedido por la resolución DNS del sistema y costes ajenos a la transferencia: no es tiempo real ni cancelación absoluta.

Persisten solo HTTP/HTTPS, ausencia de proxy ambiental/redirecciones automáticas, TLS con verificación de cadena y nombre, y `LUMEN_HTTP_CA_FILE` sin fallback silencioso frente a un archivo inválido. No se implementa TLS propio ni un modo inseguro.

Los errores conservan prefijos `HTTP_ARGUMENTOS`, `HTTP_OPCIONES`, `HTTP_URL`, `HTTP_CONFIGURACION`, `HTTP_ESTADO` para estados fuera del contrato, `HTTP_TRANSPORTE`, `HTTP_LECTURA`, `HTTP_LIMITE`, `HTTP_TEXTO`. Los detalles de transporte/lectura dependen de fase y backend; no son una enumeración estructurada de errores pública.

## Implementación y compatibilidad

VM/JIT usan ureq/rustls. C, Cranelift (`--aot rust`) y LLVM comparten el runtime libcurl; no se cambió el layout de `Val` ni se expusieron punteros. El runtime devuelve internamente un resultado con tupla `(estado,cuerpo)` y la biblioteca estándar lo transforma en la estructura pública, propagando los errores con `intentar`.

Los nuevos intrínsecos están incluidos en resolución, análisis de tipos, alcance estático y detección de dependencia. Una función propia homónima tiene prioridad. HTTP nativo sigue requiriendo pkg-config y libcurl de desarrollo >=7.85; ausencia o cross HTTP sin configurar: E094 antes de generar archivos. Los programas sin HTTP alcanzable no adquieren esa dependencia por importar `red`.

La matriz nueva detectó y motivó una corrección de JIT Tier-1: después de `intentar error(...)`, el cuerpo nativo debe terminar porque el handler ya retornó del frame VM. Se distingue ese retorno de un fallo de ejecución y no se ejecuta un segundo `Ret`. Una regresión local exige código compilado en las funciones comprobadas; esto no equivale a instrumentar todos los posibles fallbacks JIT.

## Verificación y pendientes

Runner: `tests/red/verificar_respuesta_http.py`, con HTTP y HTTPS locales, CA/certificado efímeros, pruebas de cuerpo/estado y controles de no redirección. Requiere Python estándar, openssl y los compiladores/dependencias para los cinco modos. Un build fallido cuenta como FAIL, no como una certificación omitida.

El [informe de cierre](reporte-respuesta-http.md) distingue lo ejecutado de lo pendiente. No se declaran resueltos cabeceras, cancelación, TCP opaco/servidores, validación Windows/macOS, CI remoto ni la suite externa completa.
