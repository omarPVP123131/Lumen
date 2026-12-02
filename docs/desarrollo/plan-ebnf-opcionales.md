# Alcance previo — sufijos opcionales sobre 3.102.15

## Incremento previsto 3.102.16

Verificar 814 hashes fuente y las 112 entradas de evidencia previa. Restaurar
sólo ausentes desde su respaldo completo, byte por byte, nunca regenerar logs.
Mantener explícitas las ausencias históricas 3.102.10/3.102.14.

La sonda previa de 22 fuentes (preservada) confirma: repetición de ? produce
Opcion anidadas, antes/después de contenedores cambia nivel AST; prefijos prestado/
dueno mantienen wrapper fuera del opcional interior. Punto? se acepta en firma/
campo pero no como declaración directa. Se deja fuera IDENT con sufijo, tipos de
tupla/función y acceso seguro; no se universaliza todo parse_type por una regla.

El cast consume ? con avidez: `dato como entero ? uno:dos` es rechazado, mientras
`(dato como entero)?uno:dos` y `dato como entero ?: otro` se aceptan. `?:` y `?.`
son tokens máximos distintos de ?. En patrón `entero? :` difiere de `entero?:`.

## Reglas y reconocedor previstos, después de caracterización

- type sigue distinguiendo IDENT simple de non_ident_type. Factorizar las bases
  builtin escalares/contenedores en optional_atom; sufijo sólo sobre ellas.
  Prefijos prestado/dueno llaman recursivamente type, sin agregar opcional exterior
  artificial. No introducir IDENT? en todos los contextos ni corregir producción.
- TYPE_SUFFIX: terminal posicional del reconocedor, cero o más tokens ? consumidos
  con **máximo recorrido, sin retroceso**. No equivale a repetición EBNF ambigua.
  En media unidad de >> sólo admite consumo vacío: queda pendiente TYPE_CLOSE.
  Añadir ?, ?: y ?. a puntuación máxima al usarlo; no implementar acceso seguro.
- EBNF type_suffix = TYPE_SUFFIX; ni ? de ternario agrupado ni ?: de Elvis ni ?.
  se consumen como sufijos. Mantener TYPE_CLOSE y patrón recursivo sin BitOr.

## Contratos antes de reglas

24 nuevas fuentes (16/8), primero parser-only, todas aceptadas pasan formatter
estricto sin exenciones. Dos tests Rust manuales: niveles Opcion/Lista repetidos
y cierre compacto/espaciado; wrapper prestado y contraste Cast/ternario/Elvis,
Question/QuestionColon/QuestionDot. Fotografía completa de corpus baseline/final.
Cuatro Python nuevos, rojos antes de reglas: aceptación acotada, léxico máximo,
avidez/cursor y matriz sintética 64 fuentes/variantes (profundidad 1–4, ? interior
0–3 y exterior 0–3). No nuevas pruebas Rust por cada fixture o repetición.

Después ampliar sólo si la caracterización pasa. Reclasificar cierre_opcion_sufijo
anterior y las 24 nuevas, sin cambiar fuentes/expectativas/códigos anteriores.
Sensibilidad en memoria: omitir sufijo, permitir retroceso (robar ? al cast),
consumir sólo uno, fusionar ?: como dos tokens, y prestar media unidad de >>.
Repetir suite, contratos frescos, guardas/diferenciales/calidad/mutaciones previas.

## Evidencia y límites

Sin código productivo, referencias, EBNF histórica o tests históricos modificados;
sólo nuevos tests manuales y ampliación de reglas/reconocedor de pruebas. Respaldo
completo actual con verificación de restauración en copia y rechazo de corrupción.
Fuentes/delta/hash/patch inverso, comparación exacta y auditoría. Fase 1b abierta;
siguiente IDENT/contexto y/o otras familias de tipos, sin ampliar todo a la vez.
Sin C0/inferencia/transferencia/ediciones, semántica certificada, nueva sintaxis
diseñada, gramática integral/workspace completo/matriz multibackend nueva/fixpoint/
CI remoto/commit/PR/release estable/sellado/Drive.
