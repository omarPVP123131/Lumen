# 5 de 5 — Evaluación comparada y recomendación

**Conclusión de diseño, no aprobación de implementación.**

## Serie completa

1. [Criterios y diagnóstico](01-criterios-y-diagnostico.md).
2. [A: continuidad sobria](02-alternativa-a-continuidad-sobria.md).
3. [B: un patrón de tipos](03-alternativa-b-un-patron-de-tipos.md).
4. [C: español estructurado](04-alternativa-c-espanol-estructurado.md).
5. Este documento: comparación, límites y recomendación.

## 1. Resumen de lo que se está eligiendo

| Decisión | A | B | C |
|---|---|---|---|
| Declaración explícita | `entero x = 3;` | `sea x: entero = 3;` | `sea x: entero = 3` |
| Parámetro | `entero x` | `x: entero` | `x: entero` |
| Resultado | Antes del nombre | Después de parámetros | Después de parámetros |
| Bloques | Llaves | Llaves | Cierres como `fin funcion` |
| Fin de sentencia | Punto y coma | Punto y coma | Salto de línea, con continuidad definida |
| Transferencia | Expresión `transferir(x)` | Expresión `transferir(x)` | Sentencia `transferir x a y` |
| Llamada con transferencia | Anidable | Anidable | Paso previo y nombre temporal |
| Ventaja principal | Continuidad | Uniformidad | Lectura inicial y oral |
| Coste principal | Irregularidades heredadas | Migración de firmas y declaraciones | Ceremonia y menor composición |

No se comparan tres implementaciones medidas: se comparan **tres diseños de superficie con la misma semántica de valores**.

## 2. Resultado con los pesos fijados antes de puntuar

Escala 1–5. Se pondera como `Σ(peso × nota / 5)`.

| Criterio | Peso | A | B | C |
|---|---:|---:|---:|---:|
| S. Simplicidad de reglas | 25 % | 4 | 5 | 3 |
| L. Lectura y comprensión | 20 % | 4 | 5 | 4 |
| U. Ausencia de ambigüedad | 15 % | 5 | 5 | 4 |
| N. Español neutro y natural | 15 % | 4 | 4 | 5 |
| R. Rapidez de trabajo | 10 % | 4 | 4 | 2 |
| X. Composición expresiva | 10 % | 5 | 5 | 4 |
| M. Coste de migración | 5 % | 4 | 1 | 1 |
| **Total / 100** | **100 %** | **85** | **91** | **71** |

Ejemplo de cálculo de B: `25 + 20 + 15 + 12 + 8 + 10 + 1 = 91`.

### Por qué gana B en esta rúbrica

No porque tenga más palabras españolas ni porque escriba siempre menos. Gana porque **reduce la variación entre variable, parámetro, campo y resultado**, sin abandonar la composición de expresiones. Ésa es la hipótesis principal del diseño.

### Por qué no recibe 100

La operación de transferencia necesita explicación, sus paréntesis recuerdan una llamada y hay una reserva de nombre que resolver. Además, la reforma de declaraciones sería amplia y no está autorizada por la decisión aditiva existente.

### Por qué C no gana sólo por su español

N pesa 15 %, no 100 %. La lectura natural de una línea no elimina el coste de repetir cierres largos o inventar temporales para transferir al pasar argumentos. No se penaliza usar español; se evalúan sus consecuencias estructurales.

### Incertidumbre de las notas

Son juicios razonados, no una precisión científica. Si B bajara un punto en S y otro en L, su resultado sería 82 y A quedaría por delante con 85. Por eso la recomendación necesita ejemplos revisados por lectores reales; la tabla no sustituye esa revisión.

## 3. Comprobaciones pequeñas y reproducibles

Se contaron los programas de la sección «Programa comparable» de los documentos 2, 3 y 4. Se cuentan caracteres Unicode, incluidos espacios de indentación, pero excluidos saltos de línea. No son bytes ni pulsaciones de teclado.

| Muestra | Caracteres sin saltos de línea | Líneas no vacías |
|---|---:|---:|
| A | 367 | 16 |
| B | 375 | 16 |
| C | 388 | 16 |

En esta muestra B usa ocho caracteres más que A y C usa veintiuno más que A. **No demuestra cuánto tarda alguien en escribirlas ni comprenderlas.** Además, al usar una transferencia a variable en las tres muestras, este programa no expone todo el coste de los temporales de C.

Para reproducir el conteo: extraer el primer bloque de código de la sección «Programa comparable» de cada documento y calcular `len(codigo.replace("\n", ""))` y el número de líneas cuyo `strip()` no está vacío.

