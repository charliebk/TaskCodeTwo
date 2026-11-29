# Peticion de revision — TASK-168 (ronda 1)

- Tarea: TASK-168 — Regla 4D: Menores de codigo
- Rama revisada: fix/task-168-regla-4d-menores-de-codigo
- Rama base: develop
- Commit revisado (HEAD): 36dfe528739c40e9155f124a46abb3f48b36693a
- Fecha: 2026-11-29
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-168 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-168/tarea.md
- tareas/03-en-revision/TASK-168/planificacion/
- crates/tc2/esquemas/hallazgos.schema.json
- docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md

## Commits a revisar (git log develop..HEAD)

````
36dfe52 chore(TASK-168): resultado y autorrevision
b78e5bb fix(TASK-168): 4D-97 y 4D-103 avisos de clippy de los tests nuevos
382edb2 fix(TASK-168): 4D-104 ExitCode desde Resultado::codigo en main.rs
66173e7 fix(TASK-168): 4D-103 --json en cualquier posicion en todas las ordenes
6787bbd fix(TASK-168): 4D-102 lib.rs usa tablero::carpeta_actual
c42b3f5 fix(TASK-168): 4D-96 y 4D-97 esquema de respuesta y tabla de subordenes
65a6dce fix(TASK-168): 4D-98 4D-100 y 4D-101 envoltorios y ayudante de tests
125cc25 fix(TASK-168): 4D-95 y 4D-99 cabeceras de hallazgos y recursos
b5978ee chore(TASK-168): tarea en curso
````

## Diff de tu dominio (2 fichero(s) de 13; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/esquemas/hallazgos.schema.json b/crates/tc2/esquemas/hallazgos.schema.json
index bdc8f28..0cc84f2 100644
--- a/crates/tc2/esquemas/hallazgos.schema.json
+++ b/crates/tc2/esquemas/hallazgos.schema.json
@@ -31,13 +31,12 @@
   },
   "$defs": {
     "respuesta": {
-      "description": "contenido del unico bloque json de la respuesta de la revisora: la lista de hallazgos (vacia si no hay ninguno) o, en una ronda incremental (F6-6), un objeto con los hallazgos nuevos y los cierres de abiertos",
+      "description": "contenido del unico bloque json de la respuesta de la revisora: la lista de hallazgos (vacia si no hay ninguno) o, en una ronda incremental (F6-6), un objeto con los hallazgos nuevos y los cierres de abiertos (las dos claves son opcionales: sin hallazgos es una lista vacia, MEN-4 de TASK-052)",
       "oneOf": [
         { "$ref": "#/$defs/lista-hallazgos" },
         {
           "type": "object",
           "additionalProperties": false,
-          "required": ["hallazgos"],
           "properties": {
             "hallazgos": { "$ref": "#/$defs/lista-hallazgos" },
             "cierres": {
diff --git a/docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md b/docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md
index 4cab27a..3faacb5 100644
--- a/docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md
+++ b/docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md
@@ -438,7 +438,10 @@ para esta PoC: **no verificado** en la plataforma.
      bloquea). Es solo para la persona: el canal fiable es la clave
      `parecidas=` de la línea de stdout y del JSON. Con `--json`, stderr sigue
      siendo esa línea en texto plano, fuera del JSON.
-   - `--json` con la misma información, para CI.
+   - `--json` con la misma información, para CI. **Adenda (TASK-168,
+     4D-103)**: `--json` se acepta en cualquier posición tras la orden, en
+     todas, y un valor literal `--json` no se puede pasar (una ruta así va
+     como `./--json`).
 5. **Códigos de salida** (extienden los de F1-2; propuestos, los fija F2-3):
 
    | Código | Resultado | Qué hace quien lo recibe | Observado en la PoC |
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-168/tarea.md                                                     |  52 -----------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-168/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-168/planificacion/plan-final.md                 |   0
 tareas/02-en-curso/TASK-168/tarea.md                                                      | 234 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 234 insertions(+), 52 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

