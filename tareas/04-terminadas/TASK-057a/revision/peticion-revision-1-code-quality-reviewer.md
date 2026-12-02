# Peticion de revision — TASK-057a (ronda 1)

- Tarea: TASK-057a — CHANGELOG en la rama de estado al publicar una release (parte a de TASK-057)
- Rama revisada: feature/task-057-f7-4-changelog-generado-al-publicar-no-e
- Rama base: develop
- Commit revisado (HEAD): d4ad2f952b7d66fb7ce6f657a532c230edb4e8f7
- Fecha: 2026-12-02
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-057a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-057a/tarea.md
- tareas/03-en-revision/TASK-057a/planificacion/
- crates/tc2/esquemas/config.schema.json

## Commits a revisar (git log develop..HEAD)

````
d4ad2f95 docs(TASK-057a): autorrevision 4D
8b958e9c test(TASK-057a): CHANGELOG de la release en la rama de estado y finish sin tocarlo
6be03c2c feat(TASK-057a): CHANGELOG en la rama de estado al publicar una release
689d5283 chore(TASK-057a): tarea en curso
````

## Diff de tu dominio (1 fichero(s) de 9; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/esquemas/config.schema.json b/crates/tc2/esquemas/config.schema.json
index bf7057b3..a62fcb1d 100644
--- a/crates/tc2/esquemas/config.schema.json
+++ b/crates/tc2/esquemas/config.schema.json
@@ -27,7 +27,7 @@
           "escribe": {
             "description": "lo unico que un genera puede escribir; obligatoria en genera, prohibida en comprueba",
             "items": {
-              "description": "ruta normalizada bajo tareas/, sin \\, :, comodines, caracteres de control, nombres reservados de Windows, .git, ~ ni punto o espacio al final de un segmento; nunca tareas/ entera, tareas/ROADMAP.md ni tareas/TASK-NNN/ (sin distinguir mayusculas)",
+              "description": "ruta normalizada bajo tareas/, sin \\, :, comodines, caracteres de control, nombres reservados de Windows, .git, ~ ni punto o espacio al final de un segmento; nunca tareas/ entera, tareas/ROADMAP.md, tareas/CHANGELOG.md ni tareas/TASK-NNN/ (sin distinguir mayusculas)",
               "minLength": 1,
               "type": "string"
             },
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-057a/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-057a/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-057a/tarea.md                                    | 10 +++++++++-
 3 files changed, 9 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `con_seccion` (crates/tc2/src/release/changelog.rs:40) ~ `con_seleccion` (crates/tc2/src/plan/mod.rs:351), `con_seleccion` (crates/tc2/src/revision/operacion.rs:84), `con_seleccion` (crates/tc2/src/seleccion/orden.rs:290)
- `nueva` (crates/tc2/src/release/changelog.rs:91) ~ `nueva` (crates/tc2/src/alta.rs:54), `nueva` (crates/tc2/src/alta.rs:323), `nueva` (crates/tc2/src/ciclo/liberar.rs:83) y 62 mas
- `nombre` (crates/tc2/src/release/changelog.rs:101) ~ `nombre` (crates/tc2/src/alta.rs:402), `nombre` (crates/tc2/src/auto/fase.rs:24), `nombre` (crates/tc2/src/carril.rs:39) y 53 mas
- `anotacion` (crates/tc2/src/release/changelog.rs:104) ~ `anotacion` (crates/tc2/src/alta.rs:405), `anotacion` (crates/tc2/src/ciclo/liberar.rs:225), `anotacion` (crates/tc2/src/ciclo/liberar.rs:302) y 33 mas
- `exige_red` (crates/tc2/src/release/changelog.rs:107) ~ `exige_red` (crates/tc2/src/alta.rs:408), `exige_red` (crates/tc2/src/ciclo/liberar.rs:229), `exige_red` (crates/tc2/src/ciclo/liberar.rs:312) y 30 mas
- `aplicar` (crates/tc2/src/release/changelog.rs:112) ~ `aplica` (crates/tc2/src/inventario.rs:779), `aplicar` (crates/tc2/src/alta.rs:412), `aplicar` (crates/tc2/src/ciclo/liberar.rs:234) y 36 mas
- `publicar` (crates/tc2/src/release/changelog.rs:127) ~ `publicar` (crates/tc2/src/git/remoto.rs:341), `publicar` (crates/tc2/src/revision/mod.rs:146)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `notas` (crates/tc2/src/release/changelog.rs:142) ~ `rutas` (crates/tc2/src/hallazgos/ronda.rs:411): 100 %
- `notas` (crates/tc2/src/release/changelog.rs:142) ~ `etiquetas` (crates/tc2/src/plan/roles.rs:223): 100 %

