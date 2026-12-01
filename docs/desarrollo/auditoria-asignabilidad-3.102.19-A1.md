# Auditoría de asignabilidad A1 — fuentes 3.102.19

> Histórico 3.102.19. El [bloque aprobado 3.102.20](listas-casts-3.102.20.md) corrige listas literales y rechaza casts no implementados. Las reproducciones y cifras A1 de abajo no se reatribuyen al código nuevo; el resto de propuestas sigue pendiente.

**Auditoría y propuesta, no endurecimiento implementado.** Corte documental: 11 de noviembre de 2026; los timestamps del sandbox/herramientas pueden diferir. No se cambia VERSION, Cargo.toml, Cargo.lock ni código productivo. Se añaden pruebas, oráculos, runner y documentación. No hay ejecutable nuevo ni release 3.102.20.

## 1. Resultado ejecutivo

Hay comprobaciones estáticas reales y uniformidad en el pequeño dominio escalar examinado, pero no un sistema estático sólido. Se reproducen programas cuya anotación estática es `entero`, lista de enteros o estructura y cuyo valor real es texto.

**Que la batería de caracterización apruebe significa que reproduce el estado actual, incluidos los defectos. No significa que los programas aceptados sean semánticamente seguros ni que se hayan corregido los hallazgos.**

| Evidencia nueva | Resultado |
|---|---:|
| Casos semánticos fuente | **169**: 144 escalares + 25 bordes |
| Resultado actual de esos casos | **119 aceptados / 50 rechazados** según oráculos fijados |
| Contextos escalares | 36 combinaciones × declaración, reasignación, argumento, retorno |
| Ejecución observable | **12 fuentes**, cinco modos: VM, JIT, bytecode, C, Cranelift |
| Runner de proceso | **265 PASS / 0 FAIL** = 169 checks + 60 ejecuciones + 36 builds |
| Suite Rust `lumen-sema` completa | **105 PASS / 0 FAIL / 0 ignoradas**, seis tests agregados nuevos |
| Regresión Python completa seleccionada | **74 PASS** (40 gramática + 6 herramientas + 11 empaquetado + 3 red + 8 torture + 6 tipos) |
| Fmt y Clippy sema aislado/all-targets/-D warnings | **PASS** |

Los 169 casos no son 169 nuevos tests Rust. Los seis tests Rust nuevos agrupan las matrices y la identidad AST de aliases. Tampoco se suman builds/ejecuciones como tests unitarios adicionales. LLVM no se ejecutó en esta auditoría; su validación C0 anterior sigue siendo histórica y no demuestra estos casos.

## 2. Procedencia y controles

- Binario estándar debug Linux x86_64 restaurado desde el respaldo de evidencia 3.102.19: SHA-256 `3a69b2774903d37c3412c66ffe4b680d004881708c283fc8387c35d721d65660`. `--build-info`: versión 3.102.19, legacy=false, debug=true.
- No se recompila ni modifica la CLI para obtener los resultados de proceso. Todos los archivos productivos son idénticos por SHA-256 al baseline anterior. La suite sema sí se compila desde las fuentes actuales para ejecutar las pruebas nuevas.
- Rust 1.100.0, `cargo test --locked -p lumen-sema`; sin actualizar dependencias ni lockfile. Resultados, compilados y fuentes temporales fuera de `Lumen/`.
- `tests/tipos/casos.py` mantiene oráculos explícitos; `casos.json` permite ejecutar los mismos casos directamente por lexer/parser/sema Rust. Un test Python exige identidad fixture/generador, IDs únicos y cobertura de los cuatro contextos.
- Cada llamada de argumento contiene una invocación real. Cada prueba Rust exige lexing y parsing correctos antes de comprobar códigos semánticos. Se verifican los conjuntos de códigos, no orden, texto exacto o cantidad de diagnósticos duplicados.
- El runner guarda stdout/stderr/exit y comandos. Los códigos se extraen después de retirar escapes ANSI. Una exploración inicial tuvo errores del instrumento (ANSI sin retirar e invocación omitida); **sus discrepancias no se cuentan como bugs del compilador**. Se conservan aparte y se repite la matriz corregida completa.
- En ejecución se exige exit=0, stdout exacto y stderr vacío contra un oráculo independiente, no consenso entre motores. Un fallo de build nunca cuenta como rechazo estático válido. JIT habilitado no prueba compilación de toda función.

## 3. Tabla escalar actual

Filas = destino, columnas = tipo de origen. ✓ significa que `check` acepta actualmente. Los orígenes `numero`/`cualquiera` contienen texto en estas sondas; no se oculta detrás de un valor numérico compatible.

