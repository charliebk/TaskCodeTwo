# Peticion de revision — TASK-187d (ronda 1)

- Tarea: TASK-187d — comprobar HEAD, switch y montaje (55 min; criterio 4, y 2 y 3 desde el switch) (parte d de TASK-187)
- Rama revisada: feature/task-187-transaccion-vuelta-atras-y-reanudacion-d
- Rama base: develop
- Commit revisado (HEAD): 0d47a97858f5bac0942f928ed1919d62e4e7a44f
- Fecha: 2026-12-12
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-187d (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-187d/tarea.md
- tareas/03-en-revision/TASK-187d/planificacion/
- docs/adr/F1-12-actualizacion-entre-versiones.md

## Commits a revisar (git log develop..HEAD)

````
0d47a978 chore(TASK-187d): autorrevision
f1c70df0 test(TASK-187d): el mismo plan tras la vuelta atras del montaje
81c0991b feat(TASK-187d): comprobar HEAD, switch y montaje con vuelta atras
810877d7 chore(TASK-187d): tarea en curso
805a0bfe merge(TASK-187d): develop en feature/task-187-transaccion-vuelta-atras-y-reanudacion-d para seguir con la parte
````

## Diff de tu dominio (1 fichero(s) de 11; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/adr/F1-12-actualizacion-entre-versiones.md b/docs/adr/F1-12-actualizacion-entre-versiones.md
index 1578053e..c95af2a7 100644
--- a/docs/adr/F1-12-actualizacion-entre-versiones.md
+++ b/docs/adr/F1-12-actualizacion-entre-versiones.md
@@ -446,6 +446,17 @@ algo: sin `tareas-json` la migración se niega (código y ficheros cambiados:
      no hay código nuevo. Hasta que la parte d haga el switch y el montaje,
      un plan válido se ensaya: se escribe hasta `fijar`, se deshace entero y
      sale `rechazada motivo=sin-aplicar`.
+   - *Nota de TASK-187d (2026-12-12, decisiones de Carlos en TASK-187d):*
+     tras `fijar`, si HEAD ya no es el SHA del marcador sale `rechazada
+     motivo=head-movido` (3) sin switch; si no, switch a
+     `actualizar/formato-2` y montaje de `tareas/` con el cerrojo de aplicar
+     ya tomado (`montar_bajo`); un montaje que no es éxito es un fallo. La
+     vuelta atrás empieza por quitar el worktree de la rama de estado sin
+     forzar y volver a la rama previa si HEAD está en
+     `actualizar/formato-2`; los dos pasos se deducen del repo, no del
+     marcador. El ensayo sigue: hasta que existan el criterio (punto 5) y la
+     reanudación, un plan válido hace también el switch y el montaje, lo
+     deshace todo y sale `rechazada motivo=sin-aplicar`.
    - Todo en local: marcador `.git/taskcodetwo/actualizar/previo.json` con la
      rama y el SHA previos; ref de la rama de estado; rama
      `actualizar/formato-2` con un commit que quita `tareas/`, la ignora y
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-187d/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-187d/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-187d/tarea.md                                    | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `quitar_en` (crates/tc2/src/git/worktree.rs:108) ~ `quitar_en` (crates/tc2/src/progreso/mod.rs:311)
- `cambiar` (crates/tc2/src/migrar/aplicar.rs:224) ~ `cambiar` (xtask/src/workflows.rs:1159)
- `tomar` (crates/tc2/src/migrar/aplicar.rs:508) ~ `tomar` (crates/tc2/src/estado/cerrojo.rs:37), `Tomar` (crates/tc2/src/toma/operacion.rs:52), `tocar` (crates/tc2/tests/solape.rs:68) y 1 mas
- `rama` (crates/tc2/src/migrar/aplicar.rs:512) ~ `rama` (crates/tc2/src/alta.rs:379), `rama` (crates/tc2/src/doctor/estado.rs:44), `rama` (crates/tc2/src/toma/operacion.rs:130) y 2 mas

