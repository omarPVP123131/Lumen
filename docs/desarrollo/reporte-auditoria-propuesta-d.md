# LÚMEN 3.102.1 — Resultados de contraste de la auditoría de Propuesta D

**Estado: verificación técnica ejecutada; no implementación de D1, D2 ni D3.** Se contrastó la auditoría recibida con las fuentes y con programas reales. Este informe no declara completada la Fase 1 ni aprueba una reforma incompatible por acumulación de recomendaciones.

[Índice de evidencias y reproducción](resultados-auditoria-d/README.md) · [Sondeos principales](resultados-auditoria-d/ejecucion.json) · [Sondeos adicionales](resultados-auditoria-d/adicionales/ejecucion.json).

## 1. Resultado ejecutivo

**La dirección de separar D1/D2/D3 es razonable, pero la base técnica de D2 necesita corregirse antes de implementarla.**

1. **Los genéricos existentes ejecutan identidad y acceso a listas en los cinco modos probados.** También pasa una identidad con 256 llamadas de tipos enteros/decimales y registro de compilación JIT.
2. **La aritmética genérica no pasa `check`:** `T + T` y `A + B` producen E035 aunque se invoquen con números. La equivalencia «parámetro omitido = genérico actual» no basta para la inferencia prometida.
3. **Hay huecos actuales en la comprobación de retornos:** se acepta una función declarada entera que retorna texto, tanto genérica como no genérica. También se acepta una función entera cuya ruta termina sin devolver un valor. No deben heredarse como comportamiento de D2.
4. **Un `retornar 7` en `main` o `principal` termina con código de proceso 0 en los cinco modos probados.** La propagación de ese entero es una capacidad pendiente, no una propiedad actual.
5. **Sí existe un runner diferencial de cinco motores:** `scripts/fuzz_diferencial.py`. Se ejecutaron dos semillas y ambas coinciden. Además, el CI existente contiene pruebas con oráculos por motor. Falta ampliar y consolidar cobertura de D, no crear toda la paridad desde cero.
6. **Código superior + `main` y código superior + `principal` no son equivalentes hoy:** con `main` se imprime también su marcador; con `principal` sólo se ejecuta el código superior en los casos medidos.
7. **No se tocaron las fuentes del compilador:** 512 archivos de código/configuración contrastados con su estado inicial y con el manifiesto 0014, sin diferencias. VERSION sigue en **3.102.1** y el ZIP sellado conserva su SHA-256.

**Recomendación:** conservar la sintaxis breve elegida, pero diseñar D2 alrededor de restricciones reales y comprobación de retornos; no anunciar que sale «por construcción» de los genéricos existentes ni que no afectará al IR o los motores sin pruebas adicionales.

## 2. Qué se ejecutó

Entorno local Linux x86_64; Rust 1.100.0, Clang 19.1.7. CLI reconstruido desde las fuentes, sin modificar `Cargo.lock`, con `cargo build --locked -p lumen-cli`, un trabajo y sin información de depuración. [Entorno completo y hash del CLI](resultados-auditoria-d/entorno.json).

Al empezar no estaban los binarios ni toolchains de las cachés históricas. Se instaló Rust en caché y Clang 19 en el entorno. El primer intento de instalación de Rust falló por un `TMPDIR` inexistente; se creó el directorio y se repitió la preparación. No se cuenta ese fallo como fallo del compilador.

