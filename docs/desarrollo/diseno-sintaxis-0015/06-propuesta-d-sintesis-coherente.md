# Propuesta D — Sintaxis uniforme, compacta y explicable

**Síntesis de las tres alternativas, revisada para inferir parámetros y resultados. Documento para revisión; no implementado ni aprobado como reforma del lenguaje.**

Revisión vigente: los tipos de parámetros y resultado son opcionales; la comprobación sigue siendo estática. `principal` puede terminar sin `retornar 0`. [English specification](08-proposal-d-optional-type-annotations.en.md). Véanse los [tres programas de lectura](07-ejemplos-d-calculadora-tareas-gastos.md). Los documentos A/B/C y su comparación conservan las alternativas históricas que evaluaron.

Base del análisis: [criterios](01-criterios-y-diagnostico.md), [A](02-alternativa-a-continuidad-sobria.md), [B](03-alternativa-b-un-patron-de-tipos.md), [C](04-alternativa-c-espanol-estructurado.md) y [comparación](05-evaluacion-comparada-y-recomendacion.md).

## 1. Decisión principal

Propongo **una sintaxis de estructura uniforme y escritura compacta, explicada en español natural**.

- De **B**, tomar el patrón `nombre: Tipo`, la declaración con `sea` y el mismo orden para todas las funciones.
- De **A**, tomar llaves, punto y coma y transferencia como expresión componible. Conservar vocabulario y biblioteca cuando no haya una razón concreta para cambiarlos.
- De **C**, tomar la claridad sobre acciones, origen, destino y errores; llevarla a los nombres, ejemplos y diagnósticos, **no añadir cierres verbales ni otra gramática paralela**.

No se trata de combinar todas las grafías. Cuando dos propuestas compiten por el mismo papel, esta síntesis elige una.

**Resultado:** esta D conserva la anotación uniforme de B cuando hace falta, pero adopta inferencia de parámetros y resultados para evitar que toda cabecera sea una lista obligatoria de tipos. Esto amplía el diseño del sistema de tipos; no consiste sólo en borrar texto.

## 2. Las reglas que enseñaría primero

1. `sea` declara una variable; `=` asigna un valor.
2. El tipo, cuando se escribe, va después del nombre: `nombre: Tipo`.
3. Una función escribe su nombre y los nombres de sus parámetros. Sus tipos y el resultado se infieren; las anotaciones son opcionales y se comprueban.
4. Las llaves delimitan bloques. El punto y coma termina una sentencia simple.
5. Las funciones nombradas y anónimas comparten estructura.
6. `transferir(variable)` entrega su valor y deja consumida esa variable hasta reasignarla.
7. Las copias anteriores siguen siendo válidas; transferir no significa adquirir exclusividad.

No se promete que siete reglas describan todo LÚMEN. Son el núcleo de esta revisión de superficie; clases, interfaces, genéricos, errores y concurrencia no desaparecen ni se rediseñan por omisión.

## 3. Variables: una construcción, tipo opcional

```text
sea cantidad = 3;
sea limite: entero = 10;

cantidad = 4;
```

La primera declaración infiere el tipo. La segunda lo hace explícito. La tercera no declara otra variable: asigna un valor nuevo a la existente.

### Elección

Forma canónica:

```text
sea nombre[: Tipo] = valor;
```

Los corchetes de esa descripción indican una parte opcional, no caracteres del programa.

### Qué se descarta

No habría simultáneamente, como estilos canónicos permanentes:

```text
entero cantidad = 3;
sea cantidad: entero = 3;
```

La primera podría mantenerse temporalmente para migración, pero no enseñarse como una segunda forma igualmente preferida.

**Por qué:** añadir el tipo debe ampliar una declaración conocida, no obligar a cambiar su estructura principal.

`sea` se conserva por continuidad y concisión. No se afirma que sea igualmente familiar para toda persona; esa comprensión requiere validación con lectores.

## 4. Tipos: el mismo orden en cada lugar

```text
sea total: entero = 0;

funcion sumar(a: entero, b: entero): entero {
    retornar a + b;
}

estructura Caja {
    datos: lista<entero>
}
```

Variables, parámetros y campos usan `nombre: Tipo`. Cuando se anota el resultado de función, aparece después de los parámetros, introducido también por dos puntos. Omitirlo solicita inferencia, no tipado dinámico.

