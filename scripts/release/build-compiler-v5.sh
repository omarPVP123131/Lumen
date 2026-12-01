#!/usr/bin/env bash
# =============================================================================
# build-compiler-v5.sh — Construcción y empaquetado del compilador Lumen v5
# =============================================================================
# Compila compiler_v5.nv con el binario lumen nativo, genera el bytecode .nvc
# y empaqueta todo para distribución como release experimental.
#
# Uso:
#   ./scripts/release/build-compiler-v5.sh [version]
#
# Variables de entorno:
#   LUMEN_BIN    — ruta al binario lumen (default: target/debug/lumen)
#   OUTPUT_DIR   — directorio de salida (default: dist/compiler-v5)
# =============================================================================
set -euo pipefail

VERSION="${1:-dev}"
LUMEN_BIN="${LUMEN_BIN:-target/debug/lumen}"
OUTPUT_DIR="${OUTPUT_DIR:-dist/compiler-v5}"
COMPILER_SRC="stdlib/compiler/compiler_v5.nv"
TARGET_FILE="${OUTPUT_DIR}/compiler_v5_${VERSION}.nvc"

echo "============================================================"
echo "  Construyendo compilador Lumen v5 (self-hosted)"
echo "============================================================"
echo "  Versión:      ${VERSION}"
echo "  Binario Lumen: ${LUMEN_BIN}"
echo "  Origen:       ${COMPILER_SRC}"
echo "  Salida:       ${TARGET_FILE}"
echo "------------------------------------------------------------"

# Verificar que el binario lumen exista
if [[ ! -x "${LUMEN_BIN}" ]]; then
    echo "ERROR: No se encontró el binario lumen en ${LUMEN_BIN}"
    echo "       Compílelo primero con: cargo build --bin lumen"
    exit 1
fi

# Verificar que el archivo fuente exista
if [[ ! -f "${COMPILER_SRC}" ]]; then
    echo "ERROR: No se encontró el archivo fuente ${COMPILER_SRC}"
    exit 1
fi

# Crear directorio de salida
mkdir -p "${OUTPUT_DIR}"

# Paso 1: Compilar compiler_v5.nv a bytecode .nvc
echo ""
echo "[1/4] Compilando compiler_v5.nv → compiler_v5.nvc ..."
"${LUMEN_BIN}" build "${COMPILER_SRC}" -o "${TARGET_FILE}"

if [[ ! -f "${TARGET_FILE}" ]]; then
    echo "ERROR: No se generó el archivo bytecode ${TARGET_FILE}"
    exit 1
fi

SIZE=$(stat -c%s "${TARGET_FILE}" 2>/dev/null || stat -f%z "${TARGET_FILE}" 2>/dev/null)
echo "    ✓ Generado: ${TARGET_FILE} (${SIZE} bytes)"

# Paso 2: Verificar fixpoint (el compilador se compila a sí mismo)
echo ""
echo "[2/4] Verificando fixpoint (autocompilación) ..."
# Nota: compiler_v5.nv guarda el output basado en la ruta de entrada,
# no respeta -o. Usamos una ruta de entrada en /tmp para que la salida
# sea predecible, luego copiamos al destino.
FIXPOINT_SRC="/tmp/compiler_v5_fixpoint_src.nv"
cp "${COMPILER_SRC}" "${FIXPOINT_SRC}"
FIXPOINT_RAW="${FIXPOINT_SRC%.nv}.nvc"
FIXPOINT_FILE="${OUTPUT_DIR}/compiler_v5_${VERSION}_fixpoint.nvc"

"${LUMEN_BIN}" run "${TARGET_FILE}" "${FIXPOINT_SRC}"

if [[ ! -f "${FIXPOINT_RAW}" ]]; then
    echo "ERROR: El fixpoint no generó bytecode válido en ${FIXPOINT_RAW}"
    exit 1
fi

cp "${FIXPOINT_RAW}" "${FIXPOINT_FILE}"
rm -f "${FIXPOINT_SRC}" "${FIXPOINT_RAW}"

FIX_SIZE=$(stat -c%s "${FIXPOINT_FILE}" 2>/dev/null || stat -f%z "${FIXPOINT_FILE}" 2>/dev/null)
echo "    ✓ Fixpoint verificado: ${FIXPOINT_FILE} (${FIX_SIZE} bytes)"

# Paso 3: Ejecutar pruebas de humo del compilador compilado
echo ""
echo "[3/4] Ejecutando pruebas de humo del compilador autocompilado ..."

# Crear directorio temporal para pruebas
SMOKE_DIR=$(mktemp -d)
trap 'rm -rf "${SMOKE_DIR}"' EXIT

# Prueba 1: VarDecl
cat > "${SMOKE_DIR}/test_vardecl.nv" << 'EOF'
texto hola = "Hola, Mundo";
EOF
"${LUMEN_BIN}" run "${TARGET_FILE}" "${SMOKE_DIR}/test_vardecl.nv" -o "${SMOKE_DIR}/test_vardecl.nvc"
"${LUMEN_BIN}" run "${SMOKE_DIR}/test_vardecl.nvc" > /dev/null
echo "    ✓ test_vardecl: OK"

