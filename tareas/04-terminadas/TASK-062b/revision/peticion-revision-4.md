# Peticion de revision — TASK-062b (ronda 4)

- Tarea: TASK-062b — guía de una página y ensayo cronometrado (parte b de TASK-062)
- Rama revisada: feature/task-062-f8-5-guia-de-una-pagina-y-referencia-gen
- Rama base: develop
- Commit revisado (HEAD): 0f4390a455ed2826739a72c8fb48900a931c6ab2
- Fecha: 2026-12-08
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-062b (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 6455120a0f07b1b8d773acfcba940d17b7a55c36 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (4 hallazgo(s)))

## Instrucciones para el agente revisor (verificacion acotada)

Eres un revisor INDEPENDIENTE del agente que implemento. La rama ya paso una
revision completa: esta ronda verifica las correcciones de la ronda anterior,
no vuelve a revisar la rama entera ni los MENORES de la ronda anterior (tu
tabla solo trae CRITICOS e IMPORTANTES). Haz esto, y nada mas:

1. Comprueba, uno por uno, que cada hallazgo pendiente de tu tabla de abajo
   queda resuelto por el diff de esta ronda (los marcados `corregido` tambien:
   verificalo, no lo des por bueno). Para un CRITICO o IMPORTANTE, reproduce el
   fallo original y comprueba que ya no ocurre; puedes leer el repo entero si la
   causa no esta en el diff.
2. Ejecuta la suite (o el comando de verificacion del proyecto) sobre el commit
   revisado y di el resultado: verificar sin ejecutar no vale. Si esta peticion
   ya trae la verificacion de la ronda en verde para ese mismo commit, no la
   repitas: cita ese resultado y corre solo los tests de lo que verificas.
3. Busca en el diff de esta ronda el fallo que la correccion abre: es justo
   donde se cuelan los fallos nuevos. Si encuentras uno, construye el caso que
   lo rompe antes de reportarlo.

Solo abre un hallazgo NUEVO si es CRITICO o si lo introduce la propia correccion
(algo que el diff de esta ronda rompe). Lo demas que veas fuera de eso va como
nota al final del informe, no en la tabla: no abre otra ronda.

Clasifica cada hallazgo como
CRITICO (perdida de datos, corrupcion de estado, el comando hace lo
contrario de lo que dice), IMPORTANTE (comportamiento incorrecto en un
caso real, no de borde) o MENOR (todo lo demas). Un "sin hallazgos"
explicito tambien vale; inventar hallazgos, no. En la tabla, cada hallazgo pendiente que ya este
resuelto va como `corregido`; el que no, `abierto`. Vuelca tu salida en el
informe de esta ronda (informe-revision-4.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-062b/tarea.md
- tareas/03-en-revision/TASK-062b/planificacion/
- docs/guia.en.md
- docs/guia.md

## Hallazgos de la ronda 3 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-3 | IMPORTANTE | corregido | docs/guia.md y docs/guia.en.md (paso 5, `## Resultado`) | informe-revision-3-code-quality-reviewer.md |
| IMP-4 | IMPORTANTE | corregido | docs/guia.md y docs/guia.en.md (paso 5, `git -C tareas ...`) | informe-revision-3-code-quality-reviewer.md |

## Commits a revisar (git log 6455120a0f07b1b8d773acfcba940d17b7a55c36..HEAD)

````
0f4390a4 chore(TASK-062b): ronda extra 4 decidida por Carlos
469b09af chore(TASK-062b): informes y veredictos de la ronda 3
395a98a1 fix(TASK-062b): ronda 3, el Resultado se sube desde la raiz del proyecto
f269b59f chore(TASK-062b): peticion de revision ronda 3
````

## Diff desde la ronda anterior (git diff 6455120a0f07b1b8d773acfcba940d17b7a55c36..HEAD)

````diff
diff --git a/docs/guia.en.md b/docs/guia.en.md
index ca28426a..763b7d51 100644
--- a/docs/guia.en.md
+++ b/docs/guia.en.md
@@ -70,9 +70,10 @@ tc2 review TASK-001
 
 `review` pushes the branch and opens the PR/MR, which starts in CI the peer
 review of an independent agent. With the checks green, a person who is not the
-agent approves the PR/MR. Before closing, write in `## Resultado` of
-`tareas/TASK-001/tarea.md` what was done and what was not; push it to the state
-branch: `git -C tareas commit -am Resultado; git -C tareas push origin HEAD`.
+agent approves the PR/MR. Before closing, from the project root (not the task
+folder), write in `## Resultado` of `tareas/TASK-001/tarea.md` what was done and
+what was not; push it to the state branch: `git -C tareas commit -am Resultado;
+git -C tareas push origin HEAD`.
 
 ```text
 tc2 finish TASK-001
@@ -93,8 +94,7 @@ tc2 status
 tc2 ayuda review
 ```
 
-`status` summarizes the state of the project; `tc2 ayuda <command>` gives its
-usage. Every error says what to do to fix it.
+`status` sums up the project, `tc2 ayuda <command>` its usage; errors say what to do.
 
 > Coexistence: `taskctl` is TaskCode 0.16, the previous version. In a repo with
 > `tc2`, do not use it for the tasks: the commands in this guide are the `tc2` ones.
diff --git a/docs/guia.md b/docs/guia.md
index 4af64873..545f807c 100644
--- a/docs/guia.md
+++ b/docs/guia.md
@@ -70,9 +70,10 @@ tc2 review TASK-001
 
 `review` sube la rama y abre el PR/MR, que lanza en la CI la revisión por pares
 de un agente independiente. Con los checks en verde, una persona que no sea el
-agente aprueba el PR/MR. Antes de cerrar, escribe en `## Resultado` de
-`tareas/TASK-001/tarea.md` qué se hizo y qué no, y súbelo a la rama de estado:
-`git -C tareas commit -am Resultado; git -C tareas push origin HEAD`. Entonces:
+agente aprueba el PR/MR. Antes de cerrar, vuelve a la raíz del proyecto (no a
+la carpeta de la tarea), escribe en `## Resultado` de `tareas/TASK-001/tarea.md`
+qué se hizo y qué no, y súbelo a la rama de estado: `git -C tareas commit -am
+Resultado; git -C tareas push origin HEAD`. Entonces:
 
 ```text
 tc2 finish TASK-001
@@ -93,8 +94,7 @@ tc2 status
 tc2 ayuda review
 ```
 
-`status` resume el estado del proyecto; `tc2 ayuda <orden>` da su uso. Cada
-error dice qué hacer para arreglarlo.
+`status` resume el proyecto, `tc2 ayuda <orden>` da su uso y cada error, qué hacer.
 
 > Convivencia: `taskctl` es TaskCode 0.16, la versión anterior. En un repo con
 > `tc2` no lo uses para las tareas: las órdenes de esta guía son las de `tc2`.
````

## Excluido del diff (5 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 6455120a0f07b1b8d773acfcba940d17b7a55c36..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/03-en-revision/TASK-062b/revision/informe-revision-3-code-quality-reviewer.md  |  40 ++++++++++++++++++++++++
 tareas/03-en-revision/TASK-062b/revision/informe-revision-3-rust-wasm-reviewer.md     |  41 +++++++++++++++++++++++++
 tareas/03-en-revision/TASK-062b/revision/peticion-revision-3-code-quality-reviewer.md | 178 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-062b/revision/peticion-revision-3-rust-wasm-reviewer.md    | 174 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-062b/tarea.md                                              |   9 +++++-
 5 files changed, 441 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

