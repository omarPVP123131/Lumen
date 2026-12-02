# 3.102.15 — TYPE_CLOSE en la EBNF independiente

**Fase 1b abierta · subconjunto balanceado · sin cambios Rust.**

## Resultado ejecutivo

La EBNF mantenida describe ahora cierres compactos de contenedores ya implementados:
lista/array, opcion/option y resultado/result. El reconocedor independiente conserva
la tokenización máxima de `>>`, pero un terminal contextual TYPE_CLOSE puede consumir
sus dos mitades posicionales como cierres. No se divide el shift ordinario.

| Validación final | Resultado |
|---|---:|
| Rust frontend, sin tests nuevos | **182 PASS, 0 fallos/ignoradas** |
| Rust sema y diferenciales | **91 PASS, 0 fallos/ignoradas** |
| Total Rust disjunto | **273 PASS**, igual a 3.102.14 |
| Python activo | **33 PASS**, ocho nuevos |
| Corpus real | **236/236: 154 aceptados / 82 rechazados** |
| EBNF independiente | **231/231: 149 aceptados / 82 rechazados** |
| Parser-only | **5 aceptados, sin rechazos** |
| Formatter sin exenciones | **154/154** |
| Matriz sintética contextual | **63 variantes balanceadas; 189 evaluaciones / 75 fuentes únicas** |
| Mutaciones nuevas en memoria | **6/6 detectadas: 26/1/6/1/1/5 cambios** |
| Mutaciones estructurales previas | **4/4 detectadas** |

Fmt/separación/Clippy frontend all-targets y sema-lib estrictos pasan. Clippy sema
all-targets estricto conserva **exit 101 por los mismos 30 dead_code previos de VM**;
el resto pasa con excepción explícita `-A dead_code` en otro comando, sin supresión
de proyecto. No se presenta aprobado el bloqueo estricto.

**Límite histórico importante:** la evidencia 3.102.14 llegó incompleta a este turno.
De 145 entradas de su manifiesto, 83 estaban presentes e intactas; faltaban 62 fuera
del respaldo loader ya verificado. Se repusieron 35 desde bytes existentes con
hash idéntico; **quedan 27 ausentes y 118 presentes intactos**. No se regeneran sus
logs, no se altera su manifiesto ni se afirma una comprobación histórica 145/145.
La comparación principal de esta entrega usa un **baseline nuevo identificado**.

## 1. Antes de las reglas

[Plan previo](plan-ebnf-type-close.md).

- Se verificaron los **800 hashes** de fuentes base del inventario acotado.
  La falta de evidencia anterior no se confunde con fuentes de producción distintas.
- Se activaron sin modificar los cuatro tests Python propuestos en 3.102.13:
  primero dan tres fallos y un error porque TYPE_CLOSE no existe todavía.
- Cuatro tests nuevos de cursor dan inicialmente cuatro errores por el mismo
  terminal inexistente. No se presenta un error del reconocedor como rechazo válido.
- Antes de ampliar reglas, Rust/formatter procesan **236 fuentes**: las 226 actuales
  más diez nuevas (seis positivas/cuatro negativas), inicialmente parser-only.
  Diagnósticos requeridos y las 154 idas/vueltas estrictas pasan, sin cambiar Rust.
- Los 178 casos EBNF anteriores siguen pasando antes de editar las reglas.

Las nuevas fuentes contrastan profundidad seis, comentario entre cierres, cadena
que contiene `>>`, comparación y BitOr después de cast, cast dentro de patrón y
rechazos de cierre incompleto/sobrante, shift separado y resultado sin segundo tipo.

## 2. Terminal contextual, no división global

El reconocedor utiliza posiciones pares para límites de token y una posición impar
para la segunda mitad de `>>`. Ese cursor completo forma parte de las claves de
memoización. No hay un flag mutable compartido por alternativas o llamadas.

- TYPE_CLOSE consume `>` entero o la primera mitad de `>>`; otro TYPE_CLOSE consume
  la segunda. No cambia la lista de tokens producida por tokenize.
- Literales ordinarios y categorías IDENT/INT/FLOAT/STRING sólo consumen posiciones
  pares. Tampoco el final del programa puede aceptar media unidad pendiente.
- Una gramática pequeña que referencia TYPE_CLOSE dispone de `>` y `>>` en su
  contrato léxico aunque no los escriba como literales. La prioridad sigue siendo
  máxima: `>>` es un token y `> >` dos, no un shift inventado por el reconocedor.
- La gramática cambia sólo los **tres cierres builtin** a `type_close = TYPE_CLOSE`.
  No cambia los cierres de parámetros genéricos ni introduce IDENT<...>, sufijo ?,
  tipos función/tupla o aliases de tipo nuevos.
- Los casts de patrón pueden usar esos tipos, pero control_pattern continúa sin
  BitOr recursivo; no se reutiliza la expresión ordinaria en su jerarquía.

**Es un subconjunto balanceado, no todo el parser Rust.** Una segunda mitad sólo
puede cerrarse con TYPE_CLOSE en este reconocedor. El parser puede permitir otros
usos posicionales, por ejemplo como comparación tras un cast; no se afirma su
cobertura aquí ni se cambia Rust para ajustarlo al reconocedor. No se certifican
asignabilidad, aridad, inferencia, bindings ni semántica de tipos por aceptación.

## 3. Tests y reclasificación, sin nuevas expectativas

