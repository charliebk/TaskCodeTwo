# Peticion de revision — TASK-178 (ronda 1)

- Tarea: TASK-178 — candidatos 4D en el prompt del revisor IA de CI
- Rama revisada: feature/task-178-candidatos-4d-en-el-prompt-del-revisor-i
- Rama base: develop
- Commit revisado (HEAD): 213478eeb4c2fab464d187e6075f86d680512dab
- Fecha: 2026-12-10
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-178 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-178/tarea.md
- tareas/03-en-revision/TASK-178/planificacion/
- .github/workflows/revision-ia.yml
- docs/referencia.en.md
- docs/referencia.md

## Commits a revisar (git log develop..HEAD)

````
213478ee chore(TASK-178): autorrevision
d83b47e9 test(TASK-178): merge-base del head y la opcion --head por la CLI
6e0791fa feat(TASK-178): candidatos 4D del head del PR en el prompt del revisor IA
286a5457 chore(TASK-178): tarea en curso
````

## Diff de tu dominio (3 fichero(s) de 10; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/.github/workflows/revision-ia.yml b/.github/workflows/revision-ia.yml
index 5d8b4924..792f7181 100644
--- a/.github/workflows/revision-ia.yml
+++ b/.github/workflows/revision-ia.yml
@@ -422,6 +422,14 @@ jobs:
               fi
             fi
           } > "$salida/contexto.txt"
+          # TASK-178: los candidatos 4D de la rama, del head del PR leido de
+          # sus objetos con --head (nunca se saca su arbol). Sin candidatos, o
+          # si git o tc2 fallan, no hay seccion y el prompt se compone igual.
+          candidatos=()
+          (cd base && tc2 hallazgos candidatos --base "origin/$BASE" --head "$HEAD_SHA") > "$salida/candidatos.md" 2>/dev/null || :
+          if [ "$(head -n 1 "$salida/candidatos.md")" = "## Candidatos 4D" ]; then
+            candidatos=(--candidatos "$salida/candidatos.md")
+          fi
           for i in $(seq 0 $((n - 1))); do
             rid=$(jq -r ".revisoras[$i].id" "$salida/detalle.json")
             skill=$(jq -r ".revisoras[$i].skill // \"\"" "$salida/detalle.json")
@@ -448,7 +456,7 @@ jobs:
             if [ "$modo" = incremental ]; then partes+=(--abiertos "$salida/abiertos/abiertos-$i.md"); fi
             # F6-7: todo dato del PR o del modelo va en una cerca que no puede
             # cerrar y «Lo que devuelves» (F6-4) va al final, fuera de cercas.
-            tc2 hallazgos prompt --revisora "$rid" --contexto "$salida/contexto.txt" "${partes[@]}" \
+            tc2 hallazgos prompt --revisora "$rid" --contexto "$salida/contexto.txt" "${partes[@]}" "${candidatos[@]}" \
               --diff "$RUNNER_TEMP/diff-$i-cortado.txt" --bytes "$bytes" --tope "$TOPE" --salida "$salida/prompts/$i.md"
             printf '%s\t%s\t%s\n' "$i" "$rid" "$modelo" >> "$salida/prompts/lista.tsv"
           done
diff --git a/docs/referencia.en.md b/docs/referencia.en.md
index baa2bb42..d5070a49 100644
--- a/docs/referencia.en.md
+++ b/docs/referencia.en.md
@@ -188,7 +188,7 @@ tc2 guardar "<message>" <paths...> [--json]
 Peer review tools: validates, groups and summarizes findings.
 
 ```text
-tc2 hallazgos [--json] validar --respuesta <file> --diff <file> --revisora <id> [--informe <report.json>] [--abiertos <open.json>] [--salida <output.json>] [--resumen <output.md>] [--prosa <output.md>] | hallazgos [--json] veredicto --salida <folder> [--hallazgos <validar-output.json>]... [--extra <lines.txt>] [--ronda <ronda.json>] | hallazgos [--json] anterior --check-runs <json>... [--origen <app-id>] | hallazgos [--json] ronda --check-runs <json>... [--anotaciones <json>]... --rutas <nul-file> [--tarea TASK-NNN] [--origen <app-id>] --salida <folder> | hallazgos [--json] abiertos --ronda <ronda.json> --detalle <detail.json> --salida <folder> | hallazgos [--json] desde --anterior <sha> --head <sha> --base <ref> | hallazgos [--json] prompt --revisora <id> --contexto <file> [--skill <SKILL.md>] [--seccion <section.md>] [--abiertos <open.md>] --diff <file> --bytes <n> --tope <n> --salida <prompt.md> | hallazgos [--json] candidatos --base <ref> | hallazgos [--json] auditorias --anterior <audit.md> --nueva <audit.md> | hallazgos [--json] instrucciones
+tc2 hallazgos [--json] validar --respuesta <file> --diff <file> --revisora <id> [--informe <report.json>] [--abiertos <open.json>] [--salida <output.json>] [--resumen <output.md>] [--prosa <output.md>] | hallazgos [--json] veredicto --salida <folder> [--hallazgos <validar-output.json>]... [--extra <lines.txt>] [--ronda <ronda.json>] | hallazgos [--json] anterior --check-runs <json>... [--origen <app-id>] | hallazgos [--json] ronda --check-runs <json>... [--anotaciones <json>]... --rutas <nul-file> [--tarea TASK-NNN] [--origen <app-id>] --salida <folder> | hallazgos [--json] abiertos --ronda <ronda.json> --detalle <detail.json> --salida <folder> | hallazgos [--json] desde --anterior <sha> --head <sha> --base <ref> | hallazgos [--json] prompt --revisora <id> --contexto <file> [--skill <SKILL.md>] [--seccion <section.md>] [--abiertos <open.md>] [--candidatos <candidates.md>] --diff <file> --bytes <n> --tope <n> --salida <prompt.md> | hallazgos [--json] candidatos --base <ref> [--head <ref>] | hallazgos [--json] auditorias --anterior <audit.md> --nueva <audit.md> | hallazgos [--json] instrucciones
 ```
 
 ## identidad
