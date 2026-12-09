# Peticion de revision — TASK-174 (ronda 1)

- Tarea: TASK-174 — tc2 finish comprueba la base del PR
- Rama revisada: fix/task-174-tc2-finish-comprueba-la-base-del-pr
- Rama base: develop
- Commit revisado (HEAD): 41eea7810ebe99f4c1da28836160bb425c6783de
- Fecha: 2026-12-09
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-174 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-174/tarea.md
- tareas/03-en-revision/TASK-174/planificacion/
- crates/tc2/src/i18n/catalogo/terminar.rs
- crates/tc2/src/plataforma/github.rs
- crates/tc2/src/plataforma/gitlab.rs
- crates/tc2/src/plataforma/mod.rs
- crates/tc2/src/plataforma/operaciones.rs
- crates/tc2/src/tablero.rs
- crates/tc2/src/terminar/mod.rs
- crates/tc2/tests/prs_abiertos.rs
- crates/tc2/tests/release.rs
- crates/tc2/tests/revision.rs
- crates/tc2/tests/tablero.rs
- crates/tc2/tests/terminar.rs

## Commits a revisar (git log develop..HEAD)

````
41eea781 chore(TASK-174): autorrevision
139f02db fix(TASK-174): finish no mergea un PR de la rama contra otra base
ef4807af chore(TASK-174): tarea en curso
````

## Diff de tu dominio (12 fichero(s) de 12; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/terminar.rs b/crates/tc2/src/i18n/catalogo/terminar.rs
index 67c5c758..98009195 100644
--- a/crates/tc2/src/i18n/catalogo/terminar.rs
+++ b/crates/tc2/src/i18n/catalogo/terminar.rs
@@ -29,6 +29,10 @@ crate::i18n::textos! {
         es: "la rama {rama} de la tarea {id} no tiene PR abierto ni esta integrada en develop: abrelo con tc2 review {id}",
         en: "branch {rama} of task {id} has no open PR and is not merged into develop: open it with tc2 review {id}",
     }
+    BASE_DISTINTA {
+        es: "el PR {pr} de la rama {rama} va contra {base-pr}, no contra {base}: {orden} no lo mergea; cambia su base en la plataforma o cierralo y abre otro con tc2 review",
+        en: "PR {pr} of branch {rama} targets {base-pr}, not {base}: {orden} does not merge it; change its base on the platform or close it and open another with tc2 review",
+    }
     PUERTAS_SIN_ORIGEN {
         es: "la configuracion de la base no da el origen de los checks de la puerta de {base} (plataforma y revisor_id): {orden} no mergea sin poder evaluarlos",
         en: "the base configuration does not give the origin of the checks of the {base} gate (plataforma and revisor_id): {orden} does not merge without evaluating them",
diff --git a/crates/tc2/src/plataforma/github.rs b/crates/tc2/src/plataforma/github.rs
index de20e5b0..c64732d9 100644
--- a/crates/tc2/src/plataforma/github.rs
+++ b/crates/tc2/src/plataforma/github.rs
@@ -781,6 +781,7 @@ impl Plataforma for GitHub {
                     propio: matches!((&p.head.repo, &p.base.repo), (Some(h), Some(b)) if h.id == b.id),
                     numero: p.number,
                     rama: p.head.nombre,
+                    base: p.base.nombre,
                     sha: p.head.sha,
                     borrador: p.draft,
                 })