| Comprobación | Resultado observado | Límite |
|---|---|---|
| Construcción del CLI actual | Correcta | Debug sin símbolos; no publicación release. |
| Lexer, parser y sema | **215 PASS, 0 FAIL, 0 ignorados** | 12 resúmenes de Cargo, incluidos 3 doctest groups vacíos; no todo el workspace. |
| Sondeos técnicos propios | **20 `check`: 14 aceptan y 6 rechazan** | Se estudian objetivos pendientes y comportamiento actual; no se debe convertir esta cifra en una nota de calidad. |
| Ejecución de los 14 casos aceptados | **70 ejecuciones = 14 × 5 modos**, todas coinciden entre modos | La coincidencia incluye comportamientos que contradicen el objetivo de D; paridad no implica corrección. |
| JIT caliente adicional | Salida esperada y registro de compilación de `identidad` | No demuestra que toda instrucción de todos los casos use código nativo sin fallback. |
| Regresión focalizada de memoria | **20 PASS = 4 casos × 5 modos** | Anotaciones heredadas, mutación local por valor, ámbitos y canales/hilos; sin sanitizadores nuevos. |
| Fuzz diferencial existente | **2 semillas × 5 modos, 0 semillas con diferencias** | Semillas 399001 y 399002; no fuzz prolongado ni prueba universal. |
| Robustez del front-end | **108 PASS, 0 FAIL** | Corpus acotado existente; no conformidad completa con EBNF. |

Modos: VM (`--no-jit`), VM/JIT (`--jit`), C, Cranelift (`--aot rust`) y LLVM (`--aot llvm`). La bandera JIT por sí sola no certifica compilación nativa de una función pequeña; por eso se añadió el caso caliente con logs.

No se suman estas cifras como si fueran una única cobertura independiente. Se conservaron comandos, fuentes de prueba, salidas, estados, tiempos y hashes donde los runners los producen. El runner diferencial elimina por defecto los artefactos de semillas exitosas; de esa pasada se conserva su resumen, la semilla y el generador reproducible, no sus logs por proceso.

## 3. Experimento decisivo para D2

### 3.1 Lo que sí funciona en los genéricos actuales

```lumen
funcion T identidad<T>(T x) {
    retornar x;
}

imprimir(identidad(7));
imprimir(identidad(2.5));
imprimir(identidad("hola"));
```

Salida en los cinco modos:

```text
7
2.5
hola
```

También pasa la versión con argumentos de tipo explícitos.

```lumen
funcion T primero<T>(lista<T> xs) {
    retornar xs[0];
}

imprimir(primero([7, 8]));
imprimir(primero(["hola", "otra"]));
```

Salida común: `7` y `hola`. `primero(42)` sí se rechaza con E041; llamar a una función con dos parámetros del mismo T pasando entero y texto también se rechaza.

### 3.2 Lo que impide reutilizarlos sin ampliación

```lumen
funcion T sumar<T>(T a, T b) {
    retornar a + b;
}

imprimir(sumar(10, 20));
imprimir(sumar(1.5, 2.5));
```

**Resultado real:** `check` termina con 1 y E035:

```text
Operador aritmético requiere números, no 'TypeVar("T")' y 'TypeVar("T")'
```

La versión con dos tipos independientes A/B también se rechaza con E035. No llegó a los backends: **no es un fallo de C, LLVM ni Cranelift**, sino una carencia del chequeo de operaciones dependientes de tipos.

Consecuencia para las decisiones 3 y 19 de la auditoría:

- Se puede investigar reutilizar representación de genéricos y sustitución de argumentos.
- Hay que añadir restricciones de operadores o comprobación del cuerpo con tipos resueltos, además de resolver resultados y ciclos.
- Un ejemplo de identidad válido no demuestra inferencia de `a + b`, campos, métodos o callbacks.
- La ausencia de nombres como `monomorph` en una búsqueda no demuestra que no haga falta bajar instancias, ni que los backends no requieran ajustes.
- Especializar desde sema también puede cambiar destinos de llamada, identidades de función, cachés y programas entregados al IR. «En sema» no equivale automáticamente a «sin impacto en IR».

**Estado de la condición previa de D2:** experimento realizado; resultado mixto, insuficiente para aceptar la hipótesis fuerte del documento.

### 3.3 Comprobación JIT caliente

La misma función `identidad<T>` se invoca 256 veces, alternando enteros y decimales desde un bucle. Las sumas esperadas son `8128` y `64`, obtenidas en los cinco modos.

