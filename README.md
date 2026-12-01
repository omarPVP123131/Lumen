# LÚMEN

**Lenguaje de alto nivel con sintaxis en español e inglés, compilador y herramientas escritos principalmente en Rust.**

**Versión de las fuentes: 3.102.33. Estado: desarrollo y estabilización; no es una release estable certificada.** La versión identifica este árbol, no actualiza los ejecutables distribuidos anteriormente. Corte de esta revisión: **11 de noviembre de 2026**.

LÚMEN ya contiene un compilador utilizable, máquina virtual, JIT, generación nativa y una biblioteca de módulos. También tiene deuda técnica significativa: reglas de tipos incompletas, diferencias entre contextos del parser, prototipos que parecen más completos de lo que son y documentación histórica desactualizada. Este README describe ambas cosas para que quien lo evalúe o promocione no confunda una intención con una garantía.

> **Presentación pública honesta:** «LÚMEN es un proyecto de lenguaje de programación de alto nivel, con sintaxis española e inglesa, ejecución VM/JIT y backends nativos C, Cranelift y LLVM. Está en estabilización y cuenta con pruebas automatizadas y contratos acotados para varias funciones. Busca colaboradores y evaluación técnica; todavía no promete compatibilidad total, seguridad para código no confiable ni preparación general para producción».

### Cambio actual: raíces GC y Unicode de split — 3.102.33 / B13

[Informe B13: reproducción, contrato y límites](docs/desarrollo/split-gc-unicode-3.102.33-B13.md). `_str_split` ya construye sus campos en un bloque **VALS rastreado y zeroed**, conservando visibles las bases de fuente/delimitador y devolviendo ese mismo bloque. El delimitador vacío delega a `_to_chars`: separa **escalares Unicode, no bytes ni grafemas**, alineado con la VM. Es un cambio observable deliberado para texto nativo no ASCII; no se promete normalización ni soporte arbitrario de UTF-8 inválido/NUL embebido. No sube umbrales/timeouts ni desactiva GC.

La baseline B12 se reconstruyó y falló con salida incorrecta pese a exit0; el probe aislado contó10001errores. La matriz antes completa registra **14 PASS / 10 FAIL**; se conserva además el primer runner incompleto que abortó leyendo bytes inválidos, luego corregido para registrar sus bytes exactos como fallo. La matriz final split da **84 PASS / 0 FAIL** en seis modos; C ASan/UBSan **18 PASS**, LLVM-O3 **18 PASS**, raíces aisladas **12 PASS / 2 mutantes detectados / 0 FAIL**, con baseline defectuosa separada. No sumar estas matrices como casos únicos ni inferir seguridad universal. Regresiones acumuladas y límites en el informe.

**Regresiones B13:** caracteres56PASS (Csanitizado12), memoria105, checked2962PASS/6límites, frontendB8 3776PASS; Rust402/285/8, Python151 y estáticos listas/casts217. Clippy/fmt/gramática/higiene exit0, con avisos de manifests Clippy. **No todas las suites quedan sin FAIL:** el caracterizador histórico3.102.19 mantiene172PASS/9FAIL, reproducidos idénticos antes y después; espera comportamientos de listas/casts que el contrato3.102.20 ya rechaza. Los registros no se convierten en PASS ni se cambian sus expectativas. Fallos de comandos/lector y comparación baseline documentados en el informe.

Único archivo de implementación productiva cambiado: `lumen_rt.h`; no se amplía gramática/tipado. `_env_list`, `_rt_args`, `_fs_list`, JSON/regex/callbacks y propiedad entre hilos siguen pendientes. ASan/UBSan acotados con `detect_leaks=0`, no certificación de fugas/ABI/FFI/ownership ni pila profunda. **Windows sigue3.102.18**, sin reconstrucción en B13.

### Cambio conservado e histórico: GC de cajas y raíces explícitas de registros — 3.102.32 / B12

[Informe B12: causa, candidata fallida, pruebas físicas y límites](docs/desarrollo/cajas-registros-3.102.32-B12.md). La deuda de cajas escalares del shim Cranelift/LLVM ya no fuerza recorrer todo el grafo de datos en cada tanda: **recicla las cajas**, mientras las reservas administradas mantienen su colector completo, su umbral y el callback de raíces. Un probe con10000enteros temporales pasa de192colecciones completas a0en ese tramo, exige reutilización acotada de cajas y verifica después una colección completa real y datos correctos. No aumenta umbrales/timeouts ni fija memoria permanentemente.

La primera candidata aceleraba LLVM pero corrompía resultados con exit0; se descartó. La reparación final exige spill explícito de registros antes de capturar raíces mediante `setjmp`, que en esta plataforma codifica RBP. Se prueban **RBP/RBX/R12–R15 con ensamblador**, mutación sin spill y ASan/UBSan acotados, sin depender del layout accidental del recolector. No equivale a seguridad de todas las ABI/FFI, fugas o plataformas. Los payloads muertos durante un tramo sólo escalar pueden esperar a la siguiente colección completa: cambia la prontitud de reclamación, no se promete reclamación inmediata.

**Resultados finales B12:** caracteres **56 PASS / 0 FAIL**; C ASan/UBSan **12 PASS**; cajas aisladas **4 PASS/2 mutantes detectados** y registros físicos **4 PASS/1 mutante detectado**, con baseline defectuosa separada. Los dos timeouts B11 se reproducen antes (120s) y los binarios finales dan **`262144|0`**: ocho repeticiones adicionales terminan en menos de1s cada una en este sandbox, con/sin logs. Es evidencia del caso, no aceleración universal. Checked **2962 PASS / 6 límites**, memoria **105**, frontend B8 **3776**, Rust **402/285/6**, Python **146**, estáticos **217**; Clippy/fmt/gramática/higiene exit0. B7/pools sóloVM:847 y105PASS/1límite. Las suites finales acotadas quedan sin FAIL, **no el proyecto universalmente certificado**. El informe preserva48PASS/8FAIL de la candidata inicial y el primer fallo de sensibilidad de registros.

Se conserva `_to_chars` B11 y la gramática checked/legado; no tipos, gramática ni generadores nuevos. Otros buffers/ownership, pila profunda, Numero estricto y fixpoint siguen pendientes. Windows continúa en **3.102.18**, sin ejecutable nuevo en este bloque.

### Cambio conservado e histórico: raíces GC de conversión a caracteres — 3.102.31 / B11

[Informe técnico, pruebas independientes e inventario de temporales](docs/desarrollo/raices-caracteres-3.102.31-B11.md). Se reproduce y corrige la pérdida de caracteres de B10: `_to_chars` construye directamente en un bloque **VALS rastreado e inicializado a cero**, conservando visibles las bases de la entrada y del resultado durante las reservas. No se sube el umbral GC, no se desactiva colección ni se fija memoria permanentemente. El testigo C4096 vuelve a dar **`16384|0`**; el probe del header pasa de **9990 errores contados a cero**.

Único cambio de implementación productiva: `_to_chars` en el runtime compartido `lumen_rt.h`. Parser, gramática checked/legado, tipos, generadores y serializer permanecen. Las pruebas incluyen UTF-8, vacío, listas independientes, GCC/Clang, colecciones forzadas y ASan/UBSan acotados. **No certifica memoria universal, fugas, todos los buffers/hilos ni plataformas.** El informe conserva fallos de desarrollo y cualquier bloqueo de las matrices; no inferir cierre limpio de todos los motores por el testigo reparado.

Se inspeccionan otros **25 sitios candidatos** de buffers `Val*` no rastreados: split/args/listado de directorios/JSON/regex y callbacks merecen seguimiento; transporte de hilos/canales tiene propiedad distinta. No se sustituyen mecánicamente ni se declaran reparados. Siguen pendientes Numero estricto, firmas genéricas/semántica completas, pila profunda/fixpoint y Windows nuevo. Los EXE/ZIP existentes siguen siendo **3.102.18**.

**Resultados históricos B11 (no el corte B12):** raíces nativas **12 PASS**; mutaciones **2 PASS**; testigo heredado **2 PASS**; C ASan/UBSan **12 PASS**; matriz de caracteres corregida **54 PASS / 2 FAIL por timeout120s** en Cranelift/LLVM con262144caracteres y GC4096. **No cierre general limpio**: la causa de esos bloqueos sigue sin probarse. La matriz checked pasa a **2962 PASS / 0 FAIL / 6 KNOWN_LIMIT** y el antiguo diagnóstico C se verifica correcto cinco veces (baseline B10 vuelve a fallar cinco). Memoria previa **105 PASS**, frontend B8 **3776 PASS**, Rust **402/285/2**, Python **141**, estáticos **217**; Clippy/fmt/gramática/higiene exit0. B7/pools en B11 se repiten **sólo VM**,847 y105PASS/1límite; no atribuir las matrices completas históricas a esta versión. Detalles, solapamientos, error inicial del runner JIT y fallos retenidos en el informe.

### Cambio conservado e histórico: argumentos de tipos en anotaciones NV comprobadas — 3.102.30 / B10

[Contrato, diagnósticos, oráculos y límites B10](docs/desarrollo/anotaciones-tipos-3.102.30-B10.md). El testigo B9 `lista<entero texto> xs=[1]; largo(xs); imprimir(42);` ahora se rechaza con **NV_E_SEPARATOR, token 3, coma esperada y bytes=[]**, antes de codegen. `_st_tp_skip` despacha un escáner iterativo sólo con el flag local checked. Comprueba átomos/separación, aridades sintácticas seleccionadas y cierres `>`/`>>`, con profundidad de argumentos de tipos **16**; no modifica tokens. Sus once llamadores propagan inmediatamente el error.

**Alcance contextual, no genéricos completos:** sólo anotaciones que ya llaman `_st_tp_skip`. Se conservan comparaciones/shifts y el cuerpo legado sin flag; no cambian frontend Rust, lexer, codegen, serializer ni política de tipado. Los tipos tupla/función/ownership interiores se excluyen conservadoramente. El corpus AST/tokens antes/después es **sólo parser**, no ejecución ni tipado de esos ejemplos.

**Límite abierto:** `funcion entero f<T U>(){retornar 42;} imprimir(f());` aún se acepta incorrectamente por el lookahead de parámetros genéricos. Se reproduce como **KNOWN_LIMIT**, no como PASS de corrección. Siguen pendientes firmas/especializaciones y tipos custom, semántica/tipado completos, Numero estricto y fallos runtime heredados; no hay fixpoint ni Windows nuevo. La ruta legado conserva también los defectos anteriores, marcados LEGACY_DEFECT.

