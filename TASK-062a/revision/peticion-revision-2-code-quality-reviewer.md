# Peticion de revision — TASK-062a (ronda 2)

- Tarea: TASK-062a — referencia generada y ayuda en el terminal (parte a de TASK-062)
- Rama revisada: feature/task-062-f8-5-guia-de-una-pagina-y-referencia-gen
- Rama base: develop
- Commit revisado (HEAD): 92e34f25d28232c8b8de396bc598b69f70aa152a
- Fecha: 2026-12-08
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-062a (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde f98f83c986daa5161b534129c780e83a1cf6f3d2 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (6 hallazgo(s)))

## Instrucciones para el agente revisor (verificacion acotada)

Eres un revisor INDEPENDIENTE del agente que implemento. La rama ya paso una
revision completa: esta ronda verifica las correcciones de la ronda anterior,
no vuelve a revisar la rama entera ni los MENORES de la ronda anterior (tu
tabla solo trae CRITICOS e IMPORTANTES). Haz esto, y nada mas:

1. Comprueba, uno por uno, que cada hallazgo pendiente de tu tabla de abajo
   queda resuelto por el diff de esta ronda (los marcados `corregido` tambien:
   verificalo, no lo des por bueno). Para un CRITICO o IMPORTANTE, reproduce el
   fallo original y comprueba que ya no ocurre; puedes leer el repo entero si la
   causa no esta en el diff.
2. Ejecuta la suite (o el comando de verificacion del proyecto) sobre el commit
   revisado y di el resultado: verificar sin ejecutar no vale. Si esta peticion
   ya trae la verificacion de la ronda en verde para ese mismo commit, no la
   repitas: cita ese resultado y corre solo los tests de lo que verificas.
3. Busca en el diff de esta ronda el fallo que la correccion abre: es justo
   donde se cuelan los fallos nuevos. Si encuentras uno, construye el caso que
   lo rompe antes de reportarlo.

Solo abre un hallazgo NUEVO si es CRITICO o si lo introduce la propia correccion
(algo que el diff de esta ronda rompe). Lo demas que veas fuera de eso va como
nota al final del informe, no en la tabla: no abre otra ronda.

