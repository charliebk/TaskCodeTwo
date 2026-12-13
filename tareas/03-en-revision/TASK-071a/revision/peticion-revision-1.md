# Peticion de revision — TASK-071a (ronda 1)

- Tarea: TASK-071a — workflow de instalacion limpia y primera tarea en CI (parte a de TASK-071)
- Rama revisada: feature/task-071-f9-9a-prueba-de-instalacion-en-maquinas
- Rama base: develop
- Commit revisado (HEAD): 471d9cef017442021e0822298ef4687f88b1994c
- Fecha: 2026-12-13
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-071a (criterios de aceptacion y plan)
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
informe de esta ronda (informe-revision-1.md), sin borrar la
peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-071a/tarea.md
- tareas/03-en-revision/TASK-071a/planificacion/
- .github/scripts/primera-tarea.sh
- .github/workflows/release.yml
- docs/distribucion/instalar.md

## Commits a revisar (git log develop..HEAD)

````
471d9cef chore(TASK-071a): autorrevision
817a808e docs(TASK-071a): instalar.md con lo verificado en la primera tarea limpia
5dceb284 fix(TASK-071a): primera-tarea en ubuntu-latest sin quitar /usr/bin del PATH
4b89b808 feat(TASK-071a): F9-9a primera tarea en maquina limpia en release.yml
76163423 chore(TASK-071a): tarea en curso
````

## Diff completo (git diff develop..HEAD)

