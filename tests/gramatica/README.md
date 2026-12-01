# Red de seguridad de gramática y AST — fase 1

Estado actual **3.102.19**: cierre acotado fase 1b tipos/genéricos y contrato C0
retornos/entrada, no Propuesta D, inferencia uniforme, ediciones ni transferencia.
[Informe actual](../../docs/desarrollo/cierre-fase1b-c0-3.102.19.md).

Firmas/campos/casts aceptan nominales/genéricos en contextos explícitos. Las
sentencias ambiguas conservan lookahead restringido y comparaciones. La
especialización sin llamada/inicializador se **rechaza con E104** en lugar de
perder argumentos. `Vacio` es variante AST builtin real. Las secciones fechadas
3.102.17 y anteriores al final son **históricas**, no estado actual.

**Resultados fuera del árbol fuente y respaldados en Drive**:
[RESPALDOS.md](../../docs/desarrollo/RESPALDOS.md). Enlaces históricos a carpetas
resultados-* designan rutas del archivo respaldado, no directorios locales actuales.
Se mantienen pruebas/fixtures (incluidos gzip), configuración y documentación.

## Ejecución

Desde la raíz, con Python 3 y Rust estable disponibles:

```sh
export PYTHONDONTWRITEBYTECODE=1
export CARGO_TARGET_DIR=/tmp/lumen-target
python3 tests/gramatica/verificar.py --out /tmp/lumen-gramatica
python3 -m unittest discover -s tests/herramientas -p 'test_workspace_limpio.py' -v
python3 scripts/verificar_workspace_limpio.py
cargo fmt --all -- --check
cargo clippy --locked -p lumen-lexer -p lumen-parser -p lumen-fmt --all-targets -- -D warnings
```

El runner ejecuta cinco etapas (tests Python, corpus EBNF, Rust frontend, loader y mutaciones aisladas) y devuelve fallo si falla cualquiera. Conserva logs,
`cobertura-parser.json`, `ebnf.json`, `parser.json`, `formatter.json`, `loader/`, `mutaciones/` y `resultado.json` en `--out`.
`LUMEN_GRAMMAR_OUT` permite a las pruebas Rust guardar los resultados detallados.
El job `gramatica-ast` de `.github/workflows/ci.yml` ejecuta la batería y publica
artefactos incluso con fallo. Su ejecución remota no se ha acreditado localmente.

## Qué se compara

| Capa | Casos actuales | Contrato |
|---|---:|---|
| Parser real | 308: 203 aceptados, 105 rechazados | aceptación léxica/sintáctica; códigos requeridos en rechazos |
| EBNF independiente | 270: 177 aceptados, 93 rechazados | consumo completo, sin llamar al lexer/parser Rust |
| Sólo parser | 38: 26 aceptados, 12 rechazados | caracterización explícitamente fuera de la EBNF acotada |
| Formatter | 203 aceptados: 203 cumplen | parsear → formatear → parsear, comparar AST normalizado e idempotencia |
| Fixture estructural AST | 80 raíces | 2 DeclOrStmt, 8 Decl, 22 Stmt, 32 Expr, 16 Type (incluye Vacio) |

`corpus.json` enumera cada `.nv` una sola vez. La prueba Rust comprueba además que
no existan fixtures de fuente huérfanos, IDs duplicados o ámbitos desconocidos.
**No usar un AST de entrada rechazada como programa válido.** Los tres controles antes aceptados silenciosamente ahora se rechazan con E017; `bloques_ausentes_ya_no_se_aceptan_como_programa_vacio` protege ese contrato. La recuperación parcial no se rediseña.
`expected_codes` exige presencia, no orden, texto exacto ni ausencia de diagnósticos
secundarios de recuperación. La expectativa no es una comprobación semántica:
los dos casos `retorno_*_caracterizacion` se aceptan por el parser y **no** afirman
que comprobar retornos sea correcto. Eso lo comprueba la batería semántica C0 separada.

### EBNF acotada, no equivalencia integral

`docs/spec/gramatica-base-verificada.ebnf` es una referencia ejecutable limitada.
**No sustituye ni certifica** la antigua `docs/spec/grammar.ebnf`, y no se presenta
como descripción completa del lenguaje. Los 256 ejemplos marcados `subset` se
contrastan con sus expectativas tanto en Rust como en un reconocedor Python
independiente. Una concordancia finita no demuestra equivalencia para otras entradas.
Tampoco el reconocedor EBNF construye AST: la precedencia se protege adicionalmente
con aserciones directas sobre árboles del parser (`1 + 2 << 3` y agrupación explícita).

