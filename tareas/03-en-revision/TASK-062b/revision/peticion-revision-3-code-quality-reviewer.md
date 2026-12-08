# Peticion de revision — TASK-062b (ronda 3)

- Tarea: TASK-062b — guía de una página y ensayo cronometrado (parte b de TASK-062)
- Rama revisada: feature/task-062-f8-5-guia-de-una-pagina-y-referencia-gen
- Rama base: develop
- Commit revisado (HEAD): 6455120a0f07b1b8d773acfcba940d17b7a55c36
- Fecha: 2026-12-08
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-062b (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde ce2d067227ef231134e04b178893e89d346b8b05 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (6 hallazgo(s)))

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
informe de esta ronda (informe-revision-3-code-quality-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-062b/tarea.md
- tareas/03-en-revision/TASK-062b/planificacion/
- crates/tc2/tests/referencia.rs
- docs/guia.en.md
- docs/guia.md

## Hallazgos de la ronda 2 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | docs/guia.md y docs/guia.en.md (paso 4) | informe-revision-2-code-quality-reviewer.md |
| IMP-2 | IMPORTANTE | corregido | docs/guia.md y docs/guia.en.md (paso 5) | informe-revision-2-code-quality-reviewer.md |
| IMP-3 | IMPORTANTE | corregido | docs/guia.md y docs/guia.en.md (paso 5, `## Resultado`) | informe-revision-2-code-quality-reviewer.md |

## Commits a revisar (git log ce2d067227ef231134e04b178893e89d346b8b05..HEAD)

````
6455120a chore(TASK-062b): ronda extra 3 decidida por Carlos
48888e19 chore(TASK-062b): seguimiento TASK-184 anotado
0f2fc29c chore(TASK-062b): informes y veredictos de la ronda 2
1db08dd4 fix(TASK-062b): ronda 2, Resultado a la rama de estado y rutas no son skills
b0339f71 chore(TASK-062b): peticion de revision ronda 2
````

## Diff desde la ronda anterior (git diff ce2d067227ef231134e04b178893e89d346b8b05..HEAD)

````diff
diff --git a/docs/guia.en.md b/docs/guia.en.md
index 4c121b38..ca28426a 100644
--- a/docs/guia.en.md
+++ b/docs/guia.en.md
@@ -60,7 +60,7 @@ message (outside that folder you would be on `develop`):
 tc2 guardar "Fix the license link" README.md
 ```
 
-You do not need to type `git`: `tc2` makes the commits, branches and pushes.
+Except the `## Resultado` of step 5, `tc2` makes the commits, branches and pushes.
 
 ## 5. Review and close (gate 2)
 
@@ -69,10 +69,10 @@ tc2 review TASK-001
 ```
 
 `review` pushes the branch and opens the PR/MR, which starts in CI the peer
-review of an independent agent. When the checks are green, a team member who
-is not the agent approves the PR/MR on the platform. Before closing, write in
-`## Resultado` of the `tarea.md` (in `tareas/TASK-001/`) what was done and
-what was left undone. Then:
+review of an independent agent. With the checks green, a person who is not the
+agent approves the PR/MR. Before closing, write in `## Resultado` of
+`tareas/TASK-001/tarea.md` what was done and what was not; push it to the state
+branch: `git -C tareas commit -am Resultado; git -C tareas push origin HEAD`.
 
 ```text
 tc2 finish TASK-001
diff --git a/docs/guia.md b/docs/guia.md
index b403ac54..4af64873 100644
--- a/docs/guia.md
+++ b/docs/guia.md
@@ -60,7 +60,7 @@ mensaje (fuera de esa carpeta irías a `develop`):
 tc2 guardar "Corrige el enlace de la licencia" README.md
 ```
 
-No hace falta escribir `git`: `tc2` hace los commits, las ramas y los push.
+Salvo el `## Resultado` del paso 5, `tc2` hace los commits, las ramas y los push.
 
 ## 5. Revisión y cierre (puerta 2)
 
@@ -69,10 +69,10 @@ tc2 review TASK-001
 ```
 
 `review` sube la rama y abre el PR/MR, que lanza en la CI la revisión por pares
-de un agente independiente. Cuando los checks estén en verde, una persona del
-equipo que no sea el agente aprueba el PR/MR en la plataforma. Antes de cerrar,
-escribe en `## Resultado` del `tarea.md` (en `tareas/TASK-001/`) qué se hizo y
-qué quedó sin hacer. Entonces:
+de un agente independiente. Con los checks en verde, una persona que no sea el
+agente aprueba el PR/MR. Antes de cerrar, escribe en `## Resultado` de
+`tareas/TASK-001/tarea.md` qué se hizo y qué no, y súbelo a la rama de estado:
+`git -C tareas commit -am Resultado; git -C tareas push origin HEAD`. Entonces:
 
 ```text
 tc2 finish TASK-001
````

## Excluido del diff (5 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff ce2d067227ef231134e04b178893e89d346b8b05..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/03-en-revision/TASK-062b/revision/informe-revision-2-code-quality-reviewer.md  |  37 +++++++++++++++++++++
 tareas/03-en-revision/TASK-062b/revision/informe-revision-2-rust-wasm-reviewer.md     |  43 ++++++++++++++++++++++++
 tareas/03-en-revision/TASK-062b/revision/peticion-revision-2-code-quality-reviewer.md | 189 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-062b/revision/peticion-revision-2-rust-wasm-reviewer.md    | 184 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-062b/tarea.md                                              |  15 +++++++--
 5 files changed, 466 insertions(+), 2 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff ce2d067227ef231134e04b178893e89d346b8b05..HEAD -- ":(literal)crates/tc2/tests/referencia.rs"
````

````
crates/tc2/tests/referencia.rs | 6 +++++-
 1 file changed, 5 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