````diff
diff --git a/.github/scripts/primera-tarea.sh b/.github/scripts/primera-tarea.sh
new file mode 100644
index 00000000..50af1a99
--- /dev/null
+++ b/.github/scripts/primera-tarea.sh
@@ -0,0 +1,170 @@
+#!/bin/sh
+# Primera tarea en una maquina lo mas limpia posible (TASK-071a, F9-9a).
+# POSIX sh: corre en los runners (Windows con el sh de Git).
+#
+# Uso: primera-tarea.sh <url> <TC2_VERSION> <sistema>
+#
+# - <url>: la release de ensayo servida en 127.0.0.1 con release-ensayo.sh
+#   (install.sh, install.ps1, SHA256SUMS y el binario tc2-*).
+# - <sistema>: el nombre que sale en la linea final (windows, macos, linux).
+#
+# Antes de medir, quita del PATH lo que una maquina limpia no trae (gh, node,
+# npm) y falla si sigue ahi. Despues, por dos canales:
+#
+# - ejecutable: baja el binario, comprueba su hash con SHA256SUMS y arranca
+#   `tc2 --version`; con un SHA256SUMS alterado no deja nada ejecutable.
+# - linea: la linea de una sola orden (sh o PowerShell) con un HOME nuevo.
+#
+# Con el tc2 de la linea, la primera tarea en un repo nuevo con un remoto
+# bare: `doctor`, `init`, `new` y `plan`. `plan` necesita una plataforma
+# (GitHub o GitLab) y aqui no la hay (hallazgo N8 de la auditoria externa del
+# 2026-12-13): se anota hasta donde llega, con su motivo, sin darlo por bueno
+# ni por malo. El ciclo completo, con PR y aprobacion de una persona, lo mide
+# el ensayo de docs/guia.md (TASK-071b).
+#
+# Ultima linea: `primera-tarea ok segundos=N sistema=S alcanzado=O tope=P
+# motivo=M`. En rojo si algo de lo anterior falla o si pasa de LIMITE.
+set -eu
+
+[ "$#" -eq 3 ] || {
+  echo "Uso: $0 <url> <TC2_VERSION> <sistema>" >&2
+  exit 2
+}
+url=${1%/}
+version=$2
+sistema=$3
+LIMITE=900
+tmp=$(mktemp -d)
+# TC2_NO_MODIFY_PATH se respeta: con 1 (ensayo en una maquina de verdad) la
+# linea no toca el PATH del usuario; el runner lo deja sin poner.
+unset TC2_INSTALL_DIR || true
+
+rojo() {
+  echo "primera-tarea: ROJO: $1" >&2
+  exit 1
+}
+
+case "$(uname -s)" in
+  MINGW* | MSYS* | CYGWIN*) so=windows ;;
+  *) so=unix ;;
+esac
+
+# --- Entorno limpio ----------------------------------------------------------
+
+limpio=""
+viejo_ifs=$IFS
+IFS=:
+for d in $PATH; do
+  quitar=no
+  for h in gh gh.exe node node.exe npm npm.cmd; do
+    [ -e "$d/$h" ] && quitar=si
+  done
+  [ "$quitar" = si ] && continue
+  limpio="${limpio:+$limpio:}$d"
+done
+IFS=$viejo_ifs
+PATH=$limpio
+export PATH
+for h in gh node npm; do
+  if command -v "$h" >/dev/null 2>&1; then
+    rojo "$h sigue en el PATH: $(command -v "$h")"
+  fi
+done
+command -v git >/dev/null 2>&1 || rojo "sin git no hay primera tarea"
+echo "primera-tarea: PATH sin gh, node ni npm; git $(git --version)"
+
+# --- Canal ejecutable --------------------------------------------------------
+
+bajar() { # <url> <destino>
+  curl -fsSL "$1" -o "$2"
+}
+
+hash_de() { # <fichero>
+  if command -v sha256sum >/dev/null 2>&1; then
+    sha256sum "$1" | cut -d' ' -f1
+  else
+    shasum -a 256 "$1" | cut -d' ' -f1
+  fi
+}
+
+bajar "$url/SHA256SUMS" "$tmp/SHA256SUMS"
+binario=$(awk '{print $2}' "$tmp/SHA256SUMS" | sed 's/^\*//' | head -n 1)
+[ -n "$binario" ] || rojo "SHA256SUMS no nombra ningun binario"
+ejecutable() { # <SHA256SUMS> <dir>
+  mkdir -p "$2"
+  bajar "$url/$binario" "$2/$binario"
+  esperado=$(awk -v b="$binario" '{n = $2; sub(/^\*/, "", n)} n == b {print $1}' "$1")
+  if [ "$(hash_de "$2/$binario")" != "$esperado" ]; then
+    rm -f "$2/$binario"
+    return 1
+  fi
+  chmod +x "$2/$binario"
+}
+inicio=$(date +%s)
+ejecutable "$tmp/SHA256SUMS" "$tmp/exe" || rojo "el hash del binario no casa con SHA256SUMS"
+salida=$("$tmp/exe/$binario" --version | tr -d '\r')
+[ "$salida" = "tc2 $version" ] || rojo "el ejecutable dice '$salida', no 'tc2 $version'"
+echo "primera-tarea: canal=ejecutable ok segundos=$(($(date +%s) - inicio)) binario=$binario"
+
+awk '{ c = substr($1, 1, 1); print (c == "0" ? "1" : "0") substr($1, 2) "  " $2 }' \
+  "$tmp/SHA256SUMS" >"$tmp/SHA256SUMS.malo"
+if ejecutable "$tmp/SHA256SUMS.malo" "$tmp/exe-malo"; then
+  rojo "con un SHA256SUMS alterado el binario quedo ejecutable"
+fi
+[ ! -e "$tmp/exe-malo/$binario" ] || rojo "con un SHA256SUMS alterado el binario quedo en disco"
+echo "primera-tarea: canal=ejecutable con hash alterado: no queda nada"
+
+# --- Canal linea y primera tarea ---------------------------------------------
+
+export TC2_BASE_URL="$url"
+export TC2_VERSION="$version"
+inicio=$(date +%s)
+if [ "$so" = windows ]; then
+  powershell.exe -NoProfile -ExecutionPolicy Bypass -Command "irm '$url/install.ps1' | iex"
+  tc2="$(cygpath -u "$LOCALAPPDATA")/taskcodetwo/bin/tc2.exe"
+else
+  mkdir -p "$tmp/home"
+  curl -fsSL "$url/install.sh" | HOME="$tmp/home" SHELL=/bin/sh sh
+  tc2="$tmp/home/.local/bin/tc2"
+fi
+unset TC2_BASE_URL TC2_VERSION
+[ -x "$tc2" ] || rojo "la linea no dejo $tc2"
+salida=$("$tc2" --version | tr -d '\r')
+[ "$salida" = "tc2 $version" ] || rojo "tras la linea, tc2 dice '$salida'"
+echo "primera-tarea: canal=linea ok segundos=$(($(date +%s) - inicio))"
+
+git init -q --bare -b develop "$tmp/remoto.git"
+git clone -q "$tmp/remoto.git" "$tmp/repo" 2>/dev/null
+cd "$tmp/repo"
+git config user.email primera-tarea@example.invalid
+git config user.name primera-tarea
+git commit -q --allow-empty -m raiz
+git push -q origin HEAD:develop
+
+alcanzado=linea
+tope=""
+motivo=""
+paso() { # <nombre> <orden...>: la corre; si falla, deja tope y motivo
+  nombre=$1
+  shift
+  if "$@" >"$tmp/salida" 2>&1; then
+    tr -d '\r' <"$tmp/salida" | tail -n 3
+    alcanzado=$nombre
+    return 0
+  fi
+  tr -d '\r' <"$tmp/salida" | tail -n 3
+  tope=$nombre
+  motivo=$(tr -d '\r' <"$tmp/salida" | sed -n 's/.* motivo=\([^ ]*\).*/\1/p' | head -n 1)
+  return 1
+}
+# doctor antes de init avisa de lo que falta: se muestra, no corta.
+"$tc2" doctor 2>&1 | tr -d '\r' | tail -n 3 || true
+paso init "$tc2" init &&
+  paso new "$tc2" new "Primera tarea" --objetivo "Probar la instalacion" --criterio "Hecho" &&
+  paso plan "$tc2" plan TASK-001 || true
+
+segundos=$(($(date +%s) - inicio))
+[ "$alcanzado" = new ] || [ "$alcanzado" = plan ] ||
+  rojo "la primera tarea no llego a new (alcanzado=$alcanzado tope=$tope motivo=$motivo)"
+[ "$segundos" -le "$LIMITE" ] || rojo "la primera tarea tardo $segundos s (limite $LIMITE)"
+echo "primera-tarea ok segundos=$segundos sistema=$sistema alcanzado=$alcanzado tope=${tope:-ninguno} motivo=${motivo:-ninguno}"
diff --git a/.github/workflows/release.yml b/.github/workflows/release.yml
index 0fe65ae6..b04ed68e 100644
--- a/.github/workflows/release.yml
+++ b/.github/workflows/release.yml
@@ -32,6 +32,7 @@ on:
       - .github/scripts/probar-actualizar.sh
       - .github/scripts/release-ensayo.sh
       - .github/scripts/probar-lanzador.sh
