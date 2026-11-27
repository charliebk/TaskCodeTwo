# Peticion de revision — TASK-160 (ronda 1)

- Tarea: TASK-160 — Regla 4D: tests/comun, lanzadores y fotos
- Rama revisada: fix/task-160-regla-4d-tests-comun-lanzadores-y-fotos
- Rama base: develop
- Commit revisado (HEAD): 9099afd91091c46e71927364ce31d10bd439535a
- Fecha: 2026-11-27
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-160 (criterios de aceptacion y plan)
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
informe de esta ronda (informe-revision-1-rust-wasm-reviewer.md), sin borrar la
peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-160/tarea.md
- tareas/03-en-revision/TASK-160/planificacion/
- crates/tc2/src/lib.rs
- crates/tc2/src/proceso.rs
- crates/tc2/tests/alta.rs
- crates/tc2/tests/aprobar.rs
- crates/tc2/tests/comun/lanzador.rs
- crates/tc2/tests/comun/mod.rs
- crates/tc2/tests/comun/remoto.rs
- crates/tc2/tests/comun/tareas.rs
- crates/tc2/tests/config.rs
- crates/tc2/tests/convivencia_016.rs
- crates/tc2/tests/doctor.rs
- crates/tc2/tests/estimacion.rs
- crates/tc2/tests/frescura.rs
- crates/tc2/tests/git_conflicto.rs
- crates/tc2/tests/hallazgos.rs
- crates/tc2/tests/identidad.rs
- crates/tc2/tests/identidades.rs
- crates/tc2/tests/importar.rs
- crates/tc2/tests/init.rs
- crates/tc2/tests/progreso.rs
- crates/tc2/tests/recursos.rs
- crates/tc2/tests/revision.rs
- crates/tc2/tests/revisoras.rs
- crates/tc2/tests/roadmap.rs
- crates/tc2/tests/siguiente.rs
- crates/tc2/tests/soporte.rs
- crates/tc2/tests/tablero.rs
- crates/tc2/tests/tarea.rs
- crates/tc2/tests/toma.rs

## Commits a revisar (git log develop..HEAD)

````
9099afd chore(TASK-160): autorrevision rust-wasm-reviewer
2c2d97a chore(TASK-160): linea de autorrevision del arrastre
40b8926 chore(TASK-160): resultado y autorrevision del arrastre
adc62ec fix(TASK-160): 4D-48 resto de subir_a_develop y 4D-45 estimacion
3c54901 chore(TASK-160): resultado y autorrevision
60a1487 style(TASK-160): cargo fmt de los cambios de la tarea
eb2ac33 fix(TASK-160): 4D-50 fuera iso_formatea_como_github, ya cubierto por fecha::instante_en_utc
fc24d08 fix(TASK-160): 4D-48 aprobar usa Fixture::preparar; subir_a_develop en comun
549e13b fix(TASK-160): 4D-47 fotos de git con Fixture::refs y worktrees_con; carpetas con instantanea
742e524 fix(TASK-160): 4D-46 bloque_estimacion y leer2 en comun::tareas
3c175a4 fix(TASK-160): 4D-45 tarea_con en comun::tareas; recursos y tablero la usan
5935f09 fix(TASK-160): 4D-44 una sola es_hora en comun, sobre estimacion::real::segundos_de
a492abe fix(TASK-160): 4D-43 convivencia_016 y los lanzadores en linea usan comun::lanzar
7071df2 fix(TASK-160): 4D-42 un lanzador comun con partes de Output
c127224 fix(TASK-160): 4D-49 la espera con plazo de progreso usa proceso::esperar_con_plazo
a14a302 chore(TASK-160): tarea en curso
````

## Diff de tu dominio (29 fichero(s) de 29; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index 13efb3f..ebad748 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -54,7 +54,7 @@ mod lectura;
 pub mod plan;
 mod plan_dato;
 pub mod plataforma;
-mod proceso;
+pub mod proceso;
 pub mod progreso;
 pub mod recursos;
 pub mod revision;
