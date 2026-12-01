# Gestión de revisiones de LÚMEN

Carpeta principal: https://drive.google.com/drive/folders/15yFbKvGsmNQ_hhZKwLCO6lEM_omN0Cxk

## Política

- VERSION actual del proyecto: **3.102.0**, validada localmente en 0013, no release estable. Desde este incremento también se avanza VERSION: minor para capacidades compatibles nuevas, patch para correcciones compatibles; cambios incompatibles requieren decisión explícita. Los snapshots `<VERSION>-dev.NNNN-*` identifican revisiones inmutables independientes y no son por sí solos releases certificadas. Las revisiones 0001–0011 conservan 3.100.0.
- Cada revisión cerrada tiene una carpeta propia, ZIP de fuentes y manifiesto JSON con hashes SHA-256, resultados y pendientes. Se incluyen las fuentes legacy organizadas; no compilados/cachés, claves ni certificados temporales.
- No se sobrescriben los ZIP de revisiones anteriores. El índice se actualiza al añadir una revisión. Esto es trazabilidad de snapshots en Drive, no reemplazo de Git ni CI remoto.
- Los paquetes binarios antiguos no se renombran como nuevos ni se consideran actualizados por subir fuentes.

## Registro

| Revisión | Estado | Fuentes | Manifiesto |
|---|---|---|---|
| 3.100.0-dev.0001-http-nativo | Desarrollo validado localmente, no release. Workspace 1243 PASS; HTTP 75 PASS; TLS negativo 5 PASS; base 50 PASS. | https://drive.google.com/file/d/1XUKCKl-E99KLYFkvWeFrWxK8PzTJ0tx9/view | https://drive.google.com/file/d/1jHozzAA5O0BY6FHmzS8DvJLITW8bIrzR/view |
| 3.100.0-dev.0002-confianza-https | Desarrollo validado localmente, no release. Workspace 1244 PASS; confianza HTTPS 55 PASS; base 50 PASS. | https://drive.google.com/file/d/1GoJXV4-wrZ2wUNo3od_xc6-4ckh3KnSy/view | https://drive.google.com/file/d/1TlyqrdDg7SqIie2eFM3OFDJlW0UpV6SS/view |
| 3.100.0-dev.0003-opciones-http | Desarrollo validado localmente, no release. Workspace 1245 PASS; opciones HTTP 130 PASS; confianza HTTPS 55 PASS; base 50 PASS. | https://drive.google.com/file/d/1jVm99EtfypN287GhS7F5kjRRzB75ycNn/view | https://drive.google.com/file/d/1w0HqudZY10u2wjEWib2YywLSv7OhsGf_/view |
| 3.100.0-dev.0004-respuesta-http | Desarrollo validado localmente, no release. Workspace 1247 PASS; respuesta HTTP 165 PASS; opciones 130 PASS; confianza HTTPS 55 PASS; base 50 PASS. | https://drive.google.com/file/d/1WZgyJ_Aa9WCem23nBsO3YSyonPio6oTk/view | https://drive.google.com/file/d/1clkyvoURQroII3jKy5wRLXzZsOxIEQqM/view |
| 3.100.0-dev.0005-cabeceras-auditoria | Desarrollo validado localmente, no release. Workspace 1254 PASS; cabeceras 145 PASS; herramientas 27 PASS; Torture: 79 casillas PASS y 434 NO EJECUTADO. | https://drive.google.com/file/d/17pfmqxQS7_IEtCa_Ljk6Yt63IZyNvfxO/view | https://drive.google.com/file/d/1ornzi6ZFPq5EfCEuDuwgKVOsX7rd-VBK/view |
| 3.100.0-dev.0006-paquetes-transaccionales | Desarrollo validado localmente, no release. Workspace 1265 PASS; paquetes 21 unit/17 CLI PASS; cinco motores sin regresiones. | https://drive.google.com/file/d/1VisTqQBVf5n4-0IBy9-qORlkAjvnGd7-/view | https://drive.google.com/file/d/1QoTRgaXMPArrj4KZpW4jKkkkOF_0AbY3/view |
| 3.100.0-dev.0007-torture-numerico | Desarrollo validado localmente, no release. Workspace 1271 PASS; Torture 105 ejecuciones PASS, 109 casillas PASS/394 NO EJECUTADO; ASan/UBSan C 8 PASS. | https://drive.google.com/file/d/1YkINuC4HdKBeQPzyFROxRJspajSPA3I3/view | https://drive.google.com/file/d/1PafZ-4zNHsEaXA4EQLvW6PATKkYfR94R/view |
| 3.100.0-dev.0008-compuestos-errores | Desarrollo validado localmente, no release. Workspace 1282 PASS; Torture 195 ejecuciones PASS, 130 casillas PASS/373 NO EJECUTADO; ASan/UBSan C 26 PASS. | https://drive.google.com/file/d/1Utw9gj8ZnEfvvedFECyS1xBbN45doRBD/view | https://drive.google.com/file/d/1SEPXGustPsxNy2cfzkBF-aGaULt6Ldw9/view |
| 3.100.0-dev.0009-concurrencia | Desarrollo validado localmente, no release. Workspace 1297 PASS; Torture 255 ejecuciones PASS, 141 casillas PASS/362 NO EJECUTADO; 500 repeticiones y 38 ASan/UBSan C PASS. | https://drive.google.com/file/d/1ic0_mNJJoyq0xz5Ziq9CMzwydgxWrREo/view | https://drive.google.com/file/d/1pIjVJuLWbuhqGrA6m0nvFD6nVOSBlVFY/view |
| 3.100.0-dev.0010-fuzz-cargas | Desarrollo validado localmente, no release. Workspace 1301 PASS; Torture 300 ejecuciones PASS, 160 casillas PASS/343 NO EJECUTADO; fuzz/cargas 233 y C ASan/UBSan 63 PASS. | https://drive.google.com/file/d/1ifQiD9REUGdZrchD6V3c4XBj1sOyMrz2/view | https://drive.google.com/file/d/19znKHN6V6kriWdy3sWiHUA7mEOQU6qFj/view |
| 3.100.0-dev.0011-tcp-opaco | Desarrollo validado localmente, no release. Workspace 1306 PASS; TCP 325, transición 80, presión 5 motores PASS; catálogo 171 PASS/332 NO EJECUTADO. | https://drive.google.com/file/d/1G5yaXcTLMM8FOkUddob3Ka4PZob77CKW/view | https://drive.google.com/file/d/1s3lJSEbuLxXwM4xc4qLw-KWCKcRbQMQo/view |
| 3.101.0-dev.0012-servidor-tcp | VERSION 3.101.0; desarrollo validado localmente, no release. Workspace 1309 PASS; servidor 663, C ASan/UBSan 133; catálogo 174 PASS/329 NO EJECUTADO. | https://drive.google.com/file/d/1wVdtN4ExR8t_2SYkyLBB8Yc19V7t7DYE/view | https://drive.google.com/file/d/1hY8yc84gPqeb1amMBpggaFavUE_e2m-U/view |
| 3.102.0-dev.0013-http-servidor | Desarrollo validado localmente, no release. HTTP servidor 443/C instrumentado 89 PASS; workspace 1313 PASS; 28 etapas exit 0. | https://drive.google.com/file/d/1zgh0UzVS4HRIFboWKhQBtFdxBVVdXqhg/view | https://drive.google.com/file/d/1d-xipWtF3yyCDBa0MdDVFzVBYlsvbet0/view |

