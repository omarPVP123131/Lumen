# 3.101.0 — Servidor TCP opaco (0012)

**Estado: validado localmente; cierre técnico de 0012.** Esta es una versión de desarrollo local, no una release estable certificada.

## Versionado corregido

Por indicación del usuario, VERSION y `workspace.package.version` avanzan de 3.100.0 a **3.101.0**, y Cargo.lock registra los paquetes locales con esa versión. `lumen --build-info` informa 3.101.0, estándar sin legacy. La nueva capacidad justifica incremento menor; las correcciones compatibles posteriores podrán incrementar patch. El contador de snapshots permanece independiente: `3.101.0-dev.0012-servidor-tcp`. Las once revisiones anteriores no se renumeran ni sobrescriben. Cambiar VERSION no significa automáticamente publicar un binario/release.

## Entrega delimitada

El alcance se escribió antes de implementar: `alcance-servidor-tcp-0012.md`. `stdlib/tcp.nv` añade ocho funciones exportadas al importar `tcp`:

- `tcp_escuchar` / `tcp_listen`: dirección numérica explícita, puerto 0–65535, backlog 1–128 (predeterminado 16).
- `tcp_puerto_local` / `tcp_local_port`: consulta del puerto efectivo, incluido el efímero.
- `tcp_aceptar` / `tcp_accept`: deadline 1–300000 ms, predeterminado 10000, incluido mutex.
- `tcp_cerrar_escucha` / `tcp_close_listener`: cierre idempotente compartido entre alias; no espera si una operación está activa.

El listener es `<EscuchaTCP>` / `escucha_tcp`, distinto de `<ConexionTCP>` / `conexion_tcp`. No es un descriptor numérico ni un singleton. Las conexiones aceptadas usan exactamente el recurso cliente de 0011 y sobreviven al cierre del listener. Cerrar listener no cierra conexiones aceptadas. EOF de una conexión continúa siendo una lista vacía, no timeout.

VM usa Socket2/TcpListener con mutex/Arc. Los tres backends nativos reutilizan sólo el core privado descriptor/refcount/mutex, con etiqueta de valor listener distinta y comprobada. GC, detached/adopt y transferencias conservan esa etiqueta y propiedad compartida. No se agregan punteros, free ni FFI públicos. En Linux se crean sockets/aceptan conexiones con CLOEXEC y NONBLOCK atómicos; IPv6 es IPv6-only para evitar defaults dual-stack divergentes.

Errores nuevos de bind/listen: `TCP_ESCUCHA`. Continúan `TCP_ARGUMENTOS`, `TCP_DIRECCION`, `TCP_PLAZO`, `TCP_IO`, `TCP_RECURSOS`, `TCP_CERRADA` y `TCP_OCUPADA`. Consulta de puerto durante accept también devuelve `TCP_OCUPADA`. No hay cancelación instantánea de accept desde close; se debe esperar su deadline o finalización. El backlog es una solicitud al SO, no límite global de clientes activos.

Los intrínsecos nuevos son distintos de los diez retirados con E097; éstos siguen en legacy y rechazados en estándar. Se preservan HTTP cliente, RespuestaHTTP/RespuestaHTTPCompleta y API cliente TCP anterior. Socket2 0.6.5 ya estaba fijado transitivamente; ahora es dependencia directa de VM para controlar bind/listen/backlog/IPv6 sin FFI escrita a mano.

## Evidencia dirigida observada

CLI congelado 3.101.0 SHA-256:
`d14bb63155184897b60e261b5e576df24077d89ea075d3cd45b12f14c9129991`.

| Batería | Resultado dirigido |
|---|---:|
| Servidor, cinco motores, IPv4/IPv6 y presión | 663 PASS, 0 FAIL |
| Servidor C ASan/UBSan | 133 PASS, 0 FAIL |
| Cliente TCP anterior, cinco motores | 325 PASS, 0 FAIL |
| Rechazo de prototipos antiguos | 80 PASS, 0 FAIL |
| Core cliente/listener C normal e instrumentado | 2 unittest PASS |
| Unitarias VM TCP focalizadas | 5 PASS |
| Workspace Rust | 1309 PASS, 0 FAIL, 0 ignorados; 53 grupos |
| Torture | 300 ejecuciones PASS, 0 FAIL |
| Fuzz/cargas | 233 PASS, 0 FAIL |
| C ASan/UBSan de regresiones previas | 63 PASS, 0 FAIL |
| Cliente TCP C ASan/UBSan | 65 PASS, 0 FAIL |
| Presión cliente, cinco motores / C instrumentado | 5 PASS / 1 PASS |
| Base / HTTPS / respuesta / opciones / cabeceras | 55 / 55 / 165 / 130 / 145 PASS |
| Herramientas / paquetes CLI | 27 / 17 PASS |
| Python oráculos / empaquetado | 8 / 5 PASS |
| Formato / Clippy / separación | Exit 0 |

Las **25 etapas** terminaron exit 0, sin timeout, con el mismo CLI congelado. Las pruebas focalizadas del servidor se repitieron dentro de esa corrida. La compilación de tests Rust incluye dos pruebas VM nuevas de listener y una de tipado semántico. La prueba adicional de empaquetado rechaza binarios cuya versión no coincide con VERSION. Quedan avisos Cargo de manifiestos/dependencias no utilizadas preservados; no errores de Clippy.

