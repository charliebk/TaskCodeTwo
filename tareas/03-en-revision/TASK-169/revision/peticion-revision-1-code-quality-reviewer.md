# Peticion de revision — TASK-169 (ronda 1)

- Tarea: TASK-169 — Regla 4D: Menores de documentacion, tests y fixtures
- Rama revisada: fix/task-169-regla-4d-menores-de-documentacion-tests
- Rama base: develop
- Commit revisado (HEAD): 1a65fcc427f7df776d7028248866ff862bd2aef8
- Fecha: 2026-11-29
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-169 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-169/tarea.md
- tareas/03-en-revision/TASK-169/planificacion/
- .github/workflows/ci.yml
- CHANGELOG.md
- crates/tc2/tests/fixtures/estimacion/paridad-poc-f1-17.json
- crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-046/tarea.md
- crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-052/tarea.md
- crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-053/tarea.md
- crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-077/tarea.md
- crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-078/tarea.md
- crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-095/tarea.md
- crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-118/tarea.md
- crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-125/tarea.md
- crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-128/tarea.md
- crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-137/tarea.md

## Commits a revisar (git log develop..HEAD)

````
1a65fcc chore(TASK-169): resultado y autorrevision
267185f fix(TASK-169): 4D-113 4D-114 fixtures recortados a lo que se lee
657f9e3 fix(TASK-169): 4D-108 4D-109 4D-110 tests en su sitio y sin bloques repetidos
8c51d9a fix(TASK-169): 4D-111 4D-112 cierres simplificados en escribir y roadmap
29d1c78 fix(TASK-169): 4D-105 4D-106 4D-107 textos de la 0.16 y fases viejas
3429a1d chore(TASK-169): tarea en curso
````

## Diff de tu dominio (13 fichero(s) de 24; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/.github/workflows/ci.yml b/.github/workflows/ci.yml
index 2a0678e..8e38b03 100644
--- a/.github/workflows/ci.yml
+++ b/.github/workflows/ci.yml
@@ -1,7 +1,9 @@
 # CI de TaskCodeTwo. comprobar-repo (TASK-001, F1-0) valida tareas/ y los
 # enlaces de la documentacion; codigo (F2-1) verifica el workspace de Rust en
-# los tres sistemas con el mismo comando que en local. La CI de verdad (check
-# `verificacion`, cache por arbol) llega con F5-1.
+# los tres sistemas con el mismo comando que en local. F5-1 (TASK-041) entrego
+# el reutilizable `verificacion.yml` (check `verificacion`, cache por arbol de
+# F5-2) para los proyectos; este repo no lo usa para si mismo y sigue con
+# `cargo xtask verificar` en la matriz hasta el relevo.
 name: ci
 
 on:
diff --git a/CHANGELOG.md b/CHANGELOG.md
index dabb6e3..8326801 100644
--- a/CHANGELOG.md
+++ b/CHANGELOG.md
@@ -82,7 +82,7 @@ por tarea, renderizada desde su frontmatter.
 - TASK-116 (fix) — Nombres de la 2.0 alineados con F1-12 D1a (2026-11-16)
 - TASK-077 (feature) — F2-13 Identidad de la persona desde la plataforma (2026-11-16)
 - TASK-076 (feature) — F2-4b Nombres unicos de tarea y rama (2026-11-16)
-- TASK-027 (feature) — F2-12 taskctl actualizar --cli y aviso de version nueva (2026-11-16)
+- TASK-027 (feature) — F2-12 tc2 actualizar --cli y aviso de version nueva (2026-11-16)
 - TASK-113 (feature) — Puerta de valor F10: informe, datos y descarte del H10 (2026-11-16)
 - TASK-095 (feature) — F1-19 ADR memoria del proyecto: indice de contexto, etiquetas y busqueda (2026-11-16)
 - TASK-026 (feature) — F2-11 Instaladores de una linea (2026-11-16)
````

## Excluido del diff (5 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-169/tarea.md                                                     |  52 ---------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-169/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-169/planificacion/plan-final.md                 |   0
 tareas/02-en-curso/TASK-169/tarea.md                                                      | 200 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/04-terminadas/TASK-027/tarea.md                                                    |   2 +-
 5 files changed, 201 insertions(+), 53 deletions(-)
````

## Tests del diff (11 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/fixtures/estimacion/paridad-poc-f1-17.json" ":(literal)crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-046/tarea.md" ":(literal)crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-052/tarea.md" ":(literal)crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-053/tarea.md" ":(literal)crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-077/tarea.md" ":(literal)crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-078/tarea.md" ":(literal)crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-095/tarea.md" ":(literal)crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-118/tarea.md" ":(literal)crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-125/tarea.md" ":(literal)crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-128/tarea.md" ":(literal)crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-137/tarea.md"
````

````
crates/tc2/tests/fixtures/estimacion/paridad-poc-f1-17.json       |   1 -
 crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-046/tarea.md | 107 -----------------------------------------------------------------------------------------------------------
 crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-052/tarea.md |  63 ---------------------------------------------------------------
 crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-053/tarea.md |  66 ------------------------------------------------------------------
 crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-077/tarea.md |  54 ------------------------------------------------------
 crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-078/tarea.md |  46 ----------------------------------------------
 crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-095/tarea.md |  56 --------------------------------------------------------
 crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-118/tarea.md |  59 -----------------------------------------------------------
 crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-125/tarea.md |  35 -----------------------------------
 crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-128/tarea.md |  47 -----------------------------------------------
 crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-137/tarea.md |  38 --------------------------------------
 11 files changed, 572 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `linea` (crates/tc2/src/tarea/modelo.rs:700) ~ `linea` (crates/tc2/src/contrato.rs:153), `linea` (crates/tc2/src/desinstalar/mod.rs:214), `linea` (crates/tc2/src/doctor/mod.rs:116) y 15 mas

