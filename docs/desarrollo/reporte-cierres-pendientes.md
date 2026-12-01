# 3.102.14 — cierres de tipo posicionales y diagnóstico de tipo ausente

**Fase 1b abierta · corrección previa a EBNF contextual · validación local.**

## Resultado

Se corrigen las anomalías fotografiadas en 3.102.13: un segundo cierre de `>>`
no puede saltar sobre nombres o declaraciones; un tipo ausente ya no retorna
silenciosamente sin diagnóstico. La misma frontera posicional corrige la
pertenencia de `?` al tipo exterior en una fuente manual compacta.

| Validación final | Resultado |
|---|---:|
| Rust frontend | **182 PASS, 0 fallos/ignoradas** |
| Rust sema y diferenciales | **91 PASS, 0 fallos/ignoradas** |
| Total Rust disjunto | **273 PASS** |
| Python activo | **25 PASS** |
| Corpus | **226/226: 148 aceptados / 78 rechazados** |
| EBNF independiente, sin ampliar | **178/178: 120/58** |
| Parser-only | **48: 28 aceptados / 20 rechazados** |
| Formatter estricto, sin exenciones | **148/148** |
| Matriz anterior de ramas vacías | **44/44** |
| Mutaciones nuevas | **3/3 detectadas; tres controles restaurados PASS** |
| Mutaciones estructurales anteriores | **4/4 detectadas** |

Fmt/separación/Clippy frontend all-targets y sema-lib estrictos pasan.
Clippy sema all-targets estricto conserva **exit 101 por los mismos 30 dead_code
previos de VM**. El resto pasa con excepción explícita `-A dead_code` en otro
comando; no se suprime nada en el proyecto ni se declara aprobado el bloqueo.

## 1. Cambio acotado de producción

Sólo `crates/lumen-parser/src/parser.rs` cambia en producción:

- Se elimina `pending_greater`. Al consumir un cierre de tipo, `eat_type_greater`
  materializa `>>` como dos Greater **en la copia privada de tokens del parser**
  y consume únicamente el primero. Cada mitad tiene su span de un carácter.
  El segundo permanece en la posición inmediata, visible para el siguiente paso.
- El lexer sigue produciendo ShiftRight; no se divide globalmente ni se reescribe
  la fuente. Shifts ordinarios, comparaciones y la corrección previa del lookahead
  permanecen contrastados. La inserción usa el Vec existente; no se ha medido
  rendimiento ni se afirma coste constante o ausencia universal de regresiones.
- El default de `parse_type` emite **E021, «Se esperaba un tipo»**, en el token
  inesperado, con sugerencia **«Escribe un tipo válido»**, antes de retornar None.
  No se añade un diagnóstico genérico a cualquier retorno None del parser.

Lexer, AST, formatter, walkers, loader productivo, ambas referencias/manifests,
EBNF histórica/mantenida y reconocedor Python permanecen intactos. Un segundo
archivo bajo src, `loader_equivalence.rs`, cambia **sólo como test** de clasificación
histórica afectada, no como implementación del loader ni referencia regenerada.

## 2. Pruebas antes de corregir

[Plan previo y ampliaciones motivadas](plan-cierres-pendientes.md).

- Se verificaron **777 hashes** del inventario acotado y **105/105 artefactos** de
  evidencia 3.102.13. Sus 15 artefactos loader ya estaban presentes y coincidían
  con su respaldo; no hubo que reponerlos ni regenerar un log histórico.
- `baseline/` conserva los 206 registros anteriores y los contratos aún con sus
  anomalías aceptadas: ese baseline pasa antes de editar producción.
- Se añadieron **20 fuentes: ocho positivas y doce negativas deseadas**, todas
  parser-only. Antes de corregir, las doce negativas se aceptaban sin errores;
  el test agregado queda en rojo. No se cambia luego ninguna expectativa.
- Tres tests manuales deseados quedan en rojo por aserciones ejecutables: vector
  completo de error del cierre sobrante, cuatro tipos ausentes/EOF y recuperación
  sin escape. Un intento previo no compilaba por un patrón Box incorrecto: se
  conserva y **no se cuenta como demostración del fallo**; se corrigió el test y
  se ejecutó el rojo real antes de modificar producción.
- Se añadió un cuarto test derivado del mismo límite: la forma compacta y la
  espaciada de `lista<lista<entero>>?` deben producir Opcion(Lista(Lista(Entero))).
  Se ejecutó en aislamiento contra el parser original conservado, con restauración
  byte por byte: fallaba sólo la fuente compacta. Ahora ambas pasan.

El contrato anterior de anomalías de `tipos_contextuales.rs` se actualiza de
caracterización a rechazo de **las mismas tres fuentes**, después de conservar el
baseline. No se presenta como un test idéntico ni se aumenta el total por renombrarlo.
Son **cuatro tests Rust nuevos**, no veinte ni suma de repeticiones; Python activo
sigue en 25. La propuesta TYPE_CLOSE de la entrega anterior sigue pendiente.

## 3. Diagnósticos y recuperación exigidos

```lumen
lista<entero>> m=datos;
lista<entero x=datos;
imprimir(99);
```

El test exige el vector completo, en orden:

1. **E011** en el segundo carácter de `>>`, «Se esperaba un nombre de variable»,
   sugerencia «Escribe un identificador».
2. **E021** en `lista` de la segunda línea, «Se esperaba '>' para cerrar el tipo
   lista», sugerencia «Agrega '>' después del tipo interno».

