# Peticion de revision — TASK-089b (ronda 1)

- Tarea: TASK-089b — formula pura y `tc2 metricas --acierto` (parte b de TASK-089)
- Rama revisada: feature/task-089-f8-6-medicion-del-acierto-de-skills-agen
- Rama base: develop
- Commit revisado (HEAD): 3fa980d9d577661f2c95d03ff62bdbb2ba81dd50
- Fecha: 2026-12-09
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-089b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-089b/tarea.md
- tareas/03-en-revision/TASK-089b/planificacion/
- docs/referencia.en.md
- docs/referencia.md

## Commits a revisar (git log develop..HEAD)

````
3fa980d9 chore(TASK-089b): autorrevision
d19e046e test(TASK-089b): el peor del test no coincide con el desempate alfabetico
0ff78d78 feat(TASK-089b): tc2 metricas --acierto con la formula de rinde peor para su coste
68aceeb7 chore(TASK-089b): tarea en curso
d56e7ce4 merge(TASK-089b): develop en feature/task-089-f8-6-medicion-del-acierto-de-skills-agen para seguir con la parte
````

## Diff de tu dominio (2 fichero(s) de 7; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/referencia.en.md b/docs/referencia.en.md
index 7eb8ef04..47499c76 100644
--- a/docs/referencia.en.md
+++ b/docs/referencia.en.md
@@ -217,7 +217,7 @@ tc2 lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <name> [--reanud
 Measures time per phase, rounds, findings and tokens per task and per version.
 
 ```text
-tc2 metricas [--json] [--por-version | --informe X.Y.Z] [--hasta YYYY-MM-DD] [--repo DIR]...
+tc2 metricas [--json] [--por-version | --informe X.Y.Z | --acierto] [--hasta YYYY-MM-DD] [--repo DIR]...
 ```
 
 ## new
diff --git a/docs/referencia.md b/docs/referencia.md
index 441ff0bd..d1dc4ae6 100644
--- a/docs/referencia.md
+++ b/docs/referencia.md
@@ -217,7 +217,7 @@ tc2 lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <nombre> [--rean
 Mide tiempo por fase, rondas, hallazgos y tokens por tarea y por version.
 
 ```text
-tc2 metricas [--json] [--por-version | --informe X.Y.Z] [--hasta AAAA-MM-DD] [--repo DIR]...
+tc2 metricas [--json] [--por-version | --informe X.Y.Z | --acierto] [--hasta AAAA-MM-DD] [--repo DIR]...
 ```
 
 ## new
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-089b/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-089b/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-089b/tarea.md                                    | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Grupo` (crates/tc2/src/metricas/acierto.rs:174) ~ `grupos` (crates/tc2/src/tablero.rs:110)
- `Veredicto` (crates/tc2/src/metricas/acierto.rs:186) ~ `Veredicto` (crates/tc2/src/desinstalar/maquina.rs:364), `Veredicto` (crates/tc2/src/hallazgos/mod.rs:1531), `veredicto` (crates/tc2/src/hallazgos/mod.rs:1632) y 2 mas
- `texto` (crates/tc2/src/metricas/acierto.rs:199) ~ `texto` (crates/tc2/src/actualizar_cli.rs:391), `texto` (crates/tc2/src/config/claves.rs:100), `texto` (crates/tc2/src/config/claves.rs:181) y 40 mas
- `Conjunto` (crates/tc2/src/metricas/acierto.rs:219) ~ `conjunto` (crates/tc2/src/solape.rs:446)
- `puntos` (crates/tc2/src/metricas/acierto.rs:241) ~ `Punto` (crates/tc2/src/progreso/fichero.rs:40), `punto` (crates/tc2/src/progreso/linea.rs:68)
- `media` (crates/tc2/src/metricas/acierto.rs:293) ~ `medir` (.github/scripts/probar-instalador.sh:111), `medir` (crates/tc2/src/estimacion/mod.rs:299), `medir` (crates/tc2/src/transcripcion.rs:228) y 1 mas
- `veredicto` (crates/tc2/src/metricas/acierto.rs:299) ~ `Veredicto` (crates/tc2/src/desinstalar/maquina.rs:364), `Veredicto` (crates/tc2/src/hallazgos/mod.rs:1531), `veredicto` (crates/tc2/src/hallazgos/mod.rs:1632) y 2 mas
- `medir` (crates/tc2/src/metricas/acierto.rs:327) ~ `medir` (.github/scripts/probar-instalador.sh:111), `medir` (crates/tc2/src/estimacion/mod.rs:299), `pedir` (crates/tc2/src/plataforma/conexion.rs:125) y 1 mas
- `tarea` (crates/tc2/src/metricas/acierto.rs:383) ~ `tarea` (crates/tc2/src/ciclo/operacion.rs:122), `tarea` (crates/tc2/src/lote/mod.rs:876), `tarea` (crates/tc2/src/lote/planificar.rs:143) y 9 mas

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `Veredicto` (crates/tc2/src/metricas/acierto.rs:186) ~ `veredicto` (crates/tc2/src/metricas/acierto.rs:299)
- `media` (crates/tc2/src/metricas/acierto.rs:293) ~ `medir` (crates/tc2/src/metricas/acierto.rs:327)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `Grupo` (crates/tc2/src/metricas/acierto.rs:174) ~ `CierreAceptado` (crates/tc2/src/hallazgos/mod.rs:428): 100 %
- `Conjunto` (crates/tc2/src/metricas/acierto.rs:219) ~ `Rechazo` (crates/tc2/src/hallazgos/mod.rs:440): 95 %