## Hashes e informes históricos

SHA-256 ZIP 0001: `6df37325e5afc57f84ec4744a1863131580c64fbd4caf91d2b448b85edf92eab` (755 archivos).

SHA-256 ZIP 0002: `fe2c2df5d0305896aaf574a2a35b5f9127c523e6c046cb6bc04f692262a2fd9b` (777 archivos). Informe: https://drive.google.com/file/d/1zYhgdWmwxk0pWHSAUln6fNe1rjAyoMoR/view

SHA-256 ZIP 0003: `75d17325feae3881c968f069adace0164c6eb1a3c5ea498d774a30bee80a78c4` (799 archivos). Informe: https://drive.google.com/file/d/1GBpoQNDL0MAupbejUTnrBHxVObln4_m0/view

SHA-256 ZIP 0004: `c38b654bc9210cef365ec199bcd03105fd9f02b7882603a5b4caf08ebd9f1c43` (823 archivos). Informe: https://drive.google.com/file/d/1a8B3EG7f8-bB9_vJY9-G29iQBH4hJiUK/view

SHA-256 ZIP 0005: `6f005ea9b0751bbe16f234bcd61e017f4c73dcdacbeff8e80ae53e364a1bcb57` (870 archivos). Informe: https://drive.google.com/file/d/17dzbe66bLlcp-uQt2-X6sqzgdS6tDK9w/view . Matriz: https://drive.google.com/file/d/1J9StXPkTSFrt-1unegi4kUgt4EDzra6s/view

