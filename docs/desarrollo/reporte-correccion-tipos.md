# 3.102.13 — corrección previa de cierres de tipos

**Fase 1b abierta · corrección acotada y validación local · no ampliación EBNF.**

## Resultado y cambio de alcance

Se comenzó el bloque de tipos/léxico contextual acordado, pero su caracterización
reveló una regresión de ida/vuelta. Se resolvió primero ese bloqueo, sin ocultarlo
con reclasificaciones, eliminación de fuentes o exenciones del formatter.

```lumen
resultado<lista<entero>,opcion<texto>> m=datos;
```

El formatter ya emitía:

```lumen
Resultado<lista<entero>, Opcion<texto>> m = datos;
```

La fuente original se aceptaba; esa salida balanceada se rechazaba con E012.
El lookahead de declaraciones `find_token_after_type_args` contaba `>` pero no
`ShiftRight`. Al comenzar con el identificador contextual `Resultado`, no
seleccionaba la declaración. No era necesario cambiar la emisión del formatter.

**Cambio único en producción:** añadir una rama ShiftRight a ese lookahead,
contando dos cierres sólo con profundidad al menos dos; si hay sobrante, devuelve
None. No divide tokens ni modifica el lexer, parse_type, eat_type_greater,
pending_greater, AST, formatter, walkers o loader. No añade sintaxis diseñada:
reconcilia la lectura de una salida ya emitida para tipos ya implementados.
La gramática histórica, EBNF mantenida y reconocedor Python quedan intactos.

| Validación final | Resultado |
|---|---:|
| Rust frontend | **178 PASS, 0 fallos/ignoradas** |
| Rust sema y diferenciales | **91 PASS, 0 fallos/ignoradas** |
| Total Rust disjunto | **269 PASS** |
| Python activo | **25 PASS** |
| Corpus | **206/206: 140 aceptados / 66 rechazados** |
| EBNF independiente, sin ampliación | **178/178: 120/58** |
| Parser-only | **28: 20 aceptados / 8 rechazados** |
| Formatter estricto sin exenciones | **140/140** |
| Contrato formatter dirigido | **6/6; antes fallaban dos** |
| Matriz previa de ramas vacías | **44/44** |
| Mutaciones nuevas de la corrección | **2/2 detectadas; controles restaurados PASS** |
| Mutaciones estructurales previas | **4/4 detectadas** |

Fmt/separación/Clippy frontend all-targets y sema-lib estrictos: exit 0.
Clippy sema all-targets estricto mantiene **exit 101 por los mismos 30 dead_code
previos de VM**. El resto pasa con excepción explícita `-A dead_code` en otro
comando, sin supresiones en el proyecto. No se declara aprobado el Clippy bloqueado.

## 1. Pruebas antes de corregir

[Plan previo y revisión motivada](plan-ebnf-tipos.md).

1. Se verificaron **750 hashes** del inventario acotado anterior. Se repusieron
   los 15 artefactos loader de 3.102.12 desde su respaldo entregado, verificando
   **87/87 hashes** de evidencia; no se regeneró ningún log histórico.
2. Una sonda de 24 fuentes conservó AST/tokens/diagnósticos/léxico completos.
3. Se añadieron **24 fuentes al corpus: 16 positivas y ocho negativas**,
   inicialmente parser-only y sin tocar las 182 anteriores. Pasó el parser, pero
   el agregado estricto del formatter quedó en rojo para tipo_resultado y
   tipo_result_en. Se conserva el log exit 101 y ambas observaciones fallidas.
4. Tres tests Rust manuales iniciales pasaron sobre la implementación anterior:
   tokens y formas anidadas; resultado/cast/shift; anomalías actuales separadas.
5. Antes de modificar producción se añadió otro test dirigido de formatter:
   exige las mismas cuatro propiedades positivas en seis fuentes y también
   falla, sin exenciones. Su informe conserva exactamente dos fallos.
6. Después de la corrección se añadió un cuarto test manual del parser sobre
   límites: cierres sobrantes, shifts y delimitadores de comparación. Además se
   ejecutó con la rama anterior restaurada temporalmente y pasa allí también.

Los cuatro tests Python propuestos para el futuro terminal TYPE_CLOSE daban
**tres fallos y un error** con el reconocedor actual (terminal aún inexistente).
Se conservan íntegros en `pendiente/`, fuera del descubrimiento de la suite activa.
**No se presentan como pruebas aprobadas ni como ampliación implementada.**
La suite activa sigue en 25 Python; los nuevos casos siguen todos parser-only.

## 2. Contratos manuales y límites de la corrección

Los nuevos contratos Rust verifican:

- El lexer conserva ShiftRight como un token en `>>`; `> >` son dos Greater.
  En formas compacta y espaciada, el parser produce Lista(Lista(Entero)) y el
  inicializador posterior conserva Binary(ShiftRight, Int(8), Int(1)).
- Resultado con ramas Lista(Entero) y Opcion(Texto) no se confunde con el
  desplazamiento posterior a un Cast de lista anidada.
- El lookahead no consume un `>>` con sólo un cierre pendiente. Dos fuentes
  capitalizadas con cierres sobrantes siguen diagnosticadas; las comparaciones
  con llamada/bloque no se recorren como argumentos genéricos.
- El test de formatter exige formateo, reparseo, AST normalizado e idempotencia.
  No se amplía la normalización existente: sólo spans, Grouping y void/vacio,
  sin eliminar bloques ni alterar la forma de operaciones.

