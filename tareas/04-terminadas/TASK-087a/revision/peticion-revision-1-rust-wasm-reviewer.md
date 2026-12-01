# Peticion de revision — TASK-087a (ronda 1)

- Tarea: TASK-087a — Arrastres de TASK-086 y TASK-039 (parte a de TASK-087)
- Rama revisada: feature/task-087-f4-8-fallos-presupuesto-reanudacion-e-in
- Rama base: develop
- Commit revisado (HEAD): f74dcae109074184f1e4b5d1d47d44e04c831e85
- Fecha: 2026-12-01
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-087a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-087a/tarea.md
- tareas/03-en-revision/TASK-087a/planificacion/
- crates/tc2/src/i18n/catalogo/cli.rs
- crates/tc2/src/i18n/catalogo/plataforma.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/lote/mod.rs
- crates/tc2/src/plataforma/github.rs
- crates/tc2/src/plataforma/gitlab.rs
- crates/tc2/src/plataforma/mod.rs
- crates/tc2/src/plataforma/operaciones.rs
- crates/tc2/tests/comun/plataforma.rs
- crates/tc2/tests/lote.rs
- crates/tc2/tests/plataforma.rs
- crates/tc2/tests/plataforma_gitlab.rs

## Commits a revisar (git log develop..HEAD)

````
f74dcae1 docs(TASK-087a): autorrevision
d1bb8568 fix(TASK-087a): integrar_en_lote exige la base exacta del lote y base_de_leidas falla cerrado con rama editada
336c795b chore(TASK-087a): tarea en curso
````

## Diff de tu dominio (12 fichero(s) de 12; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/cli.rs b/crates/tc2/src/i18n/catalogo/cli.rs
index 60e3c945..9abb585d 100644
--- a/crates/tc2/src/i18n/catalogo/cli.rs
+++ b/crates/tc2/src/i18n/catalogo/cli.rs
@@ -33,6 +33,10 @@ crate::i18n::textos! {
         es: "uso: actualizar-rama [--json]",
         en: "usage: actualizar-rama [--json]",
     }
