# 3.102.16 — sufijos opcionales builtin y consumo máximo

**Fase 1b abierta · ampliación acotada EBNF · sin cambios productivos.**

## Resultado

Se describen sufijos `?` repetidos sobre las bases builtin ya contrastadas,
incluidos niveles interiores/exteriores de contenedores y cierres compactos `>>`.
El reconocedor independiente respeta el consumo máximo que ya hace parse_type;
no roba preguntas de un tipo para aceptar un ternario que Rust rechaza.

| Validación final | Resultado |
|---|---:|
| Rust frontend | **184 PASS, 0 fallos/ignoradas** |
| Rust sema y diferenciales | **91 PASS, 0 fallos/ignoradas** |
| Total Rust disjunto | **275 PASS**, dos tests nuevos |
| Python activo | **37 PASS**, cuatro nuevos |
| Corpus real | **260/260: 170 aceptados / 90 rechazados** |
| EBNF independiente | **256/256: 166 aceptados / 90 rechazados** |
| Parser-only | **4 aceptados, sin rechazos** |
| Formatter estricto sin exenciones | **170/170** |
| Matriz sintética opcionales | **64 variantes / 64 fuentes únicas** |
| Mutaciones nuevas en memoria | **6/6 detectadas: 16/1/3/3/35/1 diferencias** |
| Mutaciones estructurales previas | **4/4 detectadas** |

Fmt/separación/Clippy frontend all-targets y sema-lib estrictos pasan. Clippy sema
all-targets estricto mantiene **exit 101 por los mismos 30 dead_code VM**; el resto
pasa con excepción explícita `-A dead_code` en otro comando, sin supresión en el
proyecto. No se presenta aprobado el bloqueo estricto.

## 1. Caracterización antes de las reglas

[Plan previo](plan-ebnf-opcionales.md). Se verificaron **814 hashes fuente** base.
El respaldo completo anterior repuso **67 archivos ausentes** byte por byte y se
verificaron **112/112 hashes** de evidencia 3.102.15; no se regeneraron sus logs.
Es una recuperación lossless, no una ejecución actual atribuida al pasado.

Una sonda previa de 22 fuentes distingue aceptación, AST y diagnósticos completos.
Se conserva el código transitorio y su log, sin sumarla como tests aprobados ni
forzar sus entradas a un ámbito EBNF que no se implementa.

Luego se incorporan **24 fuentes nuevas: 16 positivas/ocho negativas**, inicialmente
parser-only. Todas las aceptadas pasan formatter estricto antes de modificar
reglas; las negativas conservan sus diagnósticos requeridos. Dos tests Rust manuales
pasan también antes de reglas. Cuatro tests Python nuevos quedan inicialmente en
rojo (dos fallos/dos errores por la ampliación aún inexistente); los 231 EBNF
anteriores siguen aprobados. No se confunden errores del reconocedor con rechazos.

## 2. Tres operadores distintos y un límite de contexto

La implementación actual consume todas las preguntas consecutivas como sufijo de
un tipo. Es un dato sintáctico, no una nueva regla de inferencia:

```lumen
entero?? x=ninguno;
lista<entero?> a=datos;
lista<lista<entero>>? b=datos;
```

Los AST manuales distinguen Opcion(Opcion(Entero)), Lista(Opcion(Entero)) y
Opcion(Lista(Lista(Entero))). La forma compacta y la espaciada de los cierres
producen el mismo tipo. Se verifica también un caso con opcionales en tres niveles.
En `prestado mut entero?`, el wrapper prestado queda fuera del opcional interior;
no se inventa un Opcion exterior alrededor del préstamo.

La tokenización máxima distingue `?`, `?:` y `?.`. Los dos últimos no son sufijos
opcional ni dos tokens que puedan recombinarse a voluntad:

- `dato como entero ? uno:dos` se **rechaza**: el cast consume `?` en su tipo;
- `(dato como entero)?uno:dos` se acepta como Ternary con Cast agrupado;
- `dato como entero ?: otro` se acepta como Elvis con Cast no opcional;
- en patrón, `entero? :` y `entero?:` son fuentes distintas, la segunda rechazada;
- el AST manual conserva además SafeFieldAccess para `datos?.campo`, **sin ampliar
  la EBNF de acceso seguro** por esta comprobación léxica/de AST.

`Punto?` se acepta en campos y parámetros, pero no como declaración directa según
la sonda. Por eso **IDENT con sufijo queda fuera** de las reglas mantenidas en
este incremento, incluso en contextos donde Rust puede aceptarlo. No se universaliza
una regla de tipo para todos los lookaheads ni se cambia producción para ajustarla.
También siguen fuera sufijos de tipos función/tupla y otros contextos más amplios.

## 3. TYPE_SUFFIX: máximo recorrido sin retroceso

La EBNF factoriza las bases escalares/contenedores en `optional_atom`. Los prefijos
prestado/dueno continúan llamando type recursivamente. IDENT simple conserva su
alternativa anterior. Sólo optional_atom toma `type_suffix = TYPE_SUFFIX`.

