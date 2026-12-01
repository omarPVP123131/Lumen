# Confianza HTTPS explícita

Extensión del cliente de texto descrito en `contrato-http-nativo.md`. No añade un modo TLS inseguro ni implementa criptografía propia.

## Configuración del proceso

`LUMEN_HTTP_CA_FILE` es la ruta a un archivo **PEM de certificados públicos de confianza**, de hasta 1 MiB. Es configuración del proceso que ejecuta el programa: se aplica tanto a `lumen run` como al ejecutable nativo. Establecerla solo durante `lumen build` no incrusta certificados ni conserva esa variable dentro del binario.

- Sin la variable se conservan las autoridades predeterminadas de ureq/rustls o libcurl/su backend TLS. No se promete que ambos almacenes sean idénticos.
- Con la variable, la VM crea un almacén explícito con los certificados PEM. El runtime nativo lee una copia acotada y la entrega mediante `CURLOPT_CAINFO_BLOB`, desactivando el directorio CA adicional. El comportamiento está probado en Linux con libcurl/OpenSSL; otros backends y plataformas requieren su propia validación.
- La configuración se lee por petición HTTPS. No hay una promesa de recarga concurrente segura de variables de entorno; configurar el proceso antes de iniciarlo.
- Un archivo ausente, vacío, excesivo, con NUL o que no contenga certificados interpretables produce `error(HTTP_CONFIGURACION:...)`. **No se vuelve silenciosamente al almacén predeterminado**.
- Un archivo válido con otra CA, o un certificado de servidor con nombre incorrecto, produce `error(HTTP_TRANSPORTE:...)`. Confiar en la CA no omite la comprobación del nombre del servidor.
- HTTP sin TLS no carga esta configuración; un archivo CA mal configurado no cambia una petición `http://`.
- La lectura del archivo se hace una vez por petición. El runtime nativo usa un blob en memoria, no vuelve a abrir la ruta durante el handshake.
- Se conserva verificación de cadena y nombre. El cliente nativo configura TLS mínimo 1.2; rustls utiliza sus versiones seguras predeterminadas (1.2/1.3 en esta construcción).

El archivo debe proceder de una fuente confiable. Autorizar una CA permite confiar en los certificados que emita; no apuntar a un archivo controlado por un tercero no confiable. No incluir claves privadas en este archivo. Esto no es una frontera de sandbox frente al código que controla su propio proceso, entorno o archivos.

No se expone una API de punteros, FFI pública o desactivación de verificación. TLS se sigue delegando a las dependencias mantenidas existentes. Esta extensión no añade una biblioteca criptográfica nueva.

## Pruebas locales

`tests/red/verificar_confianza_tls.py` genera una CA, otra CA distinta y dos certificados de servidor (nombre correcto e incorrecto). Sus claves y certificados son efímeros y se eliminan al terminar. Solo escucha en localhost.

Once casos se ejecutan en cada modo: sin CA explícita, GET/POST con CA correcta, CA distinta, nombre incorrecto, archivo ausente/vacío/inválido/excesivo/certificado corrupto, y HTTP que ignora la configuración TLS. Son 55 comprobaciones: 10 éxitos HTTPS, 5 éxitos HTTP y 40 rechazos esperados. Se generan seis ejecutables nativos y se reutilizan con argumentos; no se confunde compilación con ejecución.

Los subprocess tienen límites de tiempo, las respuestas son pequeñas y los servidores se cierran al terminar. `LUMEN_REQUIRE_HTTP_NATIVE=1` hace fallar el runner si falta una dependencia/modo, en vez de aceptar NO EJECUTADO como certificación completa.

## Límites

La ejecución local no certifica Windows/macOS, todos los backends TLS de libcurl, revocación/OCSP, mTLS, cifrados concretos ni el comportamiento de todas las cadenas PEM malformadas. Se prueba aceptación y rechazo con PKI local efímera, no todos los sitios HTTPS públicos.

La continuación [opciones HTTP](contrato-opciones-http.md) añade plazo/límite por petición. La continuación [respuesta HTTP tipada](contrato-respuesta-http.md) incorpora estado/cuerpo. Siguen pendientes cabeceras, conexiones TCP opacas, cancelación y la suite externa completa.