diff --git a/docs/referencia.md b/docs/referencia.md
index f6ba87d2..50a28cf8 100644
--- a/docs/referencia.md
+++ b/docs/referencia.md
@@ -188,7 +188,7 @@ tc2 guardar "<mensaje>" <rutas...> [--json]
 Herramientas de la revision por pares: valida, agrupa y resume hallazgos.
 
 ```text
-tc2 hallazgos [--json] validar --respuesta <fichero> --diff <fichero> --revisora <id> [--informe <informe.json>] [--abiertos <abiertos.json>] [--salida <salida.json>] [--resumen <salida.md>] [--prosa <salida.md>] | hallazgos [--json] veredicto --salida <carpeta> [--hallazgos <salida-de-validar.json>]... [--extra <lineas.txt>] [--ronda <ronda.json>] | hallazgos [--json] anterior --check-runs <json>... [--origen <app-id>] | hallazgos [--json] ronda --check-runs <json>... [--anotaciones <json>]... --rutas <fichero-nul> [--tarea TASK-NNN] [--origen <app-id>] --salida <carpeta> | hallazgos [--json] abiertos --ronda <ronda.json> --detalle <detalle.json> --salida <carpeta> | hallazgos [--json] desde --anterior <sha> --head <sha> --base <ref> | hallazgos [--json] prompt --revisora <id> --contexto <fichero> [--skill <SKILL.md>] [--seccion <seccion.md>] [--abiertos <abiertos.md>] --diff <fichero> --bytes <n> --tope <n> --salida <prompt.md> | hallazgos [--json] candidatos --base <ref> | hallazgos [--json] auditorias --anterior <auditoria.md> --nueva <auditoria.md> | hallazgos [--json] instrucciones
+tc2 hallazgos [--json] validar --respuesta <fichero> --diff <fichero> --revisora <id> [--informe <informe.json>] [--abiertos <abiertos.json>] [--salida <salida.json>] [--resumen <salida.md>] [--prosa <salida.md>] | hallazgos [--json] veredicto --salida <carpeta> [--hallazgos <salida-de-validar.json>]... [--extra <lineas.txt>] [--ronda <ronda.json>] | hallazgos [--json] anterior --check-runs <json>... [--origen <app-id>] | hallazgos [--json] ronda --check-runs <json>... [--anotaciones <json>]... --rutas <fichero-nul> [--tarea TASK-NNN] [--origen <app-id>] --salida <carpeta> | hallazgos [--json] abiertos --ronda <ronda.json> --detalle <detalle.json> --salida <carpeta> | hallazgos [--json] desde --anterior <sha> --head <sha> --base <ref> | hallazgos [--json] prompt --revisora <id> --contexto <fichero> [--skill <SKILL.md>] [--seccion <seccion.md>] [--abiertos <abiertos.md>] [--candidatos <candidatos.md>] --diff <fichero> --bytes <n> --tope <n> --salida <prompt.md> | hallazgos [--json] candidatos --base <ref> [--head <ref>] | hallazgos [--json] auditorias --anterior <auditoria.md> --nueva <auditoria.md> | hallazgos [--json] instrucciones
 ```
 
 ## identidad
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-178/planificacion/brainstorm/peticion-unificador-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-178/planificacion/plan-final.md                       | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-178/tarea.md                                          | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

