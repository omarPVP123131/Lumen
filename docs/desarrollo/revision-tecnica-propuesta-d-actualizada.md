# LÚMEN — Propuesta D: revisión técnica, gramática y cambios al compilador

Base histórica: documento «Propuesta D» y auditoría de fuentes 3.102.1.
**Estado vigente: fuentes 3.102.9, balance del loader y gramática de declaraciones; ver §22.**
Procedencia: revisión adjunta por el usuario, contrastada con el workspace real y
las evidencias locales de 3.102.1, 3.102.2 y esta ejecución 3.102.3.

> **Cómo leer este informe actualizado.** Las secciones 1–15 preservan el análisis
> técnico y los estados históricos del revisor externo, con correcciones puntuales.
> Sus expresiones «no he ejecutado» describen al autor de esa revisión, no la
> ausencia de las ejecuciones locales registradas aquí. **§22 prevalece** para
> estado actual, autorización, prioridades y resultados. Una recomendación del
> revisor NO equivale a aprobación del usuario ni a implementación.
>
> Marcas: **[lectura]** = inspección de fuentes; **[ejecutado localmente]** = evidencia
> guardada; **[diseño]** = propuesta no implementada; **[pendiente]** = trabajo no
> acreditado. Las marcas antiguas `[verificado]` de §§1–15 significan lectura,
> salvo que indiquen explícitamente ejecución. No se acredita CI remoto.

---

## Resumen ejecutivo

**Avance efectivo de esta continuación (3.102.3):** FMT-001/002/003 corregidos;
55/55 casos de ida/vuelta sin exenciones; mutaciones del visitante automatizadas;
corpus 71, contraste EBNF 61; 159 pruebas focalizadas y 77 de sema PASS. Gramática
integral, integración del loader, VCS/CI remoto y C0 siguen pendientes. Los resultados
históricos y las propuestas se conservan abajo sin confundirlos con este avance.


**Qué es.** Revisión técnica de la «Propuesta D» (sintaxis uniforme, tipos opcionales con inferencia y `transferir`) contrastada con el código de Lumen 3.102.1. El cuerpo histórico es auditoría y diseño; esta actualización incorpora el estado real de las implementaciones acotadas de fase 1a y 1b (§16). No implementa D1/D2/D3 ni C0.

**Veredicto.** La dirección es buena, pero **no recomiendo aprobarla como un solo paquete**. Propongo dividirla en tres propuestas independientes: D1 (sintaxis), D2 (inferencia) y D3 (`transferir`), y construir antes una red de seguridad (conformidad de sintaxis, visitante único del AST, referencia normativa única).

**Actualización tras el contraste con ejecución (§14).** Un informe de verificación con programas reales corrigió varias de mis afirmaciones y añadió hallazgos que cambian el orden de trabajo: el compilador actual **acepta retornos de tipo incorrecto y rutas sin retorno**, la aritmética genérica (`T + T`) no pasa el chequeo, y `retornar 7` en `principal` termina con código 0. Mi decisión de basar D2 en los genéricos actuales queda revisada (§12.3).

**Los hallazgos que más pesan**
1. **El AST no tiene variante explícita para tipo omitido.** Hoy `sea` se representa mediante `Type::Struct("Infer")`; reemplazar ese centinela es diseño pendiente (§1, F8).
2. **La gramática vive en tres sitios** (parser de Rust, compilador autoalojado `parser.nv`, formateador/LSP) y `grammar.ebnf` está desfasada. **Ahora existe una suite acotada**, no conformidad integral; la histórica se ha congelado y sólo se amplía la semilla verificada (H3, §10.8, §16).
3. **Los módulos se aplanan con varios recorridos paralelos del AST**; cada nodo nuevo puede fallar en silencio (§10.10).
4. **Cinco motores de ejecución** (VM, JIT, C, Cranelift, LLVM): existe un runner diferencial (`scripts/fuzz_diferencial.py`) que hay que ampliar y consolidar para D, no crear (§10.17, §14).
5. **La precedencia de operadores es poco convencional** y cambiarla altera programas existentes (H1, §9.4).
6. **`transferir` solapa con `dueno`/`prestado`**, que ya existen pero casi no se usan en código vivo (F1, §10.1).
7. **Los pipes `|x|` y `Numero` contradicen** «sin pipes» y «sin tipado dinámico» (F2, F3).
8. **Funciones gigantes** en VM, JIT, `sema` y `lumen-aot` hacen arriesgado tocar el backend (H4, §10.17).
9. **Diagnósticos:** códigos del parser sin documentar, tipos impresos con formato de depuración y sin localización (H2, §10.9).
10. **Confirmado por ejecución:** retornos incompatibles y rutas sin retorno aceptados; `T + T` rechazado (E035); código de salida de `principal` 0 en los casos medidos; código superior más `principal` no equivale a código superior más `main` (§14).

**Cifras de referencia (verificadas por búsqueda de texto).** 343 archivos `.nv` vivos en la fotografía anterior al corpus, con ~1 042 coincidencias textuales de firmas antiguas (`stdlib` 759, `examples` 260); 2 060 `.nv` en total (el resto es histórico, `legacy` y `fuzz`); 0 usos de `transferir`; 1 uso de pipes.

**Recomendaciones del revisor, no aprobación global del proyecto** (registro histórico en §12.2; estado vigente en §16): dividir D en tres propuestas; edición del lenguaje por paquete (`edicion = "2"`) con idioma en el manifiesto; precedencia corregida solo en la edición 2; pipes `|x|` retirados en la edición 2; inferencia de parámetros diseñada como sistema de restricciones (la idea de «genéricos implícitos» quedó revisada tras el contraste con ejecución, §12.3); correcciones previas de retornos (C0); `transferir` independiente de `dueno`; referencia normativa única y `docs/propuestas/`.

**Mapa del documento**

| Sección | Contenido |
|---|---|
| 1–3 | Choques de D con el código, estado actual y fallos de la propuesta |
| 4–7 | Gramática propuesta, cambios por crate, plan inicial y diagnósticos |
| 8–9 | Hallazgos adicionales (H1–H6) y mejoras de escalabilidad y legibilidad |
| 10 | Auditoría de proceso, documentación, robustez y cada crate (10.1–10.18) |
| 11 | Plan priorizado: división de D, fases, victorias rápidas y riesgos |
| 12 | Decisiones abiertas y orden recomendado para cerrarlas |
| 13 | Qué no he podido comprobar |
| 14 | Contraste con ejecución: correcciones y hallazgos confirmados |
| 15 | Revisión histórica de la Fase 1a (versión 3.102.2) y recomendaciones siguientes |
| 16 | Fotografía 3.102.3: formatter, mutaciones y conformidad ampliada |
| 17 | Fotografía 3.102.4: equivalencia y primera migración del loader |
| 18 | Estado vigente 3.102.5: tipos, declaraciones y sentencias sobre visitantes |

**Convenciones.** **[por verificar]** marca lo que no he comprobado ejecutando. Los recuentos son búsquedas de texto y los tamaños de función son aproximados. Las recomendaciones son juicio de diseño.

---

## 1. Choques de D con el código existente

La dirección de D es buena (un patrón `nombre: Tipo`, `sea` uniforme, tipos opcionales con comprobación estática). Pero el documento está escrito como si el lenguaje partiera de cero, y el código ya tiene decisiones que chocan con él. Los cuatro choques más serios:

1. **Ya existe `dueno` / `prestado` / `prestado mut`** (aparecen en 272 archivos `.nv`, pero solo 4 son código vivo: `examples`, `stdlib`, `tests` y `benchmarks`; el resto es documentación histórica, `legacy` y `fuzz`). D introduce `transferir` sin mencionarlos ni explicar cómo conviven. Matiz importante (ver F1): el README 3.102.1 ya admite que `dueno` y `prestado` sin `mut` son anotaciones heredadas por valor que **no** garantizan invalidación estática, así que el hueco que `transferir` llena es real, pero el vocabulario se solapa.
2. **Ya existen lambdas con pipes** (`|x| x + 1`) y su parámetro sin tipo se vuelve `Numero`, que es tipado laxo. D dice «sin pipes» y «no tipado dinámico».
3. **El AST no puede representar "tipo omitido"**: `Param.param_type`, `Decl::Function.return_type` y `Decl::Variable.var_type` son `Type` obligatorio. Hoy `sea` se codifica con un centinela de texto, `Type::Struct("Infer")`.
4. **El coste de migración es alto y D lo puntúa con 1/5 sin medirlo.** Cifras corregidas (ver §10.1): 343 archivos `.nv` «vivos» (ejemplos, stdlib, tests, benchmarks) con ~1042 firmas antiguas, más 239 líneas de programas embebidos en tests de Rust. Las 2553 firmas totales incluyen 1579 archivos de `docs/desarrollo` (informes y resultados), `legacy/` y `fuzz/`.

---

## 2. Estado actual del compilador (lo que D no recoge)

| Tema | Estado actual | Fuente |
|---|---|---|
| Firma de función | `funcion Tipo nombre(Tipo p, ...)` (tipo de retorno **antes** del nombre) | `parse_function`, `grammar.ebnf` |
| Parámetros | Ya acepta ambas: `entero a` y `a: entero`, por lookahead `ident :` | `parse_param` |
| Variables | `sea x = 3;` funciona porque `sea` se parsea como **tipo** (`Type::Struct("Infer")`) y luego el nombre. `sea x: entero = 3;` **no** parsea (tras el nombre solo espera `,`, `=` o `;`) | `parse_declaration`, `parse_type` |
| `sea` en otros usos | `si sea Patron = e { }` (if-let) y guard-let con `sino` | `parse_if`, `is_guard_let` |
| Destructuring | `sea a, sea b = ...`; cada destino repite tipo/`sea`, salvo `_`. La forma `sea a, b` da E011 | `parse_destructure_decl` |
| Lambdas | `funcion(params) { }` **sin** tipo de retorno posible, y pipes `\|x\| expr`. Param sin tipo en pipes = `Type::Numero` | `parse_lambda`, `parse_pipe_param` |
| Tipos | `Type` no tiene `Vacio` ni `Infer`; «vacio/void» se reconoce como nombre especial. `TypeInfo` (sema) sí tiene `Void` y `TypeVar` | `ast.rs`, `sema.rs` |
| Genéricos | Hay `TypeVar` e inferencia de variables de tipo desde argumentos (comentario «Fuzzing 3.3.9») | `sema.rs ~2208` |
| Propiedad | Wrappers `Prestado{inner,mutable}` y `Dueno(T)`; su mera presencia **no constituye tipado afín**. **No hay** análisis de «variable consumida» (no existe `transferir`, `mover` ni estado moved/consumido en sema) | `ast.rs`, `sema.rs` |
| Punto de entrada | Se acepta `main` y `principal`; con código top-level + `main`, el IR llama a `main` al final | `ir/builder.rs:261`, `aot/lib.rs:603` |
| Bilingüe | Las palabras clave principales tienen gemelo inglés (`funcion/function`, `retornar/return`, `sea/let`); no he verificado que **todas** lo tengan | `token.rs` |
| Formateador / LSP | `lumen-fmt` y `lumen-lsp` tratan `Infer` y la firma antigua | `fmt/lib.rs` (varias líneas) |

---

## 3. Qué falla o falta en la propuesta D

### 3.1 Contradicciones con el lenguaje existente

**F1. `transferir` vs `dueno`/`prestado`.**
El estado real, según el README y el CHANGELOG 3.102.1: `prestado` sin `mut` y `dueno`/`owner` son «anotaciones heredadas por valor» que **no** garantizan inmutabilidad transitiva ni invalidación estática del origen; la memoria 0014 corrigió promesas históricas (la versión 3.94 anunciaba un «Borrow Checker Estático Opcional»). Es decir, no existe hoy el análisis que D describe. Además, `dueno`/`prestado` casi no se usan en código vivo (4 archivos, ver §10.1), así que el coste de reconciliarlos es bajo si se decide pronto. Lo que sí falta en D:
- Explicar la relación con `dueno T`: tres opciones. (a) `transferir` solo válido sobre variables de tipo `dueno T`; (b) `transferir` independiente, válido para cualquier tipo, y `dueno` queda como anotación sin efecto de invalidación; (c) retirar `transferir` y dar a `dueno` la semántica de invalidación.
- Con la opción (b) conviven dos vocabularios de propiedad con efectos distintos; hay que documentarlo con ejemplos de lado a lado.
- Alinear el nombre con el incremento histórico («0015», invalidación del emisor) para no tener dos nombres para lo mismo.
Sin esta decisión, D promete una semántica («las copias anteriores siguen válidas») que un lector puede interpretar como contraria al significado habitual de `dueno`.

**F2. Pipes.**
D dice «sin una segunda forma canónica de pipes». Existen (`|x| x+1`, v3.5.14) y solo aparece 1 vez en los `.nv`, así que retirarlos es barato. Pero hay que decirlo explícitamente: deprecarlos con diagnóstico, no ignorarlos. Mientras existan, `|x|` crea un parámetro `Numero`, lo que viola «la inferencia no es tipado dinámico».

**F3. `Numero` como comodín.**
Hoy `Numero` actúa como tipo permisivo. Si no se define su relación con la inferencia (¿es un tipo concreto?, ¿es el default de un parámetro no resuelto?), el sistema nuevo heredará el comportamiento laxo sin que nadie lo decida. Propuesta: `Numero` es un tipo concreto (unión de operaciones numéricas), **nunca** el resultado de inferir una omisión.

**F4. Bilingüismo.**
D deja el inglés como «pendiente», pero cada keyword nuevo (`transferir`) necesita gemelo (`transfer`) en el mismo cambio, porque el lexer mapea ambos a un `TokenKind`. Además, el texto de los diagnósticos ya está en español; el modo inglés (`importar ingles;`) necesita su versión (ver §10.9 y §10.10). Incluir el gemelo en la propuesta, no dejarlo para después.

### 3.2 Huecos de especificación

**F5. La EBNF omite construcciones que ya existen.**
Faltan: valores por defecto de parámetros (`Param.default`), receptor `prestado mut este`, parámetros de tipo con cotas (`<T: Rasgo>`), `async`, desestructuración, `si sea` / guard-let. Con la gramática de D tal cual, estas construcciones quedan sin definición.

**F6. Colisión `sea` entre declaración y patrones.**
`sea x: T = v;` introduce `:` tras el nombre. El desambiguador de guard-let y if-let debe seguir distinguiendo `sea Patron = e sino {}` de `sea x: T = e;`. Falta la regla.

**F7. Ambigüedad entre firma nueva y antigua.**
`funcion f(...)` (nueva) frente a `funcion entero f(...)` (antigua). Y con genéricos: `funcion lista<entero> f()` frente a `funcion f<T>()`. D no da la regla de decisión. Propuesta en §5.1.

**F8. El resultado omitido no tiene representación.**
D usa `vacio` inferido, pero `Type` no tiene variante para «sin anotar». Hace falta `Type::Infer` (y retirar el centinela de texto `Struct("Infer")`).

**F9. Dónde se instancia una función sin anotaciones.**
D exige «comprobación por uso» pero no dice qué hace el *backend*. Las rutas son:
- VM y JIT: los valores llevan su tipo en ejecución (`Value`, ver §10.13), así que un solo cuerpo podría servir para todas las instanciaciones. Es una deducción del diseño, **[por verificar]** ejecutando.
- AOT (C, Cranelift, LLVM; ver §10.17): probablemente requiere una copia especializada por instanciación y nombres con sufijo (`sumar<entero,entero>`). **[por verificar]**
Esto decide si la inferencia es solo trabajo de `sema` o si toca IR y AOT (17.9k líneas). **Hipótesis histórica de §12.2, revisada en §12.3:** el experimento no valida reutilizar sin más los genéricos actuales; D2 requiere diseño de restricciones y pruebas positivas/negativas.

**F10. Inferencia y módulos.**
D pide anotación en «límites entre módulos». Pero `sema/loader.rs` resuelve símbolos por prefijo de módulo. Hay que decidir si una función sin anotar se exporta con su cuerpo (para instanciar al usarla desde otro módulo) o exige firma. Recomendación: para funciones exportadas, **anotación obligatoria en esta fase** (es el límite más simple).

Matiz tras revisar `loader.rs` (ver §10.10): los módulos se implementan **aplanando** el AST con prefijos de nombre en un solo programa, no con unidades compiladas por separado. Eso facilita instanciar funciones sin anotar entre módulos (el cuerpo está disponible), pero invalida la premisa de D de que existe un «límite entre módulos» natural: hoy no hay visibilidad `pub`/privado ni interfaz de módulo. La decisión no es técnica sino de diseño: ¿se introduce una interfaz exportada?

**F11. Código de salida de `principal`.**
D define 0 al terminar y entero explícito si se devuelve. Hoy `principal` suele escribirse `funcion entero principal()` en tests y el CLI hace `process::exit(0|1)` según el resultado de compilar/ejecutar. **[por verificar]** que el entero devuelto por `principal` llegue como código de proceso en VM, JIT y AOT.

**F12. Efecto de `transferir` sobre rutas de error.**
D dice que los errores posteriores al consumo no lo deshacen. Falta cubrir `intentar`/`?`, `romper`, `continuar` y `retornar` dentro de ramas: todas son rutas que el análisis debe unir.

### 3.3 Incoherencias internas de la propuesta D

- Habla de «siete reglas» y luego declara que no describen todo el lenguaje: quitar el número del título o enumerarlas en una sola tabla.
- La sección 14 de D puntúa **S=5** a un diseño que añade polimorfismo implícito, consumo por rutas y una edición de lenguaje; y U=5 por «reserva inequívoca» mientras admite que la convivencia está bloqueada. Poner S=4, M=1, y marcar el total como provisional dentro de la tabla.
- «Sin retorno implícito» conviene con lambdas largas, pero castiga callbacks de una línea (el caso de los pipes). Decidir y justificar: o se mantiene `|x| expr` con sentido restringido (solo expresión, retorno implícito), o se acepta la verbosidad.
- El ejemplo de `funcion` anónima declara `sea duplicar = funcion(valor) {...};` con `;` final; la gramática (`Variable = "sea" ... Expresion ";"`) lo permite, pero `FuncionAnonima` no incluye `;`. Aclarar que el `;` es de la variable.

---

## 4. Gramática propuesta (completa para el núcleo)

Cambios sobre D: se añaden defaults, receptor, genéricos, async y los gemelos ingleses; los tipos omitidos se representan con `Infer`.

```ebnf
(* Declaraciones *)
Variable        = ( "sea" | "let" ), Identificador, [ ":", Tipo ], "=", Expresion, ";" ;
Destructurar    = Destino, ",", Destino, { ",", Destino }, "=", Expresion, ";" ;
Destino         = ( ( "sea" | "let" | Tipo ), Identificador ) | "_" ;
                  (* como hoy: cada destino repite "sea" o su tipo; solo "_" va sin él.
                     Corregido tras la Fase 1a: "sea a, b = ..." da E011 *)

FuncionNombrada = [ "async" ], ( "funcion" | "function" ), Identificador,
                  [ "<", ParamsTipo, ">" ],
                  "(", [ Parametros ], ")", [ ":", Tipo ], Bloque ;

FuncionAnonima  = ( "funcion" | "function" ),
                  "(", [ Parametros ], ")", [ ":", Tipo ], Bloque ;

Parametros      = Parametro, { ",", Parametro } ;
Parametro       = Receptor | ( Identificador, [ ":", Tipo ], [ "=", Expresion ] ) ;
Receptor        = [ "prestado" [ "mut" ] ], ( "este" | "self" | "yo" ) ;

(* Expresiones primarias nuevas *)
Transferencia   = ( "transferir" | "transfer" ), "(", Identificador, ")" ;

Retorno         = ( "retornar" | "return" ), [ Expresion ], ";" ;
```

Reglas léxicas/semánticas fuera de la EBNF:

- `Tipo` incluye `dueno T`, `prestado T`, `prestado mut T` (sin cambios).
- Un parámetro sin tipo equivale a `Type::Infer`; un resultado sin anotar equivale a `Type::Infer` y se resuelve en sema.
- Formas antiguas (`funcion Tipo nombre(Tipo p)`, `Tipo nombre = v;`) siguen aceptándose en una **edición anterior** (ver §5.7) y producen una advertencia de migración.
- Pipes `|x| expr`: recomiendo **retirarlos** con diagnóstico de migración (1 solo uso, decisión 2 de §12.1). Si se mantuvieran, serían azúcar de `funcion(x) { retornar expr; }` con `x` sin tipo inferido, **nunca** `Numero`.

### 4.1 Regla de decisión firma nueva / antigua (F7)

Tras `funcion` leer un nombre o tipo candidato `t`:

1. Si el token siguiente a `t` es `(` → **firma nueva** (`funcion f(`).
2. Si es `<`, avanzar hasta el `>` que cierra (contando anidamiento): si lo que sigue es `(` → **firma nueva** genérica (`funcion f<T>(`); si lo que sigue es un identificador → **firma antigua** (`funcion lista<entero> f(`).
3. Si el siguiente es un identificador → **firma antigua** (`funcion entero f(`).

Los nombres que coinciden con keywords (`funcion void texto(...)`) se resuelven con el mismo lookahead; ya hay código que acepta keywords como nombre.

---

## 5. Cambios al compilador, por crate

### 5.1 `lumen-lexer`
- Nuevos tokens: `Transferir`/`Transfer` (palabra reservada). Mapeo en `token.rs` y `as_str`.
- Test de colisión: contar identificadores `transferir` / `transfer` en `.nv` y stdlib antes de reservar. (Medido en el workspace: 0 archivos `.nv` usan `transferir` ni `transfer` como identificador. Falta comprobar los nombres dentro de programas `.nv` embebidos en tests de Rust.)

### 5.2 `lumen-parser`
- **ast.rs**
  - Añadir `Type::Infer` y `Type::Vacio`; retirar el centinela `Struct("Infer")` (tocar `parser.rs:1456, 3353`, `fmt`, `loader.rs`).
  - `Decl::Function.return_type` y `Expr::Lambda`: añadir `return_type: Type` (con `Infer` por defecto).
  - `Param.param_type` puede ser `Infer`.
  - Nuevo `Expr::Transfer { name, span }`.
