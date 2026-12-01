# Loader: collectors de símbolos y patrones, y revisión de recorridos restantes

**Fuentes 3.102.7 · continuación de fase 1b · validación local.**

## Resultado ejecutivo

Los collectors `collect_module_declarations` y `collect_pattern_idents` delegan
ahora en adaptadores de un **visitante de sólo lectura**. No se clona el AST ni se
pide acceso mutable para una operación que sólo recoge nombres. Se conservan
los límites de nivel superior, los bordes selectivos de patrones y sus omisiones
históricas; no se introduce un resolver ni un validador semántico nuevo.

Primero se amplió y ejecutó la batería con ambos collectors anteriores todavía
activos, contra la referencia congelada **3.102.3**. Después se conectaron los
adaptadores y se repitió la suite. **Cero diferencias en los casos medidos.** El
oráculo y su manifest conservan sus hashes, sin regenerarlos para aceptar cambios.

| Validación final | Resultado |
|---|---:|
| Rust frontend | **161 PASS** |
| Rust sema | **88 PASS** |
| Total Rust disjunto | **249 PASS, sin fallos/ignoradas** |
| Python reconocedor | **12 PASS** |
| Sintaxis / EBNF independiente / formatter | **71/71 / 61/61 / 55/55** |
| Nuevo diferencial de símbolos | **79 raíces, sin diferencias** |
| Nuevo diferencial de patrones | **32 expresiones × 3 estados = 96, sin diferencias** |
| Contratos manuales nuevos | **16 módulos + 13 patrones = 29, sin diferencias** |
| Visitante de lectura: cobertura estructural | **79 raíces contrastadas con recuento JSON** |
| Mutaciones locales de collectors | **4/4 detectadas y restauradas** |
| Mutaciones estructurales automatizadas | **4/4 detectadas, copia restaurada** |

Se añadieron **cuatro tests Rust**: dos frontend y dos agregados de sema. Las
204 filas nuevas de collectors, los 79 árboles del visitante de lectura y las
repeticiones de baseline/mutaciones no se suman como tests adicionales del harness.
Los 88 de sema son 75 unitarias, 5 de precedencia, 4 de visibilidad, 3 de módulos
oficiales y 1 de carga virtual. Es evidencia finita, no equivalencia universal.

## 1. Por qué otro interfaz de visitante

`crates/lumen-parser/src/visit_ref.rs` añade `Visitor` y los `walk_*` de sólo
lectura, en un módulo separado para no alterar la API de `visit::VisitorMut`.
El estado del visitante puede cambiar, pero sus hooks reciben `&AST`, no `&mut AST`.
Los campos de nombres se copian al HashSet igual que antes; el árbol no se clona.

El visitante mutable y sus recorridos quedan **byte por byte intactos**. El nuevo
recorrido se derivó inicialmente de él, conservando orden estructural y matches
exhaustivos de variantes/campos. **No son implementaciones independientes entre sí**:
hay duplicación estructural que deberá revisarse al ampliar el AST. No se acredita
que un generador o una segunda copia equivalgan a una demostración de corrección.

La prueba `visitante_lectura.rs` contrasta las 79 fixtures con un recuento del árbol
JSON, no con otro llamado al walker. Otra prueba manual verifica defaults y cuerpos
anidados y el orden observado de identificadores. El orden es estructural; no es
análisis de flujo ni garantía de orden de evaluación del lenguaje.

El runner de mutaciones añade la omisión de un hijo de `Expr::Exito` en el
visitante de lectura. También exige errores de exhaustividad en **ambos archivos**
al añadir una variante o un campo. Las copias y sus targets siguen aislados; se
comprueban baseline y restauración sanas de las dos suites de visitante.

## 2. Políticas que se mantienen en `loader_collect.rs`

### Símbolos de módulo: `ModuleNames`

Recorre únicamente los nodos raíz del programa. Recoge:

