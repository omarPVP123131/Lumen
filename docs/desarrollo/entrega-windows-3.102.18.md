# Entrega Windows x64 — 3.102.18 / QA1

**Entrega de desarrollo, no release estable ni certificación de Windows.** Se mantiene VERSION **3.102.18**: en esta continuación se trabaja en construcción, empaquetado y comprobación Windows; no se atribuyen nuevas reglas al lenguaje.

Carpeta de entrega y fuentes correspondientes: <https://drive.google.com/drive/folders/1I8QpeXxVH9Z4w671qSgzUIUnfiiDFhc5>. El índice de esa carpeta identifica qué archivos se subieron y verificaron; crear la carpeta no prueba por sí solo la subida.

## Qué se entrega

- `lumen.exe`: CLI para Windows **x86_64**, no ARM64 ni x86 de 32 bits.
- ZIP portable con ese mismo ejecutable, stdlib, ejemplos, licencia, documentación seleccionada, instrucciones y manifiesto SHA-256 por archivo.
- Fuentes correspondientes e inventario/evidencia separados en Drive. La GPL-3.0 y los avisos de dependencias siguen siendo aplicables; el ZIP binario no sustituye el código fuente.
- No contiene instalador, entorno gráfico de desarrollo, compiladores GCC/Clang, paquetes externos ni módulos legacy activados.
- No está firmado con Authenticode. Un checksum permite comparar bytes, no autentica por sí mismo al autor ni sustituye una firma. No se recomienda desactivar antivirus/SmartScreen.

## Uso en Windows

Extraer **todo** el ZIP a una carpeta propia y abrir PowerShell en ella. `lumen.exe` es una aplicación de consola: hacer doble clic no proporciona un IDE y la ventana puede cerrarse al terminar.

```powershell
.\lumen.exe --version
.\lumen.exe --build-info
.\lumen.exe run --no-jit .\examples\hello.nv
.\lumen.exe run --jit -L .\stdlib .\examples\hello.nv
.\lumen.exe repl
```

Para el programa propio:

```powershell
.\lumen.exe check .\programa.nv
.\lumen.exe run --no-jit -L .\stdlib .\programa.nv
.\lumen.exe build .\programa.nv -o .\programa.nvc
.\lumen.exe run --no-jit .\programa.nvc
```

