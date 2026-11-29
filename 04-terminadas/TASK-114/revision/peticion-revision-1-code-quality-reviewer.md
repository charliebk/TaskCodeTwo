# Peticion de revision — TASK-114 (ronda 1)

- Tarea: TASK-114 — F2-12b Lanzador del plugin que fija la version del CLI
- Rama revisada: feature/task-114-f2-12b-lanzador-del-plugin-que-fija-la-v
- Rama base: develop
- Commit revisado (HEAD): 68c163bd8a991a72c346bd3d964eabdfea5797d2
- Fecha: 2026-11-29
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-114 (criterios de aceptacion y plan)
- Alcance: completa (motivo: primera ronda de revision)

## Instrucciones para el agente revisor

Eres un revisor INDEPENDIENTE del agente que implemento. Tu trabajo es
reproducir empiricamente, no leer el diff y opinar: clona el repo a un
directorio temporal, corre la suite tu mismo (salvo que esta
peticion ya traiga la verificacion de la ronda en verde para el commit revisado;
entonces vale ese resultado) y construye el caso que
rompe el codigo antes de reportarlo. Clasifica cada hallazgo como
CRITICO (perdida de datos, corrupcion de estado, el comando hace lo
contrario de lo que dice), IMPORTANTE (comportamiento incorrecto en un
caso real, no de borde) o MENOR (todo lo demas). Un "sin hallazgos"
explicito tambien vale; inventar hallazgos, no. Vuelca tu salida en el
informe de esta ronda (informe-revision-1-code-quality-reviewer.md), sin borrar la
peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-114/tarea.md
- tareas/03-en-revision/TASK-114/planificacion/
- .gitattributes
- .github/scripts/probar-lanzador.sh
- .github/workflows/release.yml
- instalar/install.ps1
- instalar/install.sh
- plugin/bin/tc2
- plugin/bin/tc2.cmd
- plugin/bin/tc2.ps1

## Commits a revisar (git log develop..HEAD)

````
68c163b chore(TASK-114): resultado y autorrevision
3a3c235 feat(TASK-114): git_en_fija_locale_y_prompt con un echo por variable
1ff571e feat(TASK-114): git_en_fija_locale_y_prompt con printf, que en macOS printenv solo admite un nombre
1b0401c feat(TASK-114): dos tests previos que fallaban en la CI de Linux y macOS
0819840 feat(TASK-114): http_mock fuera de mod tests en github.rs para cargo fmt en Linux y macOS
164c25d feat(TASK-114): toolsaweb fuera de mod tests para que cargo fmt la encuentre en Linux y macOS
9c754ca feat(TASK-114): job lanzador-ensayo en release.yml para Windows, macOS y Linux
237a879 feat(TASK-114): tests de xtask de los lanzadores del plugin
14efe17 feat(TASK-114): lanzadores tc2.cmd y tc2.ps1 del plugin para Windows
3e66107 feat(TASK-114): lanzador sh del plugin que ejecuta el tc2 de cli.lock
7ce8d19 feat(TASK-114): la regla de TC2_BASE_URL de los instaladores en una funcion
57d68a6 feat(TASK-114): los instaladores fallan si el sha256 no son 64 hex
2bc6bd5 feat(TASK-114): compatible da el arreglo segun la direccion y quien gestiona tc2 (D1)
7605c81 chore(TASK-114): tarea en curso
````