diff --git a/crates/tc2/src/plataforma/gitlab.rs b/crates/tc2/src/plataforma/gitlab.rs
index acbd0906..2f8f344a 100644
--- a/crates/tc2/src/plataforma/gitlab.rs
+++ b/crates/tc2/src/plataforma/gitlab.rs
@@ -266,6 +266,7 @@ struct MrApi {
 struct MrListaApi {
     iid: u64,
     source_branch: String,
+    target_branch: String,
     #[serde(default)]
     sha: Option<String>,
     #[serde(default)]
@@ -754,6 +755,7 @@ impl Plataforma for GitLab {
                     propio: m.source_project_id == m.target_project_id,
                     numero: m.iid,
                     rama: m.source_branch,
+                    base: m.target_branch,
                     sha: m.sha.unwrap_or_default(),
                     borrador: m.draft || m.work_in_progress,
                 })
diff --git a/crates/tc2/src/plataforma/mod.rs b/crates/tc2/src/plataforma/mod.rs
index 2186e451..e2963719 100644
--- a/crates/tc2/src/plataforma/mod.rs
+++ b/crates/tc2/src/plataforma/mod.rs
@@ -310,6 +310,8 @@ pub struct PrAbierto {
     pub numero: u64,
     /// Rama de origen.
     pub rama: String,
+    /// Rama base (destino) del PR (TASK-174).
+    pub base: String,
     /// Sha de la cabeza (40 hex).
     pub sha: String,
     /// Si es borrador.
diff --git a/crates/tc2/src/plataforma/operaciones.rs b/crates/tc2/src/plataforma/operaciones.rs
index 078c160d..cea249ad 100644
--- a/crates/tc2/src/plataforma/operaciones.rs
+++ b/crates/tc2/src/plataforma/operaciones.rs
@@ -342,6 +342,8 @@ pub(crate) struct PrLeido {
     pub(crate) numero: u64,
     /// Rama de origen.
     pub(crate) rama: String,
+    /// Rama base (destino) del PR (TASK-174).
+    pub(crate) base: String,
     /// Sha de la cabeza, sin validar (vacio si la API no lo da).
     pub(crate) sha: String,
     /// Si es borrador.
@@ -373,6 +375,7 @@ pub(crate) fn prs_abiertos(
         v.push(PrAbierto {
             numero: p.numero,
             rama: p.rama,
+            base: p.base,
             sha,
             borrador: p.borrador,
         });
diff --git a/crates/tc2/src/tablero.rs b/crates/tc2/src/tablero.rs
index c56c7f59..02ffe916 100644
--- a/crates/tc2/src/tablero.rs
+++ b/crates/tc2/src/tablero.rs
@@ -1084,6 +1084,7 @@ mod tests {
         PrAbierto {
             numero,
             rama: rama.to_owned(),
+            base: "develop".to_owned(),
             sha: "a".repeat(40),
             borrador,
         }
diff --git a/crates/tc2/src/terminar/mod.rs b/crates/tc2/src/terminar/mod.rs
index fcc834b7..a11aa798 100644
--- a/crates/tc2/src/terminar/mod.rs
+++ b/crates/tc2/src/terminar/mod.rs
@@ -256,7 +256,9 @@ pub(crate) fn tag_sobre_merge(
 }
 
 /// El merge del PR abierto de `rama` contra `base` si sus puertas estan en
-/// verde (lo comun de `finish` y `release`): el modelo de la puerta de
+/// verde (lo comun de `finish` y `release`), contra esa base (TASK-174: un
+/// PR de la rama contra otra base da `rechazada motivo=base-distinta`): el
+/// modelo de la puerta de
 /// `base` con su origen de la configuracion (sin el, `rechazada
 /// motivo=puertas-sin-origen` antes de conectar), el PR de la rama leido con
 /// la persona, sus puertas y `merge-pr` con el `sha` evaluado.
@@ -287,13 +289,33 @@ pub(crate) fn integrar_pr(
         ));
     };
     let p = (e.conectar)().map_err(con_rama)?;
-    let abierto = p
+    let de_la_rama: Vec<PrAbierto> = p
         .prs_abiertos(Rol::Persona)
         .map_err(con_rama)?
         .into_iter()
-        .find(|x| x.rama == rama);
-    let Some(abierto) = abierto else {
-        return sin_pr(p.as_ref()).map_err(con_rama);
+        .filter(|x| x.rama == rama)
+        .collect();
+    // TASK-174: solo el PR contra `base`; si la rama solo tiene PR contra
+    // otra base, no se mergea.
+    let Some(abierto) = de_la_rama.iter().find(|x| x.base == base).cloned() else {
+        return match de_la_rama.first() {
+            None => sin_pr(p.as_ref()).map_err(con_rama),
+            Some(otro) => Err(con_rama(
+                Fallo::rechazada(
+                    "base-distinta",
+                    Mensaje::nuevo(&txt::BASE_DISTINTA)
+                        .con("pr", otro.numero.to_string())
+                        .con("rama", rama)
+                        .con("base", base)
+                        .con("base-pr", otro.base.as_str())
+                        .con("orden", op),
+                )
+                .informe(op),
+            )
+            .con("pr", otro.numero.to_string())
+            .con("base", base)
+            .con("base-pr", otro.base.as_str())),
+        };
     };
     let con_pr = |i: Informe| con_rama(i).con("pr", abierto.numero.to_string());
     let puertas = p.estado_puertas(Rol::Persona, abierto.numero, &modelo);
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-174/planificacion/brainstorm/peticion-unificador-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-174/planificacion/plan-final.md                       | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-174/tarea.md                                          | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````

## Tests del diff (5 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/prs_abiertos.rs" ":(literal)crates/tc2/tests/release.rs" ":(literal)crates/tc2/tests/revision.rs" ":(literal)crates/tc2/tests/tablero.rs" ":(literal)crates/tc2/tests/terminar.rs"
````

````
crates/tc2/tests/prs_abiertos.rs |  2 ++
 crates/tc2/tests/release.rs      |  1 +
 crates/tc2/tests/revision.rs     |  1 +
 crates/tc2/tests/tablero.rs      |  2 ++
 crates/tc2/tests/terminar.rs     | 67 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++--
 5 files changed, 71 insertions(+), 2 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

