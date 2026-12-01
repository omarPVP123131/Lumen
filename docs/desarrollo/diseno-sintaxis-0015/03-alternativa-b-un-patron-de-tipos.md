# 3 de 5 — Alternativa B: un patrón de tipos, nombre primero

**Propuesta de diseño integral; no implementada ni autorizada como cambio incompatible.** [Criterios comunes](01-criterios-y-diagnostico.md) · [Comparación final](05-evaluacion-comparada-y-recomendacion.md).

## Tesis

Un lenguaje se vuelve más fácil de aprender cuando un mismo concepto mantiene la misma forma. La mejora principal no sería traducir otra palabra: sería **dejar siempre el nombre a la izquierda y la información de tipo a la derecha**.

Esta alternativa conserva bloques compactos y palabras españolas sobrias, pero unifica las declaraciones. Es el mejor objetivo de diseño de esta comparación; también requiere una migración mucho mayor que A.

## 1. Patrón central

```text
nombre: Tipo
```

Ese patrón se usa en variables, parámetros y campos. El resultado de una función se escribe después de sus parámetros, también introducido por `:`.

```lumen
sea cantidad = 3;
sea limite: entero = 10;

funcion sumar(a: entero, b: entero): entero {
    retornar a + b;
}

estructura Caja {
    datos: lista<entero>
}
```

No se añade una segunda forma `entero limite` a la gramática canónica nueva. El tipo de una variable puede omitirse para inferirlo; **no cambia la estructura de declaración**, que sigue comenzando por `sea`.

No se usa una palabra nueva como `produce` o `devuelve` sólo para el tipo de retorno: los dos puntos ya cumplen la función de introducir información de tipo. `retornar` sigue siendo la acción ejecutada en el cuerpo.

## 2. Subgramática propuesta

No es la gramática de expresiones de todo el lenguaje; se muestran las construcciones que cambian respecto de A.

```ebnf
Variable          = "sea", Identificador, [ ":", Tipo ], "=", Expresion, ";" ;
Parametro         = Identificador, ":", Tipo ;
Parametros        = Parametro, { ",", Parametro } ;
FuncionNombrada   = "funcion", Identificador, "(", [ Parametros ], ")",
                    ":", Tipo, Bloque ;
FuncionAnonima    = "funcion", "(", [ Parametros ], ")",
                    ":", Tipo, Bloque ;
Campo             = Identificador, ":", Tipo ;
Bloque            = "{", { DeclaracionOSentencia }, "}" ;
Transferencia     = "transferir", "(", Identificador, ")" ;
```

La primera gramática canónica exige el tipo de resultado de las funciones, incluido `vacio`. No añade simultáneamente retornos con flecha, una palabra `devuelve` y retornos implícitos. La inferencia de resultados podría estudiarse después, pero no se la introduce como otra excepción aquí.

Los tipos compuestos conservan conceptos familiares: `lista<entero>`, `opcion<texto>` y `resultado<entero, texto>`. No se renombra toda la biblioteca para acompañar la reforma.

## 3. Una sola forma de función con entorno

```lumen
sea duplicar = funcion(valor: entero): entero {
    retornar valor * 2;
};
```

Se reconoce el mismo orden que en una función nombrada: parámetros y luego resultado. La diferencia es que la función anónima no tiene nombre propio entre `funcion` y `(`.

No se ofrece además una forma de pipes como segunda sintaxis canónica. Tampoco se introduce un retorno implícito del último valor sólo para ahorrar `retornar` en las anónimas.

**Argumento:** se sacrifica algo de brevedad en ejemplos mínimos a cambio de que la persona no tenga que aprender dos lenguajes para funciones grandes y pequeñas.

**Coste:** funciones de una sola operación serán más largas que una abreviatura con pipes. No debe ocultarse ese compromiso.

## 4. Transferencia sin excepción visual

Se usa la misma operación única de A:

```lumen
sea destino = transferir(origen);
procesar(transferir(origen));
retornar transferir(origen);
```

`transferir` sería una operación reservada y no redefinible. La forma prefija retirada no existe en la gramática canónica. Las colisiones de nombres requieren el mismo plan explícito que en A.

El tipo de un parámetro **no consume silenciosamente** la variable que se pasa en una llamada. El origen del llamador se consume cuando éste escribe `transferir(...)`. La firma no inventa exclusividad del objeto.

## 5. Programa comparable

**Ejemplo de diseño, no código válido ya incorporado en 3.102.1.**

```lumen
funcion sumar(datos: lista<entero>): entero {
    retornar datos[0] + datos[1];
}

funcion principal(): entero {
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
    retornar 0;
}
```

Salida esperada tras implementar el diseño:

