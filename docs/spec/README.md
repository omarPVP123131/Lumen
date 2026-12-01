# Estado de las gramáticas de LÚMEN

Fuentes actuales 3.102.19. Se distingue sintaxis implementada, referencia parcial y diseño futuro.

| Archivo | Estado | Mantenimiento |
|---|---|---|
| `gramatica-base-verificada.ebnf` | Semilla ejecutable ampliada, **subconjunto** de sintaxis actual | Única EBNF que se amplía y contrasta con el corpus |
| `grammar.ebnf` | Histórica v2.5, desfasada, **no normativa** | Congelada; no añadir reglas ni usar como contrato actual |

**No hay una gramática integral certificada.** El parser Rust es la implementación
efectiva; la EBNF y sus pruebas documentan formas acotadas. Si discrepan, hay que
registrar el caso y decidir qué corregir, sin dar por correcto a uno por definición.
No se fusiona la semilla con producciones históricas sin contrastarlas.

## Estado actual 3.102.19

Tipos nominales/genéricos en contextos explícitos de firma/campo/cast; sentencias
ambiguas mantienen comparaciones. E104 rechaza especialización sin llamada/init.
Corpus 308 (203/105), EBNF 270 (177/93), parser-only 38 (26/12), formatter 203/203.
AST incluye Type::Vacio builtin; no aridad/resolución universal por aceptar un tipo.
[Informe y límites](../desarrollo/cierre-fase1b-c0-3.102.19.md).

## Caracterización histórica contextual 3.102.17 — entonces sin ampliar reglas

[Informe IDENT/genéricos](../desarrollo/reporte-ident-genericos.md): 40 fuentes
nuevas y cuatro tests AST manuales distinguen declaración/firma/campo/cuerpo y
expresión. Se conservan EBNF/reconocedor por hash: T sólo habilitado en cuerpo,
nominal opcional y primera posición de método no son uniformes. La aceptación de
`fabrica<entero>` sin llamada descarta argumentos en AST y queda anomalía pendiente.
No se promociona a regla universal ni semántica válida por aceptación.

Corpus 300 (193/107), EBNF 256 (166/90), formatter 193/193 sin exenciones. Las 40
nuevas quedan primero parser-only, 44 en total (27/17), sin cambios previos de
ámbito. La evidencia y paquetes están [en Drive](../desarrollo/RESPALDOS.md), no
en carpetas resultados-* del workspace. Los enlaces históricos a tales rutas se
resuelven dentro del respaldo, no prometen directorios locales actuales.

## Opcionales 3.102.16 — builtin acotado, no IDENT? universal

El [informe de opcionales](../desarrollo/reporte-ebnf-opcionales.md) añade
optional_atom/type_suffix para bases builtin ya descritas. TYPE_SUFFIX consume
el máximo recorrido de preguntas, sin retroceso que preste una al ternario tras
cast sin agrupar; ?: y ?. siguen tokens distintos. En media unidad de >> sólo
consume vacío, dejando TYPE_CLOSE pendiente. Sin cambios productivos.

IDENT? se acepta en ciertos campos/firmas Rust pero no declaración directa según
la sonda: queda fuera de la gramática mantenida en este incremento, no se fuerza
como rechazo universal. Tampoco se implementa acceso seguro por contrastar su
léxico/AST. Corpus 260 (170/90), EBNF 256 (166/90), formatter 170/170 sin exenciones;
cuatro parser-only aceptados. No semántica de tipos, inferencia o gramática integral.
Fase 1b abierta; siguiente IDENT/genéricos/contextos con caracterización previa.

## TYPE_CLOSE 3.102.15 — subconjunto balanceado, sin cambios Rust

El [informe TYPE_CLOSE](../desarrollo/reporte-ebnf-type-close.md) introduce un
terminal contextual para los tres cierres de contenedores builtin ya descritos.
>> sigue siendo token máximo y shift ordinario; TYPE_CLOSE consume sus mitades
con cursor posicional, y sólo otro TYPE_CLOSE puede tomar una mitad pendiente.
No se implementan aquí sufijos ?, genéricos IDENT, tipos función/tupla o aliases.
No todos los contextos que Rust permite tras un medio cierre quedan descritos.

