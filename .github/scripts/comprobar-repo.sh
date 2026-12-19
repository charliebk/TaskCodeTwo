#!/usr/bin/env bash
# CI minima de TaskCodeTwo (TASK-001, F1-0).
#
# Comprueba los enlaces relativos de la documentacion. Sale con codigo
# distinto de 0 y una linea por fallo.
#
# Uso: .github/scripts/comprobar-repo.sh [raiz-del-repo]
#
# Las comprobaciones de tareas/ (carpetas de estado, frontmatter y
# dependencias) se retiraron en TASK-040a, como manda el ADR F1-1: con la
# 2.0 las tareas viven en su rama de estado y las valida tc2.

set -u

raiz="${1:-.}"
cd "$raiz" || { echo "ERROR: no existe la raiz $raiz"; exit 2; }

fallos=0
fallo() {
  echo "FALLO: $*"
  fallos=$((fallos + 1))
}

# --- enlaces relativos de la documentacion ------------------------------

nenlaces=0
comprobar_enlaces() {
  local md="$1" base linea resto destino ruta en_codigo=0
  base="${md%/*}"
  [[ "$base" == "$md" ]] && base="."
  while IFS= read -r linea || [[ -n "$linea" ]]; do
    linea="${linea%$'\r'}"
    if [[ "$linea" =~ ^[[:space:]]*(\`\`\`|~~~) ]]; then
      en_codigo=$((1 - en_codigo))
      continue
    fi
    (( en_codigo )) && continue
    resto="$linea"
    while [[ "$resto" =~ \]\(([^\)[:space:]]+)(\ \"[^\"]*\")?\) ]]; do
      destino="${BASH_REMATCH[1]}"
      resto="${resto#*"${BASH_REMATCH[0]}"}"
      case "$destino" in
        http://*|https://*|mailto:*|\#*) continue ;;
      esac
      ruta="${destino%%#*}"
      ruta="${ruta%%:[0-9]*}"   # file.md:42 (enlace a linea)
      [[ -z "$ruta" ]] && continue
      nenlaces=$((nenlaces + 1))
      if [[ "$ruta" == /* ]]; then
        [[ -e ".$ruta" ]] || fallo "$md: enlace roto $destino"
      else
        [[ -e "$base/$ruta" ]] || fallo "$md: enlace roto $destino"
      fi
    done
  done < "$md"
}

docs_md=(README.md CLAUDE.md)
while IFS= read -r -d '' f; do docs_md+=("${f#./}"); done < <(find ./docs -name '*.md' -print0 2>/dev/null)
for md in "${docs_md[@]}"; do
  [[ -f "$md" ]] && comprobar_enlaces "$md"
done

# --- resumen ---------------------------------------------------------------

echo "Enlaces relativos: $nenlaces; fallos: $fallos"
(( fallos == 0 ))