- nombres de variables, constantes, funciones, structs y rasgos;
- nombre del enum y nombres de sus variantes;
- destinos de declaraciones desestructuradas salvo `_`;
- LHS de asignaciones en el nivel superior.

No entra en cuerpos de funciones, lambdas, bloques, ramas, bucles, try/catch,
inicializadores, tipos, campos ni métodos de impl. Importar un módulo no convierte
su alias en una declaración recogida por este helper. Los duplicados siguen
colapsando en un HashSet. Las asignaciones se recogen, no se reinterpretan como
usos ni se revisa aquí si representan una declaración válida del lenguaje.

### Identificadores de patrón: `PatternNames`

Recoge Ident y desciende por argumentos de Call, Algun/Exito/Error, argumentos de
EnumCtor, Tuple/List y valores de campos de StructInit. **No recoge** el callee,
el nombre del enum/struct, la variante ni las etiquetas de campos.

No atraviesa Grouping, Binary, Unary, Cast, MethodCall, lambdas ni las restantes
formas que omitía el helper antiguo. Un Ident llamado `_` **sí se incorpora aquí**,
a diferencia del descarte de una declaración desestructurada. Se preserva esta
diferencia; no se afirma que sea la regla de patrones deseada por diseño.

El collector acumula en el conjunto recibido, conservando entradas anteriores.
Los hijos ordinarios permitidos usan el walker de lectura; Call tiene un override
que excluye su callee. Los tipos no se recorren para recoger bindings.

## 3. Pruebas previas a la activación y diferencial

`colectores-ast.json` conserva **175 comparaciones**: 79 raíces para símbolos y
32 expresiones en tres estados iniciales para patrones (vacío, centinela y
marcador ya presente con centinela). Se contrastan conjuntos completos ordenados
sólo para serializarlos; no se eliminan nombres que causen diferencias.

`colectores-fuentes.json` añade **29 contratos manuales explícitos**, comparados
tanto con el collector congelado como con el actual. Distinguen nombres de campos,
constructores y bindings, locales anidados y raíces; prueban enums con variantes
de nombres distintos, descarte, duplicados y omisiones. Todos pasaron en el
baseline antes de conectar los adaptadores, sin modificar expectativas durante
la migración. Guardan fuente, AST y conjuntos esperados/obtenidos.

Estos contratos complementan las fixtures estructurales, donde muchos nombres
usan el mismo marcador: no bastaría una comparación de ese único nombre para
advertir que se perdió una variante de enum o se añadió un constructor. Las
mutaciones muestran que los casos manuales distinguen esas regresiones.

Continúan sin diferencias los conjuntos anteriores: **362** casos de disco,
**16** de memoria, **79** raíces de prefijado, **136** tipos, **20** ámbitos,
**395** AST transitivos, **52** fuentes transitivas y **8** escenarios multimódulo.
Los errores previos se conservan, no se excluyen para mostrar verde. Pasar esta
suite no certifica validez semántica ni ejecución multibackend de las fuentes.

Durante la preparación del nuevo walker hubo un error de compilación por una
firma `nodes: &mut [...]` que debía ser de lectura. Se corrigió antes del baseline
y de conectar los collectors; el log se conserva separado. No fue una diferencia
semántica ni se alteró el loader anterior para hacer pasar esa preparación.

## 4. Sensibilidad

Se inyectaron por separado cuatro errores en el adaptador de collectors:

| Inyección | Filas manuales distintas | Resultado |
|---|---:|---|
| Entrar en un cuerpo de función y filtrar locales | 1 | exit 101, detectada |
| Omitir nombres de variantes del enum | 1 | exit 101, detectada |
| Incorporar `_` en la declaración desestructurada | 1 | exit 101, detectada |
| Incorporar el constructor como binding del patrón | 2 | exit 101, detectada |

Se exigió un fallo del diferencial con JSON old/new distintos, no un mero fallo
de build. El archivo se restauró byte por byte después de cada ensayo; el runner
final es posterior. Son ensayos locales reproducibles, no jobs que modifiquen
producción en cada ejecución. Las pruebas diferenciales sí corren normalmente.

