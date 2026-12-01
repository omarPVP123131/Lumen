# Alcance previo — 3.102.14, cierres pendientes y tipo ausente

Base: 3.102.13. Verificar 777 hashes del inventario acotado y 105 de evidencia
anterior. Reponer loader sólo desde respaldo entregado, sin regenerar log.

## Corrección prevista, antes de EBNF

- Eliminar pending_greater global. Al consumir el primer cierre de ShiftRight
  exclusivamente dentro de eat_type_greater, materializar dos Greater en la
  copia privada de tokens del parser y consumir sólo el primero. El segundo
  debe seguir en su posición y con span de su segundo carácter: no puede saltar
  sobre identificador, coma, sufijo ?, sentencia ni declaración para cerrar otro
  tipo. No dividir ShiftRight en lexer ni shifts ordinarios.
- Sustituir el retorno silencioso default de parse_type por E021, mensaje
  «Se esperaba un tipo», span del token inesperado, sugerencia
  «Escribe un tipo válido». No instalar un error genérico para todo parse None.
- Mantener la corrección anterior del lookahead. Sin gramática/lexico Python
  ampliados, sin cambios de formatter/AST/walkers/loader ni referencias.

## Pruebas previas y contraste

Conservar el baseline completo del corpus anterior y contratos de anomalías
antes de modificar expectativas de ese test. Nuevos tests deseados en rojo antes
de producción: tres fuentes anómalas ahora diagnosticadas; cierre sobrante
precisamente en su segundo carácter; recuperación a imprimir(99) sin contaminación
de una lista posterior incompleta. Probar también EOF/tipos faltantes en listas,
opción, resultado y parámetros, y contextos de firmas/casts/campos.

Añadir fuentes positivas compactas/espaciadas con profundidades par/impar,
comparación y shifts. Negativas de nuevos diagnósticos, inicialmente parser-only.
Conservar las 206 expectativas anteriores; cualquier cambio de diagnóstico/AST
completo de una fuente rechazada se inventaría explícitamente, no se oculta tras
comparar sólo códigos. Tokens del lexer intactos. Todos los aceptados mantienen
formatter estricto sin exenciones/normalización nueva.

Actualizar el contrato de anomalías anterior sólo después del baseline, con
rechazo positivo y fotografía nueva separada; no afirmar que los tests anteriores
se preservan sin cambios si pasan de caracterización a regresión de corrección.
No certificación universal de recuperación, consumo o tipos por ausencia de errores.

## Sensibilidad y cierre

Mutaciones independientes: volver a perder segundo cierre, quitar diagnóstico
de tipo ausente y desplazar span al primer carácter. Fallo de test concreto, no
compilación; restauración finally byte por byte, hashes y controles restaurados.
Repetir suite acotada, 19 informes actuales y nuevos contratos frescos, diferenciales,
guardas, mutaciones estructurales y calidad. Clippy sema VM conocido explícito.

Después: informe con resultados realmente observados, comparación completa,
parche inverso, inventario acotado, auditoría/manifiesto, respaldo lossless de
loader actual. Fase 1b abierta; sólo entonces retomar TYPE_CLOSE en EBNF, seguido
del resto de tipos/contextos pendientes. Sin C0/inferencia/transferencia/ediciones,
sintaxis nueva diseñada, gramática integral, workspace completo, nueva matriz
multibackend, fixpoint, CI remoto, commit/PR, release estable, sellado o Drive.


## Comprobación derivada del mismo límite

Al dejar el segundo cierre en su sitio, añadir además contrato manual de sufijo:
`lista<lista<entero>>?` debe tener Opcion(Lista(Lista(Entero))), igual a la forma
espaciada. El bool anterior podía aplicar ? al tipo interior antes de consumir el
segundo cierre. Ejecutar este test también contra el parser anterior en aislamiento
y conservar su rojo antes de declararlo corregido. No se certifica por ello todo
sufijo ? en EBNF, ni se añade aún esta fuente al corpus agregado.


## Contrato histórico de loader afectado

La primera suite final falla en la clasificación baseline-silent-signature de
loader_equivalence.rs: `funcion entero f( {` ahora devuelve Parse/E021 en ambas
rutas. Conservar log/resultado fallidos y actualizar sólo ese test de equivalencia
para exigir error y detalle exacto. No tocar loader productivo, referencias,
oráculos ni hashes congelados. Comparar los trece JSON anteriores con los nuevos;
se espera sólo ese caso de memoria cambiado, no retirar la comparación diferencial.
