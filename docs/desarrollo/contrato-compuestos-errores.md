# Arrays, textos, ámbitos, préstamos y errores — contrato acotado 0008

VERSION permanece en **3.100.0**. Este incremento estabiliza comportamientos concretos existentes y amplía Torture; no declara completo el modelo de memoria/transferencia ni añade punteros o liberación manual.

## Valores y préstamos comprobados

- Copiar listas y estructuras conserva aislamiento por valor, también al modificar listas dentro de campos anidados. La implementación puede compartir almacenamiento hasta escribir; no se expone esa estrategia como identidad pública.
- Pasar una estructura por valor no permite modificar la del llamador.
- `prestado mut` sobre una **variable simple** permite modificar el valor del llamador y delegar ese mismo préstamo a otra función. Se prueban escalares, listas y estructuras con listas.
- Si una función modifica un argumento prestado y después lanza, **la modificación ya realizada sigue siendo visible**. Atrapar una excepción no hace rollback de datos. Una escritura que falla por índice inválido no se confirma.
- Los write-backs de VM se aplican antes de descartar frames tanto al retornar como al propagar un resultado con `intentar expresion` o al desenrollar una excepción hacia el llamador. Las copias no prestadas conservan su aislamiento.
- **Límite explícito:** pasar directamente `objeto.campo` o `lista[indice]` como argumento prestado no queda habilitado por este bloque. El frontend existente avisa W060 para esos argumentos por valor. Se presta la variable de la estructura completa y se modifica su campo dentro de la función. No se proclama implementado un préstamo de proyección ni una semántica final de transferencia/move.

## Ámbitos y closures

Los bindings internos no pisan los externos y los capturados por una closure pertenecen a su instancia. Las pruebas comprueban el comportamiento existente de snapshot al crear la closure, persistencia de su estado entre llamadas e independencia de instancias. No prueban compartir una closure mutable entre threads.

Salir de un bucle con `romper`/`continuar` debe retirar los ámbitos y manejadores de los bloques que se abandonan, sin retirar los que envuelven el destino. El codegen ya calculaba la salida de scopes; 0008 añade el cálculo compartido de salida de handlers para los tres AOT y el bytecode.

Los estados léxicos de handlers se calculan a partir del IR, no a partir de qué instrucciones alcanzó a emitir un backend. Omitir un `PopHandler` inalcanzable tras un retorno no puede dejar activo un catch en su propio cuerpo.

## Dos mecanismos de error

- `resultado<T,E>`, `exito`/`error` y `intentar expresion` conservan propagación explícita de valores. Un resultado `error` no se convierte automáticamente en excepción.
- `intentar { ... } atrapar(e) { ... }` atrapa errores runtime, como conversión inválida, índice fuera de rango o contador de desplazamiento inválido.
- El propio cuerpo de `atrapar` está **fuera** del manejador consumido; un nuevo error se dirige al manejador exterior o al llamador.
- Un retorno evalúa su expresión exactamente una vez **antes** de descartar sus manejadores. Si esa evaluación falla, el catch que la envuelve aún puede actuar.
- Retornar normalmente, propagar un resultado o abandonar un try mediante un salto no deja manejadores pendientes para llamadas posteriores.
- Hay un límite de **64 manejadores activos simultáneamente por contexto de ejecución**, contando llamadas anidadas. Intentar abrir el 65.º lanza `Demasiados manejadores intentar anidados` hacia un manejador ya existente; no escribe fuera del array de runtime ni consume un frame ficticio. No equivale a un límite de 64 iteraciones de un try: 100 aperturas/cierres sucesivos se prueban expresamente.

## Textos y cargas ejecutadas

Pruebas específicas:

- Lista de 1000 enteros, crecimiento a 1001, lectura/escritura, suma con oráculo aritmético y copia independiente.
- Listas de strings/estructuras y estructuras con listas anidadas, incluyendo cambios de hojas.
- Índices negativos, extremos i64 y fuera de rango; lectura/escritura sobre lista vacía; continuidad tras el error.
- Unicode con `é`, `ñ` y `🚀`: longitud por escalares Unicode en estas APIs, prefijos/subcadena, búsqueda, reemplazo, inversión y split con piezas vacías. No se afirma segmentación por grafemas.
- Strings ASCII de **1024 y 1048576 bytes** construidos por duplicación, sin imprimir el contenido completo; copia y concatenación mantienen el origen.
- 1000 concatenaciones Unicode y 1000 temporales de texto. Join se prueba como una función LÚMEN implementada en el fixture; **no** como una nueva API stdlib.
- Shadowing, closures, resultados explícitos, excepciones repetidas/anidadas, retorno dentro de try, error en la expresión de retorno, error dentro del catch, límites de handlers y mutaciones prestadas anteriores al error.

- Raíces vivas de una función: string, estructura con lista y closure conservados entre 2000 asignaciones por llamada, dos llamadas con oráculo exacto. En C sanitizado se baja el umbral GC a 65536 bytes y se exige que haya recolecciones registradas; ASan mantiene activo `detect_stack_use_after_return=1`.

El escáner conservador C consulta el mapa de envenenamiento de ASan antes de leer cada palabra, usa el stack real para determinar los límites y visita los frames vivos del fake stack mediante su API pública. No se desactiva la instrumentación del recolector ni se deshabilita el fake stack. Esta integración solo está compilada con ASan; no cambia la representación pública ni certifica el recolector completo.

Los resultados esperados se escriben antes de ejecutar; no se adopta el voto mayoritario entre motores. La clasificación del catálogo solo cambia cuando hay un fixture específico, sin adjudicar casillas a las pruebas de handlers que el catálogo original no enumeraba.

## Reproducción y límites

```sh
python3 tests/torture/ejecutar.py --bloque compuestos --lumen /ruta/lumen --out /tmp/compuestos
python3 tests/torture/ejecutar.py --bloque compuestos --caso errores_fallo_en_catch --lumen /ruta/lumen --out /tmp/aislado
python3 tests/torture/ejecutar.py --lumen /ruta/lumen --out /tmp/todos --evidence /tmp/qa
python3 tests/torture/verificar_sanitizadores.py --bloque todos --lumen /ruta/lumen --out /tmp/sanitizadores
```

El runner pasa `-L` al stdlib del proyecto para que los módulos no dependan de que el ejecutable esté instalado junto a sus fuentes. `--caso` no hereda resultados de los demás casos. `todos` comprende base, numérico y compuestos; los sanitizadores abarcan numérico y compuestos.

Límites normales Unix: CPU 30 s, RAM virtual 768 MiB, archivos 32 MiB y plazo 35 s por subproceso. Sanitizadores C: 90 s, sin RLIMIT_AS por la reserva virtual de ASan y sin detección de leaks. En la prueba GC se aceptan únicamente líneas de diagnóstico `[rt-gc] #` en stderr y se exige al menos una; las demás pruebas exigen stderr vacío. No es prueba de fugas ni cota global de memoria.

No ejecutados aquí: listas de un millón de elementos, strings de 100 MB, 1 GB/OOM, cargas de una hora, pruebas exhaustivas de Unicode, préstamos de campos/elementos, transferencia/move final, concurrencia de referencias y plataformas distintas de Linux. La disponibilidad de swap no transforma esas cargas en pruebas aisladas ni autoriza a declararlas aprobadas.