## Diff de tu dominio (8 fichero(s) de 20; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/.gitattributes b/.gitattributes
index b86c088..4c029b1 100644
--- a/.gitattributes
+++ b/.gitattributes
@@ -17,3 +17,10 @@ docs/mediciones/** -text
 # Salidas de referencia del ROADMAP (TASK-031): mezclan CRLF (zona manual)
 # y LF (lo generado) y se comparan byte a byte.
 crates/tc2/tests/fixtures/roadmap/** -text
+# Lanzadores del plugin (TASK-114): `bin/tc2` lo ejecuta su shebang y no
+# admite \r; `tc2.cmd` lo lee cmd.exe, que quiere CRLF (en .gitattributes
+# gana la ultima regla). Los .ps1, LF: xtask compara byte a byte las
+# funciones que `tc2.ps1` copia de `install.ps1`.
+*.ps1 text eol=lf
+plugin/bin/* text eol=lf
+plugin/bin/*.cmd text eol=crlf
diff --git a/.github/scripts/probar-lanzador.sh b/.github/scripts/probar-lanzador.sh
new file mode 100755
index 0000000..8938c33
--- /dev/null
+++ b/.github/scripts/probar-lanzador.sh
@@ -0,0 +1,182 @@
+#!/bin/sh
+# Ensayo de los lanzadores del plugin (TASK-114, F2-12b; ADR F1-14, puntos 4
+# y 5). POSIX sh: corre en los runners (Windows con el sh de Git).
+#
+# Uso: probar-lanzador.sh <dir-bin> <cli.lock> <version>
+#
+# - <dir-bin>: el binario del build (`tc2-<version>-<alias>[.exe]` y su
+#   `.sha256`).
+# - <cli.lock>: el de la release de ensayo, de `cargo xtask cli-lock` sobre el
+#   SHA256SUMS de los 6 builds.
+#
+# Sirve la release en 127.0.0.1 (release-ensayo.sh) y, con un plugin de
+# ensayo (los lanzadores de plugin/bin y ese cli.lock) y una cache vacia en
+# cada caso, comprueba:
+# 1. C1: el primer uso baja el binario a cli/<version>/, `version --json` da
+#    la version y el sha256 del build, no quedan temporales, y despues sin
+#    servidor sigue funcionando con el codigo de salida de tc2. En Windows con
+#    tc2.cmd (el camino frio va por tc2.ps1), tc2.ps1 y el sh de Git; en
+#    macOS y Linux con el sh.
+# 2. Hash alterado en cli.lock: sale con 3 y en la cache no queda nada.
+# 3. D2: la status line con la cache vacia no descarga: sale con 3 y la
+#    cache sigue vacia.
+# 4. C2: sin servidor, cli.lock con un protocolo que el tc2 real no habla y
+#    ese tc2 en el PATH (detras de la carpeta del lanzador, que se salta):
+#    sale con 3 y el arreglo de `compatible`.
+set -eu
+
+if [ "$#" -ne 3 ]; then
+  echo "Uso: $0 <dir-bin> <cli.lock> <version>" >&2
+  exit 2
+fi
+bin_dir=$1
+lock_bueno=$2
+v=$3
+PUERTO=8767
+raiz=$(pwd)
+tmp=$(mktemp -d)
+unset TC2_BASE_URL XDG_CACHE_HOME || true
+
+rojo() {
+  echo "lanzador: ROJO: $1" >&2
+  exit 1
+}
+
+case "$(uname -s)" in
+  MINGW* | MSYS* | CYGWIN*) so=windows; exe=tc2.exe; lanzadores="cmd ps1 sh" ;;
+  *) so=unix; exe=tc2; lanzadores="sh" ;;
+esac
+
+# lanzar <plugin> <cache> <sh|cmd|ps1> <argumentos...>: el lanzador del
+# plugin con la cache en <cache> (XDG_CACHE_HOME o LOCALAPPDATA).
+lanzar() {
+  l_plugin=$1
+  l_cache=$2
+  l_tipo=$3
+  shift 3
+  if [ "$so" = windows ]; then
+    l_win=$(cygpath -w "$l_cache")
+    case $l_tipo in
+      sh) LOCALAPPDATA="$l_win" sh "$l_plugin/bin/tc2" "$@" ;;
+      cmd) LOCALAPPDATA="$l_win" cmd.exe //d //c "$(cygpath -w "$l_plugin/bin/tc2.cmd")" "$@" ;;
+      ps1) LOCALAPPDATA="$l_win" powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass \
+        -File "$(cygpath -w "$l_plugin/bin/tc2.ps1")" "$@" ;;
+    esac
+  else
+    XDG_CACHE_HOME="$l_cache" sh "$l_plugin/bin/tc2" "$@"
+  fi
+}
+
+# plugin_de <dir> <cli.lock>: un plugin de ensayo con los lanzadores del repo.
+plugin_de() {
+  mkdir -p "$1"
+  cp -R "$raiz/plugin/bin" "$1/"
+  cp "$2" "$1/cli.lock"
+}
+
+# ficheros_en <cache>: los ficheros que hay en la cache (vacio si ninguno).
+ficheros_en() {
+  if [ -d "$1" ]; then find "$1" -type f; fi
+}
+
+fichero=$(cd "$bin_dir" && ls tc2-* | grep -v '\.sha256$')
+alias_p12=${fichero#tc2-"$v"-}
+alias_p12=${alias_p12%.exe}
+suma=$(cut -d ' ' -f 1 "$bin_dir/$fichero.sha256")
+echo "lanzador: $fichero ($alias_p12), sha256 $suma"
+
+# --- La release en 127.0.0.1 (montaje comun: release-ensayo.sh) ------------
+. "$(dirname "$0")/release-ensayo.sh"
+ensayo_montar "$bin_dir" "$tmp/srv"
+ensayo_servir "$tmp/srv" "$PUERTO" SHA256SUMS
+servidor=$ENSAYO_SERVIDOR
+trap 'kill "$servidor" 2>/dev/null || true' EXIT
+url="http://127.0.0.1:$PUERTO"
+# Nada escucha en el puerto 9: sin red.
+sin_red="http://127.0.0.1:9"
+
+plugin_de "$tmp/bueno" "$lock_bueno"
+
+# --- 1. C1: el tc2 de cli.lock -----------------------------------------------
+for l in $lanzadores; do
+  cache="$tmp/cache-$l"
+  salida=$(TC2_BASE_URL="$url" lanzar "$tmp/bueno" "$cache" "$l" version --json | tr -d '\r')
+  case "$salida" in
+    *"\"version\":\"$v\""*"\"sha256\":\"$suma\""*) ;;
+    *) rojo "$l: version --json dio '$salida'" ;;
+  esac
+  [ -f "$cache/taskcodetwo/cli/$v/$exe" ] || rojo "$l: no esta cli/$v/$exe en la cache"
+  restos=$(ficheros_en "$cache" | grep -v "/cli/$v/$exe\$" || true)
+  [ -z "$restos" ] || rojo "$l: quedan en la cache: $restos"
+  salida=$(TC2_BASE_URL="$sin_red" lanzar "$tmp/bueno" "$cache" "$l" version --json | tr -d '\r')
+  case "$salida" in
+    *"\"version\":\"$v\""*) ;;
+    *) rojo "$l: sin servidor, version --json dio '$salida'" ;;
+  esac
+  codigo=0
+  TC2_BASE_URL="$sin_red" lanzar "$tmp/bueno" "$cache" "$l" version de-mas >/dev/null 2>&1 || codigo=$?
+  [ "$codigo" -eq 2 ] || rojo "$l: tc2 version de-mas salio con $codigo por el lanzador, se esperaba 2"
+  echo "lanzador: VERDE: C1 $l (cli/$v/$exe, sin red despues, codigo de tc2)"
+done
+principal=${lanzadores%% *}
+
+# --- 2. Hash alterado ----------------------------------------------------------
+awk -v a="  $alias_p12:" '
+  index($0, a) == 1 {
+    i = index($0, "sha256: \"") + 9
+    c = substr($0, i, 1)
+    $0 = substr($0, 1, i - 1) (c == "0" ? "1" : "0") substr($0, i + 1)
+  }
+  { print }' "$lock_bueno" >"$tmp/malo.lock"
+! cmp -s "$lock_bueno" "$tmp/malo.lock" || rojo "el cli.lock alterado es igual al bueno"
+plugin_de "$tmp/malo" "$tmp/malo.lock"
+cache="$tmp/cache-malo"
+codigo=0
+salida=$(TC2_BASE_URL="$url" lanzar "$tmp/malo" "$cache" "$principal" version 2>&1) || codigo=$?
+echo "$salida"
+[ "$codigo" -eq 3 ] || rojo "con el hash alterado salio con $codigo, se esperaba 3"
+case "$salida" in
+  *"no casa con cli.lock"*) ;;
+  *) rojo "con el hash alterado fallo, pero no por el hash" ;;
+esac
+restos=$(ficheros_en "$cache")
+[ -z "$restos" ] || rojo "con el hash alterado quedan en la cache: $restos"
+echo "lanzador: VERDE: un hash que no casa no deja nada en la cache"
+
+# --- 3. D2: la status line no descarga ---------------------------------------
+cache="$tmp/cache-status"
+codigo=0
+salida=$(TC2_BASE_URL="$url" lanzar "$tmp/bueno" "$cache" "$principal" estado --stdin </dev/null 2>&1) || codigo=$?
+echo "$salida"
+[ "$codigo" -eq 3 ] || rojo "la status line sin cache salio con $codigo, se esperaba 3"
+restos=$(ficheros_en "$cache")
+[ -z "$restos" ] || rojo "la status line descargo: $restos"
+echo "lanzador: VERDE: la status line no descarga"
+
+# --- 4. C2: tc2 aparte con un protocolo incompatible -------------------------
+sed 's/^protocolo: .*/protocolo: [99, 99]/' "$lock_bueno" >"$tmp/incompatible.lock"
+! cmp -s "$lock_bueno" "$tmp/incompatible.lock" || rojo "el cli.lock incompatible es igual al bueno"
+plugin_de "$tmp/incompatible" "$tmp/incompatible.lock"
+mkdir -p "$tmp/aparte"
+cp "$bin_dir/$fichero" "$tmp/aparte/$exe"
+chmod 755 "$tmp/aparte/$exe"
+for l in $lanzadores; do
+  cache="$tmp/cache-c2-$l"
+  codigo=0
+  salida=$(PATH="$tmp/incompatible/bin:$tmp/aparte:$PATH" TC2_BASE_URL="$sin_red" \
+    lanzar "$tmp/incompatible" "$cache" "$l" version 2>&1) || codigo=$?
+  echo "$salida"
+  [ "$codigo" -eq 3 ] || rojo "$l: con un tc2 incompatible salio con $codigo, se esperaba 3"
+  case "$salida" in
+    *"motivo=protocolo-incompatible arreglo=tc2%20actualizar%20--cli"*) ;;
+    *) rojo "$l: con un tc2 incompatible no se ve el arreglo de compatible" ;;
+  esac
+  restos=$(ficheros_en "$cache")
+  [ -z "$restos" ] || rojo "$l: sin red quedan en la cache: $restos"
+  echo "lanzador: VERDE: C2 $l (protocolo incompatible, arreglo y codigo 3)"
+done
+
+kill "$servidor" 2>/dev/null || true
+wait "$servidor" 2>/dev/null || true
+rm -rf "$tmp"
+echo "lanzador: VERDE: $so ($lanzadores)"
diff --git a/.github/workflows/release.yml b/.github/workflows/release.yml
index 800d2f3..0fe65ae 100644
--- a/.github/workflows/release.yml
+++ b/.github/workflows/release.yml
@@ -10,7 +10,8 @@
 #   contra los binarios del build servidos en 127.0.0.1, y
 #   `actualizar-ensayo` (TASK-027, F2-12) instala ese binario y lo actualiza
 #   con `tc2 actualizar --cli` a otro de la version siguiente, tambien en