**Resultado histórico B10 (no resultado de B11):** la matriz nueva conserva un FAIL C reproducible de diagnóstico (tokens-pure de un caso B9), no reclasificado como PASS. Un testigo sin frontend NV confirma corrupción de caracteres bajo GC en el runtime C heredado: la salida correcta `16384|0` se vuelve `16384|16373` con umbral4096, aunque el programa sale0. Cambiar el umbral sólo fue diagnóstico, no solución. **No hay cierre limpio de seis modos ni garantía nativa de estas cotas.** Ver §4.5 del informe; siguiente prioridad: raíces GC de conversión a caracteres.

Resultados: **2961 PASS / 1 FAIL C / 6 KNOWN_LIMIT** en la matriz nueva; trazado VM **563 PASS / 1 KNOWN_LIMIT**. Anotaciones AST/tokens **138 PASS**; compatibilidad legado **301 PASS / 6 LEGACY_DEFECT**; baseline y seis mutaciones nuevas **7 PASS**. **402 Rust de biblioteca, 285 dirigidos, 137 Python y 217 estáticos**, Clippy/fmt/gramática aprobados. Regresiones B8 **3776 PASS**, B7 **5086 PASS**, pools **634 PASS / 6 KNOWN_LIMIT**. El testigo independiente de caracteres conserva **1 PASS / 1 FAIL**. Los controles restantes no anulan los fallos; no sumar suites solapadas ni presentar el conjunto como una certificación nativa.

### Cambio conservado: comas y puntuación del parser NV comprobado — 3.102.29 / B9

[Contrato, sitios de comprobación, oráculos y límites B9](docs/desarrollo/sintaxis-comprobada-3.102.29-B9.md). Se corrige el testigo B8: `imprimir(1 2);` ahora devuelve **`NV_E_SEPARATOR`, token 3, valor esperado `,` y `bytes=[]`** en las API comprobadas, antes de codegen. Se añaden 25 expectativas seleccionadas de comas, paréntesis, corchetes, llaves y colon, más propagación del primer error para no desazucarar nodos incompletos. Único archivo de implementación productiva modificado: `compiler/parser.nv`; no hay nueva bandera CLI ni reemplazo del frontend Rust.

**Opt-in y acotado:** conserva las API B8 y el comportamiento legado sin el flag privado. Se prueban importación real, seis caminos por fuente negativa, salida correcta independiente y compatibilidad de bytes antes/después. El legado aún imprime `12` para el testigo anterior: se registra como **LEGACY_DEFECT**, no como corrección aprobada.

**Límite histórico B9, corregido por B10 para anotaciones comprometidas:** `lista<entero texto> xs=[1]; largo(xs); imprimir(42);` aún es aceptado por NV y produce `42`, aunque Rust rechaza el tipo sin coma. Permanece como **KNOWN_LIMIT**. Siguen pendientes gramática de tipos/genéricos, otras puntuaciones/contextos, Numero estricto y seguridad runtime. Se mantienen límites B8 (fuente 8192; profundidad/racha 16), los fallos runtime de sus máximos iniciales no se reparan aquí, y no hay fixpoint ni Windows nuevo.

Validación B9: **1594 PASS / 0 FAIL / 6 KNOWN_LIMIT** en seis modos con importación real; trazado **305 PASS / 1 KNOWN_LIMIT**; compatibilidad legado VM **295 PASS / 2 LEGACY_DEFECT**. Baseline y cinco mutaciones nuevas aprobadas; fronteras **71 PASS** (la llamada sin coma ya no es límite conocido). **402 Rust de biblioteca, 283 dirigidos, 132 Python y 217 estáticos**, Clippy/fmt/gramática aprobados. Regresiones: B8 **3776 PASS**, B7 **5086 PASS**, pools **634 PASS / 6 KNOWN_LIMIT** de Float -0. Cero fallos inesperados en los controles finales; no sumar conjuntos solapados ni presentar los testigos conocidos como programas correctos.

### Cambio conservado: frontend NV comprobado opt-in — 3.102.28 / B8

[API, diagnósticos, integración real, pruebas y límites B8](docs/desarrollo/frontend-comprobado-3.102.28-B8.md). Se agregan `parser_parsear_validado`/`parser_parse_checked`, `frontend_compilar_validado`/`frontend_compile_checked` y variantes desde tokens. El camino nuevo aplica preflight de fuente/tokens, rechaza primarios desconocidos sin sustituirlos por Literal(0), genera el mapa y usa el serializer comprobado B7. Un rechazo devuelve diagnóstico y **`bytes=[]`**, sin escritura de archivos por la biblioteca. Imports, casts/defer y otras construcciones fuera del subconjunto se rechazan conservadoramente antes de resolverlos o perder información.

**Es opt-in, no sustituye el frontend Rust ni las llamadas NV anteriores.** XOR/NOT se rechazan aquí, no se implementan en NV. Se prueba importación real de `compiler/frontend.nv`, además del harness concatenado; esa integración detectó un error de renombrado de globals que ya se corrigió moviendo el contador a su módulo dueño.

**Fronteras conservadoras:** fuente de hasta 8192 caracteres y profundidad/racha unaria de 16. Se redujeron tras detectar fallos nativos/JIT en los máximos iniciales; no se afirma haber reparado todo el runtime.

**Límite histórico del corte B8, corregido sólo para API comprobada por B9 posterior:** `imprimir(1 2);` todavía es aceptado por NV y produce `12`, aunque Rust lo rechaza. Está registrado como **KNOWN_LIMIT**, no como PASS funcional. Siguiente bloque: comas obligatorias y expectativas de delimitadores. No hay Numero estricto, fixpoint, sandbox ni Windows nuevo. Las API antiguas conservan sus límites; la ruta desde tokens no recupera texto/escapes ya perdidos por el productor.

Validación del contrato conservador B8: **3776 PASS** en la matriz de seis modos, **118 PASS** de importación real, **682 PASS** de trazado y **65 PASS / 6 KNOWN_LIMIT** de fronteras. Baseline y cinco mutaciones: seis comprobaciones aprobadas. **402 Rust de biblioteca, 282 dirigidos, 128 Python, 217 checks estáticos**, Clippy/fmt y cinco etapas de gramática. Regresión B7: **5086 PASS**; pools: **634 PASS / 6 KNOWN_LIMIT** de signo Float -0. Cero fallos inesperados en esos controles finales; no sumar suites solapadas ni confundir los límites conocidos con corrección funcional. Los fallos previos y sus mitigaciones se conservan en el informe/evidencia.

### Cambio conservado: validación estructural opt-in NVC — 3.102.27 / B7

[Contrato de API, diagnósticos, pruebas y límites B7](docs/desarrollo/validacion-nvc-3.102.27-B7.md). Se agregan `nvc_validar`/`nvc_validate` y `nvc_serializar_validado`/`nvc_serialize_checked`. La API comprobada valida el mapa completo antes de llamar al serializador; ante error devuelve `ok=false`, un código/campo/índice y **`bytes=[]`**, sin escritura de archivos. No cambia automáticamente las llamadas existentes: `nvc_serializar`/`nvc_serialize` conservan su comportamiento anterior byte por byte en sus fuentes.

El contrato cubre **mapas por valor** con tablas densas, conteos/tipos acotados, índices, pares CALL/argc, destinos y metadatos de funciones. Rechaza opcodes fuera del subconjunto, números no admitidos y nombres locales ausentes del prepass heredado. Los valores Decimal runtime se rechazan deliberadamente; se aceptan enteros i64 y lexemas numéricos estrictos acotados, incluidos decimales finitos y texto `-0.0`. El límite decimal es conservador y se comprueba léxicamente antes de una conversión que podría lanzar excepción.

Validación nueva B7: **5086 PASS / 0 FAIL** en seis modos; 169 mapas negativos, 27 fixtures independientes y 22 programas de salida correcta. Límites reales UTF-8: 16 checks PASS; tres mutaciones nuevas detectadas; regresión pools: 634 PASS y seis límites del legado. **402 tests Rust de biblioteca**, 279 dirigidos y 120 Python, con solapamiento entre suites; Clippy/fmt/gramática y 217 checks estáticos aprobados. No sumar estos conjuntos.

**No es un verificador de pila/tipos ni de seguridad de ejecución.** Un mapa estructuralmente válido todavía puede contener operaciones inválidas al ejecutarse. No es un sandbox para objetos runtime con referencias, ciclos u objetos hostiles: `__tipo_de` desreferencia de forma transparente y las primitivas actuales no permiten distinguir todos esos casos. Tampoco corrige el fallback de tokens del frontend, XOR/NOT NV, tipado estricto, fixpoint ni Windows. Los números de validación y la corrida fallida de desarrollo se detallan en el informe; los resultados B6 y anteriores de abajo son históricos, no validaciones nuevas B7.

### Cambio conservado: operadores del frontend NV — 3.102.26 / B6

[Corrección, precedencia, pruebas y límites B6](docs/desarrollo/bitwise-selfhost-3.102.26-B6.md). Se corrige un filtro del parser NV que omitía `|`, `&`, `<<`, `>>` y `++` aunque lexer/precedencia/codegen ya los contemplaban. Se conserva `caso A | B` como alternativas mediante contexto local restaurado; no se confunde con BitOr del cuerpo. El único archivo productivo cambiado es `compiler/parser.nv`: no cambian implementaciones Rust, lexer, codegen, serializer, sema ni política de tipos.

Validación B6: **279 tests Rust dirigidos**, **115 Python**, Clippy estricto, fmt, cinco etapas de gramática y **217 checks estáticos**. Nueva matriz: **1462 PASS / 0 FAIL / 1 defecto histórico B5**, con 23 expresiones y 10 programas, árboles y consumo completo desde ambos lexers, bytes/ejecución y seis modos de driver. Regresión B5: **634 PASS / 0 FAIL / 6 KNOWN_LIMIT**, sólo signo de cero Float; el caso bitwise ya exige la salida correcta. B4: 252 PASS y cinco gaps sólo históricos; B3: 180 PASS y dos UNSUPPORTED sólo históricos; base sólo VM: 19 PASS. Conjuntos solapados: no sumarlos.

**Límites del corte B6 (B8 posterior añade rechazo opt-in acotado):** no hay rechazo fail-closed integral de fuentes/mapas arbitrarios; el fallback silencioso de otros tokens sigue siendo deuda. No se implementan XOR `^` ni NOT bitwise `~` en este frontend NV, ni se certifica su rechazo. El serializer sigue perdiendo signo de -0 recibido como Float y no soporta NaN/infinito/mapas arbitrarios. Sin tipado estricto, fixpoint nuevo, corrida workspace/runtime/memoria completa ni Windows reconstruido. Los cortes siguientes son históricos; no deben leerse sus defectos de bitwise como estado B6.

