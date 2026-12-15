# Peticion de revision — TASK-193b (ronda 1)

- Tarea: TASK-193b — release, cli.lock por PR e instalacion real (parte b de TASK-193)
- Rama revisada: feature/task-193-plugin-instalable-desde-el-marketplace-n
- Rama base: develop
- Commit revisado (HEAD): 402fca56b4b0d381f0a6fb5584f07b521e4ab9cf
- Fecha: 2026-12-15
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-193b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-193b/tarea.md
- tareas/03-en-revision/TASK-193b/planificacion/
- .claude-plugin/marketplace.json
- docs/distribucion/instalar.md
- docs/distribucion/releases.md
- instalar/install.ps1
- instalar/install.sh
- plugin/.claude-plugin/plugin.json

## Commits a revisar (git log develop..HEAD)

````
402fca56 chore(TASK-193b): criterios y autorrevision
05b8d3a9 fix(TASK-193b): url https en el marketplace y evidencia de la instalacion real
9e0865a7 feat(TASK-193b): plugin/cli.lock de v0.1.0-rc.1 y su test en xtask
181c8654 fix(TASK-193b): los instaladores aceptan el binario con la version completa de una rc
07b2e7bb feat(TASK-193b): version 0.1.0-rc.1, tag con sufijo en la version es prerelease y orden de release del plugin
1f56b371 chore(TASK-193b): tarea en curso
22592158 merge(TASK-193b): develop en feature/task-193-plugin-instalable-desde-el-marketplace-n para seguir con la parte
````

## Diff de tu dominio (6 fichero(s) de 11; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/.claude-plugin/marketplace.json b/.claude-plugin/marketplace.json
index 04e319ce..f8dcd765 100644
--- a/.claude-plugin/marketplace.json
+++ b/.claude-plugin/marketplace.json
@@ -11,12 +11,12 @@
       "displayName": "TaskCode 2",
       "source": {
         "source": "git-subdir",
-        "url": "charliebk/TaskCodeTwo",
+        "url": "https://github.com/charliebk/TaskCodeTwo.git",
         "path": "plugin",
-        "ref": "plugin-v0.0.0"
+        "ref": "plugin-v0.1.0-rc.1"
       },
       "description": "Tareas con plan aprobado, revision por pares y Git-Flow determinista. Expone el CLI tc2.",
-      "version": "0.0.0",
+      "version": "0.1.0-rc.1",
       "repository": "https://github.com/charliebk/TaskCodeTwo",
       "category": "productivity"
     }
diff --git a/docs/distribucion/instalar.md b/docs/distribucion/instalar.md
index 077b444d..6d34853f 100644
--- a/docs/distribucion/instalar.md
+++ b/docs/distribucion/instalar.md
@@ -476,7 +476,45 @@ Verificado el 2026-12-13 (run 49107490333, release de ensayo servida en
 
 **No verificado:**
 - Máquinas físicas limpias de macOS y Linux: no las hay.
-- La línea contra una release publicada: todavía no hay ninguna.
+- La línea contra una release publicada: la primera es la prerelease
+  `v0.1.0-rc.1` (TASK-193b); la comprueba `verificar-instaladores` en la CI
+  de la release, no una máquina física.
 - El ciclo completo hasta `finish` con PR y aprobación de una persona: lo
   mide el ensayo de la guía (TASK-071b).
-- El canal del marketplace: el plugin no es instalable (hallazgo N6).
+
+## El plugin desde el marketplace
+
+```bash
+claude plugin marketplace add charliebk/TaskCodeTwo
+claude plugin install taskcodetwo@taskcodetwo-marketplace
+```
+
+El marketplace (`.claude-plugin/marketplace.json`, en la rama por defecto)
+instala `plugin/` en el tag `plugin-v<version>`, por HTTPS: no hace falta
+clave SSH de GitHub. El primer `tc2` del plugin baja el binario de la release
+que fija `plugin/cli.lock` y comprueba su sha256 (cómo se publica:
+[releases.md](releases.md)).
+
+Verificado el 2026-12-15 (TASK-193b, hallazgo N6 resuelto) en Windows 11 x64,
+con Claude Code 2.1.347:
+
+- `CLAUDE_CONFIG_DIR` aislado en una carpeta de pruebas, el marketplace
+  añadido desde el clon local de la rama de la tarea (mismo
+  `marketplace.json`) e `install` desde GitHub en `plugin-v0.1.0-rc.1`.
+- Sin ningún `tc2` en el `PATH` y con la caché vacía (`LOCALAPPDATA`
+  aislado), `bin/tc2.cmd version --json` del plugin instalado bajó
+  `tc2-0.1.0-rc.1-win-x64.exe` a `cli/0.1.0-rc.1/` y dio
+  `"version":"0.1.0-rc.1"` y el sha256 `431246c4…9cc5`, el mismo de
+  `cli.lock` y de la attestation (`gh attestation verify`). Después, el
+  lanzador `sh` con la caché ya llena dio `tc2 0.1.0-rc.1`.
+- La configuración real de Claude Code no cambió: ni
+  `~/.claude/plugins/*.json` ni `~/.claude.json` mencionan el plugin o el
+  marketplace después de la prueba.
+
+**No verificado:** `marketplace add charliebk/TaskCodeTwo` desde GitHub:
+clona, pero el `develop` publicado aún no trae `.claude-plugin/` (el local
+iba 140 commits por delante el 2026-12-15); funciona en cuanto se sube.
+macOS y Linux por el marketplace (los lanzadores sí, en
+`lanzador-ensayo`), Windows ARM, `/plugin` dentro de una sesión interactiva
+(se usó la orden `claude plugin`, que es la misma operación) y que las skills
+del plugin se carguen en una sesión.
diff --git a/docs/distribucion/releases.md b/docs/distribucion/releases.md
index 8eed7bce..5df165a4 100644
--- a/docs/distribucion/releases.md
+++ b/docs/distribucion/releases.md
@@ -38,9 +38,11 @@ SmartScreen y macOS pone en cuarentena lo que se descarga con el navegador.
 El workflow `.github/workflows/release.yml` se lanza de dos formas:
 
 - **Tag `v<version>`** (o `v<version>-<sufijo>`, que se publica como
-  prerelease), anotado sobre el merge en `main`. `<version>` tiene que ser la
-  de `Cargo.toml`, y un tag estable tiene que estar sobre un commit de `main`:
-  si no se cumple, el job `preparar` falla y no se publica nada.
+  prerelease). `<version>` tiene que ser la de `Cargo.toml`. Si esa versión
+  ya lleva sufijo (`0.1.0-rc.1`), el tag `v<version>` también es prerelease
+  (TASK-193b). Solo un tag estable tiene que estar sobre un commit de `main`;
+  una prerelease puede ir en la rama de su tarea. Si no se cumple, el job
+  `preparar` falla y no se publica nada.
 - **`workflow_dispatch`, o un push a una rama que toque lo que entra en la
   release** (el workflow, el humo, los instaladores, `xtask`, Cargo): ensayo.
   Compila y prueba los 6 binarios y los instaladores, pero no publica.
