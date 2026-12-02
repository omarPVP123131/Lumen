# Informe de opciones HTTP — revisión de desarrollo 0003

## Alcance

Se añadieron `OpcionesHTTP`, constructores español/inglés y GET/POST con opciones por petición. Los cinco modos conservan las funciones anteriores y el resultado `exito/error`. Los rangos son 1–300000 ms y 0–16777216 bytes descomprimidos. El constructor solo construye el valor; el cliente valida antes de realizar E/S. Véase el [contrato](contrato-opciones-http.md).

La implementación incorpora validación estricta común en VM/JIT y en el runtime nativo compartido por C, Cranelift y LLVM; detección de dependencia y prioridad de funciones propias para los nuevos nombres. No se añadieron cabeceras, estado estructurado ni sockets.

## Evidencia ejecutada

Entorno: Linux x86_64, CLI estándar debug, VERSION 3.100.0. Se exige `LUMEN_REQUIRE_HTTP_NATIVE=1`; no se aceptaron omisiones de las dependencias nativas.

- **Workspace: 1245 PASS**, 0 FAIL, 0 ignorados. Incluye el nuevo test unitario de opciones estrictas; no se suman otra vez sus aserciones internas.
- **Opciones HTTP: 130 PASS**, 0 FAIL, 0 NO EJECUTADO: 26 casos por cada uno de los cinco modos.
- **Confianza HTTPS: 55 PASS**, sin fallos ni omitidos: regresión de la revisión anterior.
- **TLS local no confiable: 5 PASS**, todos rechazos correctos.
- **Regresión general: 50 PASS**, sin fallos ni omitidos.
- **Clippy estándar y legacy, formato y separación: PASS**. Se conservan los avisos de dependencias de manifiesto Cargo; no se anuncian cero avisos absolutos.
- **Legacy seleccionado: 17 PASS**. No es la ejecución de todas las capacidades archivadas.
- **Empaquetado: 4 PASS**. No se creó un nuevo binario release.

El runner de opciones verifica: respuesta vacía con límite cero; rechazo de cuerpo no vacío con cero; UTF-8 exacto/excesivo medido en bytes; gzip con límite sobre el cuerpo descomprimido; plazo corto antes de cabeceras y durante lectura; cinco rangos inválidos; máximos válidos; POST en español/inglés; GET inglés y constructor predeterminado; firmas GET/POST anteriores; seis tipos inválidos en intrínsecos; aridad incorrecta.

Las comprobaciones de timeout exigen error y una cota tolerante del proceso completo. No constituyen un benchmark de latencia ni una garantía de tiempo real/DNS. Las respuestas tardías locales son de 300 ms y el plazo solicitado, 20 ms.

Los tests CLI existentes se ampliaron con los nuevos intrínsecos: rechazo E094 sin generar archivos cuando falta la dependencia y función propia homónima sin exigir libcurl. Sus casos están incluidos en el total del workspace.

CLI SHA-256: `ea40cd68af6aefaede6a6ffa93bf7a84f93c1561f33cca863b943b96fc9ecc48`.

## Reproducción y trazabilidad

El runner reproducible es `tests/red/verificar_opciones_http.py`; se añadió al workflow Linux con su artefacto JSON. Añadir un workflow no significa haberlo ejecutado remotamente. Los logs, matrices y hashes del cierre se conservaron bajo `resultados-opciones-http/`, sin servidores, ejecutables de pruebas ni claves efímeras.

El snapshot de fuentes de este cierre se identifica como `3.100.0-dev.0003-opciones-http`, con ZIP y manifiesto SHA-256 en la carpeta Drive `lumen`. Los índices vivos se actualizan después de subir y verificar los archivos: esa actualización posterior no modifica el ZIP. No se reemplazan revisiones anteriores ni binarios históricos.

## Límites y pendientes

- No ejecutados Windows/macOS, CI remoto ni la suite externa completa de 37 secciones/84 aserciones.
- No instrumentado el fallback JIT; se verifican modos de CLI y salidas, no ejecución interna de cada instrucción.
- DNS del sistema puede exceder el plazo. El límite de cuerpo no es límite global de memoria del proceso.
- Pendientes: respuesta con estado/cabeceras, cancelación, políticas ampliadas de destinos/credenciales, TCP opaco y servidores.
- Continúan las dependencias runtime/libc/TLS: «sin imports» no significa binario independiente de ellas.
- No es release ni certificación universal de TLS/plataformas/rendimiento. VERSION no se incrementó.
