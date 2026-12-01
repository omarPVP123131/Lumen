# 3.102.11 — EBNF contrastada de patrones y control

**Continuación de fase 1b · subconjunto de sintaxis actual · validación local.**

## Resultado ejecutivo

Se retoma la conciliación de gramática después de las correcciones explícitas de
3.102.10. La EBNF mantenida incorpora if-let, guard-let y match, con alternativas,
guardas, rangos y límites de brazos. **No cambia ningún archivo de producción**
del lexer, parser, AST, formatter, walkers o loader. La EBNF histórica permanece
congelada y ambas referencias se conservan.

Primero se ejecutaron 16 fuentes nuevas, ocho positivas y ocho negativas, en el
parser y formatter existentes. Todas cumplieron sus expectativas. Las cuatro
pruebas Python nuevas de gramática fallaron sobre la EBNF anterior, mientras los
99 casos ya cubiertos seguían pasando. Después se amplió la EBNF y se contrastó
el subconjunto ampliado. No se cambió una expectativa para acomodarla.

| Validación final | Resultado |
|---|---:|
| Rust frontend | **171 PASS, 0 fallos, 0 ignoradas** |
| Rust sema / diferenciales | **91 PASS, 0 fallos, 0 ignoradas** |
| Total Rust disjunto | **262 PASS** |
| Python: reconocedor, inventario y control | **21 PASS** |
| Corpus completo | **160/160: 112 aceptados / 48 rechazados** |
| EBNF independiente | **154/154: 107 aceptados / 47 rechazados** |
| Parser-only | **6: 5 aceptados / 1 rechazado** |
| Formatter, corpus sin exenciones | **112/112** |
| Matriz anterior de ramas vacías | **44/44** |
| Métodos/familias inventariados | **56 / 20; no cobertura ejecutada** |
| Mutaciones EBNF en memoria | **5/5 detectadas: 7, 4, 4, 2 y 1 casos** |
| Mutaciones estructurales existentes | **4/4 detectadas** |
| Runner, fmt y separación | **exit 0** |
| Clippy frontend all-targets y sema-lib estrictos | **exit 0** |

Clippy sema all-targets estricto mantiene **exactamente los mismos 30 dead_code
previos de VM**, exit 101. El resto se comprueba en otro comando con `-A dead_code`,
exit 0, sin supresiones de proyecto. No se marca ese Clippy estricto como aprobado.

Son **dos tests Rust nuevos**, no 16: se agregan dos contratos manuales AST. Las
fuentes amplían agregados existentes. Python añade cuatro tests (17 → 21).
Las repeticiones de baseline y sensibilidad no se suman a 262 ni a 21.

## 1. Qué se incorpora y qué no

El [plan previo](plan-ebnf-control.md) delimita el trabajo. Se verificaron los 704
hashes del inventario acotado de la entrega anterior antes de editar.

- IfLet: `si/if sea/let patrón = valor bloque`, con else opcional, cadena If/IfLet
  o bloque. Se conserva el else presente vacío.
- GuardLet: `sea/let patrón = valor sino/else bloque`. No certifica que la salida
  diverja: hay caracterizaciones aceptadas con else vacío o no divergente.
- Match: selector parentizado; cero o más casos; un defecto opcional **al final**.
  Cada caso tiene patrón, alternativas OR opcionales, guarda opcional y `:`.
- Cuerpo de brazo: secuencia de declaraciones/sentencias, no bloque obligatorio.
  Un bloque explícito sigue siendo una sentencia Block y conserva su scope.
- Patrones acotados: identificadores/literales, constructores opción/resultado con
  argumento obligatorio, enum sin genéricos, inicializador estructural sin
  genéricos/campos IDENT, listas, tuplas de al menos dos elementos, agrupaciones,
  accesos, aritmética, comparaciones y rangos de la jerarquía mantenida.