No se agregan `devuelve`, `produce` ni una flecha como grafías alternativas para el resultado.

El ejemplo de estructura sólo ilustra la posición del tipo; esta propuesta no cambia sus reglas existentes de construcción o acceso.

**Por qué:** la regularidad ahorra reglas de memoria. No se elige esta forma porque tenga siempre menos caracteres.

## 5. Funciones: una familia de construcciones

### Nombrada

```text
funcion duplicar(valor) {
    retornar valor * 2;
}
```

### Anónima

```text
sea duplicar = funcion(valor) {
    retornar valor * 2;
};
```

Son ejemplos independientes: no se declaran ambos nombres en el mismo ámbito.

### Con entorno

```text
sea factor = 3;
sea multiplicar = funcion(valor) {
    retornar valor * factor;
};
```

Se explica como **función con entorno**: usa un valor del contexto donde fue creada. La sintaxis no añade garantías nuevas sobre capturas o exclusividad. Las copias de una misma instancia siguen compartiendo su entorno según el contrato existente.

### Elecciones

- Tipo de resultado opcional en funciones nombradas y anónimas: se infiere cuando falta y se comprueba cuando se escribe.
- Tipos de parámetros opcionales, completos o parciales: el compilador resuelve y comprueba sus restricciones antes de ejecutar cada uso. No se fijan por la primera llamada observada.
- `retornar` explícito cuando se entrega un resultado.
- Sin una segunda forma canónica de pipes.
- Sin retorno implícito añadido sólo para las funciones pequeñas.

**Coste aceptado:** una función de una línea puede ser más larga. Se prefiere que una función pequeña y una grande se lean con las mismas reglas.

### Inferencia de parámetros: contrato de la revisión

```text
funcion sumar(a, b) {
    retornar a + b;
}

sea total = sumar(10, 20);
sea otro = sumar(1.5, 2.5);
```

Cada uso debe admitir las operaciones del cuerpo. El primero tiene entradas y resultado enteros; el segundo, decimales. Una llamada no fija los tipos de todas las demás ni el orden de las llamadas cambia el significado.

**Anotaciones opcionales, comprobación estática obligatoria.** El compilador relaciona la información del cuerpo, las llamadas y el contexto. La función sin anotaciones se comprueba de forma polimórfica o por instanciaciones conocidas; el mecanismo concreto de representación y generación de código se diseñará antes de implementar. No hay búsqueda de tipos basada en los valores observados durante la ejecución.

Reglas exigidas:

1. Las operaciones del cuerpo imponen restricciones: índices válidos, operadores disponibles, campos y métodos del tipo correspondiente. No se busca un tipo por el nombre de un parámetro.
2. Los tipos concretos aportados por una llamada deben satisfacer esas restricciones. Si no, se rechaza ese uso antes de ejecutarlo, con la llamada y la operación incompatibles señaladas.
3. Las distintas llamadas pueden tener tipos distintos si cada combinación es válida. No se promete que todos los operadores acepten todas las combinaciones ni se crean conversiones implícitas nuevas.
4. Acceder a campos no inventa un sistema de registros estructurales. Los ejemplos usan estructuras nominales conocidas, como `Tarea` y `Gasto`; su instancia concreta debe resolverse antes de comprobar esos accesos.
5. La inferencia no modifica paso por valor, préstamos, capturas ni consumo: esas reglas son independientes del tipo omitido.
6. Si un uso no se puede resolver estáticamente, el compilador pide una anotación localizada. Esto incluye ciclos recursivos indeterminados, referencias a funciones sin contexto suficiente y límites entre módulos o FFI que exijan un contrato concreto.
7. No se generaliza sin restricciones una variable mutable o un entorno compartido para reutilizar el mismo almacenamiento con tipos incompatibles. Las reglas de generalización, mutación y funciones con entorno deben especificarse y probarse antes de implementar.
8. Una función que no se llama no puede esconder errores independientes de sus parámetros, como nombres inexistentes. Una operación dependiente de un tipo se comprueba al resolver sus usos; no se anuncia esa función como comprobada para todo tipo imaginable.

Las anotaciones pueden ser parciales:

```text
funcion sumar(a: decimal, b: decimal) {
    retornar a + b;
}

funcion buscar(elementos, posicion: entero) {
    retornar elementos[posicion];
}
```

