# 4 de 5 — Alternativa C: español estructurado

**Propuesta de diseño; no implementada.** [Criterios comunes](01-criterios-y-diagnostico.md) · [Comparación final](05-evaluacion-comparada-y-recomendacion.md).

## Tesis

Si se quiere que un programa pueda leerse en voz alta sin depender tanto de símbolos de bloque, se pueden usar palabras estructurales: `entonces`, `hacer` y cierres como `fin si` o `fin funcion`.

Es una alternativa seria para enseñanza y lectura inicial. No debe confundirse con permitir frases españolas libres: seguiría siendo una gramática pequeña, exacta y tipada.

## 1. Aspecto general

```text
funcion sumar(a: entero, b: entero): entero
    retornar a + b
fin funcion

funcion principal(): entero
    sea cantidad: entero = 3
    si cantidad > 0 entonces
        imprimir(sumar(cantidad, 2))
    sino
        imprimir(0)
    fin si
    retornar 0
fin funcion
```

Los bloques no usan llaves. Las sentencias simples terminan en salto de línea. La indentación se recomienda para leer, pero no sustituye a los cierres explícitos.

El marcador `text` es deliberado: **no se presenta esta notación como fuente LÚMEN actualmente admitida**.

## 2. Gramática esquemática

```ebnf
Variable       = "sea", Identificador, [ ":", Tipo ], "=", Expresion, FinLinea ;
Parametro      = Identificador, ":", Tipo ;
Funcion        = "funcion", Identificador, "(", [ Parametros ], ")",
                 ":", Tipo, FinLinea, Cuerpo, "fin", "funcion", FinLinea ;
Condicional    = "si", Expresion, "entonces", FinLinea, Cuerpo,
                 [ "sino", FinLinea, Cuerpo ], "fin", "si", FinLinea ;
BucleMientras  = "mientras", Expresion, "hacer", FinLinea,
                 Cuerpo, "fin", "mientras", FinLinea ;
Transferencia  = "transferir", Identificador, "a", Identificador, FinLinea ;
```

Dentro de paréntesis y listas todavía abiertos, un salto de línea no terminaría la expresión. Esta regla de continuación sería parte obligatoria del diseño, no algo que el editor adivine.

No se aceptarían a la vez `fin`, `terminar`, `finalizar` y `acabar` como cierres equivalentes. Elegir palabras españolas no justifica añadir sinónimos gramaticales.

## 3. Transferencia como una única sentencia

```text
transferir origen a destino
```

La sentencia consumiría `origen` y crearía una nueva variable `destino` en el ámbito actual, con el tipo del valor. Exigiría un destino nuevo: no se añadiría también una variante que a veces declare y a veces sobrescriba según el nombre que encuentre.

No se admitirían simultáneamente `transferir(origen)` o un marcador simbólico como otras transferencias canónicas.

### Llamar a una función

```text
transferir datos a envio
procesar(envio)
```

La primera línea consume `datos`. La segunda conserva su significado de llamada por valor; **no consume automáticamente `envio`**.

### Retornar un valor

```text
transferir datos a salida
retornar salida
```

Ese paso adicional es un coste real. Evita la transferencia anidada dentro de expresiones, pero obliga a inventar nombres temporales cuando sólo se quiere pasar o retornar algo.

Los nombres `transferir` y los conectores de la nueva gramática tendrían que tener una política explícita de reserva y migración. No se propone que añadir palabras comunes como `a` deje de tener impacto sobre identificadores anteriores.

## 4. Programa comparable

**Pseudofuente de la alternativa C; no ejecutada.**

```text
funcion sumar(datos: lista<entero>): entero
    retornar datos[0] + datos[1]
fin funcion

funcion principal(): entero
    sea original: lista<entero> = [1, 2]
    sea copia = original
    transferir original a destino
    destino[0] = 5

    si sumar(destino) > 0 entonces
        imprimir(copia)
        imprimir(destino)
    fin si

    original = [9, 9]
    imprimir(original)
    retornar 0
fin funcion
```

Salida esperada después de implementar el diseño:

```text
[1, 2]
[5, 2]
[9, 9]
```

