# Alcance de trabajo 0009 — concurrencia y paridad

Estado: **abierto**, posterior al snapshot inmutable 0008. VERSION 3.100.0.

## Este incremento

Pruebas acotadas de las primitivas ya existentes: hilos nombrados y join; tareas nombradas y await; canales FIFO por valor y mutex con callback. Probar 2/4/8/16 workers, múltiples productores/consumidores, copia de valores compuestos al cruzar hilos, error de worker como resultado, identidad de handles vivos tras joins intercalados y exclusión del callback. Usar wrappers públicos bilingües cuando corresponda y separar las representaciones internas de handles del comportamiento observable. Cada programa tiene oráculo independiente; no asumir orden de scheduling ni usar tiempos como oráculo.

Errores de workers se recogen como `error(texto)` en join/await, como ya hace VM; no deben terminar todo el proceso nativo. Un handle consumido no debe confundirse con otro vivo. Canales y mutexes deben ser compartidos por workers/tareas del mismo proceso; variables y argumentos ordinarios mantienen aislamiento por valor. Un callback protegido debe conservar el cerrojo hasta completar o fallar y liberar después. Estas son correcciones de comportamientos existentes, no una API nueva de memoria compartida.

El módulo aditivo `hilos.nv` expone estos mismos wrappers ES/EN sin arrastrar las otras primitivas de `concurrencia.nv`. Este último se conserva sin quitar funcionalidades, pero importarlo entero en Cranelift/LLVM todavía arrastra builtins no soportados: no se certifica ese módulo completo. Los fixtures de runtime usan las primitivas internas; una prueba separada importa `hilos` y usa sus nombres públicos prefijados. El frontend no debe tipar join/await/recv o un callback como entero/texto fijo cuando pueden devolver estructuras; los receptores compuestos llevan tipo explícito.

## Fuera de esta pasada

No se da por aprobado RWLock, atomics, spinlock, semaphore, pools, actores, streams, supervisores o cluster porque existan nombres/wrappers: varios son prototipos sin implementación uniforme y requieren decisión/cierre separado. Tampoco se certifica aquí el lowering completo de sintaxis async/await, closures transferibles, préstamos entre hilos, cancelación, scheduler justo, detección de deadlock/livelock o ausencia de carreras en todo el runtime.

64/100 threads simultáneos, 1000 tasks, millón de operaciones, OOM/1 GB/una hora y cargas no acotadas requieren presupuesto/aislamiento propio. Los runners normales conservan CPU 30 s, memoria virtual 768 MiB y plazo 35 s por proceso, con `MALLOC_ARENA_MAX=2` explícito para no reservar hasta 64 MiB virtuales por arena glibc contendida; ASan/UBSan tienen su runner separado. No introducir un sleep para convertir una carrera probabilística en un supuesto contrato.

## Orden de cierre

1. Conservar diagnóstico inicial y reproducir divergencias con casos pequeños.
2. Corregir y añadir regresiones permanentes; contrastar cinco motores y validación directa del mutex VM.
3. Repetir workspace, paquetes/herramientas/base/HTTP/TLS, Torture y C ASan/UBSan. Congelar CLI después de los builds/tests para no mezclar hashes por reenlace Cargo.
4. Persistir límites y evidencia; snapshot separado 0009 en Drive solo si todo queda verde. No alterar 0008.
5. Después: fuzz/cargas acotadas, TCP opaco y servidores TCP/HTTP mínimo, en ese orden. Clases/interfaces/GUI diferidas.
