# 3.102.10 — conservación de ramas vacías y diagnóstico de bloques ausentes

**Continuación de fase 1b · dos correcciones explícitas, validadas por separado · ejecución local.**

## Resultado ejecutivo

Se cierran los dos bloqueos reproducidos en el diagnóstico anterior, sin ampliar
la EBNF ni implementar otra sintaxis:

1. El formatter conserva `sino {}` en If e IfLet: distingue `Some([])` de `None`.
2. El parser emite E017 cuando `parse_block` requiere `{` y no la encuentra.
   Ya no presenta los tres controles malformados como programas válidos vacíos.

El segundo cambio **no reconstruye el AST parcial ni rediseña la recuperación**.
El diagnóstico informa del error; una entrada errónea puede seguir produciendo
AST vacío o parcial. Los consumidores deben respetar la lista de errores, no
usar ese AST como si el programa fuera válido.

| Comprobación final | Resultado |
|---|---:|
| Rust frontend | **169 PASS, 0 fallos, 0 ignoradas** |
| Rust sema / diferenciales | **91 PASS, 0 fallos, 0 ignoradas** |
| Total Rust disjunto | **260 PASS** |
| Python, reconocedor e inventario | **17 PASS** |
| Corpus sintáctico | **144/144: 104 aceptados / 40 rechazados** |
| EBNF anterior, sin cambios | **99/99: 72 aceptados / 27 rechazados** |
| Parser-only | **45: 32 aceptados / 13 rechazados** |
| Formatter, corpus sin exenciones | **104/104** |
| Matriz adicional de ramas vacías ES/EN | **44/44** |
| Matriz de bloque ausente y recuperación | **20/20** |
| Matriz de bloque ausente en EOF | **9/9** |
| Contrato exacto de lambda ya rechazada | **1/1** |
| Mutaciones específicas de estas correcciones | **3/3 detectadas por aserciones** |
| Mutaciones estructurales existentes | **4/4 detectadas** |
| Runner completo / fmt / separación | **exit 0** |
| Clippy frontend all-targets y sema-lib estrictos | **exit 0** |

Clippy sema all-targets estricto **sigue bloqueado** por los mismos 30 `dead_code`
previos de VM, con la misma lista de errores que la evidencia anterior. Se ejecutó
además el resto con `-A dead_code` en el comando, exit 0; no se añadieron
supresiones al proyecto. No se presenta ese Clippy estricto como aprobado.

Las matrices son entradas de pruebas agregadas, **no** decenas de tests Rust
adicionales. Desde el árbol diagnóstico se añaden cinco tests de harness: uno de
formatter y cuatro en `control_bloques.rs`; el test que antes caracterizaba el
silencio de los tres controles se sustituye por rechazo, no se duplica. Las
repeticiones baseline, intermedia, final y de sensibilidad no se suman a 260.

## 1. Alcance y secuencia, antes de tocar producción

El [plan previo](plan-correccion-control.md) delimita los dos cambios, los contratos
y las exclusiones. Se verificaron los 701 hashes del inventario acotado anterior y
se conservaron las fuentes para construir un parche reversible.

1. Se añadieron pruebas independientes de ramas vacías y de bloques ausentes,
   junto con una fotografía de los 144 casos: AST íntegro con spans, tokens,
   errores léxicos, vector completo de errores del parser y cantidad suprimida.
2. Sobre producción anterior, los agregados de formatter y las pruebas de
   diagnóstico de bloques fallaron. La matriz de ramas tenía **28 diferencias
   de 44 entradas**; la del corpus exponía las dos pérdidas ya conocidas.
3. Se corrigió **sólo el formatter**. Sus cinco tests pasaron y los 144 registros
   completos del parser siguieron idénticos al baseline.
4. Se corrigió el diagnóstico del parser. Se revisaron los cambios completos de
   diagnóstico, incluidos los de una lambda ya rechazada; no se dedujo éxito
   solamente de presencia de códigos ni de aceptación.
