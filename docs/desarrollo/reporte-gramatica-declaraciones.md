# Gramática: balance del loader y ampliación contrastada de declaraciones

**Fuentes 3.102.9 · continuación de fase 1b · validación local.**

## Resultado ejecutivo

Se revisó el bloque de recorridos del loader: sus seis adaptadores previstos ya
consumen visitantes, pero esto **no certifica todo el loader ni cierra fase 1b**.
Las referencias se conservan y las regresiones se repiten. Se continúa ahora la
reconciliación de gramática por familias, sin mezclarla con sintaxis nueva.

La única EBNF mantenida se amplía con formas actuales de constantes, enums,
estructuras genéricas, rasgos, impl, tipos asociados y receptores de métodos.
**Parser, lexer y formatter de producción no cambian.** Antes de ampliar la EBNF
se ejecutaron los 36 casos nuevos con el parser/formatter existentes: todos dieron
el resultado previsto. No hubo que relajar rechazos ni introducir exenciones de
formatter para que pasaran.

| Validación final | Resultado |
|---|---:|
| Rust frontend / sema | **161 / 91 PASS** |
| Total Rust disjunto | **252 PASS, sin fallos/ignoradas** |
| Python, reconocedor e inventario | **17 PASS** |
| Corpus de sintaxis actual | **107/107: 79 aceptados y 28 rechazados** |
| Contraste EBNF independiente | **99/99: 72 aceptados y 27 rechazados** |
| Casos sólo parser | **8: 7 aceptados y 1 rechazado** |
| Formatter sin exenciones | **79/79** |
| Entradas parse/parse_* clasificadas | **56 métodos en 20 familias; no cobertura de ramas** |
| Mutaciones de EBNF ensayadas en memoria | **3/3 detectadas** |
| Mutaciones estructurales automatizadas anteriores | **4/4 detectadas** |
| Diferenciales y guardas del loader/visibilidad | **Sin diferencias; ambas referencias intactas** |

No hay tests Rust de harness nuevos en este incremento: se amplían entradas de
agregados existentes. Las 36 fuentes nuevas y los dos casos reclasificados no se
suman como 38 tests Rust. Python añade cinco tests: cuatro de inventario y uno de
identificadores contextuales. Las repeticiones de baseline y sensibilidad tampoco
se suman como casos diferentes.

## 1. Balance del bloque del loader

La inspección, registrada en `balance-loader.json`, identifica:

| Consumidor | Adaptador |
|---|---|
| Prefijado de tipos y parámetros de tipo | `loader_types.rs`, VisitorMut |
| Prefijado de declaraciones/sentencias y ámbitos | `loader_scopes.rs`, VisitorMut |
| Prefijado de expresiones | `loader_prefix.rs`, VisitorMut |
| Resolución transitiva | `loader_transitive.rs`, VisitorMut |
| Collectors de símbolos/patrones | `loader_collect.rs`, Visitor de lectura |
| Visibilidad nativa | `native_visibility_visit.rs`, VisitorMut |

No vuelven a existir los antiguos recorridos recursivos de declaraciones/sentencias/
expresiones en `loader.rs` ni los métodos equivalentes retirados del Checker nativo.
Los archivos de producción de ese bloque quedan **byte por byte iguales a 3.102.8**.

Se conservan deliberadamente la orquestación de nodos raíz, los helpers de política
como bind_decl/name/candidatos, paths, caché y clasificación oficial. `flatten`
recurre sobre un **grafo de módulos**, no es otro recorrido de descendientes AST
que haya que reemplazar mecánicamente por un visitante.

Es un hito local del plan de migración, no una afirmación de equivalencia universal.
El loader congelado aún comparte la dependencia viva de visibilidad; el diferencial
nativo independiente complementa esa prueba en su propio pase. No se retiran
ninguno de los oráculos ni se confunde coincidencia finita con seguridad o
corrección semántica de todos los programas.