Léxico independiente limitado a enteros decimales, decimales simples, strings con
comillas dobles/escapes, identificadores con inicio ASCII y continuación `\w`,
espacios, comentarios `//` y puntuación presente en la gramática. No certifica
Unicode general, notaciones numéricas adicionales, interpolación, todos los escapes,
comentarios de bloque del lenguaje ni todo el léxico contextual de Rust.
TYPE_CLOSE sí describe cierres balanceados > y mitades posicionales de >> en los
tres contenedores builtin, manteniendo tokenización máxima y shifts ordinarios.
TYPE_SUFFIX consume vacío ante una mitad pendiente, que sólo toma otro TYPE_CLOSE.
Sobre tokens completos consume el máximo recorrido de ?, sin retroceso; ?: y ?.
son atómicos y no sufijos. No se afirman todos los usos
posicionales de medio cierre que Rust puede admitir tras un cast. La EBNF reconoce sus propias palabras literales; no
replica la tabla completa de keywords reservadas de Rust. Tampoco reproduce todas
las ambigüedades/contextos del parser. Los casos fuera de este contrato están
marcados `parser-only`, no se fuerzan como rechazos de la EBNF.
Un error léxico del reconocedor **hace fallar** el caso, incluso si se esperaba
rechazo: no se confunde un error del verificador con un rechazo sintáctico válido.

`test_ebnf.py` verifica consumo completo, alternativas, opcionales, repetición
anulable, recursión, errores y categorías léxicas y receptores contextuales (13 pruebas).
`test_cobertura.py` añade cuatro tests del inventario y `test_control.py` cuatro
contratos de gramática mantenida; `test_desestructuracion.py` añade otros cuatro.
`test_tipos_contextuales.py` activa cuatro tests pendientes y `test_type_close.py`
añade cuatro de cursor/matriz; `test_opcionales.py` añade cuatro:
**37 Python** en total, no pruebas del parser Rust. Los nombres este/self/yo siguen siendo IDENT aunque
aparezcan como literales de receptor; no se reservan globalmente.

### Ampliación 3.102.9 e inventario revisable

Se añaden 24 positivos y 12 negativos de constantes, enums, structs genéricos,
rasgo/trait, impl, tipos asociados y receptores. Primero pasan en el parser y
formatter sin cambios; después en la EBNF ampliada. Dos receptores mutables ES/EN
existentes pasan de parser-only a subset sin cambiar fuente ni expectativa.
`method_first` distingue el primer parámetro de método del parámetro ordinario;
`tipo` es la palabra actual del asociado, `type` sigue rechazado. No se implementa
Propuesta D ni se corrige sintaxis del lenguaje en estos tests.

`cobertura-parser.json` inventaría 56 métodos parse/parse_* del parser en 20 familias,
con reglas EBNF, IDs del corpus y límites. Se exige inventario exacto y enlaces
existentes; un método sintético nuevo debe provocar fallo. El scanner textual
trabaja antes de cfg(test) y requiere revisión si cambia el estilo de firmas.
**No es cobertura ejecutada de líneas/ramas ni 56 métodos totalmente especificados**.
Los helpers de lookahead sin ese prefijo y la gramática integral siguen fuera de
esa afirmación. Familias parser-only/restringidas y huecos permanecen explícitos.

El runner elimina antes de empezar treinta y un informes frontend y exige que se
generen todos: inventario, parser, formatter, EBNF, bloques-ausentes, fotografía
completa del corpus, bloques-recuperacion, bloques-eof, ramas-vacias y
lambda-rechazada, contrato-match, contrato-bindings, contrato-desestructuracion y
contrato-guiones, contrato-cierres-tipos, contrato-tipos-cast, anomalias-cierres-tipos,
limites-lookahead-tipos, contrato-fmt-tipos, diagnostico-cierre-sobrante,
diagnostico-tipo-ausente, recuperacion-cierres-tipos, sufijos-cierres-tipos y
matriz-type-close, matriz-opcionales, contrato-opcionales-niveles y
contrato-opcionales-contextos, contrato-ident-contextos, contrato-genericos-ambito,
contrato-genericos-expresiones y contrato-genericos-cierres. Conserva el verificador separado del loader con sus trece
informes y dos guardas. En 3.102.9 se detectaron tres mutaciones de declaraciones;
en 3.102.11, cinco de patrones/control, siempre en memoria sin modificar originales.
No son jobs normales de mutación de producción.

### Formatter: invariantes positivas, sin exenciones

El AST se compara sin spans ni wrappers `Grouping`; se unifica únicamente la
ortografía de `void`/`vacio`. Se conservan la estructura binaria, los bloques,
los tipos, los valores y los demás campos. No se ejecutan programas ni se prueba
preservación semántica universal. Comentarios/URLs tienen además una prueba directa.

