# Contrato HTTP servidor mínimo — 3.102.0 / 0013

Contrato fijado antes del código. Alcance previo: `alcance-http-servidor-0013.md`. Linux, cinco motores; QA loopback. No TLS, WebSockets, framework, DNS ni publicación estable por cambiar VERSION.

## API aditiva y tipos

Módulo nuevo `http_minimo.nv` (prefijo exportado `http_minimo_`), compuesto con `tcp.nv`. No modifica PeticionHTTP/RespuestaHTTP de servidor.nv, ni RespuestaHTTP/RespuestaHTTPCompleta de red.nv ni sus literales.

- `PeticionHTTPMinima { metodo:texto, ruta:texto, cabeceras:lista<(texto,texto)>, cuerpo:lista<entero> }`.
- `RespuestaHTTPMinima { estado:entero, tipo_contenido:texto, cuerpo:lista<entero> }`.
- `leer_peticion(conexion, plazo_ms=10000)` / `read_request(...)`: resultado<PeticionHTTPMinima,texto>.
- `responder(conexion, respuesta, plazo_ms=10000)` / `respond(...)`: resultado<booleano,texto>; éxito sólo tras enviar todos los bytes y cerrar la conexión.
- `respuesta(estado,cuerpo,tipo_contenido="application/octet-stream")` / `response(...)`: constructor de RespuestaHTTPMinima. La validación de bytes/metadatos se realiza en responder, con resultado explícito.

El core interno de lectura devuelve tupla (metodo,ruta,cabeceras,cuerpo); el módulo construye el tipo público. No se exponen punteros, FD, free ni FFI arbitraria. Listener y accept son los de 0012, no un servidor global nuevo.

## Framing y límites exactos

- GET/POST, versión literal HTTP/1.1, exactamente un SP entre los tres elementos de request-line. Destino origin-form ASCII visible comenzando `/`, sin fragmento `#`; escapes `%` deben tener dos hex dígitos. No decodificación de URL ni normalización de rutas.
- Request-line máximo 4096 bytes **sin CRLF**. Bloque total desde el primer byte de request-line hasta el CRLFCRLF inclusive máximo 16384 bytes. Hasta 64 campos. Incluye Host y Content-Length en esa cuenta. Límites exactos se aceptan; un byte/campo más falla.
- CRLF estricto; sin LF suelto, CR suelto, NUL, no ASCII, obs-fold ni espacio antes de `:`. Nombres ASCII token; se devuelven en minúsculas. Valores ASCII imprimibles, SP/HTAB sólo como OWS inicial/final (se recorta); HTAB interior se rechaza. Duplicados genéricos preservados en orden.
- Host exactamente uno, no vacío: dominio ASCII de etiquetas 1–63 (alfanumérico y guiones interiores; total hasta 253, sin punto final), o IPv6 numérica entre corchetes, opcional puerto decimal 1–65535 de hasta 5 dígitos. Sin userinfo, coma, zona IPv6, whitespace interior o host sin corchetes con múltiples `:`. Host no se resuelve ni debe coincidir con la IP local.
- Cuerpo máximo 65536 bytes. Content-Length único, 1–20 dígitos decimales (ceros iniciales permitidos), sin signo/comas/overflow, valor hasta 65536. Ausente equivale a cero también para POST; no lectura hasta EOF para delimitar cuerpo. GET con cuerpo por Content-Length se admite explícitamente.
- Transfer-Encoding, Expect y Upgrade se rechazan siempre. Connection ausente o valor único `close` (case-insensitive); otros valores se rechazan. Sin chunked, descompresión, keep-alive o upgrade.
- Se leen **exactamente** el bloque de cabeceras y los bytes de Content-Length; no se consume deliberadamente más. Bytes posteriores permanecen sin procesar hasta cerrar, no se atiende una segunda petición. No se afirma detección de pipelining futuro o de bytes que el parser no leyó. Un cierre con datos pendientes puede provocar RST del SO: no se promete entrega universal de respuesta ante un peer que envía datos fuera del mensaje contratado.

## Estado, plazos y cierre

Cada ConexionTCP tiene fase HTTP privada compartida entre alias: nueva → petición leída → terminal. Una lectura HTTP por conexión. Responder sólo después de lectura exitosa; relectura o respuesta sin lectura = HTTP_SERV_ESTADO, termina/cierra al adquirir el mutex. El acceso TCP de bajo nivel existente no se elimina; no es una frontera de seguridad contra el propio programa que mezcle manualmente protocolos.

