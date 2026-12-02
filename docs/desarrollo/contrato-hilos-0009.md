# Hilos, tareas nombradas, canales y mutex — alcance 0009

VERSION sigue en **3.100.0**. Este bloque prueba y corrige una parte concreta de la concurrencia existente, no declara cerrado todo async/await ni todos los modelos del archivo histórico `concurrencia.nv`.

## Módulo público acotado

`stdlib/hilos.nv` reúne los wrappers ES/EN existentes de hilos, tareas nombradas, canales, mutex y dormir, sin importar los otros modelos. Es aditivo; no se elimina ni se rebautiza `concurrencia.nv`. Importar este último completo todavía arrastra builtins que Cranelift/LLVM rechazan: su cierre general permanece pendiente.

```text
importar hilos;
funcion entero doble(entero n) {retornar n*2;}
sea h=hilos_thread_spawn1("doble",21);
imprimir(hilos_hilo_esperar(h));
sea t=hilos_tarea_lanzar1("doble",22);
imprimir(hilos_task_await(t));
```

API del módulo:

- `hilo_lanzar` / `thread_spawn`: nombre de función + cinco argumentos; variantes `hilo_lanzar1` / `thread_spawn1` para uno.
- `hilo_esperar` / `thread_join`: recoger una vez el resultado de un hilo creado por el llamador.
- `tarea_lanzar` / `task_spawn`: nombre + dos argumentos; variantes `tarea_lanzar1` / `task_spawn1`; `tarea_esperar` / `task_await` para recoger el resultado.
- `canal_nuevo` / `channel_new`, `canal_enviar` / `channel_send`, `canal_recibir` / `channel_recv`.
- `mutex_nuevo` / `mutex_new`, `mutex_bloquear` / `mutex_lock`: ejecutar función nombrada con un argumento bajo el cerrojo.
- `dormir` / `sleep`: wrapper existente; no usado como oráculo de sincronización.

Con `importar hilos;`, usar el prefijo público `hilos_` como en el ejemplo. Las pruebas específicas de runtime llaman los builtins para aislar el motor; una prueba adicional recorre el módulo público y ambos idiomas. No se afirma que los wrappers `cualquiera` sean un sistema de generics/concurrencia tipada nuevo.

Los handles son **valores administrados de runtime**, no direcciones públicas. No fabricar IDs, imprimir su representación como contrato, hacer aritmética con ellos o intercambiar handles de hilo y tarea. Las representaciones existentes difieren entre motores; este incremento no inventa un nuevo tipo opaco público para ellos. TCP opaco se hará aparte.

## Comportamientos comprobados

### Hilos/tareas y valores

- Workers nombrados reciben argumentos por valor, con copia/aislamiento de los compuestos probados; una estructura con texto y lista puede volver por join sin depender del heap ya destruido del worker.
- Las tareas nombradas en VM comparten el registro de canales y mutexes con el contexto que las lanzó, igual que los hilos de este bloque y los AOT. Variables/argumentos ordinarios no se convierten por ello en memoria mutable compartida.
- El nombre del worker en C se copia antes de iniciar el hilo para no depender de la vida de un string del padre.
- Un join consume su handle. Intercalar joins y nuevos spawns no debe reutilizar el ID de un hilo todavía vivo. VM usa contador monótono, no el tamaño del mapa restante; nativo reclama el join bajo cerrojo y evita consumirlo dos veces.
- Un error runtime no atrapado en el worker se recoge como **valor `error(texto)`**, como ya hacía VM, sin terminar el proceso entero. Un resultado `error` explícito sigue siendo un valor de error.
- La frontera nativa de worker/callback no consume uno de los 64 handlers de usuario ni hereda el try del llamador.

### Canales

- Recibir bloquea si el canal está vacío; enviar puede despertar al consumidor. No hay API de cierre/EOF/timeout de canal añadida aquí.
- La cola FIFO y la copia se prueban con una estructura anidada y Unicode; modificar el origen tras enviar o el resultado tras recibir no altera la otra copia.
- Varios consumidores pueden esperar el mismo canal sin que uno reciba un falso «canal no encontrado». VM serializa la espera por canal, liberando el registro global antes del bloqueo; el envío no necesita el candado del receptor.
- Cuatro productores × 32 mensajes: cantidad y suma esperadas independientemente. Dos consumidores: suman 30 sin asumir cuál recibe 10 o 20. No equivale a probar todas las intercalaciones, fairness o exact-once bajo toda condición de fallo.
- Canales creados dentro de 16 workers se pueden usar desde el padre. En nativo, registro y consulta están sincronizados y la publicación ocurre después de inicializar el canal/mutex.