## 2. Declaraciones reconciliadas en esta ampliación

Se mantiene **una sola EBNF viva**, `gramatica-base-verificada.ebnf`.
`grammar.ebnf` v2.5 sigue histórica/no normativa y no se modifica.

Se añaden reglas para:

- `const Tipo nombre = expresión;`, con tipo obligatorio en la sintaxis actual;
- enums vacíos, variantes sin carga o con tipos, comas y coma final;
- parámetros y cotas de estructuras genéricas, con campos `nombre: tipo`;
- rasgo/trait con firmas de métodos y tipos asociados opcionales por defecto;
- impl inherente y de rasgo (`para`/`for`), métodos y tipos asociados con `=`;
- primer parámetro de método y receptores mutables, separados de los parámetros
  ordinarios para no ignorar el lookahead real del parser.

Esto contrasta sintaxis implementada, **no adopta esas formas como diseño nuevo**.
No implementa inferencia en parámetros, C0, transferencia ni las propuestas D.
No cambia la grafía del lenguaje para hacerla coincidir con la gramática histórica.

### Dos diferencias que no se deben simplificar

**Primer parámetro de método.** El parser trata un IDENT inicial como receptor,
no como un tipo arbitrario seguido de nombre ni como un parámetro `nombre: Tipo`.
Por eso `method_first` no se reemplaza por `parameter`. La semilla describe formas
acotadas comprobadas, no todos los comportamientos de recuperación ni separadores
omitidos que pudiera admitir el bucle del parser.

**Palabras e identificadores contextuales.** `este`, `self` y `yo` siguen siendo
identificadores en el lexer Rust aunque se usen como literales de receptor en la
EBNF. El reconocedor independiente deja de reclasificarlos globalmente como
keywords sólo por aparecer en una regla: deben seguir sirviendo como nombres y
bases de accesos/asignaciones en cuerpos. Un test comprueba ambas funciones.
No se amplía con ello el léxico a Unicode, interpolación o todos los tokens Rust.

`tipo` es la palabra implementada para el tipo asociado, incluso dentro de un
`trait` escrito en inglés. `type` no es alias hoy y se registra su E072. Es una
descripción de lo observado, no una decisión de diseño bilingüe definitiva.

## 3. Corpus y secuencia de validación

Primero se añadieron **24 positivos y 12 negativos** al corpus, temporalmente con
scope parser-only, y se ejecutaron lexer/parser/fmt actuales sin cambios:
161 pruebas Rust frontend PASS. Los 24 positivos cumplieron ida/vuelta de AST
normalizado e idempotencia, sin añadir exenciones ni alterar normalizaciones.
Los 12 negativos produjeron los códigos esperados.

Después se amplió la EBNF y se contrastaron los 36 nuevos casos; también se pasaron
los dos receptores mutables ES/EN existentes de parser-only a subset. Ninguna de
sus fuentes ni sus expectativas cambió. El resto de las 71 expectativas anteriores
permanece intacto.

Los positivos incluyen pares ES/EN de constantes, enums, estructuras genéricas,
rasgos, impl y receptores; cotas, tipos asociados, defaults y un conjunto integrado.
Los negativos cubren tipo/igual/punto y coma de const, sintaxis histórica de campos,
separadores de struct/enum, enum genérico no implementado, miembros inválidos,
`type` no reconocido, impl sin para y asociado sin igual.

Los códigos requeridos siguen siendo de **presencia**, no una exigencia de ausencia
de errores secundarios ni de texto/orden exactos. No se cuentan excepciones del
reconocedor como rechazos sintácticos válidos: los negativos deben tokenizarse dentro
del léxico acotado y dar un resultado de aceptación normal.

La EBNF no construye AST. La forma de árboles/precedencia se protege además con las
pruebas Rust existentes. Parser PASS no acredita tipos, retornos, validez de un impl
ni ejecución en motores; el análisis C0 sigue fuera de este trabajo.