Las cuatro mutaciones estructurales se ejecutan automáticamente **en copias
separadas**: hijo mutable omitido, hijo de lectura omitido, variante nueva y campo
nuevo. No confundirlas con las cuatro inyecciones locales de collectors ni sumar
las mutaciones de entregas anteriores como si se hubieran repetido aquí.

## 5. Revisión de lo que queda en el loader

| Zona inspeccionada | Estado y decisión |
|---|---|
| `prefix_*` | Adaptadores mutables de tipos, ámbitos y expresiones; sin cambios en este incremento. |
| `fix_transitive_*` | Adaptador mutable activo desde 3.102.6; sin cambios ahora. |
| `collect_module_declarations` / `collect_pattern_idents` | Wrappers hacia adaptadores de lectura, migrados aquí. |
| Bucles raíz de `prefix_program` y llamadas transitivas | Orquestación de pases sobre nodos raíz; no otra recursión manual de descendientes. No se cambia su orden. |
| `flatten` | Recorre imports y recurre sobre el **grafo de módulos**, con emisión, caché y privilegios. No es un walker de descendientes AST que deba reemplazarse mecánicamente. |
| Paths, lectura, parser/cache y clasificación oficial | Infraestructura de módulos; fuera de esta refactorización. |
| `native_visibility::resolve`, invocado desde `flatten` | **Queda un recorrido AST manual**, en otro archivo: Checker::nodes/decl/pattern/stmt/expr y bind_decl. No se migró aquí. |

**Límite importante del oráculo:** `loader_reference.rs` llama al mismo
`crate::native_visibility::resolve` de producción. Congelar el loader no congeló
esa dependencia. Por tanto el diferencial actual **no sería un oráculo independiente
para migrar visibilidad nativa**: una regresión compartida podría quedar invisible.
En esta entrega ese archivo está intacto, por lo que no invalida la comparación
de los collectors que sí difieren entre referencia y producción.

El siguiente incremento deberá primero congelar una referencia de visibilidad
sin modificar la del loader, y ampliar casos de E093, privilegios, alias, ámbitos,
patterns/defaults y diagnósticos exactos. Sólo después se podrá migrar su recorrido.
No se reutilizan estos collectors en `bind_decl`/`Checker::pattern` sin un análisis
separado: sus políticas no son idénticas (por ejemplo, la visibilidad recorre el
callee como uso y aplica reglas propias de binding).

**No se declara integrado todo el loader ni cerrada fase 1b.** Después siguen
la gramática integral, modularización de `can_assign`/unificación, fixpoint y
evidencia real de VCS/CI. No basta con que los wrappers principales usen visitantes.

## 6. Calidad y límites de ejecución

El verificador del loader exige ahora **diez informes recién generados**. El
runner de cinco etapas y el job configurado `gramatica-ast` incluyen las pruebas
nuevas y la cuarta mutación estructural. No hay ejecución remota de CI acreditada.

- Fmt, separación estándar/legacy y Clippy frontend all-targets/sema-lib estrictos: exit 0.
- Sema all-targets estricto: exit 101 por los **30 dead_code anteriores de VM sin
  features**. Se comparó la lista exacta de errores con el bloqueo ya documentado.
- Resto de lints sema all-targets con `-D warnings -A dead_code`: exit 0;
  excepción explícita del comando, sin supresión de código/configuración.

No se implementaron C0, inferencia, transferencia, ediciones, sintaxis ni cambios
de política pública de módulos. No se ejecutaron workspace completo, nueva matriz
de cinco motores, sanitizadores, benchmarks, fixpoint, CI remoto, commit/PR,
release, sellado o subida de esta versión a Drive.

Evidencias, comandos, hashes y parche:
[resultados-loader-colectores/README.md](resultados-loader-colectores/README.md).