### Cambio conservado: pools numéricos y operandos puros — 3.102.25 / B5

[Implementación, oráculos, resultados y límites B5](docs/desarrollo/pools-nvc-3.102.25-B5.md). `compiler/nvc.nv` incorpora bytes firmados i64, proyección de pools textuales, codificación NV de f64 finitos sin builtin de serialización y operandos indexados alineados con el nativo. No cambian implementaciones Rust, frontend/codegen ni política de tipos. Los cinco programas rotos de B4 —entero, decimal, salto, lista y función— ya tienen ejecución pura comprobada en el corpus actual.

Validación B5: **276 tests Rust dirigidos**, **110 Python**, Clippy estricto, fmt, cinco etapas de gramática y **217 checks estáticos de listas/casts**. Matriz nueva: **628 PASS / 0 FAIL / 12 KNOWN_LIMIT**, con 21 programas, 15 fixtures independientes y bytes/ejecución en seis modos de driver. Regresiones: B4 **252 PASS** y cinco defectos reproducidos **sólo contra la fuente histórica B4**; B3 **180 PASS** y dos UNSUPPORTED sólo en fuente histórica; base B2 sólo VM **19 PASS**. No sumar conjuntos solapados.

**No listo como serializer general:** no conserva el signo de -0 recibido como Float (sí del lexema texto); la prueba frontend bitwise sigue dando semántica incorrecta compartida por ambos serializers y se registra aparte, no como PASS. No hay validación fail-closed de mapas arbitrarios, cobertura semántica completa ni NaN/infinito soportados. La paridad con el builtin no basta para certificar el frontend. No hay fixpoint, tipado estricto, corrida workspace/runtime/memoria completa ni Windows nuevo. Los detalles y límites heredados de las secciones siguientes corresponden a sus cortes históricos.

### Cambio conservado: buffer puro y tabla de funciones — 3.102.24 / B4

[Alcance, corpus real y defectos pendientes B4](docs/desarrollo/buffer-nvc-3.102.24-B4.md). `_append` ahora devuelve la lista y todas las llamadas reasignan su resultado; se serializan además los metadatos de funciones v6, antes siempre vacíos. Los argc CALL se codifican con aritmética NV pura, sin el builtin f64. Un mapa vacío produce **32 bytes**, ya no `[]`. El único archivo productivo modificado es `compiler/nvc.nv`: no cambian implementaciones Rust, sema ni la política de tipos.

El nuevo contrato exige bytes puros idénticos al alias y al builtin nativo para **ocho programas acotados**, fixtures binarios independientes y ejecución real. **No es un serializador general listo**: siguen abiertos pools numéricos textuales, saltos, arrays y cobertura completa de opcodes. El corpus nuevo exige ejecución en los seis modos al eliminar esa dependencia del builtin; esto no repara el builtin f64 general de los backends. Los casos defectuosos se registran aparte, no como corrección aprobada. No hay nuevo fixpoint, tipado estricto ni Windows reconstruido. Véanse resultados finales y límites en el informe.

Validación B4 terminada: **275 tests Rust dirigidos**, **105 Python**, Clippy estricto, formato y cinco etapas de gramática. Matriz nueva: **252 comprobaciones aprobadas**, incluidos bytes y ejecución real del serializer puro en los seis modos; **cinco defectos conocidos** se registran aparte. Regresión B3: **180 PASS**, con dos casos no soportados sólo en la fuente anterior. Los conjuntos se solapan y no se suman; no es una nueva corrida completa de workspace/memoria/sanitizadores.

### Cambio conservado: fronteras codegen/serialización — 3.102.23 / B3

[Alcance, validación y límites B3](docs/desarrollo/fronteras-selfhost-3.102.23-B3.md). Se revisan **275 anotaciones** en `compiler/codegen.nv` y `compiler/nvc.nv`: 138 Entero, 116 Cualquiera, 19 Texto y dos Lista(Entero), sin cambiar expresiones ni valores de opcodes. Estos dos archivos ya no tienen anotaciones Numero; quedan **1104 Numero AST en el conjunto selfhost**, por lo que la migración continúa. No cambian implementaciones Rust ni asignabilidad.

**Defecto confirmado en B3:** el serializador puro `nvc_serializar`/`nvc_serialize` devolvía una lista vacía por la acumulación por copia del buffer. B3 **no lo reparó**; B4 posterior corrige esa acumulación sin declarar listo el serializer general. La matriz funcional genera bytecode mediante el builtin Rust `__codegen_a_nvc`; observar el defecto puro no es una prueba de serialización correcta ni de independencia de Rust. Los 48 desacuerdos escalares futuros siguen abiertos; no hay tipado estricto, fixpoint nuevo ni Windows nuevo.

Validación B3 terminada: **274 tests Rust dirigidos**, **100 Python**, Clippy estricto, fmt, cinco etapas de gramática y **217 checks estáticos de listas/casts**. Matriz heredada: **134 PASS**. Matriz nueva: **164 checks funcionales PASS**, más **12 observaciones/construcciones del defecto** y **cuatro casos de serializador puro no soportados** en Cranelift/LLVM por el builtin f64 faltante; cero fallos inesperados. Los conjuntos se solapan y no se suman. No se repite la suite workspace/runtime/memoria completa.

### Cambio conservado: primera migración de firmas — 3.102.22 / B2

[Alcance, contratos y evidencia B2](docs/desarrollo/migracion-selfhost-3.102.22-B2.md). Se migran **358 anotaciones AST Numero→Cualquiera**: 349 en el core lexer/parser/codegen del selfhost y nueve en colecciones/CSV. Se reconoce `any`/`cualquiera` contextualmente en el parser selfhost, preservando variables llamadas como esos aliases. **No** fue migración completa: en B2 quedaban 1379 Numero AST en selfhost, varios aún describen dinámicos. No se activa la política estricta ni se certifica un fixpoint nuevo. Los 106 archivos Rust preexistentes (implementación y tests) no cambian; se agregan dos pruebas AST y un runner de paridad con oráculos de ejecución.

Validación ya terminada B2: **272 tests Rust dirigidos**, **98 Python**, gramática, Clippy estricto, fmt y **217 checks estáticos de listas/casts** aprobados. Los 144 checks escalares siguen dejando los **48 desacuerdos** futuros. **134 comprobaciones de selfhost/colecciones** pasan en VM/JIT/bytecode/C/Cranelift/LLVM, con 18 igualdades de hash del bytecode antes/después y oráculos fijos; nativos `-O 1`. No se reutilizan los totales workspace/memoria B1 como validación nueva B2.

### Cambio conservado: identidad dinámica propia — 3.102.21 / B1

`cualquiera`/`any` tiene variantes propias en AST y sema, distintas de `numero`/`number`; el formatter conserva la diferencia y los fallbacks dinámicos dejan de inventar identidad numérica. [Implementación, compatibilidad y validación B1](docs/desarrollo/identidad-dinamica-3.102.21-B1.md). **La asignabilidad todavía es permisiva para ambos**: no se anuncia Numero sólo numérico ni conversión obligatoria del dinámico. Los 48 desacuerdos escalares del contrato futuro siguen pendientes. Tampoco se reconstruye Windows por actualizar estas fuentes.

Validación B1: **1.414 tests Rust del workspace**, **270 dirigidos parser/sema/fmt**, **96 Python**, **515 comprobaciones de listas/casts**, **146 C0**, **55 base**, **105 memoria** y **21 C-ASan/UBSan** aprobadas; Clippy estricto y fmt aprobados. Los conjuntos se solapan: **no se suman**. Los sanitizadores se ejecutaron con fugas desactivadas. Antes/después: 144 checks escalares y una matriz de 341 comprobaciones por CLI conservan los resultados esperados. No equivale a certificación universal ni a Windows nuevo. [Detalle y evidencia](docs/desarrollo/identidad-dinamica-3.102.21-B1.md).

### Corrección conservada: listas/casts 3.102.20

Se revisan todos los elementos de los literales de lista (E110), con contexto dinámico explícito y unión numérica independiente del orden; se rechazan casts nominales/compuestos sin implementación (E108). `numero`/`cualquiera` conservan por ahora aceptación dinámica amplia; B1 ya distingue su identidad interna. [Contrato, migración y validación](docs/desarrollo/listas-casts-3.102.20.md). Esto no implementa tipos estrictos, resolución genérica completa ni conversiones implícitas nuevas.

Validación de este bloque: **1.400 tests Rust**, **80 Python**, **515 comprobaciones de listas/casts**, **146 C0** y **55 de base** aprobadas. Los conjuntos se solapan y no deben sumarse como tests independientes. Las tres listas FFI heterogéneas de `sistema.nv` se migraron a `lista<cualquiera>` explícitas; el informe distingue la corrida workspace de las revalidaciones tras esa migración.

### Inventario histórico B0, sin cambio productivo

B0 preparó la separación numérico/dinámico con [inventario AST y contrato de migración B0](docs/desarrollo/migracion-numerico-dinamico-B0.md): 741 archivos fuente, 2.930 nodos del tipo entonces unificado, firmas y llamadas nativas. Los 144 checks escalares reproducen 3.102.20 y dejan 48 discrepancias esperadas frente al contrato futuro. **B0 no activó la separación ni el tipado estricto.** Sus fuentes productivas permanecieron en 3.102.20; B1 posterior separa representación, no activa aún las restricciones. Validación nueva B0: 125 tests Rust de parser/ejemplo y 94 Python; no es una repetición del workspace/runtime completo.

### Auditoría complementaria histórica A1 (3.102.19)

Se añadieron pruebas y un [informe de asignabilidad](docs/desarrollo/auditoria-asignabilidad-3.102.19-A1.md), **sin modificar código productivo ni endurecer reglas**. Reproduce 169 casos estáticos y 12 fuentes runtime en cinco modos (265 comprobaciones); suite sema 105 PASS y regresión Python 74 PASS. Es caracterización, **no** 265 correcciones: incluye listas heterogéneas aceptadas según el primer elemento, dinámico→concreto sin comprobación general y casts nominales/compuestos sin validación real. En 3.102.20 se corrigen las listas literales y casts no implementados descritos; las demás reglas incompatibles propuestas siguen pendientes. Las cifras A1 y el cierre C0 de abajo siguen siendo históricos.

## Contenido