En 3.102.2 se caracterizaron tres defectos preexistentes. En **3.102.3 quedan
corregidos**: FMT-001 emite `async` reconocido, FMT-002 no inventa ni elimina bloques
en casos/default y FMT-003 no duplica los paréntesis de casts al reimprimir Grouping.

Las **203 fuentes aceptadas** cumplen las cuatro propiedades (formateo, reparseo,
AST normalizado igual e idempotencia). En 3.102.10, de las 107 observaciones del
diagnóstico anterior se retiraron sólo tres por rechazo real del parser, no por
exención: se corrigieron dos pérdidas de else vacío y otras 102 quedaron iguales.
En 3.102.11 se añadieron ocho (112); en 3.102.12 se conservan exactamente
aquellas 112 y se añaden doce (124). La matriz adicional de ramas vacías aporta 44
entradas ES/EN, incluidas ausencia de else y cadenas/anidamiento. Se retiró
`known_fmt_issue` de las fixtures; introducirlo de nuevo hace fallar la prueba.
No hay fallos eximidos ni `ignore`. Dos pruebas agregadas adicionales cubren 12 fuentes escritas a mano,
casts en varios contextos, casos vacíos/anidados/con bloques explícitos, sombreado,
comentarios y varias pasadas con sangría de dos/cuatro espacios. Los logs de fase 1a
conservan los defectos como fotografía histórica, no como estado vigente.

La primera fixture `sea a, b = (1, 2);` no se aceptó: hoy el parser requiere
`sea a, sea b = (1, 2);`. Se conserva la primera como rechazo E011 y se usa la
segunda como aceptación; no se cambió el parser para adaptar la expectativa.

## Visitante AST

`lumen_parser::visit::{VisitorMut, walk_*}` proporciona recorrido mutable de nodos
hijos, en orden estructural de campos, **no orden de evaluación**. No aplica reglas
de ámbito por sí mismo ni reescribe nombres, spans, operadores u otros metadatos
escalares. Los overrides pueden delegar a `walk_*` y omitir descendientes de manera
intencional. El prefijado y la resolución transitiva del loader usan adaptadores mutables. Los collectors usan `lumen_parser::visit_ref::{Visitor, walk_*}`, interfaz de sólo lectura sin clonar el AST.

Los matches/destructuraciones enumeran variantes y campos sin `..`, de forma que
una ampliación requiere revisión al compilar. Las pruebas usan:

1. Inventario contrastado con las declaraciones de los cinco enums en `ast.rs`.
2. 79 fixtures serde con hijos poblados; oráculo sobre el árbol JSON, no el walker,
   cuenta nodos y detecta omisión/duplicación. El paseo vacío debe preservar el JSON.
3. Un programa escrito a mano verifica mutaciones en defaults, tipos y lambdas anidadas.

La generación inicial de visitante y fixtures partió del AST existente: **no son
oráculos independientes entre sí**. El recuento JSON, la prueba manual y los
experimentos de mutación aportan comprobaciones adicionales, no una demostración
formal. Los recuentos no certifican orden de ejecución ni semántica del loader.
Los nombres unitarios de Type usados por el oráculo no deben usarse como texto de
marcadores en fixtures. El inventario textual es deliberadamente simple y debe
revisarse si cambia el estilo de declaración de enums.

`verificar_mutaciones.py` automatiza cuatro ensayos: omitir el hijo de Expr::Exito
en cada walker (mutable y de lectura), añadir una variante de Expr y añadir un
campo a DestructureTarget. Variante/campo deben fallar en ambos archivos. Usa una copia
temporal de lexer/parser/fixtures con su **propio target aislado**; jamás modifica
los fuentes originales. Primero exige una copia sana que apruebe las cinco pruebas
de ambas suites de visitante; luego fallos específicos (no cualquier fallo de build); finalmente
exige restauración sana y hashes originales sin cambios. Se ejecuta en cada runner
normal y por tanto en el job de CI. Sus logs y JSON distinguen exit 101 esperado de
un problema del entorno. Son cuatro mutaciones finitas, no prueba formal de toda
regresión posible. En la primera preparación de esta automatización se detectó una
reutilización indebida de binarios entre copias con target compartido; se corrigió
con aislamiento y se reconstruyó antes de la validación final.

## Pendientes

