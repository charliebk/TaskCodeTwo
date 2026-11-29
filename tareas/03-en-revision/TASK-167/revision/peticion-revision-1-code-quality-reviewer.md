# Peticion de revision — TASK-167 (ronda 1)

- Tarea: TASK-167 — Regla 4D: Scripts, workflows y xtask
- Rama revisada: fix/task-167-regla-4d-scripts-workflows-y-xtask
- Rama base: develop
- Commit revisado (HEAD): dac4dd3c9cca8b12225baa8732763b4631f32ff0
- Fecha: 2026-11-29
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-167 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-167/tarea.md
- tareas/03-en-revision/TASK-167/planificacion/
- .github/scripts/probar-actualizar.sh
- .github/scripts/probar-instalador.sh
- .github/scripts/release-ensayo.sh
- .github/workflows/release.yml
- crates/tc2/tests/fixtures/plataforma/github/aprobacion-bot.json
- crates/tc2/tests/fixtures/plataforma/github/esperando-checks.json
- crates/tc2/tests/fixtures/plataforma/github/observado.json
- crates/tc2/tests/fixtures/plataforma/github/plan.json
- crates/tc2/tests/fixtures/plataforma/github/sin-aprobacion.json
- crates/tc2/tests/fixtures/plataforma/github/sin-cambios.json
- crates/tc2/tests/fixtures/plataforma/github/verde.json
- crates/tc2/tests/fixtures/plataforma/gitlab/aprobacion-bot.json
- crates/tc2/tests/fixtures/plataforma/gitlab/esperando-checks.json
- crates/tc2/tests/fixtures/plataforma/gitlab/observado-e2e.json
- crates/tc2/tests/fixtures/plataforma/gitlab/plan.json
- crates/tc2/tests/fixtures/plataforma/gitlab/sin-aprobacion.json
- crates/tc2/tests/fixtures/plataforma/gitlab/sin-cambios.json
- crates/tc2/tests/fixtures/plataforma/gitlab/verde.json
- docs/ci/verificacion-reutilizable.md
- instalar/install.sh
- plantillas/gitlab/verificacion.gitlab-ci.yml

## Commits a revisar (git log develop..HEAD)

````
dac4dd3 chore(TASK-167): resultado y autorrevision
486cd6d fix(TASK-167): 4D-87 la ultima estable esperada sale de la API, no del algoritmo de install.sh
6120048 fix(TASK-167): 4D-88 un solo montaje de la release de ensayo en release-ensayo.sh
91cdb18 fix(TASK-167): 4D-86 con wget se rechaza lo bajado tras una redireccion que no es a https
5134372 fix(TASK-167): 4D-93 la clave de GitLab lleva las ordenes del perfil
96eaba6 fix(TASK-167): 4D-94 observado.json a la evidencia de TASK-021 y TASK-022 y origen con la ruta real
b8899c3 fix(TASK-167): 4D-91 un solo lector del TSV de toolsaweb en tests/comun
330fdec fix(TASK-167): 4D-89 un solo bucle de mutaciones del lint en xtask
d5e96c9 fix(TASK-167): 4D-90 un solo helper bash en xtask para lanzar run:
59bc090 fix(TASK-167): 4D-92 sufijo_valido unico y un solo mensaje en clase_de_tag
4aedf45 chore(TASK-167): tarea en curso
````

## Diff de tu dominio (21 fichero(s) de 29; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/.github/scripts/probar-actualizar.sh b/.github/scripts/probar-actualizar.sh
index 4876f6b..853e4fe 100644
--- a/.github/scripts/probar-actualizar.sh
+++ b/.github/scripts/probar-actualizar.sh
@@ -45,29 +45,16 @@ suma() {
   if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | cut -d' ' -f1; else shasum -a 256 "$1" | cut -d' ' -f1; fi
 }
 
