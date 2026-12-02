# Confianza HTTPS y gestión de revisiones

Continuación de HTTP nativo. Identificador de desarrollo: `3.100.0-dev.0002-confianza-https`; VERSION permanece en 3.100.0. Un snapshot de fuentes no es una release binaria certificada.

## Gestión en Drive

Se creó la carpeta `lumen` y su índice `VERSIONES.md`, sin alterar permisos ni mover o sobrescribir entregas antiguas. La revisión 0001 contiene ZIP de fuentes, manifiesto por archivo, resultados y pendientes. El checksum MD5 que devuelve Drive coincide con el archivo local; el manifiesto conserva SHA-256 como identificador del ZIP y de cada fuente.

El registro está en `gestion-versiones-drive.md` y `drive-revisiones.json`. Se conservará cada revisión cerrada con nombre propio y se actualizará el índice. Esto es trazabilidad de snapshots, no sustituto de Git/CI.

## Código implementado

- `LUMEN_HTTP_CA_FILE` permite configurar confianza explícita en VM/modo JIT y en el runtime C compartido por C/Cranelift/LLVM.
- PEM acotado a 1 MiB; lectura única por petición. El runtime nativo entrega un blob a libcurl, evitando volver a abrir una ruta que podría cambiar durante la petición.
- Archivo CA ausente/inválido/excesivo: `HTTP_CONFIGURACION`, sin fallback silencioso a las raíces predeterminadas.
- CA distinta o nombre incorrecto: rechazo TLS. Se conservan verificación de cadena y nombre y se configura mínimo TLS 1.2 en libcurl.
- HTTP sin TLS ignora esta configuración TLS.
- Se añade un test unitario de configuración inválida y un runner reproducible con CA y certificados efímeros. No se añaden dependencias criptográficas propias ni se conservan claves privadas en el repositorio/Drive.

Contrato: `contrato-confianza-https.md`.

## Verificación

Validación nueva finalizada, con evidencias en `resultados-confianza-https/`:

| Comprobación | Resultado |
|---|---|
| Workspace completo | **1244 PASS, 0 FAIL, 0 ignorados** |
| Confianza HTTPS: once casos × cinco modos | **55 PASS, 0 FAIL, 0 NO EJECUTADO** |
| Certificado autofirmado no confiable, runner anterior | **5 PASS** (rechazos correctos) |
| Regresión base en cinco modos | **50 PASS, 0 FAIL, 0 NO EJECUTADO** |
| Clippy estándar / CLI-VM legacy con `-D warnings` | **PASS** |
| Legacy seleccionado | **17 PASS**, no todo legacy |
| Formato / verificador de separación | **PASS** |
| Tests de empaquetado | **4 PASS** |

Los 55 casos incluyen diez éxitos HTTPS GET/POST, cinco éxitos HTTP y cuarenta rechazos esperados. Se ejecutaron con `LUMEN_REQUIRE_HTTP_NATIVE=1`; no se omitieron modos por dependencias. Los tres tests CLI HTTP anteriores, que cubren 75 comprobaciones HTTP y otros casos de dependencia/nombres propios, siguen incluidos en el workspace; no se suman otra vez al total Rust.

CLI de ambas matrices: estándar/debug/Linux x86_64, SHA-256 `04f68f054f148a80d76d6bf3e7be0c5bf60efb7e81fc99055fb57f93a5b1c300`. Se conservan los avisos Cargo sobre dependencias de manifiesto no utilizadas. La configuración CI se amplió, pero no se afirma haber ejecutado GitHub Actions.

No se reutilizan los resultados de la revisión 0001 como evidencia de los cambios nuevos.

## Límites

No se certifican Windows/macOS, todos los backends TLS de libcurl, revocación/OCSP, mTLS, todas las cadenas PEM posibles ni todos los sitios públicos. Modo JIT ejecutado sin instrumentar cobertura efectiva frente al fallback.

Pendientes: API pública de timeout/límite/estado/cabeceras, TCP con recursos opacos, cancelación y plataformas reales. La suite externa de 37 secciones/84 aserciones sigue NO EJECUTADA. Sin nuevo binario release; las entregas anteriores no se sustituyen por este trabajo.
