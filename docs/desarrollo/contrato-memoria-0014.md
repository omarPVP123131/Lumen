# 0014 — contrato de comportamiento y auditoría de memoria

Contrato escrito tras inspeccionar sema/IR/runtimes, **antes de corregirlos**. Alcance: estabilizar mecanismos actuales, sin convertir anotaciones incompletas en garantías de ownership. Oráculos de pruebas se fijan antes de ejecutar; un fallo se conserva antes de reparar.

## 1. Valor y copia observable

- Escalares y texto tienen semántica de valor. Listas, estructuras, tuplas, enums, opciones/resultados y mapas deben conservar independencia observable al copiar/asignar, pasar por valor, retornar o extraer datos para un binding por valor. La copia puede ser profunda o COW, siempre que una mutación no cambie el original ni otra copia.
- Dos campos que reciben la misma lista por valor no pasan a ser alias mutables de esa lista. Mutar una hoja anidada debe reconstruir o aislar el camino correspondiente.
- Copiar una closure de **la misma instancia** conserva su entorno administrado y su estado compartido entre esas copias; fabricar dos closures produce dos entornos. Capturar una variable toma un snapshot inicial, no un préstamo vivo del slot exterior. Capturar a través de un parámetro prestado debe tomar su valor resuelto, no dejar una dirección al frame que desaparece. Celdas de entorno privadas no son punteros públicos.
- Recursos opacos TCP/escucha conservan identidad/cierre compartidos incluso dentro de compuestos copiados o enviados a otro heap: copiar el valor administrado no duplica el socket del SO. La liberación del último enlace es automática; el cierre explícito del recurso es una operación de I/O, no liberación manual de memoria.

## 2. Referencia mutable actual

`prestado mut T` / `borrowed mut T` en parámetros de función nombrada, con argumento variable simple: acceso mutable al **mismo lugar** del llamador durante la llamada, incluidas delegaciones. Dos parámetros que reciben la misma variable deben ver inmediatamente las escrituras del otro; no se aceptan dos snapshots con "último write-back gana". La evaluación es secuencial, no una exclusividad al estilo Rust que el frontend no comprueba.

Las lecturas del mismo lugar accesible por otra ruta legítima (p. ej. variable global visible) deben observar las escrituras efectuadas mediante la referencia, no esperar al retorno. Una copia por valor extraída antes o durante la llamada no se convierte por ello en referencia mutable.

Las mutaciones ya confirmadas sobreviven al retorno normal, `intentar expresion` sobre un resultado error y propagación/captura de excepción. No rollback de datos. Una escritura que falla antes de confirmarse no altera la hoja. Shadowing y reutilización de scopes no deben dirigir una referencia al binding equivocado. La referencia de implementación no es un valor libre que el usuario pueda fabricar/devolver como puntero público.

## 3. Compatibilidad, no garantías inventadas

- `prestado T` / `borrowed T` sin `mut` se baja actualmente por valor; no implementa una vista de sólo lectura con chequeo transitivo de mutabilidad. La documentación no lo llamará garantía de inmutabilidad. Modificar su copia local no debe afectar al llamador.
- `dueno T` / `owner T` es una anotación sintáctica heredada: el frontend actual no mantiene estado "movido", no invalida al emisor y no implementa tipos lineales. Debe comportarse de forma compatible con el paso por valor actual, no simular exclusividad. La grafía `dueno` no se aprueba como terminología final ni se sustituye mecánicamente.
- La transferencia existente por workers/canales copia/traslada valores administrados entre contextos; no equivale a un `move` estático que prohíba reutilizar el binding del emisor. Los compuestos ordinarios se aíslan; closures compartidas entre hilos, préstamos que crucen hilos, vida estructurada de tareas y variantes no cubiertas siguen pendientes concretas, no descartadas del lenguaje.
- Préstamos de proyecciones `obj.campo`, `lista[i]`, expresiones/defaults, funciones indirectas/closures como receptor de parámetros prestados y exclusividad estática no se habilitan silenciosamente. La compatibilidad W060 de proyecciones por valor se conserva; no presentarla como préstamo efectivo.

