# LÚMEN: alcance acordado y plan de estabilización

Estado: decisiones de producto acordadas con el usuario mediante 24 preguntas. Este documento no declara implementadas ni validadas las capacidades enumeradas. No cambia VERSION ni los paquetes entregados.

## 1. Objetivo

LÚMEN será un lenguaje de **alto nivel**, con pocas formas redundantes de expresar lo mismo, reglas claras y capacidades completas dentro de un contrato verificable. La prioridad es poder aprenderlo bien y confiar en sus resultados, no acumular demostraciones de funciones incompletas.

La primera etapa estabiliza el núcleo y la biblioteca existente que se apruebe tras la auditoría. Clases, interfaces y GUI son objetivos posteriores; no bloquean esa primera etapa ni deben anunciarse como soporte existente.

## 2. Decisiones del lenguaje

| Área | Decisión |
|---|---|
| Números | `entero` y `decimal` como tipos numéricos públicos principales. Tamaños, límites, desbordamientos y conversiones deben documentarse según la implementación validada. No prometer una familia i8…u128/f32 sin soporte real. |
| Tipos de datos | Structs y enums con datos; clases con herencia simple e interfaces como objetivo posterior. Sin herencia múltiple en el alcance aprobado. |
| Funciones | Funciones normales y closures; una sola sintaxis para funciones anónimas en el contrato estable. Funciones con nombre anidadas quedan fuera del alcance inicial acordado. |
| Genéricos | Tipos y funciones genéricas, con restricciones mediante interfaces. Que sea una decisión de alcance no implica que esté resuelto su diseño o implementación. |
| Memoria | Gestión automática más control explícito de valor, referencia y transferencia. Sin liberación manual ni punteros públicos en el contrato estable. |
| Ausencia y errores | `opcion` para ausencia; `resultado` para errores explícitos que una API obliga a atender; `intentar/atrapar` para excepciones de ejecución. Cada API especificará qué mecanismo usa. |
| Concurrencia | Conservar hilos y async/await como objetivos estables; definir interacción, comunicación, errores y vida de las tareas. No incluir automáticamente otros modelos por existir prototipos. |
| Consultas | Conservar `consultar`, filtros, proyección y ordenación completa. Una cláusula admitida nunca puede ignorarse silenciosamente. |
| Comprensiones | Conservar. |
| Pipe | Conservar `|>`. |
| Comptime público | Fuera del contrato estable. Las constantes y las optimizaciones internas pueden permanecer sin exponer bloques `comptime`. |
| Idiomas | Español e inglés. La semántica debe ser equivalente; el español se diseña con terminología natural y neutra, no como traducción literal. |
| Ejecución | Mantener VM, JIT y los backends nativos C, Cranelift y LLVM, con capacidades declaradas y pruebas de paridad. |

### Memoria y terminología: diseño todavía pendiente

El contrato de alto nivel aprobado distingue:

1. **Valor:** qué operaciones producen una copia independiente y cuáles pueden optimizarla sin cambiar resultados observables.
2. **Referencia:** acceso temporal a un valor existente; definir mutabilidad, aliasing y duración.
3. **Transferencia:** entrega explícita de un valor o recurso; definir qué usos quedan permitidos después.

La gestión automática no puede contradecir las comprobaciones explícitas. No se ha elegido todavía GC, conteo de referencias u otra implementación, ni una sintaxis final para estas operaciones. No se autoriza una sustitución mecánica de `dueno` por otro token sin definir antes sus reglas y migración.

Los nombres finales de palabras clave y APIs españolas requieren una revisión separada y ejemplos reales. Se evitarán variantes redundantes; la compatibilidad o deprecación de formas anteriores deberá documentarse antes de modificarlas.

## 3. Biblioteca y aplicaciones

| Área | Decisión |
|---|---|
| Base | Texto/Unicode, listas/mapas, matemáticas, consola y archivos, con errores y límites definidos. El inventario exacto se cerrará con la auditoría. |
| Interfaces | Escritorio y terminal. Sin destino navegador en el alcance aprobado. La GUI básica será un objetivo posterior a estabilizar la base. No se ha elegido toolkit ni plataformas de GUI. |
| Red | Auditar lo existente: conservar lo que funcione bien y lo incompleto que pueda cerrarse con alcance razonable, dependencias identificadas y pruebas concretas. No aprobar implícitamente todos los protocolos. |
| Interoperabilidad | Solo módulos oficiales que expongan APIs LÚMEN tipadas. La implementación puede utilizar bibliotecas C internamente. Sin FFI arbitraria, memoria cruda ni syscalls públicas en el contrato estable. |
| Formatos | JSON, CSV, TOML, INI y serialización binaria. El formato binario necesita especificación, límites y versionado. |
| Criptografía | Hashes seguros y aleatoriedad mediante bibliotecas mantenidas. Sin algoritmos criptográficos propios ni API general de cifrado en esta etapa. TLS interno, si lo necesita red, se evalúa aparte. |
| Herramientas | Auditar las existentes; conservar las correctas y las que tengan un plan verificable de cierre. No prometer todas por estar presentes en el árbol. |

IA, entrenamiento/autograd, dataframes, audio, juegos y 3D quedan fuera del alcance estable inicial. También quedan fuera el acceso arbitrario de bajo nivel y el comptime público.

## 4. Tratamiento de lo que queda fuera

Decisión final del usuario, revisada tras las preguntas: **mover lo descartado a `legacy/` dentro del repositorio**, organizado por área y fuera de la construcción y distribución estándar. No eliminarlo ni mantener copias activas duplicadas de sus módulos. Véase `legacy/README.md` para el inventario y la separación efectivamente implementada.

