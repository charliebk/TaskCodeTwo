# Peticion de revision — TASK-159 (ronda 1)

- Tarea: TASK-159 — Regla 4D: tests/comun, entornos y git
- Rama revisada: fix/task-159-regla-4d-tests-comun-entornos-y-git
- Rama base: develop
- Commit revisado (HEAD): 4aa17490b613a1512d23b78e93b17138615eb706
- Fecha: 2026-11-27
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-159 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-159/tarea.md
- tareas/03-en-revision/TASK-159/planificacion/
- crates/tc2/src/git/estado.rs
- crates/tc2/tests/actualizar_cli.rs
- crates/tc2/tests/agente_git/mod.rs
- crates/tc2/tests/aprobar.rs
- crates/tc2/tests/comun/git.rs
- crates/tc2/tests/comun/http_mock.rs
- crates/tc2/tests/comun/lanzador.rs
- crates/tc2/tests/comun/mod.rs
- crates/tc2/tests/comun/ops.rs
- crates/tc2/tests/comun/remoto.rs
- crates/tc2/tests/estado_bordes.rs
- crates/tc2/tests/estado_casos.rs
- crates/tc2/tests/estimacion.rs
- crates/tc2/tests/frescura.rs
- crates/tc2/tests/git_casos_limite.rs
- crates/tc2/tests/hallazgos.rs
- crates/tc2/tests/identidad.rs
- crates/tc2/tests/identidades.rs
- crates/tc2/tests/init.rs
- crates/tc2/tests/inyeccion.rs
- crates/tc2/tests/plan.rs
- crates/tc2/tests/plataforma.rs
- crates/tc2/tests/plataforma_e2e.rs
- crates/tc2/tests/progreso.rs
- crates/tc2/tests/revision.rs
- crates/tc2/tests/siguiente.rs
- crates/tc2/tests/solape.rs
- crates/tc2/tests/soporte.rs
- crates/tc2/tests/tablero.rs
- crates/tc2/tests/toma.rs

## Commits a revisar (git log develop..HEAD)

````
4aa1749 chore(TASK-159): autorrevision rust-wasm-reviewer
b3c1bf6 fix(TASK-159): 4D-32 solape usa Fixture::git_remoto
6194ac9 chore(TASK-159): resultado y autorrevision
d9be294 style(TASK-159): cargo fmt y clippy sobre los cambios de la tarea
18b0890 fix(TASK-159): 4D-37 identificar y cuenta desde tests/comun
a13ace8 fix(TASK-159): 4D-36 ficheros de la rama de estado desde Fixture
31f9542 fix(TASK-159): 4D-35 hook que deniega desde tests/comun
73b3b64 fix(TASK-159): 4D-34 clave SSH desechable desde tests/comun
db488b5 fix(TASK-159): 4D-33 puerto cerrado desde tests/comun
fecb670 fix(TASK-159): 4D-32 entornos ssh y sin red desde tests/comun
68cd592 fix(TASK-159): 4D-41 carpetas temporales de tests desde Fixture
bd36740 fix(TASK-159): 4D-40 el clon del agente E2E guarda una Fixture
3aa3e87 fix(TASK-159): 4D-39 copia del binario lanzada con la base comun
55242c0 fix(TASK-159): 4D-38 git aislado que puede fallar en tests/comun
accac14 chore(TASK-159): tarea en curso
````

## Diff de tu dominio (30 fichero(s) de 30; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/git/estado.rs b/crates/tc2/src/git/estado.rs
index ec6571f..007f543 100644
--- a/crates/tc2/src/git/estado.rs
+++ b/crates/tc2/src/git/estado.rs
@@ -623,6 +623,8 @@ mod tests_stdin {
     fn plan_blob_es_el_del_arbol_del_propio_commit() {
         let d = repo("plan-blob");
         let clave = d.join("clave");
+        // Gemela de `Fixture::clave_ssh` (tests/comun), que no se ve desde
+        // los tests unitarios del crate (4D-34, TASK-159).
         let k = std::process::Command::new("ssh-keygen")
             .args(["-q", "-t", "ed25519", "-N", "", "-C", "prueba", "-f"])
             .arg(&clave)
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-159/tarea.md                                                     |  52 --------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-159/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-159/planificacion/plan-final.md                 |   0
 tareas/02-en-curso/TASK-159/tarea.md                                                      | 203 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 203 insertions(+), 52 deletions(-)
````

## Tests del diff (29 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(glob)**/test/**" ":(glob)**/tests/**" ":(glob)**/__tests__/**" ":(glob)**/*.test.*" ":(glob)**/*.spec.*" ":(exclude,glob)**/dist/**" ":(exclude,glob)**/*.lock" ":(exclude,glob)**/*-lock.json" ":(exclude,glob)**/*-lock.yaml" ":(exclude,glob)**/*-lock.yml" ":(exclude,glob)**/*-lock.toml" ":(exclude,glob)tareas/**" ":(exclude,glob)tareas/*/TASK-*/aceptacion/**"
````

````
crates/tc2/tests/actualizar_cli.rs   |  85 +++++++++++++++++++++++++++++++++----------------------------------------------------
 crates/tc2/tests/agente_git/mod.rs   |  31 ++++++++-----------------------
 crates/tc2/tests/aprobar.rs          |  23 +++++------------------
 crates/tc2/tests/comun/git.rs        |  16 +++++++++++-----
 crates/tc2/tests/comun/http_mock.rs  |   7 +++++++
 crates/tc2/tests/comun/lanzador.rs   |   8 +++++++-
 crates/tc2/tests/comun/mod.rs        |  75 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++---
 crates/tc2/tests/comun/ops.rs        |   4 +++-
 crates/tc2/tests/comun/remoto.rs     |  48 ++++++++++++++++++++++++++++--------------------
 crates/tc2/tests/estado_bordes.rs    |  21 ++++++++-------------
 crates/tc2/tests/estado_casos.rs     |  46 +++++++++++-----------------------------------
 crates/tc2/tests/estimacion.rs       |   4 ++--
 crates/tc2/tests/frescura.rs         |  28 +++++++++++++---------------
 crates/tc2/tests/git_casos_limite.rs |  22 ++--------------------
 crates/tc2/tests/hallazgos.rs        |  26 ++++++++++++--------------
 crates/tc2/tests/identidad.rs        |  70 +++++++++++-----------------------------------------------------------
 crates/tc2/tests/identidades.rs      |  27 ++++++---------------------
 crates/tc2/tests/init.rs             |  54 +++++++++++++-----------------------------------------
 crates/tc2/tests/inyeccion.rs        |   5 ++---
 crates/tc2/tests/plan.rs             |   5 +----
 crates/tc2/tests/plataforma.rs       |   8 ++------
 crates/tc2/tests/plataforma_e2e.rs   |  23 +++++++----------------
 crates/tc2/tests/progreso.rs         |  12 +++++-------
 crates/tc2/tests/revision.rs         |  22 ++++------------------
 crates/tc2/tests/siguiente.rs        |   7 +------
 crates/tc2/tests/solape.rs           |  15 +++++----------
 crates/tc2/tests/soporte.rs          | 113 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++-------
 crates/tc2/tests/tablero.rs          |  38 ++++++++++++++------------------------
 crates/tc2/tests/toma.rs             |   9 ++-------
 29 files changed, 401 insertions(+), 451 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