## 4. Contraprueba: cuando importa sobre todo migrar

Para comprobar si la recomendación depende de los pesos, se usa un segundo escenario: S=20, L=15, U=10, N=10, R=10, X=5, M=30. Suma 100. **No reemplaza los pesos originales**: representa una prioridad distinta.

| Resultado | A | B | C |
|---|---:|---:|---:|
| Pesos originales | 85 | 91 | 71 |
| Migración con peso 30 % | 83 | 72 | 56 |

A pasa a ser la mejor. Eso confirma que hay dos preguntas distintas:

1. ¿Cuál parece un mejor diseño objetivo para una sintaxis coherente? **B.**
2. ¿Cuál cuesta menos aproximar desde la superficie actual? **A.**

Ninguna suma elimina los filtros de compatibilidad o de autorización.

## 5. Filtros: ninguna está lista para implementarse sin decisiones

| Filtro | A | B | C |
|---|---|---|---|
| F1. Efecto visible | Nombre reservado explícito | Igual que A | Sentencia explícita |
| F2. Sin trucos visuales | No hay doble significado por espacios | Igual que A | Una sola sentencia, no coexiste con A |
| F3. Una forma canónica | Sí como objetivo; retirada de redundancias requiere transición | Sí como objetivo | Sí; no agregar después variantes cortas |
| F4. Migración honesta | Reserva de nombre pendiente | Reserva y reforma pendientes | Léxico y reforma pendientes |
| F5. Sin garantías falsas | Sin exclusividad ni revocación de alias | Igual | Igual |
| F6. Alcance aprobado | Necesita cerrar colisiones para ser una adición aceptable | Reforma no autorizada | Reforma no autorizada |

Las puntuaciones describen los diseños una vez cumplidas sus condiciones. **No certifican que esas condiciones estén resueltas.** En particular, A no es automáticamente compatible por ser pequeña.

## 6. Pruebas de comprensión y control de flujo

Los siguientes fragmentos son notación de diseño. Las reglas de estado son comunes; no se ha ejecutado una implementación de ellas.

### 6.1 Origen consumido y reasignación

A y B:

```text
sea destino = transferir(origen);
imprimir(origen);       // Error: origen consumido.
origen = crear();       // Vuelve a estar disponible si termina correctamente.
imprimir(origen);       // Válido después de esa reasignación completa.
```

C:

```text
transferir origen a destino
imprimir(origen)        // Error: origen consumido.
origen = crear()        // Vuelve a estar disponible si termina correctamente.
imprimir(origen)
```

Si `crear()` falla, la asignación no restauró el origen. Una captura de ese error no puede usarlo como si tuviera valor.

### 6.2 Condicional: no basta analizar líneas consecutivas

A y B:

```text
si condicion {
    procesar(transferir(datos));
} sino {
    imprimir(datos);
}
imprimir(datos); // Error: alguna ruta llega con datos consumido.
```

C:

```text
si condicion entonces
    transferir datos a envio
    procesar(envio)
sino
    imprimir(datos)
fin si
imprimir(datos)  // Mismo error.
```

El `sino` puede usar `datos`, porque la otra rama no se ha ejecutado en esa ruta. El punto posterior debe combinar los estados de ambas rutas. Este ejemplo permite comprobar tanto rechazos insuficientes como rechazos excesivos.

### 6.3 Bucle: considerar una segunda iteración

A y B:

```text
mientras continuar() {
    procesar(transferir(datos));
} // Rechazar: una iteración posterior podría volver a consumir datos.
```

C:

```text
mientras continuar() hacer
    transferir datos a envio
    procesar(envio)
fin mientras
```

Mismo rechazo, si no se restablece `datos` antes de cada vuelta que pueda volver a usarlo. El análisis debe considerar también salidas, continuaciones y errores; no basta ver una asignación escrita en algún lugar del cuerpo.

### 6.4 Error posterior al consumo

En A/B, si `procesar(transferir(datos))` alcanza la transferencia y después falla la función, `datos` sigue consumido. En C, si falla la llamada posterior a `transferir datos a envio`, ocurre lo mismo.

Estos documentos no inventan otra sintaxis de manejo de errores. La implementación futura deberá integrar estos estados con el mecanismo existente de intento y captura y sus rutas excepcionales.

### 6.5 Tipos compuestos y funciones con entorno

A conserva la posición actual de tipos en parámetros y firmas. B la unifica como en este ejemplo:

```text
estructura Caja {
    datos: lista<entero>
}

sea factor = 2;
sea multiplicar = funcion(valor: entero): entero {
    retornar valor * factor;
};
```

Para que C sea comparable sin ocultar una segunda sintaxis abreviada, su construcción correspondiente sería:

