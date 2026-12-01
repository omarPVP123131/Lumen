# 0013 — HTTP servidor mínimo: delimitación previa

Estado actualizado: **implementación 3.102.0 validada localmente; regresión técnica completa**. Este documento fue el plan inicial escrito antes del contrato/código, cuando VERSION era 3.101.0. El contrato definitivo previo al código está en `contrato-http-servidor-0013.md`. Se apoya en `3.101.0-dev.0012-servidor-tcp`, ya cerrado: no modifica su ZIP/manifiesto. El incremento de capacidad usa 3.102.0, no una release estable automática.

## Objetivo

Una capa HTTP/1.1 mínima sobre EscuchaTCP/ConexionTCP existentes, con petición/respuesta tipadas, tamaños y plazos explícitos y una petición por conexión seguida de cierre. Composición explícita de alto nivel: escuchar → aceptar → leer petición → construir/enviar respuesta → cerrar. No añadir servidor global singleton ni un framework/callback mágico.

Primero revisar las estructuras/helpers de `stdlib/servidor.nv` y sus usuarios. Su existencia no acredita un servidor HTTP; no reutilizar silenciosamente prototipos legacy. Preservar HTTP cliente, RespuestaHTTP y RespuestaHTTPCompleta y sus literales existentes. Si hacen falta nuevos campos, usar tipos nuevos y conversiones aditivas, no exigir cabeceras en tipos antiguos.

## Límites candidatos a fijar antes de código

- Linux y cinco motores, exclusivamente loopback en QA. Bind explícito a través del listener existente, no exposición externa por defecto.
- HTTP/1.1 con GET/POST inicialmente; destino origin-form. Línea de petición hasta 4096 bytes, cabeceras totales hasta 16384 bytes/64 campos, cuerpo hasta 65536 bytes. Validar límites exactos y un byte extra. Mantener datos/cuerpo como bytes, sin depender de texto con NUL dinámico.
- CRLF estricto, nombres de cabecera ASCII token, sin control/NUL/obs-fold. HTTP/1.1 exige Host único válido. No normalizar ambigüedades de forma distinta entre VM/nativos.
- Sólo Content-Length entero decimal acotado para cuerpos; rechazar longitudes duplicadas, contradictorias, overflow, signo o sintaxis ambigua. Rechazar Transfer-Encoding, incluso combinaciones con Content-Length. Sin chunked, descompresión ni lectura hasta EOF como framing de petición.
- Sin Expect/100-continue, upgrade, keep-alive o pipelining. Una petición/respuesta por conexión con Connection: close; no afirmar detección de bytes futuros aún no recibidos como pipelining. Documentar exactamente qué ocurre con bytes extra ya leídos.
- Deadline total de lectura y otro de escritura, no reiniciable por cada byte. Reutilizar plazos TCP incluyendo mutex; definir reloj monotónico y presupuesto restante antes de implementar. Timeout, EOF prematuro y petición malformada deben ser distinguibles.
- La respuesta genera Content-Length a partir de bytes reales y rechaza inyección CR/LF/NUL en metadatos. Definir códigos permitidos, semántica sin cuerpo (204/304), límites y errores antes de código. No anunciar cabeceras/framing que no se cumplen.
- Errores tipados explícitos; cierre/limpieza segura en todas las salidas. No prometer un código HTTP cuando el transporte ya no permite enviar respuesta.

Los nombres definitivos de tipos/API y los detalles pendientes se documentarán tras revisar el código existente y antes de modificarlos. Este plan no habilita más protocolos ni sustituye un contrato detallado de parsing.

## Criterio de aceptación previsto

Clientes Python independientes contra programas servidor LÚMEN, no fixtures Python presentados como implementación. Casos válidos con fragmentación de línea/cabeceras/cuerpo, bytes 0/128/255, cuerpos vacíos y al límite; malformed/overflow/límite+1, EOF parcial, slow sender con deadline total, cabeceras ambiguas y response-splitting. Verificar bytes de respuesta, Content-Length y cierre exactos. Contrastar cinco motores, C ASan/UBSan y core/lifetime/GC dirigidos.

Después: regresión completa TCP cliente/servidor, HTTP cliente, paquetes/herramientas, Torture/fuzz, sanitizadores, workspace, formato/Clippy/separación; preservar fallos antes de corregir. Catálogo sólo en casillas justificadas por evidencia con el mismo CLI. Sellado y Drive en snapshot propio 0013, con versión del proyecto también incrementada, sin alterar revisiones anteriores.

## Fuera de este incremento

TLS servidor, HTTP/2/3, QUIC, WebSockets/SSE, cookies/sesiones, multipart, archivos estáticos, compresión, routing framework, event loop, pool/admisión global, proxy y despliegue público. No SSRF/seguridad absoluta, memoria global acotada, OOM/1 GB/una hora, CI remoto ni plataformas no Linux certificadas. Clases/interfaces/GUI permanecen diferidas.

## Cierre técnico

Contrato previo al código e implementación mínima completados; 28 etapas aprobadas, con fallos conservados antes de corregir. Resultados y límites finales en `reporte-http-servidor-0013.md`. El estado de sellado/Drive se registra después en los índices vivos, sin modificar las revisiones anteriores.