**Pendiente de diseño de producto:** sintaxis y política definitivas de transferencia explícita con invalidación, referencias inmutables/mutables con chequeos estáticos y migración de las anotaciones heredadas. Implementarlo sería capacidad nueva o cambio incompatible; esta corrección no puede declarar terminado ese modelo ni retirarlo del alcance aprobado. No añadir palabras clave ni romper programas existentes sin esa decisión.

## 4. Vida y gestión automática

La vida de valores administrados no depende de un `free` público. Retornos, closures escapadas, errores y transferencia a workers deben conservar valores vivos y no retener direcciones de stacks abandonados. Los detalles GC/Arc/COW son internos; recolectar temporales no puede modificar valores vivos. No se promete un momento universal de liberación ni que todos los ciclos sean recolectables: presión acotada y ASan sin leak detector no prueban ausencia universal de fugas.

## 5. Verificación y presupuesto

Batería de oráculos explícitos: copia anidada/listas en dos campos, parámetros/retornos/resultados/enums/tuplas/mapas, alias de préstamos repetidos y delegados, lectura por ruta global, copia aislada desde préstamo, excepciones/propagación, capturas y closures escapadas, compatibilidad de anotaciones, hilos/canales y recursos opacos. Se conservan diferencias por motor aunque VM coincida con alguno.

Cinco motores Linux. Normal: subproceso acotado 60 s ejecución / 180 s compilación, sin permitir procesos huérfanos; no cargas externas. Presión adicional: hasta 4096 iteraciones de temporales con listas de hasta 128 elementos y closures vivas, y hasta 8 workers/casos de transferencia por programa; GC nativo con umbral 64 KiB, oráculos exactos y trazas estrictas. Los presupuestos de las suites anteriores se mantienen independientes.

C ASan/UBSan: ejecución 90 s, detector de leaks apagado; fake stack activo cuando proceda, sin esconder fallos del recolector. Después, regresión completa 0013 más batería nueva, formato/Clippy/separación, empaquetado, auditoría y evidencia con el mismo CLI congelado. Snapshot 0014/Drive sólo al pasar; no CI remoto, otras plataformas, ThreadSanitizer, OOM/1 GB/una hora o certificación de toda memoria del lenguaje.

## 6. Terminología bilingüe y operación observable

La explicación usa **propiedad**, **copia por valor**, **préstamo mutable**, **captura**, **entorno** y **transferencia entre contextos**. Para `closure`, «función con entorno» evita confundirla con el cierre de un socket. Se conserva el término técnico cuando ayuda a localizar la implementación. No se propone una traducción nueva palabra por palabra ni se renombra sintaxis en esta corrección.

| Operación actual | Qué conserva/comparte | Uso posterior del origen |
|---|---|---|
| Asignación, argumento/retorno por valor; `owner` heredado | Valor independiente de compuestos ordinarios | Permitido; no hay estado «movido» |
| Parámetro `prestado` sin `mut` / `borrowed` | Copia por valor compatible; no vista inmutable verificada | Permitido |
| Parámetro `prestado mut` / `borrowed mut` y variable simple | El mismo lugar durante la llamada nombrada; alias repetidos permitidos | Permitido; recibe las escrituras confirmadas |
| Creación de función con entorno | Snapshot del valor resuelto al capturar | Permitido; mutar el origen no cambia ese snapshot |
| Copia de la misma función con entorno | La misma instancia de entorno y su estado | Permitido; ambas copias ven el estado de esa instancia |
| Envío/retorno de un compuesto ordinario por hilo/canal | Valor administrado aislado en el receptor | Permitido; no se comprueba invalidación estática |
| Copia/transferencia de un recurso TCP opaco | Identidad del recurso y estado de cierre compartidos | Permitido, sujeto al cierre/deadline del recurso |

«Transferencia explícita con invalidación» se reserva para la capacidad futura cuyo diagnóstico y migración aún deben diseñarse. `enviar` un valor a un canal es explícito como operación de concurrencia, pero no demuestra propiedad exclusiva ni permite describirlo como esa capacidad futura. Los sinónimos de sintaxis españoles/ingleses existentes se mantienen, sin escoger `dueno` como denominación final del concepto.