@@ -73,7 +75,7 @@ Los mismos pasos se pueden ejecutar en local:
 ```bash
 cargo xtask empaquetar --target x86_64-pc-windows-msvc --salida dist
 cargo xtask sumas dist
-cargo xtask comprobar-tag v0.0.0
+cargo xtask comprobar-tag v0.1.0-rc.1   # dice prerelease
 ```
 
 ## El hash de referencia es el de la CI
@@ -90,8 +92,33 @@ cargo xtask cli-lock rel/SHA256SUMS --tag v2.0.0 > cli.lock
 
 `cli-lock` exige los 6 targets y que el tag case con la versión del workspace
 (como `comprobar-tag`), y escribe el rango de protocolo del CLI
-(`[PROTOCOLO, PROTOCOLO]`, de la caja `crates/distribucion`). Dónde vive el
-`cli.lock` y cómo lo usa el lanzador del plugin es de una tarea posterior.
+(`[PROTOCOLO, PROTOCOLO]`, de la caja `crates/distribucion`).
+
+## El plugin: `cli.lock` y el tag `plugin-v<version>` (TASK-193)
+
+El plugin vive en `plugin/` y se instala desde el marketplace del repo
+(`.claude-plugin/marketplace.json`), que lo pide con `git-subdir` en el tag
+`plugin-v<version>`, nunca en la punta de una rama: la rama por defecto es
+`develop`. El lanzador lee `plugin/cli.lock`, que fija el binario de la
+release `v<version>`; por eso ese tag no puede llevar su propio lock, y el
+plugin tiene un tag aparte. Una release se hace en este orden, todo en la
+rama de su tarea:
+
+1. Subir la versión en `Cargo.toml` (y `Cargo.lock`),
+   `plugin/.claude-plugin/plugin.json` y `.claude-plugin/marketplace.json`
+   (`version` y `ref: plugin-v<version>`). `cargo test -p tc2 --test plugin`
+   lo comprueba.
+2. Tag anotado `v<version>` y push: publica la release y la verifica.
+3. `plugin/cli.lock` desde el `SHA256SUMS` publicado (arriba) y commit;
+   `cargo test -p xtask` exige que sea el de la versión del workspace.
+4. Tag anotado `plugin-v<version>` sobre ese commit y push; comprobar con
+   `git ls-remote --tags origin plugin-v<version>`.
+5. Solo entonces se integra la rama en `develop`: el marketplace de la rama
+   por defecto nunca apunta a un tag que no existe. La siguiente versión de
+   desarrollo se sube en la tarea de la siguiente release, no antes.
+
+Ningún tag se mueve ni se borra después de empujarlo: lo que instala el
+marketplace y los hashes de `cli.lock` dependen de ellos.
 
 ## Cómo se verifica un binario descargado
 