- Continuar gramática integral por patrones/control (if-let/guard-let/match), desestructuración y tipos/contextos pendientes; ampliar léxico/corpus sin proclamar equivalencia universal.
- Revisar el balance del bloque de loader: prefijado, resolución transitiva, collectors y visibilidad nativa ya tienen adaptadores. Mantener ambas referencias y diferenciales; el loader congelado sigue compartiendo el resolver vivo y no es por sí solo su oráculo independiente.
- Modularizar tipos y validar fixpoint en la cadencia de nightly/prepublicación.
- Workspace completo, ejecución remota de CI y verificación multibackend después de
  futuras migraciones. Esta batería focaliza lexer/parser/fmt y sema (con sus
  dependencias de pruebas), no equivale a probar todo el workspace.
- C0 y demás cambios de diseño siguen pendientes, fuera de esta implementación.

Estado/evidencia de la corrección del formatter: [revisión actualizada, §16](../../docs/desarrollo/revision-tecnica-propuesta-d-actualizada.md).
Fotografía histórica: [fase 1a, 3.102.2](../../docs/desarrollo/reporte-fase1-gramatica-ast.md).


## Diferencial del loader (3.102.8)

```sh
python3 tests/gramatica/verificar_loader.py --out /tmp/lumen-loader
```

Comprueba el hash de `loader_reference.rs` fijado en `loader-referencia.json` y
comprueba también la referencia independiente de visibilidad nativa 3.102.7, y
corre la suite de sema con catorce tests agregados de equivalencia/sensibilidad. La
referencia es sólo de pruebas; no regenerarla para aceptar diferencias. Se
comparan AST completos sin quitar spans y errores estructurados. El runner normal
incluye esta etapa automáticamente. No se acreditan ejecución de programas en
cinco motores ni corrección semántica universal mediante esta prueba.

La cobertura de disco enumera todos los 319 ejemplos/módulos estándar como raíces
y los 43 módulos estándar como imports; no omite errores. Hay además 16 escenarios
de memoria, 79 raíces AST, 20 fuentes adicionales de ámbitos y 136 comparaciones
de tipos (34 entradas en cuatro contextos). Algunos errores y aceptaciones defectuosas previos se
conservan explícitamente como caracterización, no como comportamiento correcto.
Se añaden 395 comparaciones de resolución transitiva de AST (79 × cinco contextos),
52 de fuentes manuales (26 × candidato único/ambiguo) y ocho escenarios multimódulo.
Se comparan también locales finales y el vector de diagnósticos previo al aplanado,
sin ordenar ni deduplicar este último. No son 455 tests adicionales del harness.
Se añaden 79 comparaciones de símbolos de módulo y 32 expresiones de patrón en
tres estados (96), más 29 contratos manuales (16 módulos y 13 patrones). Se comparan
conjuntos completos y AST sin mutación. Estas 204 filas son dos tests agregados;
la suite frontend añade además dos tests del visitante de lectura. La generación
inicial de ese walker parte del mutable: no son oráculos independientes entre sí;
el recuento JSON y las fuentes/mutaciones manuales complementan la comprobación.
La visibilidad nativa añade tres agregados: 666 comparaciones de raíces/patrones,
136 de fuentes, cuatro contratos de diagnósticos/privilegios y una caracterización
del rechazo E092 de nombres lowered en fuente. Son 806 comparaciones old/new más
un caso negativo de parser, no 807 tests nuevos. La referencia independiente del
resolver tiene su propio código y NativeSymbol; no llama a producción.
Ver [continuación nativa](../../docs/desarrollo/reporte-visibilidad-nativa.md).
El runner borra y exige 13 informes: disco/memoria/AST/tipos/ámbitos,
transitivos-{ast,fuentes,modulos}.json, colectores-{ast,fuentes}.json y
visibilidad-{ast,fuentes,contratos}.json. Exige intactos ambos oráculos, sin
regenerar sus hashes para aceptar diferencias. Las cuatro mutaciones locales de
visibilidad se detectaron/restauraron byte por byte; no son jobs normales que
muten producción. Las cuatro mutaciones estructurales continúan en copias aisladas.

La referencia del loader sigue llamando al mismo resolver de visibilidad de
producción. El nuevo diferencial directo del pase cubre ese punto ciego en los
casos medidos; no se presenta el contraste end-to-end como independiente de esa
dependencia. Ambos comparten AST/parser y no prueban seguridad universal.

`flatten` sigue recorriendo el grafo de módulos, no un AST de descendientes que
haya que convertir mecánicamente al visitante. El siguiente paso es el balance de
este bloque y la reconciliación de gramática integral. Fase 1b sigue abierta.

## Correcciones 3.102.10 y diagnóstico histórico

