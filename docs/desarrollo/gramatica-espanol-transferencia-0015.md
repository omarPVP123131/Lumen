# LÚMEN 0015 — gramática española y ejemplos de transferencia

**Estado: propuesta RETIRADA; antecedente histórico, no especificación vigente ni sintaxis aprobada.**

La distinción contextual entre `transferir origen` y la llamada `transferir(origen)` se retiró por resultar confusa. El contenido siguiente se conserva para documentar esa alternativa descartada, no para recomendarla ni implementarla. La revisión actual está en los [cinco documentos de comparación](diseno-sintaxis-0015/01-criterios-y-diagnostico.md). Ninguna alternativa nueva ha sido aprobada todavía; las decisiones de consumo del origen y migración aditiva se mantienen.

Se aprobaron dos decisiones: **invalidar la variable de origen** y **añadir la capacidad sin cambiar silenciosamente los programas existentes**. No se eligió propiedad exclusiva. Este documento concreta la sintaxis propuesta y sus consecuencias; **`transferir origen` todavía no está implementado** en 3.102.1.

Es la gramática de esta ampliación y del contexto necesario para entender los ejemplos, **no una gramática completa de todo LÚMEN**. No añade clases, interfaces, una sintaxis nueva de funciones anónimas ni otro modelo de concurrencia.

## 1. Así se escribiría

```lumen
sea destino = transferir origen;
procesar(transferir origen);
retornar transferir origen;
```

**Una sola forma canónica en español: `transferir variable`.** Es un operador de expresión, no un tipo ni una función ordinaria. No se añade `dueno`, `propietario`, `mover` o `ceder` como formas alternativas para la misma operación.

El equivalente inglés propuesto es `move variable`, con idénticas reglas. El resto de este documento usa español.

### Lectura de las operaciones

| Código | Significado |
|---|---|
| `sea b = a;` | Copia por valor compatible con el lenguaje actual; `a` sigue disponible. |
| `sea b = transferir a;` | Entrega el valor a `b` y consume la variable `a`. |
| `a = nuevo_valor;` | Reasigna `a`; al completarse correctamente vuelve a estar disponible. |
| `procesar(a);` | Paso por valor ordinario; no consume `a` automáticamente. |
| `procesar(transferir a);` | Consumo explícito al evaluar ese argumento. |

No es una promesa de «cero copias»: la implementación puede copiar o usar COW siempre que respete los resultados y la invalidación observables.

## 2. Gramática de la ampliación

Se usa EBNF: `|` significa alternativa, `[...]` opcional y `{...}` repetición. Los nombres en mayúscula inicial son reglas, no palabras que se escriban en el programa.

```ebnf
Transferencia       = "transferir", Identificador ;

ExpresionUnaria     = Transferencia
                    | ( "-" | "!" | "~" ), ExpresionUnaria
                    | "esperar", ExpresionUnaria
                    | ExpresionPostfija ;

Argumentos          = Expresion, { ",", Expresion } ;

Inicializacion      = "sea", Identificador, "=", Expresion, ";" ;
Asignacion          = Identificador, "=", Expresion, ";" ;
Retorno             = "retornar", [ Expresion ], ";" ;
```

`Expresion`, `ExpresionPostfija` e `Identificador` conservan las reglas del lenguaje existente. Esta es una inserción en la gramática, no una sustitución de todos los tipos de declaración, llamada o expresión que ya existen. Por ejemplo, la inicialización con tipo explícito también sigue siendo válida.

### Restricciones del operando

En la primera implementación propuesta, el operando es **el nombre de una variable local o de un parámetro por valor disponible**. La identidad se determina por su declaración y ámbito, no sólo por cómo se escribe el nombre.

```lumen
sea destino = transferir origen;       // Forma propuesta válida.
```

No se admite transferir parcialmente un campo o índice, ni transferir un resultado temporal:

```lumen
sea a = transferir caja.datos;         // Rechazado: proyección de campo.
sea b = transferir lista[0];           // Rechazado: proyección por índice.
sea c = transferir fabricar();         // Rechazado: llamada, no variable de origen.
sea d = transferir [1, 2];             // Rechazado: literal, no variable de origen.
```

Para transferir todo un compuesto se escribe `transferir caja`. No se inventa aquí un estado de «estructura parcialmente consumida».

### Precedencia

La transferencia se reconoce como expresión unaria y **consume únicamente su identificador operando**:

```lumen
sea resultado = transferir cantidad + 1;
// Equivale a: sea resultado = (transferir cantidad) + 1;
```

En aritmética, el valor transferido debe tener el tipo que exige la operación. No se transfiere automáticamente el resultado completo de una suma.