TYPE_SUFFIX es un terminal contextual del reconocedor: consume el recorrido máximo
de cero o más tokens Question. **No equivale a `{ "?" }` con retroceso**, que podría
devolver una pregunta al ternario tras un cast sin agrupar y aceptar la fuente
rechazada anterior. No se invoca Rust desde el verificador ni se inspecciona el
texto con una regex de tipos para decidir esa frontera.

En media unidad de `>>`, TYPE_SUFFIX admite sólo consumo vacío; no salta esa mitad,
que sigue siendo exclusiva de TYPE_CLOSE. En posiciones completas avanza sobre
preguntas, pero nunca sobre `?:`/`?.`. Estos tres signos se añaden a la puntuación
máxima al usar el terminal; eso no implementa expresiones de acceso seguro.
Se mantienen claves de memoización con cursor completo, no un estado global mutable.

El subconjunto TYPE_CLOSE sigue siendo balanceado y no describe todos los usos de
medio cierre que Rust puede admitir tras un cast. Tampoco los opcionales aquí
certifican asignabilidad, aridad, bindings, valores válidos, inferencia o semántica.

## 4. Comparación exacta y recuento

- **260/260 registros completos del parser idénticos** baseline/final: AST con
  spans, tokens, errores léxicos, diagnósticos completos y contador suprimido.
  Los **236 anteriores** coinciden también exactamente con 3.102.15 recuperada.
- **170/170 observaciones completas formatter idénticas**, incluidas las 154
  anteriores, sin exenciones ni normalización adicional.
- **231 resultados EBNF anteriores exactos**; once contratos manuales Rust
  baseline/final exactos; trece informes loader anteriores exactos, ambas referencias/
  manifests intactos, dos guardas aprobadas y cero diferencias entre rutas.
- Sólo un caso anterior cambia de ámbito: cierre_opcion_sufijo. Junto con las 24
  nuevas son **25 reclasificaciones, no 25 fuentes nuevas**. No cambia fuente,
  aceptación/rechazo, código requerido o ida/vuelta anterior.
- Quedan cuatro parser-only aceptados: comprehension, consulta,
  control_iflet_or_agrupado y cierre_generico_llamada. No se convierten a rechazos
  para fingir una concordancia integral.

Son **dos tests Rust nuevos**, no 24 ni la suma de repeticiones: frontend 182→184,
sema sigue en 91. Python añade cuatro (33→37). La matriz sintética de sufijos
explora profundidad uno a cuatro, cero a tres preguntas interiores y exteriores:
**64 variantes/fuentes únicas**, no 64 tests adicionales ni corpus Rust.
La matriz TYPE_CLOSE anterior permanece exacta. Runner exige **27 informes frontend
frescos**, tres más: dos contratos Rust y matriz opcional. Inventario de **56 métodos/
20 familias** con enlaces/límites revisados, no cobertura ejecutada ni integral.

## 5. Sensibilidad y evidencia

Seis regresiones en memoria, con hashes de reglas/verificador/corpus intactos:

| Regresión | Diferencias |
|---|---:|
| Omitir todos los sufijos | 16 |
| Permitir retroceso y prestar ? al ternario | 1 |
| Consumir sólo una pregunta | 3 |
| Fragmentar Elvis `?:` | 3 |
| Saltar media unidad pendiente de `>>` | 35 |
| Generalizar IDENT con sufijo a todo contexto | 1 |

Se exige un centinela específico y cero errores del reconocedor como detección.
La quinta incluye un contrato de gramática pequeña y la sexta una entrada de
contexto de la sonda, no fixtures Rust adicionales. Cuatro mutaciones estructurales
anteriores también se repiten. No se ensayan nuevas mutaciones productivas ni
se alteran referencias para aprobar la suite.

[Índice de evidencia](resultados-ebnf-opcionales/README.md): baseline previo,
sonda, rojos Python, contratos finales, comparador exacto, sensibilidad, hashes,
delta acotado, auditoría, parche inverso y respaldo completo actual, además de
loader. La restauración se prueba en copia vacía y se exige rechazar corrupción
sin sobrescribir. Perder ambas anclas del respaldo seguiría impidiendo recuperarlo.

Las ausencias históricas **3.102.14 (27 declaradas en aquel análisis)** y 3.102.10
siguen explícitas: recuperar 3.102.15 no inventa los logs o finales de entregas más
antiguas. No se alteran sus manifiestos ni se declara resuelta esa historia.

Desde raíz, Python y Cargo en PATH:

```sh
python3 docs/desarrollo/resultados-ebnf-opcionales/validar-suite.py
python3 docs/desarrollo/resultados-ebnf-opcionales/comparar.py
python3 docs/desarrollo/resultados-ebnf-opcionales/sensibilidad.py
```

**Fase 1b abierta.** Siguiente: IDENT en tipos/genéricos y su lookahead contextual,
con casos antes de reglas; siguen otros tipos, patrones amplios, comprensión/
consulta e interpolación. Después can_assign/unificación, fixpoint y VCS/CI real.
Sin gramática integral, C0/inferencia/transferencia/ediciones, nueva sintaxis diseñada,
workspace completo, nueva matriz multibackend, fixpoint, CI remoto, commit/PR,
release estable, sellado ni subida a Drive.
