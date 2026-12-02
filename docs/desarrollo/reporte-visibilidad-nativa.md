# Visibilidad nativa: oráculo independiente y recorrido sobre VisitorMut

**Fuentes 3.102.8 · continuación de fase 1b · validación local.**

## Resultado

Se congeló el resolver de visibilidad nativa **3.102.7**, con su propio código y
tipo NativeSymbol, y se ejecutó una batería ampliada **antes** de modificar el
resolver de producción. Después se sustituyó su recursión de AST por un adaptador
`VisitorMut` con ámbitos y modo de patrones explícitos. Se conservaron las reglas
de acceso, resolución, bindings y diagnósticos; no se amplió ningún privilegio.

La referencia del loader **3.102.3 permanece intacta**. Sigue llamando a la
dependencia de visibilidad de producción, por lo que no es por sí sola un oráculo
independiente de ese pase. La nueva comparación directa del pase cubre ese punto
ciego en los casos medidos; no se disimula cambiando el archivo congelado del loader.

| Validación final | Resultado |
|---|---:|
| Rust frontend / sema | **161 / 91 PASS** |
| Total Rust disjunto | **252 PASS, 0 FAIL/ignoradas** |
| Python reconocedor | **12 PASS** |
| Sintaxis / EBNF independiente / formatter | **71/71 / 61/61 / 55/55** |
| Diferencial nuevo de raíces AST | **79 × 6 = 474, sin diferencias** |
| Diferencial nuevo de patrones en contexto | **32 × 6 = 192, sin diferencias** |
| Fuentes nuevas de visibilidad | **34 × 4 = 136, sin diferencias** |
| Contratos adicionales | **4 comparaciones + 1 rechazo E092 del parser** |
| Mutaciones locales de visibilidad | **4/4 detectadas y restauradas** |
| Guardas de integridad, en copias alteradas | **2/2 bloquearon antes de ejecutar Cargo** |
| Mutaciones estructurales automatizadas previas | **4/4 detectadas** |

Se añadieron **tres tests Rust agregados**, no 807 tests del harness. Los informes
nuevos contienen 807 filas: 806 comparaciones old/new y una caracterización negativa
del parser. No se suman ejecuciones de baseline, activación y mutaciones como si
fueran entradas diferentes. Los 91 de sema son 78 unitarias, 5 de precedencia,
4 de visibilidad, 3 de módulos oficiales y 1 de carga virtual.

## 1. Referencia independiente y alcance real

`native_visibility_reference.rs` es una copia **byte por byte** del archivo de
producción anterior, SHA256:

`f40e6c0d15bf3080ba59f9fb96ac494b394699d5e49965026d858caae385d57d`

Se compila sólo con `cfg(test)`, sin imports ni llamadas al resolver de producción.
Mantiene sus propios NativeSymbol, Checker, helpers y recursión manual. El test
construye tablas equivalentes de los dos tipos distintos y compara los resultados
de `old::resolve` y `live::resolve`: AST completo y secuencia completa de errores,
sin quitar spans/nombres/metadatos ni ordenar/deduplicar diagnósticos.

`tests/gramatica/visibilidad-referencia.json` fija el hash; no debe regenerarse para
aceptar diferencias. El runner verifica **las dos referencias** antes de ejecutar
Cargo. Los dos ensayos de guardas alteran cada archivo en una copia temporal mínima,
no los originales, y exigen bloqueo específico, estado FAIL y Cargo no ejecutado.

Esto aporta independencia **respecto al código del pase migrado**, no respecto a
todo el compilador: ambos usan el mismo AST y parser. La referencia vieja del
loader aún comparte el resolver vivo; el diferencial end-to-end y el nuevo
contraste directo son comprobaciones complementarias, no una prueba formal de
composición ni de seguridad universal.

## 2. Qué se migró y qué se conservó

`native_visibility.rs` conserva los tipos, el prebinding de raíz, `bind_decl` y
`Checker::name`. Sus políticas no se sustituyen por collectors con reglas parecidas
pero distintas. El algoritmo de candidatos y generación de E093 queda idéntico.