Si se quiere operar sobre el valor ya transferido, se agrupa explícitamente:

```lumen
sea longitud = (transferir datos).largo();
```

Ese ejemplo consume **toda** la variable `datos`; no es un préstamo ni una lectura inocua de su longitud. Para leer sin consumir se mantiene `datos.largo()`.

`transferir datos[0]` no se reinterpretará silenciosamente como `(transferir datos)[0]`: la primera forma se rechaza como transferencia parcial; la segunda, agrupada expresamente, consume el contenedor completo y después consulta su valor.

## 3. Palabra contextual y compatibilidad de nombres

La propuesta es reconocer `transferir` **sólo en posición de expresión y cuando va seguido del identificador operando**, separados léxicamente. La grafía no se reserva globalmente para nombres de funciones, variables, campos o tipos. Se aplicaría el mismo criterio a `move` en inglés.

Por eso hay una diferencia deliberada:

```lumen
sea destino = transferir origen;       // Operación nueva de transferencia.
sea destino = transferir(origen);      // Llamada ordinaria a una función con ese nombre.
```

La segunda forma **no es un alias de la primera**, incluso si se escribe un espacio antes del paréntesis. Si no existe esa función, se diagnostica como llamada no resuelta; no se transforma en transferencia. Así se evita cambiar el significado de funciones del usuario que ya se llamen `transferir`.

Los paréntesis de agrupación van alrededor de la expresión completa: **`(transferir origen)`**, no alrededor del operando como si fuese una función nueva.

Tampoco se introduce una sentencia independiente `transferir origen;`: esa secuencia puede ser una declaración tipada preexistente si `transferir` es el nombre de un tipo. Se conserva la prioridad de la declaración existente. Las formas recomendadas son inicialización, argumento o retorno, donde la posición de expresión es inequívoca.

Una expresión agrupada cuyo resultado se descarte, si el contexto ya admite sentencias de expresión, no constituye un `free`: **no se garantiza que consumir y descartar provoque recolección inmediata**. No se añade un comando público para liberar memoria.

Esta distinción y la precedencia requieren pruebas de parser antes de incorporar la sintaxis; no se declaran verificadas por existir esta propuesta.

## 4. Qué puede hacerse después

Una variable consumida no puede leerse, copiarse, capturarse, transferirse otra vez, prestarse ni modificarse mediante campo o índice. La **reasignación completa** es la operación que puede restaurarla.

| Estado del origen | Leer / copiar / prestar / capturar | Transferir | Reasignar completamente |
|---|---:|---:|---:|
| Disponible | Sí, según las reglas de su tipo | Sí, si no tiene un préstamo activo | Sí |
| Consumido | No | No | Sí |
| Posiblemente consumido por algún camino | No | No | Sí |

No se vuelve a declarar el mismo nombre en el mismo ámbito para ocultar el error. El sombreado en un ámbito interior crea otra variable; no restaura la exterior.

### Ejemplo completo: transferencia y reasignación

**Válido según la propuesta. Salida esperada después de implementarla.**

```lumen
funcion entero principal() {
    sea origen = [10, 20];
    sea copia = origen;
    sea destino = transferir origen;

    destino[0] = 99;
    imprimir(copia);                  // [10, 20]
    imprimir(destino);                // [99, 20]

    origen = [7, 8];                  // Restaura la variable de origen.
    imprimir(origen);                // [7, 8]
    retornar 0;
}
```

La copia anterior sigue siendo válida e independiente ante mutaciones. **Consumir `origen` no consume `copia`.**

### Ejemplo rechazado: usar el origen

```lumen
funcion entero principal() {
    sea origen = [10, 20];
    sea destino = transferir origen;
    imprimir(origen);                // Error: origen ya consumido.
    retornar 0;
}
```

El diagnóstico deberá señalar el uso inválido y el lugar de la transferencia. No se elige todavía un número de error que pueda colisionar con los existentes.

## 5. Funciones: el consumo se escribe en la llamada

No se cambia la firma de una función ordinaria para fingir que ahora recibe propiedad exclusiva.

```lumen
funcion entero sumar(lista<entero> datos) {
    retornar datos[0] + datos[1];
}

funcion entero principal() {
    sea origen = [10, 20];
    imprimir(sumar(transferir origen));  // 30
    // imprimir(origen);                 // Sería un error.
    retornar 0;
}
```

Una función también puede transferir explícitamente un parámetro que recibió por valor:

```lumen
funcion lista<entero> entregar(lista<entero> datos) {
    retornar transferir datos;
}
```

