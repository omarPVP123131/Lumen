# Patrones y control: caracterización bloqueada antes de ampliar la EBNF

**Base 3.102.9 · trabajo pendiente, no nueva versión validada · ejecución local.**

## Resultado ejecutivo

Se continuó fase 1b por `if-let`, `guard-let` y `match`, con pruebas sobre la
implementación existente **antes** de ampliar la gramática. Se añadieron 37 fuentes
y tres pruebas Rust de estructura. Aparecieron dos problemas reales:

1. **El formatter elimina `sino {}`** en `si` y `si sea`: el AST pasa de
   `Some([])` a `None`. La salida parsea y es idempotente, pero no conserva el AST.
2. **El parser no diagnostica tres bloques ausentes**: devuelve un AST vacío sin
   errores para las fuentes exploradas. La ausencia de errores no acredita que
   haya construido el control ni conservado las instrucciones.

No se corrigió producción ni se añadieron exenciones. Los dos casos de formatter
permanecen en el agregado estricto, que **falla de verdad**. No se amplía aún la
EBNF, no se reclasifican casos como `subset` y no se publica 3.102.10 como si fuera
un incremento validado. VERSION y versiones de paquetes siguen en 3.102.9.
La fotografía histórica de validación de esa versión sigue en su informe; el
árbol de trabajo ampliado descrito aquí **está rojo**.

| Validación de este árbol | Resultado |
|---|---:|
| Rust frontend, `--no-fail-fast` | **163 PASS, 1 FAIL, 0 ignoradas** |
| Agregado parser y códigos | **144/144 coinciden con la observación caracterizada** |
| Aceptación observada / rechazo observado | **107 / 37** |
| Parser-only | **45: 35 sin errores / 10 con errores** |
| EBNF anterior, intacta | **99/99: 72 aceptados / 27 rechazados** |
| Formatter: igualdad AST e idempotencia | **105/107; 2 diferencias AST** |
| Python: reconocedor e inventario | **17 PASS** |
| `cargo fmt --all -- --check` | **exit 0** |
| Clippy frontend, todos los targets, `-D warnings` | **exit 0** |
| Runner de diagnóstico | **exit 1; frontend exit 101** |

Los 37 casos no son 37 tests Rust nuevos: se amplían los agregados existentes y se
añaden **tres** tests de estructura. Los 163/1 no incluyen sema ni resultados
históricos sumados. No se repitieron loader, visibilidad, mutaciones, separación,
workspace completo ni matriz multibackend en este diagnóstico. Los hashes de
producción y ambas referencias se conservan.

## 1. Fuentes y expectativas exploratorias

Se verificaron primero los 663 hashes de fuentes registrados al terminar el
incremento anterior. Los 107 casos previos permanecen iguales en archivo,
expectativas y ámbito. Se añadieron fuentes ES/EN para:

- if-let: ramas, cadena `sino si`, constructores, tuplas, listas, inicializador
  estructural y operador `|` agrupado;
- guard-let: alias inglés, encadenamiento, tupla y salida no divergente;
- match: vacío, sólo defecto, alternativas, rangos, guarda, patrones compuestos,
  secuencias, brazos vacíos, scopes explícitos y match anidado;
- distinción entre `|` de alternativas y BitOr en selector, guarda y cuerpo;
- delimitadores ausentes, defecto no final, guarda incompleta y constructor vacío;
- los dos casos de `sino {}` que exponen la pérdida del formatter.

La hipótesis inicial fue 25 positivos y 12 negativos. La ejecución rechazó esa
hipótesis en **tres negativos nuevos**, porque el parser no emitió error ante
bloques ausentes. No se inventaron diagnósticos ni se cambió ningún rechazo previo:
se renombraron esos casos como `*_aceptacion_parcial`, se movieron a `aceptar/` y
se registró su observación real. El resultado final es **28 sin errores y nueve
rechazados nuevos**, todos `parser-only`.

Esto **no aprueba esas tres formas como sintaxis válida**. El contrato del agregado
existente sólo comprueba ausencia/presencia de errores. Por eso se añadió una
prueba AST separada: verifica que el parser actualmente devuelve `[]` en los tres
casos. La ida/vuelta también puede coincidir trivialmente sobre ese AST vacío;
no demuestra fidelidad a la fuente. La EBNF sigue exigiendo bloques y no incorpora
esta anomalía. El antes/después de las hipótesis queda en
`correcciones-exploratorias.json`; la exploración inicial conserva informes/logs.

## 2. Pérdida confirmada de `sino {}`

Ejemplos mínimos conservados en el corpus:

```lumen
si sea algun(x)=opt {imprimir(x);} sino {}
si listo {imprimir(1);} sino {}
```