-# --- Las tres releases -------------------------------------------------------
-mkdir -p "$tmp/srv/x" "$tmp/srv/y" "$tmp/srv/malo"
-cp "$vx_dir"/tc2-* "$tmp/srv/x/"
-rm -f "$tmp"/srv/x/*.sha256
-cat "$vx_dir"/*.sha256 >"$tmp/srv/x/SHA256SUMS"
+# --- Las tres releases (montaje comun: release-ensayo.sh, 4D-88) -------------
+. "$(dirname "$0")/release-ensayo.sh"
+ensayo_montar "$vx_dir" "$tmp/srv/x"
 cp "$raiz/instalar/install.sh" "$raiz/instalar/install.ps1" "$tmp/srv/x/"
-cp "$vy_dir"/tc2-* "$tmp/srv/y/"
-rm -f "$tmp"/srv/y/*.sha256
-cat "$vy_dir"/*.sha256 >"$tmp/srv/y/SHA256SUMS"
-cp "$tmp"/srv/y/tc2-* "$tmp/srv/malo/"
-awk '{ c = substr($1, 1, 1); print (c == "0" ? "1" : "0") substr($1, 2) "  " $2 }' \
-  "$tmp/srv/y/SHA256SUMS" >"$tmp/srv/malo/SHA256SUMS"
-! cmp -s "$tmp/srv/y/SHA256SUMS" "$tmp/srv/malo/SHA256SUMS" || rojo "el SHA256SUMS alterado es igual al bueno"
+ensayo_montar "$vy_dir" "$tmp/srv/y"
+ensayo_malo "$tmp/srv/y" "$tmp/srv/malo"
 
-py=python
-command -v python >/dev/null 2>&1 || py=python3
-"$py" -m http.server "$PUERTO" --bind 127.0.0.1 --directory "$tmp/srv" >/dev/null 2>&1 &
-servidor=$!
+ensayo_servir "$tmp/srv" "$PUERTO" x/SHA256SUMS
+servidor=$ENSAYO_SERVIDOR
 trap 'kill "$servidor" 2>/dev/null || true' EXIT
-for _ in $(seq 1 30); do
-  curl -fsS -o /dev/null "http://127.0.0.1:$PUERTO/x/SHA256SUMS" && break
-  sleep 1
-done
 url="http://127.0.0.1:$PUERTO"
 
 # --- Instalar vX con la linea de instalacion ---------------------------------
diff --git a/.github/scripts/probar-instalador.sh b/.github/scripts/probar-instalador.sh
index ca94473..bfaae02 100644
--- a/.github/scripts/probar-instalador.sh
+++ b/.github/scripts/probar-instalador.sh
@@ -2,27 +2,35 @@
 # Prueba de los instaladores de una linea (TASK-026, F2-11). POSIX sh: corre
 # en los runners (Windows con el sh de Git) y dentro de un contenedor alpine.
 #
-# Uso: probar-instalador.sh local|publico <url> <TC2_VERSION> <version-del-binario>
+# Uso: probar-instalador.sh local <url> <TC2_VERSION> <version-del-binario>
+#      probar-instalador.sh publico <url> <TC2_VERSION> <version-del-binario> <ultima-estable>
 #
 # - <url>: donde estan install.sh e install.ps1.
-# - local: la release servida en 127.0.0.1 (<url> tiene tambien SHA256SUMS y
-#   el binario, y <url>/malo los mismos con un SHA256SUMS alterado). Mide la
-#   instalacion, comprueba que un hash que no casa no instala nada y que el
+# - local: la release servida en 127.0.0.1 con release-ensayo.sh (<url> tiene
+#   tambien SHA256SUMS y el binario, <url>/malo los mismos con un SHA256SUMS
+#   alterado y <url>/a-http/ redirige a http). Mide la instalacion, comprueba
+#   que un hash que no casa o una redireccion a http no instalan nada y que el
 #   PATH queda una sola vez aunque se instale dos veces.
 # - publico: la linea real contra la release publicada. Mide la instalacion y
-#   comprueba que sin TC2_VERSION instala la ultima estable (el binario y su
-#   --version, la del tag de /releases/latest) o, si no la hay, falla
-#   diciendo que se use TC2_VERSION.
+#   comprueba que sin TC2_VERSION instala <ultima-estable> (el binario y su
+#   --version) o, si va vacia (no hay release estable), falla diciendo que se
+#   use TC2_VERSION. <ultima-estable> la calcula quien llama con la API de
+#   GitHub, no con el algoritmo de install.sh (4D-87): un oraculo
+#   independiente del producto.
 #
 # La medida va desde antes de lanzar la linea hasta que un proceso nuevo, que
 # lee el PATH como una terminal nueva (sh -l en Unix, el registro en Windows),
 # encuentra tc2 y escribe exactamente "tc2 <version>". Limite: 60 s.
 set -eu
 
-if [ "$#" -ne 4 ]; then
-  echo "Uso: $0 local|publico <url> <TC2_VERSION> <version-del-binario>" >&2
-  exit 2
-fi
+case "$#/${1:-}" in
+  4/local | 5/publico) ;;
+  *)
+    echo "Uso: $0 local <url> <TC2_VERSION> <version-del-binario>" >&2
+    echo "     $0 publico <url> <TC2_VERSION> <version-del-binario> <ultima-estable>" >&2
+    exit 2
+    ;;
+esac
 modo=$1
 url=${2%/}
 export TC2_VERSION="$3"
@@ -168,6 +176,37 @@ hash_alterado() {
   echo "probar: VERDE: un hash que no casa no instala nada"
 }
 
+# 4D-86 (A10-05): una release que redirige a http (el /a-http/ del servidor
+# de release-ensayo.sh) no instala nada. Con curl, --proto-redir no sigue la
+# redireccion; con wget (alpine), install.sh la ve en las cabeceras y borra lo
+# bajado. Solo Unix: install.ps1 no entra en esta tarea.
+redireccion_http() {
+  if [ "$so" = windows ]; then
+    echo "probar: (redireccion a http: solo Unix)"
+    return 0
+  fi
+  if command -v curl >/dev/null 2>&1; then
+    esperado_msg="no se pudo bajar $url/a-http/SHA256SUMS"
+  else
+    esperado_msg="$url/a-http/SHA256SUMS redirige fuera de https"
+  fi
+  export TC2_BASE_URL="$url/a-http"
+  mkdir -p "$tmp/home-http"
+  set +e
+  salida=$(linea_unix "$tmp/home-http" 2>&1)
+  codigo=$?
+  set -e
+  echo "$salida"
+  export TC2_BASE_URL="$url"
+  [ "$codigo" -ne 0 ] || rojo "con una redireccion a http el instalador salio con 0"
+  case "$salida" in
+    *"$esperado_msg"*) ;;
+    *) rojo "con una redireccion a http el instalador fallo, pero sin decir '$esperado_msg'" ;;
+  esac
+  [ ! -e "$tmp/home-http/.local/bin/tc2" ] || rojo "con una redireccion a http quedo tc2 instalado"
+  echo "probar: VERDE: una redireccion a http no instala nada"
+}
+
 path_idempotente() {
   if [ "$so" = windows ]; then
     dest=$(dir_windows "$tmp/dest-doble")
@@ -280,25 +319,10 @@ desinstalar_maquina() {
   echo "probar: VERDE: tc2 desinstalar --maquina deja la maquina como antes de instalar"
 }
 
-# La version de la ultima release estable, como la saca install.sh
-# (ultima_version): la redireccion de /releases/latest a /releases/tag/v<v>.
-# En modo publico, <url> es .../releases/download/<tag>.
-ultima_estable() {
-  latest="${url%/releases/download/*}/releases/latest"
-  if command -v curl >/dev/null 2>&1; then
-    final=$(curl -fsSLI -o /dev/null -w '%{url_effective}' "$latest") || rojo "no se pudo consultar $latest"
-  else
-    final=$(wget -S --spider "$latest" 2>&1 | sed -n 's/^ *[Ll]ocation: *//p' | tail -n 1)
-  fi
-  final=$(printf '%s' "$final" | tr -d '\r')
-  case "$final" in
-    */releases/tag/v*) printf '%s\n' "${final##*/releases/tag/v}" ;;
-    '') rojo "no se pudo consultar $latest" ;;
-    *) rojo "$latest no lleva a ninguna release estable ('$final')" ;;
-  esac
-}
-
-sin_version() {
+# Sin TC2_VERSION se instala <esperada> (la ultima estable segun la API) o,
+# si va vacia, falla diciendo que se use TC2_VERSION y no instala nada.
+sin_version() { # <esperada>
+  esperada=$1
   unset TC2_VERSION
   set +e
   if [ "$so" = windows ]; then
@@ -313,19 +337,21 @@ sin_version() {
   fi
   set -e
   echo "$salida"
-  if [ "$codigo" -ne 0 ]; then
+  if [ -z "$esperada" ]; then
+    [ "$codigo" -ne 0 ] || rojo "sin release estable (segun la API) y sin TC2_VERSION el instalador salio con 0"
     case "$salida" in
       *"no hay ninguna release estable"*TC2_VERSION*) ;;
-      *) rojo "sin TC2_VERSION fallo sin decir que se use TC2_VERSION" ;;
+      *) rojo "sin release estable y sin TC2_VERSION fallo sin decir que se use TC2_VERSION" ;;
     esac