Se anota para restringir o aclarar, no para satisfacer una obligación visual en todas las funciones. Las firmas de estructuras conservan tipos en sus campos en este núcleo; la revisión no propone inferir también las definiciones de datos.

#### Constructores de resultados

Los retornos `exito(valor)` y `error(mensaje)` de distintas rutas pueden aportar conjuntamente los tipos de `resultado<T, E>`. Con entradas decimales y mensajes de texto, la calculadora infiere `resultado<decimal, texto>`. Si sólo aparece una variante y el tipo restante no se determina por contexto, se pide anotación; no se sustituye por un tipo dinámico.

#### Ejemplo de rechazo

```text
funcion primero(elementos) {
    retornar elementos[0];
}

primero(42); // Error de tipos antes de ejecutar: el entero no admite este acceso por índice.
```

### Inferencia de resultados: reglas de la revisión

```text
funcion saludar() {
    imprimir("hola");
}

funcion sumar(a, b) {
    retornar a + b;
}

sea duplicar = funcion(valor) {
    retornar valor * 2;
};
```

Se infiere `vacio` para `saludar`. Para `sumar` y `duplicar`, el resultado depende de los tipos de entrada admitidos por sus operaciones: las llamadas con enteros producen enteros conforme a las reglas de los operadores. Sin llamadas ni otro contexto no se inventa un tipo concreto. Es la misma construcción con anotaciones opcionales, no otro estilo de función.

- Sin retornos con valor, se infiere `vacio`; se permite `retornar;` para salir antes.
- Con retornos con valor, sus tipos deben determinar un resultado compatible según las reglas de tipos. No se inventan conversiones o un tipo dinámico para resolver conflictos.
- Si se devuelve un valor, todas las rutas normales que terminan la función deben devolverlo. Una ruta que termina propagando un error no necesita fabricar un resultado satisfactorio.
- Mezclar `retornar;` con retornos con valor es un error. Tampoco se convierte la caída al final en `nulo` o en una opción implícita.
- Recursión directa o mutua que deje el resultado sin determinar requiere una anotación explícita suficiente para resolver el ciclo. No se prohíbe toda inferencia recursiva por principio, pero tampoco se promete un algoritmo que aún no se ha definido.
- Una lista vacía u otro valor sin información suficiente puede necesitar anotación. Inferencia no significa adivinar.
- La última expresión del cuerpo no se retorna automáticamente. Para devolverla se escribe `retornar`.
- Las firmas públicas pueden anotarse para comunicar y estabilizar su contrato. No se introduce una prohibición adicional de inferencia por ser públicas.

Ejemplo que debe rechazarse:

```text
funcion precio(con_descuento: booleano) {
    si con_descuento {
        retornar 80;
    }
} // Error: la otra ruta termina sin devolver un valor.
```

### Punto de entrada sin retorno ceremonial

```text
funcion principal() {
    imprimir("hola");
}
```

Se infiere `vacio`. Terminar normalmente el punto de entrada significa éxito del proceso, código 0. **El lanzador aplica esa regla; no se inserta un retorno entero en una función de tipo `vacio`.**

Para elegir un código de salida, se permite un `principal` cuyo resultado sea `entero`, inferido o anotado:

```text
funcion principal() {
    retornar 2;
}
```

En esa variante todas las rutas normales deben devolver un entero. No se permite mezclar una ruta que retorna 2 con otra que cae al final y asumir 0. Los otros tipos de resultado de `principal` se rechazan en este núcleo. Un error no atendido nunca se trata como terminación satisfactoria; el contrato detallado del lanzador debe fijar su diagnóstico y código no cero.

Se usa un punto de entrada explícito en los programas de muestra y no se añade una llamada final `principal();`: la ejecuta el lanzador una sola vez. La interacción con sentencias ejecutables a nivel superior queda pendiente para la especificación de migración; no se cambia silenciosamente el comportamiento de archivos antiguos.

## 6. Bloques: símbolos para la estructura, español para las acciones

```text
si cantidad > 0 {
    imprimir(cantidad);
} sino {
    imprimir(0);
}

mientras cantidad > 0 {
    cantidad = cantidad - 1;
}
```

Se conservan llaves y punto y coma. Los saltos de línea ayudan a leer, pero no se convierten en un nuevo mecanismo general para terminar sentencias.

No se añaden `entonces`, `hacer`, `fin si` o `fin funcion` como alternativas.

