#!/usr/bin/env bash
# Actualiza los submódulos de integraciones a la última rama configurada en .gitmodules.
# No modifica los submódulos anidados de cada integración.
# Uso: ./scripts/common/update-integrations.sh
set -euo pipefail

source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/script-common.sh"
cd "$ROOT"

mapfile -t SUBMODULE_ENTRIES < <(
    git config -f .gitmodules --get-regexp '^submodule\..*\.path$' \
        | awk '{ print $1 "\t" $2 }'
)
[ "${#SUBMODULE_ENTRIES[@]}" -gt 0 ] || fail "No hay submódulos configurados en .gitmodules."

for entry in "${SUBMODULE_ENTRIES[@]}"; do
    key="${entry%%$'\t'*}"
    path="${entry#*$'\t'}"
    name="${key#submodule.}"
    name="${name%.path}"
    branch="$(git config -f .gitmodules --get "submodule.${name}.branch" || true)"
    [ -n "$branch" ] || fail "Falta submodule.${name}.branch en .gitmodules."

    echo "==> ${path}: origin/${branch}"
    if [ ! -e "${path}/.git" ]; then
        git submodule update --init --remote -- "$path"
    fi
    if [ -n "$(git -C "$path" status --porcelain)" ]; then
        fail "${path} tiene cambios sin confirmar; guárdalos o descártalos antes de actualizar."
    fi

    git -C "$path" fetch --prune origin "+refs/heads/${branch}:refs/remotes/origin/${branch}"

    current_branch="$(git -C "$path" symbolic-ref --quiet --short HEAD || true)"
    if [ -z "$current_branch" ] || [ "$current_branch" != "$branch" ]; then
        if git -C "$path" rev-parse --verify --quiet HEAD >/dev/null; then
            if ! git -C "$path" merge-base --is-ancestor HEAD "origin/${branch}"; then
                head_short="$(git -C "$path" rev-parse --short HEAD)"
                fail "${path}: HEAD (${head_short}) no está en origin/${branch}. Créale una rama o publícalo antes de cambiar a ${branch}."
            fi
        fi
        if git -C "$path" show-ref --verify --quiet "refs/heads/${branch}"; then
            git -C "$path" switch "$branch"
        else
            git -C "$path" switch --create "$branch" --track "origin/${branch}"
        fi
    fi

    git -C "$path" branch --set-upstream-to="origin/${branch}" "$branch" >/dev/null
    git -C "$path" merge --ff-only "origin/${branch}"
done

echo ""
echo "OK. Integraciones actualizadas a la última rama configurada."