+    [ ! -e "$instalado" ] || rojo "sin release estable y sin TC2_VERSION quedo $instalado"
     echo "probar: VERDE: sin TC2_VERSION y sin release estable, error con el arreglo"
     return 0
   fi
+  [ "$codigo" -eq 0 ] || rojo "sin TC2_VERSION el instalador salio con $codigo, y la ultima estable es $esperada"
   [ -e "$instalado" ] || rojo "sin TC2_VERSION el instalador salio con 0, pero no se instalo $instalado"
-  ultima=$(ultima_estable)
   v=$("$instalado" --version | tr -d '\r')
-  [ "$v" = "tc2 $ultima" ] || rojo "sin TC2_VERSION se instalo '$v', se esperaba 'tc2 $ultima' (la de /releases/latest)"
-  echo "probar: VERDE: sin TC2_VERSION, instala la ultima estable ($ultima)"
+  [ "$v" = "tc2 $esperada" ] || rojo "sin TC2_VERSION se instalo '$v', se esperaba 'tc2 $esperada' (la ultima estable de la API)"
+  echo "probar: VERDE: sin TC2_VERSION, instala la ultima estable ($esperada)"
 }
 
 case "$modo" in
@@ -333,12 +359,13 @@ case "$modo" in
     export TC2_BASE_URL="$url"
     medir
     hash_alterado