**Por qué:** C aporta una buena exigencia —que se entiendan los límites—, pero no es necesario expresar cada límite con palabras. Un formato consistente y diagnósticos que nombren el bloque pueden dar claridad sin repetir cierres largos.

Por ejemplo:

> Falta «}» para cerrar la función «sumar», iniciada en la línea indicada.

Esto es una propuesta de diagnóstico, no una capacidad nueva ya incorporada.

## 7. Transferencia: una sola expresión, un solo efecto

```text
sea destino = transferir(origen);
procesar(transferir(origen));
retornar transferir(origen);
```

Son tres contextos alternativos de uso, no una secuencia que transfiera tres veces la misma variable.

### Contrato

`transferir(origen)` obtiene el valor y consume la variable `origen` al evaluarse la operación. Esa variable no puede volver a leerse, prestarse, transferirse o mutarse mediante campos o índices hasta una reasignación completa que termine correctamente.

Las copias o referencias anteriores no se revocan. La memoria sigue siendo automática. No se promete una operación física de cero copias.

### Naturaleza de la construcción

`transferir` sería una **operación reservada del lenguaje**, no una función normal que pueda redefinirse.

- `transferir(origen)` y `transferir (origen)` tendrían el mismo significado.
- `transferir origen` no sería otra transferencia válida en esta D.
- Una función del usuario no podría cambiar el efecto de esa misma grafía.
- No se añadirían además `mover`, `ceder` ni un símbolo equivalente como formas canónicas españolas.

Esto responde directamente al problema de la propuesta contextual retirada: no hay dos formas casi iguales con efectos opuestos sobre la disponibilidad del origen.

### Límite inicial

El argumento debe ser el nombre de una variable local o un parámetro por valor admitido.

```text
transferir(datos)         // Forma propuesta.
transferir(caja.datos)    // Rechazo inicial: transferencia parcial no definida.
transferir(crear())      // Rechazo: no identifica una variable que consumir.
```

Tampoco se habilitan automáticamente globales, parámetros prestados, variables con préstamos activos incompatibles ni consumo de capturas desde funciones reinvocables.

Son límites de la primera operación propuesta, no renuncias a capacidades futuras del lenguaje.

### Por qué conservar paréntesis

Delimitan el origen y permiten usar la operación en una llamada, inicialización o retorno sin inventar un temporal. En `transferir(cantidad) + 1` se consume `cantidad`, no una expresión indefinida a su derecha.

**Coste aceptado:** parece una llamada. Hay que enseñar que su nombre es una operación reservada y que su efecto sobre la variable es especial. Es un coste más acotado que mantener dos significados según espacios o resolución de una función del usuario.

## 8. Memoria explicada sin promesas falsas

### Compuestos ordinarios

```text
sea original = [1, 2];
sea copia = original;
sea destino = transferir(original);

destino[0] = 5;
imprimir(copia);       // Esperado: [1, 2]
imprimir(destino);     // Esperado: [5, 2]
imprimir(original);    // Error estático: origen consumido.
```

El último uso hace que el fragmento completo deba rechazarse. Los comentarios de salida explican el comportamiento de la versión sin esa línea inválida; no indican que se ejecute parcialmente un programa rechazado.

### Reasignación

```text
sea original = [1, 2];
sea destino = transferir(original);
original = [9, 9];
imprimir(original);    // Válido: [9, 9].
```

Si el lado derecho de la reasignación falla, ésta no devuelve disponibilidad al origen. Los errores posteriores al consumo tampoco lo deshacen.

### Recurso compartido

```text
sea alias = conexion;
sea envio = transferir(conexion);
```

`conexion` queda consumida. `alias` y `envio` conservan la identidad compartida del recurso. Cerrar uno afecta a ese recurso compartido.

**No usar como explicación:** «ahora envio es el único propietario». No se ha comprobado ni elegido ese modelo.

## 9. Ramas y bucles: la claridad debe sobrevivir al flujo

### Rama que puede consumir

```text
si enviar {
    procesar(transferir(datos));
} sino {
    imprimir(datos);
}
imprimir(datos); // Error: una ruta llega con datos consumido.
```

El uso dentro del `sino` puede ser válido. El uso posterior no: el estado depende de qué rama se haya ejecutado.

### Bucle que vuelve a usar un origen consumido

```text
mientras continuar() {
    procesar(transferir(datos));
}
```