- **parser.rs**
  - `parse_function`: aplicar la regla §4.1; rama nueva que lee `nombre`, `<T>`, `(params)`, `[: Tipo]`, `Bloque`.
  - `parse_param`: permitir `ident` sin `:` (tipo `Infer`), con o sin default; mantener el lookahead existente.
  - `parse_lambda`: aceptar `: Tipo` entre `)` y `{`.
  - `parse_declaration`: tras el nombre, si `:` → `parse_type`. Cuidar que `sea` siga siendo «tipo» para la forma antigua `sea x = ...` (es el mismo resultado: `Infer`).
  - `is_guard_let` / `parse_if_let`: no confundir con `sea x: T = e;`.
  - `parse_primary`: si el token es `Transferir`, exigir `(`, `Identificador`, `)`.
  - Diagnósticos nuevos con códigos en `docs/spec/error-codes.md` (p. ej. «`transferir` espera una variable local»).
- Tests: el parser (5 914 líneas) ya tiene suite de tests; añadir casos de aceptación y rechazo por cada regla de §4.

### 5.3 `lumen-sema` (el grueso del trabajo)
1. **Resultado de función.** Antes de comprobar el cuerpo, recoger los `retornar`: unificar tipos; `vacio` si no hay valores; error si se mezcla `retornar;` con `retornar v;` o si una ruta normal termina sin devolver. Necesita análisis de rutas (hay que implementarlo: hoy no hay noción de «todas las rutas devuelven», a confirmar en `sema.rs`).
2. **Parámetros [borrador revisado por §12.3].** Investigar reutilizar la representación `TypeVar`, pero no asumir que la inferencia actual de genéricos es suficiente: cada parámetro `Infer` se trata como una variable de tipo implícita **por función**, con restricciones recogidas del cuerpo (operadores, índices, campos/métodos).
3. **Instanciación por uso.** Para cada llamada, verificar que los tipos concretos satisfacen las restricciones; reportar la llamada y la operación incompatibles. Cachear por `(función, tipos)`.
4. **Sin primera-llamada-gana.** No fijar tipos por la primera llamada; cada combinación se valida por separado.
5. **Anotación localizada.** Cuando haya ambigüedad (recursión sin base tipada, lista vacía, referencia a función sin contexto) devolver un error que indique **dónde** poner la anotación.
6. **`Numero`.** Que nunca sea resultado de una omisión.
7. **`transferir` [diseño, sin implementar].**
   - Retícula por variable: `Disponible | Consumida | PosiblementeConsumida`, con unión y rutas definidas (§12.3); no basta el esquema binario del borrador.
   - Análisis estructurado sobre el AST (el lenguaje no tiene `goto`): unir estados en `si/sino`, `elegir`, bucles (punto fijo) y salidas (`romper`, `continuar`, `retornar`, `intentar`).
   - Rechazar: argumento que no sea variable local/parametro por valor; usos posteriores (leer, prestar, mutar por campo/índice); consumir en bucle sin reasignación garantizada.
   - La reasignación completa devuelve `Disponible`.
8. **`principal`.** Aceptar `vacio` o `entero`; si `entero`, exigir que todas las rutas devuelvan.

### 5.4 `lumen-ir` y backends (`lumen-vm`, `lumen-codegen`, `lumen-aot`)
- Decidir con F9: ¿una sola copia del cuerpo con tag dinámico, o instancias especializadas?
- Si se especializa: nombrado (`sumar$entero$entero`), registro en `program.funcs` (hoy indexado por nombre), y llamadas resueltas a la instancia correcta.
- Si se usa un solo cuerpo en VM/JIT pero el AOT tipado exige especialización, reflejar la diferencia en la especificación (puede ser una restricción de AOT en la primera entrega).
- `principal`: propagar el entero devuelto a código de proceso en los tres caminos de ejecución **[por verificar]**.

### 5.5 `lumen-fmt`
- Imprimir la sintaxis nueva por defecto; modo `--migrar` que reescribe `funcion Tipo f(Tipo p)` → `funcion f(p: Tipo): Tipo`.
- Reemplazar las comprobaciones de `Struct("Infer")` por `Type::Infer`.
- Conservar los comentarios al reescribir (fmt ya tiene reglas propias; probar con los 343 `.nv` vivos y, en una segunda pasada, con todos los de §10.1).

### 5.6 `lumen-lsp`, `lumen-doc`, `lumen-repl`
- LSP: hover de parámetros y retorno inferidos (mostrar el tipo resuelto como «inlay hint»); diagnósticos de §7.
- Doc: generar la firma con tipos inferidos cuando existan.
- REPL: aceptar declaraciones nuevas.

### 5.7 Migración / ediciones del lenguaje
- Añadir `edicion` al manifiesto del proyecto (`lumen-project`): `edicion = "2"` activa la gramática nueva; sin campo, gramática antigua.
- Un archivo no mezcla gramáticas.
- `lumen fmt --migrar` + `lumen check --edicion 2` como herramientas de transición.
- Cifras para dimensionar (corregidas, ver §10.1): 343 `.nv` vivos con ~1042 firmas antiguas (`examples` 260, `stdlib` 759, `benchmarks` 19, `tests` 4); más 239 líneas de programas `.nv` embebidos en tests de Rust; fuera de ese núcleo, `docs/desarrollo` (944 firmas), `legacy` (382) y `fuzz` (185). 1 lambda con pipes, 0 usos de `transferir`/`mover`, 0 usos de `sea x: T`.

---

## 6. Plan por etapas con criterios de aceptación

> Nota: este plan es el borrador inicial. El orden recomendado tras toda la auditoría, con la división de D en tres propuestas, está en la sección 11 y prevalece sobre este.

| Etapa | Entrega | Aceptación |
|---|---|---|
| 0 | Decidir F1 (transferir vs dueno), F2 (pipes), F9 (backend) | Tres decisiones escritas en el documento |
| 1 | Parser: firma nueva, `sea x: T`, param sin tipo, retorno en lambdas; AST con `Infer`/`Vacio` | Suite del parser verde + tests nuevos; los 343 `.nv` vivos siguen parseando con la gramática antigua |
| 2 | Sema: resultado inferido y `vacio`; `principal` | Rechaza `precio(con_descuento)` del documento; acepta `saludar()` y `duplicar` |
| 3 | Sema: parámetros inferidos por uso | `sumar(10,20)` y `sumar(1.5,2.5)` válidos; `primero(42)` rechazado con diagnóstico claro |
| 4 | `transferir` con dataflow (si F1 lo mantiene) | Rama, bucle y reasignación del documento, con sus rechazos |
| 5 | fmt `--migrar`, edición en manifiesto | Migrar el repo y pasar `cargo test` completo + los `.nv` de `tests/` |
| 6 | Backends: instanciación / `principal` como código de salida | Mismos resultados en VM, JIT y AOT sobre el programa de muestra |

---

## 7. Diagnósticos propuestos (español, con acción)

- Parámetro sin resolver:
  `No puedo deducir el tipo de «elementos» en «primero». Añade una anotación: elementos: lista<entero>.`
- Llamada incompatible:
  `«primero(42)»: un entero no admite acceso por índice (necesario en «primero», línea N).`
- Ruta sin retorno:
  `«precio» devuelve un valor en una rama pero no en todas. Falta «retornar» después del «si».`
- Consumo:
  `No puedes usar «datos»: su valor se transfirió en la línea N. Asígnale un valor nuevo antes de volver a usarla.`

---

## 8. Hallazgos adicionales verificados en el código

Estos puntos no están en D, pero afectan directamente a que la sintaxis sea predecible. Los números salen de leer `parser.rs`, `vm.rs`, `error-codes.md` y `grammar.ebnf`.

**H1. Precedencia de operadores poco convencional.**
La cadena real de `parse_expression` es:

`|>` (pipe) → `?:` → `||` → `&&` → comparación (`== != < <= > >=`, **también `&` y `..`/`..=`**) → suma (`+ - ++`, **también `|` y `^`**) → desplazamiento (`<< >>`) → `* / %` → unarios.

Consecuencias:
- `1 + 2 << 3` se evalúa como `1 + (2 << 3)` (= 17). En C, Rust y Python el desplazamiento es *más débil* que la suma (= 24).
- `|` y `^` tienen la misma prioridad que `+` y `-`; `&` la tiene que `==`. En C, `&` > `^` > `|` y los tres quedan por debajo de `==`/`!=`; en Rust quedan por encima de las comparaciones. En ambos, `&` > `^` > `|` y los tres por encima de `&&`.
- El rango `..` comparte nivel con la comparación.
- El símbolo `|` tiene **tres significados**: OR de bits, separador de patrones en `elegir` y delimitador de lambdas. El parser lo resuelve con una bandera (`match_arm_pipe`), que es un parche, no una regla.

Esto es justo el tipo de detalle que obliga a abrir una edición más tarde. Propuesta en §9.4.

**H2. `error-codes.md` no cubre los códigos que emite el parser.**
El parser emite 20 códigos distintos (`E011`…`E052`); 14 de ellos no están en `docs/spec/error-codes.md` (que lista 32 códigos en total, muchos de otras fases). Además, un mismo código se reutiliza con textos distintos (p. ej. `E015` para `')'` y para `'|'` de lambdas, `E014` para `'('` de función y de lambda). Un `lumen explain` fiable necesita un código por causa.

**H3. `grammar.ebnf` está desfasada.**
Sigue describiendo `funcion Tipo nombre(...)` y no menciona lambdas ni el operador `|>`; no tiene tests que la comparen con el parser. Hoy nada falla si el parser y la gramática divergen.

**H4. Funciones gigantes.**
Medido por líneas entre declaraciones `fn` (aproximado):
- `run_function_or_value` en `lumen-vm/src/vm.rs`: ≈ 7 600 líneas (de la 1237 a la 8878).
- `emit_inline_body` en `lumen-vm/src/jit.rs`: ≈ 4 000 líneas.
- `can_assign` en `lumen-sema/src/sema.rs`: empieza en la línea 4690 y es la regla central de compatibilidad de tipos.

La inferencia de D va a tocar justamente `can_assign` y la unificación de tipos. Con funciones de ese tamaño, cada cambio arriesga regresiones silenciosas.

**H5. `;` obligatorio sin recuperación.**
`expect_semicolon` emite `E012` y sigue, sin saltar al siguiente punto de sincronización. Un `;` olvidado produce errores en cascada; D promete diagnósticos que «nombren el bloque», pero el parser no tiene hoy ese contexto.

**H6. Orden de las comprobaciones de `sea`.**
`sea` se interpreta como tipo para variables, como patrón en `si sea` y como guard-let. Añadir `sea x: T = v;` aumenta los casos en un lookahead que ya es delicado (F6).

---

## 9. Mejoras para escalabilidad y legibilidad (propuestas)

### 9.1 Una sola forma por idea
Duplicados actuales: `entero a` y `a: entero`; `sea` y `let`; `funcion(x) {}` y `|x| expr`; `funcion Tipo f()` y (propuesta) `funcion f(): Tipo`.

- Regla: **una forma canónica, las demás son *aceptadas con aviso* y reescritas por `lumen fmt`**.
- Crear un registro `docs/spec/formas-canonicas.md` con una tabla `idea → forma canónica → formas aceptadas (con fecha de retirada)`.
- Ningún duplicado nuevo se añade sin entrada en esa tabla.

### 9.2 Una gramática que sea la fuente de verdad
- Mantener `grammar.ebnf` como archivo normativo y generar desde él (o validar contra él) los casos de prueba.
- Tests de conformidad: por cada regla, una lista de programas **aceptados** y otra de **rechazados**, en `tests/gramatica/`.
- CI falla si el parser acepta algo que la EBNF no describe, o si la EBNF describe algo que el parser rechaza.
- Incluir en la EBNF: lambdas, `|>`, `sea` en guard-let, defaults de parámetros, receptor y `async` (hoy ausentes, ver F5 y H3).

### 9.3 Palabras reservadas con presupuesto
- Hoy cada palabra existe en español y en inglés, así que reservas el doble de nombres.
- Propuesta: **reservar solo las del idioma activo** (hoy `importar ingles;` cambia el modo; ver §10.10 para moverlo a una directiva propia). Así `transferir` no ocupa un nombre en un archivo inglés, y `transfer` no lo ocupa en uno español.
- Preferir palabras **contextuales** (solo significan algo en una posición concreta) a reservadas siempre que la gramática lo permita.
- Mantener un archivo `docs/spec/palabras-reservadas.md` generado automáticamente por el lexer, con un test que impida añadir una sin documentarla.

### 9.4 Reglas fijas para lo que rompe compatibilidad más tarde
Cerrar y publicar **antes** de ampliar el lenguaje:

| Tema | Estado | Propuesta |
|---|---|---|
| Precedencia | Ver H1 | Tabla única y probada, con los bits por encima de las comparaciones (como Rust): unarios › `* / %` › `+ - ++` › `<< >>` › `&` › `^` › `\|` › comparación › igualdad › `&&` › `\|\|` › rangos › `?:` › `\|>` |
| Asociatividad | Implícita en el parser | Escribirla en la tabla (izquierda salvo `?:` y asignación) |
| Orden de evaluación | No documentado | Izquierda a derecha, argumentos incluidos; efectos de `transferir` ocurren al evaluar su argumento |
| Sombreado | Parcial: sema ya rechaza redeclarar en el mismo ámbito («La variable '{}' ya está declarada en este ámbito») | Documentarlo; decidir y probar el caso de ámbito interno (¿sombra permitida?, ¿con aviso?). [por verificar] el comportamiento en ámbitos anidados |
| Desbordamiento de enteros | No documentado | Definir (error en depuración, envolver o saturar en versión final) y fijarlo en la especificación |
| `;` | Obligatorio | Mantener, con recuperación de errores (H5) |

Cambiar la precedencia (H1) altera el significado de programas existentes; hacerlo **dentro de la edición nueva** y con un lint `L001` en la edición antigua que avise de expresiones cuyo resultado cambiaría.

### 9.5 Los errores como parte del lenguaje
- Un código estable **por causa** (resolver H2); documentar los 20 códigos del parser.
- `lumen explain E014` con ejemplo malo, ejemplo corregido y enlace a la regla de la gramática.
- Sugerencias **aplicables** (`lumen fix`): insertar la anotación que falta, añadir `retornar` en la rama, reasignar tras `transferir`.
- Recuperación de errores del parser por puntos de sincronización (`;`, `}`) para evitar cascadas (H5).
- Esto es lo que hará usable la inferencia: cuando falle, el mensaje debe decir **dónde** anotar.

### 9.6 Controlar el tamaño del compilador
- Dividir primero lo que D va a tocar: `can_assign` y la unificación de tipos de `sema.rs` en un módulo `tipos/` (compatibilidad, unificación, instanciación) con tests unitarios por regla.
- Separar el análisis de consumo (`transferir`) en su propio módulo, sin mezclarlo con la comprobación de tipos.
- Trocear `run_function_or_value` y `emit_inline_body` por familia de instrucciones, **antes** de cambiar el backend (F9); sin esto cualquier cambio de IR es de alto riesgo.
- Para el LSP, que el análisis de tipos sea incremental por función (la caché por `(función, tipos)` de §5.3 ya lo habilita).

### 9.7 Pruebas que atrapen regresiones de sintaxis
- **Ida y vuelta:** `parse → formatear → parse` debe producir el mismo AST (hay referencias a ideas parecidas en `lumen-fmt`, pero no una prueba general sobre los `.nv` vivos de §10.1).
- **Generación desde la gramática:** producir programas aleatorios válidos según la EBNF y comprobar que el parser los acepta; es el complemento natural del fuzzing que ya tienes en `fuzz/`.
- **Corpus de rechazo:** una carpeta con programas que *deben* fallar, con el código de error esperado (cubre los ejemplos de rechazo de D).
- **Migración:** `lumen fmt --migrar` sobre los 343 `.nv` vivos, luego `lumen check` y la suite completa; ningún archivo puede cambiar de comportamiento.

### 9.8 Pruebas con lectores reales
- D admite que `sea`, el español neutro y los diagnósticos necesitan validación humana.
- Protocolo corto: 5–6 personas (distintas regiones y niveles), 10 fragmentos de 6–10 líneas, sin ayuda; cada persona dice **qué hace el código y qué espera que ocurra** antes de ejecutarlo.
- Métricas: porcentaje de explicaciones correctas, tiempo, y qué palabra o símbolo provocó la duda. Repetir tras cada cambio de sintaxis importante.
- Sustituir con estos datos la tabla 91/100 de D, que hoy es solo juicio de diseño.

---

## 10. Auditoría de proceso, documentación y robustez

Ronda de solo lectura sobre el repositorio. No propone código: solo qué falla y qué mejorar.

### 10.1 Corrección de una cifra mía anterior
En la primera versión de este documento di «2060 archivos `.nv` y ~2553 firmas» como coste de migración. Era el total bruto. Desglose real:

| Zona | Archivos `.nv` | Firmas antiguas | Naturaleza |
|---|---|---|---|
| `examples` | 276 | 260 | Vivo (documentación ejecutable) |
| `stdlib` | 43 | 759 | Vivo (biblioteca estándar; el mayor bloque) |
| `benchmarks` | 23 | 19 | Vivo |
| `tests` | 1 | 4 | Vivo |
| `docs/desarrollo` | 1579 | 944 | Informes/resultados históricos |
| `legacy` | 48 | 382 | Congelado |
| `fuzz` | 90 | 185 | Regresiones |
| Tests de Rust (`.rs`) | — | 239 líneas con `funcion <tipo> ...` | Programas embebidos |

Tercera corrección (ver §14): mi cifra de ~1 042 firmas y la del contraste con ejecución (1 097) salen de expresiones regulares distintas y ninguna es exacta; la cifra de migración debe contarse con el parser (§14.3).

Segunda corrección: dije que 272 archivos usan `dueno`/`prestado`. Es correcto como total bruto, pero solo 4 están en `examples`, `stdlib`, `tests` y `benchmarks`; el resto es documentación histórica, `legacy` y `fuzz`.

Implicación: el coste real de migrar está concentrado en `stdlib` y `examples` (~1000 firmas), no en 2000+ archivos. `docs/desarrollo` y `legacy` pueden quedarse congelados bajo la edición antigua.

### 10.2 Documentación: cuatro referencias del lenguaje solapadas
`docs/referencia/` contiene `GUIA_LENGUAJE.md` (439 líneas), `LENGUAJE.md` (443), `language.md` (486) y `ESPECIFICACION_FORMAL_LUMEN.md` (75). Las tres primeras tienen el mismo número de ejemplos de firma antigua (11 cada una), lo que sugiere copias casi duplicadas.
- Falla: no hay una referencia normativa única; al cambiar la sintaxis habrá que editar 3–4 archivos y se desfasarán.
- Mejora: **una** referencia normativa (EBNF + semántica) y las guías derivadas de ella; el resto, enlaces. Marcar en cada documento su estado (normativo / guía / histórico).
- Además, `docs/referencia` y `README` citan versiones antiguas (3.94.23/24, 3.95, 3.98, 3.99, 3.100.0) mientras las fuentes están en 3.102.1: añadir una comprobación en CI que falle si un documento «vigente» cita una versión distinta de `VERSION`, o que use un marcador en vez de número.

### 10.3 Proceso: la propuesta D necesita un cauce formal
D se describe como «documento para revisión; no implementado ni aprobado», y hace referencia a incrementos numerados (0013, 0014, 0015) que viven en `docs/desarrollo`. Falta un cauce estable:
- Carpeta `docs/propuestas/` con un estado explícito por propuesta: *borrador → en revisión → aprobada → implementada → retirada*.
- Plantilla corta: problema, alternativas descartadas, coste de migración (con las cifras de §10.1), pruebas de aceptación y responsable.
- Un registro de decisiones (qué se decidió, cuándo y por qué) para que F1, F2 y F9 no se redecidan cada versión.

### 10.4 Calidad automática
Lo bueno (verificado en `.github/workflows/ci.yml`): `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace` en Linux y otras plataformas. El README es transparente («no release estable», 1313 PASS en el workspace, catálogo 176 PASS / 0 FAIL).
Lo que falta:
- Un trabajo de CI para los tests de conformidad de gramática (§9.2) y el corpus de rechazo (§9.7).
- Comprobar de verdad que `clippy -D warnings` pasa: al compilar `lumen-lexer` localmente aparecieron avisos (una función `error` sin uso y una dependencia `thiserror` sin usar). **[por verificar]** si el CI los trata de otra forma.
- Un trabajo que compruebe enlaces de documentación y la coherencia de versión (§10.2).

### 10.5 Robustez del front-end
Fuera de los módulos de tests, hay llamadas que pueden abortar el compilador ante una entrada inesperada: `unwrap`/`expect`/`panic!`/`unreachable!` — parser 10, IR 8, lexer 7, sema 3. No es una cifra alarmante, pero un compilador no debería abortar por entrada del usuario.
- Mejora: revisar cada una y convertirla en un diagnóstico con código de error, o documentar por qué es inalcanzable.
- Corrección tras revisar el CI (§10.14): ya existe fuzz acotado de front-end en CI (`verificar_fuzz_acotado.py --bloque frontend`). Lo que hay que comprobar es que su oráculo trate cualquier pánico del lexer/parser/sema como fallo, y que el corpus incluya la sintaxis nueva cuando exista.

### 10.6 `unsafe` en la VM
`lumen-vm` contiene 184 apariciones de `unsafe` (cuenta de texto, incluye comentarios); `lumen-aot` una. Es esperable en JIT y FFI, pero:
- Exigir un comentario `// SAFETY:` por bloque y una lista de invariantes por módulo.
- Ejecutar la suite de la VM con las herramientas de detección de comportamiento indefinido que el proyecto ya usa para el código C generado (ASan/UBSan); valorar Miri para las partes sin FFI.
- La función de ≈ 7 600 líneas de H4 es el mayor riesgo de mantenimiento de esa zona.

### 10.7 Biblioteca estándar (`stdlib/`)
13 392 líneas en `.nv`; 759 funciones. Lo positivo: nombres en `snake_case` consistentes (sin `camelCase`), módulos con nombre claro (`texto`, `fecha`, `archivos`, `http_minimo`…).
Fallos y mejoras:
- **Mezcla de idiomas en la misma API.** Conviven `get_text`/`set_level`/`close` con `obtener_texto`/`obtener_nivel`/`cerrar`, y pares como `profile`/`perfil`, `span`/`spans`. No hay una regla visible.
  - Mejora: regla de nomenclatura (p. ej. API pública en español con alias inglés generado, o al revés), un solo nombre canónico por función, y una lista de alias marcada como tal en la documentación.
