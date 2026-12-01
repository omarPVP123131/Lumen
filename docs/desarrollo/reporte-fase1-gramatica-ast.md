# Fase 1: red de seguridad de gramática y AST

**Versión de fuentes: 3.102.2 · validación local · 2026-11-11.**

## Resultado ejecutivo

Se incorporó y ejecutó una primera red de seguridad para la sintaxis **existente**:
corpus positivo/negativo, reconocedor EBNF independiente acotado, pruebas del AST,
visitante mutable y comprobaciones de ida/vuelta del formatter. Se añadió un job
específico de CI. **No se implementó C0 ni se cambió la sintaxis o la semántica del
lenguaje. No se declara cerrada toda la fase 1 del diseño.**

| Verificación ejecutada | Resultado |
|---|---:|
| Pruebas Rust de lexer/parser/fmt | **157 PASS, 0 FAIL, 0 ignoradas** |
| Pruebas unitarias del reconocedor independiente | **12 PASS** |
| Corpus ante lexer/parser Rust | **64/64 expectativas cumplidas** |
| Casos del subconjunto ante EBNF independiente | **45 PASS / 0 FAIL** |
| Raíces de variantes AST recorridas y contrastadas | **79/79** |
| Ida/vuelta de formatter sin deuda | **48/51** |
| Defectos preexistentes de formatter caracterizados | **3**, sin diferencias inesperadas |
| Mutaciones temporales detectadas | **3/3** |
| `cargo fmt --all -- --check` | exit 0 |
| Clippy lexer/parser/fmt, all-targets, `-D warnings` | exit 0 |
| `scripts/verificar_separacion.py` | exit 0 |

Los 157 son el total focalizado, **no 157 tests nuevos**: se añadieron ocho pruebas
Rust agregadas (3 de conformidad, 3 del visitante y 2 del formatter), que ejecutan
internamente el corpus y las fixtures. Hay 11 grupos Rust, incluidos tres doctests
vacíos. Clippy conservó un aviso preexistente de manifiesto por `thiserror` no usado
en lexer; no se eliminó una dependencia ajena al alcance para esconderlo.

## Alcance solicitado y respetado

Se priorizó gramática/AST antes de C0 y de cambios de sintaxis. No se implementaron:

- comprobación nueva de retornos, inferencia de parámetros/resultados o restricciones;
- ediciones de lenguaje, nueva precedencia o retirada de pipes;
- transferencia/invalidez del binding, exclusividad ni cambios de memoria;
- entrada `principal`/`main`, códigos de salida o cambios de backend.

El visitante es infraestructura **aditiva**, exportada por `lumen-parser`; todavía
no sustituye recorridos de loader ni activa una transformación. La versión avanza
de 3.102.1 a **3.102.2** en VERSION, workspace y paquetes de Cargo.lock. La revisión
sellada 0014 y sus evidencias históricas no se reescribieron. No hay nuevo paquete
sellado ni publicación en Drive en esta intervención.

## Entregables incorporados

### 1. Corpus de sintaxis actual

`tests/gramatica/corpus.json` registra **64 fuentes**: **51 aceptaciones** y **13
rechazos**, cada rechazo con al menos un código esperado. El test ejecuta lexer y
parser reales; compara aceptación y presencia de códigos requeridos. Comprueba IDs,
archivos duplicados, ámbitos y fixtures `.nv` huérfanas. No congela todos los errores
secundarios que puede emitir la recuperación del parser.

Se incluyen español/inglés, firmas antiguas, parámetros con dos puntos, genéricos,
valores por defecto, async, lambdas, pipes, structs, contenedores, condicionales,
bucles, receptores `prestado mut`, patrones, consultas, comprensiones, conversiones,
comentarios, importaciones, asignaciones y negativos de sintaxis propuesta aún no
implementada. Los retornos incompatibles/incompletos se caracterizan únicamente
como sintácticamente aceptados; no convierten en correcto el análisis semántico
preexistente ni suplen C0.

**Ajuste explícito de una expectativa inicial:** `sea a, b = (1, 2);` produjo E011.
El parser actual pide repetir el tipo/`sea` para el segundo destino. Se conserva esa
forma como rechazo y se usa `sea a, sea b = (1, 2);` como aceptación. No se cambió el
parser ni se descartó silenciosamente el caso fallido.

### 2. Gramática ejecutable independiente, limitada

Se añadió `docs/spec/gramatica-base-verificada.ebnf` y un intérprete Python sin
dependencias externas (`tests/gramatica/verificar_ebnf.py`). Hace reconocimiento
con consumo completo, memoización, guardia de recursión izquierda y comprobación
de referencias. Tiene 12 pruebas propias; una de ellas permitió detectar y corregir
un caso de tokenización vacía **del nuevo verificador**, no del lenguaje.

**45 casos** están marcados `subset`: **33 aceptaciones y 12 rechazos**. Los
19 restantes son `parser-only` (18 aceptaciones, 1 rechazo). Las dos implementaciones
contrastan las mismas expectativas en esos 45 casos. Un error del léxico acotado
no se acepta como rechazo sintáctico válido.

**Límite importante:** ni esos casos ni la EBNF prueban equivalencia universal. El
léxico Python no reproduce todos los tokens/contextos Rust; la gramática tampoco
pretende hacerlo para todas las construcciones. La referencia histórica
`docs/spec/grammar.ebnf` permanece sin sustituir. El contrato léxico y sus exclusiones
están detallados en [README de pruebas](../../tests/gramatica/README.md).

Además se fijan con aserciones de AST la precedencia vigente de `1 + 2 << 3` y el
agrupamiento explícito de `(1 + 2) << 3`. No se aplica la precedencia propuesta para
una edición futura.

### 3. Visitante y cobertura AST

