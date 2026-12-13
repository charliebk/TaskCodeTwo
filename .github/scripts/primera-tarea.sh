#!/bin/sh
# Primera tarea en una maquina lo mas limpia posible (TASK-071a, F9-9a).
# POSIX sh: corre en los runners (Windows con el sh de Git).
#
# Uso: primera-tarea.sh <url> <TC2_VERSION> <sistema>
#
# - <url>: la release de ensayo servida en 127.0.0.1 con release-ensayo.sh
#   (install.sh, install.ps1, SHA256SUMS y el binario tc2-*).
# - <sistema>: el nombre que sale en la linea final (windows, macos, linux).
#
# Antes de medir, quita del PATH lo que una maquina limpia no trae (gh, node,
# npm) y falla si sigue ahi. Despues, por dos canales:
#
# - ejecutable: baja el binario, comprueba su hash con SHA256SUMS y arranca
#   `tc2 --version`; con un SHA256SUMS alterado no deja nada ejecutable.
# - linea: la linea de una sola orden (sh o PowerShell) con un HOME nuevo.
#
# Con el tc2 de la linea, la primera tarea en un repo nuevo con un remoto
# bare: `doctor`, `init`, `new` y `plan`. `plan` necesita una plataforma
# (GitHub o GitLab) y aqui no la hay (hallazgo N8 de la auditoria externa del
# 2026-12-13): se anota hasta donde llega, con su motivo, sin darlo por bueno
# ni por malo. El ciclo completo, con PR y aprobacion de una persona, lo mide
# el ensayo de docs/guia.md (TASK-071b).
#
# Ultima linea: `primera-tarea ok segundos=N sistema=S alcanzado=O tope=P
# motivo=M`. En rojo si algo de lo anterior falla o si pasa de LIMITE.
set -eu

[ "$#" -eq 3 ] || {
  echo "Uso: $0 <url> <TC2_VERSION> <sistema>" >&2
  exit 2
}
url=${1%/}
version=$2
sistema=$3
LIMITE=900
tmp=$(mktemp -d)
# TC2_NO_MODIFY_PATH se respeta: con 1 (ensayo en una maquina de verdad) la
# linea no toca el PATH del usuario; el runner lo deja sin poner.
unset TC2_INSTALL_DIR || true

rojo() {
  echo "primera-tarea: ROJO: $1" >&2
  exit 1
}

case "$(uname -s)" in
  MINGW* | MSYS* | CYGWIN*) so=windows ;;
  *) so=unix ;;
esac

# --- Entorno limpio ----------------------------------------------------------

limpio=""
viejo_ifs=$IFS
IFS=:
for d in $PATH; do
  quitar=no
  for h in gh gh.exe node node.exe npm npm.cmd; do
    [ -e "$d/$h" ] && quitar=si
  done
  [ "$quitar" = si ] && continue
  limpio="${limpio:+$limpio:}$d"
done
IFS=$viejo_ifs
PATH=$limpio
export PATH
for h in gh node npm; do
  if command -v "$h" >/dev/null 2>&1; then
    rojo "$h sigue en el PATH: $(command -v "$h")"
  fi
done
command -v git >/dev/null 2>&1 || rojo "sin git no hay primera tarea"
echo "primera-tarea: PATH sin gh, node ni npm; git $(git --version)"

# --- Canal ejecutable --------------------------------------------------------

bajar() { # <url> <destino>
  curl -fsSL "$1" -o "$2"
}

hash_de() { # <fichero>
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d' ' -f1
  else
    shasum -a 256 "$1" | cut -d' ' -f1
  fi
}

