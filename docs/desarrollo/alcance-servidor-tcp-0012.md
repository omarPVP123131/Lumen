# 0012 — Servidor TCP opaco: alcance antes de código

Estado: **implementado y validado localmente; cierre técnico en `reporte-servidor-tcp-0012.md`**. Continúa después del cierre inmutable `3.100.0-dev.0011-tcp-opaco`. Por indicación del usuario, este incremento sube VERSION y workspace a **3.101.0**; se distinguirá la versión del producto de la revisión de snapshot (0012). Los snapshots anteriores conservan sus versiones. No se reabre ni modifica el ZIP 0011.

## Objetivo acotado

Completar el mecanismo servidor TCP real en Linux y cinco motores: crear una escucha explícita, conocer su puerto local, aceptar conexiones con deadline y cerrar. Las conexiones aceptadas serán el mismo recurso `ConexionTCP` de 0011, reutilizando envío/recepción binarios, cierre compartido y finalización automática. No se introducen descriptores numéricos, punteros, callbacks arbitrarios ni liberación manual.

El listener tendrá identidad opaca propia `EscuchaTCP`; no será un singleton global. Varias escuchas y conexiones podrán coexistir y cerrarse de forma independiente. Las copias del listener compartirán identidad/estado; cerrar una cierra la escucha para todas, sin cerrar las conexiones ya aceptadas.

## API propuesta para implementar

El módulo público es `tcp.nv`, con interfaz español/inglés y resultados explícitos. Los nombres siguientes son los exportados al importar `tcp`; dentro del archivo stdlib se escriben sin prefijo `tcp_`, que añade el cargador:

- `tcp_escuchar(direccion, puerto, pendientes=16)` / `tcp_listen(...)`: resultado con EscuchaTCP.
- `tcp_puerto_local(escucha)` / `tcp_local_port(...)`: resultado con puerto local, útil para puerto 0.
- `tcp_aceptar(escucha, plazo_ms=10000)` / `tcp_accept(...)`: resultado con ConexionTCP.
- `tcp_cerrar_escucha(escucha)` / `tcp_close_listener(...)`: resultado de cierre idempotente.

Los nombres internos serán nuevos y distintos de los diez intrínsecos retirados con E097. Por ejemplo: `__tcp_crear_escucha` / `__tcp_listener_open`, `__tcp_puerto_local` / `__tcp_listener_port`, `__tcp_aceptar_conexion` / `__tcp_listener_accept`, `__tcp_cerrar_escucha` / `__tcp_listener_close`. Los nombres históricos continúan rechazados en modo estándar; no se rehabilitan por conveniencia.

Se mantendrá intacto el contrato cliente de 0011 y sus alias. La API definitiva sólo podrá desviarse de este plan con un ajuste documentado antes de ese cambio.

## Validación y límites

- Direcciones IPv4/IPv6 numéricas, sin DNS. Bind explícito: sin exposición externa predeterminada ni resolución automática. Las pruebas usan loopback.
- Puerto entero 0–65535. El 0 solicita asignación efímera del sistema; el puerto efectivo se consulta sin exponer FD. No se certifican permisos de puertos privilegiados.
- Backlog entero 1–128; es una solicitud acotada al SO, no una promesa de cola exacta ni límite global de clientes activos.
- Aceptación no bloqueante con deadline 1–300000 ms, predeterminado 10000, incluido mutex. Aceptación sin clientes devuelve `TCP_PLAZO`, no EOF.
- Operaciones sobre escucha cerrada devuelven `TCP_CERRADA`; cierre simultáneo con aceptación activa devuelve `TCP_OCUPADA`, sin esperar indefinidamente. No se promete cancelación instantánea de accept por cierre concurrente.
- Errores de argumentos, dirección, escucha/bind, plazo, I/O y recursos explícitos; sin panic/abort por entrada ordinaria inválida. Bind/listen fallido devuelve `TCP_ESCUCHA` en todos los motores. IPv6 usa sólo IPv6 para no introducir diferencias dual-stack entre plataformas.
- Sockets aceptados no bloqueantes y CLOEXEC, con la misma política de deadlines/errores de ConexionTCP. Fallos intermedios de creación/adopción liberan sus recursos internos.
- Memoria y cierre automáticos al desaparecer las últimas referencias, sin prometer GC inmediato; cierre explícito recomendado para vida del recurso, no liberación manual de memoria.

El core nativo puede reutilizar internamente el contenedor refcount/mutex de descriptor de 0011, pero las etiquetas de valor listener/conexión serán distintas y verificadas estrictamente. La reutilización interna no permite tratar un listener como stream.

## Implementación prevista

1. Variante/identidad EscuchaTCP en valor VM; recurso Rust sincronizado sin tabla global de FD públicos. Implementar bind/listen/accept/port/close y prueba interna de contención real.
2. Recurso nativo listener separado, con refcount/finalización y transporte detached siguiendo el contrato de 0011; cambios mínimos al GC y a la representación de valores. Probar vida entre heaps y cerrar sólo al último propietario.
3. Dispatch y tipos AOT C/Rust/LLVM y módulo bilingüe. No hacer pasar una operación por otra ni devolver valores simulados en backends incompletos.
4. Batería Python independiente que actúe como cliente contra un programa servidor LÚMEN, con protocolo binario y deadlines. Conservar fuentes exactas, stdout/stderr, transcripciones de peer y hash CLI.
5. Regresión completa, informe, matriz sólo en casillas justificadas, sellado/subida/verificación Drive en revisión propia.

## Aceptación antes de cerrar

- Cinco motores: dos listeners independientes; puerto efímero y puerto ocupado; IPv4 y IPv6 loopback cuando esté disponible (registrar cualquier no ejecutado, no inventar PASS).
- Eco binario de bytes 0, 128 y 255 con clientes Python; conexiones aceptadas siguen vivas tras cerrar el listener; EOF distinto de timeout.
- Cierre idempotente/por alias, listener cerrado, tipo/arity/rango inválidos, rechazo de nombres legacy.
- Varias conexiones y presión de GC manteniendo listeners/conexiones en contenedores; prueba de lifetime independiente del comportamiento no determinista del GC.
- Contención real de accept frente a close/segunda operación, con mutex observado y deadlines comprobados; no sólo sleeps que presuman adquisición.
- Core C normal y ASan/UBSan, sin leak claim. CLOEXEC y detached/adopt/finalización dirigidos.
- HTTP cliente anterior, TCP cliente 0011, paquetes, herramientas, base, Torture/fuzz, sanitizadores, formato/Clippy/separación y workspace sin regresiones. Fallos conservados y corregidos antes de avanzar.

## Fuera de 0012

No framework de servidor, HTTP, TLS, WebSockets/SSE/QUIC, UDP, DNS, balanceo, event loop, pool de workers o admisión global de memoria/conexiones. Los usuarios podrán componer bucles/hilos de alto nivel sólo dentro de las capacidades existentes; esta entrega no certifica concurrencia arbitraria. HTTP mínimo llegará después en incremento propio, con parsing/tamaños/plazos/semántica de cierre definidos antes de escribir código.

No cambiar clases/interfaces/GUI ni ampliar FFI. No declarar otras plataformas, CI remoto, fuzz prolongado, OOM/1 GB/una hora ni seguridad de exposición pública como ya validados. Los prototipos legacy permanecen archivados, no son la implementación de este alcance.
