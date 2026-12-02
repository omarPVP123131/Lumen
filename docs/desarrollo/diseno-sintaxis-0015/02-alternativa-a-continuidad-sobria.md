# 2 de 5 — Alternativa A: continuidad sobria

**Propuesta de diseño; no implementada.** [Criterios comunes](01-criterios-y-diagnostico.md) · [Comparación final](05-evaluacion-comparada-y-recomendacion.md).

## Tesis

Se puede hacer LÚMEN más claro sin rediseñar todas sus declaraciones: conservar las estructuras conocidas, elegir una forma canónica y añadir **una sola expresión inequívoca de transferencia**.

Esta alternativa favorece continuidad con el código actual. Su límite es que deja algunas irregularidades históricas en las posiciones de los tipos.

## 1. Sintaxis característica

```lumen
sea cantidad = 3;
entero limite = 10;

funcion entero sumar(entero a, entero b) {
    retornar a + b;
}

estructura Caja {
    datos: lista<entero>
}
```

- Llaves para bloques y punto y coma para sentencias simples.
- Firma nombrada existente: `funcion Tipo nombre(Tipo parametro)`.
- `sea` para inferencia y la declaración tipada actual para el tipo explícito.
- Una única forma canónica de función anónima: `funcion(...) { ... }`, respetando las reglas de tipos que se cierren para ella. Las formas anteriores alternativas no se retiran sin migración.
- Sin convertir el lenguaje en frases con conectores obligatorios en cada instrucción.

## 2. Transferencia: una forma, un significado

```lumen
sea destino = transferir(origen);
procesar(transferir(origen));
retornar transferir(origen);
```

**Aquí `transferir` sería una operación reservada del lenguaje**, no una función normal reemplazable por el usuario. No existiría otra operación distinta escrita `transferir origen`. Tampoco se permitiría que una declaración del usuario cambiara el efecto de esa misma forma.

Los paréntesis delimitan exactamente el origen. Añadir o quitar un espacio antes de ellos no cambia el significado.

### Gramática mínima de la operación

```ebnf
Transferencia = "transferir", "(", Identificador, ")" ;
```

Se integra como expresión primaria. El argumento inicial debe nombrar una variable local o un parámetro por valor permitido; no se prometen globales, consumo parcial ni transferencia de préstamos activos.

```lumen
sea destino = transferir(origen);       // Propuesto: válido.
sea hoja = transferir(caja.datos);      // Rechazado inicialmente: origen parcial.
sea otro = transferir(fabricar());      // Rechazado: no consume una variable nombrada.
```

Esto se parece visualmente a una llamada, como otras construcciones con argumentos, pero su nombre no puede redefinirse. **Ese coste de reservar el nombre debe pagarse de forma explícita**, no esconderse en la resolución de símbolos.

## 3. Programa comparable

**Ejemplo propuesto, no ejecución realizada.**