SHA-256 ZIP 0006: `cd09100a921c659eac324c441200215a2c65fcfc8bb14137eb718f35efe6fc21` (905 archivos). Informe: https://drive.google.com/file/d/1WaqmwhPQ0dpFknbopDYNSo4podUqY-NU/view

SHA-256 ZIP 0007: `94aa119b65f39f57a55f434f4c0491851e847d21ee33277cf99ae2dd9e404711` (950 archivos). Informe: https://drive.google.com/file/d/1f5Hiuav-kUEejmlDzoNbs_vqzakD2boq/view . Matriz: https://drive.google.com/file/d/1TuE7KbnfCd0Y7_fBKRs1aEhBxxfS_bps/view

SHA-256 ZIP 0008: `c1167964bd0fc531605340bddaa8d9aad5f7528a670129c1bbe548ab2c5c3150` (1028 archivos, 2519950 bytes). Informe: https://drive.google.com/file/d/1ff-97-gFUMzd1T_sQAKpCdSJFEtmmMgC/view . Matriz: https://drive.google.com/file/d/1cdoWVWTSG8HeYjMa2dotOXIXgnQZIkka/view

SHA-256 ZIP 0009: `732a2bc2e9aeb45ca56c1ad8718c0705133089e7104fe7e95c5cd74cb0ea8547` (1103 archivos, 2716335 bytes). Informe: https://drive.google.com/file/d/1riRGfELfO-UVxUR47CkBHIIPbVJmA10r/view . Matriz: https://drive.google.com/file/d/1omUNRCPTD_-qT8SJDvwpvqTH2v26MdmF/view

SHA-256 ZIP 0010: `983032ba1ead33303a9467e4c754e162c0f969282a126ea23c846e3498dc55ac` (1310 archivos, 2978597 bytes). Informe: https://drive.google.com/file/d/1Nxi_xP8Abz8sdsQNTBcFWLP2HY86_0C-/view . Matriz: https://drive.google.com/file/d/1veC3zE3MgfPseQQMqkGD5HhE5uri5-j2/view

SHA-256 ZIP 0011: `a17d238fede6ac649c24b4d673bf90f45f660a81baf092832ff937945ec8344a` (1877 archivos, 3599941 bytes). Informe: https://drive.google.com/file/d/1HCjgMxwOuyIAm7UXwLYhjaZ6Zrin5f2C/view . Matriz: https://drive.google.com/file/d/1FUVqHkuORUkdghARf2L6-4efdUvagPoT/view

## Revisión anterior validada: 3.101.0-dev.0012-servidor-tcp

Carpeta: https://drive.google.com/drive/folders/1T5zSqwDY0RZobaBDveNy-RsOn1N_pvHs