Una pasada adicional con `LUMEN_JIT_LOG=1` registra:

```text
Hot function detected: 'identidad' (15 llamadas)
Tier-2 bucle nativo: 'identidad' (2 instrs)
```

La etiqueta «bucle nativo» es el texto que emite el motor, no una afirmación de que el cuerpo identidad contenga un bucle. [Log literal](resultados-auditoria-d/jit-caliente.json).

## 4. Retornos: hallazgos que deben bloquear una promesa de tipado estático completo

### 4.1 Retorno genérico incompatible aceptado

```lumen
funcion T incorrecto<T>(T x) {
    retornar "texto";
}

entero n = incorrecto(7);
imprimir(n);
```

`check` devuelve 0. Los cinco modos imprimen `texto` y terminan con 0. El contrato aparente indica entero para ese uso, pero el valor observado es texto.

### 4.2 No es un problema exclusivo de genéricos

```lumen
funcion entero incorrecto() {
    retornar "texto";
}

entero n = incorrecto();
imprimir(n);
```

Mismo resultado: aceptado, imprime `texto` en los cinco modos. No se encontró esta carencia sólo por deducción de `TypeVar`: se reprodujo sobre un resultado entero explícito.

### 4.3 Ruta sin retorno aceptada

```lumen
funcion entero precio(booleano descuento) {
    si descuento {
        retornar 80;
    }
}

imprimir(precio(falso));
```

Aceptado; imprime `void` en los cinco modos. D2 exige rechazarlo. Por tanto, la comprobación de retornos debe cubrir **compatibilidad con la firma y completitud de rutas**, no únicamente inferir un tipo mirando los `retornar` que existan.

### Consecuencia

Estos casos son **hallazgos del compilador actual**, no regresiones introducidas por esta entrega: no se modificaron sus fuentes. Deben convertirse en regresiones negativas al corregirse; hoy la suite existente puede pasar y aun así aceptarlos.

En código, `analyze_decl` recorre el cuerpo y resuelve la firma, mientras `Stmt::Return` analiza su expresión. El experimento demuestra que ese recorrido no está imponiendo los contratos anteriores. Véase `crates/lumen-sema/src/sema.rs`, función declarada desde la línea 1061 y retorno desde la 1496; la compatibilidad permisiva está en `can_assign`, desde la 4690.

## 5. Punto de entrada y código de proceso

| Fuente medida | stdout en los cinco modos | Código de proceso |
|---|---|---:|
| Sólo `principal`, imprime y `retornar 7` | `principal` | **0** |
| Sólo `main`, imprime y `retornar 7` | `main` | **0** |
| Código superior imprime `arriba` + `main` imprime y retorna 7 | `arriba`, luego `main` | **0** |
| Código superior imprime `arriba` + `principal` imprime y retorna 7 | **Sólo `arriba`** | **0** |

Hay dos trabajos distintos:

1. Propagar el resultado entero del punto de entrada al código del proceso.
2. Unificar o especificar la interacción del código superior con `main` y `principal`.

La observación encaja con `crates/lumen-ir/src/builder.rs`, desde la línea 261: el enganche final con código superior comprueba literalmente `contains_key("main")`.

La propuesta de que un punto de entrada sin resultado termine con éxito puede mantenerse como diseño, pero no debe darse por implementada la otra mitad —entero elegido por el programa—. Harán falta pruebas de ejecución normal, error, CLI y binario nativo. Los ejemplos de diseño siguen siendo propuestas.

## 6. Qué confirmo y qué corrijo de la auditoría recibida

