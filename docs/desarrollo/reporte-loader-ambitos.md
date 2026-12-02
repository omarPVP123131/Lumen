# Loader: prefijado de tipos, declaraciones y sentencias sobre el visitante

**Fuentes 3.102.5 · continuación de fase 1b · validación local.**

## Resultado ejecutivo

El prefijado del loader usa ahora la infraestructura `VisitorMut` para **tipos,
declaraciones, sentencias y expresiones**. Se retiraron de `loader.rs` las
implementaciones manuales de `prefix_decl`, `prefix_stmt` y la recursión de los dos
helpers de tipos. Sus responsabilidades están en adaptadores con reglas explícitas
de ámbitos, no en un recorrido ciego.

La referencia **3.102.3 sigue congelada, con el mismo hash**. Se amplió y ejecutó
la batería antes de activar los nuevos pases; luego se activaron primero tipos y
después declaraciones/sentencias, comparando en cada paso. No hubo diferencias en
los resultados del corpus final. **La resolución de imports transitivos aún no se
ha migrado**, así que no se declara integrado todo el loader ni cerrada fase 1b.

| Validación final de esta ejecución | Resultado |
|---|---:|
| Pruebas Rust frontend | **159 PASS** |
| Pruebas Rust sema, incluidos diferenciales | **83 PASS** |
| Total Rust disjunto | **242 PASS, 0 FAIL/ignoradas** |
| Unit tests Python del reconocedor | **12 PASS** |
| Sintaxis actual / EBNF independiente | **71/71 / 61/61** |
| Formatter sin exenciones | **55/55** |
| Comparaciones de disco | **362 sin diferencias** |
| Escenarios de memoria | **16 sin diferencias** |
| Nuevos escenarios de ámbitos | **20 sin diferencias** |
| Comparaciones adicionales de tipos | **136 sin diferencias** |
| Fixtures de raíces AST | **79 sin diferencias** |
| Mutaciones locales de los pases nuevos | **3/3 detectadas y restauradas** |
| Mutaciones estructurales automatizadas previas | **3/3 detectadas** |

Los 242 son el total de pruebas de los dos harnesses Rust, **no 242 pruebas nuevas**.
Se añadieron dos pruebas agregadas (tipos y ámbitos); sus filas internas, ensayos
intermedios y ejecuciones de mutaciones no se suman al total del harness.

## 1. Qué se migró

### Tipos: `loader_types.rs`

Un adaptador `TypePrefix` usa `walk_type` para la estructura recursiva. Los
wrappers `prefix_type` y `prefix_type_with_params` delegan en él con el conjunto de
parámetros correspondiente. No se introduce inferencia, sustitución nueva ni una
regla distinta de compatibilidad.

Se conserva la diferencia anterior entre un tipo ordinario y uno en una firma con
parámetros: `T` se prefija en el contexto ordinario y se deja intacto cuando aparece
en el conjunto de parámetros de esa firma. También se preservan las excepciones de
`Infer`, `Self`/`self`/`este`, prefijos conocidos y el tratamiento anterior de ImplTrait.
Los hijos de GenericStruct sí se recorren aunque no cambie su nombre exterior.

La prueba nueva compara **34 tipos × 4 contextos = 136 resultados**: un contexto
ordinario y tres conjuntos de parámetros. Incluye las 15 variantes de Type,
nombres especiales/vacíos/ya prefijados, GenericStruct y contenedores anidados.
Se comparan ambos resultados completos con la referencia; no se sustituyen tipos
por cadenas para forzar igualdad.

### Declaraciones y sentencias: `loader_scopes.rs`

`ScopePrefix` implementa los hooks de declaración/sentencia y conserva explícitamente:

- el indicador de nivel superior y la calificación de nombres del módulo;
- los locales propios de funciones, bloques, ramas, bucles, catch y cuerpos diferidos;
- los valores por defecto de funciones evaluados por el pase en el contexto exterior,
  antes de registrar parámetros;
