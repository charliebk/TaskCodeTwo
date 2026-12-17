# Peticion de revision — TASK-209b (ronda 1)

- Tarea: TASK-209b — auto sin parada (parte b de TASK-209)
- Rama revisada: feature/task-209-revision-local-y-cierre-sin-puertas
- Rama base: develop
- Commit revisado (HEAD): fbb120a124667905bd5580a384da30a13a927c45
- Fecha: 2026-12-17
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-209b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-209b/tarea.md
- tareas/03-en-revision/TASK-209b/planificacion/
- crates/tc2/src/auto/fase.rs
- crates/tc2/src/auto/mod.rs
- crates/tc2/src/i18n/catalogo/lote.rs
- crates/tc2/src/lote/mod.rs
- crates/tc2/src/revision/guardar.rs
- crates/tc2/src/revision/mod.rs
- crates/tc2/tests/auto.rs
- crates/tc2/tests/comun/mod.rs
- crates/tc2/tests/lote.rs
- crates/tc2/tests/revision.rs

## Commits a revisar (git log develop..HEAD)

````
fbb120a1 docs(TASK-209b): resultado y autorrevision
124f4567 test(TASK-209b): bucle auto en local, lector por sha y rechazo del lote
f6e2d2b6 feat(TASK-209b): auto delega la revision local y no para en sin-revisor
be521619 chore(TASK-209b): tarea en curso
ad026b25 merge(TASK-209b): develop en feature/task-209-revision-local-y-cierre-sin-puertas para seguir con la parte
````

## Diff de tu dominio (10 fichero(s) de 11; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/auto/fase.rs b/crates/tc2/src/auto/fase.rs
index 20c7b2ca..6dd63f5b 100644
--- a/crates/tc2/src/auto/fase.rs
+++ b/crates/tc2/src/auto/fase.rs
@@ -17,6 +17,9 @@ pub enum Delegado {
     Implementacion,
     /// Corregir los hallazgos de la revision y hacer commit.
     Correccion,
+    /// Revisar el head en local y guardarlo con `review --informe`
+    /// (TASK-209b, modo sin puertas): no hay check que esperar.
+    Local,
 }
 
 impl Delegado {
@@ -26,6 +29,7 @@ impl Delegado {
             Self::Diseno => "diseno",
             Self::Implementacion => "implementacion",
             Self::Correccion => "correccion",
+            Self::Local => "local",
         }
     }
 
@@ -34,7 +38,7 @@ impl Delegado {
         match self {
             Self::Diseno => Fase::Plan,
             Self::Implementacion => Fase::Start,
-            Self::Correccion => Fase::Review,
+            Self::Correccion | Self::Local => Fase::Review,
         }
     }
 }
@@ -243,6 +247,9 @@ mod tests {
             fase_de(Paso::Delegar(Delegado::Correccion), ""),
             Fase::Review
         );
+        // TASK-209b: la revision local se delega en la fase de revision.
+        assert_eq!(Delegado::Local.nombre(), "local");
+        assert_eq!(fase_de(Paso::Delegar(Delegado::Local), ""), Fase::Review);
     }
 
     fn fila(modo: &str, version: &str) -> Transicion<'static> {
diff --git a/crates/tc2/src/auto/mod.rs b/crates/tc2/src/auto/mod.rs
index 0489af0c..c40eb16c 100644
--- a/crates/tc2/src/auto/mod.rs
+++ b/crates/tc2/src/auto/mod.rs
@@ -11,7 +11,10 @@
 //!   clave `delegar=`, sin codigo de salida nuevo): `auto esperando ...
 //!   delegar=diseno|implementacion|correccion agente= modelo=` con el rol y
 //!   el modelo que anoto `plan` en `roles.*` (RR-17, sin recalcular) y que