| Afirmación | Resultado del contraste |
|---|---|
| Firmas antiguas, parámetros de ambas posiciones y centinela `Struct("Infer")` | **Confirmado por lectura.** `parse_function` línea 335, `parse_param` 1201, `parse_type` 3349; campos de AST con Type obligatorio. |
| AST sin variantes `Infer` y `Vacio`, lambda sin resultado anotado en el nodo | **Confirmado por lectura** en `ast.rs`. Un nodo dedicado es una solución recomendable; no es la única representación posible de una omisión. El centinela actual ya la representa de forma frágil en ciertas construcciones. |
| Omisiones no deben convertirse en `Numero` | **Confirmado como requisito de diseño**, no comportamiento actual. `parse_pipe_param` línea 2719 construye `Type::Numero`; `can_assign` lo describe como dinámico y acepta compatibilidad amplia. |
| Nueva firma sin tipos y `sea x: entero` aún no funcionan | **Reproducido.** E011 para la firma nueva; E012/E020 para la variable anotada. Son rechazos esperados de una propuesta no implementada. |
| `1 + 2 << 3` da 17 | **Reproducido en los cinco modos.** Cambiarlo a 24 exige transición explícita. |
| Sombreado en un bloque interno pendiente | **Resuelto para el caso acotado:** variable interna imprime 2 y exterior conserva 1, en los cinco modos. No cubre todas las interacciones con patrones y capturas. |
| Veinte códigos literales del parser, catorce ausentes en spec | **Confirmado por búsqueda reproducible.** [Lista exacta](resultados-auditoria-d/codigos-parser.json). No se prueban todos los diagnósticos ni su alcanzabilidad. |
| No se encontró runner diferencial de cinco motores | **Corregir:** existe `scripts/fuzz_diferencial.py`, compara stdout, stderr y código; las dos semillas ejecutadas pasan. No está llamado directamente por su nombre en el CI inspeccionado; allí sí hay runners de oráculos en cinco modos. |
| No existen pruebas entre motores | **No es correcto en términos generales.** Además del runner anterior, existen pruebas de memoria/red y evidencia 0014 de 105 ejecuciones (21 casos × 5 modos) ya documentadas. Lo pendiente es cobertura de D y un informe consolidado, no ausencia total de pruebas. |
| Oráculo de fuzz debe detectar pánicos | **Ya lo hace en el runner acotado:** exige exit 0/1, ausencia de timeout y ausencia de `panicked at` en stderr. Se ejecutaron sus 108 casos, todos pasan. Esto no prueba robustez universal. |
| Elegir autoalojado vivo por `self_compile.nv` | **Insuficiente:** ese archivo apunta a `compiler_v2.nv`, pero `scripts/verificar_fixpoint.sh` usa `compiler_v4.nv`. No archivé versiones basándome en una referencia aislada. |
| Política de bytecode inexistente en implementación | **Matizar:** `CHUNK_VERSION=7`, y el lector acepta exactamente 6 o 7 (`bytecode.rs`, líneas 2 y 470). La documentación debe describir esa política real; «rechazar mayores» no describe por sí solo el tratamiento de todos los formatos antiguos. |
| Sin visibilidad de módulos | **Matizar:** no se verificó una interfaz pública general, pero sí hay tratamiento específico de símbolos privados de módulos nativos oficiales en `loader.rs`. Evitar «todo nombre es siempre accesible» como afirmación absoluta. |
| Retirar pipes es barato porque hay un solo uso | **La ubicación importa:** el ejemplo de lambda real localizado está en `benchmarks/lumen/closures.nv`. Un regex amplio también encuentra OR de patrones, bits y comentarios. No usar el conteo bruto para retirar capacidades. |
| Genéricos implícitos garantizan paridad sin tocar motores | **No demostrado; experimento parcialmente contrario.** Identidad pasa, suma genérica no supera sema y los retornos incorrectos se aceptan. |

No se hizo una auditoría exhaustiva nueva de los dieciséis crates ni se confirmaron todas las cifras aproximadas de tamaños/unsafe del texto recibido. Lo no ejecutado sigue siendo observación o recomendación, no pasa automáticamente a «verificado» porque figure en ese texto.

## 7. Inventario reproducido y cautelas

