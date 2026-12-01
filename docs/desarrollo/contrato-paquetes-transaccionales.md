# Paquetes: productor interno, instalación y lock — incremento 0006

VERSION continúa en **3.100.0**. Este contrato sustituye los pendientes correspondientes del informe de auditoría 0005. Es un cierre acotado de operaciones de paquetes, no un registro público de paquetes ni un resolvedor transitivo.

## Pack y unpack

`lumen pack proyecto [-o salida.lmp]` valida el manifest y produce **gzip + ustar dentro del proceso**, mediante Rust; no invoca `tar` ni otro shell. Los nombres de archivo de salida derivados de nombre/versión no pueden introducir separadores de ruta. Una salida existente se rechaza; no se sobrescribe. La salida debe estar **fuera del árbol de origen**, incluso con `-o`.

Para un árbol de archivos sin cambios se generan bytes deterministas: recorrido ordenado, mtime/uid/gid normalizados, permisos regulares 0644/directorios 0755 y gzip sin fecha variable. No se conservan propietarios, ACL, bit ejecutable, xattrs ni enlaces. Los enlaces simbólicos y archivos especiales encontrados en el payload se rechazan; los hardlinks del filesystem, si existen, se leen como archivos regulares independientes, nunca se codifican como enlaces tar.

Límites: 4096 entradas incluidas, 64 MiB de payload, 72 MiB del flujo tar y 64 MiB del archivo comprimido. Se examinan como máximo 100000 entradas y 128 niveles. El filesystem puede imponer límites menores. El productor utiliza ustar sin extensiones PAX/GNU: rutas no representables se rechazan, sin crear un paquete parcial. No se ofrece compatibilidad universal entre todos los nombres admitidos por Linux y Windows.

Se excluyen directorios conocidos de artefactos/dependencias (`target`, `.git`, `.cache`, `node_modules`, `__pycache__`, `build`, `dist`, `coverage`, `.venv`), temporales/locks `.lumen-*`, paquetes comprimidos y extensiones conocidas de compilados. También se excluyen imágenes reconocibles de ejecutable ELF, PE/MZ, Mach-O y WASM, aunque no tengan extensión. No se afirma que esto identifique todo binario posible ni todo secreto: el responsable del proyecto debe revisar qué distribuye. `.pem`, `.key` y `.crt` se excluyen para evitar incorporar certificados/claves conocidos por accidente.

`unpack` conserva el extractor interno acotado de 0005 y solo admite archivos/directorios regulares. El round-trip de un proyecto pequeño comprueba bytes, no solo existencia del destino. `install` ahora reconoce `.lmp`, `.tgz` y `.tar.gz`.

## Preparación y commit de instalaciones

Local, archivo comprimido, módulo del catálogo y Git convergen en un **payload preparado temporal**, fuera de los destinos definitivos. La copia usa la misma selección de payload que pack. No se ejecuta código del paquete.

1. Preparar y validar contenido; calcular checksum.
2. Tomar locks de filesystem en caché y proyecto en orden consistente. Otro instalador cooperante recibe error, no espera indefinidamente. Un crash del proceso libera el lock del sistema; el pequeño archivo `.lumen-install.lock` permanece.
3. Preparar copias privadas en el mismo filesystem que cada destino y serializar los nuevos metadatos antes de publicar nada.
4. Publicar caché, paquete del proyecto, manifest y lock; mantener backups de metadatos anteriores durante el commit.
5. Ante un error normal, revertir los pasos ya publicados y restaurar los metadatos originales. Si la restauración falla, emitir una indicación de recuperación y conservar el backup, no borrarlo silenciosamente.

Las instalaciones existentes **no se mezclan ni se sustituyen**. Un destino ocupado es error y no modifica los metadatos. Pueden quedar directorios padres vacíos y archivos de lock después de un intento rechazado, pero no un paquete anunciado como instalado ni metadatos nuevos confirmados.

**Límite deliberado:** es rollback ante errores ordinarios, no una transacción resistente a cortes de energía, SIGKILL durante commit, filesystem averiado ni cambios hostiles concurrentes de rutas/ancestros. No hay journal de recuperación tras crash ni aislamiento de lectores que ignoren los locks. No se promete atomicidad global de varios filesystems. Los tests inyectan fallos antes de cada paso y un fallo de I/O después de mover un backup; no simulan pérdida de energía. Las APIs Rust históricas individuales de edición de manifest/lock no son la transacción de instalación; el CLI usa el nuevo coordinador.

