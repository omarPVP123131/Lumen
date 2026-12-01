# 3.102.1 — coherencia de memoria existente (0014)

**Validación local Linux completada; correcciones, no release estable ni modelo final de propiedad terminado.** Alcance y contrato escritos antes de las correcciones. Se conservan 0001–0013 inmutables. Sellado y Drive se registran después en los índices vivos, sin autorreferencias al ZIP futuro.

## Qué se corrigió

- **VM/JIT:** una celda compartida por lugar al crear un préstamo mutable; argumentos repetidos/delegados y lecturas globales ven inmediatamente sus escrituras. El retorno o un error posterior no pierde mutaciones confirmadas. El write-back compatible no desconecta una celda todavía compartida.
- **Capturas VM:** los parámetros se enumeran también en frames posicionales, cuyo mapa de nombres está vacío; el entorno guarda el valor resuelto y no la referencia prestada al frame.
- **C/Cranelift/LLVM:** snapshots de capturas resuelven la referencia antes de copiar el valor. Evitan que una closure escapada modifique la variable original prestada o conserve su dirección de stack.
- **Cranelift/LLVM:** una global usada como objetivo de préstamo conserva la celda de datos compartida, sin un slot de stack privado que la oculte. Parámetros y declaraciones locales conservan su sombreado léxico.
- **Sema:** mutar un campo/índice de `dueno`/`owner` atraviesa el wrapper de tipos igual que su lectura. Es compatibilidad por valor: el llamador sigue intacto.
- **Documentación:** se corrigen promesas históricas falsas de exclusión XOR, vista inmutable sin copia, propiedad lineal e invalidación del origen. Terminología explicativa neutral: propiedad, préstamo, captura, función con entorno y transferencia entre contextos; no renombrado mecánico ni sintaxis nueva.

## Contrato que sí se acredita

Compuestos ordinarios se copian con independencia observable. Un préstamo mutable de variable simple en llamada nombrada comparte el lugar mientras dura la llamada. Las escrituras confirmadas sobreviven a errores. La captura toma un snapshot resuelto inicial; copias de una misma closure comparten el entorno de esa instancia y dos instancias son independientes. TCP conserva identidad/cierre compartidos en copias anidadas y transferencias de hilos/canales. Gestión automática, sin punteros, FD ni `free` públicos.

**No se implementa ni se finge terminado:** transferencia explícita con invalidación, comprobador estático de vida/exclusividad, inmutabilidad transitiva, préstamos de proyecciones o llamadas indirectas, closures compartidas entre hilos ni vida estructurada/async completo. `prestado` sin `mut` y `dueno`/`owner` conservan su paso por valor compatible y permiten reutilizar el origen. Esas capacidades finales siguen en el objetivo de producto; clases/interfaces/GUI permanecen diferidas. Ver contrato-memoria-0014.md, incluida tabla bilingüe de operaciones y uso posterior del origen.

## Oráculos independientes y presión acotada

CLI estándar debug congelado SHA-256 **`c56a43d0e8cb890557653e6ec88940050304675849d4c21d9aa767e70cf982e9`**, versión 3.102.1. El mismo binario se usa en las pruebas nuevas, C instrumentado, regresión completa y paquete QA. No se usa consenso VM/AOT como expectativa de la batería nueva. Los primeros 18 oráculos se fijaron antes de modificar la implementación. Se añadieron después tres comprobaciones dirigidas (global desde función, sombreado y recursos), con expectativa explícita antes de ejecutarlas y sin ajustarla a la salida de un motor.

- **21 casos × cinco motores = 105 PASS**, 0 FAIL. Alias escalares/compuestos/repetidos/delegados, globales por rutas alternativas y desde función, sombreado repetido, copias por valor desde préstamo, hojas repetidas, excepciones y propagación de resultado, closures copiadas/escapadas desde préstamos, mapas, patrones/wrappers, mutación local `owner`, hilos/canales y recursos TCP anidados.
- **21 PASS C ASan/UBSan**, detector de leaks apagado y fake stack activo. Mismas expectativas; no eliminación de casos ni relajación de errores stderr. Presión normal/instrumentada: 4096 temporales por llamada, closures y compuestos vivos, ocho workers en el caso de transferencia; GC nativo de 64 KiB y trazas estrictas observadas.
- Caso TCP autocontenido en loopback: escucha/conexión/accept, identidad a través de estructura/lista, hilo/join y canal, bytes 0/128/255 leídos a uno para no confundir un receive parcial con fallo, cierre de escucha sin perder la conexión y cierre de una copia visible desde las demás.
- Dos regresiones Rust permanentes (VM/JIT y paridad nativa) fijan conjuntamente alias global/delegado, captura escapada, error tras escritura y wrappers. CI configurado con batería normal e instrumentada; **no ejecutado remotamente**.

## Intentos y fallos conservados