- `control_bloques.rs`: cuatro tests de snapshot, matriz de recuperación (20),
  matriz EOF (9) y vector exacto de lambda ya rechazada (1). Los AST de las dos
  matrices se comparan con el baseline, sin rediseñar recuperación.
- `conformidad.rs` del formatter añade una matriz de 44 fuentes (un test), no 44
  tests de harness. La comparación AST no pierde campos adicionales.
- De los 144 registros completos, 140 son idénticos. Tres diagnósticos nuevos
  cierran los controles malformados; el cuarto afecta a `retorno_lambda_d` por la
  deduplicación existente, sin cambiar su rechazo. Se comprueba el vector entero.
- El [runner de correcciones](../../docs/desarrollo/resultados-correccion-control/README.md)
  y sus comparadores/sensibilidad conservan antes/después y los códigos reales.
  Frontend 169 + sema 91 = 260 Rust PASS; Python 17. No se suman ejecuciones
  baseline/sensibilidad ni entradas de matrices como tests adicionales.
- `resultados-gramatica-patrones/ejecutar.py` apunta a fuentes vivas, no a una copia
  congelada del parser/formatter anterior. No debe ejecutarse sobre su directorio
  histórico para intentar reproducir los fallos ya corregidos: sobrescribiría
  aquella evidencia. Sus informes conservados documentan la ejecución anterior.

El siguiente paso de aquella entrega era ampliar EBNF contextual de patrones/control,
abordado a continuación. No se certifica una gramática integral, C0 ni semántica
por aceptación sintáctica.


## EBNF de control 3.102.11

- Dieciséis fuentes nuevas (8/8) se ejecutaron primero parser-only y sin cambiar
  producción. Treinta y nueve casos anteriores cambian sólo de ámbito a subset;
  después se incorporan también los 16 nuevos: 55 reclasificaciones desde baseline.
- Seis casos siguen parser-only: desestructuracion, tipos_anidados, comprehension,
  consulta, desestructuracion_sin_tipos y control_iflet_or_agrupado. El binding
  `(a | b)` sigue aceptado por Rust, aunque la EBNF no lo incluya. Tuplas unitarias,
  lambdas/pipeline/ternario/lógica general de patrón y genéricos/contextos más
  amplios no se certifican. No confundir este límite con rechazo del parser.
- `control_patrones.rs` añade dos tests manuales de AST: alternativas/rangos,
  guarda/selector BitOr, scope explícito y defecto vacío; IfLet/GuardLet compuestos.
  Sus dos informes se exigen frescos en el runner. No son 16 tests Rust nuevos.
- `test_control.py` añade cuatro tests de la EBNF mantenida: constructores,
  recursión sin BitOr, límites de brazos/default y alcance declarado. Los cuatro
  fallaban sobre la gramática anterior y pasan con la nueva; los 99 resultados
  anteriores se mantienen exactos.
- Cinco mutaciones en memoria detectadas por casos centinela (7/4/4/2/1), sin
  errores del reconocedor ni edición de originales. No sustituyen las cuatro
  mutaciones estructurales, también repetidas.
- Final: 171 frontend + 91 sema = 262 Rust PASS, 21 Python. Los 160 registros
  completos y 112 observaciones de formatter coinciden entre etapas; los 144 y
  104 anteriores también coinciden con 3.102.10. Se repiten referencias y
  diferenciales sin diferencias; Clippy sema all-targets mantiene bloqueo previo.

[Informe](../../docs/desarrollo/reporte-ebnf-control.md) y
[evidencia](../../docs/desarrollo/resultados-ebnf-control/README.md).
El siguiente paso de aquella entrega era desestructuración y tipos/léxico contextual.
No se certifica una gramática integral.


## Desestructuración 3.102.12

- Veintidós fuentes nuevas (12/10) pasan primero en Rust/formatter; dos casos
  anteriores, desestructuracion y desestructuracion_sin_tipos, cambian sólo de
  scope a subset. Luego los 22 nuevos también: 24 reclasificaciones, no 24 fuentes.
- Declaración y reasignación tienen reglas distintas. El primero y cada destino
  declarado requieren tipo/sea/let, salvo _ desnudo posterior; reasignación sólo
  IDENT. Campos/índices y destinos parentizados múltiples se conservan como rechazos.
- Tupla valor de dos o más, anidada/con coma final: expression ordinaria, no
  control_pattern. No altera BitOr en patrones ni permite coma final en llamadas.
  Sin certificar tupla unitaria/vacía, tipo de tupla o semántica/aridad/asignabilidad.
- _ conserva IDENT en el léxico del reconocedor de pruebas aunque sea literal EBNF.
  No se cambia lexer Rust. `desestructuracion.rs` añade dos tests AST de variantes,
  nombres/tipos, None/Some(Infer), guiones y orden de tuplas; dos informes frescos.
