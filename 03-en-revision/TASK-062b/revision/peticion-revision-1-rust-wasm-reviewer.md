# Peticion de revision — TASK-062b (ronda 1)

- Tarea: TASK-062b — guía de una página y ensayo cronometrado (parte b de TASK-062)
- Rama revisada: feature/task-062-f8-5-guia-de-una-pagina-y-referencia-gen
- Rama base: develop
- Commit revisado (HEAD): ef790d51706d13a056550d3f5aa587cd175a1b9f
- Fecha: 2026-12-08
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-062b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-062b/tarea.md
- tareas/03-en-revision/TASK-062b/planificacion/
- crates/tc2/src/i18n/catalogo/referencia.rs
- crates/tc2/tests/referencia.rs

## Commits a revisar (git log develop..HEAD)

````
ef790d51 chore(TASK-062b): autorrevision y resultado del ensayo
a497096c feat(TASK-062b): guia de una pagina en es y en, enlazada y comprobada
493aaf92 chore(TASK-062b): tarea en curso
8a99f97d merge(TASK-062b): develop en feature/task-062-f8-5-guia-de-una-pagina-y-referencia-gen para seguir con la parte
````

## Diff de tu dominio (2 fichero(s) de 7; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/referencia.rs b/crates/tc2/src/i18n/catalogo/referencia.rs
index 10e82e7a..55c3897c 100644
--- a/crates/tc2/src/i18n/catalogo/referencia.rs
+++ b/crates/tc2/src/i18n/catalogo/referencia.rs
@@ -18,8 +18,8 @@ crate::i18n::textos! {
         en: "Generated from the tc2 catalog (tc2::referencia): do not edit it by hand. Regenerate it with TC2_ESCRIBIR_REFERENCIA=1 cargo test -p tc2 --test referencia.",
     }
     INTRO {
-        es: "Todas las ordenes de tc2. En el terminal, `tc2 ayuda <orden>` da lo mismo.",
-        en: "All the tc2 commands. In the terminal, `tc2 ayuda <command>` gives the same.",
+        es: "Todas las ordenes de tc2. En el terminal, `tc2 ayuda <orden>` da lo mismo. Para empezar, la [guia de una pagina](guia.md).",
+        en: "All the tc2 commands. In the terminal, `tc2 ayuda <command>` gives the same. To get started, the [one-page guide](guia.en.md).",
     }
     CABECERA_TABLA {
         es: "| Orden | Que hace |",
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-062b/tarea.md                                                     | 47 -----------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-062b/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-062b/planificacion/plan-final.md                 |  0
 tareas/02-en-curso/TASK-062b/tarea.md                                                      | 59 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 59 insertions(+), 47 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/referencia.rs"
````

````
crates/tc2/tests/referencia.rs | 162 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++-------
 1 file changed, 155 insertions(+), 7 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