Plazos válidos 1–300000 ms (predeterminado 10000). Reloj monotónico. Cada llamada de lectura tiene un deadline total que incluye espera del mutex, cabeceras y cuerpo; cada respuesta tiene otro para toda la escritura. No se reinicia por fragmento/byte. Mutex ocupado se espera sólo hasta el deadline; close TCP conserva TCP_OCUPADA. No cancelación absoluta ni cota temporal de planificación del SO.

Tipos/arity/rangos incorrectos se rechazan sin I/O ni alterar la conexión. Una vez adquirido el mutex con argumentos válidos, errores de framing/EOF/plazo/I/O/estado cierran y terminan la conexión compartida. Si no se consigue el mutex antes del plazo, no se cierra por debajo de la operación de otro hilo. Conexión ya cerrada: TCP_CERRADA. Cerrar la escucha no cierra conexiones aceptadas.

No hay respuestas automáticas a entradas inválidas: el resultado describe el error y se cierra. No se promete enviar 400/408 si el transporte ya no permite escribir.

## Respuesta mínima

Estados enteros 200–599; cuerpo lista de 0–65536 bytes, cada elemento entero 0–255. 204, 205 y 304 exigen cuerpo vacío; 204/304 omiten Content-Length, 205 emite Content-Length: 0. Otros estados emiten Content-Length igual al número exacto de bytes. Frase de estado fija para códigos comunes, `Response` para los demás, válida como reason-phrase.

Content-Type entre 1 y 256 bytes ASCII imprimibles (32–126), sin controles/CR/LF/NUL. Sin cabeceras arbitrarias de respuesta en esta entrega. Se generan exclusivamente status-line HTTP/1.1, Content-Type, Content-Length cuando corresponda, Connection: close, línea vacía y cuerpo binario. Se cubren envíos parciales hasta completar o deadline/error. Se cierra en éxito y en fallo de escritura; no cierre manual de memoria.

## Errores estables

`HTTP_SERV_ARGUMENTOS`, `HTTP_SERV_FORMATO`, `HTTP_SERV_METODO`, `HTTP_SERV_VERSION`, `HTTP_SERV_HOST`, `HTTP_SERV_LONGITUD`, `HTTP_SERV_LIMITE`, `HTTP_SERV_NO_SOPORTADO`, `HTTP_SERV_EOF`, `HTTP_SERV_PLAZO`, `HTTP_SERV_IO`, `HTTP_SERV_ESTADO`, `HTTP_SERV_RECURSOS`; se conserva `TCP_CERRADA` para conexión cerrada. Sin backend Linux: HTTP_SERV_NO_SOPORTADO, no éxito simulado. La precedencia es primera comprobación fallida al procesar el flujo; no se promete un error específico cuando hay múltiples defectos.

## Verificación obligatoria

Parser común de bytes interno, consumido por VM y los runtimes nativos, con clientes/oráculos Python independientes para no confundir paridad con corrección. Corpus válido/malformado, límites exactos y +1, fragmentación, bytes binarios, EOF parcial, slow sender, estado/cierre/alias y validación de respuestas/inyección. C ASan/UBSan sin leak detector; pruebas de lifetime/GC y mutex reales. Regresión completa anterior, versionado coherente, pruebas de empaquetado, diagnóstico de cada fallo conservado, snapshot/manifest/Drive sólo al cerrar. CI remoto, otras plataformas, benchmarks, OOM/1 GB/una hora y certificación completa permanecen fuera.

## Aclaración de representación heredada (sin ampliar texto binario)

El rechazo de NUL en los bytes de petición es propio de esta capa y se prueba en el socket. Los metadatos de respuesta usan el contrato de texto vigente: los literales con U+0000 son E096 antes de ejecutar; la representación general de NUL dinámico introducido por archivos/FFI permanece fuera del contrato anterior (`ajuste-literales-nul-0011.md`). No se afirma que esta capa repare dicha representación en todos los productores de texto ni que detecte bytes que ya fueron truncados antes de recibirlos. Los cuerpos no pasan por texto y admiten todos los bytes 0–255. Esta aclaración no altera los límites/framing previos ni permite controles en metadatos representables.
