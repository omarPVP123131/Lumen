# Alcance previo — TYPE_CLOSE contextual sobre 3.102.14

## Objetivo previsto: 3.102.15, sólo gramática/reconocedor de pruebas

Conservar producción, lexer, parser, AST, formatter, walkers, loader productivo,
tests Rust y ambas referencias/manifests. No sintaxis nueva ni más correcciones
mezcladas: 3.102.14 ya resolvió las anomalías de cierre previamente observadas.

- Añadir TYPE_CLOSE como terminal contextual del reconocedor independiente:
  consume > completo o media unidad de >>, manteniendo cursor posicional.
  La segunda mitad sólo puede cerrarse con otro TYPE_CLOSE; no se presta a
  IDENT, literales ordinarios ni consumo completo de programa. Es subconjunto
  balanceado; el parser Rust puede admitir usos más amplios de esa mitad.
- Tokenización máxima conserva >> como token, sin división global ni heurística
  por regex de anidación. Añadir > y >> a puntuación cuando se use TYPE_CLOSE,
  aun si una gramática pequeña no los incluye como literales.
- Activar sin modificar los cuatro tests Python propuestos en 3.102.13. Añadir
  cuatro tests específicos de estado/cursor: alternativas, memoización, categoría
  ordinaria, EOF/medio token y anidación finita generada con clases conocidas.
- EBNF: cambiar sólo los tres cierres de contenedores lista/array, opcion/option,
  resultado/result a type_close = TYPE_CLOSE. No tipos de tupla/función, sufijo ?,
  genéricos IDENT, aliases nuevos ni cambios a cierre de parámetros de tipo.
- No reutilizar expresión ordinaria en patrones sin BitOr. Cierres de tipos
  dentro de cast de patrón sí conservan reglas contextualizadas.

## Contraste antes de ampliar

Verificar 800 hashes de fuentes base. La evidencia 3.102.14 llegó incompleta:
tras validar su respaldo loader, faltaban 62 artefactos fuera de él; se repusieron
35 sólo desde bytes existentes con hash idéntico, quedan 27 ausentes y cero
modificados entre los presentes. No regenerar sus logs ni atribuir nuevos
snapshots a aquella ejecución. Conservar manifiesto anterior y estado explícito.

Crear baseline nuevo sobre fuentes 3.102.14, no renombrar como histórico. Conservar
los 226 registros actuales completos antes de reglas, sin prometer comparación
contra el final histórico ausente. Comparación adicional posible: los 206 registros
baseline anteriores conservados, en su ámbito. Añadir 10 fuentes (6/4), inicialmente
parser-only: profundidad seis, comentario, string >>, comparación/BitOr tras cast,
cast de patrón y rechazos de cierres incompletos/sobrantes/shift separado.

Después de caracterizar, ampliar reglas y reclasificar sólo casos de esta familia,
sin cambiar fuentes/aceptación/códigos/ida-vuelta. Mantener parser-only comprensión,
consulta, binding OR válido, llamada genérica y sufijo opcional: las dos últimas
formas requieren reglas todavía no implementadas y no se fuerzan a rechazadas.
No convertir aceptación sintáctica en certificación semántica de tipos/asignación.

## Sensibilidad y evidencia

Ensayos en memoria del reconocedor: no dividir cierre compacto, permitir >
ordinario consumir media unidad, perder shift como token, aceptar TYPE_CLOSE
sin consumir ambas mitades, eliminar cierre de patrón, omitir una familia de tipo.
Centinelas concretos, sin errores de reconocedor como detección; fuentes intactas.
Repetir suite/diferenciales/guardas/mutaciones estructurales/calidad. Rust273 actual
no aumenta por nuevas fuentes; Python activa ocho nuevos si pasa (25→33).

Evidencia actual con respaldo **completo**, índice SHA256 y restaurador de sólo
ausentes, además del loader. Declarar ausencias históricas 3.102.10/3.102.14 sin
fabricar datos. Auditoría, comparación exacta, delta acotado y parche inverso.
Fase 1b abierta: resto de tipos/contextos, patrones, comprensión/consulta,
interpolación, después can_assign/unificación, fixpoint y VCS/CI real.
Sin C0/inferencia/transferencia/ediciones, gramática integral, workspace completo,
nueva matriz multibackend, fixpoint/CI remoto/commit/PR/release estable/sellado/Drive.
