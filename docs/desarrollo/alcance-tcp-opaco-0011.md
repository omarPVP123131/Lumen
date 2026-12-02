# Alcance 0011 — cliente TCP con recurso opaco

Estado: abierto; ajuste de literales U+0000 en `ajuste-literales-nul-0011.md`, posterior al snapshot inmutable 0010; VERSION 3.100.0. Servidores TCP/HTTP siguen en incrementos posteriores.

## API y contrato previo al código

Módulo aditivo `tcp.nv`, español/inglés. Builtins nuevos separados de los prototipos históricos de `red.nv`; no alterar HTTP ni fingir que conectar y descartar el socket es un cliente útil.

- `conectar(ip, puerto, plazo_ms=10000)` / `connect`: resultado de recurso TCP opaco administrado o error de texto. IP **numérica IPv4 o IPv6**, sin DNS implícito; puerto 1..65535 y plazo 1..300000 ms. DNS con cancelación no se promete en este bloque.
- `enviar(conexion, bytes, plazo_ms=10000)` / `send`: lista de enteros 0..255, longitud 0..65536; devuelve cantidad **realmente enviada**, posiblemente parcial. Un éxito positivo no significa que el peer la haya consumido; el caller continúa con el resto. Lista vacía valida el recurso abierto y devuelve cero, sin acceso de red.
- `recibir(conexion, max_bytes=65536, plazo_ms=10000)` / `receive`: devuelve 1..max_bytes bytes disponibles; lista vacía significa EOF ordenado, no timeout. max_bytes 1..65536. No esperar tamaño exacto ni convertir datos binarios en texto.
- `cerrar(conexion)` / `close`: cierre idempotente compartido por todos los alias, devuelve éxito booleano. Ningún socket/puntero/descriptor público ni conversión a entero. Operación concurrente activa: error `TCP_OCUPADA`, no espera indefinida.

El recurso es un valor runtime no construible por literales; sus wrappers usan `cualquiera` mientras el lenguaje no tiene tipos nativos nominales opacos. Se valida la etiqueta real en runtime: un entero, estructura o texto que imite su impresión no lo falsifica. Display fijo `<ConexionTCP>`, tipo runtime `conexion_tcp`; no FD ni dirección. Copia/asignación/contenedores/transferencia entre hilos comparten identidad y estado cerrado; no duplican una conexión independiente. Memoria/recurso automáticos: Arc en VM y enlace finalizable GC con core contado entre heaps/hilos en nativos. Cerrar explícitamente es recomendable por la recolección conservadora no inmediata del AOT; no hay `free` público.

## Transporte y límites

Operaciones sin bloqueo del socket y consulta no bloqueante o espera de readiness acotada por un deadline monotónico por llamada, incluidos reintentos EINTR/would-block y espera del lock de operación. Conectar comprueba SO_ERROR; sockets no heredables en exec, sin SIGPIPE al enviar. Errores estables de categoría `TCP_ARGUMENTOS`, `TCP_DIRECCION`, `TCP_CONEXION`, `TCP_PLAZO`, `TCP_IO`, `TCP_CERRADA`, `TCP_OCUPADA` o `TCP_RECURSOS`; no comparar strerror dependiente de plataforma. Sin TLS, framing, datagramas, half-close público, DNS o promesa de entrega exacta.

Validar todos los argumentos antes de efectos de red. Puerto/plazo/tamaño/bytes no se convierten desde decimal, booleano o texto. Los límites por llamada no son una cota global de memoria ni deadline de secuencias arbitrarias de llamadas. Soporte implementado y validado primero en Linux; otras plataformas no se declaran aprobadas.

## Validación y cierre

Fixtures TCP locales independientes en Python: round-trip binario con NUL/255/UTF-8 inválido, lectura parcial y EOF, timeout sin confundir EOF, recuperación después del timeout, rechazo por puerto cerrado, IP/puerto/plazo/tamaño/byte/handle inválidos, alias/cierre/doble cierre/uso tras cierre, peer reset, escritura parcial/backpressure con deadline, transferencia mediante workers/canales, recursos liberados sin close y no herencia de FD. Cinco modos VM/JIT/C/Cranelift/LLVM con oráculos previos y fuentes/transcript conservados. No red externa.

Añadir pruebas unitarias y regresiones durables, sanitizadores C y regresión previa de HTTP/paquetes/Torture/workspace. Corregir fallos antes de sellar 0011/Drive. Snapshots anteriores intactos. Sin declarar ausencia universal de carreras/leaks/SSRF, cancelación absoluta de DNS o seguridad global del runtime. Clases/interfaces/GUI diferidas.