+      - .github/scripts/primera-tarea.sh
       - plugin/**
       - instalar/**
       - xtask/**
@@ -227,6 +228,64 @@ jobs:
             sh .github/scripts/probar-instalador.sh local http://127.0.0.1:8765 "$VERSION" "$VERSION"
           fi
 
+  # Primera tarea en la maquina lo mas limpia posible (TASK-071a, F9-9a): sin
+  # gh, node ni npm en el PATH, instala por el ejecutable (con su hash) y por
+  # la linea de una orden, y recorre doctor, init, new y plan en un repo nuevo
+  # (.github/scripts/primera-tarea.sh). Un runner no es una maquina limpia; el
+  # contenedor ubuntu pelado solo trae git, curl y certificados.
+  primera-tarea:
+    name: primera-tarea (${{ matrix.alias }}${{ matrix.contenedor && ', contenedor' || '' }})
+    needs: [preparar, build]
+    runs-on: ${{ matrix.runner }}
+    timeout-minutes: 20
+    permissions:
+      contents: read
+    strategy:
+      fail-fast: false
+      matrix:
+        include:
+          - { alias: win-x64, runner: windows-latest, sistema: windows, contenedor: false }
+          - { alias: darwin-arm64, runner: macos-latest, sistema: macos, contenedor: false }
+          - { alias: linux-x64, runner: ubuntu-latest, sistema: linux, contenedor: false }
+          - { alias: linux-x64, runner: ubuntu-latest, sistema: linux-pelado, contenedor: true }
+    steps:
+      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
+        with:
+          persist-credentials: false
+          sparse-checkout: |
+            .github/scripts
+            instalar
+      - uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
+        with:
+          name: bin-${{ matrix.alias }}
+          path: bin
+      - name: Primera tarea
+        env:
+          VERSION: ${{ needs.preparar.outputs.version }}
+          SISTEMA: ${{ matrix.sistema }}
+          CONTENEDOR: ${{ matrix.contenedor }}
+        run: |
+          . .github/scripts/release-ensayo.sh
+          ensayo_montar bin srv
+          cp instalar/install.sh instalar/install.ps1 srv/
+          ensayo_servir srv 8765 SHA256SUMS
+          if [ "$CONTENEDOR" = "true" ]; then
+            docker run --rm --network host -v "$PWD:/w:ro" -w /w ubuntu:24.04 sh -c \
+              "apt-get update -qq && apt-get install -y -qq --no-install-recommends git curl ca-certificates >/dev/null && sh .github/scripts/primera-tarea.sh http://127.0.0.1:8765 '$VERSION' '$SISTEMA'"
+          else
+            # En ubuntu-latest gh vive en /usr/bin con git y el resto del
+            # sistema: quitar el directorio del PATH dejaria sin git. El
+            # runner se tira al acabar, asi que aqui se borran esos binarios;
+            # el script nunca borra nada (tambien corre en maquinas reales).
+            if [ "$RUNNER_OS" = "Linux" ]; then
+              for h in gh node npm; do
+                p="$(command -v "$h" || true)"
+                case "$p" in /usr/bin/*) sudo rm -f "$p" ;; esac
+              done
+            fi
+            sh .github/scripts/primera-tarea.sh http://127.0.0.1:8765 "$VERSION" "$SISTEMA"
+          fi
+
   # `tc2 actualizar --cli` de punta a punta (TASK-027, F2-12): instala el
   # binario del build (vX) con el instalador de una linea y lo actualiza a vY,
   # el mismo codigo recompilado con la version siguiente; las dos releases (y
diff --git a/docs/distribucion/instalar.md b/docs/distribucion/instalar.md
index 76c65672..077b444d 100644
--- a/docs/distribucion/instalar.md
+++ b/docs/distribucion/instalar.md
@@ -449,5 +449,34 @@ los procesos y el autoborrado en memoria (nunca los de la máquina), y en
 de usuario y el `tc2.exe` en marcha. Hasta el primer push con ese paso, **no
 verificado** en CI (TASK-078).
 
-Los runners no son máquinas limpias (traen curl, gh y Node). La prueba en
-máquinas limpias de verdad es de F9-9a (TASK-071).
+Los runners no son máquinas limpias (traen curl, gh y Node). El job
+`primera-tarea` de `release.yml` (F9-9a, TASK-071a) se acerca todo lo que
+puede, con `.github/scripts/primera-tarea.sh`:
+
+- Antes de medir, quita `gh`, `node` y `npm` del PATH y falla si siguen. En
+  `ubuntu-latest` borra sus binarios de `/usr/bin`, solo en el runner.
+- Instala por los dos canales:
+  - **Ejecutable**: lo baja, comprueba el hash con `SHA256SUMS` y lo arranca.
+    Con un `SHA256SUMS` alterado no queda nada.
+  - **Línea de una orden.**
+- Recorre `doctor`, `init`, `new` y `plan` en un repo nuevo con un remoto
+  bare. Tope: 15 minutos.
+
+Verificado el 2026-12-13 (run 49107490333, release de ensayo servida en
+127.0.0.1). En todos, `plan` para con `motivo=origin`: sin plataforma
+(GitHub o GitLab) no hay `plan` ni `start`, el hallazgo N8 de
+[la auditoría externa](../auditoria/AUDITORIA-EXTERNA-2026-12-13.md).
+
+| Sistema | Runner | Ejecutable | Línea | Primera tarea hasta `new` |
+|---|---|---|---|---|
+| Windows | `windows-latest` | sí | sí | 6 s |
+| macOS | `macos-latest` | sí | sí | 4 s |
+| Linux | `ubuntu-latest` | sí | sí | 0 s |
+| Linux | contenedor `ubuntu:24.04` con solo git, curl y certificados | sí | sí | 0 s |
+
+**No verificado:**
+- Máquinas físicas limpias de macOS y Linux: no las hay.
+- La línea contra una release publicada: todavía no hay ninguna.
+- El ciclo completo hasta `finish` con PR y aprobación de una persona: lo
+  mide el ensayo de la guía (TASK-071b).
+- El canal del marketplace: el plugin no es instalable (hallazgo N6).
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-071a/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-071a/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-071a/tarea.md                                    | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `rojo` (.github/scripts/primera-tarea.sh:42) ~ `rojo` (.github/scripts/probar-actualizar.sh:34), `rojo` (.github/scripts/probar-instalador.sh:42), `rojo` (.github/scripts/probar-lanzador.sh:40) y 2 mas
- `bajar` (.github/scripts/primera-tarea.sh:78) ~ `bajar` (.github/scripts/probar-instalador.sh:54)
- `ejecutable` (.github/scripts/primera-tarea.sh:93) ~ `ejecutable` (crates/tc2/src/version.rs:65), `ejecutable` (crates/tc2/tests/seguridad.rs:96)
- `paso` (.github/scripts/primera-tarea.sh:147) ~ `Paso` (crates/tc2/src/auto/fase.rs:44), `paso` (crates/tc2/src/auto/mod.rs:169), `paso` (crates/tc2/src/estado/montaje.rs:189) y 13 mas

