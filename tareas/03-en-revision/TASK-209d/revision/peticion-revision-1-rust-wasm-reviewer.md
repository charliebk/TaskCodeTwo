# Peticion de revision — TASK-209d (ronda 1)

- Tarea: TASK-209d — TASK-206 en Ci (parte d de TASK-209)
- Rama revisada: feature/task-209-revision-local-y-cierre-sin-puertas
- Rama base: develop
- Commit revisado (HEAD): bdd9128d604a9b78b06fb2865b619c365ac44182
- Fecha: 2026-12-17
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-209d (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-209d/tarea.md
- tareas/03-en-revision/TASK-209d/planificacion/
- crates/tc2/src/ciclo/operacion.rs
- crates/tc2/src/config/mod.rs
- crates/tc2/src/i18n/catalogo/plataforma.rs
- crates/tc2/src/i18n/catalogo/terminar.rs
- crates/tc2/src/plataforma/github.rs
- crates/tc2/src/plataforma/mod.rs
- crates/tc2/src/plataforma/prueba.rs
- crates/tc2/src/revision/mod.rs
- crates/tc2/src/terminar/hotfix.rs
- crates/tc2/src/terminar/mod.rs
- crates/tc2/tests/comun/plataforma.rs
- crates/tc2/tests/plataforma.rs
- crates/tc2/tests/plataforma_e2e.rs
- crates/tc2/tests/plataforma_gitlab_e2e.rs
- crates/tc2/tests/terminar.rs

## Commits a revisar (git log develop..HEAD)

````
bdd9128d docs(TASK-209d): resultado y autorrevision
0bb2e653 test(TASK-209d): finish en ci tras merge a mano y pr-mergeado contra el mock
93507233 feat(TASK-209d): finish en ci cierra la rama mergeada a mano con el check del PR mergeado
3aa175de chore(TASK-209d): tarea en curso
43157ca0 merge(TASK-209d): develop en feature/task-209-revision-local-y-cierre-sin-puertas para seguir con la parte
````

## Diff de tu dominio (15 fichero(s) de 16; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/ciclo/operacion.rs b/crates/tc2/src/ciclo/operacion.rs
index 0d3e73c3..fa8d872d 100644
--- a/crates/tc2/src/ciclo/operacion.rs
+++ b/crates/tc2/src/ciclo/operacion.rs
@@ -38,10 +38,10 @@
 //!   alta sin la seccion `## Regla 4D` completa, `motivo=regla-4d-sin-seccion`
 //!   (TASK-055c, [`informes_de_ultima_ronda`]). Exige red. TASK-209c: con
 //!   el modo de la base ([`Terminar::con_modo`]); en `Ci` no cuentan los
-//!   informes `origen: local` ([`crate::revision::guardar::admitido`]) y en
-//!   `Local`, con el commit que
-//!   se mergeo ([`Terminar::con_merge`]), solo cuenta el informe de ese
-//!   commit ([`md_del_commit`]).
+//!   informes `origen: local` ([`crate::revision::guardar::admitido`]) y,
+//!   con el commit que mergeo la persona ([`Terminar::con_merge`]; en `Ci`
+//!   desde TASK-209d), solo cuenta el informe de ese commit
+//!   ([`md_del_commit`]).
 
 use std::cell::{Cell, RefCell};
 
@@ -261,8 +261,9 @@ pub struct Terminar {
     /// El modo de revision de la base (TASK-209c); sin [`Terminar::con_modo`],
     /// `Ci` sin origen: el suelo, que no admite informes `origen: local`.
     modo: Modo,
-    /// En `Local`, el commit de la rama que se mergeo (TASK-209c): la Regla
-    /// 4D se exige en su informe y no en el de la ronda mas alta.
+    /// El commit de la rama que mergeo la persona (TASK-209c en `Local`,
+    /// TASK-209d en `Ci`): la Regla 4D se exige en su informe y no en el de
+    /// la ronda mas alta.
     mergeado: Option<String>,
 }
 
@@ -300,8 +301,9 @@ impl Terminar {
         self
     }
 
-    /// En `Local`, el commit de la rama que se mergeo (`sha` de 40 hex): la
-    /// Regla 4D se exige en el informe guardado de ese commit (TASK-209c).
+    /// El commit de la rama que mergeo la persona (`sha` de 40 hex): la
+    /// Regla 4D se exige en el informe guardado de ese commit admitido en el
+    /// modo (TASK-209c en `Local`; TASK-209d en `Ci`, solo el de la CI).
     #[must_use]
     pub fn con_merge(mut self, sha: &str) -> Self {
         self.mergeado = Some(sha.to_owned());
@@ -358,14 +360,15 @@ impl Operacion for Terminar {
             ));
         }
         // TASK-055c: la Regla 4D en el informe de la ronda mas alta, de los
-        // admitidos en el modo de la base; en `Local` con el merge ya visto,
-        // en el del commit que se mergeo (TASK-209c).
+        // admitidos en el modo de la base; con el merge que hizo la persona,
+        // en el del commit que se mergeo (TASK-209c en `Local`; TASK-209d en
+        // `Ci`, el del check del PR mergeado).
         let id = &self.base.id;
         let informes = match (self.modo, &self.mergeado) {
-            (Modo::Local, Some(sha)) => md_del_commit(estado, id, sha, self.modo)?
+            (_, Some(sha)) => md_del_commit(estado, id, sha, self.modo)?
                 .into_iter()
                 .collect(),
-            (modo, _) => informes_de_ultima_ronda(estado, id, modo)?,
+            (modo, None) => informes_de_ultima_ronda(estado, id, modo)?,
         };
         let sin_informe = match self.modo {
             Modo::Local => &txt::REGLA_4D_SIN_INFORME_LOCAL,
@@ -1049,6 +1052,33 @@ mod tests {
         }
     }
 
+    /// TASK-209d (unitario): en `ci`, con el commit que mergeo la persona,
+    /// solo cuenta el informe de la CI de ese commit: el `local` de ese
+    /// commit no vale (`regla-4d-sin-informe`) y el de otro commit de la
+    /// ronda mas alta sin la seccion no lo tapa.
+    #[test]
+    fn terminar_en_ci_con_merge_exige_el_informe_ci_del_commit() {
+        let s = con_guardados(&[
+            guardado_de('a', 2, true, true),
+            guardado_de('b', 1, false, false),
+            guardado_de('c', 1, false, true),
+        ]);
+        let op = |sha: char| {
+            Terminar::nueva("TASK-001", &ana(), AHORA)
+                .con_modo(Modo::Ci { origen: Some(99) })
+                .con_merge(&sha.to_string().repeat(40))
+        };
+        for (sha, esperado) in [
+            ('a', Some("regla-4d-sin-informe")),
+            ('b', Some("regla-4d-sin-seccion")),
+            ('c', None),
+            ('d', Some("regla-4d-sin-informe")),
+        ] {
+            let r = op(sha).aplicar(&s);
+            assert_eq!(motivo(&r), esperado, "{sha}: {r:?}");
+        }
+    }
+
     /// C9 y C10 (unitarios): la pausa anade su fila sin tocar estado,
     /// asignado ni rama; repetirla no escribe; reanudar anade la suya y
     /// reanudar sin pausa no escribe.
