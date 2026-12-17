# Peticion de revision — TASK-203 (ronda 1)

- Tarea: TASK-203 — Revisoras duplicadas en local con taskcode-plugin y taskcodetwo instalados a la vez
- Rama revisada: fix/task-203-revisoras-duplicadas-en-local-con-taskco
- Rama base: develop
- Commit revisado (HEAD): ba318bfe3921d3f3362cacff313038ceecc94aed
- Fecha: 2026-12-17
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-203 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-203/tarea.md
- tareas/03-en-revision/TASK-203/planificacion/
- crates/tc2/src/seleccion/catalogo.rs
- crates/tc2/tests/revisoras.rs

## Commits a revisar (git log develop..HEAD)

````
ba318bfe docs(TASK-203): resultado y autorrevision
6042977b test(TASK-203): dos plugins con las mismas revisoras dan cada una una vez
e7813a76 fix(TASK-203): revisoras sin repetir entre plugins instalados, preferencia por taskcodetwo
50854214 chore(TASK-203): tarea en curso
````

## Diff de tu dominio (2 fichero(s) de 2; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/seleccion/catalogo.rs b/crates/tc2/src/seleccion/catalogo.rs
index 3dbdd603..4a0f5187 100644
--- a/crates/tc2/src/seleccion/catalogo.rs
+++ b/crates/tc2/src/seleccion/catalogo.rs
@@ -28,6 +28,7 @@ use serde::Deserialize;
 use crate::contrato::Informe;
 use crate::git::{Git, Subcomando};
 use crate::inventario::{self, Entrada, Incidencia, Inventario, MAX_CABECERA, Origen, Tipo};
+use crate::recursos::PLUGIN;
 
 /// Roles que puede declarar una entrada del catalogo.
 pub const ROLES: [&str; 3] = ["revisor", "diseno", "ejecucion"];
@@ -241,6 +242,10 @@ pub fn de_carpeta(skills: &Path, prefijo: &str, origen: &Origen) -> Lectura {
 /// la instalacion que vale para el `scope` de este proyecto), sin volver a
 /// leer `installed_plugins.json`. Los sincronizados de claude.ai no se leen
 /// (no traen revisoras con metadatos).
+///
+/// La misma skill en varios plugins (p. ej. `taskcode-plugin` y
+/// `taskcodetwo` instalados a la vez) entra una sola vez
+/// ([`sin_repetir_nombre`], TASK-203).
 pub fn de_instalados(inv: &Inventario) -> Vec<Revisora> {
     let mut salida = Vec::new();
     for p in inv.plugins() {
@@ -254,7 +259,22 @@ pub fn de_instalados(inv: &Inventario) -> Vec<Revisora> {
         salida
             .extend(de_carpeta(&dir.join("skills"), &format!("{}:", p.nombre), &origen).revisoras);
     }
-    salida
+    sin_repetir_nombre(salida)
+}
+
+/// Una entrada por nombre de skill (lo que va tras `plugin:`): la del
+/// plugin [`PLUGIN`] si la trae; si no, la primera por orden (id y demas
+/// campos), asi que el resultado no depende del orden de lectura.
+fn sin_repetir_nombre(mut entradas: Vec<Revisora>) -> Vec<Revisora> {
+    let nombre = |r: &Revisora| {
+        r.id.split_once(':')
+            .map_or(r.id.as_str(), |(_, n)| n)
+            .to_owned()
+    };
+    let ajena = |r: &Revisora| r.id.split_once(':').map(|(p, _)| p) != Some(PLUGIN);
+    entradas.sort_by_cached_key(|r| (nombre(r), ajena(r), r.clone()));
+    entradas.dedup_by(|b, a| nombre(a) == nombre(b));
+    entradas
 }
 
 /// El tipo y el nombre de carpeta o fichero de una ruta del proyecto:
@@ -418,6 +438,24 @@ mod tests {
             umbral_dominios: None,
             ruta: String::new(),
         };
+        // TASK-203: la misma skill en dos plugins entra una vez, la de
+        // `taskcodetwo` si esta (no `taskcodetwox`); si no, la de menor id,
+        // lea en el orden que lea.
+        let leidas = vec![
+            r("taskcode-plugin:x"),
+            r("taskcodetwo:x"),
+            r("b:y"),
+            r("a:y"),
+            r("taskcodetwox:z"),
+            r("c:z"),
+        ];
+        let ids = |v: Vec<Revisora>| -> Vec<String> {
+            sin_repetir_nombre(v).into_iter().map(|r| r.id).collect()
+        };
+        let mut al_reves = leidas.clone();
+        al_reves.reverse();
+        assert_eq!(ids(leidas), ["taskcodetwo:x", "a:y", "c:z"]);
+        assert_eq!(ids(al_reves), ["taskcodetwo:x", "a:y", "c:z"]);
         let a = Catalogo::nuevo(vec![r("b"), r("a"), r("b")]);
         let b = Catalogo::nuevo(vec![r("a"), r("b")]);
         assert_eq!(a, b);
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-203/tarea.md                                                           | 38 --------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-203/planificacion/brainstorm/peticion-unificador-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-203/planificacion/plan-final.md                       |  0
 tareas/02-en-curso/TASK-203/tarea.md                                                            | 55 +++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 55 insertions(+), 38 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/revisoras.rs"
````

````
crates/tc2/tests/revisoras.rs | 47 +++++++++++++++++++++++++++++++++++++++++++++++
 1 file changed, 47 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

