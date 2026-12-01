# 3.102.0 — HTTP servidor mínimo (0013)

**Desarrollo validado localmente; regresión técnica completa, no release estable.** El sellado y la carga se registran después en los índices vivos, sin autorreferencias al ZIP futuro.

Contrato previo al código: `contrato-http-servidor-0013.md`; delimitación original: `alcance-http-servidor-0013.md`. No se modifican las revisiones 0001–0012.

## Implementación

Módulo nuevo `stdlib/http_minimo.nv`: `PeticionHTTPMinima`, `RespuestaHTTPMinima` y APIs español/inglés, compuesto con escucha/accept de `tcp.nv`. No cambia `RespuestaHTTP`, `RespuestaHTTPCompleta` ni literales/APIs HTTP cliente. Recursos opacos administrados, sin punteros/FD/free/FFI pública. Ejemplo: `examples/http_servidor_minimo.nv`.

HTTP/1.1 GET/POST, una petición por conexión y cierre. Línea 4096 bytes, bloque de cabeceras 16384 bytes/64 campos, cuerpo 65536 bytes. CRLF y Host estrictos, Content-Length único, sin Transfer-Encoding/Expect/Upgrade/keep-alive. Deadline total por lectura y por escritura, incluyendo mutex; no reiniciado por fragmento. Respuestas binarias con Content-Length exacto, códigos 200–599 y reglas de 204/205/304; Content-Type acotado sin controles. No respuesta automática a protocolo inválido.

Parser de bytes C privado compartido: VM mediante puente interno de compilación; C/Cranelift/LLVM mediante el mismo header. I/O y propiedad permanecen en el runtime de cada motor. La paridad del parser no es un oráculo independiente: los peers y las expectativas de bytes/errores se implementan en Python.

## Verificación dirigida

CLI final congelado SHA-256 `b11f3bc47f464a27c7d23123d250a60aeaf64be06071d054980b8edf0a5ce9b9`, estándar debug Linux; no release ni CI remoto.

- HTTP cinco motores: **443 PASS**; 87 casos de conexión por motor, más comprobación de salida íntegra y GC observado en los tres nativos.
- HTTP C ASan/UBSan: **89 PASS**, sin detector de leaks.
- Core HTTP: **1 unittest**, con dos ejecuciones normal/instrumentada: mutaciones reproducibles del parser (2000 por ejecución), I/O binario real, errores sin alterar estado, cierre, EOF, slow sender, pthread/mutex real, referencias detached/adopt entre heaps y escritura bloqueada con deadline.
- Rust: tres unitarias de runtime HTTP (binario/argumentos/alias, contención real de lectura, escritura bloqueada); una semántica para tipos resultado de los cuatro intrínsecos sin imports.

La batería genera programas servidor LÚMEN, conecta clientes Python y verifica transcripciones exactas de respuesta y EOF/RST. Incluye fragmentación a un byte, cuerpo 0/128/255 y 65536, límites exactos/+1 de línea/cabeceras/campos, Host/Content-Length ambiguos o malformados, CRLF/controles/URL, EOF parcial, plazos de cabecera/cuerpo, relectura/respuesta sin lectura, alias, respuestas inválidas sin I/O seguidas de respuesta válida e inyección CRLF. En cada conexión se rechazan plazos 0/300001 sin alterar el recurso. No se afirma que todas las familias de error sean inyectadas (p. ej. OOM).

## Diagnósticos conservados

- Entorno inicial sin alias `clang`: LLVM produjo IR sin ejecutable; el runner falló al intentar abrirlo. Se habilitó clang 19 instalado y el checker ahora exige existencia del ejecutable y guarda diagnóstico de build. No se marca ese intento como cinco motores aprobados.
- Patrones repetidos en inventario AOT tras conectar los intrínsecos nuevos: advertencias conservadas y duplicados retirados antes de congelar el CLI final.
- Primer harness expandido: **443 PASS** normal, pero compilación C instrumentada excedió 300 s (1 FAIL de compilación). Se conservó el intento. El harness final comparte una rutina, con el mismo corpus y expectativas, sin quitar casos ni elevar el timeout; se vuelve a ejecutar toda la regresión con el mismo CLI final.

## Límites que no se amplían

