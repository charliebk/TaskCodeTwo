# Peticion de revision — TASK-061c (ronda 1)

- Tarea: TASK-061c — orden tc2 espejo (parte c de TASK-061)
- Rama revisada: feature/task-061-f8-4-espejo-opcional-en-issues-de-github
- Rama base: develop
- Commit revisado (HEAD): 8ebdcd4ead8eee123fd6034423aa267236046026
- Fecha: 2026-12-08
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-061c (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-061c/tarea.md
- tareas/03-en-revision/TASK-061c/planificacion/
- docs/adr/F1-13-adaptador-de-plataforma.md

## Commits a revisar (git log develop..HEAD)

````
8ebdcd4e chore(TASK-061c): criterios y autorrevision
3aeb8f56 feat(TASK-061c): orden tc2 espejo con el tablero en un issue
f1bf2e8c chore(TASK-061c): tarea en curso
2360e7a6 merge(TASK-061c): develop en feature/task-061-f8-4-espejo-opcional-en-issues-de-github para seguir con la parte
````

## Diff de tu dominio (1 fichero(s) de 9; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/adr/F1-13-adaptador-de-plataforma.md b/docs/adr/F1-13-adaptador-de-plataforma.md
index 02f5b7ad..4d5b7da1 100644
--- a/docs/adr/F1-13-adaptador-de-plataforma.md
+++ b/docs/adr/F1-13-adaptador-de-plataforma.md
@@ -637,5 +637,16 @@ del 2026-12-08 en el plan de TASK-061.
   defecto `rechazada motivo=no-soportada` del trait
   se conserva para un tercer proveedor (decisión de la persona en el plan
   de TASK-061b).
-- **La orden** `tc2 espejo` y el cuerpo (texto de `board` sin hora ni marcas
-  de inactividad) son de TASK-061c.
+- **La orden** `tc2 espejo [--json]` (TASK-061c, módulo `espejo.rs`): lee el
+  estado como `board` (trae antes la rama de estado), exige el token de la
+  persona (con el de agente, `espejo rechazada motivo=identidad` sin llamar a
+  la plataforma), lee los PR abiertos y, si no puede, falla sin escribir (el
+  cuerpo no alterna con y sin columna de PR). El cuerpo, `cuerpo_espejo` en
+  `tablero.rs`: la marca, una línea que dice de dónde sale y el texto de
+  `board` en un bloque, sin hora de sincronización ni marcas de inactividad.
+  Va en el idioma de quien la lanza, como el título (decisión de la persona
+  en el plan): con dos idiomas el issue se reescribe sin cambio de estado,
+  sin duplicarse (se busca por la marca). La línea:
+  `espejo <resultado> issue=N [actualizado=si] [duplicados=M] commit=<12>`;
+  la frescura, aviso en stderr. No escribe en la rama de estado ni en
+  `tareas/`.
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-061c/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-061c/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-061c/tarea.md                                    | 15 +++++++++++----
 3 files changed, 11 insertions(+), 4 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `orden` (crates/tc2/src/espejo.rs:33) ~ `orden` (crates/tc2/src/actualizar_cli.rs:85), `orden` (crates/tc2/src/auto/mod.rs:73), `orden` (crates/tc2/src/confianza/mod.rs:294) y 22 mas
- `escribir` (crates/tc2/src/espejo.rs:52) ~ `escribir` (crates/tc2/src/ciclo/operacion.rs:140), `escribir` (crates/tc2/src/estado/dueno.rs:81), `escribir` (crates/tc2/src/inventario.rs:961) y 7 mas
- `sin_persona` (crates/tc2/src/espejo.rs:83) ~ `sin_persona` (crates/tc2/src/plan/mod.rs:304)
- `Leido` (crates/tc2/src/tablero.rs:426) ~ `leido` (crates/tc2/src/estimacion/historico.rs:147), `Leida` (crates/tc2/src/inventario.rs:434), `leido` (crates/tc2/src/verificacion/informe.rs:195)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `sin_persona` (crates/tc2/src/espejo.rs:83) ~ `uso` (crates/tc2/src/verificacion/ejecutar.rs:91): 100 %

