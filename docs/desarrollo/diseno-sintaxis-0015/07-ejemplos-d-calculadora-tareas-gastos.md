# Propuesta D revisada — Tres programas para leer la sintaxis

**Ejemplos de diseño, no programas compilados ni funciones nuevas ya disponibles.** Se ajustó la [propuesta D](06-propuesta-d-sintesis-coherente.md): parámetros y resultado inferidos cuando se omiten, anotaciones opcionales y `principal` sin `retornar 0` obligatorio.

[English examples](09-reading-examples-calculator-tasks-expenses.en.md).

Los tres programas son independientes. Cada bloque representa un archivo distinto. No se concatenan ni se ejecuta `principal()` a mano: el lanzador propuesto la llama una vez.

## Antes de leer: qué cambió

```text
funcion hola() {
    imprimir("hola");
}

funcion sumar(a, b) {
    retornar a + b;
}
```

`hola` devuelve `vacio`; `sumar(10, 20)` tiene entradas y resultado enteros. Las llamadas aportan tipos concretos y el cuerpo impone sus restricciones. No hay que escribir todas las anotaciones, pero se pueden usar para documentar o restringir el contrato. La primera llamada no fija las posteriores.

```text
funcion sumar(a: entero, b: entero): entero {
    retornar a + b;
}
```

`retornar` sigue siendo necesario para entregar un valor. Inferir el tipo no significa devolver automáticamente la última expresión.

### Convención de consola para estas muestras

Para concentrarnos en cómo se lee el programa, los tres ejemplos usan una **interfaz de biblioteca propuesta**, `consola.nv`. Ese módulo no se implementa ni se entrega aquí como biblioteca disponible; su importación forma parte del diseño de las muestras.

| Llamada propuesta | Contrato utilizado |
|---|---|
| `consola_pedir_texto(mensaje)` | Muestra el mensaje, lee una línea y devuelve `texto` sin el salto final. |
| `consola_pedir_entero(mensaje)` | Solicita un entero; una entrada inválida muestra una explicación y vuelve a preguntar. |
| `consola_pedir_decimal(mensaje)` | Solicita un decimal con punto; una entrada inválida vuelve a preguntar. |

Los lectores numéricos deben rechazar valores fuera de rango y entradas parciales, no transformarlas silenciosamente en cero. Ante fin de entrada o error de lectura, las tres funciones propagan un error en vez de repetir indefinidamente. Los programas lo atienden al cerrar la sesión.

`imprimir`, `a_texto`, `largo`, listas, estructuras y `.agregar` proceden del vocabulario ya presente en el proyecto. Eso **no certifica** que la combinación con las firmas nuevas y la inferencia ya compile. La interfaz de consola y su manejo de errores requieren especificación y pruebas propias.

No se añaden palabras clave `pedir` ni `mostrar`: las solicitudes son llamadas normales de biblioteca.

---

## 1. Calculadora de terminal

Permite sumar, restar, multiplicar y dividir. Atiende división por cero y operador desconocido con un resultado explícito. Usamos decimales para que `5 / 2` no se confunda con división entera.

### Archivo: `calculadora.nv` — fuente propuesta

```text
importar "consola.nv";

funcion calcular(a, operador, b) {
    si operador == "+" {
        retornar exito(a + b);
    }

    si operador == "-" {
        retornar exito(a - b);
    }

    si operador == "*" {
        retornar exito(a * b);
    }

    si operador == "/" {
        si b == 0.0 {
            retornar error("No se puede dividir entre cero.");
        }
        retornar exito(a / b);
    }

    retornar error("Operador desconocido. Usa +, -, * o /.");
}

funcion ejecutar() {
    imprimir("CALCULADORA");

    mientras verdadero {
        sea operador = consola_pedir_texto("Operador (+, -, *, /) o salir:");

        si operador == "salir" {
            retornar;
        }

        sea a = consola_pedir_decimal("Primer número:");
        sea b = consola_pedir_decimal("Segundo número:");
        sea respuesta = calcular(a, operador, b);

        elegir (respuesta) {
            caso exito(valor): {
                imprimir("Resultado: " + a_texto(valor));
            }
            caso error(mensaje): {
                imprimir(mensaje);
            }
        }
    }
}

funcion principal() {
    intentar {
        ejecutar();
    } atrapar (motivo) {
        imprimir("La sesión terminó por fin de entrada o un error.");
        imprimir(motivo);
    }
}
```