| Destino ← origen | entero | decimal | texto | booleano | numero | cualquiera |
|---|---:|---:|---:|---:|---:|---:|
| entero | ✓ | no | no | no | ✓ | ✓ |
| decimal | ✓ | ✓ | no | no | ✓ | ✓ |
| texto | no | no | ✓ | no | ✓ | ✓ |
| booleano | no | no | no | ✓ | ✓ | ✓ |
| numero | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| cualquiera | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |

Esta tabla coincide en los cuatro contextos examinados: **25 aceptaciones y 11 rechazos por contexto**. Los rechazos usan E031 en declaración/reasignación, E041 en argumento y E102 en retorno. No se extrapola uniformidad a métodos, closures, destructuración, builtins o todo tipo compuesto.

`numero` y `cualquiera` se convierten ambos a `Type::Numero`, y después a `TypeInfo::Numero`. `decimal` es una variante distinta. Separarlos exige representar tipos diferentes, revisar builtins/imports/stdlib e introducir una migración; no basta cambiar una condición en `can_assign`.

## 4. Hallazgos reproducidos

### A1-01 — salida del dinámico sin comprobación general

```text
cualquiera origen="dinamico";
entero destino=origen;
```

Aceptado. El valor conserva el tag runtime **texto**, en declaración, argumento y retorno representativos. El contrato E107 del punto de entrada sigue protegiendo el estado del proceso; **no convierte cada asignación/argumento/retorno del lenguaje en una comprobación dinámica de tipos**.

Origen: atajo simétrico de `can_assign` cuando cualquiera de los dos lados es `Numero`.

### A1-02 — entero → decimal aceptado sin conversión implícita materializada

```text
decimal destino=7;
```

Aceptado, pero el tag observado es **entero**, también en reasignación, argumento y retorno. IR no inserta conversión en esas fronteras. Esto puede ser una política de subtipo numérico o una implementación incompleta; debe especificarse antes de prometer que una anotación decimal produce Float.

Materializar automáticamente Int64→Float64 no es inocuo: valores grandes pueden perder precisión. La batería actual usa 7 y no pretende medir toda la frontera IEEE-754.

### A1-03 — lista inferida sólo desde el primer elemento

```text
lista<entero> xs=[1,"texto"];   // aceptado
lista<entero> ys=["texto",1];   // E031
```

`analyze_expr(Expr::List)` visita los elementos restantes, pero el bloque de incompatibilidad está vacío y el tipo se obtiene del primero. La ejecución confirma texto real en `xs[1]`. También se acepta `[1,2.5]` como lista de enteros y se rechaza el orden inverso al asignarlo a lista de enteros. Lista vacía se representa como `Lista(Numero)`, no como un tipo de elemento desconocido contextual dedicado.

### A1-04 — casts de compuestos/nominales sin comprobación o conversión real

```text
lista<entero> xs=["texto"] como lista<entero>;
estructura P{v:entero}
funcion P f(){retornar "texto" como P;}
```

Ambos aceptados. En ejecución sigue habiendo **texto**. Sema adopta el tipo destino; IR sólo genera conversión para entero/decimal/booleano/texto y deja otros destinos sin operación. La representación nominal de `P` no se construye ni se valida con ese cast.

No se afirma que todos los casts sean no-op: las conversiones escalares tienen implementación real y reglas de error propias. El cast a vacío ya se rechaza con E109 desde C0.

### A1-05 — TypeVar como wildcard y pérdida de identidad genérica

```text
funcion T f<T>(){retornar "texto";}
entero x=f<entero>();
```

Aceptado y devuelve texto real. En el cuerpo genérico `TypeVar` funciona como comodín, por lo que no se demuestra el contrato para todo T. Se reproduce además aceptación de un argumento de tipo extra, de nominales desconocidos en firmas y de `Caja<texto>` donde se espera `Caja<entero>`: al resolver a Struct nominal la comparación por nombre no conserva esa distinción.

Estos tres últimos casos son caracterización **estática**, no una campaña runtime de todas las operaciones sobre genéricos.

### A1-06 — dirección de parámetros en asignabilidad de funciones

La rama `Func` compara parámetros con `can_assign(t, v)`, la misma dirección del retorno. Con las reglas numéricas actuales acepta función de parámetro entero donde se declara callable de parámetro decimal; rechaza el caso inverso. No es la contravarianza habitual de parámetros. Pruebas estáticas en ambas direcciones fijan la reproducción; no se presenta una explotación runtime nueva de ese caso.

### A1-07 — vacío, referencias y dueños no tienen una regla uniforme de valor/capacidad

- Vacío → `cualquiera` se acepta al declarar o pasar argumento, pero el mismo retorno produce E102 por la guarda adicional de C0.
- En una firma se acepta pasar `prestado entero` a un parámetro `prestado mut entero`; `can_assign` no distingue la mutabilidad al comparar ambos wrappers.
- `dueno` y préstamos se desempaquetan recursivamente para asignabilidad; esa aceptación no demuestra transferencia, exclusividad ni lifetime estático.