```text
[1, 2]
[5, 2]
[9, 9]
```

La diferencia respecto de A es la regularidad de las declaraciones, no otro modelo de copia. Los efectos de memoria son los mismos.

## 6. Por qué favorece la comprensión

### Localizar lo importante

En `funcion sumar(...)` se ve inmediatamente el nombre de la operación. La información del resultado queda junto al cierre de la lista de parámetros. Si el resultado es un tipo compuesto largo, no desplaza el nombre al final de un prefijo largo.

Comparación conceptual:

```text
TipoResultadoLargo nombre(TipoParametro parametro)
nombre(parametro: TipoParametro): TipoResultadoLargo
```

No se afirma que toda persona lea más rápido la segunda línea: esa es una hipótesis para comprobar. La ventaja de diseño comprobable es que `nombre: Tipo` se repite en más posiciones.

### Inferencia sin otro estilo de declaración

```lumen
sea total = sumar([2, 3]);
sea total_comprobado: entero = sumar([2, 3]);
```

La segunda línea añade una anotación, no sustituye la palabra inicial por el tipo. Eso facilita enseñar primero la declaración y después la anotación de tipos.

## 7. Español neutro sin prosa artificial

Esta alternativa no agrega «con los parámetros», «que devuelve» o «hacer lo siguiente». Usa palabras para acciones y conceptos, y puntuación breve para relaciones estructurales.

- `sea` introduce la declaración.
- `funcion` introduce una función.
- `retornar` entrega el resultado de una ejecución.
- `transferir` identifica un efecto sobre el origen, no una propiedad exclusiva del destino.
- `si`, `sino`, `mientras` y `para` conservan sus usos.

Los dos puntos no son una traducción del inglés; expresan una relación de tipo. Tampoco hacen falta nuevas palabras españolas para cada detalle de la representación interna de memoria.

La grafía final de referencias merece una revisión propia. **Esta alternativa no convierte las anotaciones heredadas en referencias inmutables o exclusivas comprobadas** ni decide su nombre definitivo por analogía con otro lenguaje.

## 8. Objeciones y costes

### «Has añadido signos»

Sí. Hay dos puntos en parámetros y resultados. La propuesta no promete el menor número de caracteres; busca **una regla más uniforme**. R no recibe 5 precisamente porque la escritura no es siempre más corta.

### «Podríamos admitir las dos firmas para no romper nada»

Como transición, podría ser necesario. Como destino permanente, debilitaría el objetivo: volveríamos a tener dos estilos canónicos que enseñar, documentar, formatear y revisar.

### «Esto es una reforma mayor, no la capacidad aditiva que elegí»

Correcto. Esta B **no está autorizada para implementación bajo la decisión aditiva actual**. Es una alternativa integral para evaluar ahora porque se pidió simplicidad del conjunto. Requeriría aprobar un alcance y una transición explícitos.

### Costes concretos

Parser, AST cuando corresponda, diagnósticos, formateador, documentación, pruebas, ejemplos y firmas públicas tendrían que revisarse. Convertir texto mediante reemplazos globales no sería un migrador fiable: tipos anidados, comentarios y expresiones pueden parecerse a los patrones buscados.

## 9. Evaluación con la misma rúbrica

| Criterio | Peso | Nota / 5 | Fundamento |
|---|---:|---:|---|
| S. Simplicidad | 25 | 5 | Un patrón de anotación y una declaración variable canónica con tipo opcional. |
| L. Comprensión | 20 | 5 | Nombres y tipos en posiciones estables; funciones nombradas y anónimas alineadas. |
| U. No ambigüedad | 15 | 5 | Transferencia única; no se propone doble interpretación del mismo nombre. |
| N. Español neutro | 15 | 4 | Vocabulario sobrio y explicable; aún requiere enseñar qué significa consumir el origen. |
| R. Rapidez de trabajo | 10 | 4 | Regularidad útil para escribir y revisar; algunos encabezados llevan más puntuación. |
| X. Composición | 10 | 5 | La misma expresión y el mismo patrón de tipos se reutilizan. |
| M. Migración | 5 | 1 | Cambia gran parte de las firmas y declaraciones explícitas, además de reservar un nombre. |
| **Total ponderado** | **100** | **91 / 100** | Estimación de mérito del diseño, no permiso para adoptarlo. |

## Veredicto

Es la mejor candidata **como objetivo de sintaxis limpia a largo plazo** de esta serie. Su ventaja procede de la uniformidad, no de una traducción más literal ni de escribir siempre menos.

No debe implementarse silenciosamente como «otra corrección». Si se mantiene estrictamente la incorporación aditiva ya elegida, esta reforma queda fuera del incremento actual hasta una nueva decisión.
