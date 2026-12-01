# Alcance previo — cierres de tipos y léxico contextual (base 3.102.12)

## Incremento acotado previsto: 3.102.13

Comenzar la reconciliación de tipos por el cierre de contenedores builtin:
lista/array, opcion/option y resultado/result, incluidos prestado/borrowed y
dueno/owner ya representados. No certificar todo parse_type de una vez.

- Caracterizar primero tokenización Rust y AST/formatter para cierres compactos
  >>, espaciados > >, profundidades pares/impares y mezcla con shifts/comparaciones.
- Conservar ShiftRight en expresiones y patrones; no dividirlo globalmente.
- Probar cierres faltantes y cierres sobrantes; investigar por separado los
  posibles efectos de pending_greater del parser. No corregir producción ni
  forzar expectativas negativas si una forma realmente se acepta.
- Reconocedor independiente con terminal contextual TYPE_CLOSE: consume > o
  media unidad de >> sólo en cierre de tipo, exigiendo completar la otra mitad
  con otro TYPE_CLOSE antes de tokens ordinarios. La tokenización sigue máxima
  (>> indivisible como token), no reescritura de fuentes ni regex de anidación.
- No ampliar IDENT<...> genérico: su lookahead depende del contexto de parámetros
  de tipo. Tipos de función, tupla, sufijo ?, impl Trait, aliases contextuales y
  arrays C tras nombre quedan para siguientes bloques. No inferencia/C0.

## Red antes de editar reglas

Verificar 750 hashes base y los 87 artefactos de evidencia anterior, reponiendo
sólo ausentes desde su archivo lossless. Mantener declarada la ausencia 3.102.10.
Conservar 182 observaciones completas anteriores y añadir fuentes inicialmente
parser-only. Diagnósticos y léxico completos mediante snapshot existente.
Contratos manuales de token ShiftRight/Greater, tipos AST anidados y expresión
ShiftRight posterior; todas las aceptadas certificadas deben pasar formatter
estricto sin exenciones. Caracterizar rarezas fuera de esa certificación sin
reclasificarlas a subset. Tests Python nuevos rojos antes del terminal contextual.

Sensibilidad prevista: no dividir >> en tipos, permitirlo como > ordinario,
dividirlo globalmente, perder shift de expresión/patrón. Casos centinela concretos,
ningún error del reconocedor como sustituto de diferencia de aceptación.
Repetir runner, informes frescos, guardas/diferenciales y calidad previos.

Producción, referencias y EBNF histórica intactas. Evidencia baseline/final,
comparación exacta de corpus anterior, deltas/hashes, auditoría y archivo loader
actual verificable. Fase 1b abierta. Sin sintaxis nueva, semántica, workspace
completo, nueva matriz multibackend, fixpoint, CI remoto, commit/PR, release estable,
sellado ni subida a Drive.

## Revisión de alcance tras caracterización, antes de editar producción

La suite baseline con 24 nuevas fuentes falla en formatter en exactamente dos
casos: tipo_resultado y tipo_result_en. El formatter emite Resultado<...>> y
find_token_after_type_args no cuenta ShiftRight, por lo que la salida balanceada
no entra a parse_declaration. Se conserva el log exit 101 y las expectativas
estrictas, sin retirar fuentes ni añadir exenciones.

3.102.13 pasa a ser **corrección previa**, no ampliación EBNF: añadir sólo
ShiftRight al lookahead del cierre de argumentos de tipo, cuando su profundidad
permita dos cierres sin sobrante. Conservar >, delimitadores y shifts ordinarios.
Antes de esa corrección, crear un contrato directo de formatter en rojo que exija
AST/idempotencia (además del agregado de corpus ya fallando).

Los cuatro tests Python propuestos (3 fallos/1 error con el reconocedor previo)
se conservan íntegros en evidencia/pendiente, fuera de la suite activa: necesitan
un terminal TYPE_CLOSE aún no implementado. No se presentan como pruebas verdes
ni se certifican nuevos casos EBNF. Los 24 casos nuevos permanecen parser-only.
No se cambia gramática mantenida, léxico Python, lexer/AST/formatter de producción
ni pending_greater. Las tres anomalías observadas se guardan como contratos de
comportamiento actual y pendientes, no como diseño aprobado o sintaxis certificada.
La EBNF contextual y el resto de tipos siguen después de resolver este bloqueo.
