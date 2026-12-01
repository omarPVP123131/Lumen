# 0015 — transferencia explícita: alcance de diseño previo al código

Estado: **consumo del origen y migración aditiva aprobados por el usuario; revisión de sintaxis española solicitada antes de programar**. No capacidad implementada ni revisión sellada. Base inmutable: 3.102.1-dev.0014-memoria, SHA-256 ZIP `493ac666b0f2af97b89dce15b65c08956a65be814087ae059d2172199b18ba81`.

## Objetivo

Cerrar qué entrega una operación explícita de transferencia, qué usos posteriores se rechazan y cómo migra el código existente. Gestión automática, alto nivel, sin punteros ni liberación manual públicos. No renombrar `dueno` ni convertirlo silenciosamente en otra semántica. No sustituir esta decisión por una optimización interna que sólo evite copias.

0014 estabilizó copias, préstamos y capturas existentes; no implementó invalidación estática. La nueva etapa debe distinguir **consumir una variable** de **tener propiedad exclusiva del objeto o recurso**.

## Decisiones del usuario y bloqueo previo al código

1. **Elegido:** invalidar la variable de origen hasta reasignarla, conservando copias/alias anteriores y sus contratos. No se exige ni promete propiedad exclusiva.
2. **Elegido:** incorporación aditiva mediante operación explícita nueva, sin cambiar silenciosamente las anotaciones heredadas.
3. **Condición del usuario:** «antes de código dime cómo quedó la sintaxis en español; dame un .md de gramática y ejemplos». La [gramática contextual inicial](gramatica-espanol-transferencia-0015.md) fue retirada por confusa. A petición posterior del usuario, se argumentan y evalúan alternativas en [cinco documentos](diseno-sintaxis-0015/01-criterios-y-diagnostico.md), con criterios explícitos de simplicidad, comprensión, rapidez y español neutro. No hay sintaxis nueva aprobada; no implementar antes de cerrar la revisión ni aplicar renombrados mecánicos.

## Primera implementación propuesta, no autorizada todavía

- Invalidación estática de variables locales y parámetros recibidos por valor; uso posterior rechazado hasta una reasignación completa válida.
- Análisis de caminos, cortocircuitos, bucles, salidas tempranas y errores. No basta añadir un booleano a Symbol durante una visita secuencial del AST.
- Rechazar de forma explícita los nuevos usos que no estén soportados: transferencia parcial de campo/índice, globales sin análisis interprocedimental y orígenes con préstamo activo. No quitar estos objetivos del lenguaje; documentar su ampliación posterior.
- Copias previas de compuestos ordinarios siguen independientes; alias previos de recursos TCP y de una misma función con entorno conservan identidad/estado compartidos. Ninguna revocación retroactiva del recurso del SO.
- Mantener el comportamiento actual de programas sin la operación nueva. No imponer exclusividad a los préstamos mutables existentes que permiten argumentos repetidos.
- Sintaxis, diagnósticos y exclusiones exactas requieren contrato aprobado antes de modificar lexer/parser/sema/IR/runtimes.

## Inventario técnico inicial

Inspección de fuentes, no ejecución nueva: `crates/lumen-sema/src/sema.rs` define Symbol con tipo/nombre/span, sin identidad estable de binding ni estado de disponibilidad; If/While/TryCatch visitan bloques sin un análisis de consumo y unión de caminos. Ident consulta el tipo. AST y bajada IR necesitan representar la operación y preservar orden de evaluación y raíces vivas en cada motor.

Puntos que deben resolverse antes de programar: captura por snapshot frente a captura consumida, parámetros prestados, préstamos temporales durante la evaluación de argumentos, errores después de consumir y reasignación que falla. No asumir que escribir Void en un slot resuelve alias o control de flujo.

## Orden y aceptación

1. Decisión de producto sobre semántica y migración.
2. Contrato con estados/transiciones, tabla de diagnósticos, sintaxis bilingüe y ejemplos aceptados/rechazados. Aprobación de las consecuencias antes de cambiar compatibilidad.
3. Oráculos positivos y negativos previos al código: uso después de transferir, caminos parciales, bucles, errores, captura, argumentos y restauración. Conservar fallos iniciales e intermedios.
4. Implementar frontend y cinco motores; comprobar código rechazado antes de ejecutar/generar un nativo y resultados observables del código válido, además de presión GC y C ASan/UBSan sin leak detector.
5. Regresión 0014 y las baterías anteriores, formato/Clippy/separación, paquete QA, auditoría, snapshot propio y Drive verificado. Nunca modificar 0001–0014.

VERSION permanece **3.102.1 durante el diseño**. Si se aprueba e implementa una capacidad compatible nueva, versión prevista **3.103.0**, sin confundirla con revisión 0015. No se declara release ni terminada la propiedad estática completa. Clases/herencia simple/interfaces y GUI quedan después; async/vida estructurada, otras plataformas, TSan/leaks y presión prolongada no se certifican por este diseño.