`native_visibility_visit.rs` implementa `Scoped: VisitorMut` y `Pattern: VisitorMut`.
Los hijos ordinarios delegan en `walk_program`, `walk_decl`, `walk_stmt` o `walk_expr`;
los ámbitos, el orden especial y la interpretación de patrones son overrides.
Se retiran los antiguos métodos recursivos nodes/block/params/decl/pattern/stmt/expr.

Reglas conservadas:

- En la raíz se registran previamente todas las declaraciones; cada lista de
  sentencias eleva previamente sólo las funciones. Las funciones anidadas pueden
  sombrear antes de su posición; las variables locales se registran después del
  inicializador. No se transforma eso en un análisis nuevo de uso antes de definición.
- Parámetros: se visita cada default **antes** de registrar su parámetro; parámetros
  anteriores sí están disponibles para defaults posteriores. Funciones/lambdas
  trabajan en copia del ámbito exterior. Cada método de impl tiene su copia.
- Asignación: se revisa el LHS como uso y luego el valor; no se añade un binding
  como hacía otro pase del loader. No se comparte esa política por semejanza textual.
- Bloques, ramas, while, posponer y try/catch aíslan sus nombres. Catch incorpora
  su variable sólo en su cuerpo. Foreach y comprensiones resuelven la fuente
  exterior antes de incorporar el binding interior.
- Guard-let resuelve valor y else **antes** de incorporar el patrón al padre;
  no se copia el orden distinto del pase de resolución transitiva.
- Match trata patrón primario y alternativas como patrones en el mismo ámbito
  del brazo; después recorre guarda y cuerpo. If-let limita el patrón a la rama
  positiva. La rama negativa no hereda esos bindings.
- En patrones, Ident incorpora un binding; Call revisa su callee como **uso** y
  recorre argumentos como patrones. Las formas de fallback vuelven al modo de
  expresión: no se recogen ciegamente todos sus identificadores como variables.
- Comprensión mantiene fuente → expresión → condición; consulta mantiene fuente
  → where → order → selección, con ámbito interior sólo después de la fuente.
  Es el orden estructural histórico del pase, no una garantía de ejecución.
- Nombres locales y ya lowered se dejan intactos. Sólo una implementación oficial
  con candidato único puede bajar el nombre interno. Código externo o abreviatura
  ambigua recibe E093; un prefijo explícito puede identificar un candidato único.

Se preservan también las omisiones anteriores: tipos, defaults de rasgos, nombres
escalares de campos/métodos/constructores y bloques nativos no se reinterpretan.
No se cambian la clasificación de módulos oficiales, paths, caché, parser, FFI,
privilegios ni política de aliases. Los walkers compartidos quedan intactos.

## 3. Pruebas ampliadas antes de activar el adaptador

### 666 comparaciones AST y patrones

Se usan las 79 raíces existentes y 32 expresiones colocadas como patrón de if-let,
en seis contextos: sin símbolos, código externo, implementación, externo ambiguo,
implementación ambigua y nombre ya lowered que no debe volver a reescribirse.
Las raíces de tipos se envuelven en una variable; las expresiones de patrón se
colocan dentro de una función con ramas y uso posterior para observar ámbitos.

Las fixtures tienen procedencia común con el AST y no son un oráculo sintáctico
independiente. Las salidas se contrastan con la ejecución de la referencia manual
congelada, sin normalizar diferencias. Los contextos se aplican por igual a las
dos entradas antes de ejecutar los pases.

### 136 comparaciones de fuentes

Treinta y cuatro fuentes, en los cuatro contextos externo/implementación ×
único/ambiguo, cubren referencia directa y alias, funciones propias y elevación
anidada, inicializadores, parámetros/defaults sucesivos, bloques/ramas, while,
for/foreach, if-let/guard-let, patrones Call/EnumCtor/StructInit, match con
alternativas, catch, defer, desestructuración, asignación/stores, lambdas,
cast/método/índice/campo, comprensiones, consulta, nombres de constructores,
métodos de impl y repetición/orden de diagnósticos.

Son pruebas del pase sobre AST, no certificación semántica o de ejecución de cada
programa. Se conservan los resultados completos, incluidos errores y reescrituras
parciales anteriores. No se excluyen errores de la comparación.

### Contratos exactos y corrección de una fixture