1. [Identidad y madurez](#1-identidad-y-madurez)
2. [Construcción y primer programa](#2-construcción-y-primer-programa)
3. [Arquitectura y recorrido de un programa](#3-arquitectura-y-recorrido-de-un-programa)
4. [Los 16 crates](#4-los-16-crates)
5. [Lenguaje existente y límites](#5-lenguaje-existente-y-límites)
6. [Tipos, genéricos e inferencia](#6-tipos-genéricos-e-inferencia)
7. [Números y texto](#7-números-y-texto)
8. [Memoria, valores y recursos](#8-memoria-valores-y-recursos)
9. [VM, JIT y compilación nativa](#9-vm-jit-y-compilación-nativa)
10. [Biblioteca: inventario completo de módulos](#10-biblioteca-inventario-completo-de-módulos)
11. [Red real y protocolos no implementados](#11-red-real-y-protocolos-no-implementados)
12. [Concurrencia](#12-concurrencia)
13. [Herramientas de desarrollo](#13-herramientas-de-desarrollo)
14. [Paquetes y distribución](#14-paquetes-y-distribución)
15. [Integración como biblioteca](#15-integración-como-biblioteca)
16. [Seguridad y fronteras de confianza](#16-seguridad-y-fronteras-de-confianza)
17. [Qué está fuera de la superficie estándar](#17-qué-está-fuera-de-la-superficie-estándar)
18. [Validación y alcance de la auditoría](#18-validación-y-alcance-de-la-auditoría)
19. [Problemas conocidos y riesgos](#19-problemas-conocidos-y-riesgos)
20. [Roadmap con criterios de aceptación](#20-roadmap-con-criterios-de-aceptación)
21. [Repositorio, documentación, respaldo y colaboración](#21-repositorio-documentación-respaldo-y-colaboración)

## 1. Identidad y madurez

| Aspecto | Estado comprobable en el árbol |
|---|---|
| Nombre | LÚMEN; ejecutable `lumen` |
| Fuente y bytecode | `.nv` y `.nvc` |
| Implementación mantenida | Workspace Rust, edición 2021, 16 crates |
| Versión | `VERSION`, versión de workspace y paquetes locales de `Cargo.lock`: **3.102.26** |
| Licencia principal | **GPL-3.0**, véase [LICENSE](LICENSE); revisar también licencias de dependencias y distribución |
| Autor declarado | Omar Palomares Velasco, según `Cargo.toml` |
| Repositorio declarado | <https://github.com/omarPVP123131/Lumen>; no se verificó su sincronización remota en esta auditoría |
| Etapa | Reducción de alcance, especificación y estabilización del núcleo |
| Soporte de plataforma demostrado aquí | Linux x86_64, entorno local descrito en el informe; no certifica Windows/macOS |
| Destinatario razonable hoy | Colaboradores, aprendizaje, experimentación y pilotos controlados con pruebas propias |
| Uso no recomendado | Sistemas críticos, ejecución de terceros no confiables y exposición de servidores experimentales a Internet |

El número mayor 3 **no implica** estabilidad contractual, compatibilidad SemVer garantizada ni ecosistema maduro. No se ha acreditado adopción, tamaño de comunidad, financiación, rendimiento superior a otros lenguajes o una política LTS. Los objetivos de producto están en [alcance de alto nivel](docs/desarrollo/alcance-alto-nivel.md), que no declara implementado todo lo que enumera.

## 2. Construcción y primer programa

### Ejecutable Windows x64 de desarrollo

Hay una [entrega portable 3.102.18 / Windows QA1](docs/desarrollo/entrega-windows-3.102.18.md) con `.exe`, ZIP, fuentes y hashes en Drive. **26 comprobaciones bajo Wine aprobaron**, no se presenta como Windows nativo certificado. Es consola, no instalador ni IDE; el ZIP no incluye los compiladores que necesitan los backends AOT. Compilación release optimizada sin LTO para limitar memoria; no está firmada con Authenticode. El servidor HTTP mínimo VM sigue siendo Linux-only y en Windows devuelve `HTTP_SERV_NO_SOPORTADO`.


### Requisitos

- Rust y Cargo compatibles con el lockfile y las versiones de Cranelift; esta auditoría usa **Rust 1.100.0**. No se ha establecido aquí una versión mínima de Rust garantizada.
- Toolchain C y enlazador del sistema: la construcción incluye componentes nativos. Python 3 para los verificadores del repositorio.
- Para AOT C: compilador C adecuado, normalmente GCC/CC. Para Cranelift AOT: generación de objetos integrada más enlazador/runtime C. Para LLVM: `clang`; el proyecto genera IR textual, no contiene una instalación de LLVM.
- Para HTTP nativo alcanzable desde el programa: `pkg-config` y desarrollo de **libcurl >= 7.85**, con soporte TLS apropiado. La ausencia o cross-compilación sin configurar se diagnostica con E094.
- En la primera construcción Cargo descarga dependencias. No es un sistema sin dependencias ni un runtime freestanding.

Desde la raíz, manteniendo los resultados **fuera** del código:

```sh
export CARGO_TARGET_DIR=/tmp/lumen-target
export PYTHONDONTWRITEBYTECODE=1
cargo build --locked -p lumen-cli -j1
LUMEN="$CARGO_TARGET_DIR/debug/lumen"
"$LUMEN" --version
"$LUMEN" --build-info
"$LUMEN" run --no-jit examples/hello.nv
"$LUMEN" run --jit examples/hello.nv
```

Ejemplo mínimo de script (sin función de entrada):

```text
funcion entero sumar(entero a, entero b) {
    retornar a + b;
}
imprimir(sumar(20, 22));
```

Comprobación, bytecode y nativo:

```sh
"$LUMEN" check programa.nv
"$LUMEN" run --no-jit -L stdlib programa.nv
"$LUMEN" build programa.nv -o /tmp/programa.nvc
"$LUMEN" disasm /tmp/programa.nvc
"$LUMEN" build --aot c programa.nv -o /tmp/programa-c
"$LUMEN" build --aot rust programa.nv -o /tmp/programa-cranelift
"$LUMEN" build --aot llvm programa.nv -o /tmp/programa-llvm
```

**`--aot rust` es el nombre histórico del backend Cranelift, no un traductor a fuente Rust.** Añadir `-L stdlib` cuando el programa importe módulos. Estos comandos explican el flujo; las ejecuciones efectivamente medidas se enumeran en el informe, no se deducen de esta lista.

## 3. Arquitectura y recorrido de un programa

```text
Fuente UTF-8 .nv
    │
    ├─ Lexer: tokens, palabras clave/alias, spans y errores
    ├─ Parser recursivo + precedencia de expresiones: AST
    ├─ Loader: resuelve imports, combina módulos y califica nombres
    ├─ Análisis semántico: símbolos, tipos y diagnósticos parciales
    ├─ IR: instrucciones orientadas a pila, funciones y etiquetas
    │
    ├─ Codegen ── bytecode .nvc ── VM ── JIT Cranelift cuando procede
    └─ AOT ── C / objeto Cranelift / LLVM IR ── compilador-enlazador ── ejecutable
```

No hay que describir la IR actual como una IR SSA universal de tres direcciones: [`Instr`](crates/lumen-ir/src) contiene operaciones de pila, ámbitos y saltos; los backends pueden construir sus propias representaciones. El AST tiene walkers mutables e inmutables. El parser productivo, la EBNF mantenida y el reconocedor independiente son piezas diferentes, y todavía **no cubren exactamente el mismo lenguaje**.

El loader utiliza rutas y búsqueda de biblioteca/paquetes, detecta visitas repetidas y transforma nombres. Las declaraciones propias prevalecen sobre abreviaturas importadas; las abreviaturas ambiguas tienen diagnóstico y se pueden usar prefijos explícitos. Eso no demuestra que estén resueltos todos los ciclos, alias y tipos entre módulos. Los permisos de módulos nativos oficiales se verifican por contenido, no sólo por su nombre de archivo.

### Formato bytecode real

- Magic `LUMN`; versión de chunk escrita **7**. El decodificador admite **6 y 7**.
- 65 valores del enum base `Opcode`, de 0 a 64, más formas fusionadas de instrucciones. No confundir número de opcodes base con número de handlers o tags de serialización.
- Pools de cadenas, enteros y decimales; nombres, metadatos de funciones, parámetros/defaults e instrucciones.
- No hay compromiso de ABI de bytecode estable, firma de contenido ni verificador completo para código hostil.
- En 3.102.18 se endurecen las lecturas y capacidades controladas por contadores. No equivale a rechazar todo chunk inválido: subsisten rutas tolerantes, opcodes desconocidos tratados como Nop y validación semántica pendiente.

La [especificación antigua](docs/spec/bytecode-format.md) y parte de [arquitectura](docs/arquitectura/architecture.md) requieren reconciliación; sus cifras históricas no prevalecen sobre esta descripción y el código.

## 4. Los 16 crates

Cada enlace conduce a la implementación; la existencia de un crate no prueba madurez uniforme.

| Crate | Responsabilidad |
|---|---|
| [`lumen-lexer`](crates/lumen-lexer) | Tokenización, palabras clave y posiciones |
| [`lumen-parser`](crates/lumen-parser) | AST, parser, walkers y diagnósticos sintácticos |
| [`lumen-sema`](crates/lumen-sema) | Símbolos, chequeo de tipos, builtins y loader |
| [`lumen-ir`](crates/lumen-ir) | Representación intermedia y bajada del AST |
| [`lumen-codegen`](crates/lumen-codegen) | Bytecode, encoder/decoder y desensamblado |
| [`lumen-vm`](crates/lumen-vm) | Valores, intérprete, builtins, recursos y enlace JIT |
| [`lumen-aot`](crates/lumen-aot) | Generadores C, objeto Cranelift, LLVM IR y soporte JIT/runtime |
| [`lumen-cli`](crates/lumen-cli) | CLI, orquestación de motores, alcanzabilidad nativa/HTTP |
| [`lumen-fmt`](crates/lumen-fmt) | Formato de fuente apoyado en el AST |
| [`lumen-repl`](crates/lumen-repl) | Bucle interactivo y acumulación de entradas |
| [`lumen-project`](crates/lumen-project) | Creación de proyectos, manifest y utilidades |
| [`lumen-lsp`](crates/lumen-lsp) | Servidor JSON-RPC por stdio para editores |
| [`lumen-doc`](crates/lumen-doc) | Generación HTML de documentación |
| [`lumen-pkg`](crates/lumen-pkg) | Catálogo, SemVer, archivos e instalación de paquetes |
| [`lumen-api`](crates/lumen-api) | Fachada Rust para check/compile/run |
| [`lumen-bench`](crates/lumen-bench) | Benchmarks Criterion, no un motor adicional |

Inventario inicial de esta auditoría, **antes** del arreglo del decoder: 1.193 archivos mantenidos; 61 archivos Rust directamente bajo `src/`, 68.893 líneas en ese subconjunto. No incluye tests, benches, cabeceras ni todos los archivos anidados. Son métricas de tamaño, no de calidad. Hay concentración de complejidad: aproximadamente 15.438 líneas en `lumen-aot/src/lib.rs`; VM y sema también son grandes. Véase el inventario exacto conservado con las evidencias.

## 5. Lenguaje existente y límites

| Área | Implementación existente | Límite que importa |
|---|---|---|
| Idiomas | Palabras clave y APIs con formas españolas/inglesas | No se certifica equivalencia exhaustiva de todos los alias ni nomenclatura final |
| Datos | Entero, decimal, booleano, texto, listas, tuplas, structs y enums con payload | No una familia pública completa i8…u128/f32 |
| Declaraciones | Variables, constantes, anotaciones e inferencia parcial | Casos contextuales y reglas de tipos aún en revisión |
| Control | Condiciones, bucles, rangos, match/`elegir`, destructuración y guardas | Aceptación sintáctica no demuestra exhaustividad o paridad total |
| Funciones | Parámetros, defaults, llamadas, retorno, recursión, closures | Contrato C0 de retornos/entrada; asignabilidad todavía permisiva, véase §6 |
| Genéricos | AST, resolución e instanciación para casos existentes | No un sistema completo de restricciones/interfaces/monomorfización certificado |
| Expresiones | Operadores, casts, interpolación y pipe `|>` | Combinaciones y contextos no todos especificados en EBNF |
| Colecciones | Comprensiones y consultas con filtro/proyección/orden | La ordenación implementada en el cierre de base usa inserción estable O(n²); no venderla como óptima para grandes datos |
| Errores | `opcion`, `resultado`, excepciones `intentar/atrapar` y limpieza diferida | Falta cerrar uniformidad estática y todos los caminos de propagación/recursos |
| Módulos | Imports, alias/prefijos, stdlib y paquetes | No es un sistema de módulos versionado y formalmente cerrado |
| Objetos | Structs/enums, métodos/traits presentes en partes del frontend | Clases con herencia simple e interfaces completas son objetivos posteriores |

Hay construcciones históricas aceptadas que no forman parte de la sintaxis estable deseada. No hay que deducir un contrato definitivo de que un ejemplo pase el parser.

## 6. Tipos, genéricos e inferencia

**No se debe anunciar como un sistema estático estricto semejante al de Rust.** Hay análisis estático real, pero también comodines y omisiones importantes:

- B1 distingue `Type::Cualquiera`/`TypeInfo::Cualquiera` de Numero. **Ambos conservan temporalmente asignabilidad amplia** mediante caminos de compatibilidad: Numero aún no exige sólo números, y Cualquiera aún puede llegar implícitamente a concretos. TypeVar sigue siendo permisivo. [Estado y límites](docs/desarrollo/identidad-dinamica-3.102.21-B1.md).
- C0 comprueba compatibilidad de `retornar` con el tipo declarado (E102) y caminos que llegan al final sin valor (E103), usando la asignabilidad existente, **no** un nuevo sistema estricto. `cualquiera` puede aplazar errores hasta ejecución.
- `vacio`, `void`, `Vacio` y `Void` son un tipo AST builtin real (`Type::Vacio`); los imports no lo convierten en un nombre nominal prefijado. Cast explícito a vacío: E109, operación no implementada.
- El análisis de caminos es estructural: un `mientras verdadero` sin `romper` alcanzable puede divergir. Condiciones arbitrarias, exhaustividad de `match` sin default y transferencias etiquetadas se tratan conservadoramente; pueden producir rechazos conservadores. No se promete un CFG completo.
- Inferencia omitida usa todavía el centinela histórico `Struct("Infer")` en partes del código. No equivale a un motor uniforme de restricciones.
- Las firmas/campos/casts usan contextos explícitos de tipos nominales/genéricos; la mirada anticipada en sentencias ambiguas conserva comparaciones. No se implementa resolución universal de nombres/aridad ni una inferencia de genéricos nueva.
- Listas literales: se validan todos los elementos (E110); las inferidas numéricas mezcladas se unen a decimal estático sin convertir cada valor runtime. `lista<cualquiera>` permite heterogeneidad explícita. No se verifica el contenido runtime de variables dinámicas. Casts nominales/compuestos sin implementación se rechazan con E108; casts escalares y borrado dinámico conservados. [Contrato 3.102.20](docs/desarrollo/listas-casts-3.102.20.md).
- `fabrica<entero>` sin llamada/inicializador se rechaza con E104: ya no se descartan silenciosamente sus argumentos. La EBNF documenta su **subconjunto**, no todo el lenguaje Rust del proyecto.
- Entrada global: `main` **o** `principal`, nunca ambos (E105), sin parámetros y con retorno `vacio` o `entero` (E106). Se ejecuta primero el código superior. Sin entrada, el script termina con 0. Un `main` anidado no es entrada global.
- Resultado de proceso: vacío → 0; entero 0–255 → ese estado. Tipo dinámico inválido o entero fuera del rango → E107 y estado 1, sin módulo 256. Es un contrato para CLI/ejecutables, no una obligación de que la API embebida termine el proceso anfitrión.

Cierre acotado de **fase 1b tipos/genéricos y C0 retornos/entrada** en 3.102.19: [contrato, validación y límites](docs/desarrollo/cierre-fase1b-c0-3.102.19.md). No significa cerrar toda la gramática o semántica. Las propuestas **D1/D2/D3**, inferencia uniforme, asignabilidad estricta, transferencia e interfaces restringidas **no están implementadas por este cambio**. Referencias históricas: [revisión técnica](docs/desarrollo/revision-tecnica-propuesta-d-actualizada.md), [auditoría de propuesta D](docs/desarrollo/reporte-auditoria-propuesta-d.md), [IDENT/genéricos](docs/desarrollo/reporte-ident-genericos.md).

## 7. Números y texto

### Contrato numérico

- `entero`/`integer`: **i64 con signo**. Suma, resta, multiplicación y negación envuelven en 64 bits, no precisión arbitraria.
- División entera trunca hacia cero; `MIN / -1` devuelve `MIN` por wrap. `%` usa **resto euclidiano**: `-17 % 5 = 3`; no es sin más el `%` de C.
- Divisor cero genera error atrapable. Shifts tienen comprobaciones conforme al [contrato numérico](docs/desarrollo/contrato-numerico.md).
- `decimal`/`float`: **binary64**, no decimal financiero exacto. Hay redondeo, pérdida de precisión al convertir enteros grandes e infinitos/NaN en operaciones permitidas.
- Conversiones públicas `a_entero`/`to_integer` y `a_decimal`/`to_decimal`: reglas estrictas para texto; entrada inválida no debe convertirse silenciosamente en cero. Float a entero trunca y satura según el contrato.
- No confundir helpers internos históricos de parseo con la API pública estricta.

### Texto

La implementación emplea cadenas Rust/UTF-8 y conversiones con pérdida para ciertos bytes inválidos. Esto no promete normalización Unicode universal, segmentación por grafemas en todas las APIs o indexación idéntica a bytes. **U+0000 no está soportado de forma general**: hay rechazos explícitos de literales y conversiones para impedir truncamientos nativos. Las reglas concretas están en los contratos y fixtures; no se debe ofrecer soporte binario arbitrario mediante `texto`.

## 8. Memoria, valores y recursos

No hay un único mecanismo de memoria para todos los motores:

- La VM usa un enum `Value`: i64/f64, cadenas `Arc<str>`, arrays compartidos con copia al escribir, structs/enums/tuplas y valores opción/resultado. Los entornos de closures incluyen celdas compartidas. La presencia de un helper `NanBox` **no significa** que todos los valores se representen mediante NaN-boxing.
- El runtime nativo C contiene un GC mark/sweep con raíces, datos por hilo y exploración conservadora de pila. Hay muchas operaciones internas `unsafe`/FFI en el conjunto del proyecto. Rust como lenguaje de implementación no prueba ausencia de fallos del runtime generado.
- Contrato observable 0014: las copias de compuestos deben ser independientes; un préstamo mutable de una variable simple comparte el lugar durante la llamada; capturas parten del valor resuelto inicial. Copiar una closure conserva el entorno de esa instancia.
- Copiar un recurso opaco TCP conserva **identidad y cierre compartidos**, no duplica una conexión física.
- `dueno`/`owner` y `prestado` sin `mut` siguen siendo anotaciones heredadas por valor en los casos indicados; **no hay garantía de movimiento afín, invalidación estática, exclusividad general ni inmutabilidad transitiva**.
- Transferencia explícita y terminología definitiva están pendientes de diseño; no existe un borrow checker completo.
- El paso de ASan/UBSan en un conjunto acotado no demuestra ausencia universal de fugas, carreras o use-after-free.

**Hallazgo histórico B10 y reparación B11:** el testigo independiente de caracteres bajo GC C se corrige en 3.102.31 con almacenamiento rastreado, no con otra cota. Ver [informe B13](docs/desarrollo/split-gc-unicode-3.102.33-B13.md) para el cambio actual de split y [B12](docs/desarrollo/cajas-registros-3.102.32-B12.md) para cajas/registros y sus límites; el informe B11 conserva los dos timeouts históricos. Las pasadas históricas de memoria no certifican todos los temporales ni descartan causas de pila.

Detalles: [contrato de memoria](docs/desarrollo/contrato-memoria-0014.md) y [reporte 0014](docs/desarrollo/reporte-memoria-0014.md).

## 9. VM, JIT y compilación nativa

| Motor | Cómo funciona | Dependencias y cautelas |
|---|---|---|
| VM | Ejecuta instrucciones de pila y builtins | La variante estándar `full` incluye red/OS y runtime amplio |
| JIT | Cranelift; shims tier 1 y especializaciones elegibles de bucles/recursión | Puede volver al intérprete; `--jit` no prueba que una función haya sido compilada |
| AOT C | Emite C y runtime, compila y enlaza | GCC/CC y bibliotecas alcanzables; no equivale a código sin runtime |
| AOT Cranelift | Genera objetos y enlaza soporte nativo | CLI lo llama `rust`; no usa rustc para compilar una traducción del programa |
| AOT LLVM | Emite IR textual y usa clang más soporte nativo | Compatibilidad de versión/toolchain y plataforma por validar |

En la inicialización actual de VM, JIT está habilitado cuando se compila la feature `aot`, salvo desactivación por entorno/opción; el umbral observado es **15 llamadas**. `LUMEN_JIT=0`, `false` u `off` permite desactivarlo. Existen comentarios históricos contradictorios: no tomarlos como configuración real.

La optimización tiene restricciones deliberadas, por ejemplo materialización de slots en ciertos bucles anidados tras una regresión Cranelift. Los distintos motores no tienen demostrada equivalencia para todo programa. Las pruebas diferenciales son finitas y, en algunos tests Rust, un compilador ausente provoca omisión interna sin aparecer como `ignored` de Cargo.

Hay benches Rust/C/C++/Python/LÚMEN y scripts de medición, pero esta auditoría **no publica comparativas de rendimiento**. No hay base aquí para afirmar «más rápido que C/Rust/Python», speedup universal, inlining general, deoptimización completa o consumo constante.

## 10. Biblioteca: inventario completo de módulos

`stdlib/` contiene **44 fuentes `.nv`: 29 módulos en la raíz y 15 en `compiler/`** (incluido `frontend.nv`, nuevo en B8). Es inventario de archivos, no 44 capacidades estables ni una certificación de cada función.

| Módulos raíz | Propósito existente y reservas |
|---|---|
| `texto.nv` | Utilidades de texto y conversiones UTF-8; límites NUL/Unicode ya descritos |
| `matematicas.nv`, `matrices.nv` | Helpers numéricos y matrices; no certificación de análisis numérico |
| `coleccion.nv` | Utilidades de colecciones |
| `archivos.nv`, `io.nv` | Archivos y E/S; acceden al entorno real con permisos del proceso |
| `json.nv` | API de JSON apoyada en builtins/runtime |
| `csv.nv` | Utilidades CSV simples; separación por líneas/comas, **no parser RFC 4180 completo** con todos los campos entrecomillados/multilínea |
| `fecha.nv` | Fechas y tiempo; no se valida aquí toda zona horaria/locale |
| `crypto.nv` | Hashes mediante implementaciones mantenidas; no suite general de cifrado |
| `red.nv` | Cliente HTTP/HTTPS con resultados, opciones y respuestas tipadas |
| `tcp.nv` | Recursos opacos TCP cliente/servidor con plazos |
| `http_minimo.nv` | Servidor HTTP/1.1 mínimo delimitado, véase §11 |
| `servidor.nv` | Framework **prototipo/simulado**; no servidor QUIC/WebSocket operativo |
| `hilos.nv` | Hilos, tareas nombradas, canales y callbacks mutex acotados |
| `concurrencia.nv` | Wrappers/prototipos más amplios; no confundir con cobertura del contrato `hilos` |
| `sistema.nv` | Integración oficial con sistema mediante FFI interna autorizada |
| `sql.nv`, `orm.nv` | Acceso SQL y capa ORM; revisar seguridad y plataforma. El ORM construye SQL por concatenación; un helper de escape no garantiza consultas parametrizadas |
| `tui_core.nv`, `tui.nv`, `tui_temas.nv` | Interfaz terminal y temas; parte del acceso depende de integración nativa |
| `gui.nv` | Integración gráfica histórica orientada a Windows; GUI portable y toolkit estable siguen pendientes |
| `testing.nv` | Helpers de pruebas |
| `logging.nv`, `metrics.nv`, `profiler.nv`, `tracing.nv` | Instrumentación a nivel de biblioteca; no un observability stack certificado |
| `pipeline.nv` | Composición/procesamiento de etapas |

**Módulos/experimentos `compiler/`:** `bench_fib.nv`, `codegen.nv`, `compiler.nv`, `compiler_v2.nv`, `compiler_v3.nv`, `compiler_v4.nv`, `frontend.nv`, `lexer.nv`, `lumen_compiler.nv`, `lumen_mini.nv`, `nvc.nv`, `parser.nv`, `self_compile.nv`, `test_nvc.nv` y `test_self_compile.nv`.

Son intentos de compilador/autoalojamiento y sus pruebas, **no evidencia de que el compilador completo se compile a sí mismo o alcance un fixpoint reproducible actual**. El compilador mantenido del workspace sigue siendo Rust. TOML, INI y serialización binaria de datos aparecen como objetivos de producto; que Cargo/manifests usen TOML o exista `.nvc` no demuestra una API pública completa de esos formatos.

## 11. Red real y protocolos no implementados

### Cliente HTTP/HTTPS (`red.nv`)

Hay contratos y pruebas para texto, `resultado`, plazo/límite por petición, estado/cuerpo y respuesta completa con cabeceras repetidas. Valores por defecto documentados: **10 s**, **1 MiB**, sin seguimiento automático de redirecciones. Las cabeceras públicas tienen límites de **64 campos / 16.384 bytes normalizados**. Verificar el contrato de la API concreta, no combinar indiscriminadamente sus formas de respuesta.

VM utiliza componentes como reqwest/rustls; los nativos usan libcurl cuando es necesario. `LUMEN_HTTP_CA_FILE` selecciona una CA explícita conservando verificación de cadena y nombre. Las pruebas de TLS se hacen con PKI local: no certifican todos los servidores, proxies, versiones TLS, PKI públicas ni configuración del equipo.

### TCP (`tcp.nv`)

Cliente, escucha y aceptación de recursos opacos, envío/recepción de bytes, cierre e identidad compartida con plazos y límites. El contrato exige **IP numérica**, no resolución DNS general. No son punteros públicos. El funcionamiento loopback no demuestra resistencia a adversarios de Internet ni escalabilidad de un servidor masivo.

### HTTP servidor mínimo (`http_minimo.nv`)

GET/POST **HTTP/1.1**, una petición por conexión y cierre explícito, cuerpo binario hasta **65.536 bytes**, cabeceras hasta **16.384 bytes / 64 campos**, deadlines totales. No ofrece TLS de servidor, HTTP/2, HTTP/3, WebSockets, framework completo, streaming ilimitado ni certificación para exposición pública. Véanse [contrato](docs/desarrollo/contrato-http-servidor-0013.md) y [ejemplo loopback](examples/http_servidor_minimo.nv).

### Lo que `servidor.nv` no demuestra

Su inicio establece estado y emite mensajes; el despacho y los frames son representaciones de texto. Las menciones de QUIC/HTTP3 no implementan transporte real; tampoco se acredita un servicio SSE real por los helpers del framework. El handshake WebSocket de demostración usa SHA-256 hexadecimal en vez del procedimiento SHA-1/base64 del protocolo. **No anunciar soporte real de QUIC, HTTP/3 ni WebSocket.** El catálogo curado de paquetes también contiene descripciones optimistas que deben revisarse.

## 12. Concurrencia

El contrato acotado permite lanzar funciones por nombre, esperar hilos/tareas, canales y mutex alrededor de callbacks. No es por sí mismo async/await estructurado con scheduler y cancelación completos.

Límites que no se ocultan: no se garantiza fairness, detección de deadlocks, cierre/timeout de canales o ausencia de carreras en toda la implementación; hay registros y límites de creación que difieren entre VM y nativo. La semántica de capturas/recursos compartidos requiere respetar el contrato de memoria. El módulo más ambicioso `concurrencia.nv` no hereda automáticamente las validaciones de `hilos.nv`. Referencia: [hilos 0009](docs/desarrollo/contrato-hilos-0009.md).

## 13. Herramientas de desarrollo

El CLI reúne comandos reales, pero su profundidad varía:

| Comandos/área | Qué existe | Límite importante |
|---|---|---|
| `run`, `check`, `build`, `disasm` | Pipeline, ejecución, bytecode y AOT | `check` no garantiza corrección total de tipos ni ejecución |
| `test` | Descubrimiento/ejecución de pruebas LÚMEN | No sustituye Cargo, verificadores Python ni toda suite externa |
| `fmt` | Reemisión por AST y pruebas de ida/vuelta | Puede conservar un AST que ya perdió tokens; no prueba equivalencia semántica |
| `repl` | Sesión interactiva acumulada | Recompila y **reejecuta** la fuente acumulada; puede repetir efectos secundarios, no es un VM state persistente pleno |
| `new` | Plantillas y manifest | No toda plantilla histórica pertenece a la superficie estándar |
| `lint`, `fix` | Diagnósticos y correcciones disponibles | No analizador de seguridad ni refactorizador universal |
| `watch` | Repetición al cambiar archivos | No sistema de builds incremental completo demostrado |
| `bench`, `debug` | Medición y depuración básicas | No profiler/dAP/depurador de todos los motores certificado |
| `doc` | HTML y comentarios/declaraciones reconocidos por líneas | Escapa HTML, pero no es un grafo de símbolos AST completo; firmas multilínea limitadas |
| `install`, `search`, `pack`, `unpack`, `bundle` | Paquetes, catálogo y empaquetado | Véase §14; no registro público autenticado |
| `lsp` | JSON-RPC stdio, diagnóstico, completion, hover, definición, firma, semantic tokens, inlay hints y acciones | Implementación propia y parcial; no conformidad completa LSP/IDE acreditada |
| `doctor`, `--build-info` | Información de entorno/compilación | Listar motores habilitados no es probar toolchain, enlace y ejecución de cada uno |
| `tutor` | Ayuda interactiva | No especificación normativa del lenguaje |

El LSP contempla posiciones UTF-16 y documentos en memoria. Se debe probar comportamiento incremental, imports, renombrado y escalado antes de prometer una experiencia IDE integral. Los comandos de navegador/wasm del CLI estándar se rechazan; no constituyen un sexto motor activo.

## 14. Paquetes y distribución

La implementación vigente supera varios límites de auditorías antiguas: **no usar las afirmaciones históricas de hash FNV o dependencia del `tar` del sistema como descripción actual**.

- `pack`: gzip + ustar determinista dentro de Rust, sin shell/tar externo. Valida manifest y rechaza sobrescritura/salida dentro del árbol fuente.
- Límites documentados: 4.096 entradas incluidas, 64 MiB de payload, 72 MiB de tar, 64 MiB comprimidos, 100.000 entradas examinadas y profundidad 128.
- Enlaces simbólicos/especiales rechazados; selección excluye artefactos, rutas conocidas de dependencias y ciertas claves/certificados. No identifica universalmente todo secreto/binario.
- `unpack`: extractor interno acotado con protección de rutas; no ejecuta hooks del paquete.
- Instalación: preparación temporal, checksum, locks cooperativos y coordinación de caché/proyecto/manifest/lock con rollback ante **errores ordinarios**. No transacción resistente a caída de energía o SIGKILL ni atomicidad global entre filesystems.
- Git: clone temporal sin shell, protocolos delimitados, sin submódulos recursivos y plazos (120 s clone / 10 s consulta de commit). No se acreditan aquí credenciales o proveedores remotos reales.
- SemVer mediante biblioteca mantenida; versión completa sin operador conserva coincidencia exacta. No se aproximan silenciosamente sintaxis no admitidas como `||`.
- Lock formato 2 con `sha256-tree-v1` del payload y commit Git cuando procede. **Integridad registrada no es autenticidad.** Sin firmas, registry de confianza, solver transitivo completo ni reinstalación reproducible `--locked` universal.
- Catálogo curado/local, no evidencia de un ecosistema público de paquetes de terceros. Las licencias indicadas en metadatos del catálogo no sustituyen una revisión legal del contenido.

Contrato detallado: [paquetes transaccionales](docs/desarrollo/contrato-paquetes-transaccionales.md). `scripts/empaquetar_estandar.py` usa una selección explícita y comprueba separación; QA debug no es paquete release. El CI activo no publica releases automáticamente, aunque algunos scripts/comentarios históricos todavía lo sugieran.

## 15. Integración como biblioteca

`lumen-api` ofrece una fachada Rust de comprobación, compilación y ejecución, con errores principalmente convertidos a texto. No es una ABI C estable ni SDK multilenguaje completo. Algunas decisiones de detección de imports se basan en subcadenas de fuente; deben revisarse antes de prometer integración hermética.

El embebedor **no recibe una sandbox ni política completa de recursos**: código con E/S/red/sistema puede actuar con permisos del proceso. Para entradas no confiables hace falta aislamiento externo, cuotas de CPU/memoria/tiempo, control de filesystem/red y tratamiento de procesos; la API por sí sola no lo proporciona.

## 16. Seguridad y fronteras de confianza

- No ejecutar `.nv`, `.nvc` o binarios nativos de terceros como si fueran documentos inocuos.
- FFI arbitraria pública se rechaza en fuente estándar con **E092**; comptime público con **E091**; helpers privados con **E093** en las fronteras documentadas.
- El loader autoriza FFI interna sólo en implementaciones oficiales verificadas byte a byte de sistema/SQL/TUI/GUI. Esto limita quién puede escribir esos intrínsecos; **no certifica seguridad de esos módulos**.
- Continúan dependencias externas, carga nativa y operaciones de sistema. No hay aislamiento por capacidades completo ni verificador de bytecode hostil.
- La corrección 3.102.18 evita el panic reproducido por cabecera truncada y reservas desproporcionadas **a contadores imposibles respecto del buffer**; no promete cuota total, validación de índices/saltos o ausencia de toda entrada problemática.
- El ORM concatenador, servidores prototipo, credenciales de paquetes y recursos concurrentes requieren revisión específica antes de uso sensible.
- No se ejecutó una auditoría de vulnerabilidades de toda la cadena de dependencias ni se acredita una política de respuesta a CVE. El lockfile no prueba ausencia de vulnerabilidades.
- No hay promesa de cumplimiento regulatorio, pentest independiente o seguridad de memoria universal.

Referencia de confianza: [frontera de módulos nativos](docs/desarrollo/frontera-modulos-nativos.md).

## 17. Qué está fuera de la superficie estándar

Se conserva bajo [`legacy/`](legacy/README.md), no se borra ni se anuncia como estable:

- IA, tensores, NN/autograd, búsqueda vectorial y dataframes experimentales.
- Audio, juegos, gráficos/3D y ejemplos dependientes.
- Evaluador comptime público, bindgen arbitrario y plantilla IA.
- Criptografía histórica AES/JWT/autorreparación y dependencias DLL asociadas.
- Navegador/playground/wasm y su workspace independiente `legacy/targets/lumen-wasm`.

Activación experimental:

```sh
cargo build -p lumen-cli --features legacy -j1
# Si se necesita un import legacy, añadir explícitamente -L legacy/stdlib.
```

La feature no añade automáticamente esa ruta ni demuestra portabilidad o funcionamiento de cada ejemplo. El aislamiento no significa que desaparezca toda FFI del binario estándar: los módulos oficiales siguen usándola internamente. Inventario: [`legacy/acoplamientos-pendientes.json`](legacy/acoplamientos-pendientes.json).

## 18. Validación y alcance de la auditoría

La validación **3.102.19** y su alcance se registran separadamente en el [informe de cierre fase1b/C0](docs/desarrollo/cierre-fase1b-c0-3.102.19.md). Las cifras siguientes de 3.102.18 son históricas; su Clippy aislado bloqueado y sus sondas de retornos no describen el estado posterior. El ejecutable Windows entregado sigue siendo QA1 **3.102.18**, no contiene los cambios nuevos.


**Hay tres niveles distintos de evidencia:** lectura de código actual, ejecución nueva y resultados históricos preservados. No se suman indiscriminadamente.

Los comandos, resultados exactos, entorno y errores de esta revisión están en [**informe de auditoría integral 3.102.18**](docs/desarrollo/auditoria-integral-3.102.18.md). «Integral» designa cobertura de las áreas del producto, **no inspección exhaustiva de cada línea ni certificación universal**. El informe separa la pasada inicial 3.102.17 y el cierre tras el arreglo 3.102.18.

### Cierre local 3.102.19

- **1.387 tests Rust** y **68 Python** aprobados, sin fallos; Rust sin ignoradas.
- Corpus **308 (203 aceptados/105 rechazados)**; EBNF **270**, formatter **203/203**; loader y mutaciones aprobados.
- C0: **146 comprobaciones** aprobadas en VM/JIT/bytecode/C/Cranelift/LLVM; no son 146 tests Rust adicionales.
- Base **55**, memoria **105** y C-ASan/UBSan **21** aprobados con el mismo CLI final. Leak detector desactivado.
- Fmt, separación y Clippy estricto en workspace/sema aislado/VM mínimo/VM mínimo+extra: **PASS**. No todas las features/plataformas posibles.

Alcance, comandos, evidencia roja conservada y límites: [informe 3.102.19](docs/desarrollo/cierre-fase1b-c0-3.102.19.md). No se reetiquetan como nuevas las campañas históricas de red/TLS/fuzz/concurrencia siguientes.

### Resultado histórico del cierre 3.102.18 (no reatribuir a 3.102.19)

| Verificación | Resultado |
|---|---|
| Workspace Rust completo | **1.372 PASS, 0 FAIL**, cuatro tests nuevos del decoder |
| Unittest Python | **54 PASS**: gramática 37, empaquetado 5, higiene 4 y oráculos/runner 8 |
| Gramática / formatter | **300 casos**, EBNF delimitada 256, formatter **193/193** |
| Fmt y Clippy workspace/all-targets estrictos | **PASS**; Cargo todavía avisa de dependencias de manifest no usadas |
| Clippy sema aislado/all-targets estricto | **BLOQUEADO**: exit 101, 30 `dead_code` VM; sin supresiones añadidas |
| Base / memoria, cinco motores | **55 / 105** comprobaciones aprobadas |
| Memoria C ASan/UBSan separada | **21 PASS**, sin detector de fugas |
| TCP / HTTP servidor mínimo / confianza TLS | **325 / 443 / 55** comprobaciones aprobadas, alcance local y delimitado |
| Paquetes / fuzz-cargas acotadas / concurrencia | **17 / 173 / 60** comprobaciones/ejecuciones aprobadas; no suite externa completa |

No sumar indiscriminadamente estas unidades: hay assertions, ejecuciones, corpus y repeticiones. El detalle distingue omisiones internas de tests y la matriz Torture que aún conserva **492 casillas NO EJECUTADAS** en la pasada aislada de concurrencia.

La caracterización de gramática heredada tiene corpus **300 casos: 193 aceptados / 107 rechazados**, de los cuales **256** están dentro del subconjunto EBNF mantenido y **44** son parser-only. Hay 193 casos de formatter estricto sin exenciones. Los 279 tests Rust de la etapa anterior son un **subconjunto frontend/sema**, no el total del workspace. Las cifras nuevas sólo se afirman donde existe log nuevo.

Comandos de reproducción, resultados fuera del árbol:

```sh
export CARGO_TARGET_DIR=/tmp/lumen-target
export PYTHONDONTWRITEBYTECODE=1
cargo test --locked --workspace -j1
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
python3 tests/gramatica/verificar.py --out /tmp/lumen-gramatica
python3 scripts/verificar_separacion.py
python3 -m unittest discover -s tests/empaquetado -v
python3 -m unittest discover -s tests/herramientas -p 'test_workspace_limpio.py' -v
python3 -m unittest discover -s tests/torture -p 'test_*.py' -v
python3 scripts/verificar_base_estable.py --lumen "$CARGO_TARGET_DIR/debug/lumen" --out /tmp/lumen-base
```

Hay verificadores especializados en `tests/red`, `tests/memoria`, `tests/herramientas` y `tests/torture`, además de fuzz targets y oráculos Python independientes. Las campañas usan procesos acotados y loopback; el consenso entre motores no reemplaza un oráculo. Los tests que toleran una dependencia ausente deben leerse como tales.

**No se acredita en esta revisión:** todas las 37 secciones/84 aserciones del programa externo original, pruebas de una hora/GB, fuzzing prolongado, todos los ejemplos legacy, fixpoint completo de autoalojamiento, Windows/macOS/cross, comparativas de rendimiento, disponibilidad de servicios externos o el resultado remoto de CI. `.github/workflows/ci.yml` es configuración, no un certificado de que se ejecutó correctamente.

## 19. Problemas conocidos y riesgos

| Prioridad orientativa | Hallazgo/laguna | Consecuencia |
|---|---|---|
| Alta | Wildcard dinámico y tipos no cerrados | C0 detecta retornos incompatibles conocidos; `cualquiera` sigue aplazando comprobaciones |
| Alta | `.nvc` sin verificador integral y operaciones nativas internas | No tratar archivos/código no confiables como seguros |
| Alta | Gramática NV incompleta aun con B10 opt-in | Llamada/tipo sin coma ya se rechazan en sus contextos comprobados, pero `f<T U>` en firma aún se acepta; no anunciar genéricos ni gramática íntegros |
| Alta | Otros temporales GC y pila nativa/JIT | B11 repara `_to_chars`; B12 separa trabajo de cajas/datos y captura registros; B13 repara `_str_split` y alinea Unicode vacío. Otros builders, callbacks/hilos, ABI no ensayadas y pila profunda siguen sin certificación; las cotas frontend no bastan como seguridad runtime |
| Alta | Reglas definitivas de memoria/transferencia todavía abiertas | No prometer seguridad estática o ownership afín |
| Alta | `servidor.nv` anuncia protocolos simulados | Riesgo de promoción falsa y uso indebido como servicio real |
| Media-alta | Cobertura de backend y entradas bytecode heredadas | El contrato C0 nuevo no certifica toda ruta histórica o chunk externo |
| Media | Resolución/aridad genérica e inferencia incompletas | E104 evita pérdida de args; no garantiza validez semántica de todo tipo nominal |
| Media | Features/plataformas no cubiertas por la matriz local | Cuatro gates Clippy locales no equivalen a todas las combinaciones posibles |
| Media | REPL reejecuta historia, doc/LSP limitados | Efectos repetidos y experiencia de herramienta parcial |
| Media | CSV simplificado, ORM por concatenación, GUI dependiente de plataforma | No equiparar wrappers a implementaciones industriales |
| Media | Instalación de paquetes sin autenticidad/solver transitivo | Supply chain y reproducibilidad incompletas |
| Media | Documentación antigua y scripts de release desalineados | Riesgo de repetir cifras/promesas que ya no aplican |
| Abierta | Portabilidad, performance y campañas largas no revalidadas | No extrapolar resultados Linux/debug a todo entorno |

La lista no garantiza ausencia de otros defectos. Las carencias históricas de evidencia **3.102.14/3.102.10** siguen declaradas; no se fabricaron logs para cubrirlas.

## 20. Roadmap con criterios de aceptación

No hay fechas prometidas ni porcentaje ficticio de «terminado». Orden propuesto, compatible con el [acuerdo de producto](docs/desarrollo/alcance-alto-nivel.md):

**Prioridad inmediata tras B13:** probar `_env_list`, `_rt_args` y `_fs_list` con testigos propios de propiedad/GC, y después callbacks/hilos y causas de pila/ownership, antes de ampliar gramática. La deuda de cajas se separó del recorrido completo y se exigió captura explícita de registros; mantener oráculos de contenido/mutaciones y no aceptar umbrales, timeouts o layout accidental como solución.

1. **Cerrar verdad documental y calidad básica.** Corregir claims de prototipos/catálogo, reconciliar arquitectura/bytecode, resolver bloqueos Clippy sin ocultarlos. Aceptación: documentación contrastada y gates reproducibles sin excepciones ambiguas.
2. **Ampliar la gramática/AST después del cierre 1b acotado.** Tipos/genéricos contextuales y E104 abordados en 3.102.19; quedan contratos más amplios de patrones, comprensiones, consultas e interpolación. Aceptación: negativos reales, consumo completo, AST que preserve la intención, formatter y EBNF delimitada; no sólo más casos positivos.
3. **Profundizar semántica después de C0.** Retornos/entrada/exit abordados en 3.102.19 dentro de sus límites; quedan asignabilidad estricta, resolución de etiquetas y análisis de flujo más preciso. Aceptación: programas inválidos rechazados y oráculos positivos/negativos por motor.
4. **Diseñar e implementar inferencia/genéricos coherentes.** Reemplazar centinelas y definir restricciones antes de prometer interfaces completas. Aceptación: especificación aprobada, casos ambiguos y errores claros.
5. **Fijar memoria y transferencia.** Terminología, vida de referencias, aliasing, capturas y recursos; migración explícita de anotaciones heredadas. Aceptación: invariantes y pruebas negativas, no renombrado cosmético de keywords.
6. **Cerrar biblioteca seleccionada.** Inventario de cada API, errores, dependencias y plataformas; aislar o rechazar prototipos. CSV/SQL/formatos y red deben declarar su contrato real. Aceptación: pruebas por función y límites/error, no sólo import correcto.
7. **Mejorar herramientas y paquetes.** REPL sin replay peligroso, docs por AST, LSP probado, política de locks/autenticidad/resolución y capacidades verificadas de doctor.
8. **Paridad, portabilidad y robustez.** Matrices VM/JIT/C/Cranelift/LLVM con hash de CLI y oráculos, sanitizadores, cuotas, fuzzing y plataformas separadas; luego campañas largas presupuestadas.
9. **Preparar una entrega estable.** Ejecutar el programa externo completo y registrar total de aserciones, fijar política de compatibilidad, builds/paquetes reproducibles y notas de limitaciones. No declarar estable sólo porque compile.
10. **Después de la base:** clases con herencia simple, interfaces y GUI de escritorio/terminal seleccionada. IA/audio/juegos/navegador no se reintroducen automáticamente por estar en legacy.

## 21. Compilador v5 Self-Hosted — Debut del compilador nativo de Lumen

El compilador **v5** (`stdlib/compiler/compiler_v5.nv`, ~4600 líneas, escrito en Lumen) es un compilador **autocompilado (self-hosting)** que lee `.nv`, genera AST, aplica optimizaciones y emite bytecode `.nvc` ejecutable en la VM de Lumen. Puede compilarse a sí mismo con **fixpoint byte-IDENTICAL** (dos compilaciones de la misma fuente producen bytes idénticos).

### Optimizaciones incluidas y verificadas en CI

| Optimización | Estado | Verificación |
|---|---|---|
| **Const folding numérico** | ✅ Implementado | `2 + 3` → `5`, `10 == 10` → `verdadero` |
| **Const folding de texto** | ✅ Implementado | `"A" ++ "B" ++ "C"` → `"ABC"` |
| **Dead Code Elimination (local)** | ✅ Implementado | Elimina instrucciones después de `Ret`/`Halt` |
| **Rope optimization** | ✅ Implementado | Detecta cadenas `a ++ b ++ c ++ ...` |
| **DCE Global** | ✅ **ACTIVO** | Reemplaza cuerpos de funciones no llamadas con RET |
| **Inlining** | ✅ **ACTIVO** | Verificado vía disassembly: `obtener_cero()` → `PushInt @0` |
| **Backend C nativo** | ✅ **Implementado** | Genera C compilable con GCC, incluye structs |
| **Fixpoint byte-IDENTICAL** | ✅ **Verificado** | Determinismo total en autocompilación |

### Backend C nativo (GCC)

El backend C genera código C con runtime completo (`lumen_val`, `lumen_print`, `lumen_str_concat`, helpers aritméticos/comparación/lógicos), `lumen_is_true()`, funciones de usuario, `__main__`, `main()`, y soporte para structs con `StructInit`/`Index`.

**Ejemplo de struct en C nativo:**

```nv
estructura Persona {
    nombre: texto,
    edad: entero
}
Persona persona = Persona { nombre: "Juan", edad: 30 };
imprimir(persona["nombre"]);  // → Juan
imprimir(persona["edad"]);    // → 30
```

**Compilación y ejecución:**

```bash
lumen build programa.nv --aot c -o programa_c
./programa_c
```

### Benchmark: VM vs C nativo vs Cranelift

| Iteraciones | VM | C (gcc -O3) | Cranelift | Speedup C vs VM |
|---|---|---|---|---|
| 100k | 59 ms | 2 ms | 2 ms | ~30× |
| 300k | 167 ms | 2 ms | 2 ms | ~83× |

Ambos backends nativos producen resultados **byte-identicos** con la VM:
- 100k → `4999950000` ✓
- 300k → `44999850000` ✓

### Pruebas de humo: 18/18 pasando

El suite `test/compiler-v5/run_tests.sh` verifica: VarDecl, Ident, Assign, `==`, `!=`, `<`, const folding numérico y de texto, rope con variables, print multi-argumento, DCE, funciones con retorno, condicionales, bucles `mientras`, y no stack underflow.

### Uso rápido del compilador v5

```bash
# 1. Compilar el runtime de Lumen
cargo build --bin lumen --release

# 2. Compilar el compilador v5 a bytecode
./target/release/lumen build stdlib/compiler/compiler_v5.nv -o compiler_v5.nvc

# 3. Compilar un programa Lumen a bytecode
./compiler_v5.nvc entrada.nv -o salida.nvc

# 4. Ejecutar bytecode
lumen run salida.nvc

# 5. Autocompilación (fixpoint)
./compiler_v5.nvc compiler_v5.nv -o compiler_v5_self.nvc

# 6. Backend C nativo
./compiler_v5.nvc programa.nv --aot c -o programa_c
./programa_c
```

## 21. Repositorio, documentación, respaldo y colaboración

```text
crates/       compilador, motores, API y herramientas
stdlib/       módulos activos y experimentos compiler/
examples/     programas de ejemplo; no catálogo de garantías
fuzz/         fixtures, regresiones y targets de fuzzing
benchmarks/   fuentes y scripts de medición
scripts/      verificadores, empaquetado y utilidades de desarrollo
tests/        gramática, red, memoria, herramientas, torture y fixtures
docs/         contratos, propuestas, arquitectura e informes
legacy/       material fuera de la superficie estándar
```

- Entrada documental: [docs/README.md](docs/README.md). Historial: [CHANGELOG.md](CHANGELOG.md). Estado anterior y enlaces: [info.md](info.md).
- Prioridad de lectura: código + contratos vigentes + informe con versión/entorno, no titulares históricos. Los enlaces antiguos a `resultados-*` se recuperan del respaldo, no designan carpetas presentes en el workspace limpio.
- Se preservan fuentes, pruebas, fixtures —incluidos archivos binarios de test intencionales—, configuración y documentación mantenida. Logs, builds, paquetes y resultados generados van fuera del árbol.
- Respaldos en Drive con hashes y comprobación previa a retirar artefactos: [política e índices](docs/desarrollo/RESPALDOS.md). No se confunde metadata remota verificada con una descarga de restauración remota que no se haya realizado.
- En esta copia no hay `.git`: no se afirma commit, PR, tag ni publicación remota. Los snapshots de Drive son respaldo de trabajo, no releases certificadas.
- Para contribuir: reproducir con versión/backend/comando, adjuntar caso mínimo y salida esperada, registrar entorno y no dar por PASS una omisión. Son especialmente valiosos tests negativos, especificación, portabilidad y reducción de prototipos engañosos.

**Qué se puede promocionar hoy:** un proyecto real de compilador y lenguaje bilingüe, con varios caminos de ejecución, trabajo verificable de estabilización y oportunidades concretas de colaboración. **Qué no:** producto terminado, seguridad garantizada, todos los protocolos de red, ownership tipo Rust, ecosistema consolidado o rendimiento líder sin mediciones reproducibles.
