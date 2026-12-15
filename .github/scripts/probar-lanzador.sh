#!/bin/sh
# Ensayo de los lanzadores del plugin (TASK-114, F2-12b; ADR F1-14, puntos 4
# y 5). POSIX sh: corre en los runners (Windows con el sh de Git).
#
# Uso: probar-lanzador.sh <dir-bin> <cli.lock> <version>
#
# - <dir-bin>: el binario del build (`tc2-<version>-<alias>[.exe]` y su
#   `.sha256`).
# - <cli.lock>: el de la release de ensayo, de `cargo xtask cli-lock` sobre el
#   SHA256SUMS de los 6 builds.
#
# Sirve la release en 127.0.0.1 (release-ensayo.sh) y, con un plugin de
# ensayo (todo plugin/ del repo y ese cli.lock) y una cache vacia en
# cada caso, comprueba:
# 1. C1: el primer uso baja el binario a cli/<version>/, `version --json` da
#    la version y el sha256 del build, no quedan temporales, y despues sin
#    servidor sigue funcionando con el codigo de salida de tc2. En Windows con
#    tc2.cmd (el camino frio va por tc2.ps1), tc2.ps1 y el sh de Git; en
#    macOS y Linux con el sh.
# 2. Hash alterado en cli.lock: sale con 3 y en la cache no queda nada.
# 3. D2: la status line con la cache vacia no descarga: sale con 3 y la
#    cache sigue vacia.
# 4. C2: sin servidor, cli.lock con un protocolo que el tc2 real no habla y
#    ese tc2 en el PATH (detras de la carpeta del lanzador, que se salta):
#    sale con 3 y el arreglo de `compatible`.
set -eu

if [ "$#" -ne 3 ]; then
  echo "Uso: $0 <dir-bin> <cli.lock> <version>" >&2
  exit 2
fi
bin_dir=$1
lock_bueno=$2
v=$3
PUERTO=8767
raiz=$(pwd)
tmp=$(mktemp -d)
unset TC2_BASE_URL XDG_CACHE_HOME || true

rojo() {
  echo "lanzador: ROJO: $1" >&2
  exit 1
}

case "$(uname -s)" in
  MINGW* | MSYS* | CYGWIN*) so=windows; exe=tc2.exe; lanzadores="cmd ps1 sh" ;;
  *) so=unix; exe=tc2; lanzadores="sh" ;;
esac

# lanzar <plugin> <cache> <sh|cmd|ps1> <argumentos...>: el lanzador del
# plugin con la cache en <cache> (XDG_CACHE_HOME o LOCALAPPDATA).
lanzar() {
  l_plugin=$1
  l_cache=$2
  l_tipo=$3
  shift 3
  if [ "$so" = windows ]; then
    l_win=$(cygpath -w "$l_cache")
    case $l_tipo in
      sh) LOCALAPPDATA="$l_win" sh "$l_plugin/bin/tc2" "$@" ;;
      cmd) LOCALAPPDATA="$l_win" cmd.exe //d //c "$(cygpath -w "$l_plugin/bin/tc2.cmd")" "$@" ;;
      ps1) LOCALAPPDATA="$l_win" powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass \
        -File "$(cygpath -w "$l_plugin/bin/tc2.ps1")" "$@" ;;
    esac
  else
    XDG_CACHE_HOME="$l_cache" sh "$l_plugin/bin/tc2" "$@"
  fi
}

# plugin_de <dir> <cli.lock>: un plugin de ensayo con la forma real, la que
# instala el marketplace (`git-subdir` con `path: plugin`, TASK-193a): todo
# plugin/ del repo, con su .claude-plugin/plugin.json, y ese cli.lock junto a
# bin/.
plugin_de() {
  mkdir -p "$1"
  cp -R "$raiz/plugin/." "$1/"
  cp "$2" "$1/cli.lock"
  [ -f "$1/.claude-plugin/plugin.json" ] || rojo "el plugin montado no tiene .claude-plugin/plugin.json"
  [ "$so" = windows ] || [ -x "$1/bin/tc2" ] || rojo "el plugin montado pierde el bit de ejecucion de bin/tc2"
}

# ficheros_en <cache>: los ficheros que hay en la cache (vacio si ninguno).
ficheros_en() {
  if [ -d "$1" ]; then find "$1" -type f; fi
}

