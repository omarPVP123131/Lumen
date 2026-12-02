# Loader: equivalencia previa y primera migración al visitante

**Fuentes 3.102.4 · validación local · fase 1b todavía abierta.**

## Resultado

Se fijó una referencia del loader 3.102.3 **antes de activar la migración**, se
comprobó la batería contra la implementación anterior y luego se sustituyó el
recorrido de **prefijado de expresiones** por un consumidor de `VisitorMut`.

El diferencial pasa sin diferencias de AST, nombres, spans, metadatos ni errores
del loader para el corpus ejecutado. No se han cambiado intencionalmente las reglas
del lenguaje, de módulos o de visibilidad. **No se ha migrado todo el loader.**

| Validación final | Resultado |
|---|---:|
| Lexer/parser/fmt | **159 pruebas PASS**, 0 fallos/ignoradas |
| Sema, incluidas cuatro nuevas pruebas agregadas de equivalencia | **81 pruebas PASS**, 0 fallos/ignoradas |
| Reconocedor EBNF: unit tests | **12 PASS** |
| Corpus sintáctico Rust | **71/71 expectativas** |
| Subconjunto EBNF independiente | **61/61** |
| Ida/vuelta del formatter | **55/55**, sin exenciones |
| Mutaciones estructurales automatizadas previas | **3/3 detectadas** |
| Mutación de una migración defectuosa del loader | **Detectada**, fuentes restauradas |
| Formato / separación estándar-legacy | exit 0 |
| Clippy lexer/parser/fmt, all-targets, `-D warnings` | exit 0 |
| Clippy sema, `--lib -- -D warnings` | exit 0 |

Los 159 y 81 son totales focalizados disjuntos (**240 Rust**), no 240 tests nuevos.
Se añadieron cuatro tests Rust agregados; no se suman sus casos internos como si
fueran otros tantos tests del harness. Tampoco se suman los ensayos baseline,
restauraciones o ejecuciones intermedias a los resultados finales.

## 1. Referencia congelada antes del cambio

`crates/lumen-sema/src/loader_reference.rs` conserva el cuerpo ejecutable original
de 3.102.3, omitiendo únicamente su antiguo módulo de unit tests y añadiendo cabecera
y módulo de pruebas diferenciales. El cuerpo se contrastó con el original; el
formateo inicial sólo normalizó líneas vacías alrededor del envoltorio añadido.

- Sólo se compila con `#[cfg(test)]`: no se incluye en la biblioteca de producción.
- No llama al visitante nuevo ni comparte con él las funciones de prefijado.
- Sí usa los mismos lexer/parser y helpers de privacidad nativa del compilador;
  la prueba aísla la migración del loader, **no es otro compilador independiente**.
- `tests/gramatica/loader-referencia.json` fija SHA256 del original y de la referencia.
- El runner comprueba integridad; **no regenera hashes para bendecir diferencias**.
- La referencia no se retira en esta entrega. Su retirada exige completar/revisar
  la migración y una decisión explícita, no sólo el paso de un número de versión.

La batería se ejecutó primero sobre loader anterior contra referencia anterior
(`baseline/`, exit 0), y después de activar la nueva implementación (`final/loader/`,
exit 0). Los cuatro tests son de disco, escenarios de memoria, fixtures AST y
sensibilidad del comparador a nombres/spans.

## 2. Qué se comparó realmente

### Disco: todos los ejemplos y la biblioteca estándar

Se enumeran recursivamente **los 319 `.nv`** de `examples` (276) y `stdlib` (43),
ordenados y sin excluir fallos. Para cada raíz se resuelven imports con ambos
loaders bajo las mismas rutas de búsqueda y se compara el resultado completo.

| Grupo | Casos | Resuelven | Error anterior idéntico |
|---|---:|---:|---:|
| Archivos abiertos como raíz | 319 | 312 | 7 |
| Cada módulo de stdlib importado desde un driver | 43 | 43 | 0 |
| **Total de comparaciones de disco** | **362** | **355** | **7** |