## 4. Inventario verificable, no porcentaje de cobertura

`tests/gramatica/cobertura-parser.json` clasifica **56 métodos `parse`/`parse_*` en
20 familias**, con reglas EBNF, IDs del corpus y limitaciones explícitas.

Cuatro tests Python comprueban:

1. Que la lista coincide con las firmas del código y no hay duplicados.
2. Que reglas, IDs y archivos referenciados existen; no hay enlaces de cobertura ficticios.
3. Que añadir un método parse_sonda sin revisar el inventario lo hace fallar.
4. Que ninguna familia se etiqueta como integral/certificada y los huecos siguen visibles.

El scanner textual usa las firmas antes del primer cfg(test), con el estilo actual
de declaración. No es un parser Rust ni inventaría helpers de lookahead cuyos
nombres no empiezan por parse. Requiere revisión si cambia el estilo del código.
El inventario se preparó a partir de lectura del parser; **no es un oráculo
independiente ni cobertura ejecutada de líneas/ramas**. Sus 56 clasificaciones no
significan que 56 métodos estén especificados completamente o recorridos al 100 %.

Siguen visibles familias parser-only o restringidas y reglas parcialmente cubiertas:
patrones/if-let/guard-let/match, desestructuración, tipos genéricos contextuales,
cierres `>>`, tipos función/tupla y sufijos opcionales, llamadas/constructores,
consultas/comprensiones, defer, interpolación y superficie nativa/legacy.

## 5. Sensibilidad e integración

Se alteraron reglas **en memoria**, sin escribir ni la EBNF ni el parser originales:

| Mutación | Casos que discrepan |
|---|---:|
| Const sin tipo obligatorio | **4** |
| Struct sin parámetros genéricos | **3** |
| Método sin receptor nominal | **12** |

Se exigió además la detección de un caso concreto por mutación, no cualquier
excepción del reconocedor. Baseline sano y hash de la EBNF intacto al finalizar.
Son tres ensayos locales reproducibles, no nuevos jobs normales de mutación.
El test sintético de inventario sí se repite en la suite Python normal; las cuatro
mutaciones estructurales anteriores siguen automatizadas en copias aisladas.

El runner conserva cinco etapas. Ahora borra y exige además informes frescos de
inventario, parser, formatter y EBNF. Mantiene el verificador de loader con sus
13 informes y dos guardas de referencias. El job `gramatica-ast` ya publica el
directorio completo; no se modifica CI ni se acredita una ejecución remota.

## 6. Calidad y siguiente trabajo

- Fmt, separación estándar/legacy y Clippy frontend all-targets/sema-lib estrictos: exit 0.
- Sema all-targets estricto: exit 101 por los **30 dead_code anteriores de VM sin
  features**, con la misma lista de errores que la evidencia previa.
- Resto de lints sema all-targets con excepción explícita del comando
  `-D warnings -A dead_code`: exit 0. Sin supresión de código/configuración.

**Fase 1b abierta.** El siguiente bloque recomendado es patrones y control
(if-let, guard-let y match), contrastando primero sus límites y guardas; después
seguirán desestructuración y tipos/contextos pendientes. Esto no significa que
toda la gramática integral se pueda completar sólo pegando producciones históricas.
Continúan pendientes can_assign/unificación, fixpoint y evidencia real de VCS/CI.

No se ejecutaron workspace completo, nueva matriz multibackend, sanitizadores,
benchmarks, fixpoint, CI remoto ni commit/PR/release/sellado/subida a Drive. No se
implementó sintaxis nueva, inferencia, C0, transferencia ni una corrección oculta
del parser/formatter. Se preservan también los defectos históricos conocidos que
no forman parte de esta ampliación.

Evidencia, comandos, hashes y parche:
[resultados-gramatica-declaraciones/README.md](resultados-gramatica-declaraciones/README.md).
