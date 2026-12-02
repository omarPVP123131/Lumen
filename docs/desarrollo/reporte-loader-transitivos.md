# Loader: resolución de nombres transitivos sobre el visitante

**Fuentes 3.102.6 · continuación de fase 1b · validación local.**

## Resultado

La resolución de nombres importados transitivamente usa ahora un adaptador
`Transitive: VisitorMut`. `fix_transitive_node` delega en él; se retiraron de
producción los recorridos manuales `fix_transitive_decl`, `fix_transitive_stmt` y
`fix_transitive_expr`. El prefijado ya migrado en 3.102.4/3.102.5 no se reimplementa.

La batería se amplió y ejecutó **antes de activar** el adaptador, sobre producción
3.102.5 y la referencia congelada 3.102.3. Después se activó el pase y se volvió a
comparar. **Cero diferencias en el corpus final medido**, incluyendo AST completos,
nombres, spans, metadatos y diagnósticos. Esto no prueba equivalencia universal ni
convierte las particularidades históricas en reglas semánticas correctas.

| Validación final | Resultado |
|---|---:|
| Pruebas Rust frontend | **159 PASS** |
| Pruebas Rust sema | **86 PASS** |
| Total Rust disjunto | **245 PASS, 0 FAIL/ignoradas** |
| Pruebas Python del reconocedor | **12 PASS** |
| Sintaxis / EBNF independiente | **71/71 / 61/61** |
| Formatter, sin exenciones | **55/55** |
| Diferencial anterior de disco / memoria | **362 / 16, sin diferencias** |
| Raíces AST de prefijado / tipos / fuentes de ámbitos | **79 / 136 / 20, sin diferencias** |
| Nuevo diferencial transitivo de AST | **79 × 5 = 395, sin diferencias** |
| Nuevas fuentes transitivas en dos contextos | **26 × 2 = 52, sin diferencias** |
| Nuevos escenarios multimódulo | **8, sin diferencias** |
| Mutaciones locales nuevas | **4/4 detectadas, fuentes restauradas** |
| Mutaciones estructurales automatizadas previas | **3/3 detectadas** |

Se añadieron **tres tests agregados Rust**, no 455 tests del harness. Las 455 filas
nuevas son comparaciones internas; no se suman a las 245 pruebas ni entre distintas
ejecuciones de baseline, migración y sensibilidad. Los 86 de sema son 73 unitarias,
5 de precedencia, 4 de visibilidad, 3 de módulos oficiales y 1 de resolución virtual.

## 1. Adaptador y límites de ámbito

`crates/lumen-sema/src/loader_transitive.rs` implementa hooks para declaraciones,
sentencias y expresiones. Los hijos ordinarios de las expresiones admitidas y los
nodos de expresión/retorno delegan en `walk_expr`/`walk_stmt`; los límites de ámbito
requieren overrides explícitos. No se reemplaza este pase por un paseo ciego.

Se mantienen las políticas previas:

- Variables, constantes y desestructuraciones resuelven el inicializador **antes**
  de registrar el binding. `_` no se incorpora en la declaración desestructurada.
- Funciones incorporan todos sus parámetros en una copia de locales y recorren el
  cuerpo. No se añade el nombre de una función anidada como nuevo binding del pase.
  Los impl recorren únicamente sus métodos que son declaraciones Function.
- Asignación: se resuelve el RHS y luego se incorpora el LHS como binding; no se
  reescribe el LHS como referencia importada.
- Bloques, ramas y cuerpos de bucles aíslan sus locales. El for clásico mantiene
  el orden estructural inicializador → condición → actualización → cuerpo; **no**
  pretende modelar el orden de ejecución ni hacer análisis de flujo.
- Foreach resuelve el iterable en el contexto exterior antes de incorporar el
  binding del cuerpo. Esta política es distinta de la del pase de prefijado.
- If-let incorpora las variables del patrón sólo en la rama positiva. Guard-let
  las incorpora en el contexto padre antes de clonar los locales del else.
- Match incorpora los identificadores del patrón primario; recorre alternativas
  adicionales, guarda y cuerpo en ese ámbito. El patrón primario no se reescribe.
- Try/catch usa copias independientes. Se preserva la omisión antigua del binding
  de la variable de catch en este pase.

`resolve_imported_name` sigue sin cambios: reúne candidatos por prefijo conocido,
ordena y deduplica; sólo el candidato único sustituye el nombre. La ambigüedad
conserva su diagnóstico determinista y no elige por orden de HashSet. También se
mantienen las excepciones de nombres locales, ya prefijados y builtins.

## 2. Omisiones preservadas, no corregidas silenciosamente

El pase anterior no recorría todas las variantes del AST. El adaptador enumera
expresamente las variantes que omite, sin un comodín que oculte variantes nuevas:

- defaults y tipos de firmas, cuerpos/defaults de rasgos y tipos asociados;
- lambdas, casts, MethodCall, Intentar, Esperar, accesos seguros, Elvis,
  TupleAccess, comprensiones y consultas completos;
- FieldAssign, ArraySet, asignación desestructurada, Posponer y bloques nativos.

Se preservan esas omisiones para separar refactorización de corrección semántica.
Las pruebas de sensibilidad verifican, por ejemplo, que empezar a recorrer una
lambda cambia el resultado respecto a la referencia y se detecta. **No significa
que omitirla sea la semántica deseada para siempre.** Una corrección posterior
necesitará contrato, casos semánticos y revisión de sus diferencias.