Cero suprimidos y sólo la llamada `imprimir(99)` en el AST recuperado. No se
permite que el cierre sobrante haga válida la segunda declaración incompleta.
El caso de cierre sobrante aislado exige exactamente un E011 con span de ese
segundo carácter; se consume la primera mitad sin ocultar la restante.

El otro contrato exige exactamente un E021 de tipo ausente, span del token
inesperado y cero suprimidos en `lista<lista<>>`, `lista<>`, `lista<` y `opcion<`.
Los fixtures amplían el contraste a resultado, parámetros, campos y casts.
No se considera válido un AST parcial de una fuente diagnosticada.

## 4. Comparación antes/después

- Los **206 registros completos anteriores del parser permanecen exactos**,
  incluidos AST con spans, tokens, errores léxicos, diagnósticos y suprimidos.
- Entre las 226 fuentes actuales, **214 registros completos iguales**; cambian
  los doce nuevos negativos, antes silenciosos y ahora diagnosticados. Se guardan
  ambas observaciones completas, no sólo los códigos requeridos del agregado.
- Los **226 registros léxicos son idénticos**: la división es local al parser.
- Las **148 observaciones completas del formatter son idénticas** y positivas;
  las 140 de 3.102.13 también coinciden exactamente. Sin normalización nueva ni
  exenciones, y se conserva el contrato dirigido anterior de seis fuentes.
- Los **178 resultados EBNF anteriores son exactos**. Ninguna reclasificación;
  las 206 fuentes/expectativas/scopes anteriores no cambian.
- Tres contratos manuales anteriores son exactos. El de límites conserva sus
  tres fuentes válidas, pero **dos fuentes inválidas capitalizadas** cambian su
  observación: E012 → E024 y E024 → E020, con cambios de AST parcial en una.
  Se conservan los registros antes/después con tokens/AST/códigos disponibles;
  ese contrato previo no emitía vectores diagnósticos completos. No se oculta
  esta diferencia bajo una afirmación de equivalencia total.
- La fuente manual compacta con `?` cambia de tipo interior incorrecto al exterior
  esperado; no forma parte de los 226 fixtures ni se cuenta como fuente adicional
  del corpus. La espaciada ya era correcta. Tampoco certifica todo sufijo opcional.

Inventario de **56 métodos/20 familias**, límites revisados, no cobertura ejecutada
ni certificación integral. No se añaden métodos parse_* nuevos. El runner elimina
antes y exige **23 informes frontend frescos**, cuatro más que en 3.102.13.

## 5. Contrato del loader afectado, sin cambiar referencias

La primera suite final detectó una clasificación histórica que exigía aceptación
silenciosa de `funcion entero f( {` al importar un módulo. Se conserva el log fallido.
Ahora ambas rutas devuelven Parse con detalle exacto:

```text
E021 [1:19]: Se esperaba un tipo (Escribe un tipo válido)
```

Se actualiza sólo ese test y se añade la aserción de detalle, manteniendo el
comparador entre ambas rutas. **Doce de los trece informes diferenciales anteriores
son idénticos**. Sólo `memoria.json` cambia un caso, baseline-silent-signature:
antes ok vacío, ahora Parse/E021. Cero diferencias entre referencia y actual en
los informes finales; trece informes, dos guardas y 91 tests sema aprobados.
No se regeneran hashes u oráculos. Ambas rutas comparten parser y la referencia
congelada comparte visibilidad; la equivalencia del loader no demuestra por sí
sola corrección del parser, contrastada con los contratos manuales independientes.

## 6. Sensibilidad, integridad y continuación

Tres mutaciones temporales e independientes:

1. Perder el segundo cierre: falla el contrato del cierre sobrante.
2. Retirar el nuevo E021: falla el contrato de tipos ausentes.
3. Atribuir al segundo cierre el span del primero: falla el contrato de span.

Se exige fallo de test concreto, no error de compilación. Restauración finally,
hash original intacto y tres controles restaurados aprobados; seis experimentos,
no seis mutaciones ni pruebas adicionales que sumar a 273. Se repiten también las
cuatro mutaciones estructurales anteriores sin cambios de referencias.

[Índice de evidencia](resultados-cierres-pendientes/README.md): baseline aprobado,
rojos previos, intento loader fallido, final, comparadores/deltas completos,
sensibilidad, hashes, auditoría, parche inverso y archivo lossless del loader.
La ausencia histórica de artefactos 3.102.10 sigue declarada; no se fabrica su log.

Desde la raíz, Python y Cargo en PATH:

```sh
python3 docs/desarrollo/resultados-cierres-pendientes/validar-suite.py
python3 docs/desarrollo/resultados-cierres-pendientes/comparar.py
# En exclusiva: altera temporalmente parser.rs y lo restaura.
python3 docs/desarrollo/resultados-cierres-pendientes/sensibilidad.py
```

**Fase 1b abierta.** Siguiente: retomar TYPE_CLOSE y cierres balanceados en el
reconocedor independiente, primero con pruebas, sin dividir shifts ordinarios.
No se afirma que todo retorno silencioso, consumo, recuperación o tipos del parser
estén resueltos. Siguen pendientes genéricos IDENT/contexto, tipos de función/tupla,
aliases, sufijos en EBNF, arrays C tras nombre, patrones amplios, comprensión/consulta
e interpolación; después can_assign/unificación, fixpoint y VCS/CI real.
Sin C0/inferencia/transferencia/ediciones, sintaxis nueva diseñada, gramática integral,
workspace completo, nueva matriz multibackend, fixpoint, CI remoto, commit/PR,
release estable, sellado ni subida a Drive.