+    RAMA_EDITADA {
+        es: "la rama {rama} lleva el ID de {id}, pero su tarea.md dice rama: {declarada}: vuelve a {declarada} o corrige la clave rama: de {id}; no se adivina la base",
+        en: "branch {rama} carries the ID of {id}, but its tarea.md says rama: {declarada}: go back to {declarada} or fix the rama: key of {id}; the base is not guessed",
+    }
     TITULO_INVALIDO {
         es: "el titulo no puede estar vacio ni llevar saltos de linea, tabuladores ni otros caracteres de control",
         en: "the title cannot be empty or contain line breaks, tabs or other control characters",
diff --git a/crates/tc2/src/i18n/catalogo/plataforma.rs b/crates/tc2/src/i18n/catalogo/plataforma.rs
index f3bb7727..583aad4e 100644
--- a/crates/tc2/src/i18n/catalogo/plataforma.rs
+++ b/crates/tc2/src/i18n/catalogo/plataforma.rs
@@ -160,9 +160,13 @@ crate::i18n::textos! {
         es: "integrar-en-lote necesita el ID TASK-NNN de la tarea para el trailer Tarea: del merge",
         en: "integrar-en-lote needs the task ID TASK-NNN for the Tarea: trailer of the merge",
     }
+    INTEGRAR_SIN_LOTE {
+        es: "integrar-en-lote necesita la rama lote/<nombre> del lote contra la que va el PR",
+        en: "integrar-en-lote needs the batch's lote/<name> branch the PR targets",
+    }
     BASE_NO_ES_LOTE {
-        es: "integrar-en-lote solo mergea un PR contra una rama lote/<nombre>, y este va contra {base}: el merge en develop o main es de la persona",
-        en: "integrar-en-lote only merges a PR into a lote/<name> branch, and this one targets {base}: merging into develop or main is up to the person",
+        es: "integrar-en-lote solo mergea un PR contra la rama de su lote, {esperada}, y este va contra {base}: cambia la base del PR a {esperada}; el merge en develop, main u otro lote no es suyo",
+        en: "integrar-en-lote only merges a PR into its batch branch, {esperada}, and this one targets {base}: change the PR base to {esperada}; merging into develop, main or another batch is not its job",
     }
     SHA_ESPERADO_COMPLETO {
         es: "el sha esperado tiene que ser completo (40 o 64 hex en minusculas)",
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index 690e4de7..ef3dff32 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -369,43 +369,80 @@ fn base_de_la_rama_actual(
     };
     let leidas =
         estado::tareas(&vista, &estado::Estado::rutas(&vista)).map_err(|f| f.informe(op))?;
-    let base = base_de_leidas(&leidas, &rama).map_err(|(id, error)| {
-        Informe::nuevo(op, Resultado::Rechazada)
-            .con("motivo", "tarea-ilegible")
-            .con("id", id.as_str())
-            .diagnostico(
+    let base = base_de_leidas(&leidas, &rama).map_err(|e| {
+        let (motivo, id, diag) = match e {
+            SinBase::Ilegible { id, error } => (
+                "tarea-ilegible",
+                id.clone(),
                 Mensaje::nuevo(&i18n::catalogo::comun::TAREA_ILEGIBLE)
                     .con("id", id)
                     .con("error", error),
-            )
+            ),
+            SinBase::RamaEditada { id, declarada } => (
+                "rama-editada",
+                id.clone(),
+                Mensaje::nuevo(&txt::RAMA_EDITADA)
+                    .con("rama", rama.as_str())
+                    .con("id", id)
+                    .con("declarada", declarada),
+            ),
+        };
+        Informe::nuevo(op, Resultado::Rechazada)
+            .con("motivo", motivo)
+            .con("id", id.as_str())
+            .diagnostico(diag)
     })?;
     Ok(git::en_origin(tarea::base_de(base.as_deref(), &rama)))
 }
 
+/// Por que [`base_de_leidas`] no da la base de la rama: la tarea cuyo ID
+/// lleva la rama no se entiende, o su `rama:` es otra.
+#[derive(Debug, PartialEq, Eq)]
+enum SinBase {
+    Ilegible {
+        id: String,
+        error: String,
+    },
+    /// `declarada`: la `rama:` del `tarea.md` (vacia si no tiene).
+    RamaEditada {
+        id: String,
+        declarada: String,
+    },
+}
+
 /// La clave `base:` de la tarea de `leidas` cuya `rama:` es `rama`. Falla
-/// cerrado (MEN-1 de la ronda 1 de TASK-086): si el `tarea.md` de la tarea
-/// cuyo ID lleva la rama (`<tipo>/task-nnn-...`) no se entiende, `Err((id,
-/// error))` en vez de caer a la base del prefijo.
-fn base_de_leidas(
-    leidas: &[estado::Leida],
-    rama: &str,
-) -> Result<Option<String>, (String, String)> {
+/// cerrado en vez de caer a la base del prefijo si la tarea cuyo ID lleva
+/// la rama (`<tipo>/task-nnn-...`) no se entiende (MEN-1 de la ronda 1 de
+/// TASK-086) o, sin ninguna tarea con esa `rama:`, la suya es otra (la rama
+/// se edito a mano; arrastre de TASK-039).
+fn base_de_leidas(leidas: &[estado::Leida], rama: &str) -> Result<Option<String>, SinBase> {
     let nombre = rama.split_once('/').map_or("", |(_, n)| n);
+    let es_de_la_rama = |id: &str| nombre.starts_with(&format!("{}-", id.to_lowercase()));
+    let mut editada = None;
     for (ruta, d) in leidas {
         match d {
             Ok(tarea::Documento::Formato2(t, _)) if t.rama.as_deref() == Some(rama) => {
                 return Ok(t.base.clone());
             }
+            Ok(tarea::Documento::Formato2(t, _)) if es_de_la_rama(&t.id) => {
+                editada.get_or_insert_with(|| SinBase::RamaEditada {
+                    id: t.id.clone(),
+                    declarada: t.rama.clone().unwrap_or_default(),
+                });
+            }
             Ok(_) => {}
             Err(e) => {
                 let id = ruta.split('/').next().unwrap_or_default();
-                if nombre.starts_with(&format!("{}-", id.to_lowercase())) {
-                    return Err((id.to_owned(), e.to_string()));
+                if es_de_la_rama(id) {
+                    return Err(SinBase::Ilegible {
+                        id: id.to_owned(),
+                        error: e.to_string(),
+                    });
                 }
             }
         }
     }
-    Ok(None)
+    editada.map_or(Ok(None), Err)
 }
 
 /// `identidad [--json]` (F2-13) en la carpeta actual, con el terminal y los
@@ -817,7 +854,49 @@ mod tests {
         );
         assert_eq!(base_de_leidas(&leidas, "fix/task-009-x"), Ok(None));
         let r = base_de_leidas(&leidas, "feature/task-001-uno");
-        assert_eq!(r.map_err(|(id, _)| id), Err("TASK-001".to_owned()));
+        assert!(matches!(r, Err(SinBase::Ilegible { id, .. }) if id == "TASK-001"));
+    }
+
+    /// Arrastre de TASK-039 (Parte a de TASK-087a): si la rama lleva el ID
+    /// de una tarea cuya `rama:` es otra (rama editada a mano), error en vez
+    /// de caer a `develop`; si otra tarea si tiene esa `rama:`, manda esa.
+    #[test]
+    fn base_de_leidas_rama_editada_falla_cerrado() {
+        let tarea_con = |id: &str, rama: Option<&str>| {
+            let mut t = tarea::Tarea::nueva(id, "Una", "2026-12-01");
+            t.rama = rama.map(str::to_owned);
+            t.base = Some("lote/noche".to_owned());
+            tarea::Documento::Formato2(t, tarea::Cuerpo::plantilla())
+        };
+        let leidas: Vec<estado::Leida> = vec![
+            (
+                "TASK-001/tarea.md".to_owned(),
+                Ok(tarea_con("TASK-001", Some("feature/task-001-uno"))),
+            ),
+            (
+                "TASK-002/tarea.md".to_owned(),
+                Ok(tarea_con("TASK-002", None)),
+            ),
+        ];
+        assert_eq!(
+            base_de_leidas(&leidas, "feature/task-001-uno-bis"),
+            Err(SinBase::RamaEditada {
+                id: "TASK-001".to_owned(),
+                declarada: "feature/task-001-uno".to_owned(),
+            })
+        );
+        assert_eq!(
+            base_de_leidas(&leidas, "fix/task-002-dos"),
+            Err(SinBase::RamaEditada {
+                id: "TASK-002".to_owned(),
+                declarada: String::new(),
+            })
+        );
+        assert_eq!(
+            base_de_leidas(&leidas, "feature/task-001-uno"),
+            Ok(Some("lote/noche".to_owned()))
+        );
+        assert_eq!(base_de_leidas(&leidas, "fix/task-009-x"), Ok(None));
     }
 
     #[test]
diff --git a/crates/tc2/src/lote/mod.rs b/crates/tc2/src/lote/mod.rs
index a60ca283..d49f26b3 100644
--- a/crates/tc2/src/lote/mod.rs
+++ b/crates/tc2/src/lote/mod.rs
@@ -544,7 +544,7 @@ impl<'a> Lote<'a> {
                 .con("pr", pr.to_string()));
         }
         let p = (self.e.conectar)()?;
-        let r = p.integrar_en_lote(pr, sha, id);
+        let r = p.integrar_en_lote(pr, sha, id, &self.rama);
         if r.resultado != Resultado::Ok {
             let motivo = match r.valor("motivo") {
                 Some("head-cambiado") => "interferida-cas",
diff --git a/crates/tc2/src/plataforma/github.rs b/crates/tc2/src/plataforma/github.rs
index ecfe0ee3..9d7ca51a 100644
--- a/crates/tc2/src/plataforma/github.rs
+++ b/crates/tc2/src/plataforma/github.rs
@@ -16,10 +16,10 @@ use super::credenciales::{Credenciales, Rol};
 use super::errores::{self, es_aviso_de_plan};
 use super::http::{Base, Metodo, codificar};
 use super::operaciones::{
-    self, ABRIR_PR, AbrePr, Creado, FIRMA_COMMIT, IDENTIDAD, INTEGRAR_EN_LOTE, LEER_PERMISOS_CI,
-    LEER_PLAN, LEER_PUERTAS, MERGE_PR, PRS_ABIERTOS, PrLeido, base_de_lote, entrada_estado,
-    entrada_integrar, entrada_merge, mensaje_integracion, merge_fallido, mismo_head, segun_estado,
-    sin_revisor,
+    self, ABRIR_PR, AbrePr, Creado, EnLote, FIRMA_COMMIT, IDENTIDAD, INTEGRAR_EN_LOTE,
+    LEER_PERMISOS_CI, LEER_PLAN, LEER_PUERTAS, MERGE_PR, PRS_ABIERTOS, PrLeido, base_de_lote,
+    entrada_estado, entrada_integrar, entrada_merge, mensaje_integracion, merge_fallido,
+    mismo_head, segun_estado, sin_revisor,
 };
 use super::puertas::{self, EstadoCheck, Lecturas, Origenes, Puerta};
 use super::{
@@ -434,9 +434,16 @@ impl AbrePr for GitHub {
 impl GitHub {
     /// El merge commit por API del PR `pr` si su head sigue siendo `sha`
     /// (CAS), con el rol `rol`: el cuerpo comun de `merge-pr` (persona) y de
-    /// `integrar-en-lote` (agente, con `tarea`: solo contra `lote/*` y con
+    /// `integrar-en-lote` (agente, con `lote`: solo contra su `lote/<nombre>` y con
     /// el trailer `Tarea:` en el mensaje). La entrada ya esta validada.
-    fn merge_con(&self, op: &str, rol: Rol, pr: u64, sha: &str, tarea: Option<&str>) -> Informe {
+    fn merge_con(
+        &self,
+        op: &str,
+        rol: Rol,
+        pr: u64,
+        sha: &str,
+        lote: Option<EnLote<'_>>,
+    ) -> Informe {
         let permiso = "contents:write";
         let p: PrApi = match self.con.leer(op, rol, permiso, self.ep(&Endpoint::Pr(pr))) {
             Ok(p) => p,
@@ -445,8 +452,8 @@ impl GitHub {
         if let Err(i) = segun_estado(op, pr, p.merged, p.state == "open", &t::PR_CERRADO) {
             return i;
         }
-        if tarea.is_some()
-            && let Err(i) = base_de_lote(pr, &p.base.nombre)
+        if let Some(l) = lote
+            && let Err(i) = base_de_lote(pr, &p.base.nombre, l.base)
         {
             return i;
         }
@@ -454,8 +461,8 @@ impl GitHub {
             return i;
         }
         let mut datos = serde_json::json!({ "merge_method": "merge", "sha": sha });
-        if let Some(id) = tarea {
-            let (titulo, cuerpo) = mensaje_integracion(id, pr);
+        if let Some(l) = lote {
+            let (titulo, cuerpo) = mensaje_integracion(l.tarea, pr);
             datos["commit_title"] = titulo.into();
             datos["commit_message"] = cuerpo.into();
         }
@@ -702,11 +709,12 @@ impl Plataforma for GitHub {
         self.merge_con(MERGE_PR, Rol::Persona, pr, sha, None)
     }
 
-    fn integrar_en_lote(&self, pr: u64, sha: &str, tarea: &str) -> Informe {
-        if let Err(i) = entrada_integrar(sha, tarea) {
+    fn integrar_en_lote(&self, pr: u64, sha: &str, tarea: &str, base: &str) -> Informe {
+        let lote = EnLote { tarea, base };
+        if let Err(i) = entrada_integrar(sha, lote) {
             return i;
         }
-        self.merge_con(INTEGRAR_EN_LOTE, Rol::Agente, pr, sha, Some(tarea))
+        self.merge_con(INTEGRAR_EN_LOTE, Rol::Agente, pr, sha, Some(lote))
     }
 
     fn leer_puertas(&self, rol: Rol, rama: &str) -> Paso<ReglasLeidas> {
diff --git a/crates/tc2/src/plataforma/gitlab.rs b/crates/tc2/src/plataforma/gitlab.rs
index 636807df..ccff162b 100644
--- a/crates/tc2/src/plataforma/gitlab.rs
+++ b/crates/tc2/src/plataforma/gitlab.rs
@@ -17,10 +17,10 @@ use super::credenciales::{Credenciales, Rol};
 use super::errores;
 use super::http::{Base, Metodo, codificar};
 use super::operaciones::{
-    self, ABRIR_PR, AbrePr, Creado, FIRMA_COMMIT, IDENTIDAD, INTEGRAR_EN_LOTE, LEER_PERMISOS_CI,
-    LEER_PLAN, LEER_PUERTAS, MERGE_PR, PRS_ABIERTOS, PrLeido, base_de_lote, entrada_estado,
-    entrada_integrar, entrada_merge, mensaje_integracion, merge_fallido, mismo_head, segun_estado,
-    sin_revisor,
+    self, ABRIR_PR, AbrePr, Creado, EnLote, FIRMA_COMMIT, IDENTIDAD, INTEGRAR_EN_LOTE,
+    LEER_PERMISOS_CI, LEER_PLAN, LEER_PUERTAS, MERGE_PR, PRS_ABIERTOS, PrLeido, base_de_lote,
+    entrada_estado, entrada_integrar, entrada_merge, mensaje_integracion, merge_fallido,
+    mismo_head, segun_estado, sin_revisor,
 };
 use super::puertas::{self, EstadoCheck, Lecturas, Objetivo, Origenes, Puerta};
 use super::{
@@ -566,9 +566,16 @@ fn estado_check(s: &str) -> EstadoCheck {
 impl GitLab {
     /// El merge commit por API del MR `pr` si su head sigue siendo `sha`
     /// (CAS), con el rol `rol`: el cuerpo comun de `merge-pr` (persona) y de
-    /// `integrar-en-lote` (agente, con `tarea`: solo contra `lote/*` y con
+    /// `integrar-en-lote` (agente, con `lote`: solo contra su `lote/<nombre>` y con
     /// el trailer `Tarea:` en el mensaje). La entrada ya esta validada.
-    fn merge_con(&self, op: &str, rol: Rol, pr: u64, sha: &str, tarea: Option<&str>) -> Informe {
+    fn merge_con(
+        &self,
+        op: &str,
+        rol: Rol,
+        pr: u64,
+        sha: &str,
+        lote: Option<EnLote<'_>>,
+    ) -> Informe {
         let m: MrApi = match self
             .con
             .leer(op, rol, PERMISO_MERGE, self.ep(&Endpoint::Mr(pr)))
@@ -585,8 +592,8 @@ impl GitLab {
         ) {
             return i;
         }
-        if tarea.is_some()
-            && let Err(i) = base_de_lote(pr, &m.target_branch)
+        if let Some(l) = lote
+            && let Err(i) = base_de_lote(pr, &m.target_branch, l.base)
         {
             return i;
         }
@@ -596,8 +603,8 @@ impl GitLab {
         let mut datos = serde_json::json!({
             "sha": sha, "squash": false, "should_remove_source_branch": false,
         });
-        if let Some(id) = tarea {
-            let (titulo, cuerpo) = mensaje_integracion(id, pr);
+        if let Some(l) = lote {
+            let (titulo, cuerpo) = mensaje_integracion(l.tarea, pr);
             datos["merge_commit_message"] = format!("{titulo}\n\n{cuerpo}").into();
         }
         let datos = datos.to_string();
@@ -823,11 +830,12 @@ impl Plataforma for GitLab {
         self.merge_con(MERGE_PR, Rol::Persona, pr, sha, None)
     }
 
-    fn integrar_en_lote(&self, pr: u64, sha: &str, tarea: &str) -> Informe {
-        if let Err(i) = entrada_integrar(sha, tarea) {
+    fn integrar_en_lote(&self, pr: u64, sha: &str, tarea: &str, base: &str) -> Informe {
+        let lote = EnLote { tarea, base };
+        if let Err(i) = entrada_integrar(sha, lote) {
             return i;
         }
-        self.merge_con(INTEGRAR_EN_LOTE, Rol::Agente, pr, sha, Some(tarea))
+        self.merge_con(INTEGRAR_EN_LOTE, Rol::Agente, pr, sha, Some(lote))
     }
 
     fn leer_puertas(&self, rol: Rol, rama: &str) -> Paso<ReglasLeidas> {
diff --git a/crates/tc2/src/plataforma/mod.rs b/crates/tc2/src/plataforma/mod.rs
index 8526a120..9d0229e2 100644
--- a/crates/tc2/src/plataforma/mod.rs
+++ b/crates/tc2/src/plataforma/mod.rs
@@ -468,11 +468,11 @@ pub trait Plataforma {
     /// `integrar-en-lote` (agente; F4-7, ADR F1-16 decision 5): merge commit
     /// del PR `pr` de la tarea `tarea` en su rama de lote si su head sigue
     /// siendo `sha` (el revisado, CAS). Solo si la base del PR es
-    /// `lote/<nombre>` (se lee antes de escribir); el mensaje lleva el
-    /// trailer `Tarea: <tarea>`. Por defecto, `rechazada
-    /// motivo=no-soportada`.
-    fn integrar_en_lote(&self, pr: u64, sha: &str, tarea: &str) -> Informe {
-        let _ = (pr, sha, tarea);
+    /// exactamente `base`, la `lote/<nombre>` del lote (se lee antes de
+    /// escribir; otro `lote/*` tampoco vale); el mensaje lleva el trailer
+    /// `Tarea: <tarea>`. Por defecto, `rechazada motivo=no-soportada`.
+    fn integrar_en_lote(&self, pr: u64, sha: &str, tarea: &str, base: &str) -> Informe {
+        let _ = (pr, sha, tarea, base);
         Informe::nuevo(
             operaciones::INTEGRAR_EN_LOTE,
             crate::contrato::Resultado::Rechazada,
diff --git a/crates/tc2/src/plataforma/operaciones.rs b/crates/tc2/src/plataforma/operaciones.rs
index e2ceeabb..a5aaed4e 100644
--- a/crates/tc2/src/plataforma/operaciones.rs
+++ b/crates/tc2/src/plataforma/operaciones.rs
@@ -121,9 +121,18 @@ pub(crate) fn entrada_merge(sha: &str, exigir_persona: impl FnOnce() -> Paso<()>
     exigir_persona()
 }
 
-/// Entrada de `integrar-en-lote` (agente): el sha completo y el ID de la
-/// tarea del trailer, sin llamar si no valen.
-pub(crate) fn entrada_integrar(sha: &str, tarea: &str) -> Paso<()> {
+/// La tarea de `integrar-en-lote` (el trailer `Tarea:`) y la rama
+/// `lote/<nombre>` de su lote (la unica base que se acepta).
+#[derive(Debug, Clone, Copy)]
+pub(crate) struct EnLote<'a> {
+    pub tarea: &'a str,
+    pub base: &'a str,
+}
+
+/// Entrada de `integrar-en-lote` (agente): el sha completo, el ID de la
+/// tarea del trailer y la rama `lote/<nombre>` del lote, sin llamar si no
+/// valen.
+pub(crate) fn entrada_integrar(sha: &str, lote: EnLote<'_>) -> Paso<()> {
     if !es_sha(sha) {
         return Err(uso(
             INTEGRAR_EN_LOTE,
@@ -131,25 +140,37 @@ pub(crate) fn entrada_integrar(sha: &str, tarea: &str) -> Paso<()> {
             &t::SHA_ESPERADO_COMPLETO,
         ));
     }
-    if !crate::tarea::id_valido(tarea) {
+    if !crate::tarea::id_valido(lote.tarea) {
         return Err(uso(INTEGRAR_EN_LOTE, "id-invalido", &t::INTEGRAR_SIN_TAREA));
     }
+    if !crate::tarea::rama_de_lote_valida(lote.base) {
+        return Err(uso(
+            INTEGRAR_EN_LOTE,
+            "base-invalida",
+            &t::INTEGRAR_SIN_LOTE,
+        ));
+    }
     Ok(())
 }
 
-/// `integrar-en-lote` solo mergea un PR cuya base es una rama de lote
-/// (`lote/<nombre>`): contra `develop`, `main` u otra, `rechazada
+/// `integrar-en-lote` solo mergea un PR cuya base es exactamente la rama de
+/// su lote (`esperada`, `lote/<nombre>`; MEN-2 de TASK-086): contra
+/// `develop`, `main`, otro `lote/*` u otra, `rechazada
 /// motivo=base-no-es-lote` antes de escribir nada (el merge en `develop` es
 /// de la persona, F1-6 decision 4).
-pub(crate) fn base_de_lote(pr: u64, base: &str) -> Paso<()> {
-    if crate::tarea::rama_de_lote_valida(base) {
+pub(crate) fn base_de_lote(pr: u64, base: &str, esperada: &str) -> Paso<()> {
+    if base == esperada {
         return Ok(());
     }
     Err(Informe::nuevo(INTEGRAR_EN_LOTE, Resultado::Rechazada)
         .con("pr", pr.to_string())
         .con("base", base)
         .con("motivo", "base-no-es-lote")
-        .diagnostico(Mensaje::nuevo(&t::BASE_NO_ES_LOTE).con("base", base)))
+        .diagnostico(
+            Mensaje::nuevo(&t::BASE_NO_ES_LOTE)
+                .con("base", base)
+                .con("esperada", esperada),
+        ))
 }
 
 /// Titulo y cuerpo del merge de `integrar-en-lote` del PR `pr` de la tarea
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-087a/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-087a/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-087a/tarea.md                                    | 11 +++++++++--
 3 files changed, 9 insertions(+), 2 deletions(-)
````

## Tests del diff (4 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/comun/plataforma.rs" ":(literal)crates/tc2/tests/lote.rs" ":(literal)crates/tc2/tests/plataforma.rs" ":(literal)crates/tc2/tests/plataforma_gitlab.rs"
````

````
crates/tc2/tests/comun/plataforma.rs  |  6 +++---
 crates/tc2/tests/lote.rs              |  4 ++--
 crates/tc2/tests/plataforma.rs        | 37 +++++++++++++++++++++++++++++++++----
 crates/tc2/tests/plataforma_gitlab.rs | 41 ++++++++++++++++++++++++++++++++++++++---
 4 files changed, 76 insertions(+), 12 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `merge_con` (crates/tc2/src/plataforma/github.rs:439) ~ `merge_con` (crates/tc2/src/plataforma/gitlab.rs:571)
- `integrar_en_lote` (crates/tc2/src/plataforma/github.rs:712) ~ `integrar_en_lote` (crates/tc2/src/plataforma/gitlab.rs:826), `integrar_en_lote` (crates/tc2/src/plataforma/mod.rs:474), `integrar_en_lote` (crates/tc2/tests/comun/plataforma.rs:38) y 2 mas
- `merge_con` (crates/tc2/src/plataforma/gitlab.rs:571) ~ `merge_con` (crates/tc2/src/plataforma/github.rs:439)
- `integrar_en_lote` (crates/tc2/src/plataforma/gitlab.rs:833) ~ `integrar_en_lote` (crates/tc2/src/plataforma/github.rs:705), `integrar_en_lote` (crates/tc2/src/plataforma/mod.rs:474), `integrar_en_lote` (crates/tc2/tests/comun/plataforma.rs:38) y 2 mas
- `integrar_en_lote` (crates/tc2/src/plataforma/mod.rs:474) ~ `integrar_en_lote` (crates/tc2/src/plataforma/github.rs:705), `integrar_en_lote` (crates/tc2/src/plataforma/gitlab.rs:826), `integrar_en_lote` (crates/tc2/tests/comun/plataforma.rs:38) y 2 mas

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `merge_con` (crates/tc2/src/plataforma/github.rs:439) ~ `merge_con` (crates/tc2/src/plataforma/gitlab.rs:571)
- `integrar_en_lote` (crates/tc2/src/plataforma/github.rs:712) ~ `integrar_en_lote` (crates/tc2/src/plataforma/gitlab.rs:833)
- `integrar_en_lote` (crates/tc2/src/plataforma/github.rs:712) ~ `integrar_en_lote` (crates/tc2/src/plataforma/mod.rs:474)
- `integrar_en_lote` (crates/tc2/src/plataforma/gitlab.rs:833) ~ `integrar_en_lote` (crates/tc2/src/plataforma/mod.rs:474)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `integrar_en_lote` (crates/tc2/src/plataforma/github.rs:712) ~ `integrar_en_lote` (crates/tc2/src/plataforma/gitlab.rs:833): 100 %