El collector `collect_pattern_idents` continúa manual y compartido por este pase;
no se migró en este incremento. Tampoco se alteraron paths, caché, deduplicación,
privilegios FFI, parser, inferencia, reglas de asignación ni lenguaje público.
En `visit.rs` sólo se actualiza el comentario de consumidores: sus walkers siguen
idénticos. El oráculo 3.102.3 y su manifest conservan sus hashes.

## 3. Pruebas nuevas antes y después del cambio

### 395 comparaciones AST

Las 79 fixtures existentes se pasan por resolución transitiva en cinco contextos:
sin candidatos, candidato único, candidatos ambiguos, nombre sombreado y nombre
con prefijo ya conocido. En el último contexto se califican los marcadores de la
fixture **antes** de construir las dos entradas idénticas; no se normalizan las
salidas para obtener igualdad. Las raíces de tipo se envuelven en una declaración
para comprobar que el pase no altera su anotación.

Se comparan el AST completo, el conjunto final de locales y el vector de
ambigüedades. Sólo se ordena el conjunto de locales para serializarlo; **ni el AST
ni los diagnósticos se normalizan**. Estos últimos se comparan antes del sort/dedup
que puede efectuar el aplanado del loader.

Las fixtures de variantes no constituyen un oráculo independiente de la definición
del AST. El segundo resultado se obtiene ejecutando el loader histórico congelado,
y las fuentes manuales y mutaciones añaden comprobaciones complementarias.

### 52 comparaciones de fuentes

Veintiséis fuentes escritas a mano se parsean y comparan en contextos de candidato
único y ambiguo. Incluyen función propia, parámetro, nombre ya calificado,
inicializador antes del binding, asignación, ramas, bloque, while, for, foreach,
if-let, guard-let, catch, match con alternativa/guarda, patrón anidado,
desestructuración y varias omisiones deliberadas (default, lambda, cast, método,
stores, defer, comprensión y consulta). También se contrastan accesos de índice y
campo que sí se recorrían.

Son pruebas de transformación del AST, no una afirmación de que cada fuente sea
un programa ejecutable o semánticamente válido. No se relajó el parser para
admitirlas ni se cambió el resultado esperado de la referencia durante la migración.

### Ocho escenarios multimódulo

Cadena, cadena con alias, diamante, ambigüedad, imports en orden inverso, prefijo
explícito, definición propia y parámetro que sombrea. Se comparan resultados
completos de carga y errores; se exige además el éxito/error esperado del baseline.
Las dos ambigüedades se conservan como errores, no se excluyen del censo.

La cobertura anterior permanece: 362 casos de disco (355 cargas y siete errores),
16 de memoria (diez cargas y seis errores), 79 raíces de prefijado, 136 comparaciones
de tipos y 20 fuentes de ámbitos. Sus limitaciones históricas siguen documentadas
en los informes anteriores, sin reinterpretar errores o ciclos aceptados como
comportamiento correcto por diseño.

## 4. Sensibilidad y restauración

Se inyectaron y ensayaron **por separado** cuatro cambios incorrectos:

1. No resolver referencias importadas: **48 filas distintas**.
2. Incorporar anticipadamente el binding de foreach: **2 filas distintas**.
3. Recorrer lambdas que el pase antiguo omitía: **2 filas distintas**.
4. Invertir el orden de candidatos en el diagnóstico ambiguo: **22 filas distintas**.

Los cuatro dieron exit 101 con un fallo del diferencial y JSON old/new distintos,
no simplemente un error de compilación. Las fuentes se restauraron byte por byte;
la ejecución final del runner es **posterior** a la restauración.

Son ensayos locales reproducibles, no nuevos jobs que muten producción en cada
commit. Las nuevas pruebas diferenciales sí se ejecutan en el runner normal.
Las tres mutaciones estructurales previas siguen automatizadas en copias aisladas.

## 5. Integración y calidad

El verificador del loader borra y exige ahora **ocho informes recién generados**:
disco, memoria, AST, tipos, ámbitos y los tres nuevos de transitivos. Sigue en el
runner de cinco etapas y el job configurado `gramatica-ast`; **no se acredita una
ejecución remota de CI**.

- Fmt, separación estándar/legacy, Clippy frontend all-targets estricto y sema
  `--lib` estricto: exit 0.
- Sema all-targets estricto: exit 101 por los **30 dead_code anteriores de VM sin
  features por defecto**, no se presenta como limpio.
- Resto de lints sema all-targets comprobado con excepción explícita del comando
  `-D warnings -A dead_code`: exit 0. No se añadió una supresión global ni de código.

Fuentes, diferencia revisable, hashes, logs completos y comandos:
[resultados-loader-transitivos/README.md](resultados-loader-transitivos/README.md).

## 6. Qué sigue

Prefijado y resolución transitiva ya consumen el visitante. **No se declara
migrado todo el loader ni cerrada fase 1b**: siguen los collectors auxiliares de
símbolos/patrones y una revisión de los recorridos que quedan. La referencia
congelada sigue siendo necesaria durante esa transición.

Después continúan gramática integral, modularización de `can_assign`/unificación,
fixpoint y evidencia real de VCS/CI. No se implementaron C0, inferencia de firmas,
transferencia, ediciones ni sintaxis nueva. No se ejecutaron workspace completo,
nueva matriz de cinco motores, sanitizadores, benchmarks, fixpoint, CI remoto,
commit/PR, release, sellado ni subida de esta versión a Drive.