- los parámetros de tipo de firmas/structs y los tipos asociados de impl;
- el orden anterior de registro de nombres e inicializadores;
- los campos, nombres y spans que el pase anterior no reescribía.

Los hijos estructurales ordinarios delegan al visitante compartido. Los límites de
ámbito usan copias explícitas de locales; los adaptadores de expresiones y tipos
se invocan sin duplicar el recorrido de sus hijos. Los matches enumeran variantes
para que una ampliación del enum requiera revisión; esto no elimina la necesidad
de revisar cada override cuando aparezcan campos o reglas nuevas.

No se usa este visitante como análisis de flujo: **no calcula terminación de rutas
C0, disponibilidad/consumo D3 ni orden de ejecución del programa**.

## 2. Equivalencia antes y después de cada activación

1. **Baseline 3.102.4 con pruebas ampliadas:** cinco tests seleccionados
   `loader_equivalencia_*` PASS; el comparador y otros tests filtrados no cuentan
   como ejecutados en ese ensayo.
2. **Sólo tipos activados:** los mismos cinco tests PASS.
3. **Tipos y ámbitos activados:** sema completo, **83 PASS**.
4. **Después de las tres mutaciones temporales:** runner completo final de cinco
   etapas PASS, sobre fuentes **3.102.5** restauradas.

La referencia `loader_reference.rs` y su manifiesto de hash **no se regeneraron**.
El oráculo mantiene sus propios pases de nombres; no llama a los adaptadores nuevos.
Comparte lexer/parser y helpers de privacidad nativa con el compilador actual, que
no se cambiaron aquí. Es una prueba diferencial de esta refactorización, no un
segundo compilador independiente.

## 3. Corpus y límites

### Cobertura anterior conservada

- **319 raíces** de examples/stdlib: 312 cargas y siete errores previos idénticos.
- **43 drivers** importando cada módulo de stdlib: los 43 cargan.
- Total disco: **355 cargas + 7 errores = 362 resultados comparados**.
- **79 raíces AST**, con spans/metadatos completos, sin normalización.
- Escenarios de memoria anteriores, con alias, duplicados, transitivos, ambigüedad,
  faltantes, errores léxicos/sintácticos, frontera FFI, ciclo y autoimportación.

No se descartan las raíces fallidas para inflar el éxito. Los siete errores de
disco conservan E092/E093 anteriores; tampoco se consideran todos defectos nuevos:
abrir ciertas implementaciones oficiales como raíz no equivale a importarlas con
sus privilegios. El informe de 3.102.4 detalla los archivos; los JSON actuales
conservan nuevamente sus diagnósticos completos.

### Veinte fuentes de ámbitos nuevas

Se contrastan inicializador con sombreado, defaults con nombres coincidentes,
función anidada, función/struct genéricos, contenedores genéricos anidados,
ramas, bloque, while, for clásico, foreach con colisión de nombre, try/catch,
posponer, desestructuración, elegir con guarda/alternativas, if-let, guard-let,
lambda con default, método de impl, enum y constante.

Son **fuentes aceptadas por el loader**, no una certificación de que todos esos
programas sean semánticamente correctos o ejecutables en los cinco motores. Las
pruebas verifican la transformación del AST y la igualdad con el comportamiento
anterior. Los tipos/retornos no se comprueban de nuevo como parte de este ensayo.

### Correcciones explícitas de expectativas durante la preparación

Antes de migrar nada, una fixture con
`resultado<Caja<T>,texto>` en esa firma genérica concreta fue rechazada por el parser
existente (E012/E011). No se relajó el parser ni se perdió el caso: se conserva en
memoria como **`generic-typevar-rejected`**, con expectativa de error en ambos
loaders. El positivo anidado usa `resultado<lista<T>,texto>`; el AST construido
manualmente sí incluye GenericStruct con argumentos de tipo variable.

Otra fixture intentaba usar `leer` como nombre de método: el parser lo rechaza por
palabra reservada. Se corrigió el ejemplo a `obtener`, antes de activar el nuevo
pase. Ambos intentos están en los logs de preparación, separados del baseline PASS.

