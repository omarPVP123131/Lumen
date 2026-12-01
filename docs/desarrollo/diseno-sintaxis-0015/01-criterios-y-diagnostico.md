# 1 de 5 — Criterios y diagnóstico de una sintaxis simple

**Documento de diseño, no gramática implementada.** Esta serie responde a la petición de argumentar alternativas y evaluarlas con criterios explícitos. No se cambia el compilador, VERSION ni ningún snapshot sellado.

## Recorrido de los cinco documentos

1. **Este documento:** qué significa «simple, limpia, rápida y entendible» y cómo se compara.
2. [Alternativa A: continuidad sobria](02-alternativa-a-continuidad-sobria.md): conservar la estructura actual y eliminar excepciones nuevas.
3. [Alternativa B: un patrón de tipos](03-alternativa-b-un-patron-de-tipos.md): nombre primero, tipo después y una sola forma para cada construcción.
4. [Alternativa C: español estructurado](04-alternativa-c-espanol-estructurado.md): bloques con palabras de apertura/cierre y transferencia como sentencia.
5. [Evaluación y recomendación](05-evaluacion-comparada-y-recomendacion.md): puntuación, sensibilidad, costes y conclusión.

Son **tres alternativas coherentes de superficie del lenguaje**, no tres traducciones de la palabra inglesa `move`. Comparten las mismas reglas de valores y recursos para que no se atribuya a la grafía una ventaja que proviene de cambiar la semántica.

## 1. Qué quedó mal en la propuesta anterior

La distinción retirada era ésta:

```text
transferir origen     → operación que invalida una variable
transferir(origen)    → llamada ordinaria que podría no invalidarla
```

Aunque pudiera distinguirse en un parser, era una mala regla para quien lee el programa. Exigía recordar una excepción para dos formas visualmente próximas. Además, preservaba nombres antiguos a costa de complicar la capacidad nueva.

**La propuesta prefija queda retirada como candidata recomendada.** No se reutiliza a escondidas en estas alternativas. El archivo anterior se conserva como historia de diseño, no como especificación vigente.

Otro error habría sido concluir que basta sustituir `dueno` por una palabra más española. El problema es definir qué operación ocurre y cuándo deja de poder usarse una variable, no escoger una traducción literal de ownership.

## 2. Decisiones semánticas que se mantienen fijas

Estas decisiones proceden de la elección del usuario, no de la puntuación de esta serie:

- Memoria automática; sin punteros ni liberación manual públicos.
- La transferencia explícita invalida la variable de origen hasta una reasignación completa válida.
- Las copias previas siguen siendo válidas. Una lista copiada sigue aislada ante mutaciones; un alias previo de un socket conserva identidad y cierre compartidos.
- Consumir una variable **no equivale a adquirir propiedad exclusiva del objeto**.
- Una excepción posterior no deshace el consumo ya realizado.
- Ramas, bucles, capturas y préstamos requieren análisis estático; una palabra sencilla no elimina esa complejidad del compilador.
- La incorporación aditiva fue la migración elegida. Una reforma general incompatible necesita una decisión adicional; no se supone autorizada por pedir estas alternativas.
- Español e inglés deben tener semántica equivalente. No se exige que la explicación española copie la estructura de una frase inglesa.

## 3. Filtros antes de puntuar

Una alternativa no queda autorizada por obtener muchos puntos. Primero debe cumplir estos filtros:

| Filtro | Condición exigida |
|---|---|
| F1. Efecto visible | La transferencia se reconoce donde se escribe; no hay consumo implícito por una llamada aparentemente ordinaria a otra función. |
| F2. Sin trucos visuales | Un espacio o una variante casi idéntica de paréntesis no debe decidir si una variable queda utilizable. |
| F3. Una forma canónica | No añadir varios verbos, símbolos y construcciones equivalentes para la misma operación. |
| F4. Migración honesta | No reinterpretar silenciosamente programas antiguos. Una colisión debe detectarse y tener un plan explícito. |
| F5. Capacidad real | No llamar «exclusivo», «inmutable» o «seguro entre hilos» a algo que no se comprueba. |
| F6. Alcance aprobado | Una reforma incompatible puede estudiarse, pero no implementarse bajo una autorización sólo aditiva. |

F4 no significa fingir que reservar un nombre público es gratis. Si se propone reservar `transferir`, también hay que reconocer las funciones antiguas que podrían tener ese nombre.

## 4. Criterios ponderados

Se eligen los siguientes pesos porque el objetivo principal es comprender y predecir el código. La brevedad tiene valor, pero no suficiente para premiar una notación críptica.

| Criterio | Peso | Pregunta que se evalúa |
|---|---:|---|
| S. Simplicidad de reglas | 25 % | ¿Cuántas reglas y excepciones necesita aprender y recordar una persona? |
| L. Lectura y comprensión | 20 % | ¿Se identifican declaración, tipo, acción y efecto sin volver atrás o conocer una excepción? |
| U. Ausencia de ambigüedad | 15 % | ¿Dos formas cercanas sugieren efectos distintos? ¿El origen del consumo es inequívoco? |
| N. Español neutro y natural | 15 % | ¿Las palabras explican el concepto sin localismos ni calcos engañosos del inglés? |
| R. Rapidez de trabajo | 10 % | ¿Se puede escribir, revisar y corregir con poca ceremonia y poca búsqueda visual? |
| X. Composición expresiva | 10 % | ¿La misma regla sirve en variables, llamadas, retornos y funciones con entorno sin atajos adicionales? |
| M. Coste de migración | 5 % | ¿Cuánto código, material didáctico y herramientas habría que revisar? |
| **Total** | **100 %** | |

