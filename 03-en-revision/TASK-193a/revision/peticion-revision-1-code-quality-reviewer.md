# Peticion de revision — TASK-193a (ronda 1)

- Tarea: TASK-193a — manifiestos, test xtask y ensayo con la forma real (parte a de TASK-193)
- Rama revisada: feature/task-193-plugin-instalable-desde-el-marketplace-n
- Rama base: develop
- Commit revisado (HEAD): b420b4c9518fb1cb8e5caa88b4f5d5bbcdfed103
- Fecha: 2026-12-15
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-193a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-193a/tarea.md
- tareas/03-en-revision/TASK-193a/planificacion/
- .claude-plugin/marketplace.json
- .github/scripts/probar-lanzador.sh
- plugin/.claude-plugin/plugin.json

## Commits a revisar (git log develop..HEAD)

````
b420b4c9 chore(TASK-193a): autorrevision y criterios
27e9da71 feat(TASK-193a): manifiestos del plugin y del marketplace, test y ensayo con la forma real
a1ad42fe chore(TASK-193a): tarea en curso
````

## Diff de tu dominio (3 fichero(s) de 4; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/.claude-plugin/marketplace.json b/.claude-plugin/marketplace.json
new file mode 100644
index 00000000..04e319ce
--- /dev/null
+++ b/.claude-plugin/marketplace.json
@@ -0,0 +1,24 @@
+{
+  "name": "taskcodetwo-marketplace",
+  "owner": {
+    "name": "charlie.bk",
+    "url": "https://github.com/charliebk"
+  },
+  "description": "Marketplace de TaskCode 2. El plugin se instala desde el tag plugin-v<version>, que lleva el cli.lock de esa release.",
+  "plugins": [
+    {
+      "name": "taskcodetwo",
+      "displayName": "TaskCode 2",
+      "source": {
+        "source": "git-subdir",
+        "url": "charliebk/TaskCodeTwo",
+        "path": "plugin",
+        "ref": "plugin-v0.0.0"
+      },
+      "description": "Tareas con plan aprobado, revision por pares y Git-Flow determinista. Expone el CLI tc2.",
+      "version": "0.0.0",
+      "repository": "https://github.com/charliebk/TaskCodeTwo",
+      "category": "productivity"
+    }
+  ]
+}
diff --git a/.github/scripts/probar-lanzador.sh b/.github/scripts/probar-lanzador.sh
index 8938c33e..804783cc 100755
--- a/.github/scripts/probar-lanzador.sh
+++ b/.github/scripts/probar-lanzador.sh
@@ -10,7 +10,7 @@
 #   SHA256SUMS de los 6 builds.
 #
 # Sirve la release en 127.0.0.1 (release-ensayo.sh) y, con un plugin de
-# ensayo (los lanzadores de plugin/bin y ese cli.lock) y una cache vacia en
+# ensayo (todo plugin/ del repo y ese cli.lock) y una cache vacia en
 # cada caso, comprueba:
 # 1. C1: el primer uso baja el binario a cli/<version>/, `version --json` da
 #    la version y el sha256 del build, no quedan temporales, y despues sin
@@ -67,11 +67,16 @@ lanzar() {
   fi
 }
 
-# plugin_de <dir> <cli.lock>: un plugin de ensayo con los lanzadores del repo.
+# plugin_de <dir> <cli.lock>: un plugin de ensayo con la forma real, la que
+# instala el marketplace (`git-subdir` con `path: plugin`, TASK-193a): todo
+# plugin/ del repo, con su .claude-plugin/plugin.json, y ese cli.lock junto a
+# bin/.
 plugin_de() {
   mkdir -p "$1"
-  cp -R "$raiz/plugin/bin" "$1/"
+  cp -R "$raiz/plugin/." "$1/"
   cp "$2" "$1/cli.lock"
+  [ -f "$1/.claude-plugin/plugin.json" ] || rojo "el plugin montado no tiene .claude-plugin/plugin.json"
+  [ "$so" = windows ] || [ -x "$1/bin/tc2" ] || rojo "el plugin montado pierde el bit de ejecucion de bin/tc2"
 }
 
 # ficheros_en <cache>: los ficheros que hay en la cache (vacio si ninguno).
diff --git a/plugin/.claude-plugin/plugin.json b/plugin/.claude-plugin/plugin.json
new file mode 100644
index 00000000..510409e7
--- /dev/null
+++ b/plugin/.claude-plugin/plugin.json
@@ -0,0 +1,12 @@
+{
+  "name": "taskcodetwo",
+  "displayName": "TaskCode 2",
+  "version": "0.0.0",
+  "description": "TaskCode 2: tareas con plan aprobado, revision por pares y Git-Flow determinista. Expone el CLI tc2.",
+  "author": {
+    "name": "charlie.bk"
+  },
+  "repository": "https://github.com/charliebk/TaskCodeTwo",
+  "license": "MIT",
+  "keywords": ["git-flow", "tareas", "revision-por-pares", "tc2"]
+}
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-193a/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-193a/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-193a/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-193a/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-193a/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-193a/planificacion/plan-final.md                                    |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-193a/tarea.md                                                       | 15 +++++++++++----
 7 files changed, 11 insertions(+), 4 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