Catálogo: **584 = 174 PASS, 0 FAIL, 39 NO SOPORTADO, 42 NO APLICA, 329 NO EJECUTADO**. Sólo tres casillas nuevas desde 0011: `15.002 TCP server`, `15.004 Accept`, `30.008 TCP server`. No se marca HTTP servidor, syscalls/FFI públicas, DNS/UDP, 1000 conexiones ni benchmarks como aprobados. Las 45 cargas de fuzz también están en las 300 ejecuciones Torture; no sumar como cobertura independiente.

La evidencia original se conserva en `resultados-servidor-tcp-0012/`, con fuentes exactas, resultados JSON y hashes CLI, stdout/stderr, transcripciones de peers, entorno, orquestación y manifiesto SHA-256. Se excluyen binarios/IR nativo generado, caches y certificados temporales. HTTP (`red.nv` y runtime nativo), los archivos de migración legacy y todas las dependencias externas de Cargo.lock son idénticos a 0011; sólo avanzan los 16 paquetes locales y Socket2 pasa a dependencia directa sin cambiar su versión fijada.

La batería usa **programas servidor LÚMEN con clientes Python independientes**, no un servidor Python atribuido al lenguaje. Cada cliente envía y comprueba bytes exactos, EOF y cierre. IPv4/IPv6 prueban dos listeners distintos, puerto efímero/ocupado, alias en contenedores, errores de tipo/arity/rango/plazo, aceptación sin clientes, conexiones válidas después de cerrar listener, identidad y transferencia por hilos/canales. La fuente usa la sintaxis real `intentar`, no un método `.unwrap()` inexistente.

La presión sin imports conserva 100 conexiones aceptadas y 32 listeners en listas/estructuras, cierra la escucha principal y genera 51200 textos temporales; después verifica 400 bytes de eco, las 32 consultas de puerto y 132 cierres. GC nativo se fuerza con umbral 64 KiB y se exige evidencia de recolecciones con formatos estrictos; los peers deben conservar los 100 payloads/EOF exactos. No es benchmark ni prueba de memoria global acotada.

El core C comprueba referencias detached/adopt entre heaps, liberación al último enlace, 64 ciclos de finalización/rebind sin close manual, FD_CLOEXEC vía fork/exec y O_NONBLOCK tanto del listener como de la conexión aceptada. La contención ejecuta pthread real, observa mutex adquirido y comprueba close/port ocupados y accept de 20 ms (menos de 500 ms); el holder expira a 1000 ms y se hace join. VM incluye una prueba equivalente de mutex real y otra de vida/identidad/bind/accept.

El runner usa PTY sólo para que los puertos impresos se entreguen con line-buffering; no cambia sockets, payloads ni deadlines. Stderr se captura en archivo para evitar bloquear por miles de trazas GC. ASan/UBSan usa `detect_leaks=0`: no se declara ausencia universal de fugas, ni se ejecutó ThreadSanitizer.

## Fallos preservados y correcciones

- Smoke C inicial: faltaba la declaración de accept4 por no habilitar `_GNU_SOURCE` antes de headers libc. Se corrigió al principio del runtime Linux; no se reemplazó por accept+fcntl con ventana de herencia. Evidencia del CLI inicial separada.
- Primera fuente de pruebas usaba `.unwrap()` (no es sintaxis del lenguaje). Se conservó el fallo y se corrigió el harness a `intentar` sin reducir casos/cargas.
- Prueba sin imports detectó tipado semántico incompleto de los ocho intrínsecos nuevos: se añadieron sus resultados reales a sema y al inventario IR, y regresión unitaria. No se evadió agregando imports a esa prueba.
- Pasada 596 PASS/27 FAIL: operaciones, stdout y los 100 peers sí eran correctos, pero el checker esperaba otro formato de log GC. Se conservó completa y se usó el formato estricto real de ambos recolectores, igual que en 0011. No se tolera stderr arbitrario.

## Límites y siguiente incremento

Linux loopback validado; no afirmar Windows/macOS, CI remoto ni exposición segura a Internet. Sin DNS/TLS, pool de workers, event loop, admisión global de conexiones/RAM, HTTP/WebSockets/SSE/QUIC o UDP. NUL dinámico general sigue pendiente; los datos TCP son listas de bytes. OOM/1 GB/una hora y fuzz prolongado requieren entorno dedicado. Swap de 2 GiB permitido para compilación, no garantía de memoria del lenguaje. Clases/interfaces/GUI siguen diferidas.

**HTTP servidor mínimo será el incremento siguiente**, con contrato de parsing/tamaños/deadlines y cierre antes de código. Ni los prototipos legacy ni `stdlib/servidor.nv` son prueba de un servidor HTTP terminado. La regresión técnica está completa. El sellado y las cargas Drive se registran después en los índices vivos; este informe no supone por sí solo una subida ni incluye IDs/hashes de un ZIP futuro. No hay autorreferencias dentro del snapshot.