No se amplía el `primary` de expresiones ordinarias para introducir globalmente
constructores o tuplas. Las formas adicionales se describen sólo en el contexto
de `control_pattern`; valores, selector y guarda conservan la expresión ordinaria
acotada previa. Tampoco se incorpora toda expresión que el parser permite usar
como patrón: **Rust almacena Expr, no un AST Pattern nuevo**.

## 2. La frontera de `|` es recursiva

No se escribe `expression { "|" expression }` para el patrón de un brazo. En el
parser, `match_arm_pipe` deshabilita BitOr mientras se parsea el patrón, incluidos
sus argumentos y subexpresiones; la bandera se restaura antes de la guarda.
La EBNF refleja ese subconjunto con una jerarquía recursiva separada:

- `control_pattern` y `pattern_addition` no tienen BitOr;
- agrupaciones, argumentos, listas, campos e índices vuelven a `control_pattern`,
  **no** a la expresión ordinaria que sí permite BitOr;
- `match_arm` introduce el `|` separador de alternativas;
- selector, guarda y cuerpo usan la expresión ordinaria, donde BitOr sigue válido.

Las fuentes contrastadas distinguen explícitamente:

```lumen
elegir (a | b) { caso 1 | 2 si c | d: imprimir(e | f); defecto: }
```

frente a patrones rechazados por el parser actual:

```lumen
caso (a | b):
caso Estado::Dato(a | b):
caso [a | b]:
caso Caja{valor:a | b}:
```

Esas últimas líneas son fragmentos explicativos; las fixtures incluyen el match
completo. El reconocedor independiente exige consumo completo y no trata un error
léxico propio como rechazo válido. No se cambió su implementación en esta entrega.

## 3. Reclasificación, corpus y límites visibles

De los 144 casos anteriores, **39 pasan de parser-only a subset** sin cambiar
fuente, aceptación, códigos esperados ni ida/vuelta. Incluyen los tres casos
históricos iflet/guardlet/patrones_or y 36 del bloque de control caracterizado.
Se añaden 16 fuentes, primero parser-only y luego subset tras contrastarlas.
En total son **55 reclasificaciones respecto a la etapa de caracterización**,
no 55 fuentes nuevas. Los 99 casos EBNF anteriores conservan resultados exactos.

Permanecen parser-only:

| Caso | Observación Rust |
|---|---|
| desestructuracion | acepta |
| tipos_anidados | acepta |
| comprehension | acepta |
| consulta | acepta |
| desestructuracion_sin_tipos | rechaza |
| control_iflet_or_agrupado | acepta |

El último es el binding válido `(a | b)` de if-let. La jerarquía compartida de
patrones de esta EBNF **no incluye ese BitOr**, aunque en un binding el parser sí
lo permite. Se deja fuera del subconjunto: no se convierte en rechazo, no se
modifica su fuente y no se relaja el parser para hacer coincidir una regla.
El inventario actualiza la familia de patrones a `partial-subset`, con enlaces y
límites; 56 métodos/20 familias no significan cobertura de líneas o ramas.

También quedan fuera patrones con lambda, pipeline, ternario o lógica general;
genéricos y keywords en campos; y todas las formas de constructores/contextos de
expresiones ordinarias. No se certifican bindings, tipos, exhaustividad ni
semántica por aceptación sintáctica.

Las **tuplas unitarias** quedan fuera de la regla (se exige al menos dos elementos)
y de las garantías nuevas de ida/vuelta. La lectura del formatter muestra que
emite comas entre elementos, un riesgo concreto para esa forma que requiere
caracterización separada. Aquí no se ejecutó una prueba de tupla unitaria ni se
asegura su corrección; no se introduce una exención para un caso aceptado del
corpus. Esta frontera queda registrada, no absorbida en una afirmación de
«tuplas completamente cubiertas».

## 4. Comparación exacta y contratos manuales

La fotografía se repite con las mismas fuentes antes y después de ampliar EBNF:

- **160/160 registros completos idénticos**: AST con spans, tokens, errores
  léxicos, vector completo de diagnósticos y contador suprimido;