## Git

Se admite Git explícito por HTTPS, SSH/SCP (`git@...`) y `git+file://...` para repositorios locales, más el atajo `usuario/repositorio`. Los protocolos `ext::` y otros no admitidos se rechazan. No se invoca shell. El clon es shallow (`--depth 1`, `--no-local`), sin submódulos recursivos y con configuración global/sistema desactivada para esa operación. No hay instalación de hooks del paquete.

- Clone en un temporal: un fallo no publica el árbol en proyecto/caché.
- Plazo de **120 s** para clone y **10 s** para consultar el commit.
- Sin prompts interactivos. En Unix se termina el grupo del proceso al vencer el plazo y se espera al hijo; en Windows la implementación actual termina/espera al proceso hijo, sin prometer terminar todos sus descendientes. Windows/macOS no se validaron aquí.
- El payload instalado **no contiene `.git`**. El lock registra el commit resuelto y el hash del payload.
- Los tests realizan un clone real de un repositorio local efímero; las pruebas de timeout usan un proceso controlado, no una conexión externa colgada. No se probaron servidores remotos ni credenciales SSH/HTTPS reales.
- El plazo no es una cuota estricta de espacio de objetos Git mientras descarga ni cancelación en tiempo real. El tamaño del payload se valida después del clone; no se permiten repositorios arbitrariamente grandes como payload instalado.

## SemVer

La comparación ya no corta la versión por `-` ni ignora componentes extras. Usa el parser `semver` y versiones completas `major.minor.patch` válidas; se admite un único prefijo `v` en la versión candidata.

- Una versión completa sin operador en el requisito mantiene compatibilidad de **coincidencia exacta**: `1.2.3` no acepta `1.2.4`.
- `=`, `^`, `~`, comparadores, comodines, requisitos parciales e intersecciones con coma siguen las reglas de la biblioteca semver. Ejemplo: `>=1.2.0, <2.0.0`.
- Prereleases no entran por `*` o un rango estable de manera implícita; deben estar admitidas explícitamente. Se comprueba la distinción `0.x` de caret.
- El metadata `+build` no cambia la precedencia SemVer. Versiones inválidas (`01.2.3`, componentes extra, candidato incompleto) se rechazan.
- Uniones `||`, rangos de guion de npm y expresiones no admitidas no se aproximan silenciosamente: no coinciden.

## Qué garantiza —y qué NO— `lumen.lock`

El formato 2 registra nombre, versión, fuente y `sha256-tree-v1:<hex>`. Para Git, la fuente incluye `#<commit>`. El hash SHA-256 cubre una representación determinista de nombres relativos, tipo directorio/archivo, longitudes y bytes del **payload instalado**, con separadores de dominio y longitudes explícitas. No incluye `.git`, artefactos excluidos, permisos ni metadatos del filesystem.

Esto da una huella criptográfica de contenido y procedencia registrada, **no autenticidad**: quien pueda cambiar paquete y lock puede cambiar ambos. No hay firmas, identidad de autor validada, lock firmado, registry de confianza ni verificación automática `--locked` en cada ejecución. Los registros FNV históricos no se vuelven criptográficos por cambiar el número de formato; se conservan como historial si no se reinstala esa dependencia.

No hay solver transitivo completo: instalar un elemento del catálogo no acredita haber resuelto todas sus dependencias. El registro de un commit tampoco constituye por sí solo una implementación de reinstalación reproducible desde lock. No se anuncia ninguna de esas capacidades.

## Reproducción

```sh
cargo test -p lumen-pkg
python3 tests/herramientas/verificar_paquetes.py --lumen /ruta/lumen --out /tmp/paquetes
python3 tests/herramientas/verificar_auditoria.py --lumen /ruta/lumen --out /tmp/herramientas
```

Para afirmar que este incremento no rompe el lenguaje se ejecutan además workspace, matrices VM/JIT/C/Cranelift/LLVM y regresión HTTP/TLS. El cierre y los resultados exactos figuran en el informe 0006, no se infieren de este contrato.
