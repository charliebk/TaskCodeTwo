# Peticion de revision — TASK-123 (ronda 1)

- Tarea: TASK-123 — Seguimiento de F3-4: menores aceptados de tc2 roadmap
- Rama revisada: fix/task-123-seguimiento-de-f3-4-menores-aceptados-de
- Rama base: develop
- Commit revisado (HEAD): bcb55e1b1298665469b12bba203d820b115cc359
- Fecha: 2026-11-30
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-123 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-123/tarea.md
- tareas/03-en-revision/TASK-123/planificacion/
- crates/tc2/src/i18n/catalogo/roadmap.rs
- crates/tc2/src/roadmap/zona.rs
- crates/tc2/tests/roadmap.rs

## Commits a revisar (git log develop..HEAD)

````
bcb55e1b chore(TASK-123): criterios, resultado y autorrevision
f1a3134d fix(TASK-123): tests de los menores aceptados de tc2 roadmap
6a95be52 chore(TASK-123): tarea en curso
````

## Diff de tu dominio (3 fichero(s) de 3; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/roadmap.rs b/crates/tc2/src/i18n/catalogo/roadmap.rs
index 685676cf..70f9c1ed 100644
--- a/crates/tc2/src/i18n/catalogo/roadmap.rs
+++ b/crates/tc2/src/i18n/catalogo/roadmap.rs
@@ -6,8 +6,8 @@ crate::i18n::textos! {
         en: "usage: roadmap [--comparar | --escribir | --grafo] [--json]",
     }
     DESFASADO {
-        es: "el ROADMAP.md publicado no esta al dia: ejecuta tc2 roadmap --escribir",
-        en: "the published ROADMAP.md is out of date: run tc2 roadmap --escribir",
+        es: "el ROADMAP.md publicado no esta al dia: ejecuta tc2 roadmap --escribir; si otro clon lo acaba de publicar, puede deberse a que vuestro origin/develop es distinto (de su lista de personas sale como se muestran los asignados heredados): trae antes develop con git fetch origin y vuelve a comparar",
+        en: "the published ROADMAP.md is out of date: run tc2 roadmap --escribir; if another clone has just published it, it may be because your origin/develop differs (its list of people decides how inherited assignees are shown): first bring in develop with git fetch origin and compare again",
     }
     ZONA_DIVERGENTE {
         es: "la zona manual publicada cambio desde que editaste {donde}: no se ha publicado nada y tu edicion sigue en la carpeta; guarda una copia, descarta el cambio, trae lo publicado con tc2 roadmap --escribir y vuelve a aplicar tu edicion a mano",
diff --git a/crates/tc2/src/roadmap/zona.rs b/crates/tc2/src/roadmap/zona.rs
index b600e259..69ea1d23 100644
--- a/crates/tc2/src/roadmap/zona.rs
+++ b/crates/tc2/src/roadmap/zona.rs
@@ -127,6 +127,9 @@ mod tests {
             let texto = format!("# Roadmap{salto}{salto}{zona}{salto}## Generado{salto}");
             assert_eq!(extraer(&texto), Ok(Some(zona.as_str())));
         }
+        // CRLF puro con `\r` sueltos dentro (MEN-7 de calidad, TASK-123).
+        let t = "<!-- manual:inicio -->\r\n### H1\rx\r\n\r\r\n<!-- manual:fin -->\r\n";
+        assert_eq!(extraer(t), Ok(Some(t)));
         // Sin salto tras la marca de fin.
         let t = "x\n<!-- manual:inicio -->\ny\n<!-- manual:fin -->";
         assert_eq!(
@@ -156,6 +159,12 @@ mod tests {
             ),
             Err(Rota::Repetida)
         );
+        // La marca de fin con texto (la 0.16 la aceptaba por prefijo) no
+        // cierra: la zona queda sin fin (TASK-123).
+        assert_eq!(
+            extraer("<!-- manual:inicio -->\nx\n<!-- manual:fin (x) -->\n"),
+            Err(Rota::SinFin)
+        );
         assert_eq!(Rota::SinFin.motivo(), "sin-fin");
     }
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-123/tarea.md                                                     |  46 ------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-123/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-123/planificacion/plan-final.md                 |   0
 tareas/02-en-curso/TASK-123/tarea.md                                                      | 112 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 112 insertions(+), 46 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/roadmap.rs"
````

````
crates/tc2/tests/roadmap.rs | 166 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++----------
 1 file changed, 156 insertions(+), 10 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

