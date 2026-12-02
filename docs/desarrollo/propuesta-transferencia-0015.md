# 0015 — propuesta de reglas y consecuencias

**Consumo del origen y migración aditiva elegidos por el usuario; sintaxis pendiente de revisión antes de implementar.** Se conserva `ENTREGAR(x)` en este análisis exclusivamente como pseudocódigo, no como palabra clave. La gramática contextual de [gramatica-espanol-transferencia-0015.md](gramatica-espanol-transferencia-0015.md) quedó retirada por confusa y se conserva sólo como antecedente. La evaluación vigente de alternativas está en [la serie de cinco documentos](diseno-sintaxis-0015/01-criterios-y-diagnostico.md). No hay sintaxis nueva aprobada ni implementada. Léase junto a alcance-transferencia-0015.md y el contrato validado de memoria 0014.

## Alternativa elegida: consumir el vínculo de origen

La operación obtiene el valor de una variable disponible y deja esa variable consumida. Su lectura, nueva transferencia, mutación de campo/índice o préstamo posterior son errores estáticos. Una reasignación completa cuyo valor se obtiene correctamente puede hacerla disponible otra vez. La recolección y vida del valor transferido siguen siendo automáticas.

No se deduce exclusividad del objeto. Una lista copiada antes sigue siendo un valor independiente; copiar antes una conexión TCP conserva un alias de ese recurso, no crea un socket nuevo. Una copia anterior de una función con entorno sigue compartiendo su instancia de entorno. Invalidar una variable no debe cerrar esos recursos ni borrar capturas ya creadas por snapshot.

Pseudoejemplo: crear `a`; copiar `b = a`; obtener `c = ENTREGAR(a)`; leer `a` se rechaza. `b` sigue siendo válido. Para listas, mutar `c` no cambia `b`; para sockets, cerrar `b` también afecta a `c`, según el contrato de identidad compartida. Esto se llamaría **transferencia del valor con consumo del origen**, no propiedad exclusiva.

Una alternativa de propiedad exclusiva tendría que impedir o controlar también esos alias, incluidas copias guardadas dentro de compuestos, capturas y envíos anteriores. No puede añadirse honestamente como un mero cambio de palabra clave.

## Estados y control de flujo propuestos

Estados por identidad de variable/ámbito, no por el texto de su nombre: disponible, consumida y posiblemente consumida. Un origen debe estar disponible en todos los caminos que alcanzan la operación. Una unión donde sólo un camino consume impide leerlo hasta una reasignación completa segura. El sombreado introduce otra identidad y no restaura la variable exterior.

Los caminos que ya retornaron no se unen a la continuación normal. Los bucles requieren análisis de retroceso/punto fijo: una transferencia en la primera iteración no autoriza usar el mismo origen en la siguiente; la reasignación debe estar garantizada en los caminos que la necesitan. Cortocircuitos y patrones participan en el mismo análisis. Una primera etapa puede rechazar casos no demostrables, con diagnóstico explícito, sin anunciar análisis de vida completo.

## Orden de evaluación y errores

La operación consume cuando se evalúa, no cuando retorna la función receptora. Si un argumento posterior o el cuerpo de la función falla, el origen ya consumido no reaparece por rollback. Si el error sucede antes de evaluar la operación, ese camino no ha consumido el origen. El bloque catch une conservadoramente los estados de sus entradas posibles; no se permite usar una variable posiblemente consumida como si siempre estuviese disponible.

Para restaurar con `x = expresión`, primero se comprueba/evalúa el lado derecho. Un error en él no restaura `x`. El auto-uso `x = función(ENTREGAR(x))` sólo restaura al terminar correctamente la asignación; sus caminos de error conservan el estado consumido. No prometer restauración transaccional.

## Referencias, llamadas y capturas

- Propuesta inicial: no consumir un parámetro prestado ni una proyección; tampoco una global cuyo estado no pueda analizarse entre funciones. No cambia el comportamiento heredado de esas variables si no se usa la operación nueva.
- Comprobar préstamos temporales durante toda la evaluación de argumentos y la llamada. Pasar un préstamo de `x` y consumir `x` en otro argumento, también dentro de una subexpresión posterior, no puede eludir el control por el orden de visita. Los alias de préstamos anteriores que ya terminaron no quedan activos indefinidamente.
- Capturar después de consumir es uso de un origen no disponible y se rechaza. Una captura por snapshot anterior conserva su valor y sigue siendo válida.
- Transferir una variable que contiene una función con entorno no vuelve exclusivo su entorno si ya había copias. Consumir variables capturadas dentro de una función invocable varias veces requiere estado por instancia/contrato específico; no se habilita por asumir que su cuerpo sólo se ejecutará una vez.
- Enviar el resultado de la operación por un canal consume el origen en el emisor cuando se evalúa la operación, no al confirmar que el receptor leyó. El envío ordinario anterior conserva su compatibilidad. No equivale a garantizar seguridad de todo valor compartido entre hilos.

## Migración recomendada

Añadir una operación explícita, sin cambiar el paso por valor ordinario ni el comportamiento de `dueno`/`owner`, `prestado` sin mut y préstamos mutables validados en 0014. Documentar esas anotaciones como heredadas; si se decide deprecarlas, fijar avisos, reemplazos y plazo antes de retirarlas. Ningún reemplazo automático por similitud de nombre.

La sintaxis bilingüe nueva debe ser inequívoca frente a llamadas ordinarias, funciones del usuario y precedencias. Se evaluarán ejemplos reales antes de reservar nombres; este borrador no reserva ninguno ni altera los diagnósticos existentes.

## Matriz mínima de oráculos a escribir antes del código

1. Transferencia válida y entrega del mismo valor observable; uso posterior rechazado con ubicación del consumo.
2. Segunda transferencia, lectura, mutación y préstamo desde origen consumido: rechazo.
3. Reasignación completa correcta restaura; reasignación cuyo lado derecho falla no restaura.
4. Consumo en una rama, ambas ramas, rama con retorno, cortocircuito y bucles con/sin restauración garantizada.
5. Error antes/después del consumo, catch, propagación de resultado y errores en argumentos posteriores.
6. Copia ordinaria previa independiente; alias TCP previo con identidad/cierre compartidos; cierre no implícito por consumir.
7. Captura anterior válida, captura posterior rechazada y función con entorno transferida sin promesa de exclusividad.
8. Préstamo y consumo del mismo origen en una llamada o subexpresión: rechazo, sin romper los alias repetidos antiguos que no consumen.
9. Sombreado de nombres, parámetros por valor frente a prestados y diagnóstico de casos todavía no soportados.
10. Español/inglés equivalentes; programas 0014 sin nueva operación conservan resultados en cinco motores.

Cada caso fijará fuente, aceptación/rechazo y salida/diagnóstico antes de ejecutarse. No se asignan números PASS ni se declara implementado el análisis descrito por existir este documento.