`crates/lumen-parser/src/visit.rs` expone `VisitorMut` y `walk_*`. Los matches y
las destructuraciones enumeran variantes/campos, sin `..`. Recorre hijos de Program,
DeclOrStmt, Decl, Stmt, Expr, Type y estructuras auxiliares. El orden es **estructural**,
no de ejecución; no resuelve ámbitos ni cambia nombres, spans u operadores.

`ast-variantes.json` contiene **79 raíces**: DeclOrStmt 2, Decl 8, Stmt 22, Expr 32,
Type 15. Las pruebas comparan un paseo vacío con el JSON inicial, y los nodos
visitados con un recuento independiente sobre el árbol serializado. Otro test
contrasta el inventario con las declaraciones reales, y un programa escrito a mano
comprueba la mutación de tipos/defaults/cuerpos de lambdas anidadas.

El visitante y las fixtures iniciales partieron del mismo AST: **su generación no
es una prueba independiente**. Los oráculos JSON/manuales y las mutaciones añaden
comprobaciones; no garantizan semántica de ámbitos ni reemplazan la equivalencia
que hará falta al migrar consumidores.

Experimentos temporales, todos detectados:

1. Omitir el hijo de `Expr::Exito`: falla el recuento de descendientes.
2. Añadir una variante de Expr sin actualizar el visitante: falla compilación.
3. Añadir un campo a DestructureTarget sin actualizar el visitante: falla compilación.

Los tres experimentos devolvieron exit 101 **esperado**. Se restauraron las fuentes
y se repitió la batería completa con exit 0; no quedan mutaciones en el proyecto.

### 4. Formatter: tres defectos existentes, no ocultados

Se ejecutan **51 casos** de parsear → formatear → parsear, igualdad de AST
normalizado e idempotencia. Se eliminan spans y wrappers de agrupación, y se unifica
`void`/`vacio`; no se borran bloques ni se aplana la estructura binaria. Hay además
una prueba de comentarios y URLs dentro de strings.

| Deuda | Hallazgo | Parseo de salida | AST normalizado | Idempotente |
|---|---|---|---|---|
| FMT-001 | `async` se emite como `asincrono` no reconocido | No | No comparable | No |
| FMT-002 | se añade un bloque en cuerpos de `caso`/`defecto` | Sí | Distinto | Sí |
| FMT-003 | un cast acumula paréntesis en cada pasada | Sí | Igual | No |

**48 casos cumplen las cuatro propiedades**. Los tres anteriores permanecen en
la ejecución con una expectativa exacta del defecto observado, no como pruebas
ignoradas. Si cambia el vector (incluso al corregirse), la prueba obliga a revisar
y retirar/actualizar la deuda. Por eso el PASS global significa «caracterización
cumplida y sin diferencias nuevas», **no formatter completamente conforme**.

Los logs iniciales conservan los fallos antes de registrar la deuda. La comparación
de 512 hashes confirma que `lumen-fmt/src/lib.rs`, `parser.rs`, `ast.rs`, lexer y los
motores existentes no se modificaron; los tres defectos no los introdujo una
corrección del formatter en esta fase.

### 5. Integración continua

`tests/gramatica/verificar.py --out RUTA` ejecuta los tests Python, la EBNF y las
pruebas focalizadas Rust con `--locked`, guardando evidencia por etapa. La CI añade
el job `gramatica-ast`, separado del job multibackend pesado, y sube sus artefactos
incluso si falla. **Se verificó el runner local, no una ejecución remota de GitHub.**

## Integridad y evidencia

Evidencias en [`resultados-fase1-d/`](resultados-fase1-d/README.md):

- `final/resultado.json`, logs y JSON de cada capa: ejecución final válida.
- `resumen.json`: recuentos de esta fase, separados de las auditorías anteriores.
- `parser-fmt-inicial.log`, `parser-inicial.log`: hallazgos iniciales sin ocultar.
- `mutaciones.json` y logs: detección de las tres mutaciones/restauración.
- `fuentes-antes.json`, `comparacion-fuentes.json`: 512 archivos previos; ningún
  desaparecido y seis modificados, todos previstos: CI, Cargo.lock, Cargo.toml,
  VERSION, dev-dependencia del formatter y export del visitante en parser/lib.rs.
- `fuentes-finales.json`: hashes de archivos relevantes después de esta fase.

La comparación inicial no abarca toda la documentación ni los archivos nuevos;
README/CHANGELOG y estos entregables se registran en el inventario final. No hay
`.git` en este workspace: no se atribuye la revisión a un commit inexistente.

## Qué queda pendiente

| Pendiente | Estado al terminar |
|---|---|
| Gramática integral reconciliada con el lenguaje real | **No cerrada**: sólo subconjunto ejecutable y corpus finito |
| Cobertura léxica amplia y generación/diferencial sistemático | Pendiente |
| FMT-001, FMT-002 y FMT-003 | Detectados y protegidos; corrección pendiente |
| Migración de recorridos existentes al visitante, especialmente loader | Pendiente; exige equivalencia antes/después |
| Modularización de tipos | Sin cambios |
| Fixpoint | No ejecutado; mantener validación nocturna/prepublicación |
| Workspace completo / sanitizadores / cinco modos en esta fase | No ejecutados; no reutilizar cifras antiguas como resultados nuevos |
| CI remoto | Configurado, no acreditado |
| C0 y posteriores decisiones de lenguaje | Fuera de alcance; no implementados |

**Conclusión:** queda una base de pruebas reproducible y útil antes de tocar C0 o
la sintaxis. Es un avance concreto de fase 1, no una certificación de conformidad
integral ni un cierre de la estabilización. El siguiente paso dentro de esta fase
es resolver la deuda del formatter y ampliar la conformance antes de migrar loader.