Dentro de las 319 raíces, **77** tienen imports de módulos a nivel superior según
el AST recuperado, excluyendo `importar ingles/english`; 74 resuelven y tres
mantienen errores anteriores. El inventario conserva además el recuento de tokens
`import`, que **no** es un censo multimódulo: incluye directivas de idioma.

Importar stdlib desde un driver también es necesario: abrir un archivo oficial con
FFI como programa raíz no concede los mismos privilegios que importarlo. Los siete
errores idénticos se registran con sus detalles, no se omiten ni cuentan como éxito
de resolución:

- `examples/tui_temas_demo.nv`.
- `stdlib/gui.nv`, `sistema.nv`, `sql.nv`, `tui.nv`, `tui_core.nv`, `tui_temas.nv`.

Hay rechazos E092 de FFI al abrir implementaciones como raíz y E093 de acceso
interno en esos contextos. No se declaran todos defectos nuevos ni se corrigen
relajando las fronteras de privacidad para conseguir verde. Las 43 importaciones
como módulo sí resuelven. `final/loader/disco.json` conserva clasificación y errores.

### Memoria: 15 escenarios explícitos

Se comprueban alias, imports repetidos, transitivos, definiciones propias,
abreviaturas ambiguas, módulo ausente, errores léxicos y sintácticos, frontera FFI,
ciclo, autoimport, sombreado/lambdas, consultas/comprensiones y casts.

Hay **10 resultados de carga y 5 errores esperados**, todos iguales entre loaders.
El caso cíclico caracteriza lo que sucede hoy; **no demuestra que los ciclos se
rechacen correctamente**: ese caso termina aceptado por la política previa de
emisión. Tampoco se cambia esa política como efecto lateral de la migración.

La preparación reveló otro comportamiento anterior: importar un módulo con
`funcion entero f( {` termina con AST vacío sin diagnóstico. Se conserva de forma
explícita como `baseline-silent-signature`; se usa un inicializador inválido distinto
para exigir un error sintáctico real. **No se ha corregido ese defecto del parser**,
ni se presenta como sintaxis válida sólo porque ambos loaders coincidan.

### AST: 79 raíces y comparación exacta

Se ejecutan las 79 fixtures existentes de DeclOrStmt/Decl/Stmt/Expr/Type a través
de los pases correspondientes. Incluyen 32 raíces Expr y árboles anidados; los
pases de tipos y declaraciones aún existentes permanecen en la comparación.

No se eliminan spans, nombres, Grouping ni metadatos antes de comparar. Los
resultados exitosos se serializan a JSON con toda su estructura. Los errores se
comparan por variante, path, texto/detalles y span cuando existe. El comparador
indica la primera ruta JSON distinta; un test verifica que cambiar un nombre o
un span se detecta.

Es cobertura finita; no demuestra equivalencia universal ni cubre todas las
interacciones posibles de resolución, privacidad, caché y ámbitos.

## 3. Migración activada, y qué no se tocó

`loader.rs::prefix_expr` delega ahora en `loader_prefix.rs`, que implementa
`VisitorMut` y usa `walk_expr` para los hijos estructurales ordinarios. El match
sobre Expr enumera variantes para exigir revisión cuando aparezcan otras nuevas.

Los casos con ámbito o política propia mantienen overrides explícitos:

- **Lambda:** tipos de parámetros y cuerpo con locales propios, usando los
  recorridos existentes de declaraciones/sentencias para el cuerpo.
- **Comprensión y consulta:** origen/iterador antes de introducir el binding local;
  selección, filtro y orden con sus locales correspondientes.
- **Identificadores, constructores y enums:** mismas reglas de nombres propios,
  builtins, prefijos conocidos y privacidad que antes.
- **Cast:** conserva la regla previa de Struct y Lista<Struct>, sin ampliarla
  silenciosamente a otros tipos.