Una escala de cinco puntos se aplica de forma consistente:

- **1:** coste alto o problema grave en los ejemplos centrales.
- **2:** utilizable con varias explicaciones o excepciones importantes.
- **3:** solución razonable, pero con un compromiso visible que se repite.
- **4:** clara y consistente, con un coste localizado y explicable.
- **5:** satisface especialmente bien el criterio en el alcance comparado, sin excepción central conocida.

Fórmula: **nota sobre 100 = Σ(peso × puntuación / 5)**.

Los pesos son una elección de diseño; las puntuaciones son juicios argumentados. **No son mediciones de aprendizaje ni resultados de pruebas con usuarios.** Una diferencia de uno o dos puntos no demostraría superioridad objetiva.

## 5. Qué significa «rápida» aquí

Se separan tres cosas:

1. **Escribir:** caracteres, símbolos y nombres temporales necesarios.
2. **Leer y revisar:** localizar tipos, límites de bloques y operaciones que invalidan variables.
3. **Ejecutar:** rendimiento del programa compilado.

Sólo las dos primeras se evalúan en R. **Ninguna de estas grafías demuestra un programa más rápido al ejecutarse.** Eso dependería del análisis, IR y runtimes y exigiría benchmarks aparte.

Una expresión de tres caracteres puede escribirse pronto y tardar más en entenderse. Una frase larga puede ser obvia una vez y fatigante al repetirse en cien llamadas. No se decide por el menor número de teclas.

## 6. Español neutro no es programar como si se dictara una carta

Preferimos términos que describen la operación:

- **Variable:** nombre que puede recibir un valor; no «cajita» en la especificación.
- **Copia por valor:** independencia observable de compuestos ordinarios; no una promesa de copiar físicamente todo.
- **Préstamo:** acceso temporal bajo reglas precisas; no propiedad.
- **Transferencia:** entrega con consumo del origen; no revocación de todos sus alias.
- **Función con entorno:** explicación de una closure; evita confundirla con «cerrar» un recurso.
- **Reasignación:** asignar un valor nuevo; no introducir también «reactivar», «recuperar» y «restaurar» como palabras clave.

`transferir` es un verbo español de uso general y comunica una entrega. Debe explicarse su efecto concreto; no se elige sólo porque exista transfer en inglés. `mover` puede sugerir desplazamiento, `consumir` puede sugerir destruir y `ceder` puede sugerir renunciar a toda propiedad. Ninguna palabra elimina la necesidad del contrato.

`sea` es una convención matemática española, concisa y ya presente en el proyecto; no se propone traducir `let` como `dejar`. Aun así, familiaridad con `sea` es una hipótesis que convendría comprobar con lectores no acostumbrados a notación matemática.

Una puntuación N alta significa que los ejemplos y diagnósticos usan un español razonable. **No certifica comprensión uniforme en todos los países.** Falta evaluación con lectores de distintas regiones.

## 7. Diagnóstico del conjunto, no sólo de la transferencia

La superficie actual mezcla patrones como éstos:

```lumen
entero cantidad = 3;
funcion entero sumar(entero a, entero b) { retornar a + b; }
estructura Caja { cantidad: entero }
```

No son necesariamente incomprensibles por separado. El coste es recordar que el tipo está antes del nombre en unos lugares y después en otros.

La alternativa B pregunta si conviene unificar ese patrón. La A responde que una mejora localizada puede ser preferible al coste de reformar el lenguaje. La C pregunta si los límites expresados con palabras ayudan más que los símbolos. Son diferencias de diseño, no un concurso de sinónimos españoles.

También debe respetarse la decisión previa de una sola sintaxis canónica de funciones anónimas. Mantener indefinidamente `funcion(...) { ... }` y formas de pipes como alternativas pedagógicas equivalentes no cumpliría ese objetivo. Retirar una forma existente requiere migración; no se declara hecho aquí.

## 8. Casos usados para comparar

Todas las alternativas se examinan con la misma lista:

1. Declarar una variable con tipo inferido y otra con tipo explícito.
2. Escribir una función de dos parámetros y localizar su resultado.
3. Leer un compuesto y una función con entorno.
4. Transferir a otra variable, pasar a una función y retornar un valor.
5. Detectar uso posterior inválido y reasignación válida.
6. Leer un condicional anidado y un bucle.
7. Explicar un error posterior al consumo sin prometer rollback.
8. Identificar los costes reales de nombres reservados y migración.

Los programas de muestra tienen el mismo comportamiento esperado. **Los ejemplos propuestos no se han compilado como si la nueva sintaxis ya existiera.**

## Conclusión de este documento

El objetivo no es maximizar palabras españolas. Es reducir reglas que compiten, hacer visibles los efectos y usar términos que describan bien el concepto. La comparación separará **mérito del diseño** de **permiso para adoptarlo ahora**.
