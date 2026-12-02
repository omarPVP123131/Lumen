# Cliente HTTP de texto: VM y runtime nativo

Este contrato continúa y actualiza `contrato-http-parcial.md`. No significa auditoría de red cerrada ni soporte de todo HTTP/TCP.

## API y resultados

Se conservan `red_http_obtener(url)` y `red_http_enviar(url,cuerpo)`, con resultado `resultado<texto,texto>`, y los cuatro intrínsecos españoles/ingleses existentes. Éxito: `exito(cuerpo)`; fracaso: `error(descripcion)`. No se exponen punteros ni un cliente HTTP basado en ejecutar el comando externo curl.

- Solo `http://` y `https://`; 2xx como éxito.
- GET vacío y texto Unicode son válidos. POST envía texto; `Content-Type` es `text/plain; charset=utf-8`.
- No se siguen redirecciones: 3xx es `HTTP_ESTADO`. No es una defensa SSRF completa.
- Cuerpo de respuesta máximo predeterminado **1 MiB**, aplicado durante lectura, también al contenido gzip descomprimido. No se acumula una respuesta arbitraria antes de verificarlo.
- Plazo predeterminado del cliente **10 segundos**. No se promete cancelación absoluta del DNS del sistema: según el resolvedor/biblioteca, una resolución puede exceder el plazo.
- UTF-8 estricto. **Un NUL en el cuerpo recibido se rechaza**, para no truncarlo en el runtime C. No se promete soporte general de NUL en entradas o textos del lenguaje.
- Truncamiento, descompresión fallida y timeout de lectura no son éxito vacío.
- Proxies de entorno desactivados explícitamente en ambas implementaciones. No hay aún API de configuración de proxy.
- HTTPS conserva validación de certificado y nombre del servidor. No se implementa cifrado propio ni se desactiva verificación para hacer pasar pruebas.

Prefijos: `HTTP_ARGUMENTOS`, `HTTP_URL`, `HTTP_ESTADO`, `HTTP_TRANSPORTE`, `HTTP_LECTURA`, `HTTP_LIMITE`, `HTTP_TEXTO`. Los detalles de transporte/lectura dependen de la biblioteca y del sistema: no se exige igualdad byte a byte entre errores de ureq y libcurl. No son todavía una enumeración pública de errores estructurados.

## Implementaciones y dependencias

| Modo | Servicio |
|---|---|
| VM | ureq/rustls de las dependencias Rust |
| JIT | Servicio de la VM; no se afirma que la operación de red se haya compilado JIT |
| C | Runtime C compartido con libcurl |
| Cranelift (`rust`) | Mismo servicio mediante shim de handles |
| LLVM | Mismo servicio mediante shim de handles |

El build nativo de un programa HTTP requiere **pkg-config y libcurl de desarrollo >= 7.85.0**. El CLI consulta versión y flags, interpreta sus comillas con `shlex` y pasa argumentos al compilador sin un shell. `PKG_CONFIG` puede seleccionar el ejecutable del host. Ese ejecutable y sus metadatos son configuración confiable de construcción, no fuente LÚMEN.

En Debian/Ubuntu, por ejemplo: `pkg-config`, `libcurl4-openssl-dev`, GCC/Clang. TLS nativo usa el backend y las autoridades de confianza de la instalación de libcurl; no se presupone que sean idénticos a los de rustls. La distribución del binario HTTP debe declarar sus dependencias dinámicas; «sin imports stdlib» no significa «sin runtime/libc/libcurl/TLS».

Si falta la dependencia, el CLI devuelve **E094 antes de crear directorios o archivos de salida**. Los programas sin llamadas HTTP retenidas no necesitan libcurl. HTTP cross-compilado sigue rechazado con E094: no se aplican silenciosamente flags del host a otro target. Windows/macOS requieren su propia toolchain/dependencia y validación real; la ejecución Linux no los certifica.

Las APIs Rust de generación AOT son de implementación: para habilitar su servicio HTTP se compila el C/shim con `-DLUMEN_HTTP_CURL=1` y los flags de libcurl. Sin esa opción el servicio devuelve `error(HTTP_DEPENDENCIA:...)`, nunca éxito ficticio. El CLI hace esa configuración automáticamente cuando procede.

Cada petición libera su easy handle, cabeceras y buffer auxiliar; libcurl se inicializa una vez por proceso, de forma sincronizada. No se ejecuta cleanup global mientras puedan existir peticiones de otros hilos. Esto no certifica la concurrencia del resto del runtime.

## Funciones importadas y alcanzabilidad

Importar `red` también introduce funciones TCP/servidor todavía no soportadas de forma uniforme. Para un build HTTP, el CLI elimina funciones no alcanzables por llamadas/referencias estáticas desde la entrada, conservando sus ancestros léxicos y metadatos coherentes. Así se puede usar el cliente HTTP sin compilar stubs TCP no utilizados.

La poda es deliberadamente conservadora: una llamada indirecta, reflexión o un builtin alcanzable que no esté clasificado como libre de callbacks cancela la poda completa. No se eliminan callbacks para forzar una compilación verde. En esos programas puede seguir apareciendo un diagnóstico de capacidad por otras funciones importadas. No se afirma alcanzabilidad completa para reflexión dinámica ni paridad de todas las combinaciones de módulos.

## Verificación y pendientes

La evidencia de la etapa inicial está en `reporte-http-nativo.md` y `resultados-http-nativo/`. La extensión de confianza explícita y HTTPS positivo se describe en `contrato-confianza-https.md` y `reporte-confianza-https.md`.

La continuación [respuesta HTTP tipada](contrato-respuesta-http.md) incorpora estado/cuerpo en APIs nuevas; las anteriores mantienen este contrato. El cierre todavía exige cabeceras públicas, políticas de credenciales/destinos/cancelación y plataformas reales. Las continuaciones incorporan HTTPS positivo con CA local mediante `LUMEN_HTTP_CA_FILE` y [opciones de plazo/límite por petición](contrato-opciones-http.md), sin desactivar verificación; no certifican toda PKI/TLS. TCP opaco/EOF/cierre y servidor HTTP son pendientes separados. La suite externa completa sigue sin ejecutarse.