5. Se repitieron runner completo, calidad, diferenciales y sensibilidad en copias
   aisladas. Versiones de workspace, VERSION y 16 paquetes del lock: **3.102.10**.

La exploración mostró que una lambda usada como inicializador no tiene la misma
recuperación que un control: puede dejar Variable(init=None), conservar llamadas
posteriores y emitir E012. La hipótesis inicial de AST único/vacío en esa parte de
la matriz se corrigió **antes de cambiar el parser**, conservando observaciones y
logs. No se fuerza otra recuperación para hacer pasar una prueba equivocada.

## 2. Formatter: presencia no equivale a vector no vacío

El cambio de producción se limita a las ramas If/IfLet del formatter:

- `else_body.is_some()` determina si existe la rama;
- `Some([])` se imprime como `sino {}`;
- `None` no inventa una rama;
- se mantiene la política previa de cadenas `sino si` y de bloques.

No cambian lexer, AST, comparación ni normalización. Se siguen eliminando sólo
spans y wrappers Grouping, y unificando la ortografía void/vacio como antes.
**No** se equiparan `None` y `Some([])` ni se usan `known_fmt_issue`, `ignore` o
`roundtrip: false` para eximir entradas aceptadas.

La matriz adicional combina cuatro cabeceras ES/EN, cuerpo vacío/no vacío, cinco
terminaciones (sin else, else vacío, else no vacío y cadena) y cuatro formas
anidadas: **44 entradas**, todas con reparseo, AST normalizado igual e idempotencia.
El corpus final tiene 104 aceptados y todos cumplen. De las 107 observaciones de
formatter anteriores, tres dejan de participar porque ahora son rechazos reales;
las otras 104 cambian únicamente en los dos casos corregidos. **102 observaciones
anteriores son exactamente iguales**, incluidos texto formateado y segundo pase.

## 3. Parser: diagnóstico compartido, no recuperación nueva

`parse_block` ya exigía `{`; ahora emite en el token actual, incluido EOF:

- código: `E017`;
- mensaje: `Se esperaba '{' para iniciar el bloque`;
- sugerencia: `Agrega '{ ... }' para delimitar el bloque`;
- span: el token inesperado, o el EOF concreto del lexer.

Se reutiliza E017, ya utilizado para llaves iniciales ausentes en try/catch. Se
actualiza su descripción documental, antes limitada a `}`. No se añade token,
keyword, producción, firma o nueva regla de recuperación. La corrección es
compartida por los llamadores de `parse_block`, no exclusiva de if-let.

Las 20 entradas ES/EN de recuperación cubren If, IfLet, sus else, GuardLet,
While, For, Foreach, función y lambda. Exigen **vector completo**, mensaje,
sugerencia, span y cantidad suprimida, además de conservar una instrucción
posterior reconocible. Las nueve entradas EOF exigen su posición concreta. En
lambda-inicializador se conserva el E012 previo y la declaración parcial; no se
promete recuperación integral de programas malformados.

Las tres fuentes del diagnóstico anterior se conservan byte por byte, se mueven
a `rechazar/` y se renombran sin el sufijo `aceptacion_parcial`. Pasan de aceptación
sin errores a rechazo E017 y salen del conjunto de ida/vuelta, **por cambio
explícito del parser**, no como exención de formatter. Todo queda enumerado en
`cambios-expectativas.json`. No se altera ningún otro contrato de aceptación,
rechazo o ámbito; los 107 contratos de la base validada 3.102.9 siguen iguales.

## 4. Contraste exacto y efecto secundario revisado

El comparador no se limita al resultado del agregado de códigos:

- **144/144 AST completos**, con nombres, valores, metadatos y spans, idénticos;
- **144/144 tokens, errores léxicos y contadores suprimidos**, idénticos;
- **140/144 registros completos**, también diagnósticos, idénticos;
- **cuatro cambios de diagnóstico explícitos**, no una lista abierta de diferencias.