### Lectura de la sintaxis

- `calcular` omite todos los tipos. Sus llamadas reciben dos decimales y un texto; las operaciones del cuerpo y sus retornos permiten inferir `resultado<decimal, texto>` para esos usos.
- `exito` y `error` contribuyen conjuntamente a resolver ambos componentes del resultado. Cuando no haya información suficiente, será necesaria una anotación.
- `ejecutar` y `principal` omiten `: vacio`.
- `retornar;` sale de la sesión sin devolver un valor.
- `elegir` separa el cálculo satisfactorio del error esperado; no se trata la división por cero como un resultado numérico.
- No se usa `transferir`: esta aplicación no necesita consumir variables explícitamente.

Ejemplo de interacción esperada:

```text
Operador (+, -, *, /) o salir:
> /
Primer número:
> 5
Segundo número:
> 2
Resultado: 2.5
```

El aspecto exacto de los decimales dependerá del contrato de formato de `a_texto`; esta transcripción representa el valor esperado. Esta calculadora no promete aritmética decimal exacta, precisión financiera ni una política nueva de desbordamiento.

---

## 2. Lista de tareas

Permite agregar, listar, completar y eliminar tareas. Los números que ve la persona empiezan en 1; los índices de las listas empiezan en 0. Las tareas se guardan sólo durante la sesión.

### Archivo: `tareas.nv` — fuente propuesta

```text
importar "consola.nv";

estructura Tarea {
    titulo: texto,
    completada: booleano
}

funcion mostrar_tareas(tareas) {
    si largo(tareas) == 0 {
        imprimir("Todavía no hay tareas.");
        retornar;
    }

    sea indice = 0;
    mientras indice < largo(tareas) {
        sea tarea = tareas[indice];
        sea marca = "[ ] ";

        si tarea.completada {
            marca = "[x] ";
        }

        imprimir(a_texto(indice + 1) + ". " + marca + tarea.titulo);
        indice = indice + 1;
    }
}

funcion agregar_tarea(tareas, titulo) {
    si titulo == "" {
        imprimir("El título no puede estar vacío.");
        retornar tareas;
    }

    tareas.agregar(Tarea {
        titulo: titulo,
        completada: falso
    });

    retornar tareas;
}

funcion completar_tarea(tareas, posicion) {
    sea indice = posicion - 1;

    si indice < 0 || indice >= largo(tareas) {
        imprimir("No existe una tarea con ese número.");
        retornar tareas;
    }

    sea tarea = tareas[indice];
    tarea.completada = verdadero;
    tareas[indice] = tarea;

    retornar tareas;
}

funcion eliminar_tarea(tareas, posicion) {
    sea indice_elegido = posicion - 1;

    si indice_elegido < 0 || indice_elegido >= largo(tareas) {
        imprimir("No existe una tarea con ese número.");
        retornar tareas;
    }

    sea restantes: lista<Tarea> = [];
    sea indice = 0;

    mientras indice < largo(tareas) {
        si indice != indice_elegido {
            restantes.agregar(tareas[indice]);
        }
        indice = indice + 1;
    }

    retornar restantes;
}

funcion ejecutar() {
    sea tareas: lista<Tarea> = [];

    mientras verdadero {
        imprimir("1. Ver tareas");
        imprimir("2. Agregar tarea");
        imprimir("3. Completar tarea");
        imprimir("4. Eliminar tarea");
        imprimir("0. Salir");

        sea eleccion = consola_pedir_texto("Elige una opción:");

        si eleccion == "0" {
            retornar;
        } sino si eleccion == "1" {
            mostrar_tareas(tareas);
        } sino si eleccion == "2" {
            sea titulo = consola_pedir_texto("Título de la tarea:");
            tareas = agregar_tarea(tareas, titulo);
        } sino si eleccion == "3" {
            mostrar_tareas(tareas);
            sea posicion = consola_pedir_entero("Número de la tarea:");
            tareas = completar_tarea(tareas, posicion);
        } sino si eleccion == "4" {
            mostrar_tareas(tareas);
            sea posicion = consola_pedir_entero("Número de la tarea:");
            tareas = eliminar_tarea(tareas, posicion);
        } sino {
            imprimir("Opción desconocida.");
        }
    }
}

funcion principal() {
    intentar {
        ejecutar();
    } atrapar (motivo) {
        imprimir("La sesión terminó por fin de entrada o un error.");
        imprimir(motivo);
    }
}
```