La matriz de memoria queda en **16 escenarios: diez cargas y seis errores**.
Esto no demuestra que cualquier GenericStruct<T> falle: se documenta sólo la forma
concreta observada. Investigar/corregir esa limitación del parser queda aparte.

## 4. Particularidades antiguas preservadas, no bendecidas

Cambiar estructura interna y corregir semántica en el mismo paso impediría saber
si una diferencia es una regresión. Por ello se preservan expresamente, entre otras:

- el pase de prefijado no recorre el tipo/inicializador del for clásico;
- foreach incorpora su binding antes de recorrer el iterable;
- el prefijado de if-let/guard-let no incorpora variables del patrón como sí hace
  otro pase del loader;
- el pase de prefijado de match no recorre las alternativas adicionales;
- ciertos defaults/associated types de rasgos no se recorrían;
- la lambda sigue con su política previa de defaults y el cast con su política
  específica, no con un recorrido general nuevo de tipos.

No se declara que estas reglas sean correctas por coincidir con el oráculo.
Quedan documentadas para correcciones separadas y con oráculos semánticos, en lugar
de ocultarlas tras una normalización de AST. También siguen caracterizados el
ciclo de memoria aceptado y la firma incompleta que puede producir AST vacío,
hallados antes; no se cambian en este parche.

## 5. Sensibilidad de las pruebas nuevas

Se inyectaron por separado tres migraciones incorrectas y se exigió un fallo
específico del diferencial (exit 101 con old/new distintos):

1. Prefijar `T` aunque sea parámetro de una firma.
2. Dejar que locales de un cuerpo se filtren al contexto exterior.
3. Registrar un parámetro antes de resolver su valor por defecto.

**Tres detectadas; archivos restaurados byte por byte.** La ejecución final es
posterior a la restauración. Son ensayos locales, no se añaden como tres jobs que
mutan producción en cada commit. El diferencial nuevo sí se ejecuta automáticamente
junto con el guard de referencia; las tres mutaciones estructurales anteriores
siguen en sus copias aisladas.

## 6. Integración y calidad

El runner del loader exige ahora **cinco informes recién generados**: disco,
memoria, AST, tipos y ámbitos. Elimina artefactos viejos de esos nombres antes de
la ejecución. Sigue formando parte del runner de cinco etapas y por tanto del job
`gramatica-ast` configurado. **No hay ejecución remota de CI acreditada.**

- Fmt, separación estándar/legacy y Clippy frontend all-targets estricto: exit 0.
- Clippy sema **--lib estricto**: exit 0.
- Clippy sema all-targets estricto: exit 101, por los **30 dead_code anteriores de
  VM sin features por defecto**; se repitió y se conserva el log actual.
- Sema all-targets con **`-D warnings -A dead_code`**, excepción explícita de ese
  comando: exit 0. No se cambia la configuración del proyecto para ocultar lints.

No se declara Clippy workspace/all-targets limpio. El aviso de manifiesto por
thiserror no usado en lexer también es anterior.

## 7. Qué falta

El **prefijado** ya está sobre visitantes, pero el loader también contiene otros
recorridos: en particular **`fix_transitive_*` y la recolección de símbolos/patrones**.
La resolución de paths, deduplicación de módulos, caché y políticas de privilegios
no se sustituyeron en este bloque. La referencia sigue siendo necesaria.

El siguiente paso es la resolución de nombres transitivos: ampliar sus escenarios
de ámbitos/errores y migrarla por separado contra esta misma referencia. Después
siguen gramática integral, `can_assign`/unificación, fixpoint e integración real
VCS/CI. La fase 1b no está cerrada.

**Fuera de esta ejecución:** workspace completo, nueva matriz de cinco motores,
sanitizadores, fixpoint, benchmarks, CI remoto y publicación/commit/PR. No se
implementan C0, inferencia, transferencia, ediciones ni sintaxis nueva. Los
resultados históricos de memoria y paridad no se reutilizan como ejecución actual.

Evidencias, comandos y parche:
[resultados-loader-ambitos/README.md](resultados-loader-ambitos/README.md).