Son **cinco tests Rust nuevos** (cuatro parser y uno formatter), no 24 ni la suma
de repeticiones. Frontend pasa de 173 a 178; sema se mantiene en 91. Las fuentes
amplían agregados existentes. Se exige la escritura fresca de **19 informes
frontend**, cinco más; continúan trece informes loader y ambas guardas.

## 3. Comparación exacta, no sólo aceptación

- **206/206 fotografías completas del parser idénticas** antes/después: AST con
  spans, tokens, errores léxicos, vectores completos de diagnóstico y suprimidos.
  Los **182 registros anteriores** también coinciden exactamente con 3.102.12.
- **138/140 observaciones completas del formatter idénticas**. Sólo se corrigen
  tipo_resultado y tipo_result_en: el texto emitido es idéntico, pero ahora se
  puede reparsear, conserva AST y es idempotente. No se cambia su expectativa.
- Las **124 observaciones anteriores del formatter** permanecen exactas.
- Los **178 resultados EBNF anteriores** permanecen exactos; no cambia su hash
  de gramática. Cero fuentes/expectativas/scopes anteriores modificados.
- Los tres contratos manuales iniciales conservan sus observaciones exactas;
  el dirigido de formatter pasa de dos fallos a ninguno en las seis fuentes.

Que las fuentes originales con keyword `resultado` conserven AST no significa
que no haya cambio de comportamiento: la corrección afecta precisamente al
**reparseo de su salida con identificador `Resultado`**, observado antes/después
por separado. No se proclama equivalencia universal del parser tras la corrección.

Inventario mantenido de **56 métodos/20 familias**, con límites revisados en tipos.
`find_token_after_type_args` es un helper, no un método parse_* nuevo; el inventario
no mide sus ramas ni constituye cobertura ejecutada o certificación integral.

## 4. Anomalías encontradas y deliberadamente no corregidas aquí

Se guardan con aserciones Rust y evidencia completa, **fuera del corpus certificado**:

| Fuente | Comportamiento actual observado |
|---|---|
| `lista<entero>> m=datos;` | Sin errores; un nodo Lista(Entero); queda medio cierre pendiente. |
| `lista<entero>> m=datos; lista<entero x=datos;` | Sin errores; dos nodos Lista(Entero); el estado pendiente permite otro cierre ausente. |
| `lista<lista<>> m=datos;` | Sin errores ni suprimidos, pero AST vacío. |

El último es un camino de parse_type que retorna None sin diagnóstico, no una
prueba de validez de esa fuente. **Aceptación por ausencia de errores no prueba
consumo fiel ni AST completo.** Tampoco se certifica descarte, tipos, aridad,
asignabilidad o inferencia por tener una fuente en el corpus.

Estos contratos fijan una fotografía, no el diseño deseado. No se cambian sus
expectativas para aparentar corrección y no se afirma que el arreglo del lookahead
resuelva pending_greater ni los retornos silenciosos. La corrección de esas
anomalías y su frontera diagnóstica queda priorizada antes de certificar cierres
contextuales. Otra limitación observada: `prestado mut ...` como declaración
toplevel no entra por la misma ruta que un parámetro; sólo se contrasta esa forma
positivamente dentro de una firma, no se universaliza la regla de tipo.

## 5. Sensibilidad y red anterior

Dos mutaciones temporales, nunca simultáneas con otra suite, con restauración
`finally` byte por byte y hash verificado:

1. Quitar la rama ShiftRight: vuelve a fallar el test dirigido del formatter
   (dos de seis fuentes). La prueba de límites sigue pasando también con la
   implementación anterior de ese helper.
2. Usar resta saturada para aceptar un cierre sobrante: falla el test de límites
   por aceptar una declaración capitalizada que debía diagnosticarse.

No se cuentan errores de compilación como detección; se exige el fallo de test
concreto y ambos controles restaurados pasan. La suite repite también las cuatro
mutaciones estructurales existentes, los diferenciales del loader y ambas guardas
sin diferencias inesperadas. No se regeneran oráculos ni sus manifests.
El loader congelado sigue compartiendo visibilidad; el oráculo nativo separado
es complementario, no una prueba universal.

## 6. Evidencia y continuación

[Índice de evidencia](resultados-ebnf-tipos/README.md), con baseline rojo, final,
sonda, tests Python pendientes, comparador exacto, mutaciones, hashes/delta,
auditoría, parche inverso y respaldo lossless del loader actual.

Desde la raíz, con Python y Cargo en PATH:

```sh
python3 docs/desarrollo/resultados-ebnf-tipos/validar-suite.py
python3 docs/desarrollo/resultados-ebnf-tipos/comparar.py
# En exclusiva: modifica temporalmente sólo el helper y lo restaura.
python3 docs/desarrollo/resultados-ebnf-tipos/sensibilidad.py
```

La evidencia anterior de 3.102.12 queda verificable por sus 87 hashes; la ausencia
histórica de 15 artefactos de 3.102.10 sigue declarada, no se fabrica su log.

**Fase 1b abierta.** Siguiente: cierres pendientes/retornos silenciosos con pruebas
antes de corregir y, después, terminal contextual de la EBNF con consumo completo.
Se mantienen pendientes genéricos IDENT con lookahead contextual, sufijo ?, tipos
de función/tupla, aliases contextuales, arrays C tras nombre, patrones amplios,
comprensión/consulta e interpolación. Sin C0/inferencia/transferencia/ediciones,
gramática integral certificada, workspace completo, nueva matriz multibackend,
fixpoint, CI remoto, commit/PR, release estable, sellado ni subida a Drive.