SHA-256 ZIP 0012: `0cabeb692d217fcedd1c613d4973612d20028eb8e0bdfb84d6405d503fdd485a` (2381 archivos, 4311002 bytes). Informe: https://drive.google.com/file/d/1IP3WA-xS_D06Q24K6uVHfGOU7VCoJLFO/view . Matriz: https://drive.google.com/file/d/1N0u4b6XUDO2XcAYcpmque7BR4DqRyz6d/view

VERSION, workspace, los 16 paquetes locales de Cargo.lock y CLI suben de 3.100.0 a **3.101.0**. El contador de snapshot 0012 es independiente. Se mantienen inmutables 0001–0011 con sus versiones originales. El empaquetador rechaza un binario cuya versión no coincide con VERSION; paquete QA debug auditado, sin publicación binaria. La numeración no sustituye la validación ni certifica una release estable.

Servidor TCP real con EscuchaTCP opaca: bind numérico explícito, puerto efímero/local, backlog 1–128, accept con deadline y cierre idempotente compartido. Las conexiones aceptadas son ConexionTCP de 0011 y sobreviven al cierre de la escucha. Sin FD/punteros/free públicos, singleton ni rehabilitación de los diez nombres legacy rechazados con E097. IPv6-only; sockets Linux NONBLOCK/CLOEXEC. HTTP cliente y sus tipos, archivos de migración legacy y dependencias externas fijadas en Cargo.lock intactos. Socket2 ya fijado transitivamente pasa también a dependencia directa.

**25 etapas exit 0, sin timeout** con CLI SHA-256 `d14bb63155184897b60e261b5e576df24077d89ea075d3cd45b12f14c9129991`: workspace **1309 PASS/0 FAIL/0 ignorados en 53 grupos**; servidor 663 y C ASan/UBSan 133 PASS; core cliente/listener normal/instrumentado 2 unittest PASS, incluye contención real, detached/adopt, GC y CLOEXEC por exec. Clientes Python independientes comprueban IPv4/IPv6, 100 conexiones aceptadas, 32 escuchas vivas, 51200 textos temporales y ecos/EOF exactos. Hilos/canales conservan identidad y cierre.

Regresión: cliente TCP 325, transición legacy 80, presión cliente cinco motores 5, cliente C instrumentado 65 y presión C 1 PASS. Torture 300, fuzz/cargas 233 y C sanitizadores previos 63 PASS. Las 45 cargas de fuzz se solapan con Torture; no sumar como cobertura distinta. Base 55, HTTPS 55, respuesta 165, opciones 130, cabeceras 145, herramientas 27, paquetes 17, Python 8 y empaquetado 5 PASS; formato/Clippy/separación exit 0. Avisos Cargo preservados.

Catálogo **584 = 174 PASS, 0 FAIL, 39 NO SOPORTADO, 42 NO APLICA, 329 NO EJECUTADO**. Sólo tres nuevas casillas: 15.002 TCP server, 15.004 Accept y 30.008 TCP server sin imports. No HTTP servidor, syscalls/FFI públicas, DNS/UDP, 1000 conexiones ni benchmarks. Evidencia y diagnósticos completos en resultados-servidor-tcp-0012; se conservaron errores previos de declaración accept4, sintaxis del harness, tipado sema y formato de trazas GC antes de corregirlos.

Las cuatro cargas Drive 0012 coinciden en tamaño y MD5 con los locales, comprobado nuevamente por listado. ZIP/CRC y SHA-256 de los 2381 archivos contrastados localmente; snapshots 0001–0011 intactos. No se descargó de nuevo el ZIP remoto. Índices vivos actualizados después del sellado; el índice dentro del ZIP refleja el estado anterior, sin autorreferencias. Los detalles históricos anteriores permanecen en sus informes y snapshots enlazados arriba.

Pendiente inmediato: **HTTP servidor mínimo**, con alcance antes de código e incremento propio. También plataformas no Linux/CI remoto, fuzz prolongado/bytecode, concurrencia/async amplia y OOM/1 GB/una hora en entorno dedicado. Swap 2 GiB para compilar, no garantía global de RAM/conexiones. ASan sin detector de leaks ni ThreadSanitizer; sin garantía universal de ausencia de fugas. NUL dinámico general pendiente; TCP usa listas de bytes. Clases/interfaces/GUI diferidas. Se mantienen los límites documentados de paquetes, SSRF, cancelación absoluta y certificación exhaustiva.