Se exige literalmente el texto E093, líneas y columnas, orden y repeticiones de
tres referencias en tres líneas; en modo implementación deben reescribirse sin
errores. Otros dos casos invierten el orden de inserción de símbolos y comprueban
la abreviatura ambigua junto al alias explícito.

En la preparación se intentó parsear una referencia fuente al nombre ya lowered
`__nativo_privado_m_oculto`. El parser existente la rechaza con **E092**. No se
relajó: se conservó como quinto registro de contratos, una caracterización negativa
del parser, no una comparación del resolver ni una forma nueva de sintaxis pública.
El contexto lowered del pase se prueba mediante AST construido, no colando ese
nombre por el parser. El log inicial fallido y el baseline corregido están separados.

La suite anterior del loader se mantiene: 362 casos de disco, 16 de memoria,
79 raíces de prefijado, 136 tipos, 20 ámbitos, 395 AST transitivos, 52 fuentes
transitivas, 8 módulos y 204 filas de collectors, todos sin diferencias en el
corpus final. Sus errores y limitaciones históricas siguen caracterizados.

## 4. Sensibilidad e integridad

Cuatro inyecciones locales independientes, con JSON old/new distintos y exit 101:

| Error inyectado | Filas de fuentes distintas |
|---|---:|
| Permitir reescritura externa sin privilegio implementation | **48** |
| Registrar parámetro antes del default | **8** |
| Incorporar binding de guard-let antes de su else | **4** |
| Omitir la revisión del callee en patrón Call | **4** |

La primera mutación es especialmente relevante: cambia la dependencia compartida
por ambos loaders, pero **la referencia nativa nueva sí permanece independiente**
y la detecta. No se usa el diferencial del loader solo como prueba de esa detección.
Los archivos vivos se restauraron byte por byte y la ejecución final es posterior.

Son ensayos locales reproducibles, no nuevos jobs que alteren producción cada vez.
Las pruebas diferenciales y ambas guardas sí corren normalmente. Las cuatro
mutaciones estructurales previas siguen automatizadas en copias aisladas. Los dos
ensayos de guardas son adicionales, tampoco aumentan el censo Python/Rust.

## 5. Resultado final y calidad

El verificador exige **13 informes recién generados**, borrando esos nombres antes
de cada ejecución. Se integra en el runner de cinco etapas y en el job configurado
`gramatica-ast`; no se acredita ejecución remota de CI.

- Fmt, separación estándar/legacy y Clippy frontend all-targets/sema-lib estrictos: exit 0.
- Sema all-targets estricto: bloqueo previo de **30 dead_code de VM sin features**,
  exit 101. Lista de errores contrastada con la evidencia anterior, no verde ficticio.
- Resto de lints sema all-targets: exit 0 con excepción explícita del comando
  `-D warnings -A dead_code`, sin supresión de proyecto.

No se ejecutaron workspace completo, nueva matriz multibackend, sanitizadores,
benchmarks, fixpoint, CI remoto, commit/PR/release/sellado ni subida a Drive. No se
implementaron C0, inferencia, transferencia, ediciones, sintaxis o privilegios nuevos.

## 6. Estado de la migración y siguiente trabajo

Los recorridos de prefijado, resolución transitiva, collectors y visibilidad nativa
previstos en este bloque ya tienen adaptadores sobre visitantes. Permanecen los
bucles de orquestación, helpers de política y recursión del grafo de módulos, que
no deben sustituirse mecánicamente por un walker AST. Las referencias siguen
necesarias; no se eliminan ni se declara equivalencia universal del loader.

**Fase 1b continúa abierta.** El siguiente paso es revisar el balance de cierre de
este bloque y continuar la reconciliación de gramática integral, sin confundirla
con la semilla EBNF acotada ya probada. Siguen después can_assign/unificación,
fixpoint y evidencia real de VCS/CI; no se saltan para empezar C0 o sintaxis nueva.

Para retener la evidencia sin inflar el repositorio, las trazas JSON intermedias
de baseline/activación y mutaciones se archivan como `.json.gz`, con hashes de los
bytes originales y restauración verificada. Los informes finales quedan sin
comprimir; esto no cambia los formatos ni las exigencias del runner.

Evidencias, comandos, hashes y parche:
[resultados-visibilidad-nativa/README.md](resultados-visibilidad-nativa/README.md).