Debe rechazarse si una vuelta posterior puede volver a consumir `datos` sin una reasignación garantizada en las rutas pertinentes. También deben considerarse errores y salidas del bucle.

No se implementa esta propuesta colocando simplemente una marca durante el recorrido secuencial del código. Hace falta combinar estados por rutas.

## 10. Gramática del núcleo propuesto

EBNF parcial: describe el núcleo revisado, no todos los tipos, expresiones ni capacidades de LÚMEN.

```ebnf
Variable         = "sea", Identificador, [ ":", Tipo ], "=", Expresion, ";" ;
Parametro        = Identificador, [ ":", Tipo ] ;
Parametros       = Parametro, { ",", Parametro } ;
FuncionNombrada  = "funcion", Identificador, "(", [ Parametros ], ")",
                   [ ":", Tipo ], Bloque ;
FuncionAnonima   = "funcion", "(", [ Parametros ], ")",
                   [ ":", Tipo ], Bloque ;
Bloque           = "{", { DeclaracionOSentencia }, "}" ;
Retorno          = "retornar", [ Expresion ], ";" ;
Transferencia    = "transferir", "(", Identificador, ")" ;
```

`FuncionAnonima` y `Transferencia` se integran como expresiones primarias. `retornar;` sólo es admisible donde el contrato de resultado lo permita; no convierte en opcional un resultado requerido.

Las restricciones de origen transferible son semánticas: que el argumento sea un identificador no basta para autorizarlo.

La asignación, condicionales y bucles conservan su estructura, mientras los tipos de variables y firmas usan el patrón propuesto. Esta subgramática no pretende cerrar por omisión las firmas de métodos, genéricos, interfaces ni funciones asíncronas: deben revisarse expresamente antes de una especificación integral.

## 11. Programa de muestra

**Fuente de diseño; no se afirma que compile en 3.102.1.**

```text
funcion sumar(datos) {
    retornar datos[0] + datos[1];
}

funcion principal() {
    sea original: lista<entero> = [1, 2];
    sea copia = original;
    sea destino = transferir(original);
    destino[0] = 5;

    si sumar(destino) > 0 {
        imprimir(copia);
        imprimir(destino);
    }

    original = [9, 9];
    imprimir(original);
}
```

Salida esperada después de implementar y validar el diseño:

```text
[1, 2]
[5, 2]
[9, 9]
```

El paso ordinario `sumar(destino)` no consume la variable del llamador. La intención de consumir se ve donde éste escribe `transferir(...)`.

## 12. Español neutro: decisiones concretas

La claridad no se consigue reemplazando cada término inglés por una palabra parecida.

| Decisión | Justificación |
|---|---|
| `sea` | Declaración breve y existente; no traducción literal de «dejar». |
| `funcion` | Nombre convencional de una operación parametrizada. |
| `retornar` | Acción estable para entregar el resultado de la función; no añadir sinónimos gramaticales. |
| `transferir` | Expresa entrega; se acompaña del contrato de consumo del origen. |
| «Función con entorno» | Explica el concepto sin confundirlo con cerrar recursos. |
| «Variable consumida» | Término técnico definido a partir de una explicación del comportamiento. |
| «Préstamo» | Acceso temporal según reglas comprobadas; no propiedad exclusiva por el nombre. |

Diagnóstico preferido:

> No puedes usar «datos»: su valor se transfirió en la línea indicada. Asígnale un valor nuevo antes de volver a usarla.

Para una ruta condicional:

> «datos» podría haberse transferido en otra rama. Antes de usarla aquí, debe tener un valor disponible en todas las rutas que llegan a este punto.

Para un origen parcial:

> Por ahora sólo puedes transferir una variable completa. No se admite transferir únicamente «caja.datos».

Estos mensajes explican **qué ocurrió y qué condición falta**. No dependen de que la persona conozca owner, binding o use-after-move.

La neutralidad regional es un objetivo que exige revisión con personas de distintas regiones, no una propiedad demostrada por esta tabla.

## 13. Compatibilidad: el coste que no escondo

Hay dos cambios distintos:

1. **Uniformar declaraciones y firmas:** reforma amplia, incompatible sin transición.
2. **Reservar `transferir`:** extensión localizada, pero también puede entrar en conflicto con identificadores que antes eran válidos.