- los **144 registros previos** también son exactamente los de 3.102.10;
- **112/112 observaciones completas de formatter** idénticas entre etapas;
- las **104 observaciones previas** conservan texto, AST normalizado e idempotencia;
- no cambia ningún contrato anterior de aceptación/códigos, sólo 39 ámbitos.

La EBNF reconoce aceptación, no construye AST ni prueba precedencia por sí sola.
Por eso los dos tests Rust nuevos exigen formas escritas manualmente:

1. Selector BitOr, dos brazos, primer patrón rango exclusivo y alternativa rango
   inclusivo, guarda BitOr, cuerpo con Block explícito seguido de otra sentencia,
   segundo patrón EnumCtor con Algun y defecto presente vacío.
2. IfLet con StructInit, ramas vacías conservadas y GuardLet con Tuple de dos
   elementos/else vacío. No se inventa un tipo de nodo Pattern.

Estos contratos complementan las aserciones anteriores; no certifican todas las
formas de asociación, metadatos o la semántica de cualquier programa.

## 5. Sensibilidad, regresiones e integridad

Cinco mutaciones se ensayan sólo en memoria, sin escribir la EBNF original:

| Mutación | Casos que detectan el cambio |
|---|---:|
| Omitir alternativas OR | 7 |
| Permitir BitOr dentro de patrones | 4 |
| Omitir guardas | 4 |
| Permitir defecto antes de otros brazos/repetido | 2 |
| Volver opcional el argumento de opción/resultado | 1 |

Cada ensayo exige un caso centinela concreto y ausencia de errores del
reconocedor; no basta con una excepción o un fallo léxico. La gramática original
conserva su hash durante la sensibilidad. No es una prueba universal de detección.

Se repiten los cinco pasos del runner, cuatro mutaciones estructurales, 91 tests
de sema y ambos diferenciales sin diferencias. Las dos referencias congeladas y
sus manifests siguen intactos. El loader de referencia aún comparte una
dependencia viva de visibilidad; el oráculo nativo separado complementa esa
limitación, sin equivalencia universal. El runner borra/exige ahora **doce informes
frontend frescos**, además de los trece del loader y ambas guardas.

## 6. Reproducción y siguiente paso

Desde la raíz, con Cargo y Python en PATH:

```sh
python3 docs/desarrollo/resultados-ebnf-control/validar-suite.py
python3 docs/desarrollo/resultados-ebnf-control/comparar.py
python3 docs/desarrollo/resultados-ebnf-control/sensibilidad.py
```

[Índice de evidencia](resultados-ebnf-control/README.md): baseline, final,
comparaciones, sensibilidad, versiones, auditoría, parche inverso y hashes.
Los informes y manifests históricos no se sobrescriben. En la auditoría de cierre
se detectó que faltan **15 artefactos de `resultados-correccion-control/final/loader/`**
en el workspace. Los otros 79 archivos de aquel manifiesto conservan su hash;
no se conoce aquí cuándo o por qué dejaron de estar los ausentes. Los 14 JSON
actuales tienen los mismos hashes históricos, pero no se reetiquetan como ejecución
previa ni se fabrica su log faltante. La evidencia histórica de ese subdirectorio
se declara **incompleta**, no íntegra. Esto no afecta a las referencias de código
congeladas ni a los trece informes/guardas de la ejecución actual, que están
completos. Se guarda además un archivo comprimido verificable de sus 15 artefactos
(JSON y log), con restauración por hash si vuelven a faltar archivos sueltos.

**Fase 1b sigue abierta.** Siguiente familia: desestructuración y tipos/léxico
contextual, manteniendo visibles los límites pendientes de patrones (binding
BitOr, tuplas unitarias y expresiones más amplias). Después siguen
can_assign/unificación, fixpoint y VCS/CI real. No hay gramática integral
certificada, C0, inferencia, transferencia, ediciones o sintaxis nueva; sin
workspace completo, nueva matriz multibackend, sanitizadores, benchmarks,
fixpoint, CI remoto, commit/PR, release estable, sellado ni subida a Drive.