diff --git a/crates/tc2/src/config/mod.rs b/crates/tc2/src/config/mod.rs
index 180e66dd..672ff952 100644
--- a/crates/tc2/src/config/mod.rs
+++ b/crates/tc2/src/config/mod.rs
@@ -579,7 +579,15 @@ fn normalizar_escribe(v: &mut Value) {
 /// worktree. `Err` lleva el informe: `config rechazada` si falta o no
 /// vale, o el de la capa git si no se pudo leer.
 pub fn de_base(git: &Git, dir: &Path) -> Result<Config, Informe> {
-    let texto = texto_de_base(git, dir)?;
+    de_commit(git, dir, BASE)
+}
+
+/// Como [`de_base`], de la revision `rev` en vez de `origin/develop`
+/// (TASK-209d: la base de antes del merge de una rama, `<merge>^1`, para
+/// que la rama no elija su modo de revision ni su revisor). Sin `rev`,
+/// `motivo=sin-base`; sin configuracion en ella, `motivo=sin-config`.
+pub fn de_commit(git: &Git, dir: &Path, rev: &str) -> Result<Config, Informe> {
+    let texto = texto_de(git, dir, rev)?;
     leer(&texto).map_err(|e| e.informe())
 }
 
@@ -643,11 +651,11 @@ pub fn del_arbol(raiz: &Path) -> Result<Config, Informe> {
     }
 }
 
-fn texto_de_base(git: &Git, dir: &Path) -> Paso<String> {
-    if git::commit_de(git, dir, NOMBRE, BASE)?.is_none() {
+fn texto_de(git: &Git, dir: &Path, rev: &str) -> Paso<String> {
+    if git::commit_de(git, dir, NOMBRE, rev)?.is_none() {
         return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
             .con("motivo", "sin-base")
-            .diagnostico(Mensaje::nuevo(&t::SIN_BASE).con("base", BASE)));
+            .diagnostico(Mensaje::nuevo(&t::SIN_BASE).con("base", rev)));
     }
     // `--full-tree`: `RUTA` es desde la raiz del repo, no desde `dir` (que
     // puede ser una subcarpeta del clon o de un worktree).
@@ -660,7 +668,7 @@ fn texto_de_base(git: &Git, dir: &Path) -> Paso<String> {
             "--full-tree",
             "--name-only",
             "--end-of-options",
-            BASE,
+            rev,
             "--",
             RUTA,
         ],
@@ -671,11 +679,11 @@ fn texto_de_base(git: &Git, dir: &Path) -> Paso<String> {
             "",
             Mensaje::nuevo(&t::NO_HAY_CONFIG)
                 .con("ruta", RUTA)
-                .con("base", BASE),
+                .con("base", rev),
         )
         .informe());
     }
-    git::estado::leer_blob(git, dir, NOMBRE, BASE, RUTA)
+    git::estado::leer_blob(git, dir, NOMBRE, rev, RUTA)
 }
 
 #[cfg(test)]
diff --git a/crates/tc2/src/i18n/catalogo/plataforma.rs b/crates/tc2/src/i18n/catalogo/plataforma.rs
index 1592da38..a5c08c89 100644
--- a/crates/tc2/src/i18n/catalogo/plataforma.rs
+++ b/crates/tc2/src/i18n/catalogo/plataforma.rs
@@ -366,6 +366,18 @@ crate::i18n::textos! {
         es: "esta plataforma no publica la linea arbol= del check verificacion en la API (en GitLab vive en el artefacto y nadie la lee): no hay minutos de CI repetidos que medir",
         en: "this platform does not expose the arbol= line of the verificacion check via the API (on GitLab it lives in the artifact and nobody reads it): there are no repeated CI minutes to measure",
     }
