# Peticion de revision — TASK-126 (ronda 1)

- Tarea: TASK-126 — Seguimiento de F3-13: historia=sin-log en new e import y generador de la paridad
- Rama revisada: fix/task-126-seguimiento-de-f3-13-historia-sin-log-en
- Rama base: develop
- Commit revisado (HEAD): 3ce1c1749b98e69625f810dc6607abb14fd36db9
- Fecha: 2026-11-30
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-126 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-126/tarea.md
- tareas/03-en-revision/TASK-126/planificacion/
- .gitattributes
- crates/tc2/tests/fixtures/estimacion/generar-paridad.py

## Commits a revisar (git log develop..HEAD)

````
3ce1c174 chore(TASK-126): criterios, resultado y autorrevision
64c05520 test(TASK-126): generador de la paridad con la PoC de F1-17 en el repo
6dc4a82f fix(TASK-126): historia=sin-log en new, import e import --simular
5b6b76c2 chore(TASK-126): tarea en curso
````

## Diff de tu dominio (2 fichero(s) de 8; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/.gitattributes b/.gitattributes
index 4c029b1d..c0b51f7d 100644
--- a/.gitattributes
+++ b/.gitattributes
@@ -24,3 +24,6 @@ crates/tc2/tests/fixtures/roadmap/** -text
 *.ps1 text eol=lf
 plugin/bin/* text eol=lf
 plugin/bin/*.cmd text eol=crlf
+# Paridad con la PoC de F1-17 (TASK-126): generar-paridad.py --comprobar
+# compara el fixture byte a byte con lo que genera.
+crates/tc2/tests/fixtures/estimacion/* text eol=lf
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-126/tarea.md                                                     | 44 --------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-126/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-126/planificacion/plan-final.md                 |  0
 tareas/02-en-curso/TASK-126/tarea.md                                                      | 95 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 95 insertions(+), 44 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/fixtures/estimacion/generar-paridad.py"
````

````
crates/tc2/tests/fixtures/estimacion/generar-paridad.py | 261 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 1 file changed, 261 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `commits` (crates/tc2/src/alta.rs:374) ~ `commit` (crates/tc2/src/estado/lectura.rs:75), `commit` (crates/tc2/tests/plataforma_gitlab_e2e.rs:106), `Commits` (crates/tc2/src/estimacion/historico.rs:24)
- `commits` (crates/tc2/src/toma/operacion.rs:121) ~ `commit` (crates/tc2/src/estado/lectura.rs:75), `commit` (crates/tc2/tests/plataforma_gitlab_e2e.rs:106), `Commits` (crates/tc2/src/estimacion/historico.rs:24)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `commits` (crates/tc2/src/alta.rs:374) ~ `commits` (crates/tc2/src/toma/operacion.rs:121)

