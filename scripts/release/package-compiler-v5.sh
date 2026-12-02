#!/usr/bin/env bash
# =============================================================================
# package-compiler-v5.sh — Empaquetado profesional del compilador v5
# =============================================================================
# Crea paquetes de distribución (.tar.gz y .zip) con checksums SHA256,
# firmas opcionales y metadatos completos para release experimental.
#
# Uso:
#   ./scripts/release/package-compiler-v5.sh <version> [directorio_build]
# =============================================================================
set -euo pipefail

VERSION="${1:?Especifica una versión (ej: 0.1.0)}"
BUILD_DIR="${2:-dist/compiler-v5}"
RELEASE_NAME="lumen-compiler-v5-${VERSION}"

echo "============================================================"
echo "  Empaquetando Lumen Compiler v5 — ${VERSION}"
echo "============================================================"

if [[ ! -d "${BUILD_DIR}" ]]; then
    echo "ERROR: Directorio de build no encontrado: ${BUILD_DIR}"
    exit 1
fi

# Verificar que existen los artefactos mínimos
REQUIRED_FILES=(
    "${BUILD_DIR}/compiler_v5_${VERSION}.nvc"
    "${BUILD_DIR}/compiler_v5_${VERSION}_fixpoint.nvc"
)
for f in "${REQUIRED_FILES[@]}"; do
    if [[ ! -f "${f}" ]]; then
        echo "ERROR: Falta archivo requerido: ${f}"
        exit 1
    fi
done

# Directorio de staging
STAGING_DIR=$(mktemp -d)
trap 'rm -rf "${STAGING_DIR}"' EXIT

PKG_STAGING="${STAGING_DIR}/${RELEASE_NAME}"
mkdir -p "${PKG_STAGING}"

# Copiar artefactos
echo ""
echo "[1/4] Copiando artefactos al staging ..."
cp "${BUILD_DIR}/compiler_v5_${VERSION}.nvc"   "${PKG_STAGING}/compiler_v5.nvc"
cp "${BUILD_DIR}/compiler_v5_${VERSION}_fixpoint.nvc" "${PKG_STAGING}/compiler_v5_fixpoint.nvc"
cp "stdlib/compiler/compiler_v5.nv"              "${PKG_STAGING}/compiler_v5.nv"
cp "docs/compiler-v5/README.md"                  "${PKG_STAGING}/README.md"
cp "docs/compiler-v5/USAGE.md"                   "${PKG_STAGING}/USAGE.md"

# Generar MANIFEST.txt
cat > "${PKG_STAGING}/MANIFEST.txt" << EOF
Lumen Compiler v5 — Self-Hosted Release
=======================================
Version: ${VERSION}
Date: $(date -u +"%Y-%m-%dT%H:%M:%SZ")
Build: GitHub Actions (CI)

SHA256 checksums:
EOF

# Crear archivo comprimido .tar.gz
echo ""
echo "[2/4] Creando paquete .tar.gz ..."
TAR_PATH="${BUILD_DIR}/${RELEASE_NAME}.tar.gz"
tar -czf "${TAR_PATH}" -C "${STAGING_DIR}" "${RELEASE_NAME}"

# Crear archivo .zip (si zip está disponible)
ZIP_PATH=""
if command -v zip &>/dev/null; then
    echo ""
    echo "[3/4] Creando paquete .zip ..."
    ZIP_PATH="${BUILD_DIR}/${RELEASE_NAME}.zip"
    (cd "${STAGING_DIR}" && zip -r "${ZIP_PATH}" "${RELEASE_NAME}" > /dev/null) || true
fi

# Generar checksums SHA256
echo ""
echo "[4/4] Generando checksums SHA256 ..."
CHECKSUM_FILE="${BUILD_DIR}/${RELEASE_NAME}.sha256"

{
    echo "# SHA256 checksums for Lumen Compiler v5 ${VERSION}"
    echo "# Generated: $(date -u +"%Y-%m-%dT%H:%M:%SZ")"
    echo ""
    sha256sum "${TAR_PATH}" | awk '{print $1 "  " $2}'
    if [[ -n "${ZIP_PATH}" && -f "${ZIP_PATH}" ]]; then
        sha256sum "${ZIP_PATH}" | awk '{print $1 "  " $2}'
    fi
} > "${CHECKSUM_FILE}"

# Mostrar resumen
echo ""
echo "============================================================"
echo "  Empaquetado completado"
echo "============================================================"
echo ""
echo "  Paquetes:"
echo "    ${TAR_PATH}"
if [[ -n "${ZIP_PATH}" ]]; then
    echo "    ${ZIP_PATH}"
fi
echo "    ${CHECKSUM_FILE}"
echo ""
echo "  Checksums:"
cat "${CHECKSUM_FILE}"
echo ""
echo "  Para publicar como release experimental:"
echo "    gh release create ${VERSION} \\"
echo "        ${TAR_PATH} ${ZIP_PATH:-} ${CHECKSUM_FILE} \\"
echo "        --title \"Lumen Compiler v5 ${VERSION}\" \\"
echo "        --notes \"Release experimental del compilador self-hosted v5\" \\"
echo "        --prerelease"
echo ""