Conservar `.\stdlib` o proporcionar su ruta con `-L`. PowerShell requiere el prefijo `.\` para ejecutar desde el directorio actual. No instalar Rust para usar VM/bytecode; **compilar LÚMEN a ejecutables AOT sí necesita herramientas C/enlazador/Clang según backend**, no incluidas. HTTP nativo conserva requisitos adicionales de libcurl/pkg-config; no se promete su configuración automática en Windows.

Para comparar una descarga con su SHA-256 publicado:

```powershell
Get-FileHash .\lumen.exe -Algorithm SHA256
Get-FileHash .\Lumen-3.102.18-windows-x64-QA1.zip -Algorithm SHA256
```

Consultar los hashes exactos en el índice y archivos `.sha256` de la entrega. No se escribe aquí el hash del ZIP para evitar autorreferencia dentro del propio ZIP.

## Construcción reproducible como procedimiento, no promesa de bytes idénticos

Host de construcción: Linux x86_64. Target Rust: `x86_64-pc-windows-gnu`. Rust 1.100.0 y MinGW-w64 GCC 14-posix. Comando efectivo:

```sh
export CARGO_TARGET_DIR=/ruta/externa/windows-target
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
export CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc
export CARGO_PROFILE_RELEASE_LTO=false
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
cargo build --locked --release --target x86_64-pc-windows-gnu -p lumen-cli --bin lumen -j1
```

Es una compilación **release optimizada**, con `debug=false`, pero **sin LTO y con 16 unidades de codegen** para limitar memoria. El perfil habitual del repositorio tiene fat LTO y una unidad: no presentar este binario como una medición de ese perfil. Un primer intento con el perfil habitual y `-j2` se interrumpió deliberadamente al acercarse al límite de memoria del entorno; su log se conserva, sin atribuirle un fallo del compilador o un test rojo.

No se usó `target-cpu=native` ni se cambió el perfil permanente del repositorio. No se ofrece build bit-a-bit reproducible del PE ni cifra comparativa de rendimiento. El empaquetado ZIP sí normaliza orden/fechas y tiene prueba determinista para payload fijo.

## Continuación implementada en herramientas

- `scripts/empaquetar_windows.py`: examina cabeceras PE32+ AMD64 de consola y **ejecuta** `--build-info`, directamente o mediante runner explícito. Rechaza ELF, PE truncado, DLL, arquitectura equivocada, versión ajena, `legacy`, debug, salida existente y salida dentro del código fuente. Comprueba que el ejecutable no cambie durante la sonda.
- No acepta una bandera que simplemente declare que un archivo es un release válido. La inspección PE es estructural y mínima, no un analizador de malware ni verificador completo de todas las secciones/imports.
- `tests/empaquetado/test_windows.py`: seis tests nuevos para formato, identidad, determinismo/hashes, runner, protección de salidas y modificación durante la validación. Usa PE **sintéticos sólo como fixtures de test**, no para la entrega.
- `tests/herramientas/verificar_windows.py`: smoke test reproducible del ejecutable real, con oráculos explícitos para VM/modo JIT, Unicode, closures, copias, recursión, bucle caliente, import, resultados, bytecode y rechazos. Admite ejecución directa en Windows o `--runner` para Wine desde Linux. Las salidas deben estar fuera del repositorio y en un directorio nuevo. El runner fija UTF-8 en fuentes, resultados y pipes para no depender de la página de códigos de Windows.

Empaquetado en Windows, después de construir el release:

```powershell
python .\scripts\empaquetar_windows.py --lumen C:\compilados\lumen.exe --out C:\entregas\Lumen-windows-x64.zip
python .\tests\herramientas\verificar_windows.py --lumen C:\compilados\lumen.exe --out C:\pruebas\lumen-windows
```

## Validación de esta entrega

| Verificación nueva | Resultado |
|---|---|
| Cross-build release GNU x64 | **PASS**, Rust 1.100.0, GCC 14-posix; 5 min 53 s observados. Dos warnings `dead_code` VM específicos de plataforma, no build limpio de warnings |
| Identidad ejecutada | `version=3.102.18`, `legacy=false`, `debug=false`, `os=windows`, `arch=x86_64` |
| Formato | PE32+ AMD64 de consola, 9 secciones observadas; no ELF renombrado |
| Smoke test bajo Wine 10.0 | **26 PASS, 0 FAIL**, no Windows real |
| Unittest empaquetado | **11 PASS**: cinco anteriores y seis nuevos |
| Separación estándar/legacy | **PASS** |
| Nuevo código Rust/stdlib del lenguaje | Ningún cambio; no se vuelven a atribuir los 1.372 tests Linux de la auditoría como tests Windows |

Tamaño del ejecutable: **21.926.826 bytes**. SHA-256: `ecc7cb95e8d107a1b472d385e661051ec5d8de3c14f611a4d97fed9816019a1b`.

Las 26 comprobaciones son dos de identidad/versión, nueve programas × VM/modo JIT (18), rechazo sintáctico, construcción/ejecución/desensamblado de bytecode, rechazo de chunk truncado y rechazo de comptime. El caso HTTP comprueba **su rechazo explícito en Windows**, no soporte de servidor. Los casos incluyen rutas con espacios y ñ, salida Unicode y oráculos de stdout/exit; no se ha instrumentado que cada función haya entrado en JIT.

`objdump -p` muestra imports de DLL del sistema/API sets y MSVCRT; no se observan imports estáticos de libgcc/libstdc++/libwinpthread que haya que copiar junto al exe. Eso no prueba que las cargas dinámicas opcionales de SQL/GUI estén satisfechas ni la compatibilidad de toda versión de Windows. La versión de subsistema que imprime `file` no certifica Windows XP/7.

### Intentos fallidos y entorno corregido

Wine abortó primero al inicializarse con el entorno completo del sandbox (`free(): invalid pointer`); con un entorno mínimo pudo arrancar. No se ha aislado la variable que causaba ese problema y no se atribuye al programa LÚMEN.

La primera pasada completa del smoke dio **8 PASS / 18 FAIL**: esos 18 procesos devolvían stdout y exit esperados, pero Wine emitía `XDG_RUNTIME_DIR` inválido en stderr. Se conservan los resultados fallidos. Se creó un directorio XDG privado de modo 0700 y se repitió **sin modificar el binario, los oráculos ni relajar stderr**; resultado final 26/0.

La ejecución final Linux/Wine usó un entorno reducido con HOME/USER/PATH/LANG, WINEPREFIX/WINEARCH/WINEDEBUG y XDG_RUNTIME_DIR válidos. Los comandos y resultados completos se incluyen en la evidencia. Para reproducir en Windows real, usar el runner mantenido sin `--runner`; esta reproducción sigue pendiente.

No se ejecutó una suite completa `cargo test` Windows, ni AOT C/Cranelift/LLVM desde este exe, ni GUI/SQL, servidores/TLS nativos, instalador, firma de código, antivirus o SmartScreen. Los resultados anteriores Linux conservan su versión y alcance en la auditoría previa.


## Límites específicos de plataforma

- Se apunta a equipos Windows 10/11 x64 para pruebas del usuario. No se ha establecido una matriz real de versiones mínimas, Windows ARM, Windows Server o máquinas físicas.
- Wine en Linux **no equivale a ejecutar Windows real**. Tampoco demuestra todas las capacidades de VM/JIT, terminal, rutas, permisos, TLS o GUI.
- `http_minimo.nv` tiene implementación VM del servidor restringida a **Linux**. En Windows las operaciones correspondientes devuelven `HTTP_SERV_NO_SOPORTADO`. No se presenta como un servidor HTTP funcional para Windows.
- Los prototipos `servidor.nv`/QUIC/WebSocket siguen siendo simulados, no adquieren soporte por empaquetarlos en Windows.
- No se incluyen DLL externas de SQLite ni toolkit gráfico; GUI/SQL y otras integraciones pueden requerir componentes adicionales y no están certificadas aquí.
- Los problemas de tipos/retornos, entrada/exit, seguridad y transferencia descritos en el [README](../../README.md) y la [auditoría](auditoria-integral-3.102.18.md) siguen abiertos.
- El binario no es una sandbox. No ejecutar programas `.nv`/`.nvc` no confiables con permisos del usuario.

## Siguiente trabajo

Primero reproducir el smoke test **en Windows real**, documentar OS/toolchain y contrastar rutas/Unicode/terminal/red. Después extender matrices Windows con errores y recursos; no trasladar automáticamente las aprobaciones Linux. Se mantiene abierta la fase 1b de gramática y C0/tipado; esta entrega no los cierra ni reescribe los resultados de la auditoría anterior.