- **Sin separación entre biblioteca y herramientas.** `stdlib/compiler/` (compilador autoalojado, benchmarks) vive junto a módulos de usuario como `csv` o `fecha`.
  - Mejora: separar `stdlib/` (contrato público) de `tools/` o `bootstrap/` (uso interno), y marcar qué módulos son estables.
- **Contrato de API.** Para cada módulo público: firma, errores posibles y ejemplo, y una prueba por función. Con la inferencia de D, las firmas públicas deben anotarse (§3.2, F10): la stdlib es el primer sitio donde aplicarlo.

### 10.8 Compilador autoalojado: un tercer parser que sincronizar
`stdlib/compiler/` contiene un compilador escrito en Lumen: `parser.nv` (2 273 líneas), `codegen.nv` (1 091), `compiler_v4.nv` (3 708), más `compiler.nv`, `compiler_v2.nv`, `compiler_v3.nv`, `lumen_compiler.nv`, `self_compile.nv` y `nvc.nv`.
- **Falla: la propuesta D no lo menciona.** El parser autoalojado reconoce `funcion`/`function` y la forma antigua; cualquier cambio de gramática debe replicarse allí o el autoalojamiento deja de reproducir al compilador de Rust. Hoy hay tres sitios con la gramática: el parser de Rust, `parser.nv` y `lumen-fmt`/`lumen-lsp`.
- **Falla: versiones superpuestas.** Hay 67 nombres de función repetidos entre archivos del compilador (por ejemplo `_cg_add_int`, `_cg_emit`, `_cg_patch`), señal de copias sucesivas (v2, v3, v4) que no se pueden importar juntas.
  - Mejora: decidir cuál es la versión viva, mover el resto a `legacy/` y dejar una sola. Reduce además ~1 000 firmas candidatas a migrar.
- **Falla: tipado laxo en el propio compilador.** Las firmas del autoalojado usan `numero` para casi todo (p. ej. `funcion numero _parse_expr(numero st)`). Confirma que `Numero` funciona como comodín dinámico (F3) y que reescribir el compilador con inferencia estricta será trabajo propio.
- **Mejora:** criterio de aceptación para toda reforma de sintaxis: «el compilador autoalojado compila su propio código con la gramática nueva» (prueba de punto fijo: compilador de Rust → compilador autoalojado → mismo resultado).

### 10.9 Diagnósticos de sema
Verificado en `lumen-sema/src/error.rs` y `sema.rs`:
- Cada error tiene `code`, `message`, `span` y `suggestion` (campo obligatorio): buen diseño. De ~153 puntos de error, ~126 mencionan `suggestion` (cuenta de texto; aproximada).
  - Mejora: que **ningún** error salga sin sugerencia concreta; un test que falle si una suggestion está vacía.
- **Tipos impresos con el formato de depuración de Rust.** Varios mensajes usan `{:?}` para mostrar tipos («No puedes asignar un valor de tipo '{:?}' a la variable '{}' de tipo '{:?}'»). Eso imprime nombres internos (`Lista(Entero)`) en vez de la sintaxis del lenguaje (`lista<entero>`). **[por verificar]** la salida exacta.
  - Mejora: una función única que escriba tipos en sintaxis de Lumen (y con inferencia, que marque cuáles se infirieron: «`entero` (inferido de la línea N)»).
- **Sin localización.** No encontré ningún mecanismo de idioma en `error.rs` de parser ni sema: los mensajes están en español aunque el lenguaje se anuncia como bilingüe de primera clase. Con `importar ingles;`, los errores seguirían en español. **[por verificar]**
  - Mejora: catálogo de mensajes por código y por idioma (también facilita `lumen explain`, §9.5).

---

### 10.10 Módulos e importaciones (`loader.rs`, 1 788 líneas)
Lo que hace hoy: `importar "archivo.nv";` o `importar nombre;` (opcional `como alias`), resolución por rutas de búsqueda y paquetes, y **aplanado del AST** con prefijos de nombre (`prefix_program`, `prefix_decl`, `prefix_stmt`, `prefix_expr`, `prefix_type`, `fix_transitive_*`).
Fallos y mejoras:
- **Cada nodo nuevo del AST debe tratarse en 4+ recorridos paralelos** (`prefix_expr`, `fix_transitive_expr`, `prefix_type_with_params`, etc.). Con D se añaden `Expr::Transfer`, `Type::Infer`/`Vacio` y tipo de retorno en lambdas: si un recorrido los ignora, los nombres dentro quedan sin prefijar y el fallo solo aparece en programas con varios módulos.
  - Mejora: un único *visitante* genérico del AST (un solo recorrido, con ganchos por nodo) y un test que construya cada variante de nodo y exija que todos los recorridos la procesen (el compilador de Rust avisa si un `match` es exhaustivo; hay que evitar los `_ =>` en esos recorridos).
- **Sin visibilidad general.** No encontré `pub`/privado ni lista de exportaciones para módulos de usuario. Corrección (§14): `loader.rs` sí trata como privados los símbolos de módulos nativos oficiales (`native_private`), así que «todo nombre es accesible» no es absoluto. Sin interfaz de módulo, no se puede evolucionar una biblioteca sin romper a sus usuarios, y la inferencia de D no tiene dónde anclar «firmas públicas».
  - Mejora: decidir un modelo mínimo (p. ej. `exportar` explícito, o privado por convención con prefijo) antes de la edición nueva.
- **Ciclos de importación silenciosos.** Un comentario en el código indica que, ante un ciclo, la importación se ignora («No-op para romper el ciclo»). Un ciclo accidental no avisa. **[por verificar]** con un caso mínimo.
  - Mejora: error o aviso con la cadena del ciclo.
- **`importar ingles;` es un «módulo» que cambia el idioma del archivo** (aparece en 112 archivos `.nv`). Mezcla dos conceptos: carga de código y modo de lenguaje.
  - Mejora: una directiva distinta y declarativa (p. ej. en el manifiesto o una línea `lenguaje ingles;`) que encaje con la `edicion` propuesta en §5.7: edición y idioma como propiedades del archivo/proyecto, no como importaciones.
- **Doble forma de ruta.** `importar "texto.nv";` (ruta) frente a `importar texto;` (nombre). Definir una forma canónica (ver §9.1).

### 10.11 Concurrencia
Estado: palabras `async`/`await`, `posponer`/`defer`, `atrapar`, `grupo_tareas`; biblioteca `hilos.nv` (67 líneas) y `concurrencia.nv` (247) con hilos, mutex, RWLock, canales, tareas, streams, actores, generadores y paralelismo (`docs/referencia/concurrencia.md`).
Fallos y mejoras:
- **Falta el modelo de memoria.** La referencia describe funciones, no garantías: no hay secciones sobre carreras de datos, visibilidad entre hilos ni qué se copia o comparte al lanzar un hilo. Con `prestado`/`dueno` sin invalidación estática (F1) y capturas de entorno compartidas por contrato, el usuario no puede saber qué es seguro.
  - Mejora: un capítulo «Modelo de concurrencia» con garantías, no-garantías y ejemplos de carrera conocidos.
- **`transferir` y los hilos.** El caso de uso natural de la transferencia es `canal_enviar(c, transferir(datos))` y pasar datos a un hilo. D no lo trata; conviene que la propuesta incluya ese escenario como prueba de aceptación, y decidir si enviar por canal *debe* exigir `transferir` para tipos compuestos.
- **API duplicada por idioma.** Cada función existe dos veces (`hilo_lanzar`/`thread_spawn`, `mutex_bloquear`/`mutex_lock`, `canal_nuevo`/`channel_new`…), con código repetido a mano.
  - Mejora: un mecanismo de alias (una definición, dos nombres) para que la superficie no se duplique y no divergan (refuerza §10.7).
- **Nomenclatura heterogénea de abstracciones.** Actores, generadores, streams y `grupo_tareas` conviven sin un documento que explique cuándo usar cada uno.
  - Mejora: guía de decisión («¿hilo, tarea, actor o generador?») con ejemplos de una página.

### 10.12 CLI (`lumen-cli`)
- **Un solo archivo de 3 041 líneas** (`main.rs`) concentra el análisis de argumentos y los subcomandos.
  - Mejora: un módulo por subcomando (`run`, `check`, `fmt`, `bundle`, `new`…) y un parser de argumentos declarativo; facilita tests por comando.
- **Códigos de salida poco expresivos.** Hay 91 llamadas a `process::exit`: 88 con código 1 y 2 con 0. Todos los fallos (uso incorrecto, error de compilación, error de ejecución) comparten el 1. Esto interactúa con el contrato de `principal` de D (F11): si el programa del usuario devuelve un entero como código, el CLI necesita un espacio de códigos propio que no se confunda con el de la herramienta. **[por verificar]** cómo se propaga hoy el valor de `principal`.
  - Mejora: tabla documentada (p. ej. 0 correcto; 64–69 errores de uso/entrada; 1 error de compilación; el código del programa del usuario sin transformar en `lumen run`) y tests de integración que la comprueben.
- **Ayuda bilingüe por temas** (`basics|basicos`, `functions|funciones`, `data|datos`…): buen detalle; mantenerlo con el catálogo de mensajes de §10.9 para que no se desincronice.

### 10.13 Bytecode, VM y representación de valores
Verificado en `docs/spec/`, `lumen-codegen/src/bytecode.rs` y `lumen-vm/src/value.rs`:
- **El formato tiene versión en el código y no en la especificación.** `CHUNK_VERSION = 7` y la marca `LUMN` existen, pero `bytecode-format.md` no menciona `CHUNK_VERSION` ni una política de compatibilidad (qué lee una versión 7 de un archivo versión 6, o 8). Con `lumen bundle` y distribución de binarios, esto importa.
  - Mejora: documentar el número de versión, el historial de cambios del formato y la regla de compatibilidad (rechazar, migrar o ignorar).
- **Puntero desactualizado.** La especificación dice que la lista completa de opcodes (0–64) está en `crates/lumen-vm/src/vm.rs`, pero el `enum Opcode` está en `lumen-codegen/src/bytecode.rs` (65 variantes, 0–64: el recuento coincide). Corregir la referencia.
- **Alta de un opcode en dos sitios.** `Opcode::from_u8` es un `match` manual aparte del `enum`. Añadir un opcode exige editar ambos y también el intérprete y el JIT (`op_from` en `jit.rs`); un olvido produce un fallo en ejecución, no en compilación.
  - Mejora: generar `from_u8` desde una sola definición (macro o tabla) y un test que recorra 0..=255 y compare con el `enum`.
- **Dos representaciones de valor.** `Value` (enum de Rust con `String` en structs/enums y entornos `HashMap<String, Arc<Mutex<Value>>>`) frente a `NanVal(u64)` (8 bytes). `NanVal` aparece solo 8 veces en el código frente a más de 1 300 usos de `Value::`, así que la representación dominante es la primera. Las versiones antiguas del README anunciaban valores compactos de 8 bytes.
  - Mejora: documentar qué camino usa cada motor (VM, JIT, AOT) y mantener los dos solo si hay una frontera clara y una prueba de paridad.
- **Campos por nombre en tiempo de ejecución.** Los structs guardan `Vec<(String, Value)>`: el acceso a campo se resuelve por texto. Esto no cambia la corrección, pero limita el rendimiento y la utilidad del sistema de tipos estático para optimizar.
  - Mejora: que sema entregue índices de campo resueltos al IR.
- **Consecuencia para D (F9).** Como los valores llevan su tipo en tiempo de ejecución, la VM y el JIT podrían ejecutar **un solo cuerpo** para todas las instanciaciones de una función sin anotar; la especialización por instanciación solo sería necesaria en los AOT tipados (C99/Cranelift/LLVM). Esto refuerza la propuesta de una primera entrega donde la inferencia sea únicamente de `sema`, y de documentar la restricción de AOT.

### 10.14 Pruebas, CI y rendimiento
- **Más completo de lo que supuse al principio** (corrijo §10.4): el CI ejecuta tests de red/TLS/HTTP/TCP, memoria (también con sanitizadores sobre C), auditoría de herramientas y paquetes, oráculos de fuzz, fuzz acotado de front-end y generados, y tests de concurrencia bajo sanitizadores, en Linux, Windows y macOS.
- **Lo que sigue faltando:** una suite de **conformidad de sintaxis** (§9.2): `tests/` tiene red, memoria, torture, empaquetado y herramientas, pero ninguna carpeta que contraste la gramática normativa con el parser. Esa es la red de seguridad que necesita D.
- **Pruebas en Python y en Rust.** La mayoría de la verificación está en scripts de Python que invocan el binario; el crate `tests/integration_test.rs` es uno solo. Es una elección válida, pero hay dos mundos (Rust y Python) sin un informe común: un lector no puede ver cuánto cubre cada uno.
  - Mejora: un informe único de resultados (por área: lexer, parser, sema, IR, VM, JIT, AOT, CLI, stdlib) generado por el CI y enlazado en el README.
- **Rendimiento.** `benchmarks/` tiene programas en Lumen, C, C++, Rust y Python y un `run_bench.py`, y una carpeta `probes-v3.99.0` de una versión anterior.
  - Mejora: ejecutar los benchmarks en CI con un umbral de regresión (p. ej. ±10 %), publicar la metodología (máquina, versión del compilador, número de repeticiones) y archivar o actualizar los *probes* antiguos.
  - Los cambios de D (inferencia, `transferir`) afectan al coste de compilación; añadir un benchmark de **tiempo de compilación** sobre `stdlib/` antes y después.

### 10.15 Gestor de paquetes (`lumen-pkg`, 1 653 líneas)
Verificado en `lib.rs` y `operations.rs`:
- **Fuentes de instalación:** carpeta local, archivo `.lmp`/`.tgz`/`.tar.gz`, paquetes «curados» de la stdlib y repositorios Git (`git+url`, `https://`, `ssh://`, `git@`, o `usuario/repo` como atajo de GitHub). No hay un registro central.
- **Lo bueno:** instala en un directorio temporal y publica solo al final; calcula SHA-256 del contenido; registra la revisión exacta del repositorio Git (`git+url#revision`, validada como hexadecimal de 40 o 64 caracteres); `lumen.lock` guarda un `checksum`; el clonado tiene límite de 120 s.
Fallos y mejoras:
- **Versiones ficticias.** Local, archivo y Git se instalan como `0.1.0-local`, `0.0.0-archive` y `0.0.0-git`, de modo que `semver_matches` solo tiene sentido con los paquetes curados. Dos instalaciones Git distintas del mismo repositorio compiten por una versión sin significado.
  - Mejora: leer la versión del manifiesto del paquete (`lumen.toml`) siempre que exista, y reservar los sufijos ficticios para los casos sin manifiesto.
- **Los paquetes curados se localizan por rutas relativas** (`stdlib`, `../stdlib`, `../../stdlib`) respecto al directorio actual. Si Lumen se instala como binario sin ese árbol al lado, la instalación falla. **[por verificar]** cómo se localiza la stdlib en una instalación real.
  - Mejora: ubicar la stdlib respecto al ejecutable o a una variable de entorno documentada.
- **El algoritmo del `checksum` no está etiquetado en el lock** (los tests escriben `"fnv"` como valor de ejemplo, el código calcula SHA-256). Etiquetar como `sha256:<hex>` y verificarlo en cada reinstalación y en `lumen check` de dependencias.
- **Seguridad de la cadena de suministro.** No encontré firmas ni procedencia verificada para paquetes Git. **[por verificar]** que el clonado no ejecute ganchos ni descargue submódulos sin permiso.
  - Mejora: política documentada (qué se ejecuta al instalar: nada), opción para fijar la revisión en el manifiesto, y aviso si el árbol cambia respecto al lock.
- **Dependencias transitivas.** No vi resolución de dependencias entre paquetes (cada instalación es independiente). **[por verificar]**
- **Interacción con la edición de D.** Un paquete escrito con la gramática antigua debe poder usarse desde un proyecto con la gramática nueva. Como los módulos se aplanan en un solo AST (§10.10), la solución limpia es que la edición sea **propiedad de cada paquete** (campo en su manifiesto): cada archivo se analiza con la gramática de su paquete y después se aplana. Esto no está en D ni en §5.7: añadirlo.

### 10.16 Herramientas del editor (`lumen-lsp`, 1 068 líneas)
- **Capacidades presentes:** diagnósticos, completado, definición, hover, ayuda de firma, `inlayHint`, acciones de código y tokens semánticos.
- **Ausentes (según búsqueda de texto):** referencias, renombrado, símbolos del documento y formato desde el editor.
- **Sincronización completa del documento** (`"full": true`): cada cambio reenvía y reanaliza todo el archivo. Con inferencia por uso, un cambio en una llamada puede cambiar tipos en otra función, y el análisis se vuelve más caro.
  - Mejora: análisis incremental por función con la caché `(función, tipos)` de §5.3 y caducidad por dependencias.
- **Oportunidad para D:** `inlayHint` ya existe y es el sitio natural para mostrar tipos inferidos de parámetros y resultados («`a: entero`» en gris). Hace que omitir anotaciones no oculte información. Documentarlo como parte de D2.
- **Acción de código para migrar:** el LSP ya tiene `codeAction`; usarla para ofrecer «convertir a la sintaxis nueva» por archivo, además del `lumen fmt --migrar` de §5.5.

### 10.17 Los cinco motores de ejecución
El README declara como objetivos oficiales **VM, JIT, C, Cranelift y LLVM**. En el código:
- `lumen-vm/src/vm.rs` (10 009 líneas) y `jit.rs` (5 090): intérprete y JIT con salida al intérprete cuando un caso no está soportado («bail-out»).
- `lumen-aot/src/lib.rs`: **un solo archivo de 15 438 líneas** con tres generadores: `compile_to_object` (Cranelift), `compile_to_llvm_ir` (LLVM IR como texto) y `compile_to_c` (C).
Fallos y mejoras:
- **Cualquier cambio semántico se implementa cinco veces.** D2 (instanciación o resultado inferido) y D3 (consumo) pueden requerir cambios en el IR y en cada generador. Sin una regla de paridad, un motor se queda atrás sin que nadie lo note.
  - Mejora: declarar la VM como **semántica de referencia**, y exigir una prueba *diferencial* en CI: el mismo programa, la misma salida y el mismo código de salida en los cinco motores. **Corrección (§14):** sí existe un runner diferencial, `scripts/fuzz_diferencial.py` (lo comprobé después en el árbol de scripts); yo no lo había encontrado. Lo pendiente es ampliarlo y consolidarlo para D, no crearlo.
  - Para D: añadir al criterio de aceptación de cada propuesta «paridad en los cinco motores o restricción documentada» (por ejemplo, funciones sin anotar solo en VM/JIT en la primera entrega, §10.13).
- **Archivo monolítico de 15 438 líneas** mezcla tres backends y utilidades comunes. Con el JIT ya de 5 090 y la VM de 10 009, cada cambio exige leer miles de líneas.
  - Mejora: un módulo por backend (`cranelift/`, `llvm/`, `c/`) con una interfaz común del IR y utilidades compartidas aparte; el compilador del IR a cada backend con tests propios.
- **Metadatos inconsistentes.** El `Cargo.toml` de `lumen-aot` solo depende de Cranelift y sus palabras clave anuncian LLVM; el generador LLVM produce texto (IR) que se compila fuera del crate. Documentar qué requiere cada backend (herramientas externas, versiones) y qué ocurre si faltan.
- **Cranelift fijado en 0.132** en varios crates. Definir una política de actualización (cuándo y cómo se sube) porque Cranelift cambia con frecuencia.

### 10.18 API de embebido, documentación generada y benchmarks
- **`lumen-api` (192 líneas)** expone una sola estructura pública (`LumenEngine`). Es la puerta para usar Lumen desde Rust, y no tiene garantías de estabilidad documentadas.
  - Mejora: declarar qué parte de la API es estable, versionarla, y probarla con un ejemplo de embebido en CI.
- **`lumen-doc` (162 líneas) genera HTML recorriendo el texto línea a línea** en busca de `///`, no a partir del AST. Con la sintaxis nueva (firmas con tipos opcionales y resultados inferidos), un recorrido textual no puede mostrar la firma completa.
  - Mejora: construirlo sobre el parser y sema, mostrando tipos anotados e inferidos; generar también Markdown y un índice de módulos.
- **`lumen-bench`** tiene un único archivo `benches/benchmarks.rs`. Coherente con §10.14: añadir tiempo de compilación y un historial de resultados.

## 11. Plan priorizado (hoja de ruta de la auditoría)

Este plan ordena los hallazgos de las secciones 3 a 10. No es una estimación de esfuerzo: es un orden de dependencias y riesgos. Quien implemente decide plazos.

### 11.1 Recomendación estructural: dividir D en tres propuestas
D mezcla tres cambios de naturaleza distinta, con riesgos muy diferentes. Mantenerlos juntos obliga a aprobar o rechazar todo a la vez.

| Propuesta | Contenido | Riesgo | Depende de |
|---|---|---|---|
| **D1: sintaxis uniforme** | `funcion f(a: T): R`, `sea x: T = v`, tipos de parámetro y resultado opcionales **sin** inferencia nueva (omitidos = `Infer`, resueltos como hoy), edición en el manifiesto | Medio (migración) | Fase 1 |
| **D2: inferencia** | Resultado inferido, `principal` sin retorno, parámetros inferidos por uso | Alto (sema, backends) | D1 |
| **D3: `transferir`** | Operación reservada, análisis de consumo, uso en canales e hilos | Medio-alto (semántica de propiedad) | Decisión F1; D1 |

Razón: D1 se puede probar y migrar con coste acotado; D2 es la parte difícil y no debería bloquear a D1; D3 depende de una decisión de diseño (F1) que no es técnica.

### 11.2 Fases

**Fase 0: decisiones (sin código).** Cerrar F1 (`transferir` vs `dueno`), F2 (pipes), F9 (backend), F10 y modelo de módulos (§10.10), precedencia (H1/§9.4), mecanismo de edición e idioma (§5.7, §10.10). Salida: cada decisión escrita en `docs/propuestas/` con alternativas descartadas.