bajar "$url/SHA256SUMS" "$tmp/SHA256SUMS"
binario=$(awk '{print $2}' "$tmp/SHA256SUMS" | sed 's/^\*//' | head -n 1)
[ -n "$binario" ] || rojo "SHA256SUMS no nombra ningun binario"
ejecutable() { # <SHA256SUMS> <dir>
  mkdir -p "$2"
  bajar "$url/$binario" "$2/$binario"
  esperado=$(awk -v b="$binario" '{n = $2; sub(/^\*/, "", n)} n == b {print $1}' "$1")
  if [ "$(hash_de "$2/$binario")" != "$esperado" ]; then
    rm -f "$2/$binario"
    return 1
  fi
  chmod +x "$2/$binario"
}
inicio=$(date +%s)
ejecutable "$tmp/SHA256SUMS" "$tmp/exe" || rojo "el hash del binario no casa con SHA256SUMS"
salida=$("$tmp/exe/$binario" --version | tr -d '\r')
[ "$salida" = "tc2 $version" ] || rojo "el ejecutable dice '$salida', no 'tc2 $version'"
echo "primera-tarea: canal=ejecutable ok segundos=$(($(date +%s) - inicio)) binario=$binario"

awk '{ c = substr($1, 1, 1); print (c == "0" ? "1" : "0") substr($1, 2) "  " $2 }' \
  "$tmp/SHA256SUMS" >"$tmp/SHA256SUMS.malo"
if ejecutable "$tmp/SHA256SUMS.malo" "$tmp/exe-malo"; then
  rojo "con un SHA256SUMS alterado el binario quedo ejecutable"
fi
[ ! -e "$tmp/exe-malo/$binario" ] || rojo "con un SHA256SUMS alterado el binario quedo en disco"
echo "primera-tarea: canal=ejecutable con hash alterado: no queda nada"

# --- Canal linea y primera tarea ---------------------------------------------

export TC2_BASE_URL="$url"
export TC2_VERSION="$version"
inicio=$(date +%s)
if [ "$so" = windows ]; then
  powershell.exe -NoProfile -ExecutionPolicy Bypass -Command "irm '$url/install.ps1' | iex"
  tc2="$(cygpath -u "$LOCALAPPDATA")/taskcodetwo/bin/tc2.exe"
else
  mkdir -p "$tmp/home"
  curl -fsSL "$url/install.sh" | HOME="$tmp/home" SHELL=/bin/sh sh
  tc2="$tmp/home/.local/bin/tc2"
fi
unset TC2_BASE_URL TC2_VERSION
[ -x "$tc2" ] || rojo "la linea no dejo $tc2"
salida=$("$tc2" --version | tr -d '\r')
[ "$salida" = "tc2 $version" ] || rojo "tras la linea, tc2 dice '$salida'"
echo "primera-tarea: canal=linea ok segundos=$(($(date +%s) - inicio))"

git init -q --bare -b develop "$tmp/remoto.git"
git clone -q "$tmp/remoto.git" "$tmp/repo" 2>/dev/null
cd "$tmp/repo"
git config user.email primera-tarea@example.invalid
git config user.name primera-tarea
git commit -q --allow-empty -m raiz
git push -q origin HEAD:develop

alcanzado=linea
tope=""
motivo=""
paso() { # <nombre> <orden...>: la corre; si falla, deja tope y motivo
  nombre=$1
  shift
  if "$@" >"$tmp/salida" 2>&1; then
    tr -d '\r' <"$tmp/salida" | tail -n 3
    alcanzado=$nombre
    return 0
  fi
  tr -d '\r' <"$tmp/salida" | tail -n 3
  tope=$nombre
  motivo=$(tr -d '\r' <"$tmp/salida" | sed -n 's/.* motivo=\([^ ]*\).*/\1/p' | head -n 1)
  return 1
}
# doctor antes de init avisa de lo que falta: se muestra, no corta.
"$tc2" doctor 2>&1 | tr -d '\r' | tail -n 3 || true
paso init "$tc2" init &&
  paso new "$tc2" new "Primera tarea" --objetivo "Probar la instalacion" --criterio "Hecho" &&
  paso plan "$tc2" plan TASK-001 || true

segundos=$(($(date +%s) - inicio))
[ "$alcanzado" = new ] || [ "$alcanzado" = plan ] ||
  rojo "la primera tarea no llego a new (alcanzado=$alcanzado tope=$tope motivo=$motivo)"
[ "$segundos" -le "$LIMITE" ] || rojo "la primera tarea tardo $segundos s (limite $LIMITE)"
echo "primera-tarea ok segundos=$segundos sistema=$sistema alcanzado=$alcanzado tope=${tope:-ninguno} motivo=${motivo:-ninguno}"