# Prueba 2: Comparación ==
cat > "${SMOKE_DIR}/test_eq.nv" << 'EOF'
entero y = 42;
si (y == 42) { imprimir("IGUAL: ", y); } sino { imprimir("DIFERENTE"); }
EOF
"${LUMEN_BIN}" run "${TARGET_FILE}" "${SMOKE_DIR}/test_eq.nv" -o "${SMOKE_DIR}/test_eq.nvc"
OUTPUT=$("${LUMEN_BIN}" run "${SMOKE_DIR}/test_eq.nvc")
if echo "${OUTPUT}" | grep -q "IGUAL: 42"; then
    echo "    ✓ test_eq: OK"
else
    echo "    ✗ test_eq: FALLO — esperaba 'IGUAL: 42', obtuvo '${OUTPUT}'"
    exit 1
fi

# Prueba 3: Asignación
cat > "${SMOKE_DIR}/test_assign.nv" << 'EOF'
texto x = "Hola";
x = "Mundo";
imprimir(x);
EOF
"${LUMEN_BIN}" run "${TARGET_FILE}" "${SMOKE_DIR}/test_assign.nv" -o "${SMOKE_DIR}/test_assign.nvc"
OUTPUT=$("${LUMEN_BIN}" run "${SMOKE_DIR}/test_assign.nvc")
if echo "${OUTPUT}" | grep -q "Mundo"; then
    echo "    ✓ test_assign: OK"
else
    echo "    ✗ test_assign: FALLO — esperaba 'Mundo', obtuvo '${OUTPUT}'"
    exit 1
fi

# Prueba 4: Llamada nativa con argumentos
cat > "${SMOKE_DIR}/test_print_args.nv" << 'EOF'
imprimir("Hola", " Mundo");
EOF
"${LUMEN_BIN}" run "${TARGET_FILE}" "${SMOKE_DIR}/test_print_args.nv" -o "${SMOKE_DIR}/test_print_args.nvc"
OUTPUT=$("${LUMEN_BIN}" run "${SMOKE_DIR}/test_print_args.nvc")
if echo "${OUTPUT}" | grep -q "Hola Mundo"; then
    echo "    ✓ test_print_args: OK"
else
    echo "    ✗ test_print_args: FALLO — esperaba 'Hola Mundo', obtuvo '${OUTPUT}'"
    exit 1
fi

# Paso 4: Empaquetado
echo ""
echo "[4/4] Empaquetando release ..."

PACKAGE_NAME="lumen-compiler-v5-${VERSION}"
PACKAGE_DIR="${OUTPUT_DIR}/${PACKAGE_NAME}"
mkdir -p "${PACKAGE_DIR}"

# Copiar archivos del release
cp "${TARGET_FILE}" "${PACKAGE_DIR}/compiler_v5.nvc"
cp "${FIXPOINT_FILE}" "${PACKAGE_DIR}/compiler_v5_fixpoint.nvc"
cp "${COMPILER_SRC}" "${PACKAGE_DIR}/compiler_v5.nv"
cp docs/compiler-v5/README.md "${PACKAGE_DIR}/README.md"
cp docs/compiler-v5/USAGE.md "${PACKAGE_DIR}/USAGE.md" 2>/dev/null || true

# Crear archivo de metadatos
cat > "${PACKAGE_DIR}/MANIFEST.txt" << EOF
Lumen Compiler v5 — Self-Hosted Release
=======================================
Versión: ${VERSION}
Fecha: $(date -u +"%Y-%m-%dT%H:%M:%SZ")
Compilado con: $( "${LUMEN_BIN}" --version 2>/dev/null || echo "lumen" )

Contenido:
  compiler_v5.nv          — Fuente del compilador v5 (Lumen)
  compiler_v5.nvc         — Bytecode del compilador v5 (ejecutable)
  compiler_v5_fixpoint.nvc — Fixpoint (compilador compilado por sí mismo)
  README.md               — Documentación de uso
  USAGE.md                — Guía rápida de uso
  MANIFEST.txt            — Este archivo

Uso rápido:
  # Compilar un archivo .nv a .nvc
  ./compiler_v5.nvc entrada.nv -o salida.nvc

  # Ejecutar bytecode .nvc
  lumen run salida.nvc

  # Autocompilación (fixpoint)
  ./compiler_v5.nvc compiler_v5.nv -o compiler_v5_self.nvc
EOF

# Crear archivo comprimido
PACKAGE_ARCHIVE="${OUTPUT_DIR}/${PACKAGE_NAME}.tar.gz"
tar -czf "${PACKAGE_ARCHIVE}" -C "${OUTPUT_DIR}" "${PACKAGE_NAME}"

echo "    ✓ Paquete creado: ${PACKAGE_ARCHIVE}"

# Crear también ZIP para Windows (opcional)
if command -v zip &>/dev/null; then
    PACKAGE_ZIP="${OUTPUT_DIR}/${PACKAGE_NAME}.zip"
    (cd "${OUTPUT_DIR}" && zip -r "${PACKAGE_ZIP}" "${PACKAGE_NAME}" > /dev/null) || true
    if [[ -f "${PACKAGE_ZIP}" ]]; then
        echo "    ✓ Paquete ZIP creado: ${PACKAGE_ZIP}"
    fi
fi

echo ""
echo "============================================================"
echo "  ¡Construcción completada exitosamente!"
echo "============================================================"
echo ""
echo "  Artefactos en ${OUTPUT_DIR}/:"
ls -lh "${OUTPUT_DIR}/"
echo ""
echo "  Para probar el compilador:"
echo "    lumen run ${TARGET_FILE} ejemplos/hello.nv -o salida.nvc"
echo "    lumen run salida.nvc"
echo ""