Corpus 236 (154/82), EBNF 231 (149/82), formatter 154/154 sin exenciones; cinco
parser-only aceptados. Los 236 snapshots completos son exactos entre baseline
nuevo y final. La evidencia histórica 3.102.14 está incompleta (27 ausentes de
145, 118 presentes intactos tras reposición lossless de 35); no se regeneran logs
ni se compara con finales históricos ausentes. Fuentes base sí verificadas.
No es gramática integral ni semántica certificada; fase 1b abierta.

## Cierres posicionales 3.102.14 — EBNF aún sin ampliar

El [informe de cierres pendientes](../desarrollo/reporte-cierres-pendientes.md)
corrige el bool global del parser: al consumir >> como cierre de tipo, su segunda
mitad queda inmediata en la copia privada de tokens, no puede escapar. El default
de parse_type emite E021 de tipo ausente. Lexer, gramáticas y reconocedor intactos;
no se divide el ShiftRight ordinario. También se fija pertenencia exterior de ?
en una fuente manual compacta, sin certificar sufijos en EBNF.

Corpus 226 (148/78), EBNF anterior 178 (120/58), formatter 148/148 sin exenciones;
48 parser-only (28/20). Los 206 registros parser previos y las 140 observaciones
formatter anteriores permanecen exactos. Nuevos doce negativos antes silenciosos
se diagnostican; no equivalencia total ni certificación universal de consumo/tipos.
Siguiente TYPE_CLOSE/EBNF contextual; el resto de tipos/contextos sigue pendiente.

## Corrección previa de tipos 3.102.13 — no ampliación EBNF

La [caracterización de cierres de tipos](../desarrollo/reporte-correccion-tipos.md)
reveló dos fallos de ida/vuelta del formatter por un lookahead que no contaba >>.
Se corrige sólo ese helper Rust. Gramática mantenida/histórica y reconocedor
Python intactos; los cuatro tests TYPE_CLOSE propuestos quedan pendientes,
no se presentan como aprobados. Veinticuatro fuentes nuevas siguen parser-only.

Corpus actual 206 (140/66), EBNF anterior 178 (120/58), formatter 140/140 sin
exenciones. Parser-only 28 (20/8). Los 182 registros parser y 124 formatter previos
se conservan exactos. No se certifica todo parse_type ni equivalencia universal.
Las anomalías observadas de cierre pendiente/AST vacío sin diagnóstico se
priorizan antes de certificar cierres contextuales. Tipos de función/tupla,
genéricos IDENT, sufijo ?, aliases y arrays C tras nombre quedan pendientes.

## Desestructuración contrastada en 3.102.12

La [ampliación de desestructuración](../desarrollo/reporte-ebnf-desestructuracion.md)
distingue declaración y reasignación: tipo/sea/let por destino declarado salvo _
desnudo en cola; IDENT simples en reasignación. Se añade tuple_expr ordinaria de
dos o más elementos, anidación/coma final contrastadas; no se reutiliza en patrones
de match ni se incorpora tipo de tupla. _ se mantiene IDENT en el reconocedor de
pruebas, sin cambios al lexer/parser/formatter de producción.

Corpus **182** (124/58), EBNF **178** (120/58), formatter **124/124** sin exenciones.
Dos casos anteriores cambian sólo de ámbito; 22 fuentes nuevas contrastadas antes
de reglas. Los 182 registros completos del parser y 124 formatter son idénticos
antes/después. Cuatro parser-only aceptados: tipos anidados, comprensión, consulta
y binding válido `(a | b)`. No certifica aridad/tipos/asignabilidad/descarte semántico.
Tuplas unitarias/vacías, arrays C tras nombre y contextos/tipos más amplios pendientes.
Siguiente bloque: tipos y léxico contextual, incluido >>. La histórica no se amplía.

## Patrones/control contrastados en 3.102.11

La [ampliación de EBNF de control](../desarrollo/reporte-ebnf-control.md) incorpora
if-let, guard-let y match sobre las correcciones de 3.102.10. No cambian parser,
lexer, formatter ni AST de producción; la gramática histórica sigue congelada.
Corpus **160** (112 aceptados/48 rechazados), EBNF **154** (107/47), formatter
**112/112** sin exenciones. Los 160 registros completos antes/después coinciden.