**Fase 1: red de seguridad (antes de tocar la sintaxis).**
1. Una gramática normativa única y suite de conformidad con corpus de aceptación y de rechazo (§9.2, §10.14).
2. Un visitante genérico del AST para los recorridos de `loader.rs` (§10.10); sin esto, cada nodo nuevo es un riesgo oculto.
3. Trocear las funciones gigantes que se van a tocar: `can_assign` y la unificación de tipos (§9.6, H4).
4. Prueba de punto fijo del compilador autoalojado y decisión de qué versión es la viva (§10.8).
5. Informe único de pruebas por área (§10.14).
Salida: la suite actual sigue verde y existe una prueba que falla si parser, gramática y `parser.nv` divergen.

**Fase 2: D1, superficie sintáctica.**
`Type::Infer`/`Vacio`, firma nueva con la regla §4.1, `sea x: T`, retorno en lambdas, edición en el manifiesto, `lumen fmt --migrar`, y réplica en `parser.nv`, `fmt` y `lsp`. Migrar `stdlib` y `examples` (~1 000 firmas, §10.1); `legacy` y `docs/desarrollo` quedan congelados.
Salida: `stdlib` y `examples` compilan con la edición nueva y los resultados de la suite no cambian.

**Fase 3: D2, inferencia.**
Orden interno: resultado inferido y `principal` → parámetros inferidos por uso → diagnósticos con tipos escritos en sintaxis de Lumen y catálogo de mensajes (§10.9). Primera entrega solo en `sema` (VM/JIT un cuerpo; AOT con restricción documentada, §10.13).
Salida: los ejemplos de aceptación y de rechazo de D (`sumar`, `primero(42)`, `precio`) pasan con el error exacto esperado.

**Fase 4: D3, `transferir`.**
Análisis de consumo en un módulo propio, escenarios de canales e hilos como pruebas de aceptación, y capítulo de modelo de concurrencia (§10.11).
Salida: rama, bucle, reasignación y canal del documento, con sus rechazos.

**Fase 5: backends y estabilización.**
Especialización por instanciación en los AOT si se decide (F9); política de compatibilidad del bytecode (§10.13); códigos de salida del CLI (§10.12); benchmark de tiempo de compilación y umbral de regresión (§10.14); pruebas con lectores reales (§9.8) y reevaluación de la tabla 91/100.

### 11.3 Victorias rápidas (bajo coste, sin dependencias)
Se pueden hacer ya, en cualquier orden:
- Corregir el puntero de `bytecode-format.md` a `lumen-codegen` y documentar `CHUNK_VERSION` (§10.13).
- Documentar en `error-codes.md` los 14 códigos del parser que faltan (H2).
- Marcar el estado (normativo, guía, histórico) en las cuatro referencias del lenguaje y la versión citada (§10.2).
- Inventariar consumidores de las versiones autoalojadas; **no archivar nada** sin confirmar usos (§12.3).
- Fijar la regla de nomenclatura de la stdlib y listar los alias (§10.7).
- Decidir y documentar el sombreado en ámbitos anidados (§9.4).
- Crear `docs/propuestas/` y registrar D allí como «en revisión» (§10.3).

### 11.4 Riesgos principales

| Riesgo | Efecto | Mitigación |
|---|---|---|
| Un recorrido del AST ignora un nodo nuevo | Fallos solo con varios módulos | Visitante único + test por variante (Fase 1) |
| Parser de Rust, `parser.nv` y `fmt` divergen | Autoalojamiento roto | Prueba de punto fijo y conformidad compartida |
| Inferencia sin límites claros | Errores incomprensibles o semántica ambigua | Anotación obligatoria en firmas exportadas al inicio; mensajes con «dónde anotar» |
| Cambiar precedencia sin aviso | Programas existentes cambian de significado | Solo en la edición nueva, con lint en la antigua (§9.4) |
| `transferir` ambiguo con `dueno` | Dos vocabularios de propiedad | Decidir F1 antes de D3 |
| Migración manual de la stdlib | Errores sutiles | `fmt --migrar` + suite completa + comparación de salidas |
| Funciones gigantes en la VM | Regresiones al cambiar el IR | Trocear antes de tocar el backend (§9.6) |
| Cinco motores sin paridad garantizada | Un motor se desvía en silencio | Prueba diferencial en CI y VM como semántica de referencia (§10.17) |

### 11.5 Qué no hacer todavía
- No cambiar la precedencia, la edición, la inferencia y `transferir` en la misma versión: si algo falla no se sabrá cuál fue la causa.
- No retirar la sintaxis antigua hasta que `stdlib` y `examples` estén migrados y exista un período de avisos definido.
- No prometer en el README garantías de propiedad que el análisis aún no implemente (el CHANGELOG 3.102.1 ya corrige este tipo de promesas históricas; mantener esa línea).

---

## 12. Decisiones abiertas y decisiones tomadas

> Estado corregido: las 27 entradas de §12.2 son **recomendaciones del revisor**, no una autorización global del usuario. La fase 1 de seguridad sí fue seleccionada; C0 y los cambios de lenguaje no se han implementado. Ediciones, retirada de pipes y nueva precedencia no se activan por aparecer aquí. Ver §16.

1. ¿`transferir` convive con `dueno` o lo reemplaza? (F1)
2. ¿Pipes `|x|`: retirar, o mantener como azúcar con tipo inferido? (F2)
3. ¿Backend: un cuerpo dinámico o especialización por instanciación? (F9)
4. ¿Funciones exportadas: anotación obligatoria en esta fase? (F10)
5. ¿`edicion` en el manifiesto como mecanismo de transición? (§5.7)
6. ¿Se corrige la precedencia (H1) dentro de la edición nueva? (§9.4)
7. ¿Se reservan palabras solo del idioma activo? (§9.3)
8. Reevaluar la tabla 91/100 con S=4 y con datos de lectores reales. (§3.3, §9.8)
9. ¿Una única referencia normativa del lenguaje y un cauce `docs/propuestas/`? (§10.2, §10.3)
10. ¿Qué zonas quedan congeladas bajo la edición antigua (`legacy`, `docs/desarrollo`) y cuáles se migran (`stdlib`, `examples`)? (§10.1)
11. ¿Cuál es la versión viva del compilador autoalojado y qué se archiva? ¿La prueba de punto fijo es requisito de toda reforma? (§10.8)
12. ¿Regla de nomenclatura de la stdlib (idioma canónico y alias)? (§10.7)
13. ¿Catálogo de mensajes por idioma y por código? (§10.9)
14. ¿Modelo de módulos con interfaz exportada y visibilidad? ¿Visitante único del AST? (§10.10)
15. ¿`importar ingles;` pasa a una directiva de idioma/edición del proyecto? (§10.10)
16. ¿Capítulo de modelo de concurrencia y regla de uso de `transferir` en canales e hilos? (§10.11)
17. ¿Tabla de códigos de salida del CLI separada de los códigos del programa del usuario? (§10.12)
18. ¿Política de compatibilidad del formato de bytecode (versión 7) y `from_u8` generado desde una sola definición? (§10.13)
19. ¿Primera entrega de la inferencia solo en sema, con restricción documentada para AOT? (§10.13, F9)
20. ¿Informe único de pruebas, suite de conformidad de sintaxis y umbral de rendimiento en CI? (§10.14)
21. ¿Se divide D en D1 (sintaxis), D2 (inferencia) y D3 (`transferir`) con aprobación independiente? (§11.1)
22. ¿La edición es propiedad de cada paquete (campo del manifiesto) y se analiza por archivo antes de aplanar? (§10.15)
23. ¿Política de seguridad del gestor de paquetes y versionado real para fuentes Git y locales? (§10.15)
24. ¿Qué capacidades del LSP son obligatorias antes de D2 (renombrado, referencias, análisis incremental)? (§10.16)
25. ¿La VM es la semántica de referencia y se exige paridad en los cinco motores (o restricción documentada)? (§10.17)
26. ¿Se divide `lumen-aot/src/lib.rs` por backend? (§10.17)
27. ¿Qué parte de `lumen-api` es estable y cómo se versiona? ¿`lumen-doc` pasa a usar el AST? (§10.18)

### 12.1 Orden recomendado para cerrar las decisiones

Las decisiones no son independientes. Este orden minimiza el trabajo perdido: lo que desbloquea más cosas va primero. Las recomendaciones son mi juicio de diseño, no una verdad técnica; cada una puede discutirse.

**Dependencias clave:** 21 → todo; 5 → 22 → 15; 14 → 4; 25 → 19 → 3; 1 → 16.

| Nivel | Decisión (nº) | Recomendación | Por qué primero |
|---|---|---|---|
| **A. Antes de empezar** | 21 Dividir D en D1/D2/D3 | **Sí**, con aprobación independiente | Es la decisión que ordena todo lo demás |
| A | 5, 22, 15 Edición | `edicion` en `lumen.toml` **por paquete**; idioma como propiedad separada (no `importar ingles;`) | Condiciona parser, loader, paquetes y migración |
| A | 6 Precedencia | Corregir **solo en la edición nueva**, con lint en la antigua | Si se pospone, se cambia el significado de programas más tarde |
| A | 2 Pipes `\|x\|` | Retirar con diagnóstico de migración (1 solo uso en `.nv`) | Elimina un segundo estilo de lambda y el uso de `Numero` implícito |
| A | 9 Referencia normativa y `docs/propuestas/` | **Sí**; una sola fuente de verdad | Sin ella, la Fase 1 no tiene dónde apoyarse |
| A | 20 Suite de conformidad | **Sí**, como puerta de entrada de la Fase 1 | Es la red de seguridad de cualquier cambio |
| A | 14 (visitante único) y 11 (versión viva del autoalojado) | **Sí** a ambos | Evitan fallos silenciosos y copias desincronizadas |
| A | 10 Zonas congeladas | Congelar `legacy` y `docs/desarrollo`; migrar `stdlib` y `examples` | Acota el coste de migración (§10.1) |
| **B. Antes de D2** | 25 Paridad entre motores | VM como semántica de referencia; prueba diferencial en CI | Condiciona 19 y 3 |
| B | 19 y 3 Dónde se instancia | Primera entrega **solo en sema**; VM/JIT un cuerpo; AOT con restricción documentada (**revisada en §12.2**: genéricos implícitos) | Reduce el alcance de D2 |
| B | 4 y 14 Visibilidad de módulos | Anotación obligatoria en funciones exportadas hasta que exista interfaz exportada | Evita inferir a través de límites que no existen |
| B | 13 Catálogo de mensajes | **Sí**, con códigos únicos por causa | La inferencia depende de mensajes buenos |
| B | 24 Capacidades del LSP | Mínimo: `inlayHint` de tipos inferidos y análisis incremental | Sin esto, omitir tipos oculta información |
| B | 26 y 18 AOT por backend; compatibilidad del bytecode | Dividir `lumen-aot` y documentar `CHUNK_VERSION` | Reducen el riesgo de tocar los motores |
| **C. Antes de D3** | 1 `transferir` vs `dueno` | `transferir` independiente (opción b de F1); documentar `dueno` como anotación sin invalidación y plan de revisión | Bloquea el diseño de D3 |
| C | 16 Modelo de concurrencia | **Sí**: capítulo con garantías y escenarios de canal e hilo | `transferir` solo se justifica con este caso |
| C | 7 Palabras reservadas por idioma | Reservar solo las del idioma activo | Debe estar resuelto antes de reservar `transferir` |
| **D. Continuas** | 8, 12, 17, 23, 27 | Reevaluar la tabla con lectores; regla de nomenclatura; códigos de salida del CLI; política del gestor; estabilidad de la API | No bloquean; avanzan en paralelo |

**Las cinco primeras decisiones que recomiendo cerrar:** 21, edición (5+22+15), 6, 2 y 9. Con ellas se puede abrir la Fase 1 sin riesgo de rehacer trabajo.

---

### 12.2 Registro histórico de recomendaciones de diseño

El texto recibido presentaba estas recomendaciones como decisiones delegadas. Se conserva su razonamiento para revisión, **sin atribuir al usuario una aprobación indiscriminada**. Deben contrastarse con sus instrucciones previas y con la evidencia. Las implementaciones efectivas se enumeran por separado en §16.

**Principios que guían todas las decisiones**
1. **Una forma canónica por idea**; lo demás se acepta con aviso durante la transición y desaparece.
2. **Nada se cambia en silencio**: todo cambio que altere el significado de un programa existente entra solo en la edición nueva, con aviso en la antigua.
3. **Las promesas del lenguaje no superan lo que el compilador comprueba**; la documentación no anuncia garantías sin análisis que las respalde.
4. **Primero la red de seguridad, después la reforma** (conformidad, visitante del AST, paridad entre motores).
5. **Un cambio grande por versión**: nunca edición, inferencia y `transferir` a la vez.
6. **Una decisión basada solo en lectura o búsqueda de texto es provisional** hasta que un experimento ejecutado la confirme (lección de la decisión 3, §12.3).

> Nota: las decisiones 1, 2, 3 y 19, 10, 11, 14, 16, 18 y 25 quedan **revisadas** en §12.3 tras el contraste con ejecución. Donde difieran, prevalece §12.3.

#### Nivel A: antes de empezar

**21. Dividir D.** *Decisión:* sí, en tres propuestas con aprobación independiente: D1 (sintaxis uniforme y tipos opcionales sin inferencia nueva), D2 (inferencia), D3 (`transferir`). Orden de dependencia propuesto para sintaxis/inferencia: D1 → D2; D3 se mantiene independiente y no queda aprobado ni bloqueado artificialmente por esa secuencia. *Razón:* aísla el riesgo; D1 se puede migrar y probar sin esperar a lo difícil. *Descartado:* aprobar D completa de una vez. *Revisar si:* D1 resulta inseparable de la inferencia en la práctica.

**5, 22 y 15. Edición e idioma.** *Decisión:* ediciones numeradas; la actual es la **edición 1** (implícita cuando no hay campo) y la nueva es la **edición 2**. Se declara con `edicion = "2"` en el `lumen.toml` **de cada paquete**; cada archivo se analiza con la gramática de su paquete y después se aplana, de modo que paquetes de ediciones distintas pueden depender entre sí. Un archivo no mezcla gramáticas. El idioma pasa a ser propiedad del manifiesto (`idioma = "es" | "en"`); en la edición 1 `importar ingles;` sigue funcionando, y en la edición 2 se rechaza con una sugerencia de migración. Los archivos sueltos sin manifiesto usan edición 1 y español, salvo una bandera explícita de línea de comandos. *Razón:* es lo único que permite migrar `stdlib` sin romper a nadie y resuelve la interacción con paquetes (§10.15). *Descartado:* años como nombre (atan el diseño a un calendario); detectar el estilo del archivo por adivinación; cambiar el modo con una importación. *Revisar si:* la carga por archivo con gramáticas distintas complica de forma inaceptable el aplanado (§10.10).

**6. Precedencia.** *Decisión:* corregirla **solo en la edición 2**, con esta tabla, de mayor a menor: unarios › `* / %` › `+ - ++` › `<< >>` › `&` › `^` › `|` › comparación (`< <= > >=`) › igualdad (`== !=`) › `&&` › `||` › rangos (`.. ..=`) › `?:` › `|>`. Las comparaciones encadenadas (`a < b < c`) son error. En la edición 1 no cambia nada, pero un aviso `L001` marca las expresiones cuyo resultado cambiaría. *Razón:* coincide con la expectativa de quien viene de C, Rust o Python; hoy `1 + 2 << 3` da 17 (H1). *Descartado:* dejar la precedencia actual; cambiarla también en la edición 1. *Revisar si:* el lint `L001` encuentra usos reales en `stdlib` que hagan la migración arriesgada.

**2. Pipes `|x|`.** *Decisión:* retirarlos en la edición 2 con error y sugerencia («usa `funcion(x) { retornar ...; }`»); en la edición 1 quedan con aviso de obsolescencia. El operador `|>` (pipeline) no se toca. *Razón:* un solo uso en código vivo, crean parámetros `Numero`, y `|` pasa de tres significados a dos. *Descartado:* mantenerlos como azúcar. *Revisar si:* las pruebas con lectores (§9.8) muestran que las lambdas largas son un obstáculo; entonces se abre una propuesta aparte de lambda corta, no se resucitan los pipes.

**9. Referencia normativa y propuestas.** *Decisión:* sí. `docs/spec/grammar.ebnf` y un documento semántico `docs/spec/lenguaje.md` son la fuente de verdad; las guías pasan a ser derivadas y marcadas como tales. Nace `docs/propuestas/` con estados (borrador, en revisión, aprobada, implementada, retirada) y esta auditoría se registra allí. *Revisar si:* mantener dos documentos normativos resulta pesado; entonces se fusionan.

**20. Conformidad de sintaxis, informe de pruebas y rendimiento.** *Decisión:* sí. `tests/gramatica/` con corpus de aceptación y de rechazo (con el código de error esperado), un trabajo de CI para ello, un informe único de resultados por área y un umbral de regresión de ±10 % en rendimiento y tiempo de compilación. *Razón:* es la red de seguridad de todo lo demás.

**14. Visitante del AST y módulos.** *Decisión:* sí a un único visitante genérico para los recorridos de `loader.rs`, con un test que exija que cada variante de nodo se procese. El modelo de visibilidad (`pub`/interfaz exportada) **no entra en D**: se abre una propuesta independiente (M1). *Razón:* es un tema grande con su propio diseño; mezclarlo con D1 lo bloquea.

**11. Compilador autoalojado.** *Decisión:* la versión viva es la que usa `self_compile.nv` (a confirmar); el resto se archiva en `legacy/`. La prueba de punto fijo (compilador de Rust → autoalojado → mismo resultado) pasa a ser requisito de aceptación de D1 en adelante. *Revisar si:* se confirma que otra versión es la que realmente se usa.

**10. Zonas migradas y congeladas.** *Decisión:* se migran `stdlib`, `examples`, `benchmarks` y `tests` (~1 042 firmas); se congelan `legacy` y `docs/desarrollo` en edición 1; `fuzz` conserva su corpus en edición 1 como regresión y suma uno nuevo en edición 2.

#### Nivel B: antes de D2

**25. Paridad entre motores.** *Decisión:* la VM es la semántica de referencia; el CI ejecuta el mismo programa en los cinco motores y exige la misma salida y el mismo código de salida; toda propuesta debe declarar paridad o una restricción documentada.

**3 y 19. Cómo se implementa la inferencia de parámetros.** *Decisión (revisa mi recomendación anterior de «solo sema, un cuerpo en VM/JIT y restricción en AOT»):* D2 se implementa como **genéricos implícitos**: `funcion sumar(a, b)` equivale a `funcion sumar<A, B>(a: A, b: B)` con restricciones deducidas del cuerpo, reutilizando el mecanismo de genéricos que ya existe. *Razón:* en `lumen-ir` y `lumen-codegen` no encontré rastro de monomorfización ni de parámetros de tipo (§10.13, búsqueda de texto), lo que indica que los genéricos actuales se comprueban en `sema` y no se especializan por instancia. Si es así, las funciones sin anotar heredan el comportamiento de los genéricos en los cinco motores y la paridad sale por construcción, sin tocar los backends. *Descartado:* especialización por instanciación en los AOT (mucho más trabajo en cinco motores) y restricciones por motor (divergencia). *Condición previa, tarea de la Fase 1:* un experimento de una función genérica ejecutada en los cinco motores que confirme que los genéricos de hoy funcionan igual en todos. *Revisar si:* algún motor AOT tipado no soporta genéricos sin especialización; entonces D2 pasa a especialización por instancia en sema, que también deja los backends sin cambios.

**4. Funciones exportadas.** *Decisión:* dentro de un mismo paquete la inferencia es libre; **toda función invocada desde otro paquete debe tener firma completa anotada** (parámetros y resultado) mientras no exista interfaz de módulo (M1). *Razón:* es el único límite real que existe hoy y estabiliza los contratos públicos.

**13. Catálogo de mensajes.** *Decisión:* sí; un código único por causa, catálogo por idioma (español e inglés), tipos mostrados en sintaxis de Lumen (no `{:?}`), y un test que falle si un error sale sin sugerencia concreta.

**24. LSP.** *Decisión:* antes de D2 son obligatorios los `inlayHint` de tipos inferidos y el análisis incremental por función; referencias y renombrado son deseables, no bloqueantes.

**26 y 18. Motores y bytecode.** *Decisión:* dividir `lumen-aot/src/lib.rs` por backend **antes** de cambiar cualquier cosa del IR; documentar `CHUNK_VERSION` 7, el historial del formato y la regla de compatibilidad (rechazar versiones mayores desconocidas); generar `from_u8` desde una sola definición.

#### Nivel C: antes de D3

**1. `transferir` y `dueno`.** *Decisión:* `transferir` es independiente (opción b de F1): válido sobre variables locales de cualquier tipo, con el contrato de D. `dueno`/`prestado` se documentan como anotaciones sin invalidación y **no se reinterpretan**; la documentación no anuncia garantías de propiedad que el análisis no implemente. *Razón:* `dueno` casi no se usa en código vivo (4 archivos), así que el vocabulario puede convivir sin migración. *Descartado:* reutilizar `dueno` con semántica de invalidación (cambia el significado de código existente); retirar `transferir`. *Revisar si:* las pruebas con lectores muestran confusión entre ambos conceptos.

**16. Concurrencia.** *Decisión:* escribir el capítulo «Modelo de concurrencia» (garantías, no-garantías y carreras conocidas) **antes** de D3. Enviar un valor por canal o a un hilo no exige `transferir` en la primera entrega de D3, pero un lint avisa si la variable se usa después de enviarla. *Revisar si:* el lint detecta muchos casos reales; entonces se vuelve obligatorio en una edición posterior.

**7. Palabras reservadas.** *Decisión:* se reservan solo las del idioma activo; `transferir`/`transfer` quedan reservadas **únicamente en la edición 2**, y las palabras nuevas se prefieren contextuales cuando la gramática lo permite.

#### Nivel D: continuas

**8. Tabla 91/100.** Marcarla como provisional con S=4; reevaluarla con lectores reales **después de D1**, no antes.