Tres son los controles antes aceptados silenciosamente, ahora con un único E017.
El cuarto es el rechazo existente `retorno_lambda_d`:

```lumen
sea f = funcion(entero x): entero { retornar x; };
```

Esa anotación de retorno sigue rechazada. Al requerir el bloque, `:` ahora produce
E017. La deduplicación existente suprime el error de expresión en esa misma
posición y deja visible otro al `;` final. Por tanto, el vector pasa de
`[E012 en col 25, E020 en col 26]` a
`[E017 en col 26, E012 en col 25, E020 en col 50]`, en línea 1. El AST parcial y
el contador de un error suprimido se conservan. **No se afirma que ese vector
haya quedado idéntico**, ni se modifica la política de deduplicación para ocultar
el efecto. Se añadió una aserción manual del vector completo, con posiciones,
mensajes y sugerencias.

En las matrices adicionales se comparan también los AST de recuperación antes y
después: 20 + 9 coinciden exactamente; se antepone el E017 y se conservan los
otros diagnósticos previos. Es evidencia finita, no prueba universal de
recuperación, de corrección semántica ni de equivalencia de toda la gramática.

## 5. Sensibilidad y regresiones conservadas

En una copia temporal con target aislado se ejecutaron primero suites sanas y se
reintrodujeron separadamente:

1. pérdida de else vacío en If;
2. pérdida de else vacío en IfLet;
3. retorno silencioso de parse_block ante llave inicial ausente.

Las tres se detectaron con **exit 101 y fallo de aserción**, no por error de
compilación o dependencia. Restauración y suites sanas volvieron a pasar. Los
hashes de las dos fuentes originales quedaron iguales durante el ensayo.

El runner estándar conserva sus cinco etapas y ahora borra/exige **diez informes
frontend frescos**. El verificador del loader exige además sus trece informes y
ambas guardas. Se repiten los 91 tests de sema y los diferenciales sin diferencias;
las referencias congeladas de loader y visibilidad nativa y sus manifests no se
regeneran. Las cuatro mutaciones estructurales anteriores también se detectan.

No se cambian loader, walkers, AST o lexer de producción. El loader congelado
sigue compartiendo la dependencia viva de visibilidad; el diferencial nativo
independiente lo complementa, sin convertir el conjunto en una prueba universal.

## 6. Reproducción y evidencia

Desde la raíz, con Python y Cargo en PATH:

```sh
python3 docs/desarrollo/resultados-correccion-control/validar-suite.py
python3 docs/desarrollo/resultados-correccion-control/comparar.py
python3 docs/desarrollo/resultados-correccion-control/sensibilidad.py
```

El primer comando registra los códigos reales y distingue el Clippy sema conocido
bloqueado; su runner de cinco etapas termina en 0 sin excepciones de tests. El
segundo necesita los snapshots conservados de baseline y los recién generados.

[Índice de evidencia](resultados-correccion-control/README.md): baseline rojo,
formatter aislado, parser corregido, final, comparadores, logs, fuentes, parche
reversible y manifiesto SHA256. Los informes históricos del diagnóstico y de
3.102.9 se conservan, no se sobrescriben para fingir que siempre pasaron.

## Estado y siguiente paso

**Estos dos bloqueos acotados quedan corregidos y validados en 3.102.10. Fase 1b
sigue abierta.** Se retoma a continuación la conciliación EBNF de if-let,
guard-let y match, con su contexto de `|`, guardas y límites de brazos; después,
desestructuración y tipos/léxico contextual. La EBNF mantenida y la histórica no
cambian en esta entrega. El inventario de 56 métodos/20 familias no es cobertura
ejecutada ni gramática integral certificada.

Sin C0, inferencia, transferencia, ediciones, sintaxis nueva, workspace completo,
nueva matriz multibackend, fixpoint, sanitizadores, benchmarks, CI remoto,
commit/PR, release estable, sellado ni subida a Drive.