Referencia recompilada sin correcciones SHA-256 `d92115c209309e25398ee26d4047e3a8a4011d351637797e57be5ae000783e5b` (no es el binario histórico congelado de 0013). Primeros 17 casos/cinco modos: 50 PASS / 35 FAIL; 17 fallos eran entorno LLVM sin alias clang. El primer reintento tampoco heredó el PATH corregido: 18 FAIL de entorno, conservados. Con el entorno realmente corregido: 14 PASS / 4 FAIL LLVM, incluidos fallos semánticos auténticos. No se transforman los fallos semánticos en «esperados».

La auditoría detectó VM/JIT devolviendo 1/10/8 en lugar de 10/17/17 por snapshots de préstamos repetidos; errores perdían la primera escritura; globals y delegaciones quedaban obsoletos; VM no capturaba parámetros posicionales y C/nativos compartían el préstamo en lugar del snapshot. Cranelift/LLVM podían leer cero desde una celda global privada. `owner` local fallaba E060 en campos/índices.

Primera corrección: 86 PASS / 4 FAIL (faltaban el camino de snapshots del runtime `_lw_*` y la celda global LLVM). Se conservaron y repararon, sin cambiar sus oráculos. Una regresión Rust combinada usó por error sintaxis inexistente de lanzar: se conserva el fallo de parseo del fixture; se sustituyó por el mismo error de índice ya probado, sin alterar implementación ni expectativa de escrituras. Los builds/logs/oráculos anteriores permanecen como diagnósticos, no se suman a los resultados finales. En la regresión completa, el primer workspace aprobó sus pruebas ejecutables pero Cargo abortó al intentar iniciar doctests: faltaba el proxy `rustdoc` en PATH. Se conserva workspace-sin-rustdoc.log y pasos-intento-inicial.json; se restauró el entorno y se repitió **todo** el workspace, no sólo los doctests, sin cambiar fuentes ni CLI. Las otras 27 etapas ya aprobadas no se repitieron por este fallo del entorno. pasos.json distingue el intento fallido y la ejecución válida de cada etapa.

## Regresión completa anterior

**28 etapas exit 0, sin timeout**, mismo CLI. Workspace **1315 PASS, 0 FAIL, 0 ignorados, 53 grupos**. Formato, Clippy workspace/all-targets `-D warnings` y separación exit 0; advertencias Cargo de manifiestos/dependencias conservadas.

| Batería repetida | Resultado |
|---|---:|
| HTTP servidor / C instrumentado | 443 / 89 PASS |
| TCP servidor / C instrumentado | 663 / 133 PASS |
| TCP cliente / transición / presión | 325 / 80 / 5 PASS |
| TCP cliente C / presión C instrumentados | 65 / 1 PASS |
| Base / confianza HTTPS | 55 / 55 PASS |
| TLS local negativo | Cinco motores exit 0 |
| HTTP cliente respuesta / opciones / cabeceras | 165 / 130 / 145 PASS |
| Herramientas / paquetes | 27 / 17 PASS |
| Fuzz-cargas / Torture | 233 / 300 PASS |
| Sanitizadores C anteriores | 63 PASS |
| Core TCP cliente/listener + HTTP | 2 + 1 unittest PASS normal/instrumentado |
| Python / empaquetado | 8 / 5 PASS |

Core de recursos comprueba también retención detached/adopt entre heaps y cierre automático sin close explícito al liberar el último enlace, más bloqueo real y CLOEXEC. No se atribuye todo a nuevos tests de lenguaje ni se deduce un instante universal de recolección. Las 45 cargas de fuzz se solapan con Torture: no sumarlas como cobertura independiente. El catálogo anterior no se amplía por estas correcciones: sigue 584 = 176 PASS / 0 FAIL / 39 NO SOPORTADO / 42 NO APLICA / 327 NO EJECUTADO, sin certificación exhaustiva 0–36.

## Versiones, paquete y evidencia

VERSION/workspace/16 paquetes locales/Cargo.lock/CLI: **3.102.1** (correcciones compatibles, no capacidad nueva). Dependencias externas fijadas idénticas a 0013; 113 archivos legacy, módulos y runtimes TCP/HTTP anteriores intactos. Se contrastan localmente SHA-256 de los 13 snapshots previos. El empaquetador incluye alcance/contrato de memoria y sigue rechazando una versión distinta de VERSION. Paquete QA debug externo extraído: **373 archivos por hash**, hello VM/JIT y check del ejemplo HTTP; no publicación de binario release.

Evidencia en resultados-memoria-0014: JSON con expectativas, stdout/stderr y comandos, fuentes, logs, diferencias, auditoría e intentos previos. No binarios compilados dentro del repo. Textos mayores de 128 KiB se guardan como gzip **reversible sin cambiar bytes**; evidencias-sha256.json conserva rutas y hashes originales/almacenados. Los comandos apuntan al caché original, no a su ubicación posterior; para inspeccionar sin modificar evidencia: `gzip -cd archivo.json.gz`.

Linux local/loopback; swap 2 GiB para compilar. No leaks/ThreadSanitizer, OOM/1 GB/una hora, garantía global de RAM, ausencia universal de fugas/ciclos, CI remoto ni Windows/macOS. Siguen pendientes el modelo final de transferencia y préstamos, NUL dinámico general, clases/interfaces/GUI y los límites anteriores de protocolos/paquetes/cancelación absoluta.