## Revisión anterior validada: 3.102.0-dev.0013-http-servidor

Carpeta: https://drive.google.com/drive/folders/1HXDjN5pXzqpXO9JOFiXbqFTmNlyiZ9ZP

SHA-256 ZIP 0013: `e26a4dee472d14c081ae31500f5ccb7c8b8bac8111989ab7ecfd057edcdad14d` (2858 archivos, 5002511 bytes). Informe: https://drive.google.com/file/d/1NuBdccRFry3Y9BzQKdsRBgNLL781myXT/view . Matriz: https://drive.google.com/file/d/1sx1CmqBRX1Zf4TaCscsvD6vNwegXCdT2/view

VERSION, workspace, 16 paquetes locales de Cargo.lock y CLI avanzan a **3.102.0**. Snapshot 0013 independiente; 0001–0012 intactos. Módulo aditivo http_minimo.nv, PeticionHTTPMinima/RespuestaHTTPMinima, GET/POST HTTP/1.1 sobre TCP opaco: una petición/cierre, límites de línea/cabeceras/cuerpo, deadlines totales y respuestas binarias. Tipos/API HTTP cliente y fachada legacy sin cambios; no se reviven nombres E097.

**28 etapas exit 0 sin timeout**, CLI SHA-256 `b11f3bc47f464a27c7d23123d250a60aeaf64be06071d054980b8edf0a5ce9b9`: HTTP servidor **443 PASS** cinco motores y **89 PASS** C ASan/UBSan; core HTTP normal/instrumentado con 2000 mutaciones por ejecución, mutex real, detached/adopt y escritura bloqueada con deadline. Workspace **1313 PASS/0 FAIL/0 ignorados, 53 grupos**. TCP servidor 663/C instrumentado 133, cliente 325, transición 80, presión 5, C cliente 65/presión 1 PASS. Torture 300, fuzz 233, C sanitizadores previos 63 PASS; las 45 cargas fuzz se solapan con Torture. Base/HTTPS/HTTP cliente/herramientas/paquetes intactos; Python 8 y empaquetado 5 PASS, formato/Clippy/separación exit 0. Avisos Cargo conservados.

Catálogo **584 = 176 PASS, 0 FAIL, 39 NO SOPORTADO, 42 NO APLICA, 327 NO EJECUTADO**. Sólo 15.014 y 29.016 HTTP server añadidas; 30.012 sin imports sigue NO EJECUTADO. No certificación exhaustiva 0–36. Paquete QA debug extraído, hashes de 370 archivos, hello VM/JIT y check del ejemplo HTTP fuera del repo, sin publicar binario release. Dependencias externas Cargo.lock, HTTP cliente, tcp.nv y 113 archivos legacy idénticos a 0012.

Las cuatro cargas 0013 se volvieron a listar y coinciden en tamaño/MD5 con los locales: ZIP 5002511 B, manifiesto 396132 B, informe 7574 B, matriz 204572 B. CRC y SHA-256 por archivo se verifican localmente; ZIP remoto no redescargado. Evidencia organizada en resultados-http-servidor-0013 (464 archivos con hashes, además de README/manifiesto). Diagnósticos conservados: entorno sin alias clang, patrones repetidos AOT, harness expandido con timeout de compilación instrumentada y consulta inicial incorrecta del nombre MANIFIESTO.json. No se borraron casos para pasar; rutina compartida y regresión completa reiniciada.