```text
estructura Caja
    datos: lista<entero>
fin estructura

sea factor = 2
sea multiplicar = funcion(valor: entero): entero
    retornar valor * factor
fin funcion
```

La expresión de función anónima de C termina con `fin funcion`; el salto de línea termina la declaración envolvente. Esta excepción estructural respecto de expresiones de una línea debe formar parte de su gramática completa. Es uno de los motivos para no otorgarle S=5.

Ninguna de las tres alternativas cambia por su cuenta la semántica de capturas: copiar la misma función con entorno mantiene la identidad compartida de esa instancia. Consumir desde una función reinvocable una variable capturada sigue fuera de la primera operación propuesta hasta definirlo correctamente.

### 6.6 Recursos y alias previos

```text
sea alias = conexion;
sea envio = transferir(conexion);
```

Notación A/B. En C, la segunda línea sería `transferir conexion a envio`.

- `conexion` queda consumida.
- `alias` y `envio` siguen refiriéndose al mismo recurso TCP.
- Cerrar mediante uno afecta al recurso compartido.
- La transferencia **no** demuestra que `envio` sea su única referencia.

Este ejemplo debe acompañar cualquier explicación pública: evita que una palabra amistosa prometa un modelo de exclusividad que no existe.

## 7. Nombres: recomendación concreta de español

| Concepto | Expresión pública preferida | Qué evitar como explicación principal |
|---|---|---|
| Source binding consumed | «La variable de origen queda consumida hasta reasignarla» | «El owner fue movido» |
| Prior aliases survive | «Las referencias anteriores siguen siendo válidas» | «El destino adquiere toda la propiedad» |
| Closure | «Función con entorno» | Confundir «cierre» de función con cerrar un recurso |
| Copy semantics | «Copia por valor; cambios independientes en compuestos ordinarios» | Prometer una copia física inmediata de toda la memoria |
| Restore usability | «Asigna un valor nuevo antes de volver a usarla» | Nuevas palabras clave como `revivir` o `recuperar` |

Para introducir la operación a una persona nueva usaría primero una frase sin jerga:

> Entrega este valor a otro uso y deja de usar el nombre anterior. Si necesitas ese nombre después, asígnale un valor nuevo. Las copias que ya existían no desaparecen.

Después se presenta el término técnico «consumir la variable de origen». La explicación parte del comportamiento, no de traducir ownership ni move.

No cierro aquí los nombres ingleses. El proyecto bilingüe debe definirlos con el mismo contrato, sin exigir que todas las frases españolas imiten ese idioma.

## 8. Recomendación final

**Recomiendo B como dirección de diseño**, por estas razones, en orden:

1. Un mismo patrón `nombre: Tipo` sirve en más lugares.
2. Declarar con inferencia o con tipo explícito deja de cambiar la forma principal.
3. Funciones nombradas y anónimas siguen el mismo orden.
4. La transferencia tiene una sola forma y se compone en expresiones.
5. El español explica conceptos reales sin llenar cada instrucción de conectores.

**Recomiendo A sólo si se decide mantener la superficie actual y minimizar el cambio inmediato.** Es un compromiso defendible, no un fracaso: conserva claridad localizada sin emprender una reforma general. Sigue pendiente resolver la reserva de `transferir` de manera compatible o pedir autorización para una transición explícita.

**No recomiendo C como sintaxis general por defecto** para estas prioridades conjuntas. Su claridad oral no compensa aquí la ceremonia y la menor composición. Puede aportar ideas a documentación y diagnósticos sin convertirse en otra superficie oficial que mantener.

## 9. Qué tendría que pasar antes de escribir el compilador

1. Elegir entre mejorar localmente y aprobar una dirección integral; esta serie no da ese permiso.
2. Cerrar palabras reservadas, nombres en conflicto y estrategia bilingüe.
3. Especificar gramática completa de las construcciones afectadas y diagnósticos esperados, sin tres estilos permanentes equivalentes.
4. Revisar ejemplos de ramas, bucles, intentos, capturas y préstamos, incluidos los rechazos.
5. Someter los mismos ejercicios a lectores de varias regiones hispanohablantes: localizar efectos, predecir usos válidos y corregir errores. Registrar aciertos, tiempos y explicaciones antes de atribuir ventajas medidas.
6. Acordar transición, pruebas y alcance de implementación por separado.

**Estado al entregar:** cinco documentos de diseño. No se ha cambiado el compilador, no se ha incrementado VERSION y ninguna alternativa queda adoptada automáticamente. La propuesta contextual anterior queda retirada como candidata vigente; se conserva sólo como antecedente.