Antes de generar los nuevos fixtures se contabilizaron **343 `.nv` vivos**: examples 276, stdlib 43, benchmarks 23 y tests 1. El total inicial de las zonas inventariadas es 2060. Coincide el número de archivos del documento recibido.

El regex de esta entrega cuenta líneas que parecen firmas antiguas, no declaraciones mediante AST:

| Zona viva | `.nv` | Coincidencias de firmas por el regex de esta entrega |
|---|---:|---:|
| examples | 276 | 314 |
| stdlib | 43 | 759 |
| benchmarks | 23 | 19 |
| tests | 1 | 5 |
| **Total** | **343** | **1097** |

No coincide con las aproximadamente 1042 firmas de la auditoría. **No sustituyo una aproximación textual por otra como cifra exacta de migración.** Hacen falta contar declaraciones con parser, firmas en una línea, funciones anidadas y programas embebidos, y documentar exclusiones. El regex y todos los resultados por zona están en [inventario.json](resultados-auditoria-d/inventario.json).

Los nuevos casos `.nv` de esta auditoría aumentan el total de archivos después de ese inventario; no deben confundirse con código que haya que migrar. El conteo de palabras incluye comentarios y cadenas: `move` aparece, por ejemplo, en texto de un benchmark, sin ser necesariamente un identificador reservado en conflicto.

## 8. Ajustes necesarios al plan, antes de implementarlo

### D1 — superficie y transición

Mantener la separación es útil. No obstante, «tipos opcionales sin inferencia nueva, resueltos como hoy» necesita un contrato preciso:

- El parser puede representar una omisión sin que sema sepa resolverla todavía.
- Hasta D2, una omisión no resoluble debe producir un diagnóstico, nunca caer a `Numero` ni dejar pasar tipos sin comprobar.
- El migrador de D1 puede conservar todas las anotaciones originales al reordenarlas. Eso permite medir la superficie sin prometer ya los ejemplos inferidos.
- Las ediciones por paquete y el idioma del manifiesto son diseño pendiente de implementación. No se crearon esos campos ni flags en esta entrega.
- La EBNF recibida es un núcleo ampliado, no una gramática completa: deja `Tipo`, `Expresion` y `Bloque` sin expandir y no incluye en ese bloque las reglas de guard-let/if-let que el texto exige conservar.
- El receptor debe limitarse al contexto y posición válidos de métodos, con el par inglés `borrowed` si corresponde. El fragmento recibido sólo escribe `prestado`.
- El punto y coma de `sea f = funcion(...) {...};` pertenece a la declaración de variable, no al nodo de función anónima. No hay una contradicción gramatical en separarlos.

### D2 — inferencia estática

Prioridad dentro de la propuesta:

1. Comprobar compatibilidad de cada retorno con el contrato anotado o inferido.
2. Analizar todas las rutas normales y excepcionales relevantes.
3. Definir restricciones para operadores, índices, campos y métodos de parámetros omitidos.
4. Definir generalización con variables mutables y entornos compartidos; no basta crear TypeVar.
5. Resolver instancias, módulos, recursión y funciones usadas como valores con diagnósticos localizados.
6. Validar paridad con casos positivos **y negativos**. Un retorno mal tipado aceptado en cinco modos es cinco ejecuciones del mismo defecto, no evidencia de seguridad de tipos.

Una anotación obligatoria al cruzar paquetes puede evaluarse como contrato de publicación; no es necesaria para justificar que toda función local deba ser verbosa ni se implementa implícitamente en esta auditoría.

### D3 — transferencia

Conservar lo ya elegido: invalidar la variable de origen hasta reasignación completa exitosa, sin exclusividad, sin revocar copias/alias previos y sin cambiar silenciosamente el paso ordinario.