Python pasa de 25 a 33 tests: cuatro activados desde la propuesta pendiente y cuatro
nuevos. Los originales propuestos quedan también intactos como evidencia histórica.
Se contrasta consumo completo, categorías/literales que no pueden tomar una mitad,
EOF, alternancia/memoización, repetición de llamadas y shifts compactos/separados.

La matriz sintética usa una gramática recursiva independiente `L<...>` de profundidad
uno a seis y todas las 63 combinaciones de separación de cierres. Con dos entradas
malformadas por variante son **189 evaluaciones, pero 75 fuentes únicas**, no 189
casos Rust ni 189 tests nuevos. Se exige un informe fresco de la matriz; el runner
pasa de 23 a **24 informes frontend** exigidos frescos.

Se reclasifican **43 casos anteriores + diez nuevos = 53** a subset. De los diez,
todos pasaron primero como parser-only; no son 53 fuentes nuevas. No cambia fuente,
aceptación/rechazo, códigos requeridos o expectativa formatter de ninguno anterior.
El inventario sigue en **56 métodos/20 familias**, con enlaces/límites de tipos
revisados; no es cobertura de ramas/líneas ni certificación integral.

Quedan cinco parser-only, todos aceptados:

- comprehension;
- consulta;
- control_iflet_or_agrupado, binding OR válido en Rust;
- cierre_generico_llamada, llamada con argumentos de tipo;
- cierre_opcion_sufijo, sufijo opcional.

Las dos últimas siguen fuera por reglas que este incremento no implementa; no se
las convierte en rechazos para hacer concordar la gramática.

## 4. Comparación exacta y alcance de la historia disponible

- **236/236 fotografías completas del parser idénticas** entre baseline nuevo y
  final: AST con spans, tokens, errores léxicos, vector completo de diagnósticos y
  contador suprimido. Los 226 anteriores se conservan en ese contraste fresco.
- **154/154 observaciones completas formatter idénticas**, sin exenciones ni cambios
  de normalización. Se mantienen también los contratos de tipos de 3.102.14.
- **178 resultados EBNF anteriores exactos**; añadir el nuevo terminal no los cambia.
- Nueve contratos manuales Rust conservan exactamente sus informes baseline/final.
- Los trece informes loader anteriores están disponibles en su archivo entregado:
  **13/13 exactos** frente a esta ejecución, ambas referencias/manifests intactos,
  dos guardas aprobadas y cero diferencias entre rutas.

No se compara con los finales históricos 3.102.14 ausentes ni se fabrican a partir
del parser actual. Como contraste histórico adicional limitado, el baseline de
206 registros y las 140 observaciones formatter preservados de aquella entrega
sí están disponibles y coinciden con los prefijos respectivos. Eso no sustituye
la verificación de los otros 27 artefactos perdidos, incluidos logs.

## 5. Sensibilidad sin escribir originales

Seis regresiones ensayadas en memoria:

| Mutación | Diferencias detectadas |
|---|---:|
| No dividir un cierre compacto en TYPE_CLOSE | 26 casos de corpus |
| Prestar media unidad a un literal `>` ordinario | 1 contrato de gramática pequeña |
| Sustituir shift ordinario por dos `>` separados | 6 casos de corpus |
| Aceptar media unidad al finalizar | 1 contrato de gramática pequeña |
| Omitir cast de patrón | 1 caso de corpus |
| Omitir familia resultado | 5 casos de corpus |

Cada ensayo exige un centinela concreto y cero errores del reconocedor; un error
no cuenta como detección. EBNF, verificador y corpus conservan sus hashes durante
la sensibilidad. Las cuatro mutaciones estructurales anteriores también se repiten;
no se suman repeticiones ni entradas de matrices al total de tests Rust/Python.

## 6. Evidencia, respaldo y continuación

[Índice de evidencia](resultados-ebnf-type-close/README.md), con baseline nuevo,
propuestas rojas, resultados finales, deltas exactos, estado histórico INCOMPLETE,
sensibilidad, inventario acotado, auditoría, manifiesto y parche inverso.

Además del archivo loader se conserva **un respaldo completo de la evidencia actual**
con índice SHA256 y restaurador que sólo repone archivos ausentes, rechaza sobrescribir
bytes diferentes y nunca regenera logs. El manifiesto se deriva de los hashes del
índice y sus dos anclas externas (archivo e índice), sin dependencia circular.
No elimina el límite de que perder ambas anclas impediría recuperar la evidencia.
La ausencia histórica 3.102.10 también sigue declarada.

Desde la raíz, Python y Cargo en PATH:

```sh
python3 docs/desarrollo/resultados-ebnf-type-close/validar-suite.py
python3 docs/desarrollo/resultados-ebnf-type-close/comparar.py
python3 docs/desarrollo/resultados-ebnf-type-close/sensibilidad.py
```

**Fase 1b abierta.** Siguiente: sufijos opcionales y sus contextos, o genéricos IDENT
con su lookahead, primero con pruebas y sin ampliar todo parse_type de una vez.
Persisten tipos función/tupla, aliases, arrays C tras nombre, patrones amplios,
comprensión/consulta e interpolación; después can_assign/unificación, fixpoint y
VCS/CI real. No gramática integral, C0/inferencia/transferencia/ediciones, sintaxis
nueva diseñada, workspace completo, nueva matriz multibackend, fixpoint, CI remoto,
commit/PR/release estable/sellado ni subida a Drive.