Clasifica cada hallazgo como
CRITICO (perdida de datos, corrupcion de estado, el comando hace lo
contrario de lo que dice), IMPORTANTE (comportamiento incorrecto en un
caso real, no de borde) o MENOR (todo lo demas). Un "sin hallazgos"
explicito tambien vale; inventar hallazgos, no. En la tabla, cada hallazgo pendiente que ya este
resuelto va como `corregido`; el que no, `abierto`. Vuelca tu salida en el
informe de esta ronda (informe-revision-2-code-quality-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-062a/tarea.md
- tareas/03-en-revision/TASK-062a/planificacion/
- crates/tc2/src/i18n/catalogo/cli.rs
- crates/tc2/src/i18n/catalogo/referencia.rs
- crates/tc2/src/referencia.rs
- crates/tc2/tests/referencia.rs
- docs/referencia.en.md
- docs/referencia.md

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 2 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido (f75fd4a3) | crates/tc2/tests/referencia.rs (help_h_y_ayuda_dan_la_referencia) | informe-revision-1-code-quality-reviewer.md |

## Commits a revisar (git log f98f83c986daa5161b534129c780e83a1cf6f3d2..HEAD)

````
92e34f25 chore(TASK-062a): estado de los hallazgos de la ronda 1
f75fd4a3 fix(TASK-062a): ronda 1, test de la lista de ayuda y menores
da38ec54 chore(TASK-062a): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff f98f83c986daa5161b534129c780e83a1cf6f3d2..HEAD)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/cli.rs b/crates/tc2/src/i18n/catalogo/cli.rs
index d18e5dcf..12f53a80 100644
--- a/crates/tc2/src/i18n/catalogo/cli.rs
+++ b/crates/tc2/src/i18n/catalogo/cli.rs
@@ -10,8 +10,8 @@ crate::i18n::textos! {
         en: "tc2: could not write the output: {error}",
     }
     USO {
-        es: "Uso: tc2 --version | tc2 {ordenes}",
-        en: "Usage: tc2 --version | tc2 {ordenes}",
+        es: "Uso: tc2 --version | tc2 --help | tc2 {ordenes}",
+        en: "Usage: tc2 --version | tc2 --help | tc2 {ordenes}",
     }
     FALTA_LA_ORDEN {
         es: "tc2: falta la orden. {uso}",
diff --git a/crates/tc2/src/i18n/catalogo/referencia.rs b/crates/tc2/src/i18n/catalogo/referencia.rs
index f44f8835..10e82e7a 100644
--- a/crates/tc2/src/i18n/catalogo/referencia.rs
+++ b/crates/tc2/src/i18n/catalogo/referencia.rs
@@ -18,8 +18,8 @@ crate::i18n::textos! {
         en: "Generated from the tc2 catalog (tc2::referencia): do not edit it by hand. Regenerate it with TC2_ESCRIBIR_REFERENCIA=1 cargo test -p tc2 --test referencia.",
     }
     INTRO {
-        es: "Todas las ordenes de tc2. En el terminal, tc2 ayuda <orden> da lo mismo.",
-        en: "All the tc2 commands. In the terminal, tc2 ayuda <command> gives the same.",
+        es: "Todas las ordenes de tc2. En el terminal, `tc2 ayuda <orden>` da lo mismo.",
+        en: "All the tc2 commands. In the terminal, `tc2 ayuda <command>` gives the same.",
     }
     CABECERA_TABLA {
         es: "| Orden | Que hace |",
diff --git a/crates/tc2/src/referencia.rs b/crates/tc2/src/referencia.rs
index 6564a241..c3b220a9 100644
--- a/crates/tc2/src/referencia.rs
+++ b/crates/tc2/src/referencia.rs
@@ -183,6 +183,17 @@ mod tests {
         let s = orden(&["nada".to_owned()], false, Idioma::En);
         assert_eq!(s.codigo, Resultado::Uso.codigo());
         assert_eq!(s.stderr, format!("{}\n", txt::USO_AYUDA.en));
+        let s = orden(
+            &["plan".to_owned(), "guardar".to_owned()],
+            false,
+            Idioma::Es,
+        );
+        assert_eq!(s.codigo, Resultado::Uso.codigo());
+        assert!(
+            s.stdout.contains("motivo=argumentos-de-mas"),
+            "{}",
+            s.stdout
+        );
         let s = orden(&[], true, Idioma::Es);
         assert!(
             s.stdout.contains("\"ordenes\":[\"actualizar\""),
diff --git a/docs/referencia.en.md b/docs/referencia.en.md
index b15daea5..e45bee48 100644
--- a/docs/referencia.en.md
+++ b/docs/referencia.en.md
@@ -2,7 +2,7 @@
 
 <!-- Generated from the tc2 catalog (tc2::referencia): do not edit it by hand. Regenerate it with TC2_ESCRIBIR_REFERENCIA=1 cargo test -p tc2 --test referencia. -->
 
-All the tc2 commands. In the terminal, tc2 ayuda <command> gives the same.
+All the tc2 commands. In the terminal, `tc2 ayuda <command>` gives the same.
 
 | Command | What it does |
 |---|---|
diff --git a/docs/referencia.md b/docs/referencia.md
index ebf253a8..1dc73fec 100644
--- a/docs/referencia.md
+++ b/docs/referencia.md
@@ -2,7 +2,7 @@
 
 <!-- Generado desde el catalogo de tc2 (tc2::referencia): no lo edites a mano. Regeneralo con TC2_ESCRIBIR_REFERENCIA=1 cargo test -p tc2 --test referencia. -->
 
-Todas las ordenes de tc2. En el terminal, tc2 ayuda <orden> da lo mismo.
+Todas las ordenes de tc2. En el terminal, `tc2 ayuda <orden>` da lo mismo.
 
 | Orden | Que hace |
 |---|---|
````

## Excluido del diff (15 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff f98f83c986daa5161b534129c780e83a1cf6f3d2..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-062a/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-062a/planificacion/brainstorm/peticion-brainstorm-dominio-1.md      |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-062a/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-062a/planificacion/brainstorm/peticion-brainstorm-testing-1.md      |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-062a/planificacion/brainstorm/peticion-unificador-1.md              |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-062a/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-062a/planificacion/brainstorm/salida-brainstorm-dominio-1.md        |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-062a/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-062a/planificacion/brainstorm/salida-brainstorm-testing-1.md        |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-062a/planificacion/plan-final.md                                    |   0
 tareas/03-en-revision/TASK-062a/revision/informe-revision-1-code-quality-reviewer.md                            |  58 ++++++
 tareas/03-en-revision/TASK-062a/revision/informe-revision-1-rust-wasm-reviewer.md                               |  54 +++++
 tareas/03-en-revision/TASK-062a/revision/peticion-revision-1-code-quality-reviewer.md                           | 808 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-062a/revision/peticion-revision-1-rust-wasm-reviewer.md                              | 895 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-062a/tarea.md                                                       |  18 +-
 15 files changed, 1830 insertions(+), 3 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff f98f83c986daa5161b534129c780e83a1cf6f3d2..HEAD -- ":(literal)crates/tc2/tests/referencia.rs"
````

````
crates/tc2/tests/referencia.rs | 19 +++++++++++++++++++
 1 file changed, 19 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