- `test_desestructuracion.py` añade cuatro tests, rojos antes de reglas y verdes
  después; total 25 Python. Cinco mutaciones en memoria detectadas por 2/2/4/1/3
  casos, sin errores del reconocedor ni edición de originales.
- Final: 173 frontend + 91 sema = 264 Rust PASS, 25 Python; corpus 182 (124/58),
  EBNF 178 (120/58), formatter 124/124 sin exenciones. Los 182 registros parser y
  124 observaciones formatter son idénticos entre etapas, incluidos los 160/112
  previos de 3.102.11. Ambos diferenciales/guardas y cuatro mutaciones estructurales
  se repiten. Clippy sema all-targets mantiene bloqueo conocido de VM.
- Quedan cuatro parser-only aceptados: tipos_anidados, comprehension, consulta y
  control_iflet_or_agrupado. La aceptación no certifica semántica ni todo el lenguaje.

[Informe](../../docs/desarrollo/reporte-ebnf-desestructuracion.md) y
[evidencia](../../docs/desarrollo/resultados-ebnf-desestructuracion/README.md).
Fase 1b abierta; siguiente tipos/léxico contextual con pruebas antes de reglas.


## Corrección previa de tipos 3.102.13

- Se empezó por caracterizar >> y tipos builtin anidados; el baseline estricto
  falló en dos nuevas fuentes con resultado. Se conservan ambas y el log rojo.
  El formatter emitía Resultado<...>> pero el lookahead no reconocía el cierre
  ShiftRight; se corrige sólo ese helper con profundidad >=2, sin aceptar sobrante.
- EBNF histórica/mantenida, lexer y reconocedor Python intactos. Las 24 fuentes
  nuevas (16/8) siguen parser-only; ninguna expectativa/scope anterior cambia.
  Los cuatro tests Python propuestos de TYPE_CLOSE dan 3 fallos/1 error antes:
  se conservan en evidencia/pendiente, fuera de la suite activa, no aprobados.
- Final: 269 Rust = 178 frontend + 91 sema; 25 Python activos. Cuatro tests parser
  y uno formatter nuevos; 206 corpus (140/66), EBNF anterior 178 (120/58), 28
  parser-only (20/8), formatter 140/140 sin exenciones y contrato dirigido 6/6.
- Los 206 snapshots completos originales del parser son iguales, incluidos los
  182 previos. Las 124 observaciones formatter previas iguales; de las 140 totales,
  138 iguales y dos corregidas, sin cambiar texto emitido ni normalización.
  El cambio de comportamiento está en el reparseo de las salidas capitalizadas.
- Diecinueve informes frontend frescos; trece del loader/dos guardas y cuatro
  mutaciones estructurales repetidas. Dos nuevas regresiones temporales del helper
  detectadas con finally, hash y controles restaurados; compilación fallida no
  cuenta como detección. Clippy sema estricto mantiene el bloqueo VM conocido.
- Se conservan como anomalías, no sintaxis certificada: medio cierre pendiente
  tras lista<entero>>, escape a otra declaración y lista<lista<>> que retorna
  AST vacío sin diagnóstico. No se declara resuelto pending_greater ni fidelidad
  universal por ausencia de errores. Se prioriza este límite antes de TYPE_CLOSE.

[Informe](../../docs/desarrollo/reporte-correccion-tipos.md) ·
[Evidencia](../../docs/desarrollo/resultados-ebnf-tipos/README.md).
Fase 1b abierta. Sin inferencia/C0/transferencia, sintaxis nueva ni gramática integral.


## Cierres posicionales 3.102.14

- Sin pending_greater global: eat_type_greater materializa dos Greater sólo en
  copia privada de tokens al consumir cierre. Segundo carácter inmediato con
  span propio; no escapa a nombres/declaraciones. Default parse_type emite E021
  «Se esperaba un tipo», span inesperado y «Escribe un tipo válido». Lexer,
  ShiftRight ordinario, AST/formatter, gramáticas y reconocedor intactos.
- Tres tests deseados rojos antes de producción (el intento inicial que no
  compilaba se conserva y no cuenta). Cuarto test contra parser original muestra
  pertenencia exterior de ? tras >> como > >. Contrato anterior de anomalías se
  convierte explícitamente a rechazo, no se suma como nuevo ni se borra baseline.