Eso consume la variable local `datos` del frame de la función. **No consume por sí solo una variable del llamador que se haya pasado ordinariamente por valor.** Para consumir la del llamador, éste debe escribir la operación explícita en su llamada.

## 6. Condicionales: no puede suponerse que un camino no ocurrió

En los siguientes fragmentos, `entregar_datos` es un parámetro booleano y el código está dentro de una función. `procesar` recibe la lista por valor.

### Rechazado: consumo sólo en una rama

```lumen
sea datos = [1, 2];
si entregar_datos {
    procesar(transferir datos);
}
imprimir(datos);                     // Error: posiblemente consumido.
```

### Válido: restauración antes del uso

```lumen
sea datos = [1, 2];
si entregar_datos {
    procesar(transferir datos);
}
datos = [9, 9];
imprimir(datos);                     // [9, 9] en la continuación normal.
```

Los caminos que ya retornaron no se mezclan con la continuación normal. Los cortocircuitos booleanos y las ramas de selección deben analizarse con el mismo criterio; no se promete que el compilador pruebe cualquier condición matemática arbitraria.

## 7. Bucles: cada vuelta necesita un origen disponible

### Rechazado: reutilizar el mismo origen

```lumen
sea datos = [1, 2];
para i en 0..3 {
    procesar(transferir datos);       // La vuelta siguiente no dispone de datos.
}
```

### Válido: variable nueva en cada vuelta

```lumen
para i en 0..3 {
    sea datos = [i, i + 1];
    procesar(transferir datos);
}
```

La restauración dentro de un bucle sólo sirve si está garantizada en todos los caminos relevantes. Un `continuar` que la salte o un error capturado fuera del cuerpo impide asumirla. No basta con que aparezca alguna asignación en el texto del bucle.

## 8. Errores: consumir no es una transacción reversible

El consumo ocurre **al evaluar la expresión de transferencia**. En una llamada se propone mantener la evaluación secuencial de argumentos de izquierda a derecha y probarla en los cinco motores.

- Si falla una operación **antes** de evaluar la transferencia, ese camino aún no consumió su origen.
- Si falla un argumento posterior o la función receptora, el origen **ya consumido no se restaura**.
- Si se reasigna con una expresión que falla, la reasignación no restaura la variable.
- Un bloque `atrapar` que puede alcanzarse antes o después del consumo recibe un estado conservador: posiblemente consumido. No se inventa un valor recuperado.

Ejemplo de función receptora que falla después de recibir un valor:

```lumen
funcion vacio fallar(lista<entero> datos) {
    imprimir(datos[99]);
}

funcion entero principal() {
    sea origen = [1, 2];
    intentar {
        fallar(transferir origen);
    } atrapar(e) {
        origen = [9, 9];             // Restauración explícita y completa.
    }
    // No leer aquí origen: si fallar retornase normalmente, seguiría consumido.
    retornar 0;
}
```

La versión que necesita volver a usar `origen` después del bloque debe reasignarlo **también en la continuación normal**, por ejemplo mediante una asignación completa después de `intentar/atrapar`.

Las anotaciones sobre el posible retorno normal son reglas conservadoras; este ejemplo no exige un análisis que inspeccione el cuerpo de toda función llamada para demostrar que siempre falla.

También es posible escribir `origen = transformar(transferir origen);` con una firma compatible: sólo restaura el origen cuando la asignación termina correctamente. Un error después del consumo deja el origen consumido en ese camino.

## 9. Préstamos: no consumir un lugar mientras está prestado

La sintaxis existente no cambia:

```lumen
funcion vacio incrementar(prestado mut entero valor) {
    valor = valor + 1;
}
```

Estas operaciones secuenciales serían válidas dentro de una función:

```lumen
entero origen = 5;
incrementar(origen);                 // El préstamo termina al retornar.
sea destino = transferir origen;     // destino contiene 6.
```

Se rechazarán las combinaciones nuevas que consuman y presten el mismo origen dentro de una llamada, incluso si el consumo está escondido en otro argumento o una subexpresión posterior. El préstamo temporal debe considerarse activo durante la evaluación que lo necesita y durante la llamada.

No se usa una transferencia como argumento que debe proporcionar un lugar mutable prestado:

```lumen
incrementar(transferir origen);      // Rechazado: no proporciona un lugar prestable.
```

En ese caso se crea primero otra variable:

```lumen
sea destino = transferir origen;
incrementar(destino);
```

No se prohíben retroactivamente los alias de préstamos repetidos que ya son válidos en 0014 cuando no interviene la nueva operación.

## 10. Capturas y funciones con entorno