**12. Nomenclatura de la stdlib.** Español como nombre canónico de la API pública; el inglés es un alias generado a partir de **una sola definición** (mecanismo de alias, ver §10.11); sin mezclar idiomas en una misma función.

**17. Códigos de salida del CLI.** Para `lumen run` se propaga el código del programa del usuario; los errores de la herramienta usan códigos distintos y documentados (uso incorrecto, error de entrada, error interno). Se adopta en la **próxima versión mayor** con nota en el CHANGELOG, para no romper scripts hoy.

**23. Gestor de paquetes.** Instalar un paquete nunca ejecuta su código; el lock fija la revisión y guarda el checksum etiquetado como `sha256:<hex>`; las versiones salen del manifiesto del paquete; los sufijos ficticios solo se usan sin manifiesto.

**27. API de embebido y documentación.** `lumen-api` se declara experimental hasta que D1 esté estable, y entonces se fija un subconjunto estable y versionado; `lumen-doc` pasa a usar el AST en D2.

#### Siguiente paso (sin código mío)
La **Fase 1** del plan (§11.2) puede empezar ya con estas decisiones: gramática normativa única, suite de conformidad, visitante del AST, partir `can_assign`, la versión viva del autoalojado y el experimento de genéricos en los cinco motores. Quien implemente me devuelve los resultados para registrarlos y revisar el plan.

---

### 12.3 Revisiones tras el contraste con ejecución

Un informe recibido (verificación con programas reales en los cinco modos) contradice o matiza algunas de mis decisiones. No he reproducido sus ejecuciones; las tomo como evidencia aportada por el responsable, y las comprobaciones que pude hacer leyendo el código coinciden con él (§14.1). Estas son las decisiones revisadas.

**3 y 19. Inferencia de parámetros: REVISADA.** *Antes:* «D2 son genéricos implícitos con el mecanismo actual; la paridad sale por construcción». *Ahora:* **D2 se diseña como un sistema de restricciones** (operadores, índices, campos, métodos y generalización con mutación); se puede investigar reutilizar la representación de `TypeVar` y la sustitución de argumentos, pero no se asume que la equivalencia «parámetro omitido = genérico actual» baste. *Razón:* el experimento ejecutado dio un resultado mixto: la identidad y el acceso a listas funcionan en los cinco modos (también con 256 llamadas en JIT caliente), pero `T + T` y `A + B` se rechazan en `check` con E035 aunque se invoquen con números. Además, «en sema» no equivale a «sin impacto en IR»: especializar puede cambiar destinos de llamada, identidades de función y cachés. *Mi error:* inferí la paridad de no encontrar la palabra «monomorph» en una búsqueda de texto. *Condición nueva:* antes de implementar D2, una tabla de casos **positivos y negativos** ejecutada en los cinco motores.

**C0 (nueva). Correcciones previas del compilador actual.** Los retornos no se comprueban: se acepta `funcion entero f() { retornar "texto"; }` (también genérico), y una función entera cuya ruta termina sin devolver valor imprime `void`. Son defectos actuales, no consecuencias de D, y D2 no debe heredarlos. *Decisión:* antes de D2, una propuesta pequeña **C0** que comprueba (a) compatibilidad de cada `retornar` con la firma y (b) completitud de rutas. *Transición:* en la edición 1 se emiten avisos (`L002` retorno incompatible, `L003` ruta sin retorno), tras medir cuántos casos reales hay en `stdlib` y `examples`; en la edición 2 son errores. Cada caso entra como regresión negativa. *Razón:* principio 2 (nada cambia en silencio) y que la suite actual puede pasar aceptando estos defectos. *Diagnóstico de la causa y requisitos de diseño:* §14.5.

**Punto de entrada (nueva).** Hoy `retornar 7` en `main` o `principal` termina con código 0 en los cinco modos, y código superior más `principal` no equivale a código superior más `main` (con `main` se imprime su marcador; con `principal` solo se ejecuta el código superior en los casos medidos; el enganche del IR comprueba literalmente `main`). *Decisión:* en la **edición 2**, `principal` es la forma canónica (`main` se acepta como alias con aviso), el entero devuelto se propaga como código de proceso, y el código ejecutable a nivel superior junto a `principal`/`main` es un error. La edición 1 no cambia. *Razón:* son dos trabajos distintos (propagación y unificación) y ambos cambian comportamiento existente. *Pruebas exigidas:* ejecución normal, error, CLI y binario nativo.

**1. `transferir` y `dueno`: AJUSTADA.** `dueno`/`owner` y `prestado` **sin** `mut` conservan su contrato por valor; **`prestado mut` sí tiene semántica de referencia** (sema la trata así) y no debe describirse como anotación inerte. Mi redacción anterior agrupaba `prestado` entero; queda corregida. `transferir` sigue siendo independiente y no cambia ninguno de ellos. El análisis de D3 necesita una retícula de disponibilidad con un estado «posiblemente consumida» y una unión definida, no solo dos estados; debe cubrir cortocircuitos, argumentos, ramas, patrones, bucles, `romper`, `continuar`, retornos y rutas de error, y el consumo ocurre al evaluar la operación.

**16. Concurrencia: AJUSTADA.** Retiro el aviso general por «usar una variable después de enviarla»: la semántica actual conserva copias, así que ese uso no es inválido y el aviso tendría falsos positivos. El capítulo «Modelo de concurrencia» sigue siendo previo a D3; `transferir` no se justifica solo por hilos (también expresa consumo local) ni implica seguridad entre hilos. Cualquier lint se define aparte, con objetivo y criterio.

**Nombre inglés de `transferir`.** El informe indica que la versión inglesa de D usa `move`; yo propuse `transfer`. *Decisión:* un único nombre canónico, **`transfer`** (gemelo literal de `transferir`), y no incorporar `move` para no recrear duplicidades ni confundir con el `move` de Rust. **Corrección:** mover un valor en Rust no demuestra exclusividad; puede mover un contenedor que conserve aliases compartidos. *Pendiente:* confirmar el texto exacto de la versión inglesa de D.

**11. Autoalojado: REVISADA.** Mi criterio («la versión viva es la que usa `self_compile.nv`») era insuficiente: `self_compile.nv` apunta a `compiler_v2.nv`, pero `scripts/verificar_fixpoint.sh` usa `compiler_v4.nv` (lo confirmé leyendo ambos). *Decisión:* `compiler_v4.nv` es la versión de referencia del punto fijo; **no se archiva nada** hasta que el responsable confirme qué versiones se usan. El punto fijo (1–2 horas según su propio script) no corre en cada commit: pasa a una ejecución nocturna o previa a publicar, y es requisito de aceptación de D1 en adelante.

**25. Paridad: AJUSTADA.** Existe `scripts/fuzz_diferencial.py` (compara stdout, stderr y código; dos semillas ejecutadas coinciden), y el CI tiene runners de oráculos por motor. *Decisión:* no crear paridad desde cero: **ampliar el runner con el corpus de D (positivos y negativos) y consolidar un informe**. Paridad no implica corrección: un defecto aceptado por los cinco motores sigue siendo un defecto.

**14. Módulos: AJUSTADA.** La propuesta M1 (visibilidad) parte de lo que ya existe: `loader.rs` trata como privados los símbolos de módulos nativos oficiales.

**18. Bytecode: AJUSTADA.** La política real es: el lector acepta exactamente las versiones 6 y 7 (`CHUNK_VERSION = 7`). La documentación describe esa política tal cual; «rechazar mayores» solo describe lo que ocurre con versiones desconocidas, no con las antiguas.

**2. Pipes: CONDICIONADA.** La decisión de retirarlos en la edición 2 se mantiene, pero el conteo de «un solo uso» sale de una expresión regular; el uso real localizado está en `benchmarks/lumen/closures.nv`, y la búsqueda amplia confunde `|` de bits, de patrones y de comentarios. *Condición:* confirmar con un recuento por AST antes de retirar nada.

**10 y 20. Migración y conformidad: AJUSTADAS.** La cifra de migración se sustituye por «≈ 1 000–1 100 firmas vivas; cifra exacta por AST» (§14.3). El criterio de CI de la conformidad debe describir su alcance real: una muestra finita de ejemplos no demuestra equivalencia total entre la gramática y el parser.

**Contrato de D1 (aclaración).** Mientras no exista D2, una omisión de tipo que no se pueda resolver produce un diagnóstico; nunca cae a `Numero` ni deja pasar valores sin comprobar. El migrador de D1 puede conservar las anotaciones originales al reordenarlas, y la edición por paquete y el idioma del manifiesto son diseño pendiente: no existen todavía esos campos.

---

## 13. Qué no he podido comprobar

- No he ejecutado programas `.nv` con el CLI; los hallazgos del parser y sema vienen de leer el código y de la suite de lexer/parser/sema (que pasa).
- Sobre colisiones de nombres: 0 archivos `.nv` usan `transferir` ni `transfer`; no he comprobado programas `.nv` embebidos en tests de Rust.
- Sobre F9 y F11: solo he leído la estructura de `lumen-aot` y `lumen-vm` (§10.13, §10.17), no el flujo que lleva el valor de `principal` hasta el código de salida.
- Sobre el recuento de `dueno`/`prestado` y de pipes: son búsquedas de texto sobre los archivos `.nv`; un patrón distinto podría encontrar más usos.
- Los tamaños de función de H4 son aproximados (cuento líneas entre declaraciones `fn`).
- No he comprobado cómo cambia el conjunto de palabras reservadas con `importar ingles;`; §9.3 es una propuesta, no una descripción del comportamiento actual.
- Sobre H2: cuento los códigos que aparecen literales en `parser.rs`; si algún código se construye de otra forma, el recuento sería mayor.
- Sobre §10.2: que las tres guías sean copias casi idénticas lo deduzco de sus tamaños y del número de ejemplos de firma; no las he comparado línea a línea.
- Sobre §10.5 y §10.6: son recuentos de texto, no un análisis de alcanzabilidad ni de seguridad de memoria.
- Sobre §10.7 y §10.8: los recuentos de nombres repetidos y de estilos salen de patrones de texto sobre las declaraciones `funcion`; no he ejecutado el compilador autoalojado ni comprobado qué versión se usa en `self_compile.nv`.
- Sobre §10.9: no he ejecutado el compilador para ver el texto real de los errores; la observación del formato `{:?}` y la ausencia de localización vienen de leer el código.
- Sobre §10.10: la descripción del aplanado y de los recorridos vienen de leer `loader.rs`; no he probado un ciclo de importación ni la ausencia de visibilidad ejecutando programas.
- Sobre §10.11: revisé los encabezados de la referencia de concurrencia y los nombres de la stdlib, no la semántica real de los hilos ni de los canales.
- Sobre §10.12: los 91 `process::exit` son un recuento de texto; no he comprobado qué rutas llevan realmente a cada uno.
- Sobre §10.13: que `bytecode-format.md` no documente `CHUNK_VERSION` lo deduzco de buscar el término; la palabra «versión» sí aparece una vez en cada especificación en otro contexto. La consecuencia para F9 (un cuerpo por función en VM/JIT) es una deducción del diseño de `Value`, no una prueba ejecutada.
- Sobre §10.14: leí el flujo de CI; no lo he ejecutado ni he medido los benchmarks.
- Sobre §10.15: leí `lib.rs` y `operations.rs`; no ejecuté instalaciones ni probé el clonado Git. La ausencia de resolución transitiva y de firmas la deduzco de no encontrarlas en el código.
- Sobre §10.16: la lista de capacidades del LSP sale de buscar nombres de métodos del protocolo en el código; puede haber capacidades implementadas con otro nombre.
- Sobre §10.17: los tamaños y las funciones de entrada de cada generador salen de leer `lumen-aot`; no he comparado la salida de los cinco motores ni compilado con LLVM. Que no exista una prueba diferencial lo deduzco de no encontrarla en el CI y en `tests/`.
- Sobre §10.18: leí la superficie de `lumen-api`, `lumen-doc` y `lumen-bench`; no ejecuté ninguno.
- Sobre las decisiones 3 y 19: la hipótesis de §12.2 salió de una búsqueda de texto y quedó revisada en §12.3 con el experimento ejecutado que aporta el informe de §14. Yo no he ejecutado ese experimento.
- Sobre §14: todas las ejecuciones citadas son del informe recibido; solo comprobé leyendo el código los puntos marcados en §14.1.
- Sobre la sección 11: el orden de fases y los riesgos son juicio de diseño basado en las dependencias que vi en el código; no incluye estimaciones de tiempo ni de coste.

---

## 14. Contraste con ejecución: correcciones y hallazgos confirmados

Fuente: informe «Resultados de contraste de la auditoría de Propuesta D», recibido del responsable. Según ese informe, se reconstruyó el CLI (Rust 1.100.0, Clang 19.1.7) y se ejecutaron sondeos propios en cinco modos (VM, VM/JIT, C, Cranelift, LLVM): 215 tests de lexer/parser/sema en verde, 20 sondeos de `check`, 70 ejecuciones coincidentes entre modos, 2 semillas del runner diferencial sin diferencias, 108 casos de fuzz de front-end sin fallo, y las fuentes del compilador sin cambios (VERSION 3.102.1). **No he reproducido esas ejecuciones.** Donde pude, comprobé leyendo el código (§14.1).

### 14.1 Correcciones a mis afirmaciones

| Mi afirmación | Corrección | Comprobado leyendo el código |
|---|---|---|
| «No encontré prueba diferencial entre motores» | Existe `scripts/fuzz_diferencial.py` (stdout, stderr y código); el CI tiene oráculos por motor | Sí: el script existe |
| «La versión viva del autoalojado es la de `self_compile.nv`» | `self_compile.nv` usa `compiler_v2.nv`; el script de punto fijo usa `compiler_v4.nv` | Sí: ambos |
| «Rechazar versiones mayores» como política de bytecode | El lector acepta exactamente las versiones 6 y 7 | Sí: `bytecode.rs`, línea 470 |
| «No hay visibilidad de módulos» | Hay símbolos privados de módulos nativos oficiales (`native_private`) | Sí: `loader.rs` |
| «`dueno`/`prestado` sin invalidación» (en bloque) | `prestado mut` sí tiene semántica de referencia; `prestado` sin `mut` y `dueno` son por valor | Sí: sema distingue `mutable: true` |
| «Los genéricos implícitos dan paridad por construcción» | No demostrado; el experimento es mixto (§12.3) | No aplicable (requiere ejecutar) |
| «Un solo uso de pipes» | El uso real está en `benchmarks/lumen/closures.nv`; el conteo amplio mezcla otros usos de `|` | Parcial |
| «~1 042 firmas a migrar» | 1 097 con otra expresión regular; ninguna es exacta | No aplicable |
| Aviso por «usar una variable tras enviarla» | Retirado: la semántica conserva copias | Es lógica de diseño |

### 14.2 Hallazgos confirmados por ejecución (según el informe)

- **H7. Los retornos no se comprueban.** `funcion entero incorrecto() { retornar "texto"; }` pasa `check` y los cinco modos imprimen `texto`. Lo mismo con un genérico `<T>` que devuelve un texto, y con una función entera cuya ruta no devuelve valor (imprime `void`). La comprobación de compatibilidad vive en `can_assign` (muy permisiva) y el recorrido del cuerpo no impone el contrato de la firma. Es un defecto actual, independiente de D: ver **C0** en §12.3.
- **H8. Aritmética genérica.** `funcion T sumar<T>(T a, T b) { retornar a + b; }` falla en `check` con E035 («Operador aritmético requiere números, no 'TypeVar("T")'…»), tampoco con `A + B`. No es un fallo de los backends, sino del chequeo de operaciones dependientes de tipo. Por eso D2 necesita restricciones de operadores.
- **H9. Código de salida.** `retornar 7` en `main` o `principal` termina con código de proceso 0 en los cinco modos. La propagación del entero es una capacidad pendiente, no actual.
- **H10. Código superior y punto de entrada.** Código superior más `main` imprime ambos; código superior más `principal` solo ejecuta el código superior. El enganche del IR comprueba `contains_key("main")` (`builder.rs`, desde la línea 261).
- **Lo que sí funciona hoy:** identidad y acceso a listas genéricos en los cinco modos, `primero(42)` rechazado con E041, `1 + 2 << 3` igual a 17 en los cinco modos (confirma H1) y el sombreado en un bloque interno.
- **Sintaxis nueva aún inexistente (esperado):** la firma sin tipos da E011 y `sea x: entero` da E012/E020.

### 14.3 Cautelas del contraste que adopto
- Una coincidencia entre los cinco modos **no es corrección**: H7 es el mismo defecto cinco veces.
- Los recuentos por expresión regular (firmas, pipes, usos de `dueno`) no sirven como cifra exacta de migración; hay que contar con el parser (declaraciones, funciones anidadas, programas embebidos) y documentar exclusiones.
- La EBNF recibida es un núcleo, no una gramática completa: deja `Tipo`, `Expresion` y `Bloque` sin expandir y no incluye guard-let/if-let. La Fase 1 debe cerrar esa gramática.
- El receptor `prestado` debe limitarse a la posición de método, con su par inglés si corresponde.
- El `;` de `sea f = funcion(...) {...};` pertenece a la declaración de variable, no al nodo de función anónima.
- **No se da la Fase 1 por cerrada**, y no existe un registro de propuestas con estados «aprobada» o «implementada»: todas las decisiones de §12.2 son decisiones de diseño, no hechos implementados.
- **No ejecutado por el contraste (ni por mí):** `cargo test --workspace` completo, Clippy completo, sanitizadores nuevos, TSan, Miri, punto fijo, benchmarks, pruebas con lectores, instalaciones de paquetes, CI remoto y otras plataformas.

### 14.4 Lección para el método
Mis decisiones 3 y 19 se apoyaron en una búsqueda de texto y resultaron prematuras. A partir de ahora, toda decisión de diseño con consecuencias de ejecución se marca **provisional** hasta que un experimento ejecutado la confirme, y el responsable (o quien implemente) devuelve la evidencia para que yo la registre.

### 14.5 Diagnóstico de la causa de H7 (lectura de `sema.rs`)

Comprobado leyendo el código (no ejecutando). Tres causas concretas explican por qué los retornos no se comprueban:

1. **El resultado del cuerpo se descarta.** En `analyze_decl` (rama `Decl::Function`, líneas 1127–1129) el cuerpo se recorre con `let _ret = self.analyze_decl_or_stmt(node);`: el tipo de cada sentencia se ignora, y la función devuelve el tipo **declarado** (línea 1131) sin compararlo con nada.
2. **`Stmt::Return` no sabe a qué función pertenece.** En la línea 1496 solo calcula el tipo de su expresión (`analyze_expr`) o `Void`. La estructura `SemanticAnalyzer` (línea 99) no tiene ningún campo con el tipo de retorno de la función actual (sus campos son `scopes`, `functions`, `structs`, `enums`, `traits`, `impls`, `impl_methods`, `seen_impls`, `type_param_bounds`, `errors`, `warnings` y `loop_depth`), así que no hay contra qué validar.
3. **No hay análisis de rutas.** El cuerpo se recorre en orden lineal; no existe una operación «este bloque termina siempre con retorno o salida».

#### Requisitos de diseño de C0 (sin código)
- **Contexto de función actual:** una pila con el contrato de retorno (tipo declarado, inferido o vacío) que se apila y desapila al entrar y salir de funciones, **métodos de `impl`/trait, funciones anidadas y lambdas**. Un `retornar` dentro de una función anidada o lambda debe validarse contra *su* contrato, no el de la función exterior. El tratamiento actual de métodos (alrededor de las líneas 1294–1305) y lambdas (alrededor de la 1890) es un camino separado: **[por verificar]** que no tenga el mismo defecto.
- **Compatibilidad de retorno propia**, distinta de `can_assign`, que es deliberadamente permisiva (trata `Numero` como comodín). En un genérico, un valor concreto **no** es compatible con `TypeVar("T")` (solo `T` lo es), lo que rechazaría `funcion T incorrecto<T>(T x) { retornar "texto"; }`.
- **Análisis de terminación estructurado:** una función auxiliar «este bloque termina siempre» sobre el AST: `retornar`; `si/sino` con ambas ramas terminando; `elegir` exhaustivo; `intentar` con sus rutas de error; y bucles infinitos sin `romper`. Funciones con resultado `vacio` quedan exentas.
- **Compatibilidad con código existente:** el compilador autoalojado y mucha stdlib usan `numero` en casi todas las firmas, por lo que un `L002` estricto puede producir una avalancha de avisos. Antes de decidir la severidad, **medir**: correr el chequeo en modo aviso sobre `stdlib` y `examples`, clasificar los resultados (defecto real, `numero` laxo, falso positivo) y calibrar la compatibilidad de `Numero`.
- **Pruebas:** los tres casos de H7 como regresiones negativas con el código de error esperado, más casos positivos (retorno correcto, retorno temprano, función `vacio`, retorno dentro de `si/sino`, de bucle y de función anidada).

#### Consecuencia para D2
La inferencia de resultado (`vacio` frente a un tipo, rutas completas, mezcla de `retornar;` con `retornar v;`) **es la misma maquinaria** que C0 necesita. Por eso C0 va antes de D2 y no al revés: C0 construye el contexto de función y el análisis de terminación que D2 reutilizará para inferir.

---

## 15. Revisión de la entrega de la Fase 1a (fuentes 3.102.2)

Fotografía histórica del revisor externo sobre el informe de fase 1a, fuentes 3.102.2. El autor de ese apartado no tenía entonces esas fuentes ni reprodujo las ejecuciones; esta actualización sí dispone del workspace y distingue su nueva ejecución 3.102.3 en §16.

### 15.1 Qué acepto
- **Alcance respetado:** no cambia sintaxis ni semántica, no implementa C0 y no avanza la inferencia. Es lo que pedía el plan.
- **Cifras consistentes entre sí:** 51 + 13 = 64 casos; 33 + 18 = 51 aceptaciones y 12 + 1 = 13 rechazos; 45 + 19 = 64; 2 + 8 + 22 + 32 + 15 = 79 raíces AST; 48 + 3 = 51 casos de ida y vuelta.
- **Buenas prácticas:** deuda del formatter fijada con expectativa exacta (obliga a revisar si cambia), 3/3 mutaciones detectadas con restauración, matches del visitante sin `..` ni `_ =>`, e informe honesto sobre lo no ejecutado (CI remoto, workspace completo, punto fijo).
- **Corrige un error mío:** `sea a, b = (1, 2);` da E011 porque cada destino repite `sea` o su tipo (lo confirmé en `parse_destructure_decl`: cada destino posterior llama a `parse_type` y `expect_ident`, y solo `_` va solo). Mi EBNF de §4 afirmaba lo contrario («sin tipos, como hoy»); queda corregida.