-#   127.0.0.1.
+#   127.0.0.1, y `lanzador-ensayo` (TASK-114, F2-12b) prueba los lanzadores
+#   del plugin con el `cli.lock` de esos builds.
 # - Con `workflow_dispatch`, o con un push a una rama que toque lo que entra
 #   en la release (este workflow, el humo, xtask, Cargo): ensayo. Compila y
 #   prueba, pero no publica. (Los filtros de rutas no se aplican a los tags.)
@@ -30,6 +31,8 @@ on:
       - .github/scripts/probar-instalador.sh
       - .github/scripts/probar-actualizar.sh
       - .github/scripts/release-ensayo.sh
+      - .github/scripts/probar-lanzador.sh
+      - plugin/**
       - instalar/**
       - xtask/**
       - crates/distribucion/**
@@ -283,9 +286,86 @@ jobs:
           VERSION: ${{ needs.preparar.outputs.version }}
         run: sh .github/scripts/probar-actualizar.sh vx "$VERSION" vy "$VY"
 
+  # El `cli.lock` de la release de ensayo: `cargo xtask cli-lock` sobre el
+  # SHA256SUMS de los 6 builds (el mismo montaje que se sirve en 127.0.0.1).
+  # Solo existe aqui: no se publica ni entra en el plugin (D4 de TASK-114).
+  cli-lock-ensayo:
+    name: cli-lock-ensayo
+    needs: [preparar, build]
+    runs-on: ubuntu-latest
+    timeout-minutes: 15
+    permissions:
+      contents: read
+    steps:
+      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
+        with:
+          persist-credentials: false
+      - name: Toolchain de rust-toolchain.toml
+        run: rustup toolchain install
+      - uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
+        with:
+          pattern: bin-*
+          path: bin
+          merge-multiple: true
+      - name: cargo xtask cli-lock
+        env:
+          VERSION: ${{ needs.preparar.outputs.version }}
+        run: |
+          . .github/scripts/release-ensayo.sh
+          ensayo_montar bin srv
+          mkdir -p lock
+          cargo xtask cli-lock srv/SHA256SUMS --tag "v$VERSION" > lock/cli.lock
+          cat lock/cli.lock
+      - uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
+        with:
+          name: cli-lock-ensayo
+          path: lock/
+          if-no-files-found: error
+          retention-days: 7
+
+  # Los lanzadores del plugin (plugin/bin, TASK-114) contra el binario del
+  # build servido en 127.0.0.1 y ese `cli.lock`: primer uso con descarga
+  # comprobada, cache sin red, hash alterado, la status line que no
+  # descarga y un tc2 aparte de protocolo incompatible
+  # (.github/scripts/probar-lanzador.sh). En Windows, tc2.cmd, tc2.ps1 y el
+  # sh de Git.
+  lanzador-ensayo:
+    name: lanzador-ensayo (${{ matrix.alias }})
+    needs: [preparar, build, cli-lock-ensayo]
+    runs-on: ${{ matrix.runner }}
+    timeout-minutes: 15
+    permissions:
+      contents: read
+    strategy:
+      fail-fast: false
+      matrix:
+        include:
+          - { alias: win-x64, runner: windows-latest }
+          - { alias: darwin-arm64, runner: macos-latest }
+          - { alias: linux-x64, runner: ubuntu-latest }
+    steps:
+      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
+        with:
+          persist-credentials: false
+          sparse-checkout: |
+            .github/scripts
+            plugin
+      - uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
+        with:
+          name: bin-${{ matrix.alias }}
+          path: bin
+      - uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
+        with:
+          name: cli-lock-ensayo
+          path: lock
+      - name: Lanzadores del plugin en 127.0.0.1
+        env:
+          VERSION: ${{ needs.preparar.outputs.version }}
+        run: sh .github/scripts/probar-lanzador.sh bin lock/cli.lock "$VERSION"
+
   publicar:
     name: publicar
-    needs: [preparar, build, humo, instaladores-ensayo, actualizar-ensayo]
+    needs: [preparar, build, humo, instaladores-ensayo, actualizar-ensayo, lanzador-ensayo]
     if: startsWith(github.ref, 'refs/tags/v')
     runs-on: ubuntu-latest
     timeout-minutes: 15
diff --git a/instalar/install.ps1 b/instalar/install.ps1
index 8d6a207..4ccf0eb 100644
--- a/instalar/install.ps1
+++ b/instalar/install.ps1
@@ -99,6 +99,24 @@ function Install-Tc2 {
         }
     }
 
+    # Falla si TC2_BASE_URL no es https, o http a 127.0.0.1 o localhost. Sin
+    # @: "http://127.0.0.1:80@otro" iria a "otro".
+    function Assert-BaseUrl([string]$url) {
+        if ($url -match '@' -or $url -notmatch '^(https://|http://(127\.0\.0\.1|localhost)(:|/))') {
+            Fallo "TC2_BASE_URL tiene que ser https, o http a 127.0.0.1 o localhost: $url" 'corrige TC2_BASE_URL o quitala'
+        }
+    }
+
+    # sha256 de un fichero en 64 hex minusculas. Si Get-FileHash falla o no
+    # da 64 hex, falla: nunca se compara una suma vacia o rota.
+    function Get-Sha256([string]$fichero) {
+        $suma = "$((Get-FileHash -LiteralPath $fichero -Algorithm SHA256 -ErrorAction Stop).Hash)".ToLowerInvariant()
+        if ($suma -cnotmatch '^[0-9a-f]{64}$') {
+            Fallo "la suma de $fichero no es un sha256: '$suma'" 'repite; si sigue, comprueba PowerShell (Get-FileHash)'
+        }
+        return $suma
+    }
+
     function Add-PathUsuario([string]$dir) {
         $normal = $dir.TrimEnd('\')
         if ($env:TC2_NO_MODIFY_PATH -eq '1') {
@@ -143,10 +161,7 @@ function Install-Tc2 {
 
     $comprobarAttestation = $true
     if ($env:TC2_BASE_URL) {
-        # Sin @: "http://127.0.0.1:80@otro" iria a "otro".
-        if ($env:TC2_BASE_URL -match '@' -or $env:TC2_BASE_URL -notmatch '^(https://|http://(127\.0\.0\.1|localhost)(:|/))') {
-            Fallo "TC2_BASE_URL tiene que ser https, o http a 127.0.0.1 o localhost: $env:TC2_BASE_URL" 'corrige TC2_BASE_URL o quitala'
-        }
+        Assert-BaseUrl $env:TC2_BASE_URL
         if (-not $env:TC2_VERSION) {
             Fallo 'TC2_BASE_URL exige TC2_VERSION' "define `$env:TC2_VERSION = '<version>'"
         }
@@ -204,7 +219,7 @@ function Install-Tc2 {
         }
         $descargado = Join-Path $tmp $fichero
         Get-Descarga "$base/$fichero" $descargado
-        $real = (Get-FileHash -LiteralPath $descargado -Algorithm SHA256).Hash.ToLowerInvariant()
+        $real = Get-Sha256 $descargado
         if ($real -cne $esperados[0]) {
             Fallo "el sha256 de $fichero no casa con SHA256SUMS (esperado $($esperados[0]), obtenido $real); no se ha instalado nada" "repite la descarga; si sigue, avisa en https://github.com/$repo/issues"
         }
diff --git a/instalar/install.sh b/instalar/install.sh
index b2b4fb0..9c813ab 100644
--- a/instalar/install.sh
+++ b/instalar/install.sh
@@ -77,6 +77,16 @@ descargar() {
   fi
 }
 
+# base_admitida <url>: falla si TC2_BASE_URL no es https, o http a 127.0.0.1
+# o localhost. Sin @: "http://127.0.0.1:80@otro" iria a "otro".
+base_admitida() {
+  case "$1" in
+    *@*) fallo "TC2_BASE_URL no puede llevar @: $1" "corrige TC2_BASE_URL o quitala" ;;
+    https://* | http://127.0.0.1:* | http://127.0.0.1/* | http://localhost:* | http://localhost/*) ;;
+    *) fallo "TC2_BASE_URL tiene que ser https, o http a 127.0.0.1 o localhost: $1" "corrige TC2_BASE_URL o quitala" ;;
+  esac
+}
+
 # La ultima release estable, sin la API (tiene limite anonimo): la redireccion
 # de /releases/latest a /releases/tag/v<version>.
 #
@@ -133,14 +143,24 @@ detectar_alias() {
   esac
 }
 
+# sha256_de <fichero>: su sha256 en 64 hex minusculas. Si la herramienta
+# falla o no da 64 hex, falla: nunca se compara una suma vacia o rota.
 sha256_de() {
   if hay sha256sum; then
-    sha256sum "$1" | cut -d ' ' -f 1
+    suma=$(sha256sum "$1") || fallo "sha256sum no pudo leer $1" "repite; si sigue, comprueba el disco"
   elif hay shasum; then
-    shasum -a 256 "$1" | cut -d ' ' -f 1
+    suma=$(shasum -a 256 "$1") || fallo "shasum no pudo leer $1" "repite; si sigue, comprueba el disco"
   else
     fallo "no hay sha256sum ni shasum" "instala coreutils y repite"
   fi
+  # GNU antepone una \ a la linea si la ruta lleva \ (Windows, sh de Git).
+  suma=${suma#\\}
+  suma=${suma%% *}
+  case "$suma" in
+    *[!0-9a-f]* | '') fallo "la suma de $1 no es un sha256: '$suma'" "repite; si sigue, comprueba sha256sum o shasum" ;;
+  esac
+  [ "${#suma}" -eq 64 ] || fallo "la suma de $1 no tiene 64 hex: '$suma'" "repite; si sigue, comprueba sha256sum o shasum"
+  printf '%s\n' "$suma"
 }
 
 # escribir_bloque <perfil> <dir>: idempotente, entre marcas. Si el perfil ya
@@ -228,12 +248,7 @@ anadir_al_path() {
 main() {
   comprobar_attestation=1
   if [ -n "${TC2_BASE_URL:-}" ]; then
-    # Sin @: "http://127.0.0.1:80@otro" iria a "otro".
-    case "$TC2_BASE_URL" in
-      *@*) fallo "TC2_BASE_URL no puede llevar @: $TC2_BASE_URL" "corrige TC2_BASE_URL o quitala" ;;
-      https://* | http://127.0.0.1:* | http://127.0.0.1/* | http://localhost:* | http://localhost/*) ;;
-      *) fallo "TC2_BASE_URL tiene que ser https, o http a 127.0.0.1 o localhost: $TC2_BASE_URL" "corrige TC2_BASE_URL o quitala" ;;
-    esac
+    base_admitida "$TC2_BASE_URL"
     if [ -z "${TC2_VERSION:-}" ]; then
       fallo "TC2_BASE_URL exige TC2_VERSION" "define TC2_VERSION=<version>"
     fi
diff --git a/plugin/bin/tc2 b/plugin/bin/tc2
new file mode 100755
index 0000000..92f08e1
--- /dev/null
+++ b/plugin/bin/tc2
@@ -0,0 +1,309 @@
+#!/bin/sh
+# Lanzador del plugin TaskCodeTwo para macOS y Linux, y para el sh de Git en
+# Windows (TASK-114, F2-12b; ADR F1-14, puntos 4 y 5).
+#
+# Ejecuta, con los mismos argumentos y el mismo codigo de salida, el tc2 de la
+# version que fija ../cli.lock, desde la cache
+# ${XDG_CACHE_HOME:-~/.cache}/taskcodetwo/cli/<version>/tc2. El camino
+# caliente solo lee `version:` de cli.lock y hace exec. Si no esta en la
+# cache:
+#
+# - lo baja de `base_url` a un temporal con el pid junto al destino, comprueba
+#   el sha256 de cli.lock y solo entonces lo renombra: el nombre final siempre
+#   es un binario comprobado. Si el hash no casa, sale con 3 y no guarda nada;
+# - la status line (`tc2 estado --stdin`) no descarga (D2): usa un tc2 aparte
+#   compatible o falla rapido con el arreglo;
+# - si no se pudo bajar, un tc2 instalado aparte (en el PATH, fuera de esta
+#   carpeta) se usa si `tc2 compatible --protocolo A-B` lo acepta; si no, sale
+#   con el codigo y el arreglo de `compatible` (D1). Sin ninguno, sale con 4,
+#   la URL y la ruta de la cache.
+#
+# En Windows (sh de Git) el camino caliente es el mismo con tc2.exe en
+# %LOCALAPPDATA%\taskcodetwo\cli\<version>\; lo demas lo hace tc2.ps1.
+#
+# hay, destinos, redirecciones_https, descargar, detectar_alias, sha256_de y
+# base_admitida son copia literal de instalar/install.sh: xtask exige que sean
+# iguales byte a byte.
+#
+# TC2_BASE_URL, solo para ensayos (https, o http a 127.0.0.1 o localhost):
+# cambia de donde se baja el binario, nunca el hash ni la ruta de cli.lock.
+#
+# Codigo de salida: el de tc2; 3 precondicion (cli.lock, sistema, hash o
+# protocolo); 4 sin red y sin un tc2 compatible.
+
+set -eu
+
+REPO="charliebk/TaskCodeTwo"
+
+fallo() {
+  printf 'tc2-lanzador: ERROR: %s\n' "$1" >&2
+  printf 'tc2-lanzador: arreglo: %s\n' "$2" >&2
+  exit 3
+}
+
+# --- Copias de instalar/install.sh ------------------------------------------
+
+hay() {
+  command -v "$1" >/dev/null 2>&1
+}
+destinos() {
+  printf '%s\n' "$1" | sed -n 's/^ *[Ll][Oo][Cc][Aa][Tt][Ii][Oo][Nn]: *\([^ ]*\).*/\1/p' | tr -d '\r'
+}
+redirecciones_https() {
+  ! destinos "$1" | grep -qv '^https://'
+}
+descargar() {
+  if hay curl; then
+    curl -fsSL --proto-redir '=https' --retry 3 -o "$2" "$1"
+  elif hay wget; then
+    # Sin -q: en GNU wget, -q calla tambien las cabeceras de -S.
+    cabeceras=$(wget -S -O "$2" "$1" 2>&1) || return 1
+    redirecciones_https "$cabeceras" || {
+      rm -f "$2"
+      fallo "$1 redirige fuera de https; no se ha usado lo bajado" "instala curl o comprueba la red y el proxy"
+    }
+  else
+    fallo "no hay curl ni wget" "instala curl (apt-get install curl, apk add curl...) y repite"
+  fi
+}
+detectar_alias() {
+  so=$(uname -s)
+  arq=$(uname -m)
+  # Un shell x64 bajo Rosetta en un Mac arm64: se instala el binario nativo.
+  if [ "$so" = Darwin ] && [ "$arq" = x86_64 ]; then
+    if [ "$(sysctl -n sysctl.proc_translated 2>/dev/null || echo 0)" = 1 ]; then
+      arq=arm64
+    fi
+  fi
+  case "$so/$arq" in
+    Linux/x86_64 | Linux/amd64) echo linux-x64 ;;
+    Linux/aarch64 | Linux/arm64) echo linux-arm64 ;;
+    Darwin/x86_64) echo darwin-x64 ;;
+    Darwin/arm64 | Darwin/aarch64) echo darwin-arm64 ;;
+    MINGW* | MSYS* | CYGWIN*)
+      fallo "install.sh es para macOS y Linux" \
+        "en Windows, desde PowerShell: irm https://github.com/$REPO/releases/latest/download/install.ps1 | iex" ;;
+    *) fallo "sistema no soportado: $so/$arq" "tc2 se publica para Windows, macOS y Linux en x64 y arm64" ;;
+  esac
+}
+sha256_de() {
+  if hay sha256sum; then
+    suma=$(sha256sum "$1") || fallo "sha256sum no pudo leer $1" "repite; si sigue, comprueba el disco"
+  elif hay shasum; then
+    suma=$(shasum -a 256 "$1") || fallo "shasum no pudo leer $1" "repite; si sigue, comprueba el disco"
+  else
+    fallo "no hay sha256sum ni shasum" "instala coreutils y repite"
+  fi
+  # GNU antepone una \ a la linea si la ruta lleva \ (Windows, sh de Git).
+  suma=${suma#\\}
+  suma=${suma%% *}
+  case "$suma" in
+    *[!0-9a-f]* | '') fallo "la suma de $1 no es un sha256: '$suma'" "repite; si sigue, comprueba sha256sum o shasum" ;;
+  esac
+  [ "${#suma}" -eq 64 ] || fallo "la suma de $1 no tiene 64 hex: '$suma'" "repite; si sigue, comprueba sha256sum o shasum"
+  printf '%s\n' "$suma"
+}
+base_admitida() {
+  case "$1" in
+    *@*) fallo "TC2_BASE_URL no puede llevar @: $1" "corrige TC2_BASE_URL o quitala" ;;
+    https://* | http://127.0.0.1:* | http://127.0.0.1/* | http://localhost:* | http://localhost/*) ;;
+    *) fallo "TC2_BASE_URL tiene que ser https, o http a 127.0.0.1 o localhost: $1" "corrige TC2_BASE_URL o quitala" ;;
+  esac
+}
+# --- Propias del lanzador ----------------------------------------------------
+
+# leer_lock <cli.lock> <alias>: deja en lock_formato, lock_version,
+# lock_protocolo (A-B), lock_base, lock_fichero y lock_sha256 los campos de
+# las lineas con la forma que escribe `cargo xtask cli-lock`
+# (distribucion::cli_lock); lo que no esta queda vacio. Cada valor se corta en
+# su comilla o su corchete de cierre (formato, en la primera no cifra): el \r
+# de un checkout con CRLF nunca entra en un valor. Sin procesos: lo usa el
+# camino caliente.
+leer_lock() {
+  lock_formato='' lock_version='' lock_protocolo='' lock_base='' lock_fichero='' lock_sha256=''
+  while IFS= read -r l || [ -n "$l" ]; do
+    case $l in
+      'formato: '[0-9]*)
+        l=${l#formato: }
+        lock_formato=${l%%[!0-9]*}
+        ;;
+      'version: "'*'"'*)
+        l=${l#*\"}
+        lock_version=${l%%\"*}
+        ;;
+      'protocolo: ['[0-9]*', '[0-9]*']'*)
+        l=${l#*[}
+        lock_protocolo="${l%%,*}-"
+        l=${l#*, }
+        lock_protocolo="$lock_protocolo${l%%]*}"
+        ;;
+      'base_url: "'*'"'*)
+        l=${l#*\"}
+        lock_base=${l%%\"*}
+        ;;
+      "  $2: {fichero: \""*'", sha256: "'*'"}'*)
+        l=${l#*\"}
+        lock_fichero=${l%%\"*}
+        l=${l#*sha256: \"}
+        lock_sha256=${l%%\"*}
+        ;;
+    esac
+  done <"$1"
+}
+
+# version_valida <v>: la regla de distribucion::version_valida, X.Y.Z o
+# X.Y.Z-sufijo, cada numero de 1 a 9 cifras y el sufijo no vacio, de
+# alfanumericos, . y -. xtask la compara con la de Rust caso a caso.
+version_valida() {
+  case $1 in
+    *-*) vv_nucleo=${1%%-*} vv_sufijo=${1#*-} ;;
+    *) vv_nucleo=$1 vv_sufijo=x ;;
+  esac
+  case $vv_sufijo in
+    '' | *[!0-9A-Za-z.-]*) return 1 ;;
+  esac
+  case $vv_nucleo in
+    *[!0-9.]* | .* | *. | *..* | *.*.*.* | *[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]*) return 1 ;;
+    *.*.*) return 0 ;;
+  esac
+  return 1
+}
+
+# usar_aparte <argumentos>: el primer tc2 del PATH fuera de la carpeta de este
+# lanzador. Si `compatible --protocolo` acepta el rango de cli.lock, lo
+# ejecuta con los argumentos; si no, sale con su codigo (su linea y su
+# arreglo, a stderr). Devuelve 1 si no hay ninguno. Un lanzador al que otro
+# pregunta como "tc2 aparte" (TC2_LANZADOR_APARTE) no busca a su vez: sin
+# bucles entre lanzadores.
+usar_aparte() {
+  [ -z "${TC2_LANZADOR_APARTE:-}" ] || return 1
+  ua_propio=$(cd "$dir" && pwd -P)
+  ua_ifs=$IFS
+  set -f
+  IFS=:
+  for ua_d in $PATH; do
+    IFS=$ua_ifs
+    [ -n "$ua_d" ] && [ -f "$ua_d/tc2" ] && [ -x "$ua_d/tc2" ] || continue
+    [ "$(cd "$ua_d" 2>/dev/null && pwd -P)" != "$ua_propio" ] || continue
+    set +f
+    ua_codigo=0
+    TC2_LANZADOR_APARTE=1 "$ua_d/tc2" compatible --protocolo "$lock_protocolo" >&2 || ua_codigo=$?
+    [ "$ua_codigo" -eq 0 ] || exit "$ua_codigo"
+    exec "$ua_d/tc2" "$@"
+  done
+  IFS=$ua_ifs
+  set +f
+  return 1
+}
+
+# instalar_en_cache <url> <sha256> <destino>: baja <url> a un temporal con el
+# pid junto a <destino>, comprueba el sha256 y solo entonces lo renombra a
+# <destino>, que asi siempre es un binario comprobado. Devuelve 1 si no se
+# pudo bajar; si el hash no casa o no se puede calcular, borra la descarga y
+# sale con 3. Si el renombrado falla pero <destino> ya es el bueno (otro
+# lanzador a la vez), vale.
+instalar_en_cache() {
+  ic_dir=${3%/*}
+  ic_tmp="$ic_dir/.tc2-${ic_dir##*/}-$$.descarga"
+  trap 'rm -f "$ic_tmp"; exit 130' INT TERM
+  if ! descargar "$1" "$ic_tmp"; then
+    rm -f "$ic_tmp"
+    trap - INT TERM
+    return 1
+  fi
+  ic_real=$(sha256_de "$ic_tmp") || {
+    rm -f "$ic_tmp"
+    exit 3
+  }
+  if [ "$ic_real" != "$2" ]; then
+    rm -f "$ic_tmp"
+    fallo "el sha256 de $1 ($ic_real) no casa con cli.lock ($2); no se ha guardado nada" \
+      "repite; si sigue, avisa en https://github.com/$REPO/issues"
+  fi
+  if ! { chmod 755 "$ic_tmp" && mv -f "$ic_tmp" "$3"; }; then
+    rm -f "$ic_tmp"
+    if ! { [ -f "$3" ] && [ "$(sha256_de "$3")" = "$2" ]; }; then
+      fallo "no se pudo dejar el binario en $3" "comprueba el permiso de escritura en $ic_dir y repite"
+    fi
+  fi
+  trap - INT TERM
+}
+
+main() {
+  case $0 in
+    */*) dir=${0%/*} ;;
+    *) dir=. ;;
+  esac
+  lock="$dir/../cli.lock"
+  [ -f "$lock" ] || fallo "no hay cli.lock junto al lanzador ($lock)" "reinstala el plugin taskcodetwo con /plugin en Claude Code"
+  leer_lock "$lock" ''
+  [ "$lock_formato" = 1 ] ||
+    fallo "cli.lock tiene formato '$lock_formato' y este lanzador lee el 1" "actualiza el plugin taskcodetwo con /plugin en Claude Code"
+  version_valida "$lock_version" ||
+    fallo "cli.lock trae una version que no vale: '$lock_version'" "reinstala el plugin taskcodetwo con /plugin en Claude Code"
+  [ -n "${XDG_CACHE_HOME:-}${HOME:-}" ] || fallo "no hay HOME ni XDG_CACHE_HOME: no hay cache" "define HOME"
+  cache="${XDG_CACHE_HOME:-${HOME:-}/.cache}/taskcodetwo/cli/$lock_version"
+  bin="$cache/tc2"
+
+  # Camino caliente.
+  if [ -f "$bin" ] && [ -x "$bin" ]; then
+    exec "$bin" "$@"
+  fi
+
+  case "$(uname -s)" in
+    MINGW* | MSYS* | CYGWIN*)
+      [ -n "${LOCALAPPDATA:-}" ] || fallo "no hay LOCALAPPDATA" "abre la sesion con tu usuario de Windows"
+      exe="$LOCALAPPDATA/taskcodetwo/cli/$lock_version/tc2.exe"
+      if [ -f "$exe" ]; then
+        exec "$exe" "$@"
+      fi
+      exec powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$(cygpath -w "$dir/tc2.ps1")" "$@"
+      ;;
+  esac
+
+  case $lock_protocolo in
+    *[!0-9-]* | *-*-*) fallo "cli.lock trae un protocolo que no vale: '$lock_protocolo'" "reinstala el plugin taskcodetwo con /plugin en Claude Code" ;;
+    [0-9]*-[0-9]*) ;;
+    *) fallo "cli.lock trae un protocolo que no vale: '$lock_protocolo'" "reinstala el plugin taskcodetwo con /plugin en Claude Code" ;;
+  esac
+
+  # D2: la status line no descarga.
+  if [ "$#" -eq 2 ] && [ "$1" = estado ] && [ "$2" = --stdin ]; then
+    usar_aparte "$@" ||
+      fallo "tc2 $lock_version no esta en la cache ($bin) y la status line no lo descarga" \
+        "lo baja el primer hook de la sesion, o ejecuta: '$dir/tc2' version"
+  fi
+
+  alias_p12=$(detectar_alias)
+  leer_lock "$lock" "$alias_p12"
+  [ "$lock_fichero" = "tc2-$lock_version-$alias_p12" ] ||
+    fallo "cli.lock no trae el binario de $alias_p12 (fichero '$lock_fichero')" "actualiza el plugin taskcodetwo con /plugin en Claude Code"
+  case $lock_sha256 in
+    *[!0-9a-f]* | '') fallo "cli.lock trae un sha256 que no vale para $alias_p12: '$lock_sha256'" "reinstala el plugin taskcodetwo con /plugin en Claude Code" ;;
+  esac
+  [ "${#lock_sha256}" -eq 64 ] ||
+    fallo "cli.lock trae un sha256 que no vale para $alias_p12: '$lock_sha256'" "reinstala el plugin taskcodetwo con /plugin en Claude Code"
+  if [ -n "${TC2_BASE_URL:-}" ]; then
+    base_admitida "$TC2_BASE_URL"
+    base=$TC2_BASE_URL
+  else
+    case $lock_base in
+      *@*) fallo "cli.lock trae una base_url con @: '$lock_base'" "reinstala el plugin taskcodetwo con /plugin en Claude Code" ;;
+      https://*) ;;
+      *) fallo "cli.lock trae una base_url que no es https: '$lock_base'" "reinstala el plugin taskcodetwo con /plugin en Claude Code" ;;
+    esac
+    base=$lock_base
+  fi
+  url="${base%/}/$lock_fichero"
+
+  mkdir -p "$cache" || fallo "no se pudo crear $cache" "comprueba el permiso de escritura en ${cache%/*} y repite"
+  if instalar_en_cache "$url" "$lock_sha256" "$bin"; then
+    exec "$bin" "$@"
+  fi
+  usar_aparte "$@" || true
+  printf 'tc2-lanzador: ERROR: no se pudo bajar %s y no hay un tc2 compatible en el PATH\n' "$url" >&2
+  printf 'tc2-lanzador: arreglo: comprueba la conexion y repite, o baja ese fichero a mano y dejalo en %s con permiso de ejecucion\n' "$bin" >&2
+  exit 4
+}
+
+main "$@"
diff --git a/plugin/bin/tc2.cmd b/plugin/bin/tc2.cmd
new file mode 100644
index 0000000..779ef95
--- /dev/null
+++ b/plugin/bin/tc2.cmd
@@ -0,0 +1,20 @@
+@echo off
+rem Lanzador del plugin TaskCodeTwo para cmd en Windows (TASK-114, F2-12b;
+rem ADR F1-14, punto 4). Solo el camino caliente: lee la version de
+rem ..\cli.lock y ejecuta %LOCALAPPDATA%\taskcodetwo\cli\<version>\tc2.exe con
+rem los mismos argumentos y su codigo de salida. Si no esta, o la version trae
+rem algo que no sea [0-9A-Za-z.-] (o ..), delega en tc2.ps1, que valida
+rem cli.lock, baja el binario y comprueba su sha256.
+rem Sin bloques entre parentesis: %ERRORLEVEL% se lee tras cada orden.
+setlocal
+set "tc2_v="
+if exist "%~dp0..\cli.lock" for /f "usebackq tokens=1,* delims=: " %%a in ("%~dp0..\cli.lock") do if "%%a"=="version" set "tc2_v=%%~b"
+if not defined tc2_v goto frio
+for /f "delims=0123456789.-abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ" %%x in ("%tc2_v%") do goto frio
+if not "%tc2_v:..=%"=="%tc2_v%" goto frio
+if not exist "%LOCALAPPDATA%\taskcodetwo\cli\%tc2_v%\tc2.exe" goto frio
+"%LOCALAPPDATA%\taskcodetwo\cli\%tc2_v%\tc2.exe" %*
+exit /b %ERRORLEVEL%
+:frio
+powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "%~dp0tc2.ps1" %*
+exit /b %ERRORLEVEL%
diff --git a/plugin/bin/tc2.ps1 b/plugin/bin/tc2.ps1
new file mode 100644
index 0000000..9008cd5
--- /dev/null
+++ b/plugin/bin/tc2.ps1
@@ -0,0 +1,247 @@
+# Lanzador del plugin TaskCodeTwo para Windows (TASK-114, F2-12b; ADR F1-14,
+# puntos 4 y 5). Lo llama tc2.cmd (y el sh de Git en Windows) cuando el
+# binario no esta en la cache; tambien vale solo:
+#   powershell -NoProfile -ExecutionPolicy Bypass -File tc2.ps1 <argumentos>
+#
+# Ejecuta, con los mismos argumentos y el mismo codigo de salida, el tc2.exe de
+# la version que fija ..\cli.lock, desde
+# %LOCALAPPDATA%\taskcodetwo\cli\<version>\tc2.exe. Si no esta en la cache:
+#
+# - lo baja de `base_url` a un temporal con el pid junto al destino, comprueba
+#   el sha256 de cli.lock y solo entonces lo renombra: el nombre final siempre
+#   es un binario comprobado. Si el hash no casa, sale con 3 y no guarda nada;
+#   si el renombrado falla porque otro lanzador ya lo dejo, se comprueba el
+#   que hay y vale;
+# - la status line (`tc2 estado --stdin`) no descarga (D2): usa un tc2.exe
+#   aparte compatible o falla rapido con el arreglo;
+# - si no se pudo bajar, un tc2.exe instalado aparte (el primero del PATH) se
+#   usa si `tc2 compatible --protocolo A-B` lo acepta; si no, sale con el
+#   codigo y el arreglo de `compatible` (D1). Sin ninguno, sale con 4.
+#
+# Get-Descarga, Get-AliasP12, Assert-BaseUrl y Get-Sha256 son copia literal
+# de instalar/install.ps1: xtask exige que sean iguales byte a byte.
+#
+# TC2_BASE_URL, solo para ensayos (https, o http a 127.0.0.1 o localhost):
+# cambia de donde se baja el binario, nunca el hash ni la ruta de cli.lock.
+#
+# Codigo de salida: el de tc2; 3 precondicion (cli.lock, sistema, hash o
+# protocolo); 4 sin red y sin un tc2 compatible.
+
+# El tc2.exe que hay que ejecutar ({Exe}) o, si no hay ninguno, el codigo con
+# el que se sale ({Codigo}). Los fallos de precondicion se lanzan con throw.
+function Get-Tc2Lanzador([string[]]$argumentos) {
+    Set-StrictMode -Version 2.0
+    $ErrorActionPreference = 'Stop'
+    # Sin barra de progreso, Invoke-WebRequest de la 5.1 es mucho mas rapido.
+    $ProgressPreference = 'SilentlyContinue'
+    $repo = 'charliebk/TaskCodeTwo'
+
+    function Fallo([string]$problema, [string]$arreglo) {
+        throw "tc2-lanzador: ERROR: $problema`ntc2-lanzador: arreglo: $arreglo"
+    }
+
+    # --- Copias de instalar/install.ps1 --------------------------------------
+
+    function Get-Descarga([string]$url, [string]$fichero) {
+        for ($intento = 1; $intento -le 3; $intento++) {
+            try {
+                Invoke-WebRequest -Uri $url -OutFile $fichero -UseBasicParsing
+                return
+            } catch {
+                if ($intento -eq 3) {
+                    Fallo "no se pudo bajar $url ($($_.Exception.Message))" "comprueba la version en https://github.com/$repo/releases, la conexion y el proxy"
+                }
+                Start-Sleep -Seconds 2
+            }
+        }
+    }
+
+    function Get-AliasP12 {
+        # El valor nativo del registro: una PowerShell x64 emulada en un
+        # Windows ARM64 baja igualmente el binario arm64.
+        $clave = 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Environment'
+        $nativa = (Get-ItemProperty -Path $clave -Name PROCESSOR_ARCHITECTURE).PROCESSOR_ARCHITECTURE
+        switch ($nativa) {
+            'AMD64' { return 'win-x64' }
+            'ARM64' { return 'win-arm64' }
+            default { Fallo "arquitectura no soportada: $nativa" 'tc2 se publica para Windows en x64 y arm64' }
+        }
+    }
+
+    function Assert-BaseUrl([string]$url) {
+        if ($url -match '@' -or $url -notmatch '^(https://|http://(127\.0\.0\.1|localhost)(:|/))') {
+            Fallo "TC2_BASE_URL tiene que ser https, o http a 127.0.0.1 o localhost: $url" 'corrige TC2_BASE_URL o quitala'
+        }
+    }
+
+    function Get-Sha256([string]$fichero) {
+        $suma = "$((Get-FileHash -LiteralPath $fichero -Algorithm SHA256 -ErrorAction Stop).Hash)".ToLowerInvariant()
+        if ($suma -cnotmatch '^[0-9a-f]{64}$') {
+            Fallo "la suma de $fichero no es un sha256: '$suma'" 'repite; si sigue, comprueba PowerShell (Get-FileHash)'
+        }
+        return $suma
+    }
+
+    # --- Propias del lanzador ------------------------------------------------
+
+    # Los campos de cli.lock de las lineas con la forma que escribe
+    # `cargo xtask cli-lock` (distribucion::cli_lock); lo que no esta queda
+    # vacio. ReadAllLines parte tambien en CRLF: el \r nunca entra.
+    function Read-CliLock([string]$ruta, [string]$alias) {
+        $lock = @{ formato = ''; version = ''; protocolo = ''; base = ''; fichero = ''; sha256 = '' }
+        $target = '^  ' + [regex]::Escape($alias) + ': \{fichero: "([^"]*)", sha256: "([^"]*)"\}$'
+        foreach ($l in [IO.File]::ReadAllLines($ruta)) {
+            if ($l -cmatch '^formato: ([0-9]+)$') {
+                $lock.formato = $Matches[1]
+            } elseif ($l -cmatch '^version: "([^"]*)"$') {
+                $lock.version = $Matches[1]
+            } elseif ($l -cmatch '^protocolo: \[([0-9]+), ([0-9]+)\]$') {
+                $lock.protocolo = $Matches[1] + '-' + $Matches[2]
+            } elseif ($l -cmatch '^base_url: "([^"]*)"$') {
+                $lock.base = $Matches[1]
+            } elseif ($alias -and $l -cmatch $target) {
+                $lock.fichero = $Matches[1]
+                $lock.sha256 = $Matches[2]
+            }
+        }
+        return $lock
+    }
+
+    # La regla de distribucion::version_valida: X.Y.Z o X.Y.Z-sufijo, cada
+    # numero de 1 a 9 cifras y el sufijo de alfanumericos, . y -. xtask la
+    # compara con la de Rust caso a caso.
+    function Test-VersionValida([string]$v) {
+        return $v -cmatch '^[0-9]{1,9}\.[0-9]{1,9}\.[0-9]{1,9}(-[0-9A-Za-z.-]+)?$'
+    }
+
+    # El primer tc2.exe del PATH fuera de la carpeta de este lanzador. Si
+    # `compatible --protocolo` acepta el rango de cli.lock, {Exe}; si no,
+    # {Codigo} de `compatible`, con su linea y su arreglo en stderr. $null si
+    # no hay ninguno. Solo se busca tc2.exe: los lanzadores son .cmd y .ps1.
+    function Use-Aparte([string]$rango) {
+        $propio = $PSScriptRoot.TrimEnd('\')
+        foreach ($d in @($env:Path -split ';')) {
+            if (-not $d -or $d.TrimEnd('\') -ieq $propio) {
+                continue
+            }
+            try {
+                $exe = Join-Path $d 'tc2.exe'
+                $hay = Test-Path -LiteralPath $exe -PathType Leaf
+            } catch {
+                continue
+            }
+            if (-not $hay) {
+                continue
+            }
+            $ErrorActionPreference = 'Continue'
+            & $exe compatible --protocolo $rango 2>&1 | ForEach-Object { [Console]::Error.WriteLine("$_") }
+            $codigo = $LASTEXITCODE
+            $ErrorActionPreference = 'Stop'
+            if ($codigo -ne 0) {
+                return @{ Exe = $null; Codigo = $codigo }
+            }
+            return @{ Exe = $exe; Codigo = 0 }
+        }
+        return $null
+    }
+
+    $reinstalar = 'reinstala el plugin taskcodetwo con /plugin en Claude Code'
+    $rutaLock = Join-Path $PSScriptRoot '..\cli.lock'
+    if (-not (Test-Path -LiteralPath $rutaLock -PathType Leaf)) {
+        Fallo "no hay cli.lock junto al lanzador ($rutaLock)" $reinstalar
+    }
+    $lock = Read-CliLock $rutaLock ''
+    if ($lock.formato -cne '1') {
+        Fallo "cli.lock tiene formato '$($lock.formato)' y este lanzador lee el 1" 'actualiza el plugin taskcodetwo con /plugin en Claude Code'
+    }
+    if (-not (Test-VersionValida $lock.version)) {
+        Fallo "cli.lock trae una version que no vale: '$($lock.version)'" $reinstalar
+    }
+    if (-not $env:LOCALAPPDATA) {
+        Fallo 'no hay LOCALAPPDATA' 'abre la sesion con tu usuario de Windows'
+    }
+    $cache = Join-Path $env:LOCALAPPDATA "taskcodetwo\cli\$($lock.version)"
+    $final = Join-Path $cache 'tc2.exe'
+    if (Test-Path -LiteralPath $final -PathType Leaf) {
+        return @{ Exe = $final; Codigo = 0 }
+    }
+    if ($lock.protocolo -cnotmatch '^[0-9]+-[0-9]+$') {
+        Fallo "cli.lock trae un protocolo que no vale: '$($lock.protocolo)'" $reinstalar
+    }
+
+    # D2: la status line no descarga.
+    if ($argumentos.Count -eq 2 -and $argumentos[0] -ceq 'estado' -and $argumentos[1] -ceq '--stdin') {
+        $r = Use-Aparte $lock.protocolo
+        if ($r) {
+            return $r
+        }
+        Fallo "tc2 $($lock.version) no esta en la cache ($final) y la status line no lo descarga" "lo baja el primer hook de la sesion, o ejecuta: & '$PSCommandPath' version"
+    }
+
+    $alias = Get-AliasP12
+    $lock = Read-CliLock $rutaLock $alias
+    if ($lock.fichero -cne "tc2-$($lock.version)-$alias.exe") {
+        Fallo "cli.lock no trae el binario de $alias (fichero '$($lock.fichero)')" 'actualiza el plugin taskcodetwo con /plugin en Claude Code'
+    }
+    if ($lock.sha256 -cnotmatch '^[0-9a-f]{64}$') {
+        Fallo "cli.lock trae un sha256 que no vale para ${alias}: '$($lock.sha256)'" $reinstalar
+    }
+    if ($env:TC2_BASE_URL) {
+        Assert-BaseUrl $env:TC2_BASE_URL
+        $base = $env:TC2_BASE_URL
+    } else {
+        if ($lock.base.Contains('@') -or -not $lock.base.StartsWith('https://')) {
+            Fallo "cli.lock trae una base_url que no es https o lleva @: '$($lock.base)'" $reinstalar
+        }
+        $base = $lock.base
+    }
+    $url = $base.TrimEnd('/') + '/' + $lock.fichero
+    # La 5.1 no ofrece TLS 1.2 por defecto en todos los sistemas.
+    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
+
+    New-Item -ItemType Directory -Force -Path $cache | Out-Null
+    $tmp = Join-Path $cache ".tc2-$($lock.version)-$PID.descarga"
+    try {
+        try {
+            Get-Descarga $url $tmp
+        } catch {
+            $sinRed = $_.Exception.Message
+            Remove-Item -LiteralPath $tmp -Force -ErrorAction SilentlyContinue
+            $r = Use-Aparte $lock.protocolo
+            if ($r) {
+                return $r
+            }
+            [Console]::Error.WriteLine($sinRed)
+            [Console]::Error.WriteLine("tc2-lanzador: ERROR: no se pudo bajar $url y no hay un tc2.exe compatible en el PATH")
+            [Console]::Error.WriteLine("tc2-lanzador: arreglo: comprueba la conexion y repite, o baja ese fichero a mano y dejalo como $final")
+            return @{ Exe = $null; Codigo = 4 }
+        }
+        $real = Get-Sha256 $tmp
+        if ($real -cne $lock.sha256) {
+            Fallo "el sha256 de $url ($real) no casa con cli.lock ($($lock.sha256)); no se ha guardado nada" "repite; si sigue, avisa en https://github.com/$repo/issues"
+        }
+        try {
+            Move-Item -LiteralPath $tmp -Destination $final
+        } catch {
+            $hay = Test-Path -LiteralPath $final -PathType Leaf
+            if (-not ($hay -and (Get-Sha256 $final) -ceq $lock.sha256)) {
+                Fallo "no se pudo dejar el binario en $final ($($_.Exception.Message))" "comprueba el permiso de escritura en $cache y repite"
+            }
+        }
+    } finally {
+        Remove-Item -LiteralPath $tmp -Force -ErrorAction SilentlyContinue
+    }
+    return @{ Exe = $final; Codigo = 0 }
+}
+
+try {
+    $tc2 = Get-Tc2Lanzador $args
+} catch {
+    [Console]::Error.WriteLine("$($_.Exception.Message)")
+    exit 3
+}
+if (-not $tc2.Exe) {
+    exit $tc2.Codigo
+}
+& $tc2.Exe @args
+exit $LASTEXITCODE
````

## Excluido del diff (8 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-114/tarea.md                                                                        |  44 ------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-114/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-114/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-114/planificacion/brainstorm/peticion-unificador-1.md              |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-114/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-114/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-114/planificacion/plan-final.md                                    |   0
 tareas/02-en-curso/TASK-114/tarea.md                                                                         | 203 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 8 files changed, 203 insertions(+), 44 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `rojo` (.github/scripts/probar-lanzador.sh:40) ~ `rojo` (.github/scripts/probar-actualizar.sh:34), `rojo` (.github/scripts/probar-instalador.sh:42), `rojo` (crates/tc2/tests/revision.rs:423)
- `lanzar` (.github/scripts/probar-lanzador.sh:52) ~ `lanzar` (crates/tc2/src/git/puerto.rs:539), `lanzar` (crates/tc2/src/plan/plantillas.rs:62), `lanzar` (crates/tc2/src/verificacion/ejecutar.rs:302) y 4 mas
- `leer` (xtask/src/instaladores.rs:23) ~ `leer` (crates/tc2/src/config/mod.rs:463), `leer` (crates/tc2/src/estado/dueno.rs:100), `leer` (crates/tc2/src/estado/frescura.rs:211) y 24 mas
- `temporal` (xtask/src/lanzadores.rs:66) ~ `Temporal` (crates/tc2/src/descarga.rs:438), `Temporal` (crates/tc2/src/git/estado.rs:198)
- `powershell` (xtask/src/lanzadores.rs:82) ~ `powershell` (crates/tc2/src/desinstalar/puertos.rs:111)
- `Fallo` (xtask/src/lanzadores.rs:123) ~ `fallo` (.github/scripts/comprobar-repo.sh:20), `Fallo` (crates/tc2/src/descarga.rs:97), `Fallo` (crates/tc2/src/estado/transaccion.rs:34) y 4 mas
- `fallo_sh` (xtask/src/lanzadores.rs:126) ~ `fallos` (crates/tc2/src/plan/aprobar.rs:309)
- `la_tabla_de_alias_de_los_lanzadores_es_la_de_p12` (xtask/src/lanzadores.rs:151) ~ `la_tabla_de_alias_de_los_instaladores_es_la_de_p12` (xtask/src/instaladores.rs:65)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `leer_del_repo` (xtask/src/instaladores.rs:16) ~ `leer` (xtask/src/instaladores.rs:15): 94 %