+    PR_MERGEADO_NO_SOPORTADA {
+        es: "esta plataforma no publica el check revision-ia (la revision IA en CI solo existe en GitHub): finish no puede comprobar la revision del merge hecho a mano",
+        en: "this platform does not publish the revision-ia check (AI review in CI only exists on GitHub): finish cannot check the review of the merge done by hand",
+    }
+    SIN_PR_MERGEADO {
+        es: "no hay ningun PR del propio repo de la rama {rama} contra {base} mergeado con el commit {merge}: finish no sabe de que PR leer el check revision-ia",
+        en: "there is no PR of the repository itself from branch {rama} into {base} merged with commit {merge}: finish does not know which PR to read the revision-ia check from",
+    }
+    PR_MERGEADO_AMBIGUO {
+        es: "hay varios PR de la rama {rama} contra {base} mergeados con el commit {merge} ({prs}): finish no elige uno a ciegas",
+        en: "there are several PRs from branch {rama} into {base} merged with commit {merge} ({prs}): finish does not pick one blindly",
+    }
     REVISION_SIN_CHECK {
         es: "el PR {pr} aun no tiene terminado el check revision-ia de la App {origen} en {sha}: espera a que acabe el workflow revision-ia y vuelve a lanzar tc2 review",
         en: "PR {pr} does not yet have a finished revision-ia check from App {origen} on {sha}: wait for the revision-ia workflow to finish and run tc2 review again",
diff --git a/crates/tc2/src/i18n/catalogo/terminar.rs b/crates/tc2/src/i18n/catalogo/terminar.rs
index ee8299e6..f6e95a5b 100644
--- a/crates/tc2/src/i18n/catalogo/terminar.rs
+++ b/crates/tc2/src/i18n/catalogo/terminar.rs
@@ -34,8 +34,20 @@ crate::i18n::textos! {
         en: "PR {pr} of branch {rama} targets {base-pr}, not {base}: {orden} does not merge it; change its base on the platform or close it and open another with tc2 review",
     }
     RAMA_SIN_ORIGEN {
-        es: "la rama {rama} de la tarea {id} no esta en origin (la plataforma la borro tras el merge?): en modo sin puertas finish no puede comprobar que commit se mergeo en {base}; vuelve a publicarla con git push origin {rama} y relanza tc2 finish {id}",
-        en: "branch {rama} of task {id} is not on origin (did the platform delete it after the merge?): in no-gates mode finish cannot check which commit was merged into {base}; publish it again with git push origin {rama} and run tc2 finish {id} again",
+        es: "la rama {rama} de la tarea {id} no esta en origin (la plataforma la borro tras el merge?): finish no puede comprobar que commit se mergeo en {base}; vuelve a publicarla con git push origin {rama} y relanza tc2 finish {id}",
+        en: "branch {rama} of task {id} is not on origin (did the platform delete it after the merge?): finish cannot check which commit was merged into {base}; publish it again with git push origin {rama} and run tc2 finish {id} again",
+    }
+    REVISION_IA_SIN_TERMINAR {
+        es: "la rama {rama} de la tarea {id} ya esta mergeada en {base} (PR {pr}), pero el check revision-ia de su commit {commit} no ha terminado (o no lo publico el revisor de la base de antes del merge): finish no la cierra sin el; cuando acabe, relanza tc2 finish {id}",
+        en: "branch {rama} of task {id} is already merged into {base} (PR {pr}), but the revision-ia check of its commit {commit} has not finished (or was not published by the reviewer of the base before the merge): finish does not close it without it; when it finishes, run tc2 finish {id} again",
+    }
+    REVISION_IA_NO_VERDE {
+        es: "la rama {rama} de la tarea {id} ya esta mergeada en {base} (PR {pr}), pero el check revision-ia de su commit {commit} no esta en verde (rojo, cancelado o ilegible): finish no la cierra; el merge no se deshace, decide a mano que hacer con la tarea",
+        en: "branch {rama} of task {id} is already merged into {base} (PR {pr}), but the revision-ia check of its commit {commit} is not green (red, cancelled or unreadable): finish does not close it; the merge is not undone, decide by hand what to do with the task",
+    }
+    REVISION_IA_DE_OTRO_COMMIT {
+        es: "el PR {pr} de la rama {rama} de la tarea {id} se mergeo con {commit}, pero su check revision-ia es de {sha}: el commit mergeado no esta revisado y finish no la cierra",
+        en: "PR {pr} of branch {rama} of task {id} was merged with {commit}, but its revision-ia check is for {sha}: the merged commit is not reviewed and finish does not close it",
     }
     SIN_MERGE_DE_LA_RAMA {
         es: "la punta de la rama {rama} de la tarea {id} ya esta en {base}, pero no por un merge suyo (la rama no tiene commits propios o entro sin merge commit): finish no la da por mergeada; haz el trabajo en la rama y mergeala en {base} con merge commit (sin fast-forward)",
diff --git a/crates/tc2/src/plataforma/github.rs b/crates/tc2/src/plataforma/github.rs
index d998b7e1..78224fc7 100644
--- a/crates/tc2/src/plataforma/github.rs
+++ b/crates/tc2/src/plataforma/github.rs
@@ -23,8 +23,8 @@ use super::operaciones::{
 };
 use super::puertas::{self, EstadoCheck, Lecturas, Origenes, Puerta};
 use super::{
-    Creada, EstadoPuerta, FalloLectura, Firma, LEER_REVISION, ModeloPuertas, Paso, Personas,
-    PlanObservado, Plataforma, PrAbierto, Proveedor, PuertasLeidas, ReglasLeidas,
+    Creada, EstadoPuerta, FalloLectura, Firma, LEER_REVISION, ModeloPuertas, PR_MERGEADO, Paso,
+    Personas, PlanObservado, Plataforma, PrAbierto, Proveedor, PuertasLeidas, ReglasLeidas,
     RevisionPublicada, Usuario, VERIFICACION_DE_RAMA, aplicar_en_lote,
 };
 use crate::contrato::{Informe, Resultado, corto};
@@ -209,8 +209,8 @@ struct PrApi {
     base: RefApi,
 }
 
-/// Un PR de la lista de abiertos: la cabeza con su repo, para no contar los
-/// de forks.
+/// Un PR de una lista (abiertos o de una cabeza): la cabeza con su repo,
+/// para no contar los de forks.
 #[derive(Deserialize)]
 struct PrListaApi {
     number: u64,
@@ -218,6 +218,20 @@ struct PrListaApi {
     draft: bool,
     head: CabezaApi,
     base: CabezaApi,
+    /// `null` si no se mergeo (TASK-209d, `pr-mergeado`).
+    #[serde(default)]
+    merged_at: Option<String>,
+    /// El commit del merge de un PR mergeado (TASK-209d).
+    #[serde(default)]
+    merge_commit_sha: Option<String>,
+}
+
+impl PrListaApi {
+    /// Del propio repo: cabeza y base en el mismo repo (un fork, o un fork
+    /// borrado, no).
+    fn propio(&self) -> bool {
+        matches!((&self.head.repo, &self.base.repo), (Some(h), Some(b)) if h.id == b.id)
+    }
 }
 
 #[derive(Deserialize)]
@@ -625,6 +639,21 @@ impl GitHub {
 }
 
 impl GitHub {
+    /// Los PR del propio repo ([`PrListaApi::propio`]) de `rama`, abiertos o
+    /// cerrados, del mas reciente al mas viejo (`PrsDeCabeza`), leidos por la
+    /// operacion `op` con `rol`. Lo comun de `verificacion-de-rama` y
+    /// `pr-mergeado` (TASK-209d).
+    fn prs_propios_de_rama(&self, op: &str, rol: Rol, rama: &str) -> Paso<Vec<PrListaApi>> {
+        let cabeza = format!("{}:{rama}", self.dueno());
+        let (_, ruta) = self.ep(&Endpoint::PrsDeCabeza { cabeza: &cabeza });
+        let prs: Vec<PrListaApi> =
+            self.con
+                .leer_paginas(op, rol, &t::PERMISO_PR_Y_CHECKS, ruta, |c| {
+                    self.con.parsear(op, c)
+                })?;
+        Ok(prs.into_iter().filter(PrListaApi::propio).collect())
+    }
+
     /// Si la rama `base` tiene la merge queue activa: una regla de tipo
     /// `merge_queue` entre las suyas (TASK-173). Sin reglas que leer (404)
     /// o con el aviso de plan, no; otro fallo, el informe traducido.
@@ -778,7 +807,7 @@ impl Plataforma for GitHub {
             Ok(prs
                 .into_iter()
                 .map(|p| PrLeido {
-                    propio: matches!((&p.head.repo, &p.base.repo), (Some(h), Some(b)) if h.id == b.id),
+                    propio: p.propio(),
                     numero: p.number,
                     rama: p.head.nombre,
                     base: p.base.nombre,
@@ -975,16 +1004,8 @@ impl Plataforma for GitHub {
             return Err(self.con.invalida_por(op, &t::RAMA_NO_VALIDA));
         }
         let permiso = &t::PERMISO_PR_Y_CHECKS;
-        let cabeza = format!("{}:{rama}", self.dueno());
-        let (_, ruta) = self.ep(&Endpoint::PrsDeCabeza { cabeza: &cabeza });
-        let prs: Vec<PrListaApi> = self
-            .con
-            .leer_paginas(op, rol, permiso, ruta, |c| self.con.parsear(op, c))?;
         // El mas reciente del propio repo (API: created desc).
-        let Some(pr) = prs
-            .into_iter()
-            .find(|p| matches!((&p.head.repo, &p.base.repo), (Some(h), Some(b)) if h.id == b.id))
-        else {
+        let Some(pr) = self.prs_propios_de_rama(op, rol, rama)?.into_iter().next() else {
             return Ok(None);
         };
         let (_, ruta) = self.ep(&Endpoint::CommitsDelPr(pr.number));
@@ -1020,6 +1041,44 @@ impl Plataforma for GitHub {
         Ok(Some((pr.number, resumenes)))
     }
 
+    fn pr_mergeado(&self, rol: Rol, rama: &str, base: &str, merge: &str) -> Paso<u64> {
+        let op = PR_MERGEADO;
+        sin_revisor(op, rol)?;
+        if !rama_valida(rama) || !rama_valida(base) {
+            return Err(self.con.invalida_por(op, &t::RAMA_NO_VALIDA));
+        }
+        let candidatos: Vec<u64> = self
+            .prs_propios_de_rama(op, rol, rama)?
+            .into_iter()
+            .filter(|p| {
+                p.merged_at.is_some()
+                    && p.head.nombre == rama
+                    && p.base.nombre == base
+                    && p.merge_commit_sha.as_deref() == Some(merge)
+            })
+            .map(|p| p.number)
+            .collect();
+        let diag = |texto| {
+            Mensaje::nuevo(texto)
+                .con("rama", rama)
+                .con("base", base)
+                .con("merge", corto(merge))
+        };
+        match candidatos.as_slice() {
+            [n] => Ok(*n),
+            [] => Err(Informe::nuevo(op, Resultado::Rechazada)
+                .con("motivo", "sin-pr-mergeado")
+                .diagnostico(diag(&t::SIN_PR_MERGEADO))),
+            varios => {
+                let prs: Vec<String> = varios.iter().map(u64::to_string).collect();
+                Err(Informe::nuevo(op, Resultado::Rechazada)
+                    .con("motivo", "pr-mergeado-ambiguo")
+                    .con_lista("prs", prs.clone())
+                    .diagnostico(diag(&t::PR_MERGEADO_AMBIGUO).con("prs", prs.join(","))))
+            }
+        }
+    }
+
     fn espejo_tablero(&self, titulo: &str, cuerpo: &str) -> Informe {
         operaciones::espejo(self, self.con.personas(), titulo, cuerpo)
     }
diff --git a/crates/tc2/src/plataforma/mod.rs b/crates/tc2/src/plataforma/mod.rs
index e2963719..bf89e885 100644
--- a/crates/tc2/src/plataforma/mod.rs
+++ b/crates/tc2/src/plataforma/mod.rs
@@ -285,6 +285,9 @@ pub const LEER_REVISION: &str = "leer-revision";
 /// Nombre de la operacion `verificacion-de-rama` (F8-1 parte c, TASK-058c).
 pub const VERIFICACION_DE_RAMA: &str = "verificacion-de-rama";
 
+/// Nombre de la operacion `pr-mergeado` (adenda de TASK-209d a F1-13).
+pub const PR_MERGEADO: &str = "pr-mergeado";
+
 /// Lo que `leer-revision` lee del check `revision-ia` terminado (F6-5): la
 /// conclusion, el titulo y el resumen del check, y los aceptados de sus
 /// anotaciones (`raw_details`).
@@ -463,6 +466,24 @@ pub trait Plataforma {
         )
     }
 
+    /// `pr-mergeado` (agente o persona; adenda de TASK-209d a F1-13): el
+    /// numero del unico PR del propio repo de `rama` contra `base` ya
+    /// mergeado con `merge` (40 hex) como commit de merge (los de forks, los
+    /// cerrados sin merge y los de otra base no cuentan). Sin ninguno,
+    /// `rechazada motivo=sin-pr-mergeado`; con mas de uno, `rechazada
+    /// motivo=pr-mergeado-ambiguo prs=<n,...>`. Lo usa `finish` tras un merge
+    /// a mano en modo `ci`, para leer despues el check de ese PR con
+    /// [`Plataforma::leer_revision`]. Por defecto (GitLab, donde la revision
+    /// en CI no existe), `rechazada motivo=no-soportada`.
+    fn pr_mergeado(&self, rol: Rol, rama: &str, base: &str, merge: &str) -> Paso<u64> {
+        let _ = (rol, rama, base, merge);
+        Err(
+            Informe::nuevo(PR_MERGEADO, crate::contrato::Resultado::Rechazada)
+                .con("motivo", "no-soportada")
+                .diagnostico(&crate::i18n::catalogo::plataforma::PR_MERGEADO_NO_SOPORTADA),
+        )
+    }
+
     /// `verificacion-de-rama` (agente o persona; F8-1 parte c): el numero del
     /// PR mas reciente de `rama` en el propio repo (`state=all`) y los
     /// resumenes de los check-run verdes `verificacion` de Actions en sus
diff --git a/crates/tc2/src/plataforma/prueba.rs b/crates/tc2/src/plataforma/prueba.rs
index 8fc801cf..e77136f3 100644
--- a/crates/tc2/src/plataforma/prueba.rs
+++ b/crates/tc2/src/plataforma/prueba.rs
@@ -12,7 +12,7 @@ pub(crate) use comun::{Doble, Parcial};
 #[cfg(test)]
 mod tests {
     use super::*;
-    use crate::plataforma::Plataforma;
+    use crate::plataforma::{Plataforma, Rol};
 
     struct Vacio;
     impl Parcial for Vacio {}
@@ -24,4 +24,13 @@ mod tests {
     fn un_doble_vacio_no_admite_merge_pr() {
         let _ = Doble(Vacio).merge_pr(1, "a");
     }
+
+    /// TASK-209d: `pr-mergeado` tampoco tiene respuesta por defecto en el
+    /// doble (`Nada` sigue de guardia: un `finish` que conecta sin querer
+    /// hace `panic!`).
+    #[test]
+    #[should_panic(expected = "pr-mergeado")]
+    fn un_doble_vacio_no_admite_pr_mergeado() {
+        let _ = Doble(Vacio).pr_mergeado(Rol::Persona, "r", "develop", "a");
+    }
 }
diff --git a/crates/tc2/src/revision/mod.rs b/crates/tc2/src/revision/mod.rs
index 7e78cd36..07cc115b 100644
--- a/crates/tc2/src/revision/mod.rs
+++ b/crates/tc2/src/revision/mod.rs
@@ -605,7 +605,7 @@ fn paso(e: &Entorno<'_>, id: &str, informe: Option<&Path>) -> Result<Informe, In
 }
 
 /// Lo que dejo [`guardar_informe`] para la linea de `review`.
-struct Guardado {
+pub(crate) struct Guardado {
     /// El veredicto del informe, o `sin-leer`.
     veredicto: &'static str,
     /// Ruta del JSON en la rama de estado, ronda, nuevos y cerrados.
@@ -660,8 +660,9 @@ fn guardar_informe(
 }
 
 /// El informe de la tarea `id` con la revision `r` del PR `pr` (la del
-/// check o, TASK-209a, la local); `None` si su titulo no es de tc2.
-fn informe_de(id: &str, pr: u64, r: &RevisionPublicada) -> Option<InformeTarea> {
+/// check o, TASK-209a, la local); `None` si su titulo no es de tc2. Tambien
+/// la usa `finish` con el check del PR mergeado a mano (TASK-209d).
+pub(crate) fn informe_de(id: &str, pr: u64, r: &RevisionPublicada) -> Option<InformeTarea> {
     let d = crate::hallazgos::Dictamen::de_titulo(&r.titulo)?;
     let ronda = crate::hallazgos::ronda_de_titulo(&r.titulo)?;
     Some(InformeTarea::nuevo(
@@ -674,8 +675,9 @@ fn informe_de(id: &str, pr: u64, r: &RevisionPublicada) -> Option<InformeTarea>
 }
 
 /// Guarda `informe` en la carpeta de la tarea por el punto unico de
-/// escritura ([`GuardarRevision`]); `Err` si la escritura fallo.
-fn guardar(
+/// escritura ([`GuardarRevision`]); `Err` si la escritura fallo. Tambien lo
+/// usa `finish` con el check del PR mergeado a mano (TASK-209d).
+pub(crate) fn guardar(
     escribir: &dyn Fn(&dyn estado::Operacion) -> Informe,
     (id, quien): (&str, &crate::identidad::Quien),
     informe: &InformeTarea,
diff --git a/crates/tc2/src/terminar/hotfix.rs b/crates/tc2/src/terminar/hotfix.rs
index 22015d7d..1c580d1c 100644
--- a/crates/tc2/src/terminar/hotfix.rs
+++ b/crates/tc2/src/terminar/hotfix.rs
@@ -4,7 +4,8 @@
 //!
 //! a. La rama aun no esta en `origin/main`: sin ningun tag de release en
 //!    `origin/main`, `rechazada motivo=sin-release-previa` sin conectar; si
-//!    lo hay, el merge de su PR en `main` ([`super::integrar_con_puertas`]).
+//!    lo hay, el merge de su PR en `main` ([`super::integrar_pr`]; sin PR,
+//!    `rechazada motivo=sin-pr`).
 //! b. El tag de parche ([`distribucion::siguiente_parche`] del ultimo tag de
 //!    antes del merge, el del primer padre del merge) sobre el merge de
 //!    `main` cuyo segundo padre es la rama, con su nota como mensaje, y su
@@ -59,7 +60,9 @@ pub(super) fn integrar(
         if git::ultimo_tag(g, principal, NOMBRE, &git::en_origin(MAIN))?.is_none() {
             return Err(sin_release());
         }
-        let pr = super::integrar_con_puertas(e, principal, id, (rama, MAIN))?;
+        // La rama no esta en `origin/main` (se acaba de ver): sin PR, `sin-pr`.
+        let sin_pr = |_: &dyn Plataforma| Err(super::rechazo_sin_pr(id, rama));
+        let pr = super::integrar_pr(e, principal, NOMBRE, (rama, MAIN), sin_pr)?;
         git::traer(g, principal, NOMBRE)?;
         match pr {
             Some(pr) => {
diff --git a/crates/tc2/src/terminar/mod.rs b/crates/tc2/src/terminar/mod.rs
index 2b7b5ba5..3bbdd6b7 100644
--- a/crates/tc2/src/terminar/mod.rs
+++ b/crates/tc2/src/terminar/mod.rs
@@ -17,19 +17,27 @@
 //!    de la configuracion ([`puertas::modelo_de_base`]); sin el,
 //!    `rechazada motivo=puertas-sin-origen` antes de conectar.
 //! 3. El PR abierto de la rama ([`Plataforma::prs_abiertos`] con la
-//!    persona). Sin PR y con la rama ya en `origin/<base>`, el merge ya esta
-//!    hecho (se sigue en el paso 4); si no, `rechazada motivo=sin-pr`. Con
-//!    PR, [`Plataforma::estado_puertas`] con la persona: solo `ok` sigue
-//!    (`rechazada` y `esperando` salen tal cual, sin escribir); despues
-//!    [`Plataforma::merge_pr`] con el `sha` evaluado.
+//!    persona): [`Plataforma::estado_puertas`] con la persona, solo `ok`
+//!    sigue (`rechazada` y `esperando` salen tal cual, sin escribir), y
+//!    despues [`Plataforma::merge_pr`] con el `sha` evaluado. Sin PR,
+//!    `rechazada motivo=sin-pr`.
+//!
+//!    TASK-209d: con la rama ya mergeada a mano en `origin/<base>` (por un
+//!    merge suyo, [`merge_de_la_rama`], sin conectar), nada de lo anterior:
+//!    el modo y el `revisor_id` salen de la configuracion de la base de
+//!    antes del merge ([`tras_el_merge`]) y, en `Ci`, se cierra solo con el
+//!    check `revision-ia` en verde de ese commit, leido del PR mergeado y
+//!    guardado como en `review` ([`revisado_en_ci`]). La Regla 4D se exige
+//!    despues en el informe de ese commit, asi que su rechazo en seco del
+//!    paso 1 no para ([`mergeada_en_ci`]).
 //!
 //!    TASK-209c: el modo de revision de la base ([`revision::modo`]) se lee
 //!    una vez en el paso 1 y lo usan [`Terminar`] (que informes cuentan para
 //!    la Regla 4D, y el `arreglo=` de su rechazo, [`arreglo_4d`]) y
 //!    [`integrar`]. En `Local` (sin puertas) no hay modelo de puertas ni
 //!    merge de `tc2`: la persona mergea y `finish` lo comprueba
-//!    ([`mergeado_sin_puertas`]), y la Regla 4D se exige en el informe del
-//!    commit que se mergeo. `release` y la vuelta del hotfix siguen en
+//!    ([`merge_de_la_rama`]), y la Regla 4D se exige en el informe del
+//!    commit que se mergeo. `release` y el hotfix siguen en
 //!    [`integrar_pr`], sin cambios.
 //! 4. `en-revision` -> `terminada` por el punto unico de escritura, con el
 //!    `ROADMAP.md` y el `## Duracion` de la tarea en el mismo commit (F8-7:
@@ -56,8 +64,10 @@ use crate::contrato::{Informe, Resultado};
 use crate::estado::{self, Fallo, Operacion, como_orden};
 use crate::estimacion;
 use crate::git::{self, Git, Paso};
+use crate::hallazgos::{Dictamen, Origen};
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::terminar as txt;
+use crate::identidad::Quien;
 use crate::metricas::fuente::fila_de_tarea;
 use crate::metricas::resumen::Resumen;
 use crate::plataforma::{Plataforma, PrAbierto, Rol, puertas};
@@ -131,11 +141,7 @@ fn en_seco(
 ) -> Result<Vec<estado::Cambio>, Informe> {
     op.aplicar(vista).map_err(|f| {
         let i = estado::con_dueno(f.informe(NOMBRE), op.dueno().login());
-        let regla_4d = matches!(
-            i.valor("motivo"),
-            Some(ciclo::REGLA_4D_SIN_INFORME | ciclo::REGLA_4D_SIN_SECCION)
-        );
-        if regla_4d {
+        if es_regla_4d(&i) {
             i.con("arreglo", arreglo_4d(modo, id))
         } else {
             i
@@ -143,35 +149,84 @@ fn en_seco(
     })
 }
 
+/// Si el rechazo `i` de [`Terminar`] es de la Regla 4D (TASK-055c).
+fn es_regla_4d(i: &Informe) -> bool {
+    matches!(
+        i.valor("motivo"),
+        Some(ciclo::REGLA_4D_SIN_INFORME | ciclo::REGLA_4D_SIN_SECCION)
+    )
+}
+
+/// TASK-209d: si con la base en `modo` `Ci` la rama de la tarea `id` (de
+/// `vista`) ya esta mergeada a mano en su base, sin conectar
+/// ([`merge_de_la_rama`]). Un hotfix, una tarea sin rama o lo que no se
+/// pueda leer, no: su rechazo sale como hasta ahora.
+fn mergeada_en_ci(
+    e: &revision::Entorno<'_>,
+    principal: &Path,
+    vista: &dyn estado::Estado,
+    id: &str,
+    modo: Modo,
+) -> bool {
+    if !matches!(modo, Modo::Ci { .. }) {
+        return false;
+    }
+    let Ok((t, _)) = estado::tarea_de(vista, id) else {
+        return false;
+    };
+    let Ok((rama, base)) = revision::rama_y_base(&t, NOMBRE, &txt::CARRIL_NO_SOPORTADO, false)
+    else {
+        return false;
+    };
+    base != MAIN
+        && matches!(
+            merge_de_la_rama(e, principal, id, (&rama, &base)),
+            Ok(Some(_))
+        )
+}
+
 fn paso(e: &revision::Entorno<'_>, id: &str) -> Result<(Informe, Option<Resumen>), Informe> {
     let (g, dir) = (e.base.git, e.base.dir);
     // 1. Lo de ahora del remoto, el modo de la base (una vez; si no se lee,
     // el suelo `Ci`, que solo cambia el `arreglo=` y despues para en
-    // `puertas-sin-origen`) y el cierre en seco.
+    // `puertas-sin-origen`) y el cierre en seco. TASK-209d: en `Ci` con la
+    // rama ya mergeada a mano, la Regla 4D se exige despues, en el informe
+    // del check del commit mergeado (que aun puede no estar guardado).
     let principal = git::traer(g, dir, NOMBRE)?;
     let modo = revision::modo(&config::de_base(g, &principal)).unwrap_or(Modo::Ci { origen: None });
     let vista = estado::leer(g, dir)?;
     let quien = (e.base.quien)()?;
     let mut op = Terminar::nueva(id, &quien, e.base.ahora).con_modo(modo);
-    let cambios = en_seco(&op, &vista, id, modo)?;
-    // 2 y 3. Si falta terminarla, el merge (o el que ya estaba hecho).
+    let pendiente = match en_seco(&op, &vista, id, modo) {
+        Ok(cambios) => !cambios.is_empty(),
+        Err(i) if es_regla_4d(&i) && mergeada_en_ci(e, &principal, &vista, id, modo) => true,
+        Err(i) => return Err(i),
+    };
+    // 2 y 3. Si falta terminarla, el merge (o el que ya hizo la persona).
     let mut claves: Vec<(&str, String)> = Vec::new();
-    if !cambios.is_empty() {
+    if pendiente {
         let (t, _) = estado::tarea_de(&vista, id).map_err(|f| f.informe(NOMBRE))?;
         let (rama, base) = revision::rama_y_base(&t, NOMBRE, &txt::CARRIL_NO_SOPORTADO, false)?;
         let de_la_rama = if base == MAIN {
             hotfix::integrar(e, &principal, &t, &rama)?
         } else {
-            match integrar(e, &principal, id, (&rama, &base), modo)? {
-                Integrado::Pr(pr) => pr
-                    .map(|p| ("pr", p.numero.to_string()))
-                    .into_iter()
-                    .collect(),
-                // TASK-209c: la Regla 4D, otra vez en seco, en el informe del
-                // commit que se mergeo.
-                Integrado::Commit(sha) => {
-                    op = op.con_merge(&sha);
-                    en_seco(&op, &vista, id, modo)
+            match integrar(e, (&principal, &vista, &quien), id, (&rama, &base), modo)? {
+                Integrado::Pr(pr) => vec![("pr", pr.numero.to_string())],
+                // TASK-209c y TASK-209d: la Regla 4D, otra vez en seco y con
+                // el modo de la base de antes del merge, en el informe del
+                // commit que se mergeo. En `Ci` ese informe se acaba de
+                // guardar: la vista de antes no lo tiene.
+                Integrado::Commit(sha, antes) => {
+                    op = op.con_modo(antes).con_merge(&sha);
+                    let releida;
+                    let ahora: &dyn estado::Estado = match antes {
+                        Modo::Ci { .. } => {
+                            releida = estado::leer(g, dir)?;
+                            &releida
+                        }
+                        Modo::Local => &vista,
+                    };
+                    en_seco(&op, ahora, id, antes)
                         .map_err(|i| i.con("rama", rama.as_str()).con("commit", sha.as_str()))?;
                     Vec::new()
                 }
@@ -182,7 +237,7 @@ fn paso(e: &revision::Entorno<'_>, id: &str) -> Result<(Informe, Option<Resumen>
     }
     // El real de `## Duracion` (F8-7) con los commits de la tarea, que se
     // reconocen por el asunto: ya mergeada, despues de traer `develop`.
-    let op = if cambios.is_empty() {
+    let op = if !pendiente {
         op
     } else {
         let commits = match git::traer(g, dir, NOMBRE) {
@@ -218,30 +273,52 @@ fn paso(e: &revision::Entorno<'_>, id: &str) -> Result<(Informe, Option<Resumen>
     Ok((i, resumen))
 }
 
-/// Lo que deja [`integrar`] segun el modo de la base.
+/// Lo que deja [`integrar`].
 enum Integrado {
-    /// `Ci`: el PR mergeado, o `None` si el merge ya estaba hecho.
-    Pr(Option<PrAbierto>),
-    /// `Local`: el commit de la rama que la persona mergeo.
-    Commit(String),
+    /// `Ci`: el PR que acaba de mergear `finish`.
+    Pr(PrAbierto),
+    /// La rama que ya mergeo la persona: su commit (el segundo padre del
+    /// merge) y el modo de la base de antes del merge, que decide que
+    /// informe vale para la Regla 4D (TASK-209c y TASK-209d).
+    Commit(String, Modo),
 }
 
-/// La rama de la tarea `id` en su base segun `modo`: en `Ci`, el merge de
-/// [`integrar_con_puertas`]; en `Local`, el que ya hizo la persona
-/// ([`mergeado_sin_puertas`], TASK-209c).
+/// La rama de la tarea `id` en su base segun `modo`, con el principal, la
+/// `vista` del estado y quien lanza `finish`. Si ya la mergeo la persona
+/// ([`merge_de_la_rama`], sin conectar), [`tras_el_merge`] en los dos
+/// modos. Si no: en `Local`, [`sin_mergear`]; en `Ci`, el merge del PR
+/// abierto con sus puertas ([`integrar_pr`]) y, sin PR, `rechazada
+/// motivo=sin-pr` (o el rechazo de [`merge_de_la_rama`]: la rama borrada o
+/// que entro sin merge commit). TASK-209d: en `Ci` ya no hay «sin PR y la
+/// rama en la base, `Ok`».
 fn integrar(
     e: &revision::Entorno<'_>,
-    principal: &Path,
+    ctx: (&Path, &dyn estado::Estado, &Quien),
     id: &str,
     ramas: (&str, &str),
     modo: Modo,
 ) -> Result<Integrado, Informe> {
-    match modo {
-        Modo::Ci { .. } => integrar_con_puertas(e, principal, id, ramas).map(Integrado::Pr),
-        Modo::Local => mergeado_sin_puertas(e, principal, id, ramas).map(Integrado::Commit),
+    let ya = merge_de_la_rama(e, ctx.0, id, ramas);
+    match (modo, ya) {
+        (_, Ok(Some(merge))) => tras_el_merge(e, ctx, id, ramas, merge),
+        (Modo::Local, Ok(None)) => Err(sin_mergear(e, id, ramas)),
+        (Modo::Local, Err(i)) => Err(i),
+        (Modo::Ci { .. }, ya) => {
+            let sin_pr =
+                |_: &dyn Plataforma| Err(ya.err().unwrap_or_else(|| rechazo_sin_pr(id, ramas.0)));
+            integrar_pr(e, ctx.0, NOMBRE, ramas, sin_pr)?
+                .map(Integrado::Pr)
+                .ok_or_else(|| rechazo_sin_pr(id, ramas.0))
+        }
     }
 }
 
+/// `rechazada motivo=sin-pr` de la tarea `id` con la rama `rama`: sin PR
+/// abierto y sin la rama mergeada (lo comun de `finish` y su hotfix).
+fn rechazo_sin_pr(id: &str, rama: &str) -> Informe {
+    Fallo::de_tarea("sin-pr", Mensaje::nuevo(&txt::SIN_PR).con("rama", rama), id).informe(NOMBRE)
+}
+
 /// Un rechazo de `finish` de la tarea `id` con su `motivo`, el diagnostico
 /// `texto` con `rama` y `base`, y `rama=` en la linea.
 fn rechazo_de_rama(
@@ -258,24 +335,23 @@ fn rechazo_de_rama(
     .con("rama", rama)
 }
 
-/// En modo sin puertas (TASK-209c, criterio 1) la persona mergea y `finish`
-/// solo lo comprueba. Primero, sin conectar: el commit de `origin/<rama>`
-/// esta en `origin/<base>` por un merge suyo (el de primer padre cuyo
-/// segundo padre es el, [`git::merge_con_segundo_padre`]), y se devuelve.
-/// Si esta pero no por un merge suyo (la rama no tiene commits propios o
-/// entro sin merge commit), `rechazada motivo=sin-merge-de-la-rama
-/// commit=<sha>`; sin `origin/<rama>` (borrada tras el merge), `rechazada
-/// motivo=rama-sin-origen`. Sin mergear: con un PR de la rama contra `base`
-/// abierto, `esperando pr=<n>`; sin el (tampoco se ve un squash o un
-/// rebase), `rechazada motivo=rama-sin-mergear`. Nunca el modelo de puertas.
-fn mergeado_sin_puertas(
+/// Si la persona ya mergeo la rama de la tarea `id` en su base, sin conectar
+/// (TASK-209c, criterio 1; TASK-209d lo comparte con `Ci`): el commit de
+/// `origin/<rama>` esta en `origin/<base>` por un merge suyo (el de primer
+/// padre cuyo segundo padre es el, [`git::merge_con_segundo_padre`]): ese
+/// commit y el del merge. Si esta pero no por un merge suyo (la rama no
+/// tiene commits propios o entro sin merge commit: un fast-forward),
+/// `rechazada motivo=sin-merge-de-la-rama commit=<sha>`; sin
+/// `origin/<rama>` (borrada tras el merge), `rechazada
+/// motivo=rama-sin-origen`. Sin mergear (tampoco se ve un squash o un
+/// rebase), `None`.
+fn merge_de_la_rama(
     e: &revision::Entorno<'_>,
     principal: &Path,
     id: &str,
     (rama, base): (&str, &str),
-) -> Result<String, Informe> {
+) -> Result<Option<(String, String)>, Informe> {
     let g = e.base.git;
-    let con_rama = |i: Informe| i.con("rama", rama);
     let remota = format!("refs/remotes/{}", git::en_origin(rama));
     let Some(head) = git::commit_de(g, principal, NOMBRE, &remota)? else {
         return Err(
@@ -284,27 +360,32 @@ fn mergeado_sin_puertas(
         );
     };
     let en_base = git::en_origin(base);
-    if git::es_ancestro(g, principal, NOMBRE, &head, &en_base)? {
-        if git::merge_con_segundo_padre(g, principal, NOMBRE, &en_base, &head)?.is_some() {
-            return Ok(head);
-        }
-        return Err(rechazo_de_rama(
+    if !git::es_ancestro(g, principal, NOMBRE, &head, &en_base)? {
+        return Ok(None);
+    }
+    match git::merge_con_segundo_padre(g, principal, NOMBRE, &en_base, &head)? {
+        Some(merge) => Ok(Some((head, merge))),
+        None => Err(rechazo_de_rama(
             ("sin-merge-de-la-rama", &txt::SIN_MERGE_DE_LA_RAMA),
             id,
             (rama, base),
         )
-        .con("commit", head));
+        .con("commit", head)),
     }
-    let p = (e.conectar)().map_err(con_rama)?;
-    let abierto = p
-        .prs_abiertos(Rol::Persona)
-        .map_err(con_rama)?
-        .into_iter()
-        .find(|x| x.rama == rama && x.base == base);
+}
+
+/// En modo sin puertas (TASK-209c) y sin la rama mergeada: con un PR de la
+/// rama contra `base` abierto, `esperando pr=<n>`; sin el, `rechazada
+/// motivo=rama-sin-mergear`. Nunca el modelo de puertas.
+fn sin_mergear(e: &revision::Entorno<'_>, id: &str, (rama, base): (&str, &str)) -> Informe {
+    let abierto = (e.conectar)()
+        .and_then(|p| p.prs_abiertos(Rol::Persona))
+        .map(|l| l.into_iter().find(|x| x.rama == rama && x.base == base));
     match abierto {
-        Some(pr) => {
+        Err(i) => i.con("rama", rama),
+        Ok(Some(pr)) => {
             let n = pr.numero.to_string();
-            Err(Informe::nuevo(NOMBRE, Resultado::Esperando)
+            Informe::nuevo(NOMBRE, Resultado::Esperando)
                 .con("rama", rama)
                 .con("pr", n.as_str())
                 .diagnostico(
@@ -312,37 +393,125 @@ fn mergeado_sin_puertas(
                         .con("id", id)
                         .con("rama", rama)
                         .con("pr", n.as_str()),
-                ))
+                )
         }
-        None => Err(rechazo_de_rama(
+        Ok(None) => rechazo_de_rama(
             ("rama-sin-mergear", &txt::RAMA_SIN_MERGEAR),
             id,
             (rama, base),
-        )),
+        ),
     }
 }
 
-/// El merge del PR de la tarea `id`: el de [`integrar_pr`] con la rama
-/// «sin PR» de `finish`: si la rama ya esta en `origin/<base>`, el merge ya
-/// esta hecho (`Ok(None)`); si no, `rechazada motivo=sin-pr`.
-fn integrar_con_puertas(
+/// TASK-209d: la rama de la tarea `id` ya mergeada a mano (`head`, segundo
+/// padre del merge `merge` de primer padre de `origin/<base>`). El modo y el
+/// `revisor_id` salen de la configuracion de la base de antes del merge (su
+/// primer padre, [`config::de_commit`]), nunca de la de despues: la rama no
+/// elige su modo ni su revisor. En `Local`, nada mas (TASK-209c); en `Ci`,
+/// sin `revisor_id`, `rechazada motivo=puertas-sin-origen`, y con el, el
+/// check de ese commit ([`revisado_en_ci`]). Los `Err` llevan `rama=` y
+/// `commit=`.
+fn tras_el_merge(
     e: &revision::Entorno<'_>,
-    principal: &Path,
+    (principal, vista, quien): (&Path, &dyn estado::Estado, &Quien),
     id: &str,
     (rama, base): (&str, &str),
-) -> Result<Option<PrAbierto>, Informe> {
-    let g = e.base.git;
-    let sin_pr = |_: &dyn Plataforma| {
-        let (r, b) = (git::en_origin(rama), git::en_origin(base));
-        if git::es_ancestro(g, principal, NOMBRE, &r, &b)? {
-            return Ok(None);
+    (head, merge): (String, String),
+) -> Result<Integrado, Informe> {
+    let con = |i: Informe| i.con("rama", rama).con("commit", head.as_str());
+    let antes_del_merge = config::de_commit(e.base.git, principal, &format!("{merge}^1"));
+    let antes = revision::modo(&antes_del_merge).map_err(|i| con(i.renombrado(NOMBRE)))?;
+    if let Modo::Ci { origen } = antes {
+        let origen = origen.ok_or_else(|| con(puertas_sin_origen(base, NOMBRE)))?;
+        revisado_en_ci(e, (vista, quien), id, (rama, base), (&head, &merge), origen)
+            .map_err(con)?;
+    }
+    Ok(Integrado::Commit(head, antes))
+}
+
+/// TASK-209d: en `Ci`, la rama de la tarea `id` mergeada a mano (su commit
+/// `head`, segundo padre de `merge`) solo cierra con el check
+/// `revision-ia` en verde que publico `origen` (el revisor de la base de
+/// antes del merge) en ese commit: el del PR mergeado
+/// ([`Plataforma::pr_mergeado`]), leido con [`Plataforma::leer_revision`]
+/// sin tocarla y guardado como lo guarda `review` ([`revision::guardar`]).
+/// Con el informe verde de la CI de ese commit ya guardado (repetir tras un
+/// corte), sin conectar. Un check sin terminar (o de otro origen),
+/// `rechazada motivo=revision-ia-sin-terminar`; rojo, cancelado o
+/// ilegible, `revision-ia-no-verde`; de otro commit,
+/// `revision-ia-de-otro-commit`: nunca `esperando`, el merge ya esta hecho.
+/// En GitLab, el `no-soportada` de `pr-mergeado`, sin escribir.
+fn revisado_en_ci(
+    e: &revision::Entorno<'_>,
+    (vista, quien): (&dyn estado::Estado, &Quien),
+    id: &str,
+    (rama, base): (&str, &str),
+    (head, merge): (&str, &str),
+    origen: u64,
+) -> Result<(), Informe> {
+    let guardado =
+        revision::guardar::informe_del_commit(vista, id, head).map_err(|f| f.informe(NOMBRE))?;
+    if guardado.is_some_and(|(_, i)| i.origen == Origen::Ci && i.veredicto == Dictamen::Verde) {
+        return Ok(());
+    }
+    let p = (e.conectar)()?;
+    let pr = p.pr_mergeado(Rol::Persona, rama, base, merge)?;
+    let n = pr.to_string();
+    let rechazo = |motivo: &str, texto: &'static crate::i18n::Texto| {
+        let m = Mensaje::nuevo(texto)
+            .con("rama", rama)
+            .con("base", base)
+            .con("pr", n.as_str())
+            .con("commit", head);
+        Fallo::de_tarea(motivo, m, id)
+            .informe(NOMBRE)
+            .con("pr", n.as_str())
+    };
+    let no_verde = || rechazo("revision-ia-no-verde", &txt::REVISION_IA_NO_VERDE);
+    let leida = match p.leer_revision(Rol::Persona, pr, origen) {
+        Ok(r) => r,
+        Err(i) if i.resultado == Resultado::Esperando => {
+            return Err(rechazo(
+                "revision-ia-sin-terminar",
+                &txt::REVISION_IA_SIN_TERMINAR,
+            ));
         }
-        Err(
-            Fallo::de_tarea("sin-pr", Mensaje::nuevo(&txt::SIN_PR).con("rama", rama), id)
-                .informe(NOMBRE),
-        )
+        Err(i) if i.valor("motivo") == Some("respuesta-invalida") => return Err(no_verde()),
+        Err(i) if i.valor("pr").is_some() => return Err(i),
+        Err(i) => return Err(i.con("pr", n.as_str())),
+    };
+    if leida.sha != head {
+        let m = Mensaje::nuevo(&txt::REVISION_IA_DE_OTRO_COMMIT)
+            .con("rama", rama)
+            .con("pr", n.as_str())
+            .con("commit", head)
+            .con("sha", leida.sha.as_str());
+        return Err(Fallo::de_tarea("revision-ia-de-otro-commit", m, id)
+            .informe(NOMBRE)
+            .con("pr", n.as_str())
+            .con("sha", leida.sha.as_str()));
+    }
+    let informe = revision::informe_de(id, pr, &leida)
+        .filter(|i| i.veredicto == Dictamen::Verde)
+        .ok_or_else(no_verde)?;
+    let escribir = |op: &dyn estado::Operacion| {
+        crate::roadmap::transaccion_con_roadmap(e.base.git, e.base.dir, e.base.catalogo, op)
     };
-    integrar_pr(e, principal, NOMBRE, (rama, base), sin_pr)
+    revision::guardar(&escribir, (id, quien), &informe)
+        .map(|_| ())
+        .map_err(|i| i.con("pr", n.as_str()))
+}
+
+/// `rechazada motivo=puertas-sin-origen` de la orden `op`: la configuracion
+/// de la base no da el origen de los checks de la puerta de `base`.
+fn puertas_sin_origen(base: &str, op: &str) -> Informe {
+    Fallo::rechazada(
+        "puertas-sin-origen",
+        Mensaje::nuevo(&txt::PUERTAS_SIN_ORIGEN)
+            .con("base", base)
+            .con("orden", op),
+    )
+    .informe(op)
 }
 
 /// Sin PR de `rama` a `base`: lo abre (o da el que ya este abierto) con
@@ -418,21 +587,18 @@ pub(crate) fn integrar_pr(
     (rama, base): (&str, &str),
     sin_pr: impl FnOnce(&dyn Plataforma) -> Result<Option<PrAbierto>, Informe>,
 ) -> Result<Option<PrAbierto>, Informe> {
-    let con_rama = |i: Informe| i.con("rama", rama);
+    // Sin repetir `rama=` si ya la trae (el rechazo de `sin_pr` de `finish`
+    // con la rama borrada o sin merge suyo, TASK-209d).
+    let con_rama = |i: Informe| match i.valor("rama") {
+        Some(_) => i,
+        None => i.con("rama", rama),
+    };
     let modelo = config::de_base(e.base.git, principal)
         .ok()
         .and_then(|c| c.plataforma)
         .and_then(|p| puertas::modelo_de_base(p.proveedor, p.revisor_id, base).ok());
     let Some(modelo) = modelo else {
-        return Err(con_rama(
-            Fallo::rechazada(
-                "puertas-sin-origen",
-                Mensaje::nuevo(&txt::PUERTAS_SIN_ORIGEN)
-                    .con("base", base)
-                    .con("orden", op),
-            )
-            .informe(op),
-        ));
+        return Err(con_rama(puertas_sin_origen(base, op)));
     };
     let p = (e.conectar)().map_err(con_rama)?;
     let de_la_rama: Vec<PrAbierto> = p
````

## Excluido del diff (10 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-209d/tarea.md                                                                        | 49 -------------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-209d/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209d/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209d/planificacion/brainstorm/peticion-brainstorm-testing-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209d/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209d/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209d/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209d/planificacion/brainstorm/salida-brainstorm-testing-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209d/planificacion/plan-final.md                                    |  0
 tareas/02-en-curso/TASK-209d/tarea.md                                                                         | 71 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 10 files changed, 71 insertions(+), 49 deletions(-)
````

## Tests del diff (5 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/comun/plataforma.rs" ":(literal)crates/tc2/tests/plataforma.rs" ":(literal)crates/tc2/tests/plataforma_e2e.rs" ":(literal)crates/tc2/tests/plataforma_gitlab_e2e.rs" ":(literal)crates/tc2/tests/terminar.rs"
````

````
crates/tc2/tests/comun/plataforma.rs      |  36 +++++++++++++++++++++-
 crates/tc2/tests/plataforma.rs            |  87 +++++++++++++++++++++++++++++++++++++++++++++++++++++
 crates/tc2/tests/plataforma_e2e.rs        |  57 ++++++++++++++++++++++++++++++++---
 crates/tc2/tests/plataforma_gitlab_e2e.rs |  56 +++++++++++++++++++++++++++++++++++
 crates/tc2/tests/terminar.rs              | 245 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++-
 5 files changed, 475 insertions(+), 6 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `texto_de` (crates/tc2/src/config/mod.rs:654) ~ `texto_de` (crates/tc2/src/git/puerto.rs:760), `texto_de` (crates/tc2/src/plataforma/personas.rs:267), `texto_de` (crates/tc2/tests/comun/catalogo.rs:28)
- `un_doble_vacio_no_admite_pr_mergeado` (crates/tc2/src/plataforma/prueba.rs:33) ~ `un_doble_vacio_no_admite_merge_pr` (crates/tc2/src/plataforma/prueba.rs:24), `un_doble_vacio_no_admite_merge_pr` (crates/tc2/tests/soporte.rs:508)
- `Guardado` (crates/tc2/src/revision/mod.rs:608) ~ `guardado` (crates/tc2/src/estado/prueba.rs:92), `Guardada` (crates/tc2/src/identidad.rs:182)
- `informe_de` (crates/tc2/src/revision/mod.rs:665) ~ `informe_de` (crates/tc2/src/siguiente.rs:116), `informes_de` (crates/tc2/src/metricas/mod.rs:278)
- `guardar` (crates/tc2/src/revision/mod.rs:680) ~ `guardar` (crates/tc2/src/confianza/mod.rs:313), `guardar` (crates/tc2/src/estado/dueno.rs:28), `guardar` (crates/tc2/src/estado/pendientes.rs:99) y 4 mas

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `pr_mergeado` (crates/tc2/src/plataforma/github.rs:1044) ~ `pr_mergeado` (crates/tc2/src/plataforma/mod.rs:478)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `texto_de` (crates/tc2/src/config/mod.rs:654) ~ `texto_de_base` (crates/tc2/src/config/mod.rs:646): 100 %
- `de_commit` (crates/tc2/src/config/mod.rs:589) ~ `de_base` (crates/tc2/src/config/mod.rs:581): 96 %
- `terminar_en_ci_con_merge_exige_el_informe_ci_del_commit` (crates/tc2/src/ciclo/operacion.rs:1060) ~ `terminar_en_local_exige_el_informe_del_commit_mergeado` (crates/tc2/src/ciclo/operacion.rs:1030): 91 %
- `rechazo_sin_pr` (crates/tc2/src/terminar/mod.rs:318) ~ `puertas_sin_origen` (crates/tc2/src/terminar/mod.rs:507): 88 %
- `pr_mergeado` (crates/tc2/src/plataforma/mod.rs:478) ~ `leer_revision` (crates/tc2/src/plataforma/mod.rs:457): 87 %
- `puertas_sin_origen` (crates/tc2/src/terminar/mod.rs:507) ~ `roto` (crates/tc2/src/roadmap/mod.rs:151): 86 %

