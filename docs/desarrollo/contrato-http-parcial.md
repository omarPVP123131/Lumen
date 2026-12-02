# Cliente HTTP: contrato parcial y límites

> Etapa histórica: el cliente nativo se implementó después. Estado vigente en `contrato-http-nativo.md` y `reporte-http-nativo.md`. Se conservan las cifras y carencias de esta etapa como historial.

Estado: cliente de texto retenido, en estabilización. **No se declara cerrada la auditoría de red ni la paridad nativa.**

## Superficie existente

- `red_http_obtener(url)` → `resultado<texto, texto>`.
- `red_http_enviar(url, cuerpo)` → `resultado<texto, texto>`.
- Los intrínsecos equivalentes son `__http_obtener` / `__http_get` y `__http_enviar` / `__http_post`.

El éxito devuelve `exito(cuerpo)`; el fracaso devuelve `error(descripcion)`. Ya no se entrega texto suelto para el éxito mientras el wrapper anuncia un resultado. La semántica estática de los cuatro intrínsecos coincide con esa firma.

## Reglas implementadas en VM

- GET recibe una URL textual; POST recibe URL y cuerpo textuales. No convierte otros valores a texto silenciosamente.
- Solo esquemas `http://` y `https://`. HTTPS sigue delegado a ureq/rustls; no se implementa criptografía propia.
- Solo estados 2xx son éxito, incluido un cuerpo vacío legítimo.
- No se siguen redirecciones automáticamente; un 3xx produce error de estado. Esto evita cambiar de destino implícitamente, **no constituye una defensa completa contra SSRF**.
- Plazo configurado en el cliente: **10 segundos**, incluida lectura. La resolución DNS del sistema no se puede interrumpir mediante las APIs que usa ureq y puede exceder ese plazo. No se promete un límite temporal absoluto para dominios arbitrarios.
- Máximo de cuerpo entregado: **1 MiB (1 048 576 bytes)**. Se lee como máximo un byte adicional para detectar el exceso; no se acumula primero un cuerpo sin límite. La comprobación se realiza sobre el lector de respuesta que entrega ureq, después de las descompresiones que efectúe la biblioteca.
- El cuerpo se exige UTF-8 válido; no se reemplazan bytes inválidos ni se aplica conversión automática de charset. HTTP binario y otras codificaciones quedan pendientes.
- Un cuerpo truncado, timeout de lectura o error de descompresión no se convierte en `exito("")`.
- Los errores usan prefijos distinguibles: `HTTP_URL`, `HTTP_ARGUMENTOS`, `HTTP_ESTADO`, `HTTP_TRANSPORTE`, `HTTP_LECTURA`, `HTTP_LIMITE`, `HTTP_TEXTO`. El detalle de errores del sistema/biblioteca no es una cadena portable ni una nueva enumeración tipada.

## Matriz de soporte, no de equivalencia

| Modo | Estado |
|---|---|
| VM | Implementación y pruebas locales del contrato de texto |
| JIT | La llamada usa el servicio de la VM; probar el modo no certifica compilación JIT de la operación de red |
| C | Cliente HTTP nativo NO SOPORTADO; CLI rechaza con E094 |
| Cranelift (`rust`) | Cliente HTTP nativo NO SOPORTADO; CLI rechaza con E094 |
| LLVM | Cliente HTTP nativo NO SOPORTADO; CLI rechaza con E094 |

E094 se emite antes de crear directorios de salida, temporales o invocar una toolchain. No se propone C como alternativa con supuesto «soporte completo». La comprobación inspecciona las llamadas HTTP presentes en el IR optimizado, incluidas las de funciones importadas que permanezcan en él. Por tanto, importar `red` puede bastar para rechazar un build nativo aunque la entrada no invoque HTTP. No es análisis de alcanzabilidad completo. Una función propia con el mismo nombre no se confunde con el intrínseco.

El diagnóstico no retira los tres backends ni archiva HTTP. Expone una carencia real hasta implementar un servicio HTTP nativo con el mismo contrato y biblioteca TLS mantenida. Este control es del CLI; las APIs Rust de generación AOT siguen siendo interfaces de implementación confiables, no un validador de capacidad independiente.

## Pruebas incorporadas

`crates/lumen-vm/src/native_http.rs`: servidores TCP locales y plazos cortos para cuerpos vacíos, Unicode, límite exacto/más uno, POST, truncamiento, UTF-8 inválido, estados, redirección con Location, chunked, rechazo de conexión y timeouts antes de cabeceras y durante lectura.

`crates/lumen-cli/tests/http_contract.rs`: reproducción de la API importada/intrínsecos en VM y modo JIT con servidores locales; rechazo de GET/POST por los tres backends nativos sin archivos de salida. Los sockets de servidor tienen límites de espera y se cierran al terminar; no se usan sitios externos. El antiguo test HTTP que descartaba el resultado y dependía de httpbin se sustituye por una aserción determinista sin red externa.

## Cierre todavía exigido

- Respuesta con estado y cabeceras accesibles, no solo cuerpo.
- Timeout y límite configurables explícitamente desde una API coherente, sin mezclar unidades ni parámetros mágicos.
- Servicio nativo equivalente y pruebas positivas en C/Cranelift/LLVM.
- Pruebas HTTPS con autoridad local y certificados válidos/inválidos; no se han ejecutado por conservar TLS en la dependencia.
- Política de proxies, credenciales, destinos, redirecciones opt-in y cancelación.
- Conexiones/listeners TCP opacos, cierre y EOF; el cliente HTTP no corrige los stubs históricos de TCP ni el servidor HTTP.
- Windows/macOS reales, recursos concurrentes y cancelación. No hay pruebas de carga ni de una hora.

La suite externa de 37 secciones/84 aserciones sigue sin ejecutarse.