Por tanto, **D no cumple todavía la incorporación estrictamente aditiva elegida anteriormente**. No se presenta como una implementación autorizada de 0015.

### Transición recomendada, pendiente de aprobación

- Separar esta propuesta integral del incremento técnico de invalidación del origen.
- Aprobar primero si se quiere esta dirección de sintaxis.
- Si se aprueba, especificar un modo o una edición de lenguaje explícita para la gramática nueva; no cambiar la interpretación por adivinar el estilo del archivo.
- Mantener el comportamiento de archivos antiguos bajo su gramática anterior.
- Detectar nombres en conflicto y ofrecer diagnósticos y una migración revisable; no reinterpretar llamadas antiguas como transferencias.
- Permitir formas antiguas sólo como transición definida, no como estilos nuevos permanentes.
- No mezclar automáticamente gramáticas dentro de un archivo ni introducir escapes y sinónimos improvisados para salvar el nombre reservado.

El mecanismo exacto de edición, su selección y las reglas entre módulos todavía deben diseñarse y aprobarse. Ésta es una dirección de transición, **no una solución de compatibilidad terminada**.

Si se decide conservar estrictamente el alcance aditivo actual, se pospone la reforma integral. Tampoco se reserva el nombre nuevo sin cerrar sus colisiones.

## 14. Evaluación con los mismos criterios

Se conservan los pesos para no favorecer la síntesis cambiando la rúbrica.

| Criterio | Peso | D / 5 | Motivo |
|---|---:|---:|---|
| S. Simplicidad | 25 % | 5 | Un patrón de tipos, una declaración de variable y una transferencia. |
| L. Comprensión | 20 % | 5 | Orden estable y efectos explicados sin variaciones casi idénticas. |
| U. No ambigüedad | 15 % | 5 | La forma reservada tiene un único significado dentro de la gramática nueva. |
| N. Español neutro | 15 % | 4 | Términos y diagnósticos razonados; falta validación regional. |
| R. Rapidez de trabajo | 10 % | 4 | Bloques compactos y composición; se acepta algo de puntuación y retorno explícito. |
| X. Composición | 10 % | 5 | Transferencia y funciones anónimas utilizables como expresiones. |
| M. Migración | 5 % | 1 | Reforma extensa y conflictos de reserva pendientes. |
| **Total** | **100 %** | **91 / 100** | Juicio de diseño, no medición experimental. |

**La tabla de 91/100 describe la evaluación provisional heredada, no una nueva medición de esta revisión.** Inferir también parámetros reduce escritura, pero amplía las reglas de polimorfismo, resolución entre módulos y generalización con mutación. No se declara una mejora numérica automática. La comparación A/B/C conserva sus versiones originales; el diseño revisado requiere volver a evaluar especialmente S, L y R con los nuevos ejemplos y un contrato de tipos cerrado.

U=5 evalúa el objetivo de una gramática nueva con reserva inequívoca. La convivencia con código antiguo sigue bloqueada hasta cerrar la transición. Una buena nota no salta ese requisito.

No se atribuyen mejoras de rendimiento de ejecución a estas decisiones de escritura.

## 15. Qué gana y a qué renuncia

### Gana

- Parámetros y resultados sin anotaciones obligatorias; una regla reutilizable cuando se necesita anotar.
- Declaraciones inferidas y explícitas de la misma familia.
- Funciones pequeñas y grandes con estructura común.
- Transferencia localizable y componible.
- Explicaciones en español sobre comportamiento observable.

### Renuncia deliberadamente

- A ser una reforma completamente compatible sin transición.
- A tener siempre la expresión más corta posible.
- A ofrecer varios estilos equivalentes para cada preferencia.
- A escribir el programa como prosa española libre.
- A llamar exclusiva a una transferencia que conserva alias previos.

## Conclusión

**Ésta es la propuesta que elegiría como objetivo: regularidad de B, concisión estructural de A y claridad pedagógica de C.**

La diferencia esencial respecto de acumular alternativas es que aquí cada papel tiene una forma elegida. Los detalles que no están cerrados —especialmente migración, bilingüismo completo y extensión de las firmas al resto del lenguaje— se declaran pendientes, no se resuelven por silencio.

**Siguiente decisión, no ejecutada:** aceptar o ajustar esta dirección de diseño. Después correspondería cerrar la gramática completa afectada y la transición antes de modificar el compilador. VERSION permanece en 3.102.1.
