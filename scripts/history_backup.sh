#!/usr/bin/env bash
# Copia de seguridad manual del historial de git.
# Uso:  scripts/history_backup.sh ["mensaje"]
# Crea tag local backup/manual-YYYYMMDD-HHMM y lo pushea.
# Correr ANTES de cualquier filter-branch, rebase o force-push.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

MSG="${1:-Manual history backup}"
TAG="backup/manual-$(date -u +%Y%m%d-%H%M)"
N=$(git rev-list --count HEAD)
MIN=100

if [ "$N" -lt "$MIN" ]; then
  echo "ERROR: HEAD solo tiene $N commits (< $MIN). No se respalda historia truncada." >&2
  exit 1
fi

ROOT=$(git rev-list --max-parents=0 HEAD | head -1)
ROOT_DATE=$(git log -1 --format=%ad --date=short "$ROOT")
if [ "$ROOT_DATE" \> "2026-08-01" ]; then
  echo "ERROR: raíz sospechosamente reciente ($ROOT_DATE)." >&2
  exit 1
fi

if git rev-parse -q --verify "refs/tags/$TAG" >/dev/null; then
  echo "Tag $TAG ya existe."
else
  git tag -a "$TAG" -m "$MSG @ $(git rev-parse --short HEAD) commits=$N root=$ROOT_DATE"
  echo "Tag local creado: $TAG (commits=$N root=$ROOT_DATE)"
fi

# Rama espejo inmutable
git branch -f backup/full-history HEAD

if git remote get-url origin >/dev/null 2>&1; then
  export GIT_SSH_COMMAND="${GIT_SSH_COMMAND:-ssh -i ${LUMEN_DEPLOY_KEY:-$HOME/lumen_deploy_key_new} -o BatchMode=yes -o StrictHostKeyChecking=accept-new}"
  git push origin "refs/tags/$TAG"
  git push origin "refs/heads/backup/full-history" --force
  echo "Push OK → origin ($TAG + backup/full-history)"
else
  echo "Sin remote — solo local."
fi

echo "Listo. Para restaurar: git checkout $TAG  (o backup/full-history)"
