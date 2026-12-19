# Peticion de revision — TASK-040a (ronda 1)

- Tarea: TASK-040a — ensayo y preparacion con la 0.23 (parte a de TASK-040)
- Rama revisada: feature/task-040-f4-5-punto-de-relevo
- Rama base: develop
- Commit revisado (HEAD): 71a0a83ed47d9bc934bd93ed4e49ceb5190036ac
- Fecha: 2026-12-19
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-040a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-040a/tarea.md
- tareas/03-en-revision/TASK-040a/planificacion/
- .github/scripts/comprobar-repo.sh
- .github/workflows/ci.yml
- .gitignore

## Commits a revisar (git log develop..HEAD)

````
71a0a83e docs(TASK-040a): resultado, evidencia del ensayo y autorrevision
333d9401 chore(TASK-040a): .gitignore deja versionar .claude/settings.json
c213edc3 ci(TASK-040a): retira las comprobaciones de tareas/ de comprobar-repo
ccf187d4 chore(TASK-040a): TASK-069b vuelve a planificadas
01589df7 chore(TASK-040a): tarea en curso
````

## Diff completo (git diff develop..HEAD)

````diff
diff --git a/.github/scripts/comprobar-repo.sh b/.github/scripts/comprobar-repo.sh
index cc12c5c0..e6675e91 100755
--- a/.github/scripts/comprobar-repo.sh
+++ b/.github/scripts/comprobar-repo.sh
@@ -1,17 +1,16 @@
 #!/usr/bin/env bash
 # CI minima de TaskCodeTwo (TASK-001, F1-0).
 #
-# Comprueba la estructura de tareas/ y los enlaces relativos de la
-# documentacion. Sale con codigo distinto de 0 y una linea por fallo.
+# Comprueba los enlaces relativos de la documentacion. Sale con codigo
+# distinto de 0 y una linea por fallo.
 #
 # Uso: .github/scripts/comprobar-repo.sh [raiz-del-repo]
 #
-# Mientras las tareas vivan en las ramas de codigo (TaskCode 0.16), estas
-# comprobaciones tienen sentido aqui. Cuando la 2.0 las lleve a su rama de
-# estado (F1-1), se moveran o se retiraran.
+# Las comprobaciones de tareas/ (carpetas de estado, frontmatter y
+# dependencias) se retiraron en TASK-040a, como manda el ADR F1-1: con la
+# 2.0 las tareas viven en su rama de estado y las valida tc2.
 
 set -u
-shopt -s nullglob
 
 raiz="${1:-.}"
 cd "$raiz" || { echo "ERROR: no existe la raiz $raiz"; exit 2; }
@@ -22,106 +21,7 @@ fallo() {
   fallos=$((fallos + 1))
 }
 