- Veinte fixtures nuevos (8/12), todos parser-only; las doce negativas antes
  silenciosas se diagnostican. Corpus 226 (148/78), EBNF anterior 178 (120/58),
  parser-only 48 (28/20), formatter 148/148 sin exenciones. Cero cambios de fuentes,
  expectativas o scopes anteriores. Los 206 registros parser previos exactos;
  214 actuales exactos y doce nuevos negativos cambiados, con diferencias completas.
  Léxico 226 y formatter 148 completos exactos, incluidos los 140 formatter previos.
- Dos fuentes manuales inválidas de límites cambian AST/códigos, declaradas; una
  fuente manual compacta de sufijo cambia tipo. No se ocultan bajo equivalencia
  total. Contratos directos exigen vectores completos y spans de errores, cero
  suprimidos y recuperación a imprimir(99) sin aceptar declaración incompleta.
- Final 273 Rust = 182 frontend + 91 sema; cuatro tests nuevos, 25 Python activos.
  Veintitrés informes frontend frescos, trece loader/dos guardas. Tres mutaciones
  nuevas detectadas, seis experimentos con controles/restauración/hashes; cuatro
  estructurales anteriores repetidas. Clippy sema estricto sigue bloqueado por VM.
- Test histórico de loader para firma silenciosa cambia a Parse/E021 exacto en
  ambas rutas. Log fallido conservado; no cambia loader productivo ni referencias.
  Doce informes anteriores exactos, memoria cambia sólo ese caso y sin diferencias
  entre rutas. No certifica corrección del parser por compartirlo ambas rutas.

[Informe](../../docs/desarrollo/reporte-cierres-pendientes.md) ·
[Evidencia](../../docs/desarrollo/resultados-cierres-pendientes/README.md).
Fase 1b abierta; siguiente TYPE_CLOSE/EBNF contextual. Sin gramática integral,
C0/inferencia/transferencia ni recuperación/consumo/tipos universalmente resueltos.


## TYPE_CLOSE 3.102.15

- Token contextual posicional sólo en los tres cierres builtin de la EBNF. La
  tokenización conserva >>, no fusiona > > y no cambia Rust. Paridad del cursor
  integra claves memo; alternativas/llamadas no comparten flag pendiente. Una
  mitad sólo se consume con otro TYPE_CLOSE, no literal/categoría ordinaria/EOF.
- Cuatro tests Python propuestos 3.102.13 activados byte por byte y cuatro nuevos;
  rojo previo por terminal inexistente conservado, no rechazo válido. Final 33
  Python, Rust sin nuevos tests 273 = 182 frontend + 91 sema. Matriz sintética
  63 variantes/189 evaluaciones/75 fuentes únicas, no tests adicionales ni Rust.
- Diez fuentes nuevas (6/4) pasan primero parser/formatter como parser-only.
  43 anteriores + diez nuevas pasan a subset, cero fuentes/expectativas/códigos
  anteriores modificados. Corpus 236 (154/82), EBNF 231 (149/82), formatter 154/154
  sin exenciones. Quedan cinco parser-only aceptados: comprensión, consulta,
  binding OR válido agrupado, llamada genérica y sufijo opcional.
- Los 236 registros completos parser y 154 observaciones formatter son exactos
  baseline nuevo/final. 178 resultados EBNF previos, nueve contratos manuales y
  trece informes loader exactos. Seis mutaciones en memoria detectadas por
  26/1/6/1/1/5 diferencias; dos centinelas son gramáticas pequeñas, no corpus.
  Cero errores del reconocedor cuentan como detección; hashes originales intactos.
- Veinticuatro informes frontend frescos y trece loader/dos guardas; cuatro
  mutaciones estructurales repetidas. Clippy sema estricto mantiene bloqueo VM.
- Evidencia anterior 3.102.14 incompleta: de 145, 62 ausentes inicialmente fuera
  del respaldo loader; se repusieron 35 sólo de bytes existentes/hash idéntico.
  Quedan 27 ausentes y 118 presentes intactos, sin regenerar logs ni cambiar su
  manifiesto. Fuentes base verificadas (800 hashes); baseline nuevo identificado,
  no finales históricos recreados. Respaldo completo actual además del loader.

[Informe](../../docs/desarrollo/reporte-ebnf-type-close.md) ·
[Evidencia](../../docs/desarrollo/resultados-ebnf-type-close/README.md).
Fase 1b abierta; siguientes sufijos/contextos o genéricos IDENT con pruebas previas.
Sin gramática integral, inferencia/C0/transferencia ni semántica certificada.


## Opcionales builtin 3.102.16

- Se caracteriza primero AST, léxico y contextos en sonda de 22 fuentes. ? repetido
  anida Opcion, dentro/fuera de contenedor cambia nivel. IDENT? difiere por contexto
  (firma/campo válido, declaración directa rechazada); queda fuera. No se implementa
  acceso seguro por conservar SafeFieldAccess y QuestionDot en contrato manual.