+    redireccion_http
     path_idempotente
     desinstalar_maquina
     ;;
   publico)
     medir
-    sin_version
+    sin_version "$5"
     ;;
   *) rojo "modo desconocido: $modo" ;;
 esac
diff --git a/.github/scripts/release-ensayo.sh b/.github/scripts/release-ensayo.sh
new file mode 100644
index 0000000..fc9ada4
--- /dev/null
+++ b/.github/scripts/release-ensayo.sh
@@ -0,0 +1,81 @@
+#!/bin/sh
+# Release de ensayo en 127.0.0.1 (TASK-167, 4D-88): el unico montaje, para el
+# job `instaladores-ensayo` de release.yml y para probar-actualizar.sh.
+# Biblioteca POSIX sh: se carga con `. .github/scripts/release-ensayo.sh` y
+# cada funcion falla con `ensayo: ROJO: ...` y `exit 1`.
+#
+# - ensayo_montar <origen> <destino>: la release de un build (`tc2-*` con sus
+#   `.sha256`) como se publica: los binarios, sin `.sha256`, y SHA256SUMS.
+# - ensayo_malo <release> <destino>: la misma release con el primer caracter
+#   de cada hash de SHA256SUMS cambiado; falla si sale igual que la buena.
+# - ensayo_servir <dir> <puerto> <ruta-de-espera>: sirve <dir> en
+#   http://127.0.0.1:<puerto> en segundo plano, y ademas /a-http/<resto>
+#   responde 302 a http://127.0.0.1:<puerto>/<resto> (una redireccion que no
+#   es a https). Espera hasta 30 s a que <ruta-de-espera> responda y falla si
+#   no. Deja el pid del servidor en ENSAYO_SERVIDOR.
+
+ensayo_rojo() {
+  echo "ensayo: ROJO: $1" >&2
+  exit 1
+}
+
+ensayo_montar() {
+  mkdir -p "$2" || ensayo_rojo "no se pudo crear $2"
+  cp "$1"/tc2-* "$2/" || ensayo_rojo "no hay tc2-* en $1"
+  rm -f "$2"/*.sha256
+  cat "$1"/*.sha256 >"$2/SHA256SUMS" || ensayo_rojo "no hay .sha256 en $1"
+}
+
+ensayo_malo() {
+  mkdir -p "$2" || ensayo_rojo "no se pudo crear $2"
+  cp "$1"/tc2-* "$2/" || ensayo_rojo "no hay tc2-* en $1"
+  awk '{ c = substr($1, 1, 1); print (c == "0" ? "1" : "0") substr($1, 2) "  " $2 }' \
+    "$1/SHA256SUMS" >"$2/SHA256SUMS" || ensayo_rojo "no se pudo leer $1/SHA256SUMS"
+  ! cmp -s "$1/SHA256SUMS" "$2/SHA256SUMS" || ensayo_rojo "el SHA256SUMS alterado es igual al bueno"
+}
+
+ensayo_servir() {
+  ensayo_py=python
+  command -v python >/dev/null 2>&1 || ensayo_py=python3
+  "$ensayo_py" - "$1" "$2" >/dev/null 2>&1 <<'PY' &
+import functools
+import http.server
+import sys
+
+directorio, puerto = sys.argv[1], int(sys.argv[2])
+PREFIJO = "/a-http/"
+
+
+class Manejador(http.server.SimpleHTTPRequestHandler):
+    def redirige(self):
+        if not self.path.startswith(PREFIJO):
+            return False
+        self.send_response(302)
+        destino = "http://127.0.0.1:%d/%s" % (puerto, self.path[len(PREFIJO):])
+        self.send_header("Location", destino)
+        self.send_header("Content-Length", "0")
+        self.end_headers()
+        return True
+
+    def do_GET(self):
+        if not self.redirige():
+            super().do_GET()
+
+    def do_HEAD(self):
+        if not self.redirige():
+            super().do_HEAD()
+
+
+manejador = functools.partial(Manejador, directory=directorio)
+http.server.ThreadingHTTPServer(("127.0.0.1", puerto), manejador).serve_forever()
+PY
+  ENSAYO_SERVIDOR=$!
+  for _ in $(seq 1 30); do
+    if curl -fsS -o /dev/null "http://127.0.0.1:$2/$3"; then
+      return 0
+    fi
+    sleep 1
+  done
+  kill "$ENSAYO_SERVIDOR" 2>/dev/null || true
+  ensayo_rojo "el servidor de 127.0.0.1:$2 no sirve /$3 tras 30 s"
+}
diff --git a/.github/workflows/release.yml b/.github/workflows/release.yml
index ca082c1..800d2f3 100644
--- a/.github/workflows/release.yml
+++ b/.github/workflows/release.yml
@@ -29,6 +29,7 @@ on:
       - .github/scripts/humo.sh
       - .github/scripts/probar-instalador.sh
       - .github/scripts/probar-actualizar.sh
+      - .github/scripts/release-ensayo.sh
       - instalar/**
       - xtask/**
       - crates/distribucion/**
@@ -201,29 +202,19 @@ jobs:
       - uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
         with:
           name: bin-${{ matrix.alias }}
-          path: srv
-      - name: Release de ensayo (y otra con el hash alterado)
-        working-directory: srv
-        run: |
-          cat ./*.sha256 > SHA256SUMS
-          rm ./*.sha256
-          cp ../instalar/install.sh ../instalar/install.ps1 .
-          mkdir malo
-          cp tc2-* malo/
-          awk '{ c = substr($1, 1, 1); print (c == "0" ? "1" : "0") substr($1, 2) "  " $2 }' SHA256SUMS > malo/SHA256SUMS
-          ! cmp -s SHA256SUMS malo/SHA256SUMS
+          path: bin
+      # La release de ensayo (y otra con el hash alterado) con el montaje
+      # comun de .github/scripts/release-ensayo.sh (4D-88).
       - name: Instalador servido en 127.0.0.1
         env:
           VERSION: ${{ needs.preparar.outputs.version }}
           ALPINE: ${{ matrix.alpine }}
         run: |
-          py=python
-          command -v python >/dev/null 2>&1 || py=python3
-          "$py" -m http.server 8765 --bind 127.0.0.1 --directory srv >/dev/null 2>&1 &
-          for _ in $(seq 1 30); do
-            curl -fsS -o /dev/null http://127.0.0.1:8765/SHA256SUMS && break
-            sleep 1
-          done
+          . .github/scripts/release-ensayo.sh
+          ensayo_montar bin srv
+          cp instalar/install.sh instalar/install.ps1 srv/
+          ensayo_malo srv srv/malo
+          ensayo_servir srv 8765 SHA256SUMS
           if [ "$ALPINE" = "true" ]; then
             imagen="$(sed -n 's/^imagen="\(.*\)"$/\1/p' .github/scripts/humo.sh)"
             test -n "$imagen"
@@ -431,11 +422,24 @@ jobs:
           VERSION: ${{ needs.preparar.outputs.version }}
           ALPINE: ${{ matrix.alpine }}
         run: |
+          # La ultima estable que se espera sin TC2_VERSION, por la API y no
+          # con el algoritmo de install.sh (4D-87): un 404 es «no hay
+          # estable» (vacia); cualquier otro fallo para el paso. Se calcula
+          # aqui, fuera del contenedor alpine (alli no hay gh).
+          if ultima=$(gh api "repos/$GITHUB_REPOSITORY/releases/latest" --jq .tag_name 2>gh-error.txt); then
+            ultima=${ultima#v}
+          elif grep -q 'HTTP 404' gh-error.txt; then
+            ultima=""
+          else
+            cat gh-error.txt >&2
+            exit 1
+          fi
+          echo "ultima estable segun la API: '${ultima}'"
           if [ "$ALPINE" = "true" ]; then
             imagen="$(sed -n 's/^imagen="\(.*\)"$/\1/p' .github/scripts/humo.sh)"
             test -n "$imagen"
             docker run --rm -v "$PWD:/w:ro" -w /w "$imagen" \
-              sh .github/scripts/probar-instalador.sh publico "$URL" "${TAG#v}" "$VERSION"
+              sh .github/scripts/probar-instalador.sh publico "$URL" "${TAG#v}" "$VERSION" "$ultima"
           else
-            sh .github/scripts/probar-instalador.sh publico "$URL" "${TAG#v}" "$VERSION"
+            sh .github/scripts/probar-instalador.sh publico "$URL" "${TAG#v}" "$VERSION" "$ultima"
           fi
diff --git a/docs/ci/verificacion-reutilizable.md b/docs/ci/verificacion-reutilizable.md
index e5c102c..fc0eda1 100644
--- a/docs/ci/verificacion-reutilizable.md
+++ b/docs/ci/verificacion-reutilizable.md
@@ -689,7 +689,12 @@ y avisa.
     GitLab tiene un solo archivo de artefactos; la línea va en
     `.tc2/cache-verificacion-<perfil>.txt` dentro de
     `informe-verificacion-<perfil>`, sin la versión del workflow en la clave.
-    Sin pipeline real (D2): solo el lint de la plantilla.
+    Las órdenes sí entran (TASK-167, 4D-93): `órdenes = sha256` de
+    `comando`, `argumentos-<perfil>` y `huella-local` separados por saltos de
+    línea, sin `shell` (GitLab no tiene esa entrada) y sin JSON (no hay `jq`
+    en el runner); la clave queda `sha256(perfil|runner|huella-arbol||órdenes)`.
+    Sin pipeline real (D2): solo el lint de la plantilla y el test de xtask
+    que ejecuta esas líneas.
 
 ## Prueba E2E (2026-11-19, workflow y plantilla en `790b72d`)
 
diff --git a/instalar/install.sh b/instalar/install.sh
index c89213f..d19dca7 100644
--- a/instalar/install.sh
+++ b/instalar/install.sh
@@ -44,12 +44,33 @@ hay() {
   command -v "$1" >/dev/null 2>&1
 }
 
-# descargar <url> <fichero>: solo se aceptan redirecciones a https.
+# destinos <cabeceras>: los Location de la salida de `wget -S`, uno por linea
+# y sin \r.
+destinos() {
+  printf '%s\n' "$1" | sed -n 's/^ *[Ll]ocation: *//p' | tr -d '\r'
+}
+
+# redirecciones_https <cabeceras>: falla si algun Location de `wget -S` no
+# empieza por https:// (uno relativo tambien falla).
+redirecciones_https() {
+  ! destinos "$1" | grep -qv '^https://'
+}
+
+# descargar <url> <fichero>: lo bajado tras una redireccion que no es a https
+# no se usa. curl no la sigue (--proto-redir); wget si la sigue (ni el de GNU
+# ni el de busybox lo limitan), asi que se miran sus cabeceras y, si alguna
+# redireccion no es a https, lo bajado se borra sin usarlo. El sha256 de
+# SHA256SUMS se comprueba despues en los dos casos.
 descargar() {
   if hay curl; then
     curl -fsSL --proto-redir '=https' --retry 3 -o "$2" "$1"
   elif hay wget; then
-    wget -q -O "$2" "$1"
+    # Sin -q: en GNU wget, -q calla tambien las cabeceras de -S.
+    cabeceras=$(wget -S -O "$2" "$1" 2>&1) || return 1
+    redirecciones_https "$cabeceras" || {
+      rm -f "$2"
+      fallo "$1 redirige fuera de https; no se ha usado lo bajado" "instala curl o comprueba la red y el proxy"
+    }
   else
     fallo "no hay curl ni wget" "instala curl (apt-get install curl, apk add curl...) y repite"
   fi
@@ -73,7 +94,9 @@ ultima_version() {
     case "$cabeceras" in
       *HTTP/*) conectado=1 ;;
     esac
-    final=$(printf '%s\n' "$cabeceras" | sed -n 's/^ *[Ll]ocation: *//p' | tail -n 1)
+    redirecciones_https "$cabeceras" ||
+      fallo "$url redirige fuera de https; no se ha usado la respuesta" "instala curl o comprueba la red y el proxy"
+    final=$(destinos "$cabeceras" | tail -n 1)
   else
     fallo "no hay curl ni wget" "instala curl (apt-get install curl, apk add curl...) y repite"
   fi
diff --git a/plantillas/gitlab/verificacion.gitlab-ci.yml b/plantillas/gitlab/verificacion.gitlab-ci.yml
index c350d86..b6ac046 100644
--- a/plantillas/gitlab/verificacion.gitlab-ci.yml
+++ b/plantillas/gitlab/verificacion.gitlab-ci.yml
@@ -86,10 +86,14 @@ variables:
     TC2_INFORME: $CI_PROJECT_DIR/.tc2/informe-verificacion.json
     TC2_HUELLA_ARBOL: "$[[ inputs.huella-arbol ]]"
     TC2_HUELLA_LOCAL: "$[[ inputs.huella-local ]]"
+    TC2_COMANDO: "$[[ inputs.comando ]]"
   # F5-2: la linea `arbol=` solo si el comando salio en verde. Va en
   # after_script (sh), que no cambia el estado del job: en un runner sin sh
   # no hay linea, pero el resultado del perfil es el mismo. `runner` son las
   # etiquetas del runner; la version del workflow va vacia (GitLab no la da).
+  # Las ordenes (comando, argumentos del perfil y huella local) entran en la
+  # clave, como en el workflow: un verde de otras ordenes no se reutiliza
+  # (sin `shell`, que GitLab no tiene, ni JSON: divergencia 17 de la guia).
   # La impacto nunca deja linea (adenda F5-3 de F1-7, D3).
   after_script:
     - |
@@ -100,7 +104,8 @@ variables:
         if [ -n "$TC2_HUELLA_ARBOL" ]; then huella=$(git ls-tree -r HEAD -- $TC2_HUELLA_ARBOL); fi
         huella=$(printf '%s' "$huella" | sha256sum | cut -d' ' -f1)
         runner=$(printf '%s' "$CI_RUNNER_TAGS" | tr -d '[]" ')
-        clave=$(printf '%s|%s|%s|%s' "$TC2_PERFIL" "$runner" "$huella" "" | sha256sum | cut -d' ' -f1)
+        ordenes=$(printf '%s\n%s\n%s' "$TC2_COMANDO" "$TC2_ARGUMENTOS" "$TC2_HUELLA_LOCAL" | sha256sum | cut -d' ' -f1)
+        clave=$(printf '%s|%s|%s|%s|%s' "$TC2_PERFIL" "$runner" "$huella" "" "$ordenes" | sha256sum | cut -d' ' -f1)
         if [ -n "$TC2_HUELLA_LOCAL" ]; then sh -c "$TC2_HUELLA_LOCAL" > .tc2/huella-local.txt; else : > .tc2/huella-local.txt; fi
         local_h=$(sha256sum .tc2/huella-local.txt | cut -d' ' -f1)
         echo "arbol=$arbol perfil=$TC2_PERFIL runner=$runner clave=$clave local=$local_h origen=$CI_COMMIT_SHA ejecutada" | tee ".tc2/cache-verificacion-$TC2_PERFIL.txt"
@@ -117,6 +122,7 @@ verificacion-rapida:
   tags: $[[ inputs.tags-rapida ]]
   variables:
     TC2_PERFIL: rapida
+    TC2_ARGUMENTOS: "$[[ inputs.argumentos-rapida ]]"
   rules:
     - if: $TC2_PERFILES =~ / rapida /
   script:
@@ -127,6 +133,7 @@ verificacion-impacto:
   tags: $[[ inputs.tags-impacto ]]
   variables:
     TC2_PERFIL: impacto
+    TC2_ARGUMENTOS: "$[[ inputs.argumentos-impacto ]]"
   rules:
     - if: $TC2_PERFILES =~ / impacto /
     - if: $CI_PIPELINE_SOURCE == "merge_request_event" && $TC2_COLA_DE_MERGE =~ / true / && $CI_MERGE_REQUEST_EVENT_TYPE != "merge_train" && ($CI_MERGE_REQUEST_TARGET_BRANCH_NAME != "main" || $CI_MERGE_REQUEST_SOURCE_BRANCH_NAME != "develop")
@@ -138,6 +145,7 @@ verificacion-completa:
   tags: $[[ inputs.tags-completa ]]
   variables:
     TC2_PERFIL: completa
+    TC2_ARGUMENTOS: "$[[ inputs.argumentos-completa ]]"
   rules:
     - if: $TC2_PERFILES =~ / completa /
     - if: $CI_PIPELINE_SOURCE == "merge_request_event" && $TC2_COLA_DE_MERGE !~ / true /
@@ -151,6 +159,7 @@ verificacion-pesada:
   tags: $[[ inputs.tags-pesada ]]
   variables:
     TC2_PERFIL: pesada
+    TC2_ARGUMENTOS: "$[[ inputs.argumentos-pesada ]]"
   rules:
     - if: $TC2_PERFILES =~ / pesada /
     - if: $CI_PIPELINE_SOURCE == "merge_request_event" && $CI_MERGE_REQUEST_TARGET_BRANCH_NAME == "main" && $CI_MERGE_REQUEST_SOURCE_BRANCH_NAME == "develop"
````

## Excluido del diff (6 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-167/tarea.md                                                     |  51 -----------
 tareas/{01-en-diseno => 02-en-curso}/TASK-167/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-167/planificacion/plan-final.md                 |   0
 tareas/02-en-curso/TASK-167/tarea.md                                                      | 233 +++++++++++++++++++++++++++++++++++++++++++++++
 tareas/04-terminadas/TASK-021/evidencia/observado.json                                    | 504 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/04-terminadas/TASK-022/evidencia/observado-e2e.json                                |  14 +++
 6 files changed, 751 insertions(+), 51 deletions(-)
````

## Tests del diff (14 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/fixtures/plataforma/github/aprobacion-bot.json" ":(literal)crates/tc2/tests/fixtures/plataforma/github/esperando-checks.json" ":(literal)crates/tc2/tests/fixtures/plataforma/github/observado.json" ":(literal)crates/tc2/tests/fixtures/plataforma/github/plan.json" ":(literal)crates/tc2/tests/fixtures/plataforma/github/sin-aprobacion.json" ":(literal)crates/tc2/tests/fixtures/plataforma/github/sin-cambios.json" ":(literal)crates/tc2/tests/fixtures/plataforma/github/verde.json" ":(literal)crates/tc2/tests/fixtures/plataforma/gitlab/aprobacion-bot.json" ":(literal)crates/tc2/tests/fixtures/plataforma/gitlab/esperando-checks.json" ":(literal)crates/tc2/tests/fixtures/plataforma/gitlab/observado-e2e.json" ":(literal)crates/tc2/tests/fixtures/plataforma/gitlab/plan.json" ":(literal)crates/tc2/tests/fixtures/plataforma/gitlab/sin-aprobacion.json" ":(literal)crates/tc2/tests/fixtures/plataforma/gitlab/sin-cambios.json" ":(literal)crates/tc2/tests/fixtures/plataforma/gitlab/verde.json"
````

````
crates/tc2/tests/fixtures/plataforma/github/aprobacion-bot.json   |   2 +-
 crates/tc2/tests/fixtures/plataforma/github/esperando-checks.json |   2 +-
 crates/tc2/tests/fixtures/plataforma/github/observado.json        | 504 ------------------------------------------------------------------------------------------------------------------------------
 crates/tc2/tests/fixtures/plataforma/github/plan.json             |   2 +-
 crates/tc2/tests/fixtures/plataforma/github/sin-aprobacion.json   |   2 +-
 crates/tc2/tests/fixtures/plataforma/github/sin-cambios.json      |   2 +-
 crates/tc2/tests/fixtures/plataforma/github/verde.json            |   2 +-
 crates/tc2/tests/fixtures/plataforma/gitlab/aprobacion-bot.json   |   2 +-
 crates/tc2/tests/fixtures/plataforma/gitlab/esperando-checks.json |   2 +-
 crates/tc2/tests/fixtures/plataforma/gitlab/observado-e2e.json    |  14 ----
 crates/tc2/tests/fixtures/plataforma/gitlab/plan.json             |   2 +-
 crates/tc2/tests/fixtures/plataforma/gitlab/sin-aprobacion.json   |   2 +-
 crates/tc2/tests/fixtures/plataforma/gitlab/sin-cambios.json      |   2 +-
 crates/tc2/tests/fixtures/plataforma/gitlab/verde.json            |   2 +-
 14 files changed, 12 insertions(+), 530 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `destinos` (instalar/install.sh:49) ~ `destino` (crates/tc2/src/ciclo/liberar.rs:292), `Destino` (crates/tc2/src/estado/pendientes.rs:35), `Destino` (crates/tc2/src/plataforma/deteccion.rs:21) y 1 mas

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `redireccion_http` (.github/scripts/probar-instalador.sh:183) ~ `redirecciones_https` (instalar/install.sh:55)