### 15.2 Estado frente al plan de la Fase 1 (§11.2)

| Entrega del plan | Estado | Comentario |
|---|---|---|
| 1. Gramática normativa única + conformidad | **Parcial** | 45 de 64 casos contrastados con EBNF independiente; 19 «solo parser». Hay ahora **dos** EBNF (histórica y verificada) |
| 2. Visitante único del AST | **Infraestructura hecha, sin integrar** | Falta migrar los recorridos de `loader.rs` |
| 3. Trocear `can_assign` y unificación | **Pendiente** | Sin cambios |
| 4. Punto fijo y versión viva del autoalojado | **Pendiente** | Sin ejecutar |
| 5. Informe único de pruebas | **Parcial** | Resumen de esta fase; no cubre el workspace ni los cinco motores |
| Experimento de genéricos en cinco motores | Hecho (informe anterior) | Resultado mixto (§12.3) |

Lo etiqueto **«Fase 1a: red de seguridad base, cerrada parcialmente»**. El resto pasa a una **Fase 1b** (§15.4).

### 15.3 Fallos y riesgos que veo

1. **FMT-001 es un defecto de alta gravedad, no una deuda menor.** El formatter emite `asincrono`, una palabra que el lexer no reconoce: `lumen fmt` convierte código `async` válido en código inválido. Cualquier usuario que ejecute el formatter sobre un archivo con `async` lo corrompe. Además bloquea `fmt --migrar` de D1. FMT-002 (añade un bloque en cuerpos de `caso`/`defecto`, AST distinto) puede alterar el programa y no está acreditado que no lo haga; FMT-003 (cada pasada añade paréntesis a un cast) rompe la idempotencia.
2. **Dos gramáticas EBNF coexisten.** `grammar.ebnf` (histórica, desfasada) y `gramatica-base-verificada.ebnf` (subconjunto ejecutable). Es justo lo que la decisión 9 quería evitar (una fuente de verdad). Sin regla, una de las dos derivará.
3. **El visitante es mutable y estructural.** Sirve para transformaciones (prefijar nombres en `loader.rs`, migrar sintaxis), pero **no** para análisis con flujo de control: la terminación de rutas de C0 y el consumo de D3 necesitan un recorrido que respete ramas, bucles y salidas. Si se intenta forzarlos sobre el visitante, el orden «estructural, no de ejecución» llevará a errores sutiles. Tampoco hay visitante de solo lectura.
4. **Migrar `loader.rs` al visitante es el paso de mayor riesgo.** El informe lo reconoce («exige equivalencia antes/después») pero no define la prueba. Sin ella, cambiar los recorridos puede alterar los nombres prefijados en silencio.
5. **La cobertura léxica es débil.** El léxico Python no reproduce todos los tokens del lexer de Rust; coincidencia entre ambos sobre una muestra no es equivalencia, y ambos pueden coincidir en un mismo error.
6. **Trazabilidad.** No hay `.git` en el workspace: la entrega se identifica por hashes de archivos y de un ZIP, no por un commit. Sin historial, no se puede revisar un cambio ni revertirlo con precisión.
7. **El CI nuevo no se ha ejecutado de forma remota.** Una configuración no acreditada no es una red de seguridad.
8. **Las mutaciones son manuales.** Detectarlas una vez es útil, pero nada impide que una regresión del visitante pase mañana.
9. **Subida de versión por infraestructura.** 3.102.1 → 3.102.2 por pruebas y un módulo aditivo es razonable, pero no hay regla que diga cuándo sube cada número.

### 15.4 Decisiones tras la revisión

**Prioridad inmediata**
1. **FMT-001 se corrige primero y como parche independiente de D** (versión 3.102.3 o equivalente): el formatter no debe producir código inválido. FMT-002 y FMT-003 se corrigen a continuación; los tres antes de cualquier `fmt --migrar` y antes de D1.
2. **Primera ejecución remota del job `gramatica-ast`** como criterio de aceptación de la Fase 1a. Hasta entonces el job cuenta como «configurado».

**Gramática**
3. **`gramatica-base-verificada.ebnf` pasa a ser la semilla de la gramática normativa.** `grammar.ebnf` se marca como histórica con una cabecera que lo indique. Prohibido ampliar las dos: solo se extiende la verificada, hasta que reemplace a la histórica.
4. **Los 19 casos «solo parser» se reducen por etapas**, empezando por las construcciones más usadas en `stdlib`; la meta es que todo caso nuevo nazca en el subconjunto. La conformidad con la EBNF se describe siempre con su alcance real (muestra finita, léxico acotado).

**Visitante y `loader.rs`**
5. **Alcance del visitante:** transformaciones estructurales. C0 (terminación de rutas) y D3 (consumo) tendrán **recorridos propios con flujo de control**, no se construyen sobre el visitante. El visitante de solo lectura se añade **solo cuando haya un consumidor real**.
6. **Migración de `loader.rs` con prueba de equivalencia:** antes de sustituir los recorridos, un test diferencial compara la salida del recorrido antiguo y la del visitante (AST prefijado, mismos nombres y mismos spans) sobre **todos** los programas multi-módulo de `examples` y `stdlib`; durante una versión conviven ambos (el antiguo como referencia) y se retira el antiguo cuando la equivalencia es total.

**Calidad y proceso**
7. **Mutaciones automatizadas:** las tres de la Fase 1a se convierten en un test automático (o job ligero) que aplica el cambio en un directorio temporal y exige el fallo esperado.
8. **Entrega por historial de VCS:** cada fase se entrega como commits o PR con el cambio revisable; el ZIP sellado es complemento, no sustituto.
9. **Regla de versiones:** parche (3.102.x) para infraestructura, pruebas y correcciones sin cambio de lenguaje; menor (3.x.0) para una edición o una propuesta aprobada (D1, D2, D3, C0); mayor solo con ruptura de compatibilidad entre ediciones.

### 15.5 Orden recomendado de la Fase 1b
1. Corregir FMT-001 → FMT-002 → FMT-003 y reconvertir sus expectativas en pruebas positivas.
2. Primera ejecución remota de `gramatica-ast`; automatizar las mutaciones.
3. Ampliar la conformidad (reducir los 19 «solo parser») y fusionar la EBNF verificada con la histórica.
4. Prueba diferencial del `loader` y migración de sus recorridos al visitante.
5. **Inventario de solo lectura:** `can_assign` y unificación como insumo de modularización. **Trabajo posterior distinto:** instrumentar C0 en modo aviso y medir `L002`/`L003` sobre `stdlib`/`examples`. Esa medición requiere implementar maquinaria de C0: no se describe como mera lectura ni se introduce a escondidas durante fase 1.
6. Punto fijo en ejecución nocturna y decisión de la versión autoalojada de referencia (§12.3).
Solo entonces se abre D1.

### 15.6 Lo que no he podido comprobar
- Todas las cifras y ejecuciones de esta sección son del informe recibido; no tengo las fuentes 3.102.2.
- Que FMT-002 altere o no el comportamiento de un programa: el informe solo indica que el AST normalizado difiere.
- Que el job de CI funcione de forma remota.


---

## 16. Estado histórico contrastado con el proyecto — 3.102.3

### 16.1 Acuerdos reales y límites de autorización

Esta sección reemplaza la interpretación de «todo decidido» del borrador. El usuario
eligió primero la red de seguridad de gramática/AST y ahora pidió ajustar el informe
a la realidad y continuar trabajando. Se continúa la fase 1b, no se implanta toda D.

| Tema | Estado real |
|---|---|
| Simplicidad, español natural e inglés, anotaciones opcionales | Dirección solicitada y documentada; sintaxis/inferencia nuevas no implementadas |
| Invalidación del emisor hasta reasignación, copias/aliases previos válidos | Contrato solicitado para una operación aditiva; no exclusividad, no implementación todavía |
| Compatibilidad de la migración | Se pidió una operación aditiva compatible; **no sustituir ese acuerdo por una edición estricta** sin decisión explícita |
| `dueno`/`owner`, `prestado` sin mut | Contrato por valor existente; no prometen invalidación estática del origen |
| `prestado mut` | Referencia existente y validada en memoria 0014; no anotación inerte |
| Nombre inglés `move` frente a `transfer` | Textos de diseño por reconciliar; no hay keyword nueva reservada en esta entrega |
| Edición/idioma por paquete, retirada de pipes, nueva precedencia | Recomendaciones no implementadas; no convertirlas en requisitos aceptados por defecto |
| C0 | Defecto y dependencia reconocidos; comprobación de retornos aún pendiente |
| Motores | Se conservan VM, JIT, C, Cranelift y LLVM; paridad no demuestra corrección |
| Clases/interfaces/GUI | Objetivos posteriores a estabilizar base; no eliminados del producto |

No se reintroduce una propuesta de propiedad exclusiva ni se renombra
mecánicamente la superficie española. El contenido previo de §12.2 es un insumo de
diseño, no una orden para implementar 27 cambios a la vez.

### 16.2 Fotografías y evidencia, sin mezclar cifras

| Fotografía | Evidencia y alcance |
|---|---|
| Memoria 0014, 3.102.1 | Entrega histórica sellada: 105 comprobaciones nuevas en cinco motores, 21 C instrumentadas y 1315 Rust; no se repiten como resultado actual |
| Auditoría D, 3.102.1 | 215 Rust, 70 ejecuciones, 20 sondeos de check, 108 frontend y dos semillas diferenciales; evidencia histórica en `resultados-auditoria-d/` |
| Fase 1a, 3.102.2 | 157 Rust, 12 Python, corpus 64, EBNF 45, 79 variantes AST; tres defectos de fmt caracterizados, sin corregir entonces |
| **Fase 1b, 3.102.3** | **159 Rust focalizadas + 77 de sema existentes**, 12 Python, corpus **71**, EBNF **61**, formatter **55/55 sin exenciones**, mutaciones automatizadas **3/3**; evidencia nueva en `resultados-fase1b-d/final/` |

Los recuentos 343 archivos vivos/≈1000–1100 firmas son de la fotografía histórica,
no un censo AST actual. Ahora hay **414 `.nv` en stdlib/examples/benchmarks/tests**:
43 + 276 + 23 + 72. Los 72 tests incluyen las 71 fixtures nuevas; por eso no debe
interpretarse el aumento como 71 nuevos programas de producto ni como firmas por
migrar. Sigue pendiente el censo de declaraciones por AST y programas embebidos.

### 16.3 Trabajo realizado en esta continuación

**FMT-001 — corregido.** La salida de una función asíncrona utiliza `async`, keyword
ya aceptada por el lexer. No se añade `asincrono` ni se cambia sintaxis.

**FMT-002 — corregido.** Los cuerpos de `caso`/`defecto` se emiten como secuencias
de sentencias con sangría, sin inventar un bloque y sin quitar bloques explícitos.
Se preserva la estructura de ámbitos del AST. Hay casos con varios statements,
bloques explícitos, sombreado, casos vacíos, patrones/guardas y `elegir` anidado.
La garantía acreditada es igualdad estructural salvo spans/Grouping, no un nuevo
ensayo de ejecución multibackend.

**FMT-003 — corregido.** El cast conserva sus paréntesis protectores, pero un nodo
Grouping que envuelve directamente un Cast no imprime otra pareja redundante.
Se prueban casts encadenados, casts de expresiones agrupadas, uso en aritmética,
negación, argumentos, acceso a campos e índices. No se elimina globalmente el
agrupamiento ni se cambia la precedencia del parser.

**Regresiones positivas.** Se quitaron las tres exenciones del corpus; una exención
nueva hace fallar el test. Las 55 fuentes aceptadas cumplen parseo de salida,
igualdad de AST normalizado e idempotencia. Dos tests agregados nuevos ejercitan
12 ejemplos adicionales, varias pasadas/sangrías y comentarios. El formatter
3.102.2 ejecutado en copia temporal con las expectativas nuevas falla en los tres
casos conocidos; el corregido pasa. Esto acredita la sensibilidad de las pruebas.
No significa que todos los programas posibles del lenguaje estén cubiertos.

**Mutaciones automatizadas.** `tests/gramatica/verificar_mutaciones.py` crea una
copia temporal de lexer/parser/fixtures y exige: baseline sana, fallo específico
al omitir un hijo de Exito, error de compilación específico al añadir variante/campo,
y restauración sana. Nunca cambia los fuentes originales. Cada copia aísla su
target para no reutilizar binarios que contengan un CARGO_MANIFEST_DIR temporal
anterior. Los fallos de instalación/dependencias no cuentan como detección.
Se integra como cuarta etapa del runner y por tanto del job `gramatica-ast`.

**Gramática.** `grammar.ebnf` queda explícitamente histórica, congelada y no
normativa. Sólo se amplía `gramatica-base-verificada.ebnf`, semilla acotada, con
política en `docs/spec/README.md`. Se cubren ahora imports, casts, asignaciones a
campos/índices y formas acotadas de for/foreach; se reclasifican tres casos ya
reconocibles (captura y retornos). Se añaden siete casos bilingües/negativos.
El corpus pasa de 64 a 71; el contraste EBNF de 45 a 61; los `parser-only` bajan de
19 a **10**. No se fusionan reglas históricas sin comprobarlas ni se proclama una
gramática integral terminada. El léxico Python sigue limitado.

### 16.4 Ajustes de método y proceso

- **Visitante:** estructural, mutable, para transformaciones. No hace análisis de
  rutas de C0 ni disponibilidad D3. No se añade uno de lectura sin consumidor.
- **Loader:** sigue sin migrar. Antes de sustituirlo debe congelarse una referencia
  del recorrido anterior y compararla con el nuevo sobre el mismo AST resuelto,
  incluyendo prefijos, sombras y spans. Parsear cada `.nv` por separado no demuestra
  equivalencia de resolución de imports. Los errores de carga deben compararse
  también; el runner no puede descartar silenciosamente fixtures que fallen.
- **CI remota:** configurada, sin ejecución remota acreditada. No se simula un
  resultado verde local ni se considera sustituida por un archivo YAML.
- **Historial:** el workspace recibido no contiene `.git`. Se entrega un parche
  revisable y hashes antes/después; **no se inventan commits ni PR** ni se reconstruye
  un historial ficticio. La integración en VCS/CI del repositorio real queda abierta.
- **Versionado:** este arreglo compatible y su infraestructura usan parche
  **3.102.3**. No se aplica retroactivamente una política de ediciones ni se fija
  que C0 deba romper compatibilidad por el solo número de versión.
- **Autoalojado:** v4 es la referencia del script de fixpoint y v2 la de
  self_compile; no archivar ninguno sin inventariar usuarios. No se ejecuta el
  proceso de 1–2 horas en cada cambio de formatter.
- **C0:** medir avisos L002/L003 exige primero implementar contexto/compatibilidad
  de retornos y terminación estructurada. No es una actividad «solo lectura» y no
  se hace en esta fase por insinuación de una tabla del informe.

### 16.5 Resultado y trabajo pendiente, sin cierre prematuro

El runner local de cuatro etapas termina con exit 0. Fmt, Clippy focalizado y la
separación estándar/legacy también terminan con exit 0. El aviso de manifiesto
`thiserror` no usado en lexer es preexistente; no se declara Clippy workspace completo.
Además se ejecutó `cargo test --locked -p lumen-sema`: **77 PASS**, cero fallos/ignoradas, seis grupos incluido un doctest vacío. Es regresión existente, no implementación de C0 ni prueba diferencial old/new de loader.
Las cifras detalladas y comandos están en [`resultados-fase1b-d/README.md`](resultados-fase1b-d/README.md).

| Pendiente | Próximo criterio verificable |
|---|---|
| CI remota y VCS real | Commit/PR revisable y URL/ID de ejecución auténtica; hoy no acreditados |
| Diez casos solo parser y léxico completo | Ampliaciones acotadas con positivos/negativos, sin confundir reconocimiento con AST |
| Gramática integral única | Reconciliar cobertura y consumidores; no borrar la histórica para fingir cierre |
| Loader sobre visitante | Test diferencial old/new con AST/nombres/spans y diagnósticos, antes de migrar |
| Modularizar can_assign/unificación | Inventario y separación con pruebas, sin endurecer compatibilidad de incógnito |
| Fixpoint y usuarios del autoalojado | Ejecución nocturna/prepublicación y confirmar consumidores antes de archivar |
| C0 | Alcance propio, medir impacto de avisos, positivos y negativos; sin inferencia D2 aún |
| D1/D2/D3 y política de ediciones | Diseños separados y decisiones explícitas compatibles con lo solicitado |

**Cierre real:** se completan las tres correcciones del formatter, la automatización
de mutaciones y una ampliación acotada de conformidad. La fase 1b en su conjunto
**sigue abierta**. No se declara D aprobada ni implementada, ni se reutilizan las
pruebas de memoria/auditoría históricas como si hubieran vuelto a ejecutarse.


---

## 17. Estado histórico — 3.102.4: loader con equivalencia y migración parcial

Actualización de continuación de §16. Se congeló el cuerpo ejecutable del loader
3.102.3 como referencia sólo de tests, con hash comprobado por runner. Se ejecutó
la batería antes de activar la migración y después de sustituir el prefijado de
expresiones por `VisitorMut`/`walk_expr`. **No hay diferencias en los casos medidos.**

- **Disco:** 319 archivos de examples/stdlib como raíces, 312 resoluciones y siete
  errores anteriores iguales; otros 43 ensayos importan cada módulo estándar y
  los 43 resuelven. No se descartan raíces fallidas. De las raíces, 77 tienen
  imports de módulos en AST (74 resuelven); contar tokens import sin excluir
  directivas de idioma sobredimensionaría ese censo.
- **Memoria:** 15 escenarios, diez resultados de carga y cinco errores esperados,
  incluyendo alias, sombras, transitivos, ambigüedad, FFI, ciclos y errores.
- **AST:** 79 raíces con comparación exacta, sin eliminar spans ni metadatos.
- **Sensibilidad:** omitir temporalmente el prefijado de un identificador en el
  visitante nuevo hizo fallar el diferencial; fuente restaurada y runner final PASS.
- **Regresión final:** 159 Rust frontend + 81 sema (240 totales disjuntas), 12 Python;
  EBNF 61/61, formatter 55/55, tres mutaciones estructurales automatizadas detectadas.
- **Calidad:** formato/separación y Clippy frontend y sema-lib estrictos exit 0.
  Clippy sema all-targets estricto encuentra 30 dead_code previos en VM sin features;
  el resto de lints se comprobó con una excepción explícita sólo en ese comando.

**Alcance que no debe exagerarse:** ya existe un consumidor del visitante en el
loader, pero **no todo el loader está migrado**. Siguen los pases anteriores de
declaraciones, sentencias, tipos y resolución transitiva. Los casos de ámbitos
propios se manejan explícitamente; no se usa un paseo estructural ciego para C0/D3.
La referencia vieja se mantiene durante esta transición, no se elimina en este parche.

La equivalencia conserva defectos previos en lugar de corregirlos silenciosamente:
el escenario de ciclo de memoria medido termina aceptado; y un módulo con la firma
incompleta `funcion entero f( {` se acepta con AST vacío. Ambos quedan documentados
como caracterización, **no como semántica correcta ni sintaxis admitida por diseño**.
No se ha tocado el parser para arreglarlos dentro de esta refactorización.

El siguiente paso sigue siendo completar los recorridos del loader por partes con
esta referencia, y ampliar los casos de ámbitos de cada pase. No se ha implementado
C0/D1/D2/D3 ni se ha ejecutado una nueva matriz multibackend, workspace completo,
fixpoint o CI remoto. Sigue sin existir historial .git local ni commit/PR acreditado.

Detalle, límites, diagnósticos previos y comandos:
[reporte del loader](reporte-loader-visitante.md) y
[evidencias](resultados-loader-visitante/README.md).


---

## 18. Estado histórico — 3.102.5: prefijado de tipos y ámbitos

Continúa §17 sin modificar el oráculo congelado 3.102.3. Tras ampliar y ejecutar
la batería antes del cambio, se activó primero el visitante de tipos y después el
de declaraciones/sentencias. Los dos pasos conservaron igualdad exacta con la
referencia en los casos medidos.

El **prefijado completo** de nombres/tipos del loader ya usa adaptadores de
VisitorMut: TypePrefix, ScopePrefix y el adaptador de expresiones previo. Se eliminó
la recursión manual equivalente de loader.rs. Se mantienen scopes y bindings
explícitos: no es análisis de flujo C0/D3 ni una nueva regla de tipos.

- Pruebas nuevas: **34 tipos en cuatro contextos (136 comparaciones)** y **20
  fuentes de ámbitos** (defaults, sombras, ramas, bucles, catch, posponer, patrones,
  funciones anidadas, genéricos, impl, enums y constantes).
- Cobertura anterior: 362 comparaciones de disco, 79 raíces AST y escenarios de
  módulos en memoria. Memoria pasa a **16** al conservar como rechazo explícito una
  forma concreta `resultado<Caja<T>,texto>` que ya fallaba en el parser. No se
  generaliza esa observación a todos los usos de genéricos ni se altera parser.
- Sensibilidad: tres cambios deliberadamente incorrectos detectados (prefijar un
  parámetro genérico, fuga de locales y default en contexto incorrecto); fuentes
  restauradas y runner final posterior PASS.
- Resultado final: **159 Rust frontend + 83 sema = 242 PASS**, 12 Python;
  sintaxis 71/71, EBNF 61/61 y formatter 55/55. No sumar filas internas a tests Rust.
- Fmt/separación/Clippy frontend y sema-lib estrictos exit 0. Se repitió el bloqueo
  sema all-targets: 30 dead_code anteriores de VM sin features; resto revisado con
  excepción explícita de ese lint en el comando, no en configuración del proyecto.

Se preservan las omisiones/órdenes anteriores de prefijado (por ejemplo, inicializador
del for, binding de foreach, variables de patrones y alternativas de match). No se
bendicen como semántica correcta ni se corrigen a escondidas dentro de la migración.