- TYPE_SUFFIX consume cero o más Question con máximo recorrido, **sin retroceso**.
  `dato como entero ? uno:dos` rechazado; agrupado se acepta como Ternary, ?: como
  Elvis. `entero? :` de patrón no equivale a `entero?:`. ?: y ?. son tokens máximos
  distintos. Ante media unidad de >> sólo consume vacío, sin saltarla; TYPE_CLOSE
  y patrones recursivos sin BitOr se conservan. optional_atom limita a bases builtin.
- Veinticuatro fuentes nuevas (16/8) primero parser-only pasan parser/formatter
  antes de reglas; dos tests Rust AST nuevos pasan también. Cuatro Python rojos
  previos, 231 EBNF anteriores verdes. Un caso previo (cierre_opcion_sufijo) y
  las 24 nuevas se reclasifican: 25 scopes, no 25 fuentes nuevas ni cambios de
  fuente/aceptación/códigos/ida-vuelta anteriores.
- Final 275 Rust = 184 frontend + 91 sema, dos tests nuevos; 37 Python, cuatro
  nuevos. Corpus 260 (170/90), EBNF 256 (166/90), formatter 170/170 sin exenciones.
  Los 260 registros completos parser y 170 formatter exactos antes/después,
  236/154 previos coinciden con 3.102.15. Once contratos manuales, 231 resultados
  EBNF previos y trece informes loader exactos. Cuatro parser-only aceptados:
  comprehension, consulta, control_iflet_or_agrupado y cierre_generico_llamada.
- Matriz sintética 64 variantes/fuentes únicas, no tests adicionales/corpus Rust;
  anterior TYPE_CLOSE exacta. Veintisiete informes frontend frescos, trece loader/
  dos guardas. Seis mutaciones en memoria detectadas por 16/1/3/3/35/1 diferencias,
  cero errores del reconocedor como detección y hashes intactos. Cuatro mutaciones
  estructurales previas repetidas; Clippy sema estricto mantiene bloqueo VM.
- Respaldo completo 3.102.15 repone 67 ausentes, 112 hashes previos verificados;
  sin regeneración histórica. Respaldo completo actual probado en copia y rechazo
  de corrupción. Brechas históricas 3.102.14/3.102.10 siguen declaradas, no reparadas
  por recuperar otra entrega.

[Informe](../../docs/desarrollo/reporte-ebnf-opcionales.md) ·
[Evidencia](../../docs/desarrollo/resultados-ebnf-opcionales/README.md).
Fase 1b abierta: siguiente IDENT/genéricos/contextos, primero pruebas. Sin gramática
integral, C0/inferencia/transferencia/ediciones, semántica/asignabilidad certificadas.


## Caracterización IDENT/genéricos 3.102.17

Sin cambios en las reglas/reconocedor/productivo: primero 40 fuentes, AST manuales,
spans/tokens/léxico/diagnósticos/suprimidos, y formatter previo de 23 aceptadas.
Luego corpus 300 (193/107), EBNF 256 (166/90) sin ampliación, formatter 193/193
sin exenciones. Las 40 nuevas permanecen parser-only; 44 en total (27/17), sin
cambiar scopes anteriores. Aumento deliberado de caracterización pendiente,
no rechazo Rust validado automáticamente por una EBNF que no lo describe.

Cuatro tests Rust nuevos, no 40: 188 frontend + 91 sema = 279 PASS. Python gramática
sigue en 37; cuatro tests de higiene nuevos se ejecutan aparte, 41 combinados.
Los 260 registros completos parser/170 formatter/256 EBNF anteriores exactos;
nueve contrato-* y dos matrices previos, trece loader exactos; referencias y 94
archivos Rust anteriores intactos. Cinco etapas runner, 31 informes frontend frescos.
Clippy sema all-targets estricto sigue bloqueado por mismos 30 dead_code VM.

Se distinguen tipos nominales/opcionales, T habilitado en cuerpo pero no firma,
GenericStruct frente a Call/StructInit y Binary de comparación, cierres y errores.
`fabrica<entero>` sin llamada descarta argumentos y produce Ident: anomalía pendiente,
no feature válida ni reparada por pasar formatter. La EBNF no construye AST y
puede aceptar algunas cadenas por comparación; concordancia no certifica type_args.

[Informe](../../docs/desarrollo/reporte-ident-genericos.md) ·
[Respaldos externos](../../docs/desarrollo/RESPALDOS.md).
Fase 1b abierta; siguiente frontera EBNF contextual sin generalización incidental.