### Lectura de la sintaxis

- Las llamadas aportan `lista<Tarea>` y una posición entera; el cuerpo comprueba índices, campos y operaciones. Las funciones que transforman tareas infieren `lista<Tarea>` como resultado para estos usos.
- `sea tareas: lista<Tarea> = [];` sí anota el tipo: una lista vacía por sí sola no indica qué elementos contendrá.
- `tareas = completar_tarea(tareas, posicion);` hace visible que recibimos una lista actualizada. No se supone que pasar un compuesto por valor modifique silenciosamente el del llamador.
- Se copia la tarea elegida, se cambia y se vuelve a guardar. Eso deja clara la relación entre valores sin introducir referencias o préstamos sólo para este ejemplo.
- `sino si` es un condicional dentro de la rama `sino`, no otra familia de decisiones.
- Eliminar reconstruye la lista para no inventar un método de eliminación no especificado en la muestra. No es una promesa de implementación óptima.

Después de agregar dos tareas y completar la primera, se esperaría:

```text
1. [x] Comprar pan
2. [ ] Leer un capítulo
```

El número es una posición de la lista, no una identidad permanente: al eliminar, las posiciones siguientes cambian. El ejemplo no incluye persistencia, usuarios, fechas ni sincronización. Un título compuesto sólo de espacios todavía se acepta; una aplicación final debería decidir su normalización expresamente.

---

## 3. Registro de gastos con presupuesto

Elegí este programa porque muestra estructuras, listas, funciones que devuelven valores y una regla de negocio sencilla. Los importes se guardan como **centavos enteros**, no como decimales binarios aproximados.

Se introduce el importe en centavos para no ocultar un analizador de moneda todavía no especificado. No es una aplicación financiera de producción.

### Archivo: `gastos.nv` — fuente propuesta

