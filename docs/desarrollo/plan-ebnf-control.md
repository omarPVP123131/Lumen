# Alcance previo — EBNF acotada de patrones/control sobre 3.102.10

## Objetivo

Continuar fase 1b sin editar parser, lexer, formatter, AST, walkers ni loader de
producción. Mantener ambas referencias y la EBNF histórica. Primero repetir los
casos existentes y añadir fronteras ES/EN sobre implementación actual; después
extender sólo la EBNF mantenida y reclasificar casos contrastados.

## Subconjunto deliberado

- If-let y guard-let con bloque obligatorio, else opcional en IfLet y obligatorio
  en GuardLet; cadenas y rama else vacía conservadas por 3.102.10.
- Match parentizado, cero o más casos y un defecto opcional final. El cuerpo es
  secuencia de declaraciones/sentencias; un bloque explícito sigue siendo un
  Stmt::Block, no una envoltura inventada por el formatter.
- Patrones acotados: literales, identificadores, constructores opcion/resultado y
  enum sin genéricos, estructura sin genéricos/campos IDENT, tupla de dos o más
  elementos, lista, agrupación, accesos y aritmética/rangos comparables.
- Recursión de patrones separada de expression: el pipe BitOr está deshabilitado
  en match también dentro de agrupación, llamada, lista y campo de estructura.
  OR separa alternativas del brazo. Selector, guarda y cuerpo usan expression,
  donde BitOr sigue disponible. No usar ingenuamente expression como patrón.
- Esta gramática de patrones se usa también como subconjunto de los bindings de
  if/guard, no como afirmación de que el parser tiene un lenguaje Pattern propio:
  en Rust son Expr y admiten más formas. El binding válido `(a | b)` permanece
  parser-only, no se convierte en rechazo para acomodar la EBNF.

## Fuera de este incremento

Patrones con lambda, pipeline, ternario/lógica general; BitOr de bindings;
genéricos/keywords en campos; tuple unitaria; valores/guardas con todos los
constructores contextuales; desestructuración declarativa, tipos/léxico contextual
como >>. Las tuplas unitarias no están cubiertas por las garantías de ida/vuelta
actuales y requieren caracterización separada; no se infiere su corrección.
No C0, exhaustividad, bindings correctos ni divergencia por aceptación sintáctica.
No se amplía la expresión ordinaria global para introducir primarios fuera del
contexto de estos patrones.

## Pruebas y cierre

- Verificar 704 hashes base; conservar fuentes y corpus anteriores.
- Caracterizar casos nuevos parser-only antes de modificar EBNF; mantener siempre
  ida/vuelta estricta de los aceptados. No exenciones ni cambios de expectativas
  anteriores. Comparar AST con spans/tokens/diagnósticos completos antes/después.
- Tests independientes sobre gramática mantenida para recursión sin BitOr, frontera
  de brazos/default final, constructores y el límite declarado de binding BitOr.
  Añadir aserciones AST manuales para forma de alternativas, guardas y scopes.
- Sensibilidad en memoria sobre reglas separadas: OR omitido, BitOr introducido en
  patrón, guarda omitida y default adelantado. Exigir diferencias reales del corpus,
  no errores léxicos del reconocedor ni actualización de hashes para bendecirlas.
- Repetir runner/guardas/diferenciales, mutaciones estructurales y calidad; exigir
  los informes frescos adicionales. Conservar bloqueo conocido de VM explícito.
- Si pasa el alcance acotado, versionar 3.102.11. Sin gramática integral certificada,
  workspace completo, CI remoto, commit, release estable ni subida a Drive.