diff --git a/crates/tc2/src/proceso.rs b/crates/tc2/src/proceso.rs
index c30b333..7c531f1 100644
--- a/crates/tc2/src/proceso.rs
+++ b/crates/tc2/src/proceso.rs
@@ -29,10 +29,7 @@ pub(crate) fn grupo_propio(c: &mut Command) -> &mut Command {
 /// (sin saber si sigue vivo), se mata el arbol entero ([`matar_arbol`]) y el
 /// hijo, y se espera a que muera. En Unix el arbol entero solo cae si el
 /// hijo se lanzo con [`grupo_propio`].
-pub(crate) fn esperar_con_plazo(
-    hijo: &mut Child,
-    plazo: Duration,
-) -> io::Result<Option<ExitStatus>> {
+pub fn esperar_con_plazo(hijo: &mut Child, plazo: Duration) -> io::Result<Option<ExitStatus>> {
     let fin = Instant::now() + plazo;
     loop {
         match hijo.try_wait() {
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-160/tarea.md                                                     |  51 ------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-160/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-160/planificacion/plan-final.md                 |   0
 tareas/02-en-curso/TASK-160/tarea.md                                                      | 220 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 220 insertions(+), 51 deletions(-)
````

## Tests del diff (27 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(glob)**/test/**" ":(glob)**/tests/**" ":(glob)**/__tests__/**" ":(glob)**/*.test.*" ":(glob)**/*.spec.*" ":(exclude,glob)**/dist/**" ":(exclude,glob)**/*.lock" ":(exclude,glob)**/*-lock.json" ":(exclude,glob)**/*-lock.yaml" ":(exclude,glob)**/*-lock.yml" ":(exclude,glob)**/*-lock.toml" ":(exclude,glob)tareas/**" ":(exclude,glob)tareas/*/TASK-*/aceptacion/**"
````

````
crates/tc2/tests/alta.rs            |  18 ++++++------------
 crates/tc2/tests/aprobar.rs         |  36 ++++++++++++------------------------
 crates/tc2/tests/comun/lanzador.rs  |  14 ++++++++------
 crates/tc2/tests/comun/mod.rs       |  48 +++++++++++++++++++++++++++++++++++++++++-------
 crates/tc2/tests/comun/remoto.rs    |   8 +++-----
 crates/tc2/tests/comun/tareas.rs    |  31 +++++++++++++++++++++++++++++++
 crates/tc2/tests/config.rs          |  24 ++++++++++++------------
 crates/tc2/tests/convivencia_016.rs |  49 ++++++++-----------------------------------------
 crates/tc2/tests/doctor.rs          |  62 ++++++++++++++++++++++++++------------------------------------
 crates/tc2/tests/estimacion.rs      |  61 ++++++++++++++++++-------------------------------------------
 crates/tc2/tests/frescura.rs        | 111 +++++++++++++++++++++++++++++++++++++++++++++++----------------------------------------------------------------
 crates/tc2/tests/git_conflicto.rs   |   4 +---
 crates/tc2/tests/hallazgos.rs       |   6 +-----
 crates/tc2/tests/identidad.rs       |  12 +++---------
 crates/tc2/tests/identidades.rs     |   8 --------
 crates/tc2/tests/importar.rs        |  73 ++++++++++++++++++++++++++++++++++++-------------------------------------
 crates/tc2/tests/init.rs            |  14 +++++---------
 crates/tc2/tests/progreso.rs        |  31 +++++++++----------------------
 crates/tc2/tests/recursos.rs        | 135 ++++++++++++++++++++++++++++++++++++++++++++++-----------------------------------------------------------------------------------------
 crates/tc2/tests/revision.rs        |  22 ++++++----------------
 crates/tc2/tests/revisoras.rs       |   9 +++++----
 crates/tc2/tests/roadmap.rs         |  43 ++++++++++++++++++-------------------------
 crates/tc2/tests/siguiente.rs       |  46 +++++++++++++---------------------------------
 crates/tc2/tests/soporte.rs         | 114 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 crates/tc2/tests/tablero.rs         | 124 ++++++++++++++++++++++++++++++++++++++++++++++++----------------------------------------------------------------------------
 crates/tc2/tests/tarea.rs           |  10 +++-------
 crates/tc2/tests/toma.rs            |  15 +++++----------
 27 files changed, 525 insertions(+), 603 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