**Pendiente inmediato:** `fix_transitive_*` y recorridos de recolección de símbolos/
patrones; todo el loader aún no está integrado. La referencia vieja sigue intacta
y necesaria. La fase 1b no está cerrada; continúan pendientes gramática integral,
can_assign/unificación, VCS/CI real y fixpoint. No se implementaron C0, inferencia,
transferencia, ediciones ni sintaxis nueva, y no se ejecutó una nueva matriz
multibackend o workspace completo.

Detalle y evidencia:
[reporte de ámbitos/tipos](reporte-loader-ambitos.md) y
[resultados-loader-ambitos/README.md](resultados-loader-ambitos/README.md).


---

## 19. Estado histórico — 3.102.6: resolución transitiva sobre visitantes

Continúa §18. El nuevo adaptador `Transitive: VisitorMut` sustituye los recorridos
manuales de `fix_transitive_decl/stmt/expr`; `fix_transitive_node` delega. El
resolver determinista de candidatos y el collector de patrones siguen intactos.
Se conservan órdenes de bindings y límites de ámbitos propios de este pase,
distintos en varios puntos del prefijado. No es análisis de flujo C0/D3.

**[ejecutado localmente]** Primero se amplió y ejecutó la batería con producción
3.102.5 aún sin migrar, contra la referencia congelada 3.102.3. Después se activó
el pase y se repitió el diferencial. La referencia y su manifest conservan los
mismos hashes; no se regeneraron para aceptar diferencias.

- Tres tests agregados nuevos: **395 comparaciones AST (79 × cinco contextos),
  52 de fuentes (26 × dos contextos) y ocho escenarios multimódulo**, sin
  diferencias en el corpus final. No se suman sus filas al censo de tests Rust.
- Se contrastan AST/nombres/spans/metadatos, locales finales y el vector de
  ambigüedades sin normalizar antes del aplanado. Continúa la cobertura anterior:
  362 casos de disco, 16 de memoria, 79 raíces de prefijado, 136 tipos y 20 ámbitos.
- Cuatro mutaciones locales distintas detectadas: resolución omitida, binding
  anticipado de foreach, lambda recorrida indebidamente y orden de candidatos
  ambiguos alterado. Exit 101 por diferencias old/new; fuentes restauradas byte
  por byte y runner final posterior PASS.
- Validación final: **159 Rust frontend + 86 sema = 245 PASS**, 12 Python;
  sintaxis 71/71, EBNF 61/61, formatter 55/55. Las tres mutaciones estructurales
  anteriores siguen automatizadas y detectadas. El loader exige ocho informes
  recién generados; ejecución remota de CI aún no acreditada.
- Fmt/separación/Clippy frontend y sema-lib estrictos exit 0. Sema all-targets
  estricto sigue bloqueado por 30 dead_code anteriores de VM sin features; resto
  revisado con excepción explícita de ese comando. Sin supresión global.

Se preservan las omisiones del pase anterior (incluidas lambdas/casts/métodos,
defaults, catch sin binding y stores/posponer omitidos), **no se bendicen como
semántica correcta**. Corregirlas requiere trabajo semántico separado. El walker
compartido sólo cambia su comentario de consumidores, no sus recorridos.

**Pendiente inmediato:** collectors de símbolos/patrones y revisión de los
recorridos restantes del loader. Prefijado y resolución transitiva ya están sobre
visitantes, pero no se declara integrado todo el loader ni cerrada fase 1b. La
referencia permanece necesaria. Después siguen gramática integral,
can_assign/unificación, fixpoint y VCS/CI real. Sin C0, inferencia, transferencia,
ediciones ni sintaxis nueva; tampoco workspace completo, nueva matriz multibackend,
sanitizadores, benchmarks, fixpoint, CI remoto, commit/PR, release o subida a Drive.

Detalle y evidencia:
[reporte de transitivos](reporte-loader-transitivos.md) y
[resultados-loader-transitivos/README.md](resultados-loader-transitivos/README.md).


---

## 20. Estado histórico — 3.102.7: collectors y revisión de lo pendiente

**[ejecutado localmente]** Continúa §19. Se añadió `visit_ref::Visitor`, interfaz
inmutable al AST, para migrar los collectors sin clonarlo ni exigir acceso mutable.
El walker mutable permanece idéntico. El nuevo parte de su estructura: comparten
procedencia y duplican matches que habrá que mantener; no se presentan como
oráculos independientes. Recuento JSON de 79 fixtures y una prueba manual de
orden/defaults/cuerpos complementan la cobertura.

`collect_module_declarations` y `collect_pattern_idents` delegan ahora en
ModuleNames/PatternNames. Se preservan nivel superior, enum/variantes, asignaciones,
exclusión de `_` sólo en destinos de declaración y bordes selectivos de patrones
(sin callee/nombres de constructores/etiquetas, sin entrar en Grouping o Binary).
No se corrigen silenciosamente esas particularidades históricas.

- Primero se ejecutó el baseline con los dos collectors antiguos todavía activos,
  contra la referencia congelada 3.102.3. Tras conectar adaptadores, suite sema y
  runner final sin diferencias; referencia y manifest intactos.
- Dos agregados sema nuevos: **79 comparaciones de símbolos, 96 de patrones y
  29 contratos manuales = 204 filas**. Dos tests frontend nuevos para lectura.
  No se suman las filas internas ni las repeticiones al censo del harness.
- Cuatro mutaciones locales de collectors detectadas/restauradas byte por byte:
  fuga de locales de función, pérdida de variantes enum, descarte `_` incorporado
  e inclusión del constructor como binding. Runner final posterior PASS.
- Cuatro mutaciones estructurales automatizadas: se añade el hijo omitido del
  visitante de lectura; variante/campo nuevos deben dar errores en ambos walkers.
  Baseline/restauración sanas y originales intactos.
- Final local: **161 Rust frontend + 88 sema = 249 PASS**, 12 Python;
  sintaxis 71/71, EBNF 61/61, formatter 55/55. Cobertura previa de loader conservada;
  el verificador exige diez informes recién generados.
- Fmt/separación/Clippy frontend y sema-lib estrictos exit 0. Sema all-targets
  estricto conserva exactamente los 30 dead_code anteriores de VM; resto revisado
  con excepción explícita del comando. Sin supresión global ni CI remoto acreditado.

**[lectura: revisión restante]** Los bucles raíz de orquestación no son una segunda
recursión de descendientes. `flatten` recurre sobre el grafo de imports, no debe
convertirse mecánicamente a walker AST. **Sí queda recursión manual de AST en
`native_visibility.rs`**, llamado por el loader y sin cambios en este incremento.

**Advertencia del oráculo:** la referencia del loader llama al mismo
`crate::native_visibility::resolve` de producción. No congela esa dependencia ni
puede detectar por sí sola una regresión compartida allí. El siguiente paso
requiere congelar una referencia propia de visibilidad y ampliar pruebas de
E093/privilegios, alias, bindings/defaults/patrones y diagnósticos exactos antes de
migrarla. Sus collectors/bindings no son intercambiables con los recién migrados.

**Fase 1b abierta.** No se declara integrado todo el loader. Después continúan
gramática integral, can_assign/unificación, fixpoint y VCS/CI real. Sin C0,
inferencia, transferencia, ediciones ni sintaxis nueva; sin workspace completo,
nueva matriz multibackend, sanitizadores, benchmarks, fixpoint, CI remoto,
commit/PR/release/sellado o subida a Drive.

Detalle y evidencia:
[reporte de collectors y revisión](reporte-loader-colectores.md) y
[resultados-loader-colectores/README.md](resultados-loader-colectores/README.md).


---

## 21. Estado histórico — 3.102.8: visibilidad nativa y oráculo independiente

**[ejecutado localmente]** Continúa §20. Antes de cambiar producción se congeló
`native_visibility.rs` 3.102.7 byte por byte, con código y NativeSymbol propios,
compilado sólo para tests. La referencia del loader 3.102.3 no cambia y sigue
compartiendo el resolver vivo: ahora un diferencial directo independiente del
pase complementa esa comparación y protege el punto ciego identificado.

El baseline ampliado pasó con producción anterior intacta. Después se activaron
Scoped/Pattern sobre VisitorMut, preservando bind_decl, algoritmo de candidatos,
Checker::name, E093 y reglas de privilegios sin cambios. Defaults, prebinding,
LHS de asignación, ámbitos y modo de patrones mantienen sus políticas propias;
no se copian las de otros pases por semejanza. Se retiró la recursión manual
nodes/block/params/decl/pattern/stmt/expr. Walkers compartidos intactos.

- Tres agregados nuevos: **474 raíces + 192 patrones = 666 comparaciones AST**,
  **136 de fuentes**, **cuatro contratos exactos** de diagnósticos/privilegios y
  **un rechazo E092** previo del parser. Total 807 filas, 806 old/new; no sumarlas
  al censo Rust ni confundirlas con ejecuciones multibackend.
- El nombre ya lowered se prueba por AST. La fuente equivalente se rechazaba
  con E092 en el baseline; se conservó como negativo, sin relajar parser.
- Cuatro mutaciones locales detectadas: privilegio externo filtrado (48 filas),
  parámetro antes del default (8), binding de guard antes del else (4) y callee
  de patrón omitido (4). Fuentes restauradas byte por byte; runner final posterior.
- Dos guardas de hash probadas en copias alteradas: bloqueo antes de Cargo,
  originales intactos. Runner normal exige ambas referencias y 13 informes frescos.
- Final local: **161 Rust frontend + 91 sema = 252 PASS**, 12 Python;
  sintaxis 71/71, EBNF 61/61, formatter 55/55. Continúa la cobertura previa del
  loader y las cuatro mutaciones estructurales automatizadas, sin diferencias.
- Fmt/separación/Clippy frontend y sema-lib estrictos exit 0. Sema all-targets
  mantiene exactamente los 30 dead_code anteriores de VM; resto revisado con
  excepción explícita del comando. Sin supresión global ni CI remoto acreditado.

La mutación de privilegios cambia una dependencia compartida por los dos loaders,
pero la referencia nativa nueva la detecta. Esto no convierte el diferencial
end-to-end en independiente ni acredita seguridad universal: se comparten AST y
parser, y el corpus es finito. Las referencias no se regeneran ni eliminan.

**Estado del bloque:** prefijado, transitivos, collectors y visibilidad nativa ya
tienen adaptadores sobre visitantes. Quedan helpers/políticas y orquestación; la
recursión de grafo de módulos de flatten no debe transformarse mecánicamente en
un walker de AST. El siguiente paso es revisar el balance y continuar gramática
integral; **fase 1b abierta**. Siguen can_assign/unificación, fixpoint y VCS/CI real.
Sin C0, inferencia, transferencia, ediciones, sintaxis o privilegios nuevos; sin
workspace completo, nueva matriz multibackend, sanitizadores, benchmarks, fixpoint,
CI remoto, commit/PR/release/sellado ni subida a Drive.

Detalle y evidencia:
[reporte de visibilidad](reporte-visibilidad-nativa.md) y
[resultados-visibilidad-nativa/README.md](resultados-visibilidad-nativa/README.md).


---

## 22. Estado vigente — 3.102.9: balance del loader y declaraciones contrastadas

**[lectura + ejecución local]** Continúa §21. Se revisaron los seis adaptadores
AST previstos del loader (tipos, scopes, expresiones, transitivos, collectors y
visibilidad). Ya usan visitantes; no se retiran las referencias ni se certifica
todo el comportamiento del loader. Helpers de política, bucles raíz y grafo de
módulos de flatten no se sustituyen mecánicamente por un walker. Los archivos de
producción de ese bloque están intactos en este incremento.

La reconciliación de gramática continúa por familias, manteniendo una sola EBNF
viva y la histórica v2.5 congelada. **Parser, lexer y formatter de producción no
cambian**. Antes de extender la EBNF se ejecutaron 36 fuentes nuevas en ellos:
24 aceptadas con ida/vuelta/idempotencia y 12 rechazadas con códigos esperados.
No se relajaron errores ni se añadieron exenciones/normalizaciones de formatter.

- EBNF ampliada para const tipada, enum, struct genérico/con cotas, rasgo/trait,
  impl, tipos asociados y receptores. Se respeta el lookahead del primer parámetro
  de método y el carácter contextual de este/self/yo. tipo no tiene alias type.
- Corpus **107 (79 aceptados/28 rechazados)**, **99 ante EBNF (72/27)**,
  **8 parser-only (7/1)** y formatter **79/79**. Dos receptores existentes se
  reclasifican sin cambiar fuentes ni expectativas. No son 38 tests Rust nuevos.
- Inventario de **56 métodos parse/parse_* en 20 familias**, con reglas/casos y
  límites. Cuatro tests guardan firmas, enlaces y cambio sintético; no es cobertura
  ejecutada de líneas/ramas ni una gramática integral certificada.
- Tres mutaciones de EBNF ensayadas en memoria: sin tipo de const (4 casos), sin
  genéricos de struct (3), sin receptor nominal (12), detectadas sin tocar originales.
- Final: **252 Rust PASS (161 frontend + 91 sema), 17 Python**; no tests Rust de
  harness nuevos, sí cinco tests Python. Se repiten diferenciales del loader y
  visibilidad sin diferencias y con ambos oráculos intactos; cuatro mutaciones
  estructurales automatizadas detectadas.
- Runner de cinco etapas exige cuatro informes frontend recién generados más el
  verificador de loader con sus 13 y dos guardas. Job CI existente integra la
  batería; no hay ejecución remota acreditada.
- Fmt/separación/Clippy frontend y sema-lib estrictos exit 0. Sema all-targets
  mantiene los 30 dead_code previos de VM; resto revisado con excepción explícita
  del comando. Sin supresión de código/configuración.

**Fase 1b abierta.** Siguiente: patrones/control (if-let, guard-let, match),
desestructuración y tipos/contextos pendientes. Continúan interpolación,
consulta/comprensión, defer/superficie restringida y la reconciliación léxica,
incluido >> contextual. La clasificación no bendice todas las rarezas del parser.
Después siguen can_assign/unificación, fixpoint y VCS/CI real. Sin C0, inferencia,
transferencia, ediciones ni sintaxis nueva; sin workspace completo, nueva matriz
multibackend, sanitizadores, benchmarks, fixpoint, CI remoto, commit/PR/release/
sellado ni subida a Drive.

Detalle y evidencia:
[reporte de declaraciones y balance](reporte-gramatica-declaraciones.md) y
[resultados-gramatica-declaraciones/README.md](resultados-gramatica-declaraciones/README.md).


---

## 23. Estado vigente — base 3.102.9, diagnóstico de patrones/control bloqueado

**[lectura + ejecución local]** Continúa §22 sin nueva versión validada. Se
añaden 37 fuentes parser-only y tres pruebas Rust AST antes de ampliar EBNF.
Los 107 casos previos conservan fuentes, expectativas y ámbito. Gramáticas,
lexer/parser/formatter de producción, loaders y ambas referencias intactos.

- Corpus: 144 observaciones, 107 sin errores y 37 rechazadas; 45 parser-only.
  EBNF anterior 99/99, sin ampliación/reclasificación. No son 37 tests nuevos.
- Formatter: **105/107; dos pérdidas AST** de `Some([])` a `None` al eliminar
  `sino {}` en If e IfLet. El agregado estricto falla, sin exenciones, cambios
  de normalización ni tests ignorados.
- Tres negativos exploratorios nuevos no producen diagnóstico: el parser
  devuelve AST vacío al faltar bloques. Se registra la aceptación parcial y
  una prueba comprueba esa omisión; no se aprueba la sintaxis ni se cambian
  rechazos previos. La hipótesis inicial y su corrección quedan en evidencia.
- Nueva prueba AST separa valor/alternativas de match de BitOr en selector y
  guarda; otra distingue else ausente/presente vacío. No se certifican
  exhaustividad, tipos, bindings ni divergencia de guard-let.
- Frontend **163 PASS, 1 FAIL, 0 ignoradas**; Python 17 PASS; fmt y Clippy
  frontend all-targets estrictos exit 0. Runner de diagnóstico exit 1 real.
  No se repiten sema, loader, mutaciones ni otras matrices aquí; sus cifras
  históricas no se suman al resultado actual.

**Árbol de trabajo en rojo; fase 1b abierta.** Siguiente: corrección explícita y
separada del formatter para preservar else vacío; diagnóstico/recuperación de
bloques ausentes en otro cambio. Después revalidar y ampliar EBNF contextual de
patrones (el `|` de match no es BitOr, incluso dentro de agrupaciones). No se
publica 3.102.10 ni se declara estabilizado este árbol. Continúan pendientes
desestructuración, tipos/léxico contextual, can_assign/unificación, fixpoint y
VCS/CI real. Sin producción corregida ocultamente, C0, inferencia, transferencia,
sintaxis nueva, commit/CI remoto/release ni subida a Drive.

Detalle y evidencia:
[diagnóstico de patrones/control](reporte-gramatica-patrones.md) y
[resultados-gramatica-patrones/README.md](resultados-gramatica-patrones/README.md).


---

## 24. Estado vigente — 3.102.10: dos bloqueos de control corregidos

**[lectura + ejecución local]** Continúa §23. El diagnóstico rojo queda conservado
como fotografía histórica; el árbol actual pasa la red acotada sin exenciones.
Dos cambios de producción separados: formatter If/IfLet conserva Some([]) y no
inventa else ausente; parse_block emite E017 ante llave inicial ausente, sin cambiar
consumo ni synchronize. E017 ya se usaba para apertura en try/catch. Sin nueva
sintaxis ni normalización AST adicional; EBNF mantenida/histórica intactas.

- Pruebas antes de producción; etapa intermedia sólo formatter mantiene los 144
  registros completos del parser idénticos. Matriz de ramas vacías: 28/44 fallaban
  antes, 44/44 pasan después; también se corrigen los dos casos del corpus.
- Final: 144 AST con spans/tokens y contadores suprimidos iguales; 140 registros
  completos iguales. Cuatro cambios exactos de diagnóstico: los tres controles
  silenciosos y `retorno_lambda_d`, rechazo previo afectado por deduplicación.
  Se revisa y prueba su vector completo, no se finge igualdad de diagnósticos.
- Tres fuentes se conservan byte por byte y pasan de aceptación parcial a rechazo
  E017, con traslado a rechazar/ y nombres claros. Ningún otro contrato de
  aceptación/ámbito cambia; los 107 de la base validada .9 siguen iguales.
- Corpus 144 (104/40), formatter 104/104 sin exenciones; EBNF 99/99 sin ampliar;
  45 parser-only (32/13). Cinco tests Rust nuevos, no docenas: una matriz formatter,
  snapshot completo y tres tests de contratos (20 recuperación, 9 EOF, 1 lambda).
  La caracterización anterior de silencio se sustituye por rechazo. La matriz
  conserva también recuperación parcial/E012 de lambda-inicializador.
- Final local: **260 Rust PASS = 169 frontend + 91 sema**, sin fallos/ignoradas;
  **17 Python PASS**. Runner mantiene cinco etapas y exige diez informes frontend
  frescos más los trece del loader y ambas guardas. Diferenciales sin diferencias;
  las dos referencias y manifests siguen intactos. Cuatro mutaciones estructurales
  y tres regresiones de control detectadas, estas últimas por fallos de aserción
  en copia aislada, con restauración sana y originales intactos.
- Fmt/separación/Clippy frontend all-targets y sema-lib estrictos exit 0.
  Clippy sema all-targets estricto mantiene exactamente los 30 dead_code previos
  de VM, no se marca aprobado; resto probado con `-A dead_code` sólo en comando.

**Fase 1b abierta.** Siguiente: retomar EBNF de if-let, guard-let y match, con OR,
guardas, rangos y límites de brazos; después desestructuración/tipos y léxico
contextual. Los 56 métodos/20 familias siguen siendo inventario, no cobertura
integral ejecutada. Continúan can_assign/unificación, fixpoint y VCS/CI real.
Sin C0, inferencia, transferencia, ediciones, nueva sintaxis, workspace completo,
nueva matriz multibackend, fixpoint, CI remoto, commit/PR/release estable, sellado
ni subida a Drive.

Detalle y evidencia:
[correcciones de control](reporte-correccion-control.md) y
[resultados-correccion-control/README.md](resultados-correccion-control/README.md).


---

## 25. Estado vigente — 3.102.11: EBNF acotada de patrones/control

**[lectura + ejecución local]** Continúa §24. Se retoma conciliación EBNF de if-let,
guard-let y match sin cambiar ningún archivo de producción de lexer/parser/AST/
formatter/walkers/loader. Histórica EBNF y ambas referencias/manifests intactos.

- Primero, 16 fuentes nuevas (8 positivas/8 negativas) pasan en Rust/formatter.
  Cuatro tests Python independientes fallan sobre la EBNF previa mientras sus
  99 casos siguen pasando. Después se amplía sólo la EBNF mantenida.
- Jerarquía recursiva sin BitOr para patrones, no expression ingenua que absorba
  OR. Se excluye pipe también en agrupación/constructor/lista/campo. Selector,
  guarda y cuerpo conservan expression ordinaria; cuerpos secuenciales y bloques
  explícitos, match vacío y defecto opcional exclusivamente final.
- Patrones acotados incluyen constructores, estructura sin genéricos, lista y
  tupla de dos o más. Rust sigue usando Expr, no Pattern nuevo. Binding válido
  `(a | b)` queda parser-only; no se convierte en rechazo. Tuplas unitarias y
  expresiones de patrón más amplias/genéricos/contextos siguen pendientes. Sin
  certificar exhaustividad, tipos, bindings ni divergencia de guard-let.
- Corpus 160 (112/48), EBNF 154 (107/47), seis parser-only (5/1), formatter
  112/112 sin exenciones. Treinta y nueve casos previos cambian sólo de ámbito;
  los 16 nuevos pasan también a subset, no son 55 fuentes nuevas. Inventario
  56 métodos/20 familias actualizado; patrones partial-subset, no cobertura
  ejecutada ni gramática integral certificada.
- Los 160 registros completos (AST con spans/tokens/léxico/diagnósticos/suprimidos)
  y 112 observaciones formatter son idénticos baseline/final. También son iguales
  los 144 registros/104 formatter anteriores de 3.102.10. Dos tests Rust nuevos
  manuales de AST; cuatro Python nuevos. No se cuentan repeticiones como tests.