### Mutex y callbacks

- El callback mantiene el cerrojo durante su ejecución y lo libera al completar o fallar. Una prueba Rust espera una señal de entrada del callback, comprueba `try_lock` mientras este está bloqueado en otro canal, le permite terminar y vuelve a comprobar la liberación después de su error. No usa un sleep como prueba de exclusión.
- Se prueban callbacks anidados bajo **mutexes distintos**, error interno recogido como resultado y continuidad del try exterior. Un mutex no es reentrante: adquirir el mismo desde su callback puede bloquear indefinidamente; no se añade detector de deadlock.
- El staging de argumentos, estado de error, pila y traza del contexto exterior se restauran al volver del callback nativo. La salida del callback síncrono se incorpora también al buffer/echo de VM.
- Los nombres de callback suministrados por parámetro o expresión fuerzan ABI boxed conservador; no se especializan firmas integer/float basándose en la ausencia de llamadas directas. C comparte el análisis con Cranelift/LLVM. Los nombres literales conservan las optimizaciones no relacionadas cuando el análisis puede demostrarlo.

## Recursos y configuración de prueba

Torture normal mantiene CPU 30 s, memoria virtual 768 MiB, archivo 32 MiB y timeout 35 s por subproceso. Desde 0009 declara **`MALLOC_ARENA_MAX=2`** para compilar/ejecutar con el runner común. Es configuración de QA, no cambio del allocator público del lenguaje ni garantía global de RAM.

La repetición sin ese ajuste obtuvo dos fallos entre 500 ejecuciones: en Cranelift, lanzar 16 workers que crean canales podía agotar el espacio virtual por las reservas de arenas glibc. Se reprodujo `pthread_create` con error 11 (`EAGAIN`) bajo RLIMIT_AS. Sin RLIMIT_AS no se reprodujo en 100 intentos instrumentados. Se conservan ambos diagnósticos: no se reetiqueta esa ejecución como aprobada ni se sube a escondidas el límite. La pasada configurada se repite completa.

El runtime nativo comprueba el fallo de creación del hilo y libera las copias que no se entregaron; no usa un `pthread_t` sin inicializar. Todavía no hay contrato uniforme completo de fallos de recursos entre VM y AOT. Los registros nativos conservan límites históricos de **256 creaciones** de hilo/tarea y 256 de cada tipo canal/mutex por proceso; no se reciclan los IDs en esta API. VM no comparte esa misma cota. No se prueban aquí agotamiento de esos registros, OOM, asignaciones fallidas de todos los buffers ni memoria/fugas globales. Los callers de estas pruebas recogen todos sus workers.

ASan/UBSan C se ejecuta en proceso separado, sin RLIMIT_AS incompatible con su reserva virtual y con detección de leaks desactivada. No es ThreadSanitizer, no prueba ausencia de carreras y no certifica plataformas distintas de Linux.

## Reproducción

```sh
python3 tests/torture/ejecutar.py --bloque concurrencia --lumen /ruta/lumen --out /tmp/concurrencia
python3 tests/torture/verificar_repeticiones_concurrencia.py --lumen /ruta/lumen --out /tmp/repeticiones --veces 20
python3 tests/torture/verificar_sanitizadores.py --bloque concurrencia --lumen /ruta/lumen --out /tmp/sanitizadores
```

`--veces` admite 1..100. La repetición compila cada nativo una vez y ejecuta cinco programas × cinco modos × 20 veces: 500 ejecuciones, no 500 casillas nuevas. El CLI debe permanecer congelado durante cada pasada.

## Límites pendientes

64/100 hilos, 1000 tareas, millón de operaciones, prioridad/justicia, deadlock/livelock/starvation, cancelación/vida estructurada, deadlines, cierre de canales, errores de recursos uniformes, handles totalmente tipados, closures/prestados transferibles, globals y stdout de workers concurrentes como flujo global uniforme, RWLock/atomics/pools/actores/otros prototipos y sintaxis async/await completa requieren trabajos propios. No se convierten en NO SOPORTADO solo por no ejecutarlos.

Después de este bloque: fuzz y cargas acotadas, luego TCP opaco y servidores TCP/HTTP mínimo. OOM/1 GB/una hora necesitan entorno dedicado; swap permitido no sustituye ese aislamiento. Clases/interfaces/GUI siguen diferidas.