Linux/loopback. Sin TLS servidor, HTTP/2/3, WebSockets, framework, archivos estáticos, admisión global/pool, proxy, despliegue público seguro ni cancelación absoluta de planificación del SO. Sin certificación Windows/macOS, CI remoto, benchmarks, OOM/1 GB/una hora, ThreadSanitizer o ausencia universal de fugas. Cuerpos son listas de bytes; la limitación general de texto con NUL dinámico anterior sigue pendiente (literales NUL se rechazan con E096); esta entrega no reforma la representación de texto de todo el lenguaje. Clases/interfaces/GUI siguen diferidas.

## Regresión completa y trazabilidad

Las **28 etapas** de `resultados-http-servidor-0013/pasos.json` terminaron exit 0, sin timeout, sobre el mismo CLI congelado. Orquestación y comandos/límites conservados. Avisos Cargo de manifiestos/dependencias no utilizadas se conservan; Clippy workspace/all-targets `-D warnings`, formato y separación terminaron exit 0.

| Batería | Resultado |
|---|---:|
| Workspace Rust | **1313 PASS, 0 FAIL, 0 ignorados, 53 grupos** |
| HTTP servidor / C ASan-UBSan | 443 / 89 PASS |
| TCP servidor / C ASan-UBSan | 663 / 133 PASS |
| TCP cliente / transición legacy / presión cliente | 325 / 80 / 5 PASS |
| TCP cliente C / presión C instrumentados | 65 / 1 PASS |
| Base / confianza HTTPS | 55 / 55 PASS |
| TLS local negativo | Cinco motores, exit 0 |
| HTTP cliente: respuesta / opciones / cabeceras | 165 / 130 / 145 PASS |
| Herramientas / paquetes CLI | 27 / 17 PASS |
| Fuzz-cargas / Torture ejecuciones concretas | 233 / 300 PASS |
| Sanitizadores C previos | 63 PASS |
| Core TCP cliente/listener + HTTP | 2 + 1 unittest, normal e instrumentado |
| Python oráculos / empaquetado | 8 / 5 PASS |

Catálogo: **584 = 176 PASS, 0 FAIL, 39 NO SOPORTADO, 42 NO APLICA, 327 NO EJECUTADO**. Sólo dos casillas nuevas desde 0012: **15.014 y 29.016 HTTP server**. La 30.012 sin imports permanece NO EJECUTADO: las pruebas HTTP de lenguaje usan `http_minimo`. No se acredita toda la sección HTTP/red, TLS servidor, syscalls/FFI públicas, DNS/UDP, benchmarks o 1000 conexiones. Las 45 cargas de fuzz también están en Torture; no sumarlas como cobertura independiente. La regresión acordada está completa, no la suite externa exhaustiva 0–36.

El paquete QA debug 3.102.0 se genera fuera del repositorio y se contrasta por hashes, módulos/documentos incluidos y ejecución desde su extracción; no publicación de binario release. El empaquetador sigue rechazando legacy y versiones distintas de VERSION. CI configurado con HTTP cinco motores, core y C instrumentado, pero no se ejecutó CI remoto.

Auditoría: VERSION/workspace/16 paquetes locales de Cargo.lock y CLI son 3.102.0. Todas las dependencias externas fijadas en Cargo.lock son idénticas a 0012; `cc` ya estaba fijado, se añade como dependencia de build directa para el puente privado. `red.nv`, `servidor.nv`, `tcp.nv`, runtime HTTP cliente y 113 archivos legacy permanecen idénticos. SHA-256 de snapshots 0001–0012 intactos.

Evidencia en `resultados-http-servidor-0013/`: fuentes exactas, corpus, transcripciones hex de peers, stdout/stderr, JSON por motor/build, comando/entorno/tiempo, auditorías y manifiesto SHA-256 de evidencia. Las pasadas auxiliares y los diagnósticos no se suman como cobertura adicional ni se atribuyen a otro hash de CLI. No se conservan binarios, IR/C generado, cachés ni certificados/claves temporales.

La regresión técnica está completa. El snapshot propio será `3.102.0-dev.0013-http-servidor`; registro de carga/verificación en `gestion-versiones-drive.md` y `drive-revisiones.json` después del sellado. Este informe por sí solo no afirma que una carga futura haya ocurrido.