Patrones con jerarquía recursiva sin BitOr: el pipe separa alternativas de match,
también frente a subexpresiones agrupadas/argumentos/listas/campos. La guarda,
selector y cuerpo usan expresión ordinaria. Se describen brazos secuenciales,
bloques explícitos y defecto opcional final. No se amplían globalmente los
primarios ordinarios para incorporar constructores o tuplas.

Se reclasifican 39 casos previos y se añaden 16 contrastados primero en Rust.
**Seis parser-only** (5/1) permanecen: desestructuración, tipos anidados,
comprensión, consulta, desestructuración sin tipos y binding `(a | b)` de if-let.
Ese binding sí es válido para Rust; queda fuera de la EBNF acotada, no se convierte
en rechazo. Tuplas unitarias, patrones con lambdas/pipeline/ternario/lógica general,
genéricos/keywords en campos y más contextos siguen pendientes. No se certifican
tipos, exhaustividad, bindings ni divergencia por aceptación sintáctica.

Los informes de [diagnóstico previo](../desarrollo/reporte-gramatica-patrones.md)
y [corrección 3.102.10](../desarrollo/reporte-correccion-control.md) se conservan.
La fotografía siguiente documenta la ampliación de declaraciones anterior.

## Cobertura validada de la base 3.102.9

- Corpus **107**: 79 aceptados y 28 rechazados por lexer/parser actuales.
- Contraste EBNF independiente **99**: 72 aceptados y 27 rechazados.
- **8 parser-only**: 7 aceptados y 1 rechazado; no se fuerzan en la EBNF.
- Formatter: los **79 aceptados** cumplen ida/vuelta de AST normalizado e
  idempotencia sin exenciones.

En 3.102.9 se añaden 24 positivos y 12 negativos de constantes tipadas, enums,
estructuras genéricas/con cotas, rasgo/trait, impl inherente/de rasgo, tipos
asociados y receptores de método. Se ejecutaron primero en el parser/formatter
sin cambios. Después se amplió la EBNF y se reclasificaron dos receptores mutables
ES/EN ya existentes, sin cambiar sus fuentes ni expectativas.

Las formas documentadas son las implementadas hoy, no implementación de la
Propuesta D ni aprobación de una sintaxis futura. Por ejemplo, `const` requiere
tipo y nombre, los campos son `nombre: tipo`, los enums no admiten parámetros
genéricos y el asociado se escribe `tipo` incluso dentro de `trait`: `type` no es
alias. No se corrige esa superficie dentro de una prueba de conformidad.

El primer IDENT de método se consume como receptor; no se debe sustituir
`method_first` por el parámetro ordinario. `este`/`self`/`yo` son identificadores
contextuales del lexer, no keywords globales del reconocedor por aparecer como
literales de receptor en una regla.

## Inventario y límites pendientes

[`cobertura-parser.json`](../../tests/gramatica/cobertura-parser.json) clasifica
**56 métodos parse/parse_* en 20 familias**, con reglas, casos y limitaciones.
La suite exige que las referencias existan y que un método nuevo obligue a revisar
el inventario. **No es cobertura ejecutada de líneas/ramas**, no inventaría todos
los helpers de lookahead y no afirma que las familias estén completamente especificadas.

Siguen pendientes patrones y control (if-let/guard-let/match), desestructuración,
tipos/llamadas genéricos contextuales, tipos función/tupla y sufijos opcionales,
consultas/comprensiones, interpolación, defer y superficie nativa/legacy. Los
cierres de tipos anidados `>>` aún requieren reconciliar el lexer independiente
con la separación contextual del parser, sin romper los desplazamientos.

El léxico independiente sigue limitado: no certifica Unicode general, todos los
escapes, comentarios de bloque, numerales alternativos ni interpolación. La EBNF
reconoce sus literales pero no replica toda la tabla de keywords/contextos Rust.
Concordancia finita no demuestra equivalencia para otras entradas.

No crear una tercera EBNF normativa de sintaxis actual. Los bocetos D1/D2/D3 se
etiquetan como **diseño**, no como otra norma implementada.

Contrato y ejecución: [tests/gramatica/README.md](../../tests/gramatica/README.md).
Balance y evidencia: [reporte de declaraciones](../desarrollo/reporte-gramatica-declaraciones.md).
