# Avance HTTP: cliente nativo compartido

> Informe de la revisión `3.100.0-dev.0001`. HTTPS positivo y confianza explícita se incorporan después: `reporte-confianza-https.md`. Se conservan aquí las cifras y pendientes de esta etapa.

Continuación de `reporte-http-parcial.md`. No publicación; VERSION 3.100.0 sin cambio. Las evidencias y las carencias de la ronda anterior se conservan, no se modifican retrospectivamente sus resultados.

## Implementado

- Cliente HTTP de texto en C, Cranelift y LLVM mediante **libcurl >= 7.85.0**, compartiendo un solo helper C. No se invoca el ejecutable externo curl.
- Descubrimiento de dependencia opcional con pkg-config, parsing de flags con shlex e invocación directa de la toolchain. Solo los programas con HTTP retenido necesitan libcurl.
- E094 queda como diagnóstico de dependencia ausente o HTTP cross sin configurar, no como una prohibición universal de HTTP nativo. Ocurre antes de generar archivos cuando no se puede resolver la dependencia.
- Contrato de resultados, estados, límite de cuerpo durante lectura, gzip, UTF-8 estricto, ausencia de redirecciones/proxies implícitos y verificación TLS documentado en `contrato-http-nativo.md`.
- Rechazo de NUL en respuestas en VM y runtime nativo, evitando truncamiento silencioso en texto C.
- Poda conservadora de funciones importadas no alcanzables para no arrastrar TCP/servidor sin uso en un programa HTTP. Se preservan ancestros y referencias; llamada indirecta o builtin no clasificado cancela la poda. No se elimina código dinámico a ciegas.
- Se detectó adicionalmente que una función propia llamada `__http_get` era sustituida por el intrínseco en VM/JIT/Cranelift/LLVM mientras C la respetaba. Se corrige para los cuatro nombres HTTP y se añade regresión en cinco modos sin libcurl disponible.
- El enlace fallido HTTP en LLVM ya no se presenta como éxito solo porque quedó un `.ll` intermedio.

## Pruebas focalizadas

- Matriz local de **15 casos × cinco modos = 75 comprobaciones HTTP**: GET Unicode/vacío, POST por wrapper e intrínseco, truncamiento, UTF-8 inválido, NUL, gzip válido/excesivo/inválido, redirección con Location, chunked, estados 404/503 y límite+1 sin comprimir.
- **12 rechazos esperados** por falta simulada de pkg-config/libcurl: cuatro formas de llamada por tres backends, sin generar archivos.
- **10 ejecuciones sin dependencia HTTP**: función propia y módulo importado sin uso, en cinco modos.
- Un harness C del runtime compartido comprueba UTF-8 estricto (overlong, surrogate, truncamiento, fuera de rango y NUL), límite exacto/más uno, plazos de 80 ms antes/durante lectura y fallback explícito si un host Rust omite la opción de link libcurl.
- **10 tests unitarios HTTP VM**; **seis tests unitarios CLI** para alcanzabilidad y descubrimiento, incluidos conservación de callbacks y rechazo cross sin consultar bibliotecas del host.
- Rechazo de un certificado TLS local autofirmado/no confiable en los cinco modos. Es una prueba negativa, **no HTTPS positivo con una CA confiable**.

Los sockets son locales; certificados y claves son efímeros y no se guardan. No se usan sitios externos para probar el cliente. En un entorno sin dependencias, los tests nativos anuncian NO EJECUTADO; `LUMEN_REQUIRE_HTTP_NATIVE=1` los vuelve obligatorios. El CI Linux instala las dependencias y activa ese requisito. La configuración CI se actualizó; no se afirma haber ejecutado GitHub Actions.

## Regresión general

Validación nueva finalizada; logs y metadatos en `resultados-http-nativo/`:

| Comprobación | Resultado |
|---|---|
| Workspace completo | **1243 PASS, 0 FAIL, 0 ignorados** |
| HTTP local: 15 casos × cinco modos | **75 PASS**, sin modos omitidos |
| TLS local no confiable × cinco modos | **5 PASS** (rechazos correctos) |
| Matriz de regresión base × cinco modos | **50 PASS, 0 FAIL, 0 NO EJECUTADO** |
| Clippy workspace / CLI-VM legacy, con `-D warnings` | **PASS** |
| Legacy seleccionado | **17 PASS**, no todo legacy |
| Formato / separación estática | **PASS** |
| Tests de empaquetado | **4 PASS** |

Los 75 casos HTTP, 12 rechazos por dependencia ausente y 10 ejecuciones sin dependencia están agrupados en tres tests CLI incluidos en el total de 1243; no se suman como nuevos tests Rust independientes. Los cinco casos TLS se ejecutan en un runner separado. La matriz base de 50 no se presenta como otros 50 éxitos HTTP.

CLI estándar/debug/Linux x86_64 de las matrices: SHA-256 `02c0cf86601fa585987ca473c9ddb04aca114558f12e66cdcf760344d523a6a9`. Entorno local: Rust 1.100.0, GCC 14, Clang 19, libcurl 8.14.1. Los avisos Cargo de dependencias de manifiesto sin uso se conservan en los logs; no fueron errores Clippy. No se reutilizaron las cifras de la ronda anterior.

## Límites y siguientes cierres

- API de estado/cabeceras y configuración pública de timeout/límite aún pendientes.
- HTTPS positivo con CA local, políticas de credenciales y cancelación pendientes.
- No se certifican Windows/macOS, cross HTTP, TCP opaco, servidor HTTP, concurrencia general ni todas las combinaciones con reflexión/imports.
- El modo JIT no instrumenta la cobertura de compilación efectiva frente al fallback.
- Sin pruebas de carga, rendimiento ni una hora de estrés.
- Suite externa de 37 secciones/84 aserciones: **NO EJECUTADA**.
- Sin paquete nuevo de entrega, cambio de versión, publicación ni subida a Drive.