No se cambia aquí el contrato de memoria ni se anuncia un checker de ownership afín.

## 5. Propuesta de reglas — PENDIENTE DE APROBACIÓN

Ninguna fila de esta sección es implementación actual. Recomendación: migración por etapas con diagnósticos y casos antes/después, no activar todas las restricciones en una sola pasada.

| Decisión | Recomendación | Consecuencia que debe aceptarse |
|---|---|---|
| Identidad de `numero` | Separarlo de `cualquiera`: `numero` sólo unión numérica, `cualquiera` dinámico | Revisar AST/TypeInfo/builtins y usos históricos de `numero`; rompe usos no numéricos existentes |
| Dinámico → tipo concreto | Exigir conversión explícita soportada; no aceptar silenciosamente | Revisar stdlib y builtins hoy tipados como Numero antes de endurecer sus consumidores |
| Entero → decimal | En fronteras de almacenamiento/llamada/retorno, exigir conversión explícita en una primera regla estricta | Más casts en programas existentes; evita conversión implícita de Int64 que pierda precisión. Alternativa: conservar subtipo numérico y documentar tags |
| Listas | Revisar todos los elementos; permitir heterogeneidad sólo con destino dinámico explícito; vacías tipadas por contexto | `[1,"texto"]` deja de fingir `lista<entero>`; definir inferencia de listas numéricas mixtas y mutabilidad antes de decidir covarianza |
| Cast nominal/compuesto no implementado | Rechazarlo con diagnóstico, no sólo cambiar el tipo estático | Programas aceptados con esos casts pasarán a error hasta implementar validación/conversión real |
| Genéricos | Validar aridad/nombres, preservar identidad de argumentos; comprobar cuerpo sin TypeVar-wildcard | Requiere resolver tipos y sustituciones, no sólo endurecer `can_assign` |
| Funciones, vacío y wrappers | Definir dirección de parámetros/retorno y distinguir ausencia de valor de valor dinámico; reglas de memoria aparte | No inferir permiso mutable/propiedad sólo por compatibilidad del contenido |

### Secuencia de implementación propuesta

1. **Primero correcciones locales y diagnósticos:** listas (todos los elementos), rechazo de casts no implementados, aridad genérica, regresiones antes/después. Mantener las pruebas históricas renombradas como reproducción previa cuando cambie el contrato; no borrar la evidencia roja.
2. **Después separación numérico/dinámico y conversiones:** inventario por AST de usos reales, tabla de builtins, fixtures stdlib/selfhost y plan de migración. Aprobación explícita de las tres primeras filas antes de romper compatibilidad.
3. **Después identidad genérica y callable/wrappers:** pruebas de sustitución, varianza y coherencia. La política de ownership/transferencia necesita diseño propio.
4. **Cierre de cada etapa:** matrices afectadas, workspace completo cuando cambie producción, versión nueva, README honesto y respaldo verificado antes de limpiar.

## 6. Reproducción

Desde la raíz con herramientas instaladas y salidas nuevas fuera del proyecto:

```sh
export CARGO_TARGET_DIR=/tmp/lumen-tipos-target
export PYTHONDONTWRITEBYTECODE=1
cargo test --locked -p lumen-sema
cargo clippy --locked -p lumen-sema --all-targets -- -D warnings
cargo fmt --all -- --check
python3 -m unittest discover -s tests/tipos -p 'test_*.py' -v
# CLI 3.102.19 estándar, construido o restaurado con su hash comprobado:
python3 tests/tipos/verificar.py --lumen /ruta/a/lumen --out /tmp/lumen-tipos-nuevo
python3 scripts/verificar_workspace_limpio.py
```

No se presupone que otro binario/versionado produzca la caracterización anterior; si cambia, el runner debe fallar, no actualizar expectativas solo. El test de caracterización deberá migrarse de forma deliberada al aprobar reglas nuevas.

## 7. Validación, límites y entrega

No se repite la suite workspace completa, gramática/mutaciones, sanitizadores, LLVM, Windows, red/TLS ni campañas largas: **no cambió producción**. Los 1.387 tests workspace y otras cifras del [cierre C0](cierre-fase1b-c0-3.102.19.md) son históricos; no se reatribuyen a esta auditoría. La evidencia nueva es la detallada aquí y en el índice externo. No se afirma inspección exhaustiva, prueba formal o ausencia de otros defectos.

Fuentes y evidencia se respaldan en [subcarpeta A1 de Drive](https://drive.google.com/drive/folders/1LpDDhjcZxhoQn7T9YUdmHzhwULcU74WO), separadas del cierre C0 anterior. Verificación remota de padre/tamaño/MD5 y comprobación local del contenido de archivos no equivale a descargar/restaurar el remoto. Se conservan el ejecutable Windows QA1 y los respaldos anteriores. El proyecto permanece sin artefactos generados; no se borra ninguna fuente ni fixture.
