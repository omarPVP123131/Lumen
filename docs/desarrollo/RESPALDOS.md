# Respaldos externos y árbol fuente limpio

Desde **3.102.17**, los resultados de ejecución, logs, parches de evidencia,
archivos comprimidos, paquetes y binarios generados se guardan **fuera del árbol
fuente** y se respaldan en Drive antes de eliminar sus copias locales.
Se mantienen código, pruebas, fixtures de entrada, configuración, lockfiles y
documentación de diseño/estado. La extensión por sí sola no determina qué borrar:
`tests/red/*.gzip`, por ejemplo, son entradas deliberadas de pruebas.

## Entrega 3.102.20 — listas/casts

[Carpeta de fuentes/evidencia/índice](https://drive.google.com/drive/folders/1kpju4VjZ6VbqK8ZMtW0hycflWY8aI9v8).
[Contrato, validación y límites](listas-casts-3.102.20.md). No sustituye los
respaldos C0/A1 ni el Windows QA1. Archivos verificados localmente e inventario
remoto (padre/tamaño/MD5); no anunciar restauración remota sin descargarlo.

## Complemento A1 — auditoría de asignabilidad, sin cambio productivo

[Subcarpeta A1](https://drive.google.com/drive/folders/1LpDDhjcZxhoQn7T9YUdmHzhwULcU74WO)
con fuentes ampliadas de pruebas/documentación, evidencia e índice externo. No
sustituye el respaldo C0 ni crea una nueva versión del ejecutable. Ver
[informe y límites](auditoria-asignabilidad-3.102.19-A1.md). La verificación de
metadata remota y contenido local no se anuncia como restauración desde remoto.

## Entrega actual 3.102.19 — fase 1b/C0

[Carpeta de fuentes/evidencia/índice](https://drive.google.com/drive/folders/1YXgCvGe5TUnyAU9W8Qbm2XGf3H2OE6aZ).
[Informe de alcance y validación](cierre-fase1b-c0-3.102.19.md). Los IDs, tamaños y
hashes de objetos finales se guardan en el índice externo; no se confunde este
respaldo con el Windows QA1 3.102.18, que se conserva sin cambios. No se anuncia
restauración desde descarga remota si sólo se verificó metadata y restauración local.

## Respaldo anterior a la limpieza

[**Lumen-3.102.16-respaldo-previo-limpieza.tar.gz**](https://drive.google.com/file/d/1AedsXdwxxKpXyIAvcal-BL1_eMsZ_Fa5/view)

- 5.270 archivos: árbol `Lumen/` y las `entregas/` existentes, sin cachés/pycache.
- 65.193.885 bytes.
- SHA-256: `ed90894b6d9969626093559c41cef2d094f73ab22e67936d96ea688a9bcbbe2d`.
- MD5: `4360bcbf759ef64d128d63a9c0d01a0b`.
- Incluye `MANIFIESTO-SHA256.json` con hashes por miembro, comprobados localmente.
  Tamaño y MD5 remoto se comprobaron mediante lectura de metadatos posterior a
  la subida, antes de borrar los originales locales.

Las 36 carpetas `Lumen/docs/desarrollo/resultados-*/` y las entregas retiradas
siguen en este respaldo con sus bytes existentes. Los enlaces relativos a esos
resultados en **informes históricos** ahora designan rutas dentro del archivo,
no carpetas prometidas en el workspace limpio. No se han reescrito esos informes
como si las ejecuciones pasadas hubieran ocurrido de nuevo.

Este respaldo preserva las brechas históricas ya declaradas: no inventa logs ni
repara por sí mismo las ausencias antiguas de 3.102.14/3.102.10.

## Entrega anterior 3.102.17

[**Carpeta 3.102.17 en Drive**](https://drive.google.com/drive/folders/1QhqI3XheqLo_LGQBqnR7l16Aa9XsN0Xw)

Contiene por separado `Lumen-3.102.17-fuentes.tar.gz`,
`Lumen-3.102.17-evidencia.tar.gz` y `Lumen-3.102.17-respaldos.json`.
El índice registra tamaños y hashes de ambos archivos; cada archivo incluye un
manifiesto por miembro. La evidencia contiene resultados reales, sonda, calidad,
comparaciones y registro de limpieza. No se almacena en el workspace fuente.
Los archivos sólo se consideran respaldados tras confirmar sus metadatos remotos.

## Recuperación sin volver a ensuciar fuentes

Descargar desde Drive a una carpeta externa, verificar el SHA-256 del índice y
extraer allí, **no encima del proyecto vivo**:

```sh
sha256sum Lumen-3.102.16-respaldo-previo-limpieza.tar.gz
mkdir -p /tmp/lumen-recuperado
# El archivo previo contiene Lumen/, entregas/ y MANIFIESTO-SHA256.json.
tar -xzf Lumen-3.102.16-respaldo-previo-limpieza.tar.gz -C /tmp/lumen-recuperado
```

Verificar los miembros contra el manifiesto antes de usar evidencia recuperada.
Conservar el archivo y el índice remoto: un hash por sí solo no recupera bytes.
No regenerar pruebas históricas para rellenar ausencias ni actualizar hashes
con objeto de ocultar diferencias.

## Validación actual sin resultados dentro del proyecto

Desde la raíz; herramientas Rust/Python previamente instaladas:

```sh
export PYTHONDONTWRITEBYTECODE=1
export CARGO_TARGET_DIR=/tmp/lumen-target
python3 tests/gramatica/verificar.py --out /tmp/lumen-resultados
python3 -m unittest discover -s tests/herramientas -p 'test_workspace_limpio.py' -v
python3 scripts/verificar_workspace_limpio.py
```

La guarda es **no destructiva**. Detecta carpetas generadas, logs/archivos/binarios
conocidos, pero no es un clasificador universal de cualquier artefacto posible.
Revisar los nuevos tipos de salida y respaldarlos antes de eliminarlos.
El resultado remoto de CI no se afirma por ejecutar estas órdenes localmente.

## Auditoría técnica 3.102.18

[**Carpeta de la auditoría en Drive**](https://drive.google.com/drive/folders/1pmb0BfbRta1iX94bw2urXlGZ-89AtmLh).

Archivos previstos para este cierre: `Lumen-3.102.18-fuentes.tar.gz`,
`Lumen-3.102.18-evidencia.tar.gz`, `Lumen-3.102.18-respaldos.json` y README
independiente para lectura. El índice externo registra los IDs, bytes, SHA-256,
MD5 y la comprobación remota de los archivos efectivamente subidos; consultar
ese índice, no inferir que una carpeta creada prueba una subida completa.

Fuentes y evidencia tienen manifiestos por miembro. La evidencia recoge pasadas
base/final, comandos y logs, resultados/sondas/casos generados e inventarios;
no intenta conservar target, toolchains o todos los ejecutables intermedios
reproducibles. Las restauraciones de prueba son locales; la lectura posterior
mediante Drive verifica tamaño/MD5 remoto, sin atribuir una descarga remota
completa que no se realizó. La limpieza se autoriza sólo tras esa verificación.
Los respaldos anteriores no se sobrescriben.

## Windows x64 3.102.18 / QA1

[Carpeta Windows y fuentes correspondientes](https://drive.google.com/drive/folders/1I8QpeXxVH9Z4w671qSgzUIUnfiiDFhc5).
La entrega separa `lumen.exe`, ZIP portable, fuentes, evidencia e índice de hashes
verificado. Los metadatos remotos se comprueban tras upload antes de retirar
cachés/targets/Wine. El proyecto fuente permanece sin compilados; sólo los
archivos descargables solicitados se conservan aparte en `Descargas/`.
El índice registra los archivos efectivamente subidos, no se infiere el respaldo
por la sola existencia de la carpeta. No se sobrescribe la auditoría anterior.