fichero=$(cd "$bin_dir" && ls tc2-* | grep -v '\.sha256$')
alias_p12=${fichero#tc2-"$v"-}
alias_p12=${alias_p12%.exe}
suma=$(cut -d ' ' -f 1 "$bin_dir/$fichero.sha256")
echo "lanzador: $fichero ($alias_p12), sha256 $suma"

# --- La release en 127.0.0.1 (montaje comun: release-ensayo.sh) ------------
. "$(dirname "$0")/release-ensayo.sh"
ensayo_montar "$bin_dir" "$tmp/srv"
ensayo_servir "$tmp/srv" "$PUERTO" SHA256SUMS
servidor=$ENSAYO_SERVIDOR
trap 'kill "$servidor" 2>/dev/null || true' EXIT
url="http://127.0.0.1:$PUERTO"
# Nada escucha en el puerto 9: sin red.
sin_red="http://127.0.0.1:9"

plugin_de "$tmp/bueno" "$lock_bueno"

# --- 1. C1: el tc2 de cli.lock -----------------------------------------------
for l in $lanzadores; do
  cache="$tmp/cache-$l"
  salida=$(TC2_BASE_URL="$url" lanzar "$tmp/bueno" "$cache" "$l" version --json | tr -d '\r')
  case "$salida" in
    *"\"version\":\"$v\""*"\"sha256\":\"$suma\""*) ;;
    *) rojo "$l: version --json dio '$salida'" ;;
  esac
  [ -f "$cache/taskcodetwo/cli/$v/$exe" ] || rojo "$l: no esta cli/$v/$exe en la cache"
  restos=$(ficheros_en "$cache" | grep -v "/cli/$v/$exe\$" || true)
  [ -z "$restos" ] || rojo "$l: quedan en la cache: $restos"
  salida=$(TC2_BASE_URL="$sin_red" lanzar "$tmp/bueno" "$cache" "$l" version --json | tr -d '\r')
  case "$salida" in
    *"\"version\":\"$v\""*) ;;
    *) rojo "$l: sin servidor, version --json dio '$salida'" ;;
  esac
  codigo=0
  TC2_BASE_URL="$sin_red" lanzar "$tmp/bueno" "$cache" "$l" version de-mas >/dev/null 2>&1 || codigo=$?
  [ "$codigo" -eq 2 ] || rojo "$l: tc2 version de-mas salio con $codigo por el lanzador, se esperaba 2"
  echo "lanzador: VERDE: C1 $l (cli/$v/$exe, sin red despues, codigo de tc2)"
done
principal=${lanzadores%% *}

# --- 2. Hash alterado ----------------------------------------------------------
awk -v a="  $alias_p12:" '
  index($0, a) == 1 {
    i = index($0, "sha256: \"") + 9
    c = substr($0, i, 1)
    $0 = substr($0, 1, i - 1) (c == "0" ? "1" : "0") substr($0, i + 1)
  }
  { print }' "$lock_bueno" >"$tmp/malo.lock"
! cmp -s "$lock_bueno" "$tmp/malo.lock" || rojo "el cli.lock alterado es igual al bueno"
plugin_de "$tmp/malo" "$tmp/malo.lock"
cache="$tmp/cache-malo"
codigo=0
salida=$(TC2_BASE_URL="$url" lanzar "$tmp/malo" "$cache" "$principal" version 2>&1) || codigo=$?
echo "$salida"
[ "$codigo" -eq 3 ] || rojo "con el hash alterado salio con $codigo, se esperaba 3"
case "$salida" in
  *"no casa con cli.lock"*) ;;
  *) rojo "con el hash alterado fallo, pero no por el hash" ;;
esac
restos=$(ficheros_en "$cache")
[ -z "$restos" ] || rojo "con el hash alterado quedan en la cache: $restos"
echo "lanzador: VERDE: un hash que no casa no deja nada en la cache"

# --- 3. D2: la status line no descarga ---------------------------------------
cache="$tmp/cache-status"
codigo=0
salida=$(TC2_BASE_URL="$url" lanzar "$tmp/bueno" "$cache" "$principal" estado --stdin </dev/null 2>&1) || codigo=$?
echo "$salida"
[ "$codigo" -eq 3 ] || rojo "la status line sin cache salio con $codigo, se esperaba 3"
restos=$(ficheros_en "$cache")
[ -z "$restos" ] || rojo "la status line descargo: $restos"
echo "lanzador: VERDE: la status line no descarga"

# --- 4. C2: tc2 aparte con un protocolo incompatible -------------------------
sed 's/^protocolo: .*/protocolo: [99, 99]/' "$lock_bueno" >"$tmp/incompatible.lock"
! cmp -s "$lock_bueno" "$tmp/incompatible.lock" || rojo "el cli.lock incompatible es igual al bueno"
plugin_de "$tmp/incompatible" "$tmp/incompatible.lock"
mkdir -p "$tmp/aparte"
cp "$bin_dir/$fichero" "$tmp/aparte/$exe"
chmod 755 "$tmp/aparte/$exe"
for l in $lanzadores; do
  cache="$tmp/cache-c2-$l"
  codigo=0
  salida=$(PATH="$tmp/incompatible/bin:$tmp/aparte:$PATH" TC2_BASE_URL="$sin_red" \
    lanzar "$tmp/incompatible" "$cache" "$l" version 2>&1) || codigo=$?
  echo "$salida"
  [ "$codigo" -eq 3 ] || rojo "$l: con un tc2 incompatible salio con $codigo, se esperaba 3"
  case "$salida" in
    *"motivo=protocolo-incompatible arreglo=tc2%20actualizar%20--cli"*) ;;
    *) rojo "$l: con un tc2 incompatible no se ve el arreglo de compatible" ;;
  esac
  restos=$(ficheros_en "$cache")
  [ -z "$restos" ] || rojo "$l: sin red quedan en la cache: $restos"
  echo "lanzador: VERDE: C2 $l (protocolo incompatible, arreglo y codigo 3)"
done

kill "$servidor" 2>/dev/null || true
wait "$servidor" 2>/dev/null || true
rm -rf "$tmp"
echo "lanzador: VERDE: $so ($lanzadores)"