Las reglas de copia y de uso posterior son las mismas que en A y B. No se puntúa C por dar una seguridad de memoria diferente.

## 5. Qué aporta

### Lectura de límites

`fin si` dice qué construcción termina. En una impresión o una explicación oral, esa información puede ayudar más que una llave aislada.

### Transferencia explícita como paso

Se lee el origen y el destino en la misma línea. No hay una invalidación escondida dentro del tercer argumento de otra llamada.

### Vocabulario explicable

`si … entonces`, `mientras … hacer` y `transferir … a …` son relaciones comprensibles en español general. No proceden de traducir palabra por palabra nombres técnicos ingleses.

La alternativa no usa «dueño» para prometer exclusividad ni «consumir» como si debiera destruir el recurso.

## 6. Qué complica

### Más reglas de estructura

Hay que aprender cierres distintos para cada bloque, reglas de saltos de línea y continuidad de expresiones. Quitar llaves y punto y coma no elimina gramática: **la reemplaza por otras reglas**.

Si después se añaden funciones con entorno, selección de patrones y manejo de errores, también deben definirse sus cierres sin acumular excepciones. Este documento no afirma haber cerrado esa gramática completa.

### Menos composición

La transferencia sólo es una sentencia. Para anidarla en una llamada o retorno se crea un nombre temporal. No se añade una segunda grafía «corta», porque entonces desaparecería su ventaja de una forma única.

### Ceremonia repetida

Los cierres nombrados son claros, pero largos en código con muchos bloques pequeños. «Se puede leer como español» no implica «se puede revisar más rápido cuando crece».

### Migración extensa

Cambian los delimitadores de bloque, el papel de los saltos de línea, las firmas de función y la transferencia. Un formateador, herramientas y mensajes tendrían que reconocer todo el nuevo conjunto.

**No es una extensión aditiva pequeña.** Necesitaría un alcance y una transición propios, no sólo permiso para implementar invalidación del origen.

## 7. Errores y préstamos

La sentencia de transferencia hace visible el momento del consumo antes de una llamada posterior:

```text
transferir datos a envio
procesar(envio)
```

Si `procesar` falla, `datos` continúa consumido. No se recupera mágicamente por tener una sentencia de transferencia separada.

Restringir la operación a sentencias reduce las combinaciones de consumo y préstamo dentro de una misma lista de argumentos. Pero **no demuestra exclusividad, seguridad general entre hilos ni corrección de todo control de flujo**. Bucles, ramas y capturas siguen requiriendo análisis.

## 8. Evaluación con la misma rúbrica

| Criterio | Peso | Nota / 5 | Fundamento |
|---|---:|---:|---|
| S. Simplicidad | 25 | 3 | Palabras claras, pero más reglas de cierre, fin de línea y creación de destino. |
| L. Comprensión | 20 | 4 | Los pasos y cierres nombrados son explícitos; el anidamiento largo agrega carga visual. |
| U. No ambigüedad | 15 | 4 | Una transferencia como sentencia; aún exige cerrar cuidadosamente continuidad y conectores. |
| N. Español neutro | 15 | 5 | Relaciones legibles en español general, sin inferir garantías de memoria falsas. |
| R. Rapidez de trabajo | 10 | 2 | Cierres largos y temporales adicionales para llamadas y retornos. |
| X. Composición | 10 | 4 | Expresiones ordinarias siguen componiéndose; la transferencia no es una expresión. |
| M. Migración | 5 | 1 | Reforma general de bloques, firmas y léxico, además de reservas nominales. |
| **Total ponderado** | **100** | **71 / 100** | Estimación de diseño, no un resultado de comprensión medido. |

N=5 no se convierte automáticamente en L=5 o R=5: **son criterios distintos**. Una construcción puede sonar muy natural y seguir siendo más laboriosa al repetirse.

## Veredicto

Es defendible si la prioridad dominante es lectura inicial u oral de algoritmos. No es mi recomendación para la combinación pedida de sintaxis limpia, rápida y simple a medida que el programa crece.

La idea rescatable es mantener diagnósticos y explicaciones en español natural. No hace falta convertir todos los delimitadores del lenguaje en palabras para conseguirlo.