-//!   leer (`peticion=`, `plan=` o `informe=`);
+//!   leer (`peticion=`, `plan=` o `informe=`); TASK-209b: sin puertas
+//!   (`revision-ia=local`) y el head sin informe guardado, `delegar=local
+//!   plan= worktree= modelo= revisoras=` (la revision local, que se guarda
+//!   con `tc2 review --informe`); su informe vale despues como el del check;
 //! - **espera** el check `revision-ia` (`esperando
 //!   motivo=revision-ia-pendiente`);
 //! - o **para**: en una puerta de la persona (`approve`, `merge-pr`, `tag`,
@@ -34,7 +37,8 @@
 //!
 //! Linea: `auto <resultado> id= fase= accion= [motivo=] [carril=
 //! carril-minimo= paradas=] [ejecutado=] [delegar= agente= modelo=
-//! peticion=|plan=|informe=] [pr= revision-ia= hallazgos= ronda= sha=]`.
+//! peticion=|plan=|informe=] [pr= revision-ia= hallazgos= ronda= sha=]
+//! [modelo= revisoras=]` (las dos ultimas, solo con `delegar=local`).
 
 pub mod fase;
 
@@ -321,6 +325,13 @@ impl Ctx<'_> {
                     .con("plan", p::ruta_plan_final(self.id))
                     .con("worktree", git::worktree_relativo(self.id))
             }
+            // La seleccion de revision (`modelo=`, `revisoras=`) la pone
+            // `review` con la de esta misma llamada: `roles.revision` de
+            // `self.t` es la de antes de `review`.
+            Delegado::Local => i
+                .con("delegar", d.nombre())
+                .con("plan", p::ruta_plan_final(self.id))
+                .con("worktree", git::worktree_relativo(self.id)),
         }
     }
 
@@ -357,6 +368,7 @@ impl Ctx<'_> {
         let ronda: u32 = r.valor("ronda").and_then(|n| n.parse().ok()).unwrap_or(0);
         let ria = r.valor(revision::REVISION_IA).unwrap_or("sin-leer");
         let decision = tras_review((ria, r.valor("hallazgos")), ronda, self.tope, self.decide);
+        let local = decision == Ok(Delegado::Local);
         let mut i = match decision {
             Ok(d) => {
                 let mut i = self.delegar(d, &[]);
@@ -379,6 +391,15 @@ impl Ctx<'_> {
                 i = i.con(k, v);
             }
         }
+        // La revision local, con la seleccion de revision que acaba de
+        // anotar `review` (las claves tal cual, lista incluida).
+        if local {
+            let sel = r
+                .claves
+                .iter()
+                .filter(|(k, _)| k == "modelo" || k == "revisoras");
+            i.claves.extend(sel.cloned());
+        }
         i
     }
 }
