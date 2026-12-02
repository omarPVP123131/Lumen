# Alcance previo: correcciones de control sobre la base 3.102.9

Continúa el diagnóstico de patrones/control, no el diseño de nueva sintaxis.

## Dos cambios separados y observables

1. Formatter: decidir presencia de else mediante Option, no longitud. Conservar
   `Some([])` y no inventar else para `None`, tanto en If como en IfLet. Mantener
   la política actual de cadenas y bloques. No tocar normalize ni introducir
   exenciones. Reproducir primero los dos fallos del corpus y una matriz ES/EN.
2. Parser: `parse_block` ya requiere `{`, pero retorna None silenciosamente cuando
   falta. Emitir E017 en el token actual (también EOF), coherente con los usos
   existentes de E017 para llaves iniciales en try/catch. No consumir tokens nuevos
   ni rediseñar synchronize. El helper compartido afecta a sus llamadores, no sólo
   if-let: probar también if, while, for/foreach, funciones y lambda. No cambiar
   firmas, AST, lexer, ámbitos ni recuperación. El AST parcial de entradas erróneas
   no se promete completo; el objetivo es que no parezcan programas válidos.

## Pruebas antes de implementar

- Guardar fotografía exacta AST con spans, tokens, errores completos y errores
  suprimidos de los 144 casos antes de tocar producción.
- Agregar aserciones de E017 completo, posición exacta, EOF y recuperación hacia
  una instrucción posterior. Deben fallar sobre el parser previo.
- Sustituir deliberadamente la caracterización positiva de tres fuentes con
  bloques ausentes por rechazo E017. Conservar fuentes byte por byte, documentar
  los tres cambios de expectativa y retirar su participación del formatter.
- Fotografía intermedia después de corregir sólo formatter: parser idéntico;
  formatter sin las dos pérdidas. Después corregir parser y comparar de nuevo.
- Contrastar los 141 casos restantes exactamente (AST, tokens y diagnósticos).
  En los tres afectados sólo se permite el nuevo diagnóstico; tokens y AST de
  recuperación deben permanecer iguales. La matriz adicional prueba el helper.
- Sensibilidad: reintroducir por separado pérdida de else en If/IfLet y silencio
  de parse_block, en copia aislada; exigir fallos de aserción, no de compilación.
- Repetir runner completo, ambos diferenciales/oráculos, mutaciones estructurales,
  fmt, Clippy y separación. Distinguir el bloqueo conocido de dead_code de VM.

## Exclusiones y cierre

No ampliar todavía EBNF: primero cerrar estas regresiones, versionar 3.102.10 si
se validan y después continuar patrones/control. Sin semántica/C0/inferencia/
transferencia/ediciones, sintaxis nueva, normalizaciones adicionales, retiro de
referencias, CI remoto, commit, release ni subida a Drive. El alcance es finito,
no prueba universal de recuperación ni gramática integral.

## Hallazgo del contraste exacto, antes del cierre

La hipótesis de 141 vectores íntegramente iguales resultó demasiado estrecha:
`retorno_lambda_d` ya era rechazo y también llega al bloque ausente ante `:`.
Su AST/tokens/fuente/suprimidos no cambian, pero añadir E017 interactúa con la
política existente de deduplicación. El vector anterior [E012 al `)`, E020 al `:`]
pasa a [E017 al `:`, E012 al `)`, E020 al `;` final], con un suprimido en ambos.
No se modifica error/synchronize para ocultarlo. Se registra como **cuarto cambio
exacto de diagnósticos**, distinto de las tres expectativas de aceptación que sí
cambian. Los otros 140 registros completos deben ser idénticos y los AST/tokens
los 144. Se añade contrato explícito del vector completo de esa lambda rechazada;
no se relaja su rechazo ni se incorpora la anotación de retorno a la sintaxis.
