# Avance 0011 — cliente TCP opaco

**Estado: implementado y verificado localmente en Linux, pero incremento aún abierto y NO sellado.** VERSION sigue en **3.100.0**. La última revisión inmutable en Drive es 0010. No se han modificado snapshots anteriores ni se ha anunciado un release.

## Implementación

- Módulo aditivo `stdlib/tcp.nv`: `conectar/connect`, `enviar/send`, `recibir/receive`, `cerrar/close`.
- Recurso genuino `Value::Tcp`, compartido mediante Arc en VM/JIT. Los nativos usan una etiqueta `T_TCP` y enlaces GC con un core contado atómicamente entre heaps/hilos; el descriptor no vive en un entero LÚMEN.
- IP numérica IPv4/IPv6, sin DNS. Puerto 1..65535; plazo por operación 1..300000 ms. Envío/recepción binaria de hasta 65536 bytes por llamada, envío parcial explícito, EOF distinto de timeout y cierre compartido/idempotente.
- Validación estricta de tipos/rangos. Operaciones de socket no bloqueantes; deadline monotónico incluye los reintentos y la adquisición del lock. Cerrar durante una operación activa devuelve `TCP_OCUPADA`.
- Display fijo `<ConexionTCP>` y tipo runtime `conexion_tcp`, sin FD, direcciones de memoria ni `free` público. Los wrappers usan `cualquiera`: no se afirma que se haya añadido un tipo nominal opaco al sistema de tipos.
- Sin TLS, framing, servidores, half-close público o cancelación de DNS. Implementación C TCP Linux; otros targets no se presentan como aprobados.

Contrato previo: [alcance-tcp-opaco-0011.md](alcance-tcp-opaco-0011.md). Ajuste acotado de texto no soportado: [ajuste-literales-nul-0011.md](ajuste-literales-nul-0011.md).

## Resultados finales disponibles de esta continuación

| Validación | Resultado |
|---|---:|
| TCP: 64 comprobaciones de ejecución + 1 rechazo frontend, por 5 modos | **325 PASS / 0 FAIL** |
| TCP C con ASan/UBSan, `-O1`, sin detección de leaks | **65 PASS / 0 FAIL** |
| Core C: vida de enlaces GC/desacoplados, lock ocupado, no bloqueo al vencer plazo, cierre automático al liberar el último enlace, no herencia tras exec | **1 unittest PASS**, con dos subcasos (normal y ASan/UBSan) |
| `cargo test --workspace -j1` posterior al ajuste NUL | **1304 PASS / 0 FAIL / 0 ignoradas**, 53 grupos |
| Corpus frontend 0010 tras E096 | **108 PASS / 0 FAIL** (100 sólo robustez, 8 oráculos conocidos) |
| Opciones HTTP / compatibilidad local en cinco modos | **130 PASS / 0 FAIL** |
| Empaquetado estándar | **4 unittest PASS** |
| rustfmt / Clippy workspace todos los targets Rust / separación | exit **0 / 0 / 0** |

Clippy exit 0 no significa ausencia de avisos de manifiestos: persisten avisos de dependencias no usadas. El unittest del core contiene dos compilaciones y ejecuciones, no dos casos unittest independientes. El corpus frontend no es una prueba semántica completa de sus 100 entradas aleatorias.

El fixture TCP es un servidor **Python independiente**, sólo loopback, con transcripciones hexadecimales. Se cubrieron NUL/255/UTF-8 inválido como **bytes**, envíos/lecturas parciales, EOF repetido, timeout y recuperación, rechazo de conexión, argumentos inválidos, suplantación de recurso, alias en contenedores, doble cierre/uso tras cierre, reset del peer, backpressure, IPv6, creación y cierre desde workers y transporte por canales. La identidad se mantiene tras cruzar heaps, sin convertir el recurso en texto o entero.

La prueba interna de core comprueba la finalización de enlaces durante shutdown del heap, mientras otro enlace desacoplado retiene el recurso y tras su adopción. **No exige ni promete recolección conservadora inmediata**, ni demuestra ausencia universal de leaks/carreras. La prueba de no herencia hace fork/exec del harness y comprueba EBADF; también verifica CLOEXEC y O_NONBLOCK.

## Fallos originales conservados, no reinterpretados