@@ -390,7 +411,9 @@ type TrasReview = Result<Delegado, (Fase, (Accion, &'static str))>;
 /// Lo que toca tras `review` con `revision-ia` (`ria`) y el dictamen de
 /// los hallazgos de la ronda `ronda` (pura). `decide` es [`carril::accion`]
 /// con la situacion de la tarea en la ronda dada; `tope`, el de la tarea.
-/// `sin-revisor` y lo que no se pudo leer paran: nunca son verde.
+/// `sin-revisor` y lo que no se pudo leer paran: nunca son verde. Sin
+/// puertas (`local`), sin informe del head se delega la revision local, y
+/// con el se trata como un check terminado (TASK-209b).
 fn tras_review(
     (ria, hallazgos): (&str, Option<&str>),
     ronda: u32,
@@ -401,19 +424,30 @@ fn tras_review(
     match (ria, hallazgos) {
         ("sin-revisor", _) => Err((rev, (Accion::Detener, "sin-revisor"))),
         ("pendiente", _) => Err((rev, (Accion::Continuar, "revision-ia-pendiente"))),
+        // TASK-209b: sin puertas y el head sin informe guardado, la revision
+        // local se delega; con el, el informe vale como el del check.
+        (revision::LOCAL, None) => Ok(Delegado::Local),
         // PR listo: la puerta `merge-pr` de la persona.
-        ("ok" | "fallo", Some("verde")) => Err((Fase::MergePr, decide(Fase::MergePr, ronda))),
+        ("ok" | "fallo" | revision::LOCAL, Some("verde")) => {
+            Err((Fase::MergePr, decide(Fase::MergePr, ronda)))
+        }
         // La correccion entra en la ronda siguiente: `accion` mira su tope.
-        ("ok" | "fallo", Some("rojo")) => match decide(rev, ronda.saturating_add(1)) {
-            (Accion::Continuar, _) => Ok(Delegado::Correccion),
-            otra => Err((rev, otra)),
-        },
+        ("ok" | "fallo" | revision::LOCAL, Some("rojo")) => {
+            match decide(rev, ronda.saturating_add(1)) {
+                (Accion::Continuar, _) => Ok(Delegado::Correccion),
+                otra => Err((rev, otra)),
+            }
+        }
         // El revisor ya dice que se paso del tope: la misma parada.
-        ("ok" | "fallo", Some("tope")) => Err((rev, decide(rev, tope.saturating_add(1)))),
-        ("ok" | "fallo", Some("incompleta")) => {
+        ("ok" | "fallo" | revision::LOCAL, Some("tope")) => {
+            Err((rev, decide(rev, tope.saturating_add(1))))
+        }
+        ("ok" | "fallo" | revision::LOCAL, Some("incompleta")) => {
             Err((rev, (Accion::Detener, "hallazgos-incompleta")))
         }
-        ("ok" | "fallo", _) => Err((rev, (Accion::Detener, "hallazgos-sin-leer"))),
+        ("ok" | "fallo" | revision::LOCAL, _) => {
+            Err((rev, (Accion::Detener, "hallazgos-sin-leer")))
+        }
         _ => Err((rev, (Accion::Detener, "revision-ia-sin-leer"))),
     }
 }
@@ -449,6 +483,31 @@ mod tests {
         }
     }
 
+    /// TASK-209b: la vineta `delegar=local` de la skill `auto` dice como se
+    /// hace y se guarda la revision local (`veredicto` y `review
+    /// --informe`), que la hace un agente distinto del que implemento y que
+    /// nunca se mergea; no se confunde con la de implementar o corregir.
+    #[test]
+    fn skill_auto_delega_la_revision_local() {
+        const SKILL: &str = include_str!("../../../../plugin/skills/auto/SKILL.md");
+        let vineta = SKILL
+            .split("\n   - ")
+            .find(|v| v.contains("`delegar=local`"))
+            .map(|v| v.split_whitespace().collect::<Vec<_>>().join(" "))
+            .unwrap_or_default();
+        for exigencia in [
+            "`tc2 hallazgos veredicto",
+            "`tc2 review TASK-NNN --informe",
+            "distinto del que implemento",
+            "nunca merges",
+        ] {
+            assert!(vineta.contains(exigencia), "{exigencia}: {vineta}");
+        }
+        for ajena in ["delegar=implementacion", "delegar=correccion"] {
+            assert!(!vineta.contains(ajena), "{ajena}: {vineta}");
+        }
+    }
+
     /// F8-2: el dictamen de presupuesto por carril para el ciclo.
     #[test]
     fn dictamen_presupuesto_tokens_en_politica() {
@@ -563,17 +622,28 @@ mod tests {
             t("pendiente", None, 0),
             para(rev, Accion::Continuar, "revision-ia-pendiente")
         );
-        assert_eq!(
-            t("sin-revisor", Some("verde"), 1),
-            para(rev, Accion::Detener, "sin-revisor")
-        );
+        for h in [Some("verde"), None] {
+            assert_eq!(
+                t("sin-revisor", h, 1),
+                para(rev, Accion::Detener, "sin-revisor")
+            );
+        }
         for ria in ["sin-leer", "otro"] {
             assert_eq!(
                 t(ria, Some("verde"), 1),
                 para(rev, Accion::Detener, "revision-ia-sin-leer")
             );
         }
+        // TASK-209b: sin puertas y el head sin informe, la revision local
+        // se delega (nunca verde); con informe, como un check terminado.
+        assert_eq!(t("local", None, 0), Ok(Delegado::Local));
         for ria in ["ok", "fallo"] {
+            assert_eq!(
+                t(ria, None, 1),
+                para(rev, Accion::Detener, "hallazgos-sin-leer")
+            );
+        }
+        for ria in ["ok", "fallo", "local"] {
             assert_eq!(
                 t(ria, Some("verde"), 1),
                 para(Fase::MergePr, Accion::Detener, "merge-pr")
@@ -593,9 +663,9 @@ mod tests {
                 t(ria, Some("incompleta"), 1),
                 para(rev, Accion::Detener, "hallazgos-incompleta")
             );
-            for h in [None, Some("raro")] {
+            for h in ["raro", "sin-leer"] {
                 assert_eq!(
-                    t(ria, h, 1),
+                    t(ria, Some(h), 1),
                     para(rev, Accion::Detener, "hallazgos-sin-leer")
                 );
             }
diff --git a/crates/tc2/src/i18n/catalogo/lote.rs b/crates/tc2/src/i18n/catalogo/lote.rs
index 0d13be12..71b5f5f5 100644
--- a/crates/tc2/src/i18n/catalogo/lote.rs
+++ b/crates/tc2/src/i18n/catalogo/lote.rs
@@ -57,6 +57,10 @@ crate::i18n::textos! {
         es: "la configuracion no da un origen fijo al check verificacion (plataforma.proveedor y plataforma.revisor_id): el lote no integra sin comprobarlo y para",
         en: "the configuration gives no fixed origin to the verificacion check (plataforma.proveedor and plataforma.revisor_id): the batch does not merge without checking it and stops",
     }
+    SIN_MODO_LOCAL {
+        es: "la configuracion de la base declara modo_revision: local (sin puertas): ahi mergea la persona y el lote integraria sin ella; el lote no se lanza en ese modo. Lleva cada tarea con tc2 auto",
+        en: "the base configuration declares modo_revision: local (no gates): there the person merges and the batch would merge without them; the batch does not run in that mode. Take each task with tc2 auto",
+    }
     SIN_DEVELOP {
         es: "no hay origin/develop de donde sacar la rama del lote",
         en: "there is no origin/develop to branch the batch from",
diff --git a/crates/tc2/src/lote/mod.rs b/crates/tc2/src/lote/mod.rs
index 33e0a216..ad79ee4a 100644
--- a/crates/tc2/src/lote/mod.rs
+++ b/crates/tc2/src/lote/mod.rs
@@ -467,6 +467,9 @@ struct Lote<'a> {
     /// El origen del check `verificacion` (TASK-207): `None` si la
     /// configuracion no da uno fijo (GitLab, o sin plataforma).
     verificacion: Option<u64>,
+    /// La base declara `modo_revision: local` (TASK-209b): el lote no da
+    /// paso.
+    sin_puertas: bool,
 }
 
 impl<'a> Lote<'a> {
@@ -511,6 +514,7 @@ impl<'a> Lote<'a> {
             .as_ref()
             .and_then(|c| crate::plataforma::puertas::origenes(c.proveedor, c.revisor_id).ok())
             .and_then(|o| o.de("verificacion"));
+        let sin_puertas = revision::modo_de(&config) == revision::Modo::Local;
         Ok(Self {
             e,
             p,
@@ -521,6 +525,7 @@ impl<'a> Lote<'a> {
             diario,
             vista,
             verificacion,
+            sin_puertas,
         })
     }
 
@@ -552,6 +557,11 @@ impl<'a> Lote<'a> {
         // Con el PR final abierto el lote ya acabo: las tareas pueden estar
         // terminadas y la rama borrada, y no se mira nada mas.
         let pr_final = self.diario.as_ref().and_then(Diario::pr_final);
+        // TASK-209b: sin puertas mergea la persona; el lote integraria sin
+        // ella. Para antes de tocar nada (ni rama, ni diario, ni `auto`).
+        if pr_final.is_none() && self.sin_puertas {
+            return Ok(self.parar("lote-sin-modo-local", Mensaje::nuevo(&txt::SIN_MODO_LOCAL)));
+        }
         if pr_final.is_none() && self.plan.orden.is_empty() {
             return Ok(self.con_plan(self.parar("nada-que-integrar", Mensaje::nuevo(&txt::NADA))));
         }
diff --git a/crates/tc2/src/revision/guardar.rs b/crates/tc2/src/revision/guardar.rs
index 2d603707..16f9c2da 100644
--- a/crates/tc2/src/revision/guardar.rs
+++ b/crates/tc2/src/revision/guardar.rs
@@ -75,11 +75,38 @@ impl GuardarRevision {
 
 /// Ruta en la rama de estado del informe del commit `sha12` de la tarea
 /// `id` con la extension `ext`: la unica, la usan quien escribe
-/// ([`GuardarRevision`]) y quien lee ([`informes_de_ultima_ronda`]).
+/// ([`GuardarRevision`]) y quienes leen ([`informes_de_ultima_ronda`],
+/// [`informe_del_commit`]).
 fn ruta(id: &str, sha12: &str, ext: &str) -> String {
     format!("{id}/{CARPETA}/revision-ia-{sha12}.{ext}")
 }
 
+/// El JSON de un informe guardado; ilegible (un campo de mas, otra forma),
+/// `None`: no cuenta.
+fn de_json(texto: &str) -> Option<InformeTarea> {
+    serde_json::from_str(texto).ok()
+}
+
+/// El informe guardado de la tarea `id` para el commit `sha` (40 hex) y su
+/// ruta (TASK-209b: el head que revisa `review` en modo sin puertas). Solo
+/// por la ruta exacta de su `sha12` y si el `sha` del JSON es ese commit:
+/// el de otro commit (una ronda anterior, o el head antes de una
+/// correccion) nunca vale por el del head. Sin informe o ilegible, `None`.
+pub(crate) fn informe_del_commit(
+    estado: &dyn Estado,
+    id: &str,
+    sha: &str,
+) -> Result<Option<(String, InformeTarea)>, Fallo> {
+    let sha12: String = sha.chars().take(12).collect();
+    let r = ruta(id, &sha12, "json");
+    Ok(estado
+        .leer(&r)?
+        .as_deref()
+        .and_then(de_json)
+        .filter(|i| i.sha == sha)
+        .map(|i| (r, i)))
+}
+
 /// Los `.md` de los informes guardados de la tarea `id` en su ronda mas alta
 /// (TASK-055c): todos los empatados en ella (una ronda `ligera` no sube la
 /// ronda), en el orden de sus rutas. La ronda sale del JSON, no del nombre:
@@ -102,10 +129,7 @@ pub(crate) fn informes_de_ultima_ronda(
         .leer_varios(&jsons)?
         .into_iter()
         .zip(&shas)
-        .filter_map(|(texto, sha)| {
-            let informe: InformeTarea = serde_json::from_str(texto.as_deref()?).ok()?;
-            Some((informe.ronda, *sha))
-        })
+        .filter_map(|(texto, sha)| Some((de_json(texto.as_deref()?)?.ronda, *sha)))
         .collect();
     let Some(alta) = rondas.iter().map(|(r, _)| *r).max() else {
         return Ok(Vec::new());
@@ -196,6 +220,37 @@ mod tests {
         assert_eq!(informes_de_ultima_ronda(&s, "TASK-002"), Ok(Vec::new()));
     }
 
+    /// TASK-209b (unitario): el informe de un commit sale solo de la ruta de
+    /// su `sha12` y si su `sha` es ese commit. Otro commit (aunque comparta
+    /// los 12 primeros caracteres), uno sin informe o un JSON ilegible, nada.
+    #[test]
+    fn informe_del_commit_por_sha_exacto() {
+        let [(ruta_a, json_a), md_a] = guardado("TASK-001", 'a', 2);
+        let ilegible = guardado("TASK-001", 'e', 1)[0].clone();
+        let s = EnMemoria(
+            [
+                (ruta_a.clone(), json_a),
+                md_a,
+                (
+                    ilegible.0,
+                    ilegible.1.replacen('{', "{\n  \"extra\": 1,", 1),
+                ),
+            ]
+            .into_iter()
+            .collect(),
+        );
+        let a = "a".repeat(40);
+        assert_eq!(
+            informe_del_commit(&s, "TASK-001", &a),
+            Ok(Some((ruta_a, informe("TASK-001", 'a', 2))))
+        );
+        let mismo_prefijo = format!("{}b", "a".repeat(39));
+        for sha in [mismo_prefijo, "f".repeat(40), "e".repeat(40)] {
+            assert_eq!(informe_del_commit(&s, "TASK-001", &sha), Ok(None), "{sha}");
+        }
+        assert_eq!(informe_del_commit(&s, "TASK-002", &a), Ok(None));
+    }
+
     /// TASK-055c criterio 3 (unitario): con el JSON ya publicado y un `.md`
     /// antiguo sin la seccion de la Regla 4D, repetir el guardado da un solo
     /// cambio, el del `.md`, con la seccion.
diff --git a/crates/tc2/src/revision/mod.rs b/crates/tc2/src/revision/mod.rs
index ebe2d8ce..7e78cd36 100644
--- a/crates/tc2/src/revision/mod.rs
+++ b/crates/tc2/src/revision/mod.rs
@@ -36,7 +36,10 @@
 //! de la base, [`modo`]): no hay check que leer (`revision-ia=local`) y
 //! `review --informe <dir>` guarda la salida de `tc2 hallazgos veredicto
 //! --salida <dir>` por el mismo [`GuardarRevision`] (misma ruta, `origen:
-//! local`), leida y validada antes de empujar nada.
+//! local`), leida y validada antes de empujar nada. TASK-209b: sin
+//! `--informe`, la linea dice el informe ya guardado del head de la rama
+//! ([`guardar::informe_del_commit`]); sin el, no lleva `hallazgos=` (el head
+//! esta sin revisar).
 //!
 //! Linea: `review ok id=TASK-NNN rama=<r> pr=<n> estado=en-revision
 //! revision-ia=<ok|pendiente|fallo|sin-revisor|sin-leer|local>
@@ -121,19 +124,28 @@ pub enum Modo {
 /// `plataforma.revisor_id` no llega aqui: lo rechaza la propia lectura.
 pub fn modo(leida: &Result<config::Config, Informe>) -> Result<Modo, Informe> {
     match leida {
-        Ok(c) if c.modo_revision == config::ModoRevision::Local => Ok(Modo::Local),
-        Ok(c) => Ok(Modo::Ci {
-            origen: c
-                .plataforma
-                .as_ref()
-                .and_then(|p| p.revisor_id)
-                .filter(|id| *id != 0),
-        }),
+        Ok(c) => Ok(modo_de(c)),
         Err(i) if config::falta(i) => Ok(Modo::Ci { origen: None }),
         Err(i) => Err(i.clone().renombrado(NOMBRE)),
     }
 }
 
+/// El modo de revision de una configuracion ya leida (la parte de [`modo`]
+/// que no depende de la lectura): la usa tambien `tc2 lote` (TASK-209b),
+/// que lee la base con su propia politica.
+pub fn modo_de(c: &config::Config) -> Modo {
+    if c.modo_revision == config::ModoRevision::Local {
+        return Modo::Local;
+    }
+    Modo::Ci {
+        origen: c
+            .plataforma
+            .as_ref()
+            .and_then(|p| p.revisor_id)
+            .filter(|id| *id != 0),
+    }
+}
+
 /// `review TASK-NNN [--informe <dir>]` (sin `--json`, que quita `lib.rs`).
 /// `<dir>` es relativo a la carpeta de la orden.
 pub fn orden(args: &[String], e: &Entorno<'_>) -> Informe {
@@ -534,6 +546,18 @@ fn paso(e: &Entorno<'_>, id: &str, informe: Option<&Path>) -> Result<Informe, In
                 .map_err(|i| con_pr(i, publicado.pr))?,
         );
     }
+    // TASK-209b: sin puertas y sin `--informe`, el informe ya guardado del
+    // head de la rama, solo el de ese commit: `auto` sabe si el head esta
+    // revisado (y como) sin leerlo por su cuenta; uno de otro commit no da
+    // `hallazgos=`.
+    if modo == Modo::Local
+        && local.is_none()
+        && let Some(sha) = git::commit_de(g, &principal, NOMBRE, &format!("refs/heads/{rama}"))?
+        && let Some((ruta, inf)) = guardar::informe_del_commit(&vista, id, &sha)
+            .map_err(|f| con_pr(f.informe(NOMBRE), publicado.pr))?
+    {
+        leido_tras_push = Some(Some(Guardado::de(&inf, ruta, false)));
+    }
     let guardado = previo.as_ref().is_some_and(|g| g.escrito)
         || leido_tras_push
             .as_ref()
@@ -594,6 +618,17 @@ struct Guardado {
 }
 
 impl Guardado {
+    /// Lo que dice la linea de `informe`, guardado en `ruta` (recien
+    /// escrito o no): el mismo para lo que se escribe y lo que se lee.
+    fn de(informe: &InformeTarea, ruta: String, escrito: bool) -> Self {
+        Self {
+            veredicto: informe.veredicto.texto(),
+            informe: Some((ruta, informe.ronda, informe.nuevos, informe.cerrados)),
+            sha: Some(informe.sha.clone()),
+            escrito,
+        }
+    }
+
     fn sin_leer() -> Self {
         Self {
             veredicto: "sin-leer",
@@ -652,17 +687,7 @@ fn guardar(
         Resultado::SinCambios => false,
         _ => return Err(estado::con_dueno(gr, op.dueno.login())),
     };
-    Ok(Guardado {
-        veredicto: informe.veredicto.texto(),
-        informe: Some((
-            op.ruta_json(),
-            informe.ronda,
-            informe.nuevos,
-            informe.cerrados,
-        )),
-        sha: Some(informe.sha.clone()),
-        escrito,
-    })
+    Ok(Guardado::de(informe, op.ruta_json(), escrito))
 }
 
 /// Los avisos de desviacion y diluvio (TASK-176) de la tarea `id` con el
````

## Excluido del diff (10 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-209b/tarea.md                                                                        | 45 ---------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-209b/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209b/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209b/planificacion/brainstorm/peticion-brainstorm-testing-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209b/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209b/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209b/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209b/planificacion/brainstorm/salida-brainstorm-testing-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209b/planificacion/plan-final.md                                    |  0
 tareas/02-en-curso/TASK-209b/tarea.md                                                                         | 67 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 10 files changed, 67 insertions(+), 45 deletions(-)
````

## Tests del diff (4 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/auto.rs" ":(literal)crates/tc2/tests/comun/mod.rs" ":(literal)crates/tc2/tests/lote.rs" ":(literal)crates/tc2/tests/revision.rs"
````

````
crates/tc2/tests/auto.rs      | 113 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++--
 crates/tc2/tests/comun/mod.rs |  37 +++++++++++++++++++++++++++++++++++++
 crates/tc2/tests/lote.rs      |  35 +++++++++++++++++++++++++++++++++++
 crates/tc2/tests/revision.rs  |  57 ++++++++++++++++++++++-----------------------------------
 4 files changed, 205 insertions(+), 37 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `skill_auto_delega_la_revision_local` (crates/tc2/src/auto/mod.rs:491) ~ `skill_auto_pide_la_autorrevision_al_implementador` (crates/tc2/src/auto/mod.rs:431): 88 %

