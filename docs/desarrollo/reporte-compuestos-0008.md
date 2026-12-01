# 0008 — Arrays, textos, ámbitos, préstamos y errores

Revisión de desarrollo `3.100.0-dev.0008-compuestos-errores`. VERSION permanece en **3.100.0**; no release ni certificación completa. [Contrato acotado y reproducción](contrato-compuestos-errores.md).

## Alcance y hallazgos

18 programas nuevos × cinco motores = **90 ejecuciones concretas**. Incluyen cargas de 1000 elementos/concatenaciones, texto de 1 MiB, Unicode, valores anidados, closures y salidas con errores. No equivalen a 90 casillas del catálogo.

| Fallo reproducido | Capa | Corrección |
|---|---|---|
| Catch exterior no recibe un nuevo error tras un catch interno | AOT C | El stack léxico de handlers se actualiza al cerrar un try aunque el manejador no emita limpieza runtime. |
| Return dentro de try deja handlers de una llamada que ya terminó | VM / AOT C, Cranelift y LLVM | Retirar los handlers de la llamada al retornar, sin eliminar los del llamador. C restaura la base guardada a la entrada. |
| `romper`/`continuar` abandonan scopes pero dejan handlers internos activos | IR / bytecode / tres AOT | Calcular handlers abandonados por salto y emitir exactamente esos cierres. Dos pruebas unitarias del análisis. |
| Mutaciones prestadas anteriores a una excepción se pierden en VM | VM | Descartar frames con el mismo write-back de préstamos y limpieza de scopes usado por el retorno normal; también en propagación de resultado. |
| Evaluar un retorno que puede fallar después de retirar el try impide atraparlo | AOT C | Evaluar una vez en temporal y comprobar el error antes de restaurar la base de handlers. |
| `intentar expresion` retorna sin cerrar handlers o confirmar préstamos | VM / tres AOT | Unificar la salida temprana con la limpieza de retorno; fixtures de 100 llamadas y error posterior. |
| Abrir más de 64 handlers escribe fuera del array del runtime C | VM / runtime / tres AOT | Límite comprobado antes de insertar; el error se propaga al handler existente sin indexar −1 ni consumir un handler ficticio. PushHandler se considera una operación que puede lanzar. |
| Error en el cuerpo del catch vuelve al handler ya consumido después de un return | AOT Cranelift / LLVM | Reconstruir estado léxico por instrucción a partir del IR, incluso si la emisión omite PopHandler inalcanzable. |
| ASan detecta lectura de redzones del stack en GC conservador durante concatenaciones | Runtime C sanitizado | No leer palabras envenenadas; determinar límites sobre el stack real y visitar frames vivos del fake stack por la API pública ASan. Sin `no_sanitize` ni desactivar fake stack. Prueba de raíces vivas con umbral GC reducido. |

No se cambió el oráculo para coincidir con los motores. La primera pasada también encontró fallos de los fixtures: faltaba importar/resolver `texto`, se usó un identificador reservado y se había supuesto soporte para prestar directamente un campo. Se corrigieron esos supuestos y se documentó **W060/préstamo de proyecciones no habilitado**, sin ampliar ownership accidentalmente.

## Validación del cierre

- **18 programas compuestos, 90 PASS / 0 FAIL**, VM/JIT/C/Cranelift/LLVM. El modo CLI `rust` es Cranelift, no un sexto motor.
- Torture conjunto: **195 ejecuciones PASS / 0 FAIL**: 65 base + 40 numéricas + 90 compuestas.
- Catálogo de 584 casillas: **130 PASS, 0 FAIL, 39 NO SOPORTADO, 42 NO APLICA, 373 NO EJECUTADO**. Avance frente a 0007: 21 casillas nuevas con evidencia, no 90. Join es código de usuario del fixture, no una API builtin nueva; referencias solo en el alcance explicado en el contrato.
- C ASan/UBSan: **26 PASS / 0 FAIL**, ocho programas numéricos y 18 compuestos. Leak detection desactivada. La prueba de raíces fuerza umbral GC 65536 y fake stack activo, comprueba salida exacta y exige registros GC sin aceptar diagnósticos del sanitizador.
- Rust workspace: **1282 PASS / 0 FAIL / 0 ignorados**. Incluye nueve regresiones AOT nuevas y dos unitarias de IR; no volver a sumar estos once al total.
- Regresión: paquetes CLI 17, herramientas 27, base 55, cabeceras HTTP 145, respuesta HTTP 165, opciones HTTP 130 y HTTPS 55 PASS.
- Formato/Clippy/separación exit 0; se preservan avisos Cargo de dependencias de manifiesto. Empaquetado Python: cuatro tests PASS.
- CLI SHA-256: `9ba72141ede574ce3c9116e61f9212c770d85942e07b8b2488082dd34a9e118b`. La evidencia final debe identificar este mismo binario; los diagnósticos previos conservan sus hashes históricos.

## Evidencia y límites

[Índice de resultados](resultados-compuestos-0008/README.md): JSON de comandos/salidas/exit/tiempos/RAM, matriz completa, logs Rust/sanitizadores/regresión y fuentes generadas. Los diagnósticos fallidos iniciales y la detección ASan se conservan separados. Los procesos de validación se detuvieron al cambiar compilador/runtime y se repitieron, no se reutilizan cierres parciales de otros binarios.

Pruebas en Linux x86_64, ejecutable debug. No prueban ausencia de fugas, consumo global acotado, semántica completa de transferencia/move, todos los Unicode o errores, concurrencia de referencias ni otras plataformas. OOM, 1 GB, un millón de elementos y cargas de una hora permanecen pendientes de aislamiento. No se necesitó habilitar swap.

## Entrega y siguiente bloque

Snapshot separado en Drive `lumen`, sin reemplazar 0001–0007. Fuentes, tests, contrato y evidencia, sin compilados/cachés ni claves. El índice vivo se actualiza después de sellar el ZIP; no se reescribe un snapshot para incorporar su propio hash.

Siguiente bloque autorizado: **concurrencia y diferencias entre motores**, luego fuzz/cargas acotadas. Solo después TCP opaco y servidores TCP/HTTP mínimo. Clases/interfaces/GUI siguen diferidas. **No se ha añadido TCP ni servidor** en este incremento. Las limitaciones HTTP/paquetes de 0005/0006 se mantienen.