-# --- a) carpetas de estado -------------------------------------------------
-
-declare -A estado_de_carpeta=(
-  [00-planificadas]=planificada
-  [01-en-diseno]=en-diseno
-  [02-en-curso]=en-curso
-  [03-en-revision]=en-revision
-  [04-terminadas]=terminada
-)
-
-for carpeta in "${!estado_de_carpeta[@]}"; do
-  [[ -d "tareas/$carpeta" ]] || fallo "falta la carpeta tareas/$carpeta"
-done
-
-# --- b) frontmatter de cada tarea ------------------------------------------
-
-declare -A tarea_existe=()   # id -> ruta
-declare -A deps_de=()        # id -> dependencias separadas por espacios
-ntareas=0
-
-for carpeta in "${!estado_de_carpeta[@]}"; do
-  for dir in tareas/"$carpeta"/TASK-*/; do
-    dir="${dir%/}"
-    nombre="${dir##*/}"
-    fichero="$dir/tarea.md"
-    if [[ ! -f "$fichero" ]]; then
-      fallo "$dir no tiene tarea.md"
-      continue
-    fi
-    ntareas=$((ntareas + 1))
-
-    id="" estado="" deps="" en_bloque=0 linea_n=0 cerrado=0 en_deps_bloque=0
-    while IFS= read -r linea || [[ -n "$linea" ]]; do
-      linea="${linea%$'\r'}"
-      linea_n=$((linea_n + 1))
-      if (( linea_n == 1 )); then
-        [[ "$linea" == "---" ]] && en_bloque=1 && continue
-        break
-      fi
-      if [[ "$linea" == "---" ]]; then cerrado=1; break; fi
-      # dependencias en lista de bloque YAML ("- TASK-NNN")
-      if (( en_deps_bloque )); then
-        if [[ "$linea" =~ ^[[:space:]]*-[[:space:]]*\"?([^\"[:space:]]+)\"?[[:space:]]*$ ]]; then
-          deps+=" ${BASH_REMATCH[1]}"
-          continue
-        fi
-        en_deps_bloque=0
-      fi
-      if [[ "$linea" =~ ^id:[[:space:]]*\"?([^\"[:space:]]+)\"?[[:space:]]*$ ]]; then
-        id="${BASH_REMATCH[1]}"
-      elif [[ "$linea" =~ ^estado:[[:space:]]*\"?([^\"[:space:]]+)\"?[[:space:]]*$ ]]; then
-        estado="${BASH_REMATCH[1]}"
-      elif [[ "$linea" =~ ^dependencias:[[:space:]]*\[(.*)\][[:space:]]*$ ]]; then
-        lista="${BASH_REMATCH[1]//,/ }"
-        lista="${lista//\"/}"
-        deps+=" $lista"
-      elif [[ "$linea" =~ ^dependencias:[[:space:]]*$ ]]; then
-        en_deps_bloque=1
-      fi
-    done < "$fichero"
-
-    if (( ! en_bloque )); then
-      fallo "$fichero no abre con frontmatter (---)"
-      continue
-    fi
-    (( cerrado )) || fallo "$fichero: el frontmatter no se cierra con ---"
-
-    if [[ -z "$id" ]]; then
-      fallo "$fichero: falta el campo id"
-    elif [[ "$id" != "$nombre" ]]; then
-      fallo "$fichero: id $id no coincide con la carpeta $nombre"
-    fi
-    if [[ -n "$id" ]]; then
-      if [[ -n "${tarea_existe[$id]:-}" ]]; then
-        fallo "id $id repetido: ${tarea_existe[$id]} y $fichero"
-      else
-        tarea_existe[$id]="$fichero"
-      fi
-      deps_de[$id]="$deps"
-    fi
-
-    esperado="${estado_de_carpeta[$carpeta]}"
-    if [[ -z "$estado" ]]; then
-      fallo "$fichero: falta el campo estado"
-    elif [[ "$estado" != "$esperado" ]]; then
-      fallo "$fichero: estado $estado en la carpeta $carpeta (se espera $esperado)"
-    fi
-  done
-done
-
-# --- c) dependencias existentes --------------------------------------------
-
-for id in "${!deps_de[@]}"; do
-  for dep in ${deps_de[$id]}; do
-    [[ -n "${tarea_existe[$dep]:-}" ]] || fallo "$id depende de $dep, que no existe"
-    [[ "$dep" == "$id" ]] && fallo "$id depende de si misma"
-  done
-done
-
-# --- d) enlaces relativos de la documentacion ------------------------------
+# --- enlaces relativos de la documentacion ------------------------------
 
 nenlaces=0
 comprobar_enlaces() {
@@ -163,5 +63,5 @@ done
 
 # --- resumen ---------------------------------------------------------------
 
-echo "Tareas: $ntareas; enlaces relativos: $nenlaces; fallos: $fallos"
+echo "Enlaces relativos: $nenlaces; fallos: $fallos"
 (( fallos == 0 ))
diff --git a/.github/workflows/ci.yml b/.github/workflows/ci.yml
index 8e38b039..f2eb8c3c 100644
--- a/.github/workflows/ci.yml
+++ b/.github/workflows/ci.yml
@@ -1,5 +1,6 @@
-# CI de TaskCodeTwo. comprobar-repo (TASK-001, F1-0) valida tareas/ y los
-# enlaces de la documentacion; codigo (F2-1) verifica el workspace de Rust en
+# CI de TaskCodeTwo. comprobar-repo (TASK-001, F1-0) valida los enlaces de la
+# documentacion (las comprobaciones de tareas/ se retiraron en TASK-040a,
+# ADR F1-1); codigo (F2-1) verifica el workspace de Rust en
 # los tres sistemas con el mismo comando que en local. F5-1 (TASK-041) entrego
 # el reutilizable `verificacion.yml` (check `verificacion`, cache por arbol de
 # F5-2) para los proyectos; este repo no lo usa para si mismo y sigue con
@@ -29,7 +30,7 @@ jobs:
       - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
         with:
           persist-credentials: false
-      - name: Estructura de tareas/ y enlaces de la documentacion
+      - name: Enlaces de la documentacion
         run: bash .github/scripts/comprobar-repo.sh
 
   codigo:
diff --git a/.gitignore b/.gitignore
index 8377c643..3a49571b 100644
--- a/.gitignore
+++ b/.gitignore
@@ -5,8 +5,10 @@ dist/
 # Logs de los scripts Git-Flow de TaskCode 0.16
 /logs/
 
-# Configuracion local y worktrees de agentes de Claude Code
-.claude/
+# Configuracion local y worktrees de agentes de Claude Code; settings.json
+# se versiona (apaga el plugin legado y pone la status line de tc2)
+.claude/*
+!.claude/settings.json
 
 # IDE y sistema
 .idea/
````

## Excluido del diff (20 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 00-planificadas}/TASK-069b/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 00-planificadas}/TASK-069b/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 00-planificadas}/TASK-069b/tarea.md                                    |  2 +-
 tareas/01-en-diseno/TASK-040a/tarea.md                                                         | 59 -----------------------------------------------------------
 tareas/02-en-curso/TASK-040a/evidencia/busqueda.txt                                            | 29 +++++++++++++++++++++++++++++
 tareas/02-en-curso/TASK-040a/evidencia/config-2.0.yml                                          | 14 ++++++++++++++
 tareas/02-en-curso/TASK-040a/evidencia/desinstalar-simular.txt                                 | 13 +++++++++++++
 tareas/02-en-curso/TASK-040a/evidencia/desinstalar.txt                                         | 13 +++++++++++++
 tareas/02-en-curso/TASK-040a/evidencia/doctor-sin-settings.txt                                 | 13 +++++++++++++
 tareas/02-en-curso/TASK-040a/evidencia/informe-mutacion.txt                                    |  8 ++++++++
 tareas/02-en-curso/TASK-040a/evidencia/informe-restaurado.txt                                  |  1 +
 tareas/02-en-curso/TASK-040a/evidencia/informe.txt                                             |  1 +
 tareas/02-en-curso/TASK-040a/evidencia/plan.txt                                                |  9 +++++++++
 tareas/02-en-curso/TASK-040a/evidencia/plan2.txt                                               | 10 ++++++++++
 tareas/02-en-curso/TASK-040a/evidencia/settings.json                                           |  9 +++++++++
 tareas/02-en-curso/TASK-040a/evidencia/simular-develop-cabecera.txt                            |  3 +++
 tareas/{01-en-diseno => 02-en-curso}/TASK-040a/planificacion/brainstorm/peticion-plan-1.md     |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-040a/planificacion/plan-final.md                     |  0
 tareas/02-en-curso/TASK-040a/tarea.md                                                          | 83 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/ROADMAP.md                                                                              |  6 +++---
 20 files changed, 210 insertions(+), 63 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