1. **IP textual con U+0000**: batería adicional original **322 PASS / 3 FAIL**. VM/JIT rechazaban la IP; C/Cranelift/LLVM truncaban el literal y conectaban al prefijo. Se corrigió el frontend común: los literales ordinarios/interpolados con U+0000 ahora producen **E096 antes de cualquier ejecución o artefacto**. El caso negativo exige no ejecutar una impresión centinela y no generar binario; no se acepta una conexión o un error de transporte como sustituto. Cero continúa siendo válido en listas de bytes. El rechazo se alinea con la exclusión previa del soporte general de NUL en texto; no agrega strings binarios ni garantiza las rutas dinámicas de texto no soportado.
2. **Entorno**: primer `cargo test --workspace -j1` fue terminado por **SIGKILL** al compilar cranelift-codegen. No es PASS. Se activaron **2 GiB de swap**, autorizados por el usuario, y la repetición preajuste pasó 1303 pruebas; la posterior al ajuste pasó 1304. La repetición completa se verificó al salir el proceso, no leyendo un log parcial.
3. **Compilación instrumentada**: primer intento `-O3` agotó el límite de compilación de 120 s y dejó un cc huérfano, que se terminó. El runner ahora elimina el grupo completo en timeout. Una compilación `-O1` bajo concurrencia volvió a agotar 120 s; ambos FAIL/TIMEOUT se conservan. La pasada final se hizo **en serie**, `-O1`, con límite de compilación explícito de **300 s**, independiente de los deadlines TCP y del límite de ejecución de **30 s**. No se amplió un plazo de red ni se redujo la carga de backpressure para convertirlo en pase.
4. Las tres primeras revisiones del fixture tenían errores del propio test: usaban `no/y` en vez de `!/&&`, confundían el límite exclusivo de una rodaja y llamaban `agregar` sin el receptor mutable. Se conservaron sus diagnósticos; no son fallos adicionales atribuidos al producto. El fixture corregido maneja los envíos parciales y acumula correctamente los trozos recibidos.

## Evidencia y reproducción

Directorio durable: [resultados-tcp-opaco-0011/](resultados-tcp-opaco-0011/README.md). Contiene las fuentes exactas generadas, resultados JSON, transcripciones, logs de workspace/calidad, versiones/hash del CLI y los intentos originales. No contiene ejecutables, objetos, caches, swap o fuentes C temporales.

```sh
cargo build -p lumen-cli -j1
python3 tests/red/verificar_tcp_opaco.py --lumen target/debug/lumen --out /ruta/fuera/del/repo/tcp
python3 tests/red/verificar_tcp_opaco.py --lumen target/debug/lumen --out /ruta/fuera/del/repo/tcp-asan --modes c --sanitize --build-timeout 300
python3 -m unittest discover -s tests/red -p test_tcp_runtime.py -v
cargo test --workspace -j1
```

Los puertos locales se asignan dinámicamente; cada ejecución persiste sus fuentes y hashes. Los nombres VM/JIT/C/rust/llvm del runner corresponden a VM, JIT, backend C, Cranelift AOT y LLVM. El CLI se congeló antes de los fixtures para evitar relink por unificación de features de Cargo.

## Pendientes antes de cerrar 0011

- Repetir **Torture completo, fuzz generado/cargas y la batería previa completa de compatibilidad HTTP/TLS/herramientas/paquetes** sobre el CLI final, además de los subconjuntos ya ejecutados. No heredar automáticamente los PASS de 0010 como resultados de 0011.
- Completar revisión dirigida de GC bajo presión y contención real de operaciones TCP entre workers, además del harness determinista de lock ocupado ya ejecutado.
- Auditar la transición de los prototipos históricos de `red.nv` al módulo nuevo sin presentarlos como equivalentes. Servidores siguen pendientes de su propio alcance.
- Actualizar matriz/catalogo con estados y evidencia concreta; no contar este trabajo aún como certificación de todas las celdas TCP/red del catálogo.
- Sólo tras estas verificaciones: reporte de cierre, snapshot inmutable 0011, manifiesto, subida/verificación Drive y actualización de índices. **No se ha hecho todavía.**

No se avanzó a servidores, clases/interfaces o GUI. No se declara portabilidad validada fuera de Linux, seguridad de bytecode hostil, libertad universal de carreras/leaks, límite global de RAM o fiabilidad de una red externa.