Una captura por snapshot creada antes de la transferencia conserva su valor:

```lumen
funcion entero principal() {
    entero origen = 7;
    sea leer_copia = funcion() { retornar origen; };
    sea destino = transferir origen;
    imprimir(leer_copia());          // 7
    imprimir(destino);               // 7
    retornar 0;
}
```

Crear después una función que capture el origen consumido se rechaza. No se admitirá una captura inválida simplemente porque todavía no se haya invocado esa función.

Transferir la variable que contiene una función con entorno tampoco elimina copias anteriores de esa función. Esas copias siguen compartiendo el entorno de su instancia, como en 0014.

**Primera etapa:** consumir una variable capturada desde el cuerpo de una función invocable varias veces queda fuera hasta definir estado por instancia y diagnósticos. Esto no impide transferir sus propios parámetros por valor o sus variables locales por invocación.

## 11. Recursos TCP: no revocar alias anteriores

Este fragmento está dentro de una función, después de obtener correctamente una conexión mediante el módulo `tcp`. Se usan nombres públicos existentes:

```lumen
sea alias = conexion;
sea destino = transferir conexion;

imprimir(tcp_cerrar(alias));
imprimir(tcp_enviar(destino, [65]));
```

Resultados esperados en ausencia de otra operación concurrente:

```text
exito(true)
error(TCP_CERRADA)
```

`alias` y `destino` conservan identidad de recurso y cierre compartido. `conexion` ya no puede usarse. No se duplicó el socket del sistema operativo, ni se revocó `alias`, ni se prometió propiedad exclusiva.

La transferencia no es un `cerrar` implícito. Cerrar el recurso sigue siendo una operación de I/O distinta de la gestión automática de memoria.

## 12. Límites iniciales y diagnósticos previstos

| Uso nuevo | Tratamiento propuesto |
|---|---|
| Variable local o parámetro ordinario por valor disponible | Admitir. |
| Origen consumido o posiblemente consumido | Rechazar, indicando el consumo previo. |
| Campo/índice como origen parcial | Rechazar; aún no hay consumo parcial. |
| Global como origen | Rechazar inicialmente; falta análisis entre funciones. |
| Parámetro declarado como prestado | Rechazar inicialmente; no apropiarse de un lugar prestado. |
| Consumo en conflicto con préstamo temporal de la misma variable | Rechazar. |
| Captura de origen ya consumido | Rechazar. |
| Consumo de variable capturada dentro de una función reinvocable | Rechazar inicialmente; requiere contrato por instancia. |
| Una función ordinaria llamada `transferir(...)` | Conservar su significado de llamada, no convertirla en operador. |

Las variables del nivel superior del archivo son globales para este alcance; por eso los ejemplos completos usan variables dentro de `principal`.

Estos límites son del primer incremento, no una eliminación de los objetivos de propiedad y referencias del lenguaje. No se afirman implementados los diagnósticos por haberlos descrito.

## 13. Qué queda igual en español

- Declaraciones: `sea datos = [1, 2];` o `lista<entero> datos = [1, 2];`.
- Funciones: `funcion Tipo nombre(Tipo parametro) { ... }` y `retornar`.
- Condicionales y bucles: `si`, `sino`, `mientras`, `para`.
- Errores: `resultado`, `exito`, `error`, propagación `intentar expresion` y bloques `intentar { ... } atrapar(e) { ... }`.
- Referencias actuales: `prestado mut T`, con los límites reales validados en 0014.
- Copia normal: asignar, pasar o retornar un valor no consume automáticamente el origen.
- `dueno`/`owner` conserva su comportamiento heredado; no se convierte en sinónimo de esta operación ni en un tipo lineal. Su grafía no se aprueba como terminología final.

**No se añade una colección de palabras clave equivalentes:** la propuesta española para la operación nueva es sólo **`transferir origen`**. Las otras construcciones conservan su contrato actual; este documento no reforma su gramática.

## 14. Antes de implementar

1. Revisar esta forma española, especialmente su distinción con una llamada ordinaria y las posiciones de expresión.
2. Cerrar el contrato bilingüe y de análisis de caminos sin prometer exclusividad.
3. Fijar los ejemplos como oráculos positivos/negativos y añadir colisiones de nombres, precedencia, errores y préstamos entre argumentos.
4. Implementar y comprobar VM/JIT/C/Cranelift/LLVM, sanitizadores y regresión anterior.

**Hoy no se modificó lexer, parser, sema, IR ni runtimes para esta capacidad. VERSION sigue en 3.102.1; no hay nueva revisión implementada o sellada por este documento.**