Índices vivos actualizados después del sellado; dentro del ZIP reflejan 0012, sin autorreferencias. Sólo Linux loopback; no TLS servidor, HTTP2/3, WebSockets/framework, despliegue público certificado, CI remoto ni otras plataformas. ASan sin leak detector ni ThreadSanitizer; no garantía global de RAM/conexiones, OOM/1 GB/una hora ni NUL dinámico general. Clases/interfaces/GUI diferidas. Los límites anteriores de paquetes/SSRF/cancelación absoluta permanecen vigentes.


## Última revisión validada: 3.102.1-dev.0014-memoria

Carpeta: https://drive.google.com/drive/folders/1NC2wPgQmg0TKieUG0r62Y2heyhOPqI7n

SHA-256 ZIP: `493ac666b0f2af97b89dce15b65c08956a65be814087ae059d2172199b18ba81` (3622 archivos, 6814631 bytes). Informe: https://drive.google.com/file/d/12mZGovp-rx0Xkm08UZV26iGMHRr5DNHH/view . Matriz de memoria: https://drive.google.com/file/d/175J-aIWJP6iboGFnJuOrVsDlG-cepg3o/view

Versión correctiva **3.102.1**, no sintaxis/capacidad nueva. Alias de préstamos mutables comparten su lugar de inmediato, incluidas delegaciones/globales y escrituras confirmadas ante errores. Capturas resuelven el valor prestado antes del snapshot; VM incluye parámetros posicionales. Cranelift/LLVM no crean celdas globales privadas. Mutación local de wrappers `dueno`/`owner` es compatible por valor; el origen no se invalida. Se corrige documentación de garantías estáticas inexistentes, sin renombrados mecánicos.

**105 PASS** (21 casos/cinco motores), **21 PASS C ASan/UBSan**, fake stack activo y leaks apagado. Hilos/canales, presión GC acotada, identidad TCP en compuestos y cierre compartido. Regresión anterior: **28 etapas válidas exit 0**, workspace **1315 PASS / 0 FAIL / 0 ignorados en 53 grupos**, incluidos doctests; Torture 300, fuzz 233 y C sanitizadores previos 63 PASS. HTTP/TCP, herramientas/paquetes y demás conteos intactos; catálogo 584 = 176 PASS / 0 FAIL / 39 NO SOPORTADO / 42 NO APLICA / 327 NO EJECUTADO. Las 45 cargas de fuzz se solapan con Torture, no sumarlas como cobertura adicional. Formato/Clippy/separación exit 0. QA debug extraído, 373 archivos por hash, sin publicar binario release.

Fallos iniciales e intermedios conservados: entorno LLVM sin PATH, alias/errores/capturas/globales, E060 owner local, primera corrección 86/4, parseo de fixture y primer workspace sin proxy rustdoc. Se restauró sólo el entorno y se repitió todo el workspace. pasos.json mantiene los intentos previos. Evidencia de 756 archivos con hashes más README/manifiesto; gzip reversible para textos >128 KiB evita duplicar grandes transcripciones sin cambiar sus bytes. Los 13 snapshots anteriores y 113 archivos legacy se comprobaron localmente sin alteraciones.

Cuatro archivos Drive se volvieron a listar: ZIP 6814631 B/MD5 25b72f6de5de644c02c67691ddb187db; manifiesto 503147 B/59e642eefbaa39a724419ee26b1c164d; informe 9654 B/0e47515e593d2670e87739559d7784e4; matriz 197113 B/1ea2996ffef412abc4a35f0f89ca9b36. Coinciden con los locales; CRC y 3622 hashes del ZIP verificados localmente, sin redescargar el ZIP remoto. Índices vivos actualizados después del sellado; los del ZIP reflejan 0013, sin autorreferencias.

No release estable ni modelo final de propiedad/transferencia terminado: quedan transferencia explícita con invalidación/migración, chequeos estáticos de vida/exclusividad/inmutabilidad y variantes no cubiertas. Clases/herencia simple/interfaces y GUI siguen diferidas. No leaks/TSan, garantía global de RAM, OOM/1 GB/una hora, CI remoto ni otras plataformas. NUL dinámico general y límites previos de protocolos/paquetes/cancelación permanecen vigentes.