```lumen
funcion entero sumar(lista<entero> datos) {
    retornar datos[0] + datos[1];
}

funcion entero principal() {
    lista<entero> original = [1, 2];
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

Salida esperada tras implementar la propuesta:

```text
[1, 2]
[5, 2]
[9, 9]
```

`original` no puede leerse entre la transferencia y su reasignación. `copia` sigue siendo independiente ante mutaciones. El paso ordinario `sumar(destino)` no consume `destino`.

## 4. ¿Por qué puede ser simple?

### Argumento favorable

La mayoría de un programa anterior permanece igual. La regla nueva cabe en una frase: **`transferir(variable)` entrega el valor y deja esa variable consumida**.

La misma expresión sirve para inicializar, pasar un argumento y retornar. No hacen falta nombres temporales sólo para satisfacer la gramática. Los paréntesis separan el origen de cualquier expresión contigua:

```lumen
sea siguiente = transferir(cantidad) + 1;
```

Se consume `cantidad`; no una suma entera. El chequeo de tipos ordinario sigue aplicándose.

### Objeción principal

«Se parece a una función» es una objeción real: el lector debe aprender que este nombre tiene un efecto estático especial. La propuesta lo hace visible mediante un nombre de operación estable y no redefinible, pero no elimina ese aprendizaje.

La objeción se volvería inaceptable si unas veces `transferir(x)` consumiera y otras no según qué función resolviera el nombre. **Esa variante se descarta.**

## 5. Español neutro

Se elige `transferir` por su significado de entrega. No se lo presenta como traducción de mover bits ni como transferencia de propiedad exclusiva.

Ejemplo de diagnóstico pensado para una persona:

> No puedes usar «original»: su valor se transfirió en la línea indicada. Asígnale un valor nuevo antes de volver a usarla.

Evitaríamos mensajes como «use-after-move del owner» o «binding afín consumido». Esos términos pueden aparecer en documentación interna, no ser la explicación principal.

El resto de la sintaxis conserva términos ya comprensibles en contexto: `funcion`, `retornar`, `si`, `sino`, `para`, `sea`. No se añaden sinónimos para que cada construcción «suene más española».

## 6. Costes que no resuelve

1. **Posición del tipo:** `entero x`, parámetros `entero x`, pero campos `x: entero`.
2. **Dos formas de declaración:** inferida con `sea`, tipada sin ella.
3. **Reserva de nombre:** podrían existir funciones, variables, campos o tipos llamados `transferir` en programas del usuario.
4. **Memoria estática:** ramas, bucles, errores, capturas y préstamos siguen requiriendo análisis real. La sintaxis no lo sustituye.
5. **Sintaxis histórica redundante:** para dejar una sola forma canónica de funciones anónimas debe acordarse una retirada gradual de otras formas, no borrarlas en este documento.

## 7. Migración y compatibilidad: condición indispensable

La modificación es pequeña en número de reglas, **pero no se puede llamar absolutamente aditiva si se reserva un identificador que antes era libre**.

Antes de adoptar esta A habría que:

- Inventariar los usos del nombre en proyecto, biblioteca y ejemplos; no asumir que ese inventario conoce todo el código externo.
- Diagnosticar colisiones antes de ejecutar, sin cambiar una llamada antigua por una transferencia.
- Proponer una transición o versión de lenguaje explícita y aprobarla.
- No crear, como solución permanente, escapes, llamadas «normales» al mismo nombre y varias grafías nuevas para la misma operación.

Si el requisito fuese no afectar **ningún** identificador previamente válido, esta propuesta no queda lista para implementar. Haría falta otra solución de espacio de nombres o de versionado, que también tiene un coste de comprensión.

## 8. Evaluación según la misma rúbrica

| Criterio | Peso | Nota / 5 | Fundamento |
|---|---:|---:|---|
| S. Simplicidad | 25 | 4 | Una operación nueva; conserva varias posiciones históricas para el tipo. |
| L. Comprensión | 20 | 4 | Familiar y compacta; hay que reconocer una operación especial con apariencia de llamada. |
| U. No ambigüedad | 15 | 5 | Una grafía y un significado, siempre que se cierre realmente la reserva y no se permita redefinirla. |
| N. Español neutro | 15 | 4 | El verbo es razonable; requiere explicar consumo frente a exclusividad. |
| R. Rapidez de trabajo | 10 | 4 | Poca ceremonia; composición directa en expresiones. |
| X. Composición | 10 | 5 | La misma forma sirve en inicialización, llamada y retorno. |
| M. Migración | 5 | 4 | Coste localizado frente a una reforma global, pero las colisiones siguen bloqueando la adopción automática. |
| **Total ponderado** | **100** | **85 / 100** | Estimación de diseño, no resultado de un estudio con usuarios. |

U=5 describe la alternativa **con su condición de reserva resuelta**; no es una certificación de un parser inexistente. M=4 compara la extensión localizada con las otras alternativas, no promete compatibilidad universal.

## Veredicto

Es la mejor candidata **si se busca cambiar lo mínimo de la superficie actual**. No es la solución que más unifica el lenguaje. Su adopción exige aprobar la política de colisiones; no debe volver a la trampa retirada de distinguir `transferir x` de `transferir(x)`.