En ambos, el parser distingue explícitamente ausencia de else (`None`) y rama
presente vacía (`Some([])`). La nueva prueba
`sino_vacio_se_distingue_de_ausencia_en_ast` comprueba ambas variantes, no sólo la
impresión del código.

El formatter determina si existe else por si el vector contiene instrucciones y
omite la rama vacía. En ambos ejemplos la observación es:

```json
{"format": true, "parse": true, "ast": false, "idempotent": true}
```

No se modificó `normalize`, no se equipararon `None` y `Some([])`, no se añadió
`known_fmt_issue`, no se puso `roundtrip: false`, ni se ignoraron los tests.
`corpus_ida_vuelta_sin_exenciones` falla y conserva las dos diferencias. Aunque
estas ramas pudieran ser equivalentes en ciertos programas, el contrato vigente
exige preservar AST; aquí no se introduce una excepción semántica.

## 3. Bloques ausentes y recuperación silenciosa

Las tres fuentes observadas son:

```lumen
si sea algun(x)=opt imprimir(x);
si sea algun(x)=opt {imprimir(x);} sino imprimir(0);
sea algun(x)=opt sino retornar;
```

Cada una produce **AST `[]`, sin errores léxicos ni del parser**. No se conserva
ni siquiera la rama válida del segundo ejemplo. `parse_block` devuelve `None` al
no encontrar `{` sin emitir diagnóstico, el control propaga ese retorno y la
recuperación descarta el resto hasta el punto de sincronización. Se caracteriza
la ruta concreta; no se afirma que todos los bloques ausentes se comporten igual.

La prueba `bloques_ausentes_omiten_control_sin_diagnostico_caracterizacion` registra
fuente, AST y códigos en `final/bloques-ausentes.json`. Que esta caracterización
pase **no significa que la conducta sea deseable**. Una futura corrección deberá
cambiar deliberadamente el contrato a rechazo/recuperación con diagnóstico, con
pruebas independientes de su alcance y sin regenerar oráculos para bendecirla.

## 4. Alternativas y límites contextuales

La prueba `alternativas_match_no_son_bitor_y_guarda_si_lo_es` exige una sola rama,
valor principal `1`, alternativa `2` almacenada aparte, BitOr en el selector y en
la guarda, una sentencia de cuerpo y defecto explícito vacío. Así se evita dar
por suficiente que una expresión con pipes simplemente sea aceptada.

El parser activa `match_arm_pipe` durante los patrones: deshabilita BitOr también
en expresiones anidadas de ese contexto. Lo restaura antes de la guarda. El caso
`caso (1 | 2)` se rechaza con E015 en esta implementación, mientras `caso 1 | 2`
almacena alternativas. Un rango puede ser alternativa. La futura EBNF deberá
modelar un contexto sin BitOr, no `expression { "|" expression }` sin más.

El caso de guard-let con `sino {imprimir(0);}` sólo caracteriza sintaxis: no
certifica divergencia ni chequeo semántico. Tampoco se certifican exhaustividad,
validez de bindings, inferencia o tipos de los patrones. El léxico contextual,
constructores y generalidad completa de las expresiones siguen pendientes.

## 5. Reproducción y evidencia

Desde la raíz, con Cargo y Python disponibles:

```sh
python3 docs/desarrollo/resultados-gramatica-patrones/ejecutar.py
```

El runner ejecuta fmt, frontend completo de esos tres paquetes con
`--no-fail-fast`, Python, EBNF y Clippy. Borra y exige cinco informes frescos.
**Ahora devuelve 1, no 0**, por las dos diferencias de un agregado de formatter.
El runner estándar `tests/gramatica/verificar.py` no fue relajado y también
conserva el fallo del agregado; no se presenta como una ejecución realizada aquí.

[Índice de evidencia](resultados-gramatica-patrones/README.md): informes finales,
exploración inicial, inventario de casos, hashes y parche reversible. La auditoría
de integridad es una comprobación distinta y puede pasar aunque las pruebas estén
rojas; no se confunden ambos resultados.

## 6. Siguiente paso acotado

1. Separar una corrección explícita del formatter para preservar la presencia de
   la rama vacía en If e IfLet, sin cambiar parser, sintaxis ni normalización AST.
2. Tratar aparte el diagnóstico/recuperación de bloques ausentes; no forzar E017
   por simple suposición ni ampliar la EBNF para legitimar pérdida de código.
3. Repetir el corpus sin exenciones y sólo entonces continuar la ampliación EBNF
   de patrones/control y la sensibilidad de esas reglas.
4. Repetir las regresiones pertinentes y versionar el incremento realmente
   validado. No borrar las evidencias ni retirar las dos referencias.

Fase 1b abierta. Sin C0, inferencia, transferencia, ediciones, nueva sintaxis,
corrección de producción oculta, commit, CI remoto, release o subida a Drive.