```text
importar "consola.nv";

estructura Gasto {
    concepto: texto,
    centavos: entero
}

funcion total_gastado(gastos) {
    sea total = 0;
    sea indice = 0;

    mientras indice < largo(gastos) {
        total = total + gastos[indice].centavos;
        indice = indice + 1;
    }

    retornar total;
}

funcion registrar_gasto(gastos, concepto, centavos) {
    si concepto == "" {
        imprimir("El concepto no puede estar vacío.");
        retornar gastos;
    }

    si centavos <= 0 {
        imprimir("El importe debe ser mayor que cero.");
        retornar gastos;
    }

    gastos.agregar(Gasto {
        concepto: concepto,
        centavos: centavos
    });

    retornar gastos;
}

funcion mostrar_resumen(gastos, presupuesto) {
    sea indice = 0;

    mientras indice < largo(gastos) {
        sea gasto = gastos[indice];
        imprimir(gasto.concepto + ": " + a_texto(gasto.centavos) + " centavos");
        indice = indice + 1;
    }

    sea total = total_gastado(gastos);
    sea disponible = presupuesto - total;

    imprimir("Total: " + a_texto(total) + " centavos");

    si disponible >= 0 {
        imprimir("Disponible: " + a_texto(disponible) + " centavos");
    } sino {
        imprimir("Exceso: " + a_texto(total - presupuesto) + " centavos");
    }
}

funcion ejecutar() {
    sea presupuesto = consola_pedir_entero("Presupuesto en centavos:");

    mientras presupuesto < 0 {
        imprimir("El presupuesto no puede ser negativo.");
        presupuesto = consola_pedir_entero("Presupuesto en centavos:");
    }

    sea gastos: lista<Gasto> = [];

    mientras verdadero {
        imprimir("1. Registrar gasto");
        imprimir("2. Ver resumen");
        imprimir("0. Salir");

        sea eleccion = consola_pedir_texto("Elige una opción:");

        si eleccion == "0" {
            retornar;
        } sino si eleccion == "1" {
            sea concepto = consola_pedir_texto("Concepto:");
            sea centavos = consola_pedir_entero("Importe en centavos:");
            gastos = registrar_gasto(gastos, concepto, centavos);
        } sino si eleccion == "2" {
            mostrar_resumen(gastos, presupuesto);
        } sino {
            imprimir("Opción desconocida.");
        }
    }
}

funcion principal() {
    intentar {
        ejecutar();
    } atrapar (motivo) {
        imprimir("La sesión terminó por fin de entrada o un error.");
        imprimir(motivo);
    }
}
```

### Lectura de la sintaxis

- `total_gastado` infiere `entero`.
- `registrar_gasto` infiere `lista<Gasto>`.
- `mostrar_resumen`, `ejecutar` y `principal` infieren `vacio`.
- Un resultado calculado necesita `retornar total;`; una función que sólo imprime no necesita devolver cero.
- Los nombres explican la regla de negocio, no la representación interna del compilador.

Con presupuesto 10000, un gasto de transporte de 1500 y otro de comida de 3200:

```text
Transporte: 1500 centavos
Comida: 3200 centavos
Total: 4700 centavos
Disponible: 5300 centavos
```

Los importes deben caber en `entero`, incluidas sumas y restas. El ejemplo no demuestra control de desbordamiento ni define una política monetaria general. Los datos se pierden al terminar la sesión.

---

## Qué decisiones se ven al leer los tres

| Situación | Regla elegida |
|---|---|
| Variable cuyo tipo se deduce del valor | `sea total = 0;` |
| Colección vacía sin información de elementos | `sea gastos: lista<Gasto> = [];` |
| Función con retorno sencillo | Inferir resultado; escribir `retornar valor;`. |
| Parámetros | Omitir tipos si el cuerpo y sus usos permiten comprobarlos. |
| Resultado parametrizado | Combinar información de `exito`, `error` y contexto; anotar si no basta. |
| Función sin resultado | Omitir `: vacio`; no añadir un cero ceremonial. |
| Salir antes de una función sin resultado | `retornar;` |
| Usar la lista transformada | Asignar explícitamente el resultado. |
| Inicio del programa | Una `principal`, invocada por el lanzador. |
| Error de dominio esperado | `resultado` con `exito` o `error`. |
| Error de entrada que cierra la sesión | Atenderlo con `intentar` / `atrapar`. |

Los ejemplos atienden el error de sesión y terminan normalmente: al estar atendido, no es el caso de error sin capturar que obliga al lanzador a señalar fallo. Una aplicación que necesite códigos de salida diferenciados debe expresarlos con un `principal` entero y cubrir todas sus rutas.

## Lo que no se ha hecho

No se modificó el compilador, no se implementó el módulo de consola, no se ejecutaron estos programas y no se adoptó una migración de sintaxis. Los fragmentos sirven para evaluar **cómo se lee la propuesta revisada** antes de implementarla. VERSION se conserva en 3.102.1.