diff --git a/instalar/install.ps1 b/instalar/install.ps1
index 4ccf0eb8..6a88d6c5 100644
--- a/instalar/install.ps1
+++ b/instalar/install.ps1
@@ -176,7 +176,8 @@ function Install-Tc2 {
     if ($version -notmatch '^[0-9A-Za-z.\-]+$') {
         Fallo "version no valida: '$version'" 'usa una version como 2.0.0 o 2.0.0-rc.1'
     }
-    # Un tag de prerelease es v<version>-<sufijo>; el binario lleva <version>.
+    # Un tag de prerelease es v<version>-<sufijo>; el binario lleva <version>,
+    # salvo que la version ya traiga el sufijo (abajo, con SHA256SUMS).
     $versionBin = ($version -split '-', 2)[0]
     $base = $env:TC2_BASE_URL
     if (-not $base) {
@@ -207,6 +208,18 @@ function Install-Tc2 {
         Decir "instalando tc2 $version ($aliasP12) desde $base"
         $sumas = Join-Path $tmp 'SHA256SUMS'
         Get-Descarga "$base/SHA256SUMS" $sumas
+        # Una version con sufijo propio (0.1.0-rc.1, TASK-193b) publica
+        # tc2-<version>-*: si SHA256SUMS lo trae, ese es el binario.
+        $completo = "tc2-$version-$aliasP12.exe"
+        if ($versionBin -cne $version) {
+            foreach ($linea in [IO.File]::ReadAllLines($sumas)) {
+                $partes = $linea -split '  ', 2
+                if ($partes.Count -eq 2 -and $partes[1] -ceq $completo) {
+                    $versionBin = $version
+                    $fichero = $completo
+                }
+            }
+        }
         $esperados = @()
         foreach ($linea in [IO.File]::ReadAllLines($sumas)) {
             $partes = $linea -split '  ', 2
diff --git a/instalar/install.sh b/instalar/install.sh
index 9c813abe..4a3c9a2a 100644
--- a/instalar/install.sh
+++ b/instalar/install.sh
@@ -263,7 +263,8 @@ main() {
   case "$version" in
     '' | *[!0-9A-Za-z.-]*) fallo "version no valida: '$version'" "usa una version como 2.0.0 o 2.0.0-rc.1" ;;
   esac
-  # Un tag de prerelease es v<version>-<sufijo>; el binario lleva <version>.
+  # Un tag de prerelease es v<version>-<sufijo>; el binario lleva <version>,
+  # salvo que la version ya traiga el sufijo (abajo, con SHA256SUMS).
   version_bin=${version%%-*}
   base=${TC2_BASE_URL:-https://github.com/$REPO/releases/download/v$version}
   base=${base%/}
@@ -305,6 +306,14 @@ main() {
   decir "instalando tc2 $version ($alias_p12) desde $base"
   descargar "$base/SHA256SUMS" "$tmp/SHA256SUMS" ||
     fallo "no se pudo bajar $base/SHA256SUMS" "comprueba la version en https://github.com/$REPO/releases y la conexion"
+  # Una version con sufijo propio (0.1.0-rc.1, TASK-193b) publica
+  # tc2-<version>-*: si SHA256SUMS lo trae, ese es el binario.
+  completo="tc2-$version-$alias_p12"
+  if [ "$version_bin" != "$version" ] &&
+    awk -v f="$completo" '$2 == f { e = 1 } END { exit !e }' "$tmp/SHA256SUMS"; then
+    version_bin=$version
+    fichero=$completo
+  fi
   esperado=$(awk -v f="$fichero" '$2 == f { print $1 }' "$tmp/SHA256SUMS")
   lineas=$(printf '%s\n' "$esperado" | grep -c .) || lineas=0
   if [ "$lineas" -ne 1 ]; then
diff --git a/plugin/.claude-plugin/plugin.json b/plugin/.claude-plugin/plugin.json
index 510409e7..b0356a7a 100644
--- a/plugin/.claude-plugin/plugin.json
+++ b/plugin/.claude-plugin/plugin.json
@@ -1,7 +1,7 @@
 {
   "name": "taskcodetwo",
   "displayName": "TaskCode 2",
-  "version": "0.0.0",
+  "version": "0.1.0-rc.1",
   "description": "TaskCode 2: tareas con plan aprobado, revision por pares y Git-Flow determinista. Expone el CLI tc2.",
   "author": {
     "name": "charlie.bk"
````

## Excluido del diff (9 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
Cargo.lock                                                                                                    |  6 +++---
 plugin/cli.lock                                                                                               | 13 +++++++++++++
 tareas/{01-en-diseno => 02-en-curso}/TASK-193b/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-193b/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-193b/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-193b/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-193b/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-193b/planificacion/plan-final.md                                    |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-193b/tarea.md                                                       | 21 ++++++++++++++-------
 9 files changed, 30 insertions(+), 10 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

