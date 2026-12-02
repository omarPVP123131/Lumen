# Plan delimitado de cierre: red y herramientas

**Inventario y avances parciales; no certificación completa.** Se mantiene lo aprovechable y se proponen cierres pequeños verificables. Ningún caso pasa a estable por aparecer en esta tabla.

El avance HTTP vigente está delimitado en [contrato-http-nativo.md](contrato-http-nativo.md) y su verificación en [reporte-http-nativo.md](reporte-http-nativo.md). La etapa parcial previa se conserva como historial.

## Continuación de cabeceras y auditoría

Contrato vigente ampliado: [cabeceras HTTP](contrato-cabeceras-http.md). `RespuestaHTTPCompleta` es aditiva y mantiene la compatibilidad del tipo de dos campos. [Auditoría de herramientas y paquetes](auditoria-herramientas-paquetes.md): correcciones y pendientes de esta pasada. El catálogo 0–36 se ejecuta de forma acotada con estados explícitos; no todas sus cargas se han ejecutado. El cliente TCP opaco quedó cerrado en 0011. El servidor TCP se implementa en 0012 con VERSION 3.101.0; ver `alcance-servidor-tcp-0012.md`. Los prototipos previos siguen archivados en legacy; HTTP servidor mínimo se cierra técnicamente en 0013 con VERSION 3.102.0; contrato e informe `contrato-http-servidor-0013.md` / `reporte-http-servidor-0013.md`.

## Red (`stdlib/red.nv`, VM `call_extra_builtin`)

| API actual | Hallazgo | Cierre exigido antes de declararla estable |
|---|---|---|
| HTTP GET/POST | VM y runtime nativo comparten el contrato de texto: `resultado<texto,texto>`, límite predeterminado 1 MiB, plazo cliente predeterminado 10 s; la continuación de opciones HTTP añade configuración por petición, sin redirecciones/proxies implícitos. C/Cranelift/LLVM usan libcurl >=7.85; ausencia/cross sin configurar: E094. | Respuesta tipada con estado/cuerpo incorporada en la continuación; cabeceras finales incorporadas en la continuación; PKI/TLS ampliada y plataformas reales pendientes. HTTPS positivo/negativo con CA local se implementa en la continuación de confianza explícita. DNS puede exceder el plazo; no certificar cancelación absoluta ni toda combinación con reflexión/imports. |
| TCP conectar | Prototipo booleano archivado en `legacy/stdlib/red_prototipos.nv`, rechazado con E097 en estándar. | Cliente nuevo `tcp.nv`: recurso administrado, bytes, EOF, deadlines y cierre compartido; alcance 0011 y evidencia propia. No equivalencia con el prototipo. |
| TCP escuchar/aceptar | Prototipo singleton archivado en legacy y rechazado con E097 en estándar. | No se extendió el singleton: 0012 introduce EscuchaTCP independiente y acepta ConexionTCP del cliente existente. Dos listeners, puerto efímero/ocupado, deadline, cierre, GC y transferencia tienen batería propia en cinco motores; cierre sujeto a regresión completa. No se promete cancelación de accept al cerrar: durante operación activa devuelve TCP_OCUPADA. |
| HTTP servidor | Fachada falsa archivada en legacy y rechazada con E097 en estándar; retirada de red.nv sin tocar HTTP cliente. | 0013 añade `http_minimo.nv` sobre TCP opaco: GET/POST HTTP/1.1, tipos nuevos, cuerpo binario, límites/deadlines y una petición/cierre; 443 checks cinco motores y 89 C instrumentados, regresión completa. La fachada legacy continúa rechazada con E097. No TLS servidor, framework ni despliegue público certificado; no usar el antiguo playground como prueba. |

**Presupuesto inicial de pruebas:** localhost exclusivamente; cuerpos de 0, 1 KiB y límite configurado, más un byte; timeout corto; servidor de prueba en proceso aislado. Nada de sitios externos ni pruebas de una hora. Cancelar y cerrar procesos/sockets al terminar.

La decisión de sockets opacos no reintroduce punteros públicos. Las clases/interfaces de propósito general no son prerrequisito para definir un recurso opaco gestionado por el runtime.

## Herramientas

| Área | Mantener / estado | Pruebas concretas de cierre |
|---|---|---|
| run/check/build/disasm | Base retenida; cinco motores siguen disponibles. | Oráculos por caso, código de salida, stderr y rechazo previo de fuente inválida; comparar artefactos solo donde proceda. No declarar JIT completo sin instrumentar cobertura. |
| bench | Se detectó que ignoraba errores VM y anunciaba éxito. Corregido para abortar con código no cero si falla calentamiento o una iteración. | Regresión de división por cero, programa sano, stdout/errores y medición release separando startup de ejecución caliente. Diez VM nuevas no equivalen a JIT caliente. |
| fmt/fix/lint | Retener; revisión semántica pendiente. | Formato idempotente y sin pérdida de comentarios/strings; fix no modifica un programa válido; diagnósticos estables con posición. Comparar archivos, no solo exit 0. |
| test/doctests/watch | Retener; comparten helper de ejecución con el antiguo playground, que permanece en CLI estándar. | Una prueba que falla debe dar exit no cero; docstring malformado; cambios repetidos; cierre/cancelación. Watch aislado con timeout, sin dejar procesos. |
| REPL/LSP | Retener como herramientas del lenguaje, no como destino navegador. | REPL rechaza FFI pública como el parser; estado entre entradas; LSP UTF-16, imports, Unicode y edición incremental. No certificar por pruebas de parseo únicamente. |
| debug | Retener, auditoría pendiente. | Breakpoint y stepping por función, errores, recursión, historial y EOF. Automatizar stdin o usar un adaptador de pruebas; no contar una sesión interactiva no ejecutada como PASS. |
| new/proyectos | Plantilla normal retenida; IA opt-in legacy; juegos no tiene plantilla y falla explícitamente. | No crear archivos al rechazar; proyecto creado compila desde otra carpeta; manifest y rutas de dependencias. |
| pack/unpack/install/search | Retener en auditoría, no publicitar como gestor de paquetes seguro terminado. | Archivos malformados, path traversal, symlinks, versiones/checksums y rollback; repositorios/servidores locales. Instalar un paquete implica código potencialmente no confiable, no sandbox. |
| Paquete binario estándar | Nuevo recolector explícito; identifica el build y rechaza legacy/debug no autorizado. | Contenido sin legacy/web/cachés, checksums y permisos; extraer fuera del repo y ejecutar desde allí. No sustituye una prueba de distro/arquitectura. |
| bindgen, serve, WASM/playground | Retirados a legacy, sin promoción en ayuda estándar. | Rechazo estándar sin efectos; opt-in de compilación separado; no incluir en paquete/CI estándar. |

## Criterio de avance

Para cada área: contrato breve → implementación mínima → prueba positiva y negativa aisladas → matriz por backend/plataforma → estado documentado. No ampliar simultáneamente protocolos, servidores, paquetes remotos y depurador para cubrir casillas de la suite externa.

Este plan no afirma que red o herramientas hayan pasado las pruebas pendientes. Sus fallos se deberán reparar o clasificar explícitamente, no ocultar con listas de omisiones ni retiradas arbitrarias.