Requisitos para esa separación:

- Desactivado por defecto y no anunciado como capacidad estable.
- Separado de tutoriales iniciales, APIs y documentación del contrato estable.
- Dependencias experimentales fuera de la construcción estable cuando sea técnicamente posible; si hoy están acopladas, registrar y resolver ese acoplamiento antes de afirmar que están aisladas.
- Activación explícita y etiquetado visible, con límites y riesgos descritos.
- La existencia de un archivo o una demostración no constituye soporte.
- Una función desactivada debe producir un diagnóstico claro: nunca ejecutar un sustituto vacío o ignorar una operación.

La primera migración ya separa módulos, ejemplos y documentación; comptime y la plantilla IA requieren la feature `legacy`. Navegador/playground ya está en un workspace separado bajo legacy; FFI pública se rechaza en fuente y las implementaciones oficiales se verifican por contenido. Permanece FFI interna y no hay sandbox: véase `frontera-modulos-nativos.md`. Los acoplamientos se registran en `legacy/acoplamientos-pendientes.json`; no declarar fuera del binario código interno que sí se conserva.

## 5. Orden de ejecución

### A. Inventario y diseño de cierre

1. Clasificar las capacidades reales: candidata estable, experimental, inexistente o pendiente de diseño.
2. Mapear dependencias entre lenguaje, stdlib, runtime, motores y herramientas.
3. Para red y herramientas, exigir una definición concreta de «terminable»: API delimitada, errores, dependencias y pruebas de aceptación. No usar «parece posible» como criterio suficiente.
4. Resolver las reglas bloqueantes de memoria y la política de nomenclatura/migración.
5. Definir qué parte de los genéricos con restricciones puede estabilizarse antes de disponer del modelo completo de clases/interfaces.

### B. Estabilizar la base elegida

1. Conservar y volver a validar las correcciones de referencias, patrones y wrappers AOT ya realizadas en fuentes.
2. Implementar la ordenación real de consultas.
3. Resolver el soporte de `texto.nv` en los backends oficiales, incluido el bloqueo por `__desde_utf8`.
4. Fijar precedencia, colisiones y diagnósticos de imports/definiciones propias.
5. Completar conversiones de texto a número, con formato, desbordamiento y errores definidos; prohibir el cero silencioso para conversiones inválidas.
6. Retirar `comptime` del contrato estable y conservar su implementación, si corresponde, solo en experimental. No invertir en completar funciones puras comptime para la entrega estable.
7. Separar las demás capacidades experimentales sin romper dependencias de la base.
8. Ejecutar la suite completa existente y el gran programa externo; no equiparar mínimos de reproducción con la ejecución de sus 84 aserciones.

### C. Torture & Compatibility Test Suite

Convertir la lista del usuario en casos ejecutables y una matriz de cobertura. Se ejecuta después del cierre de pendientes de la base; no antes para declarar una estabilidad ficticia.

Estados por caso: **PASS, FAIL, NO SOPORTADO, NO APLICA, NO EJECUTADO**. Un timeout esperado debe identificarse como prueba del mecanismo de contención, no como éxito del algoritmo.

- VM/JIT/nativo: stdout, stderr y código de salida, además del resultado y efectos secundarios.
- Con/sin imports de stdlib: mismos oráculos cuando las capacidades sean equivalentes.
- Separar «sin importar stdlib» de «sin runtime», «sin libc» y «sin bibliotecas externas». No usar no-std para afirmar propiedades que no se han medido.
- Registrar entorno, versión/hash de compilación, backend, dependencias, límites, tiempos, memoria pico y tamaño cuando corresponda.
- Si falta instrumentación, no inferir inlining, deoptimización, ausencia de fugas ni seguridad por observar una salida correcta.
- Probar límites y errores intencionales, no solo rutas felices. Verificar también el número esperado de aserciones ejecutadas.
- Casos de criptografía, anchos numéricos, FFI arbitraria u otras capacidades fuera del contrato: clasificar correctamente; no implementarlos solo para llenar casillas.
- Cargas extremas, OOM, recursión hasta fallo y entradas malformadas: procesos aislados, límites de memoria/CPU/tiempo y directorios temporales. No agotar deliberadamente el disco del workspace ni usar servicios de terceros para estrés de red.
- Probar redes localmente. Las cargas de una hora, 1 GB o millones de líneas requieren presupuesto de recursos y deben constar como no ejecutadas hasta realizarlas realmente.
- Clasificar fallos por componente y severidad según la suite. Una prueba omitida, una dependencia ausente o una limitación no son un PASS.

La suite es una auditoría de alcance y calidad, no un compromiso de añadir cada capacidad que enumera.

### D. Entrega estable y objetivos posteriores

La primera entrega reducida exige cero fallos inesperados en las capacidades declaradas estables. No emitir una certificación general de seguridad, portabilidad o ausencia de fugas a partir de pruebas parciales.

Después de estabilizar la base: diseñar y validar clases/interfaces y sus restricciones genéricas, GUI de escritorio/terminal y el resto del alcance aprobado que aún no exista. Cada incorporación deberá tener contrato, pruebas y estado explícito.

## 6. Lo que este acuerdo no hace

- No afirma que todas las capacidades elegidas funcionen actualmente.
- No cambia nombres de palabras clave ni reglas de ownership por sí solo.
- No publica ni reemplaza ejecutables de Drive.
- No ejecuta la suite ni convierte reportes anteriores en validación de una nueva versión.
- No promete una fecha ni un número de versión para todo el roadmap.