- `dueno`/`owner` y `prestado` **sin mut** conservan sus contratos por valor; **`prestado mut` sí tiene semántica de referencia y no debe describirse como una anotación inerte**.
- La unión de caminos necesita representar disponibilidad en todas las entradas. Puede hacerse con conjuntos o una retícula que incluya «posiblemente consumida»; escribir sólo dos estados sin definir su unión no especifica el análisis.
- Considerar cortocircuitos, argumentos, ramas, patrones, bucles, `romper`, `continuar`, retornos y ambas rutas de errores. Consumir ocurre cuando se evalúa la operación, no al finalizar la llamada.
- `transferir` no se justifica sólo por hilos: también expresa consumo local en una llamada, asignación o retorno. No implica seguridad entre hilos.
- No recomiendo introducir un aviso general por «usar una variable después de enviarla» como si ese uso ya fuera inválido: la semántica actual conserva copias. Cualquier lint de ese tipo necesita objetivo, criterio y falsos positivos definidos por separado.
- La versión inglesa de D actualmente usa `move`; la auditoría propone `transfer`. Hay que elegir un nombre canónico antes de reservarlo, no incorporar ambos y recrear la duplicidad que se quiso evitar.

## 9. Estado real de la Fase 1

| Entrega del plan recibido | Estado de esta pasada |
|---|---|
| Contrastar fuentes y verificar comportamiento crítico | **Realizado**, con alcance y evidencia descritos. |
| Experimento de genéricos en cinco motores | **Realizado; resultado mixto**, hipótesis de reutilización automática no validada. |
| Identificar entradas actuales del autoalojado | **Parcial:** v2 en `self_compile`, v4 en el script de fixpoint. No se eligió ni archivó una versión. |
| EBNF normativa completa y corpus que la vincule a parsers | **Pendiente.** Los tests existentes no se presentan como esa conformidad completa. |
| Visitante común del AST y tests por variante | **Pendiente; sin refactor.** |
| Separar compatibilidad/unificación de sema | **Pendiente; sin refactor.** |
| Punto fijo autoalojado | **No ejecutado.** El script avisa de una duración potencial de 1–2 horas y modifica artefactos temporales; no se marca como conseguido por leerlo. |
| Informe de pruebas de todo el workspace y todos los motores | **No realizado en su totalidad.** Este informe reúne sólo las pasadas expresamente ejecutadas. |

No se da la Fase 1 por cerrada. Tampoco se creó un registro con estados «aprobada» o «implementada» para las veintisiete decisiones del texto recibido.

Una suite de ejemplos generados desde EBNF ayuda, pero una muestra finita no demuestra equivalencia total entre una gramática y un parser. El criterio de CI debe describir el alcance que realmente comprueba.

## 10. Integridad y límites finales

[Integridad comprobada](resultados-auditoria-d/integridad.json):

- **512 archivos de código/configuración**, sin diferencias desde el inicio de esta pasada.
- Esos mismos **512 coinciden con el manifiesto de la revisión 0014**.
- VERSION: **3.102.1**.
- ZIP 0014 SHA-256 conservado: `493ac666b0f2af97b89dce15b65c08956a65be814087ae059d2172199b18ba81`.
- Se añadieron únicamente el informe, fixtures, verificadores y evidencias de esta auditoría bajo documentación. Los ejecutables generados se mantuvieron o trasladaron a caché; no se distribuyen como nuevos binarios del proyecto.

**No ejecutado en esta pasada:** `cargo test --workspace` completo, Clippy completo, sanitizadores nuevos, TSan, Miri, punto fijo, benchmarks, pruebas de lectores, instalaciones de paquetes, CI remoto ni otras plataformas. Los resultados históricos 0014 no se mezclan con las cifras nuevas.

### Conclusión

**Mantendría la sintaxis inferida que te gustó. Lo que cambia es la confianza y el orden de implementación:** primero cerrar los huecos de retorno y las restricciones de tipos, después demostrar los ejemplos en cinco modos. Dividir D es útil; dar por resuelto su sistema de tipos por la existencia de genéricos actuales no lo es.