- Final **262 Rust PASS = 171 frontend + 91 sema**, sin fallos/ignoradas;
  **21 Python PASS**. Runner de cinco etapas exige doce informes frontend frescos
  y conserva trece del loader/dos guardas. Diferenciales sin diferencias, cuatro
  mutaciones estructurales detectadas; cinco mutaciones EBNF en memoria detectadas
  por 7/4/4/2/1 casos, sin errores del reconocedor ni edición de originales.
- Fmt/separación/Clippy frontend all-targets y sema-lib estrictos exit 0. Sema
  all-targets estricto mantiene exactamente los 30 dead_code previos de VM; resto
  comprobado con excepción explícita sólo en comando, sin supresión de proyecto.

**Fase 1b abierta.** Siguiente: desestructuración y tipos/léxico contextual,
con límites pendientes de patrones visibles. Continúan can_assign/unificación,
fixpoint y VCS/CI real. Sin C0, inferencia, transferencia, ediciones, sintaxis
nueva, workspace completo, nueva matriz multibackend, fixpoint, CI remoto,
commit/PR/release estable, sellado ni subida a Drive.

Detalle y evidencia:
[EBNF de control](reporte-ebnf-control.md) y
[resultados-ebnf-control/README.md](resultados-ebnf-control/README.md).


---

## 26. Estado vigente — 3.102.12: desestructuración y tuplas valor

**[lectura + ejecución local]** Continúa §25 por una familia acotada, sin cambiar
producción de lexer/parser/AST/formatter/walkers/loader, referencias o EBNF histórica.
La EBNF mantenida distingue declaración (tipo/sea/let por destino salvo _ desnudo
en cola) y reasignación de IDENT simples. tuple_expr ordinaria de dos o más con
anidación/coma final; no se reutiliza en patrones sin BitOr ni se añade tipo de tupla.
Único ajuste de reconocedor: _ contextual sigue IDENT, sin cambiar lexer Rust.

- Primero, 22 fuentes nuevas (12/10) y dos contratos AST pasan sobre implementación
  intacta; cuatro tests Python nuevos fallan sobre reglas anteriores. Después se
  amplía EBNF. Dos casos previos y los 22 nuevos cambian a subset; no se cambia
  fuente/aceptación/códigos anteriores. Decl/Stmt, orden/nombres, None/Some(Infer),
  _ y tupla anidada tienen aserciones manuales; sin certificación semántica de descarte.
- Corpus 182 (124/58), EBNF 178 (120/58), formatter 124/124 sin exenciones; cuatro
  parser-only aceptados: tipos anidados, comprensión, consulta y binding `(a | b)`.
  Los 182 registros completos AST con spans/tokens/léxico/diagnósticos/suprimidos y
  124 formatter son idénticos baseline/final; los 160/112 previos también coinciden
  con 3.102.11. Inventario 56 métodos/20 familias, no cobertura ejecutada/integral.
- Final: **264 Rust PASS = 173 frontend + 91 sema**, sin fallos/ignoradas;
  **25 Python PASS**. Dos tests Rust y cuatro Python nuevos; fuentes y repeticiones
  no se suman como tests. Cinco mutaciones en memoria detectadas por 2/2/4/1/3 casos,
  sin errores del reconocedor ni escritura de originales. Cuatro estructurales
  repetidas; runner exige catorce informes frontend frescos y trece del loader/dos
  guardas. Diferenciales sin diferencias, ambas referencias y manifests intactos.
- Fmt/separación/Clippy frontend all-targets y sema-lib estrictos exit 0. Sema
  all-targets estricto mantiene exactamente los 30 dead_code previos de VM; resto
  comprobado con excepción explícita sólo en otro comando, sin supresión de proyecto.
- Se repusieron 15 artefactos loader 3.102.11 desde su respaldo entregado verificando
  los 85 hashes previos, sin regenerar el log. La ausencia histórica 3.102.10 sigue
  declarada. Evidencia actual también con archivo lossless verificable/restaurable.

**Fase 1b abierta.** Siguiente tipos y léxico contextual, incluido >>, con casos
antes de reglas. Tuplas unitarias/vacías/tipos de tupla, arrays C tras nombre,
patrones más amplios, comprensión/consulta e interpolación siguen pendientes.
Después can_assign/unificación, fixpoint y VCS/CI real. Sin C0, inferencia,
transferencia, ediciones, sintaxis nueva, gramática integral, workspace completo,
nueva matriz multibackend, fixpoint, CI remoto, commit/PR/release estable, sellado
ni subida a Drive.

Detalle y evidencia:
[desestructuración contrastada](reporte-ebnf-desestructuracion.md) y
[resultados-ebnf-desestructuracion/README.md](resultados-ebnf-desestructuracion/README.md).


---

## 27. Estado vigente — 3.102.13: corrección previa de cierres de tipos

**[lectura + ejecución local]** Se empezó tipos/léxico contextual desde §26.
El baseline con 24 fuentes nuevas (16/8) encontró dos fallos reales de ida/vuelta:
el formatter emite Resultado anidado balanceado con >> pero el lookahead no cuenta
ShiftRight. Se mantiene el rojo y se corrige primero ese helper, no la EBNF:
rama de dos cierres sólo con profundidad >=2, rechazo de sobrante. No se cambian
lexer, parse_type/pending_greater, AST, formatter, walkers, loader o referencias.

- Corpus 206 (140/66), EBNF anterior 178 (120/58), parser-only 28 (20/8), formatter
  140/140 sin exenciones. Nuevas fuentes siguen parser-only. Cero cambios a fuentes,
  expectativas o scopes anteriores. Gramática histórica/mantenida y reconocedor
  intactos; cuatro Python propuestos TYPE_CLOSE se conservan pendientes, no verdes.
- Los 206 registros completos del parser originales son exactos baseline/final,
  incluidos los 182 previos. Formatter: 138 observaciones completas exactas, dos
  reparseos corregidos sin cambiar texto emitido. Las 124 previas exactas y los
  178 resultados EBNF previos exactos. No equivalencia universal tras corregir:
  el comportamiento cambiado se ve en las salidas capitalizadas del formatter.
- **269 Rust PASS = 178 frontend + 91 sema**, sin fallos/ignoradas; **25 Python**
  activos. Cinco tests Rust nuevos (cuatro parser/uno formatter), no 24 ni suma de
  repeticiones. Contrato formatter 6/6 (dos fallaban). Diecinueve informes frontend
  frescos, trece loader/dos guardas; ambas referencias/manifests intactos y
  diferenciales sin diferencias. Cuatro mutaciones estructurales previas y dos
  nuevas del helper detectadas; controles restaurados, hash intacto, no errores
  de compilación contados como detecciones. Inventario 56 métodos/20 familias,
  no cobertura ejecutada ni certificación integral.
- Fmt/separación/Clippy frontend all-targets y sema-lib estrictos exit 0; sema
  all-targets estricto conserva exactamente los 30 dead_code de VM. Resto con
  excepción explícita en otro comando, no supresión de proyecto ni Clippy aprobado.
- Sonda y tests manuales guardan anomalías no corregidas: cierre pendiente puede
  escapar de una declaración y un retorno silencioso puede producir AST vacío
  sin errores. No se presentan como sintaxis válida ni descarte/tipos certificados.
- Se repusieron 15 artefactos loader 3.102.12 desde su archivo entregado verificando
  los 87 hashes previos, sin regenerar el log. La ausencia 3.102.10 sigue declarada;
  evidencia actual también respaldada lossless por hash.

**Fase 1b abierta.** Siguiente: anomalías de cierre pendiente/retorno silencioso
antes de terminal contextual EBNF. Tipos de función/tupla, genéricos IDENT,
sufijo ?, aliases/arrays C, patrones amplios, comprensión/consulta e interpolación
siguen pendientes; después can_assign/unificación, fixpoint y VCS/CI real.
Sin C0/inferencia/transferencia/ediciones, sintaxis nueva, gramática integral,
workspace completo, nueva matriz multibackend, fixpoint, CI remoto, commit/PR,
release estable, sellado ni subida a Drive.

[Informe](reporte-correccion-tipos.md) ·
[Evidencia](resultados-ebnf-tipos/README.md).


---

## 28. Estado vigente — 3.102.14: cierres posicionales y tipo ausente

**[lectura + ejecución local]** Continúa §27 resolviendo primero las anomalías
fotografiadas. Se elimina pending_greater del parser; eat_type_greater materializa
dos Greater en su copia privada al consumir >> como cierre y deja el segundo
inmediato con span propio. Default parse_type emite E021 de tipo ausente antes de
None. Lexer/shifts ordinarios, AST/formatter/walkers/loader productivo, referencias,
gramáticas y reconocedor Python intactos. No rendimiento universal demostrado.

- Baseline previo conservado. Tres tests manuales deseados ejecutables rojos antes
  de producción; un intento previo no compilable se conserva y no cuenta. Cuarto
  test ejecutado en aislamiento contra parser original fija pertenencia exterior
  de ? tras >>, igual a > >. Contrato anterior de anomalías pasa explícitamente a
  rechazo, mismas fuentes, no test nuevo. Veinte fixtures nuevos (8/12), todos
  parser-only; doce negativas antes silenciosas, ahora diagnosticadas.
- Final **273 Rust PASS = 182 frontend + 91 sema**, sin fallos/ignoradas; **25 Python**
  activos. Cuatro tests Rust nuevos, no suma de fuentes/repeticiones. Corpus 226
  (148/78), EBNF anterior 178 (120/58), parser-only 48 (28/20), formatter 148/148
  sin exenciones ni normalización nueva. Los 206 snapshots completos anteriores
  exactos; 214 actuales exactos, doce nuevos negativos cambiados y enumerados.
  Léxico 226 y formatter 148 completos exactos, incluidos los 140 formatter previos.
- Tres contratos manuales anteriores exactos; dos fuentes manuales inválidas de
  límites cambian AST/códigos y la compacta de sufijo cambia tipo, declarado sin
  equivalencia universal. Diagnósticos completos nuevos exigen orden/span/texto/
  sugerencia, cero suprimidos y recuperación a imprimir(99) sin escape de cierres.
- Primera suite final descubre un test histórico de firma silenciosa del loader:
  ahora Parse/E021 en ambas rutas. Fallo conservado; se actualiza sólo test con
  detalle exacto, no producción/referencias/hashes. Doce informes previos exactos;
  memoria cambia sólo ese caso, sin diferencias entre rutas. Trece informes/dos
  guardas/91 sema pasan. Loader comparte parser: no es oráculo de corrección del
  parser, contrastada por contratos manuales independientes.
- Runner exige 23 informes frontend frescos. Tres regresiones temporales detectadas
  (perder segunda mitad, quitar E021, span incorrecto), finally/hashes y tres
  controles restaurados; cuatro estructurales previas repetidas. Inventario de
  56 métodos/20 familias no es cobertura ejecutada/certificación integral.
- Fmt/separación/Clippy frontend all-targets y sema-lib estrictos exit 0; sema
  all-targets estricto conserva mismos 30 dead_code VM. Resto con excepción explícita
  en otro comando, sin supresión de proyecto ni presentar el bloqueo como aprobado.
- 777 hashes base y 105 de evidencia 3.102.13 verificados; loader ya íntegro, sin
  necesidad de reposición ni regeneración histórica. Ausencia 3.102.10 sigue
  declarada; evidencia actual archivada lossless por hash.

**Fase 1b abierta.** Siguiente TYPE_CLOSE/EBNF contextual con consumo completo,
sin dividir shifts ordinarios. No se proclama todo retorno silencioso/consumo/
recuperación/tipo resuelto. Siguen otros tipos/contextos y patrones, comprensión/
consulta e interpolación; después can_assign/unificación, fixpoint y VCS/CI real.
Sin C0/inferencia/transferencia/ediciones, nueva sintaxis diseñada, gramática
integral, workspace completo, nueva matriz multibackend, fixpoint, CI remoto,
commit/PR/release estable/sellado ni subida a Drive.

[Informe](reporte-cierres-pendientes.md) ·
[Evidencia](resultados-cierres-pendientes/README.md).


---

## 29. Estado vigente — 3.102.15: TYPE_CLOSE independiente

**[lectura + ejecución local]** Tras §28 se amplía sólo EBNF/reconocedor de pruebas:
los tres contenedores builtin usan TYPE_CLOSE. >> sigue token máximo y shift;
TYPE_CLOSE consume mitades con cursor posicional/paridad en memo. Una mitad exige
otro TYPE_CLOSE, no literal/categoría ordinaria ni EOF. Subconjunto balanceado,
no todos los contextos Rust de medio cierre tras cast. Producción y tests Rust,
referencias/manifests intactos; no todo parse_type, sufijos ?, genéricos IDENT,
tipos función/tupla ni aliases nuevos.

- Cuatro Python propuestos 3.102.13 activados sin modificar y cuatro nuevos;
  rojo previo por terminal inexistente conservado, no rechazo válido. Final
  **33 Python PASS; 273 Rust = 182 frontend + 91 sema**, cero fallos/ignoradas,
  sin nuevos tests Rust ni suma de repeticiones. Matriz sintética 63 variantes,
  189 evaluaciones/75 fuentes únicas, no corpus Rust ni tests adicionales.
- Diez fuentes nuevas (6/4) contrastadas parser/formatter antes de reglas, como
  parser-only. 43 anteriores + diez nuevas reclasificadas a subset sin cambiar
  fuentes/aceptación/códigos/ida-vuelta anteriores. Corpus 236 (154/82), EBNF 231
  (149/82), formatter 154/154 sin exenciones. Cinco parser-only aceptados:
  comprensión, consulta, binding OR agrupado, llamada genérica y sufijo opcional.
- Los 236 snapshots completos parser y 154 formatter son exactos baseline nuevo/
  final; 178 resultados EBNF previos exactos, nueve contratos manuales y trece
  informes loader exactos. Seis regresiones en memoria detectadas por 26/1/6/1/1/5
  diferencias, dos centinelas de gramática pequeña; sin errores del reconocedor
  como detección ni escritura de originales. Cuatro estructurales previas repetidas.
- Runner exige 24 informes frontend frescos, trece loader/dos guardas. Inventario
  56 métodos/20 familias es enlace/límites, no cobertura ejecutada/integral.
  Fmt/separación/Clippy frontend all-targets y sema-lib estrictos exit 0; sema
  all-targets estricto conserva mismos 30 dead_code VM, resto con excepción
  explícita en otro comando. No se presenta bloqueo como aprobado.
- **Evidencia 3.102.14 incompleta:** de 145 entradas, 83 presentes intactas y 62
  ausentes fuera del respaldo loader. Se repusieron 35 desde bytes existentes
  idénticos; quedan 27 ausentes/118 intactos. Sin fabricar logs ni cambiar manifiesto.
  Fuentes base sí verificadas (800 hashes). Comparación principal usa baseline
  nuevo identificado; histórico adicional sólo 206/140 baseline preservados,
  no finales ausentes. Respaldo completo actual con hash/restaurador, además de
  loader; la ausencia 3.102.10 sigue declarada y no se oculta.

**Fase 1b abierta.** Siguientes sufijos opcionales/contextos o genéricos IDENT con
pruebas previas; persisten otros tipos, patrones, comprensión/consulta/interpolación;
después can_assign/unificación, fixpoint y VCS/CI real. Sin C0/inferencia/transferencia/
ediciones, sintaxis diseñada nueva, gramática integral, workspace completo, nueva
matriz multibackend, fixpoint/CI remoto/commit/PR/release estable/sellado/Drive.

[Informe](reporte-ebnf-type-close.md) ·
[Evidencia](resultados-ebnf-type-close/README.md).


---

## 30. Estado vigente — 3.102.16: opcionales builtin y avidez

**[lectura + ejecución local]** Continúa §29 por sufijos opcionales. optional_atom
factoriza bases builtin; TYPE_SUFFIX consume recorrido máximo de cero o más ? sin
retroceso. No presta ? al ternario tras cast sin agrupar, no fragmenta ?: o ?. ni
salta media unidad pendiente de >>. Prefijos llaman type recursivo; IDENT? difiere
por contexto Rust y sigue fuera, igual que otros tipos/acceso seguro en EBNF.
Producción intacta; no inferencia/semántica de Opcion certificada por aceptación.

- Sonda previa 22 fuentes. Veinticuatro fixtures nuevos (16/8), primero parser-only,
  pasan parser/formatter antes de reglas; dos tests Rust manuales AST también.
  Cuatro Python rojos previos (2 fallos/2 errores), 231 EBNF anteriores verdes.
  Un caso anterior y las 24 nuevas reclasificados; sin cambiar fuentes/expectativas/
  códigos/ida-vuelta previos. Contratos fijan niveles Opcion/Lista, wrapper prestado,
  Cast/Ternary/Elvis y Question/QuestionColon/QuestionDot, no acceso seguro EBNF.
- Final **275 Rust = 184 frontend + 91 sema PASS**, cero fallos/ignoradas, dos tests
  nuevos; **37 Python**, cuatro nuevos. Corpus 260 (170/90), EBNF 256 (166/90),
  formatter 170/170 sin exenciones. Los 260 registros completos parser y 170
  formatter exactos antes/después; 236/154 anteriores coinciden con 3.102.15.
  Once contratos manuales, 231 resultados EBNF previos y trece informes loader
  exactos. Cuatro parser-only aceptados: comprensión, consulta, binding OR agrupado,
  llamada genérica; no se convierten a rechazos para una falsa concordancia.
- Matriz sintética 64 variantes/fuentes únicas, no nuevos tests/corpus Rust.
  Runner exige 27 informes frontend frescos, trece loader/dos guardas. Seis
  mutaciones en memoria detectadas por 16/1/3/3/35/1 diferencias, centinelas concretos,
  cero errores del reconocedor como detección y hashes intactos. Cuatro estructurales
  previas repetidas; referencias/manifests intactos. Inventario 56 métodos/20
  familias es enlaces/límites, no cobertura ejecutada ni gramática integral.
- Fmt/separación/Clippy frontend all-targets y sema-lib estrictos exit 0; sema
  all-targets estricto conserva mismos 30 dead_code VM, resto con excepción
  explícita sólo en otro comando, no bloqueo presentado como aprobado.
- 814 hashes fuente base y 112 hashes evidencia 3.102.15 verificados: respaldo
  completo repuso 67 archivos ausentes byte por byte, sin regenerar logs. Actual
  también con respaldo completo/restauración en copia/rechazo de corrupción.
  Brechas históricas declaradas 3.102.14 (27 en aquel análisis) y 3.102.10 siguen
  explícitas; no se reparan inventando logs/manifiestos ni por recuperar 3.102.15.

**Fase 1b abierta.** Siguiente IDENT/genéricos/contexto con pruebas antes de reglas;
quedan otros tipos/patrones, comprensión/consulta/interpolación; después can_assign/
unificación, fixpoint y VCS/CI real. Sin gramática integral, C0/inferencia/transferencia/
ediciones, sintaxis diseñada nueva, workspace completo, nueva matriz multibackend,
fixpoint/CI remoto/commit/PR/release estable/sellado/Drive.

[Informe](reporte-ebnf-opcionales.md) ·
[Evidencia](resultados-ebnf-opcionales/README.md).


---

## 31. Estado vigente — 3.102.17: IDENT/genéricos antes de reglas

**[lectura + ejecución local]** Se caracteriza el siguiente límite de §30 sin
cambiar producción, EBNF mantenida o reconocedor. Cuarenta fuentes (23/17) y cuatro
tests Rust manuales distinguen nominal?, declaración/firma/campo/método, T en
cuerpo pero no firma, fin de ámbito, llamada/inicializador frente a comparación,
y cierres compactos/espaciados sin mutar los tokens del llamador.

Se registra una anomalía no corregida: especialización builtin sin llamada consume
argumentos y devuelve sólo Ident; la forma con IDENT se rechaza y conserva contador
suprimido. No se promueve la anomalía a sintaxis/semántica certificada. Formatter
compara el AST devuelto por parser, no conservación universal de tokens.

Final local 279 Rust PASS = 188 frontend + 91 sema, cuatro nuevos, cero fallos/
ignoradas; 37 Python gramática + cuatro nuevos de higiene. Corpus 300 (193/107),
EBNF 256 (166/90) sin ampliación; formatter 193/193 sin exenciones. Las 40 nuevas
se mantienen primero parser-only: 44 (27/17). El aumento es caracterización,
no reclasificación/regresión de ámbito anterior. Los 260 registros completos
parser/170 formatter/256 EBNF anteriores exactos, nueve contrato-* y dos matrices
previos y trece loader exactos. Referencias y 94 archivos Rust anteriores intactos;
runner exige 31 informes frontend, cinco etapas; cuatro mutaciones previas detectadas.
Calidad aprobada salvo mismos 30 dead_code VM del sema all-targets estricto,
exit 101/no aprobado; excepción sólo en otro comando, no proyecto.

**Nueva política del usuario:** evidencia/paquetes/resultados externos. Antes de
borrar se respalda en Drive el estado anterior, 5270 miembros/65193885 bytes,
verificados localmente por hash y remotamente por tamaño/MD5. Se retiran 36
carpetas resultados-* y entregas, no fixtures/config/fuentes/docs mantenidos.
Se añade guarda no destructiva y cuatro tests; evidencia y fuentes actuales
se respaldan por separado con manifiestos y metadatos remotos verificados.
Los enlaces históricos a resultados-* se resuelven en el archivo externo; las
brechas declaradas 3.102.14/3.102.10 no se reparan inventando logs o manifiestos.

**Fase 1b abierta.** Siguiente frontera EBNF contextual IDENT/genéricos y revisión
explícita de la anomalía de especialización, con contratos anteriores a reglas.
Después otros tipos/patrones, comprensión/consulta/interpolación, can_assign/
unificación, fixpoint y VCS/CI real. Sin gramática integral/C0/inferencia/transferencia/
ediciones, sintaxis diseñada nueva, workspace completo, nueva matriz multibackend,
fixpoint/CI remoto/commit/PR/release estable/sellado. Sí respaldos Drive.

[Informe](reporte-ident-genericos.md) · [Respaldos](RESPALDOS.md).