- **Tipos de argumentos:** el helper previo ya recorre el tipo; no se aplica
  después un segundo paseo que pueda duplicar prefijos.

Se preservan incluso particularidades discutibles del pase anterior: el
prefijado incondicional del nombre en StructInit y no recorrer defaults de lambdas
en este pase. Corregirlas requiere casos semánticos propios, no hacerlo de
incógnito dentro de una refactorización equivalente.

**Pendiente de migrar:** declaraciones, sentencias, helpers de tipos y resolución
de nombres transitivos. Por tanto, ya existe un consumidor real del visitante,
pero aún no hay un recorrido único de todo el loader.

## 4. Sensibilidad frente a una migración incorrecta

Se sustituyó temporalmente el prefijado de `Expr::Ident` por un no-op en la nueva
implementación. El diferencial AST falló con exit 101 esperado y mostró nombres
old/new diferentes. Después se restauró el archivo y se ejecutó el runner completo
con éxito. Evidencia: `mutacion-prefijado.{json,log}`.

Este ensayo local es distinto de las tres mutaciones estructurales que ya corren
automáticamente en copias temporales. El diferencial del loader sí queda integrado
en cada runner/CI; no se añade por ahora otro job que inyecte esa cuarta mutación.

## 5. Runner y calidad

`tests/gramatica/verificar_loader.py --out RUTA` comprueba el hash congelado y ejecuta
`cargo test --locked -p lumen-sema`, guardando `disco.json`, `memoria.json`, `ast.json`,
`rust.log` y `resultado.json`. Borra informes previos de esos tres tipos antes del
ensayo para no aceptar artefactos obsoletos como evidencia.

`tests/gramatica/verificar.py` pasa de cuatro a **cinco etapas**: unit tests del
reconocedor, EBNF, frontend Rust, loader y mutaciones aisladas. La etapa nueva entra
por tanto en el job `gramatica-ast`; `cargo test --workspace` también la incluirá
por ser pruebas unitarias de sema. **La ejecución remota de CI no está acreditada.**

### Límite de Clippy que no se oculta

`cargo clippy -p lumen-sema --all-targets -- -D warnings` falla por **30 dead_code
preexistentes** de `lumen-vm` cuando las dev-dependencias de sema lo construyen sin
features por defecto. No se modificó la VM ni se suprimió ese lint en el proyecto.

Se acreditan por separado:

1. sema de producción: `--lib -- -D warnings`, exit 0, sin excepción.
2. sema all-targets: `-- -D warnings -A dead_code`, exit 0 **con esa excepción
   explícita**, para revisar el resto de lints de las nuevas pruebas. En esa revisión
   se corrigió un `type_complexity` nuevo mediante un alias, no una supresión.
3. lexer/parser/fmt all-targets estricto: exit 0.

No se anuncia «Clippy workspace/all-targets limpio». Los logs de los intentos y
de la revisión final permiten distinguir el bloqueo previo de un lint nuevo.

## 6. Qué sigue

1. Migrar el siguiente pase de declaraciones/sentencias o nombres transitivos por
   separado, usando esta misma referencia y suite diferencial antes/después.
2. Añadir escenarios de ámbito/privacidad según cada pase y proteger los defectos
   que se decida corregir con expectativas nuevas explícitas.
3. Ampliar los diez casos sintácticos sólo-parser y completar la gramática.
4. Inventario/modularización de `can_assign` sin endurecimiento encubierto.
5. VCS/CI real, fixpoint y validación amplia/multibackend antes de publicar.

**No ejecutado en este bloque:** workspace completo, una nueva matriz de cinco
motores, sanitizadores, fixpoint, benchmarks, CI remoto o publicación. Las cifras
multibackend y de memoria de entregas anteriores siguen siendo históricas, no se
reutilizan como ejecución actual. No se ha implementado C0, inferencia, transferencia,
ediciones ni sintaxis nueva.

Evidencias y parches: [resultados-loader-visitante/README.md](resultados-loader-visitante/README.md).
