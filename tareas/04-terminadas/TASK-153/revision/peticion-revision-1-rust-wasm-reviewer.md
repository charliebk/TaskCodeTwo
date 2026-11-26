# Peticion de revision — TASK-153 (ronda 1)

- Tarea: TASK-153 — Regla 4D: SHA y primera linea de stderr
- Rama revisada: fix/task-153-regla-4d-sha-y-primera-linea-de-stderr
- Rama base: develop
- Commit revisado (HEAD): 96271bfd59c2aff4d4881be29b40f12b3c02cb79
- Fecha: 2026-11-26
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-153 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-153/tarea.md
- tareas/03-en-revision/TASK-153/planificacion/
- crates/tc2/src/confianza/cierre.rs
- crates/tc2/src/confianza/mod.rs
- crates/tc2/src/estado/transaccion.rs
- crates/tc2/src/git/mod.rs
- crates/tc2/src/git/puerto.rs
- crates/tc2/src/hallazgos/orden.rs
- crates/tc2/src/hallazgos/ronda.rs
- crates/tc2/src/plataforma/conexion.rs
- crates/tc2/src/plataforma/github.rs
- crates/tc2/src/plataforma/gitlab.rs
- crates/tc2/src/plataforma/operaciones.rs
- crates/tc2/src/verificacion/ejecutar.rs
- crates/tc2/src/verificacion/informe.rs

## Commits a revisar (git log develop..HEAD)

````
96271bf chore(TASK-153): autorrevision rust-wasm-reviewer
e8036d0 chore(TASK-153): resultado y autorrevision
59b76ce fix(TASK-153): 4D-06 prs-abiertos normaliza el sha antes de es_sha
274c9ca fix(TASK-153): 4D-06 if colapsado en verificacion::informe (clippy)
7ee87bb fix(TASK-153): 4D-08 una sola primera linea no vacia de stderr
f805dde fix(TASK-153): 4D-07 un solo sha256 en hexadecimal
8a2e4aa fix(TASK-153): 4D-06 una sola validacion de SHA de commit
c836967 chore(TASK-153): tarea en curso
````

## Diff de tu dominio (13 fichero(s) de 13; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/confianza/cierre.rs b/crates/tc2/src/confianza/cierre.rs
index e5161e2..e5e1f3e 100644
--- a/crates/tc2/src/confianza/cierre.rs
+++ b/crates/tc2/src/confianza/cierre.rs
@@ -215,17 +215,6 @@ fn mtime_ns(m: &std::fs::Metadata) -> u64 {
         .map_or(0, |d| u64::try_from(d.as_nanos()).unwrap_or(u64::MAX))
 }
 
-/// sha256 en hexadecimal.
-pub fn sha_hex(datos: &[u8]) -> String {
-    use std::fmt::Write;
-    let d = ring::digest::digest(&ring::digest::SHA256, datos);
-    let mut s = String::with_capacity(64);
-    for b in d.as_ref() {
-        let _ = write!(s, "{b:02x}");
-    }
-    s
-}
-
 /// Resultado de calcular un cierre.
 pub struct Cierre {
     /// Ficheros, por ruta.
@@ -350,7 +339,7 @@ pub fn calcular(
                     ruta: rel.clone(),
                     tamano,
                     mtime,
-                    sha: sha_hex(&datos),
+                    sha: distribucion::sha256::hex(&datos),
                     candidatos,
                 }
             }
@@ -382,13 +371,23 @@ pub fn huella(orden: &str, incluye: &[String], ficheros: &[Fichero]) -> String {
         s.push_str(&f.sha);
         s.push('\n');
     }
-    sha_hex(s.as_bytes())
+    distribucion::sha256::hex(s.as_bytes())
 }
 
 #[cfg(test)]
 mod tests {
     use super::*;
 
+    /// 4D-07: la huella es el sha256 de su texto con el hex de
+    /// `distribucion`; el valor esperado sale de `sha256sum`.
+    #[test]
+    fn huella_es_el_sha256_esperado() {
+        assert_eq!(
+            huella("tc2 verificar", &[], &[]),
+            "0f1d4e6fa91a48f7faa072dd0dd09786db7383bfabe10124db450168dad88ccf"
+        );
+    }
+
     #[test]
     fn candidatos_resuelven_dp0_barras_y_puntos() {
         let c = candidatos(
diff --git a/crates/tc2/src/confianza/mod.rs b/crates/tc2/src/confianza/mod.rs
index 0dba999..6f756e1 100644
--- a/crates/tc2/src/confianza/mod.rs
+++ b/crates/tc2/src/confianza/mod.rs
@@ -107,7 +107,7 @@ pub fn abrir(git: &Git, dir: &Path, op: &str) -> Result<Repo, Informe> {
     let ls = git::exigir(git, &raiz, op, Subcomando::LsFiles, &["-z"])?;
     Ok(Repo {
         raiz,
-        id: cierre::sha_hex(comun.to_string_lossy().as_bytes()),
+        id: distribucion::sha256::hex(comun.to_string_lossy().as_bytes()),
         indice: cierre::Indice::de_ls_files(&ls),
     })
 }
diff --git a/crates/tc2/src/estado/transaccion.rs b/crates/tc2/src/estado/transaccion.rs
index 7074cda..a192c49 100644
--- a/crates/tc2/src/estado/transaccion.rs
+++ b/crates/tc2/src/estado/transaccion.rs
@@ -508,7 +508,7 @@ fn duplicada(rutas: &[String], cambios: &[Cambio], op: &dyn Operacion) -> Option
 
 fn denegada(op: &dyn Operacion, motivo: &str, detalle: &str) -> Informe {
     let texto = Mensaje::nuevo(&txt::ESCRITURA_DENEGADA);
-    let texto = match detalle.lines().map(str::trim).find(|l| !l.is_empty()) {
+    let texto = match crate::git::primera_linea_no_vacia(detalle) {
         Some(primera) => texto.con("detalle", primera),
         None => texto.con_mensaje("detalle", &txt::SIN_MENSAJE),
     };
@@ -671,11 +671,33 @@ fn adelantar(git: &Git, principal: &Path, sha: &str) -> Result<Tareas, Informe>
 
 #[cfg(test)]
 mod tests {
-    use super::{Fallo, como_orden, espera};
+    use super::{Fallo, como_orden, denegada, espera};
     use crate::contrato::{Informe, Resultado};
-    use crate::i18n::Mensaje;
+    use crate::i18n::{Idioma, Mensaje};
     use std::time::Duration;
 
+    /// 4D-08: `denegada` toma la primera linea no vacia del stderr con la
+    /// regla de `git::primera_linea_no_vacia` y, sin ninguna, el texto
+    /// traducido de `SIN_MENSAJE`.
+    #[test]
+    fn denegada_toma_la_primera_linea_no_vacia_o_sin_mensaje_traducido() {
+        assert_eq!(
+            crate::git::primera_linea_no_vacia("\n  \n  fatal: no\nmas\n"),
+            Some("fatal: no")
+        );
+        assert_eq!(crate::git::primera_linea_no_vacia(" \n\n"), None);
+        let op = crate::roadmap::Regenerar::nueva();
+        let detalle = |stderr: &str, idioma| {
+            denegada(&op, "denegada", stderr)
+                .diagnostico
+                .map(|d| d.texto(idioma))
+                .unwrap_or_default()
+        };
+        assert!(detalle("\n \nfatal: no\n", Idioma::Es).starts_with("fatal: no; "));
+        assert!(detalle("", Idioma::Es).starts_with("sin mensaje; "));
+        assert!(detalle(" \n", Idioma::En).starts_with("no message; "));
+    }
+
     /// A8-08: la linea de la transaccion como de la orden, con `clave=` el
     /// primero, sin `operacion` ni el `id` de la transaccion, y
     /// `pendiente=no` solo en un `sinred` que no lo dice.
diff --git a/crates/tc2/src/git/mod.rs b/crates/tc2/src/git/mod.rs
index 187523c..afa0dfa 100644
--- a/crates/tc2/src/git/mod.rs
+++ b/crates/tc2/src/git/mod.rs
@@ -37,6 +37,7 @@ pub use worktree::{quitar_worktree, worktree_publicado};
 
 use std::path::{Component, Path, PathBuf};
 
+pub(crate) use puerto::primera_linea_no_vacia;
 use puerto::{Salida, primera_linea};
 
 use crate::contrato::{Informe, Resultado};
@@ -169,6 +170,12 @@ pub(crate) fn es_protegida(rama: &str) -> bool {
     rama == "develop" || rama == "main"
 }
 
+/// Un SHA de commit completo (SHA-1 o SHA-256), en minusculas, como lo dan
+/// git y las APIs de GitHub y GitLab.
+pub(crate) fn es_sha(t: &str) -> bool {
+    matches!(t.len(), 40 | 64) && t.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
+}
+
 /// Base de una rama de tarea segun su prefijo (ADR F1-3): `hotfix/` sale de
 /// `main`; el resto, de `develop`.
 pub fn base_de_rama(rama: &str) -> &'static str {
@@ -269,6 +276,29 @@ mod tests {
     use super::*;
     use crate::tarea::id_valido;
 
+    /// 4D-06: la unica regla de SHA de commit admite SHA-1 y SHA-256 en
+    /// minusculas y nada mas.
+    #[test]
+    fn es_sha_admite_40_y_64_en_minusculas() {
+        for t in [
+            "0123456789abcdef".repeat(4)[..40].to_owned(),
+            "a".repeat(64),
+        ] {
+            assert!(es_sha(&t), "{t}");
+        }
+        let mayusculas = "A".repeat(40);
+        let con_g = format!("{}g", "a".repeat(39));
+        for t in [
+            "a".repeat(39),
+            "a".repeat(41),
+            mayusculas,
+            con_g,
+            String::new(),
+        ] {
+            assert!(!es_sha(&t), "{t}");
+        }
+    }
+
     #[test]
     fn status_z_con_renombrado_y_espacios() {
         let s = " M a b.txt\0R  nuevo.txt\0viejo.txt\0C  copia.txt\0orig.txt\0?? d/\0";
diff --git a/crates/tc2/src/git/puerto.rs b/crates/tc2/src/git/puerto.rs
index 2886973..9121477 100644
--- a/crates/tc2/src/git/puerto.rs
+++ b/crates/tc2/src/git/puerto.rs
@@ -155,14 +155,17 @@ impl SalidaGit {
 
 /// Primera linea no vacia de `stderr`, recortada, o `sin mensaje`.
 pub(crate) fn primera_linea(stderr: &str) -> String {
-    stderr
-        .lines()
-        .map(str::trim)
-        .find(|l| !l.is_empty())
+    primera_linea_no_vacia(stderr)
         .unwrap_or("sin mensaje")
         .to_owned()
 }
 
+/// Primera linea no vacia de `stderr`, recortada; `None` si no hay: el caso
+/// vacio lo decide quien llama.
+pub(crate) fn primera_linea_no_vacia(stderr: &str) -> Option<&str> {
+    stderr.lines().map(str::trim).find(|l| !l.is_empty())
+}
+
 /// Lo comun de [`SalidaGit`] y [`SalidaCruda`] para traducir un fallo.
 pub(crate) trait Salida {
     /// Codigo de salida.
@@ -493,7 +496,7 @@ impl Git {
     /// ref la fija esta funcion, no quien llama, y con el valor viejo no se
     /// borra un commit que no se ha visto.
     pub fn borrar_rama_de_estado(&self, dir: &Path, viejo: &str) -> Result<SalidaGit, ErrorGit> {
-        if viejo.len() < 40 || !viejo.bytes().all(|b| b.is_ascii_hexdigit()) {
+        if !super::es_sha(viejo) {
             return Err(ErrorGit::Prohibido(
                 Mensaje::nuevo(&txt::ARGUMENTO_PROHIBIDO)
                     .con("argumento", format!("update-ref -d {viejo}")),
diff --git a/crates/tc2/src/hallazgos/orden.rs b/crates/tc2/src/hallazgos/orden.rs
index 7c114eb..3a70158 100644
--- a/crates/tc2/src/hallazgos/orden.rs
+++ b/crates/tc2/src/hallazgos/orden.rs
@@ -63,6 +63,7 @@ use std::path::{Path, PathBuf};
 
 use crate::Salida;
 use crate::contrato::{Informe, Resultado, valor_de};
+use crate::git::es_sha;
 use crate::i18n::catalogo::hallazgos as txt;
 use crate::i18n::{Idioma, Mensaje};
 use crate::verificacion::informe;
@@ -605,11 +606,6 @@ fn ronda(a: &[String]) -> Result<Informe, Informe> {
         .con_lista("avisos", avisos))
 }
 
-/// Un SHA de commit (SHA-1 o SHA-256), en minusculas.
-fn es_sha(t: &str) -> bool {
-    matches!(t.len(), 40 | 64) && t.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
-}
-
 /// Una ref de la base (`origin/develop`): sin opciones ni rangos.
 fn es_ref(t: &str) -> bool {
     !t.is_empty()
diff --git a/crates/tc2/src/hallazgos/ronda.rs b/crates/tc2/src/hallazgos/ronda.rs
index 98c2f85..fee0639 100644
--- a/crates/tc2/src/hallazgos/ronda.rs
+++ b/crates/tc2/src/hallazgos/ronda.rs
@@ -206,14 +206,12 @@ pub fn anterior(check: &CheckRun, aceptados: Vec<AceptadoDe>) -> Option<Anterior
     let conclusion = check.conclusion.as_deref().unwrap_or_default();
     let dictamen = dictamen_publicado(titulo, conclusion, &aceptados)
         .filter(|d| matches!(d, Dictamen::Rojo | Dictamen::Verde))?;
-    let sha_valido =
-        check.head_sha.len() == 40 && check.head_sha.chars().all(|c| c.is_ascii_hexdigit());
-    if !sha_valido {
+    if !crate::git::es_sha(&check.head_sha) {
         return None;
     }
     Some(Anterior {
         ronda: ronda_de_titulo(titulo)?,
-        sha: check.head_sha.to_ascii_lowercase(),
+        sha: check.head_sha.clone(),
         dictamen,
         abiertos: aceptados.into_iter().filter(AceptadoDe::abierto).collect(),
     })
@@ -519,6 +517,20 @@ mod tests {
         assert_eq!(anterior(&c, vec![cerrado]), None);
     }
 
+    /// 4D-06: `anterior` acepta el SHA de un repo SHA-256 (64), igual que
+    /// `desde`, y rechaza el que viene en mayusculas.
+    #[test]
+    fn anterior_con_sha_de_64_y_sin_mayusculas() {
+        let rojo = "revision-ia: rojo (ronda=1 criticos=0 importantes=1 menores=0)";
+        let mut c = check(1, 7, rojo, "completed");
+        c.head_sha = "c".repeat(64);
+        let i1 = a("I1", "IMPORTANTE", "a.rs");
+        let p = anterior(&c, vec![i1.clone()]).unwrap_or_else(|| panic!("sha de 64 rechazado"));
+        assert_eq!(p.sha, "c".repeat(64));
+        c.head_sha = "C".repeat(40);
+        assert_eq!(anterior(&c, vec![i1]), None);
+    }
+
     /// MEN-1 (calidad) de la ronda 1: con varios checks en el mismo commit,
     /// cuenta el mas nuevo (por `id`, venga en el orden que venga) que no sea
     /// `incompleta`: un rojo seguido de un incompleta en el mismo commit sigue
diff --git a/crates/tc2/src/plataforma/conexion.rs b/crates/tc2/src/plataforma/conexion.rs
index de00753..c64b2d9 100644
--- a/crates/tc2/src/plataforma/conexion.rs
+++ b/crates/tc2/src/plataforma/conexion.rs
@@ -266,11 +266,6 @@ pub fn rama_valida(r: &str) -> bool {
             .all(|b| b.is_ascii_alphanumeric() || b"-._/".contains(&b))
 }
 
-/// Sha completo (40 hex).
-pub fn sha_valido(s: &str) -> bool {
-    s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit())
-}
-
 /// Informe de uso (2) con su motivo.
 pub fn uso(op: &str, motivo: &str, diag: &'static Texto) -> Informe {
     Informe::nuevo(op, Resultado::Uso)
@@ -299,7 +294,7 @@ mod tests {
     use super::*;
 
     #[test]
-    fn ramas_y_shas() {
+    fn ramas() {
         for r in ["develop", "feature/task-021-f2-6-adaptador-github", "a.b_c"] {
             assert!(rama_valida(r), "{r}");
         }
@@ -308,8 +303,5 @@ mod tests {
         ] {
             assert!(!rama_valida(r), "{r}");
         }
-        assert!(sha_valido(&"a".repeat(40)));
-        assert!(!sha_valido(&"g".repeat(40)));
-        assert!(!sha_valido("abc"));
     }
 }
diff --git a/crates/tc2/src/plataforma/github.rs b/crates/tc2/src/plataforma/github.rs
index 4112845..d158394 100644
--- a/crates/tc2/src/plataforma/github.rs
+++ b/crates/tc2/src/plataforma/github.rs
@@ -11,7 +11,7 @@ use std::collections::BTreeMap;
 
 use serde::Deserialize;
 
-use super::conexion::{Conexion, head_cambiado, rama_valida, rol_no_valido, sha_valido, uso};
+use super::conexion::{Conexion, head_cambiado, rama_valida, rol_no_valido, uso};
 use super::credenciales::{Credenciales, Rol};
 use super::errores::{self, es_aviso_de_plan};
 use super::http::{Base, Metodo, codificar};
@@ -26,6 +26,7 @@ use super::{
     RevisionPublicada, Usuario, aplicar_en_lote,
 };
 use crate::contrato::{Informe, Resultado, corto};
+use crate::git::es_sha;
 use crate::hallazgos::ronda;
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::plataforma as t;
@@ -481,7 +482,7 @@ impl Plataforma for GitHub {
         if let Err(i) = segun_estado(op, pr, p.merged, p.state == "open", &t::PR_CERRADO_REABRE) {
             return i;
         }
-        if !rama_valida(&p.base.nombre) || !sha_valido(&p.head.sha) {
+        if !rama_valida(&p.base.nombre) || !es_sha(&p.head.sha) {
             return self.con.invalida_por(op, &t::RAMA_BASE_O_SHA);
         }
         let r = match self.con.pedir(
@@ -592,7 +593,7 @@ impl Plataforma for GitHub {
         let p: PrApi = self
             .con
             .leer(op, rol, permiso, self.ep(&Endpoint::Pr(pr)))?;
-        if !sha_valido(&p.head.sha) {
+        if !es_sha(&p.head.sha) {
             return Err(self.con.invalida_por(op, &t::RAMA_BASE_O_SHA));
         }
         let (_, ruta) = self.ep(&Endpoint::CheckRuns(&p.head.sha));
@@ -685,7 +686,7 @@ impl Plataforma for GitHub {
             Ok(MergeApi {
                 merged: true,
                 sha: Some(s),
-            }) if sha_valido(&s) => Informe::nuevo(MERGE_PR, Resultado::Ok)
+            }) if es_sha(&s) => Informe::nuevo(MERGE_PR, Resultado::Ok)
                 .con("pr", pr.to_string())
                 .con("commit", corto(&s)),
             // Mergeado aunque la respuesta no traiga un sha legible: se dice
@@ -748,7 +749,7 @@ impl Plataforma for GitHub {
     }
 
     fn firma_commit(&self, sha: &str) -> Paso<Firma> {
-        if !sha_valido(sha) {
+        if !es_sha(sha) {
             return Err(uso(FIRMA_COMMIT, "sha-invalido", &t::SHA_COMPLETO));
         }
         let c: CommitApi = self.con.leer(
diff --git a/crates/tc2/src/plataforma/gitlab.rs b/crates/tc2/src/plataforma/gitlab.rs
index 484c4bc..a3f35ab 100644
--- a/crates/tc2/src/plataforma/gitlab.rs
+++ b/crates/tc2/src/plataforma/gitlab.rs
@@ -12,7 +12,7 @@ use std::collections::BTreeMap;
 
 use serde::Deserialize;
 
-use super::conexion::{Conexion, head_cambiado, rama_valida, rol_no_valido, sha_valido, uso};
+use super::conexion::{Conexion, head_cambiado, rama_valida, rol_no_valido, uso};
 use super::credenciales::{Credenciales, Rol};
 use super::errores;
 use super::http::{Base, Metodo, codificar};
@@ -27,6 +27,7 @@ use super::{
     aplicar_en_lote,
 };
 use crate::contrato::{Informe, Resultado, corto};
+use crate::git::es_sha;
 use crate::i18n::catalogo::plataforma as t;
 use crate::i18n::{Mensaje, Texto};
 
@@ -454,7 +455,7 @@ impl GitLab {
                 self.ep(&Endpoint::Rama(rama)),
             )
             .map_err(fallo)?;
-        if !sha_valido(&r.commit.id) {
+        if !es_sha(&r.commit.id) {
             return Err(FalloLectura::motivo("respuesta-invalida"));
         }
         let (_, ruta) = self.ep(&Endpoint::Estados(&r.commit.id));
@@ -623,7 +624,7 @@ impl Plataforma for GitLab {
         ) {
             return i;
         }
-        if !rama_valida(&m.target_branch) || !sha_valido(&m.sha) {
+        if !rama_valida(&m.target_branch) || !es_sha(&m.sha) {
             return self.con.invalida_por(op, &t::RAMA_DESTINO_O_SHA);
         }
         // Las reglas de aprobacion son de Premium. Observado en el E2E: en
@@ -815,7 +816,7 @@ impl Plataforma for GitLab {
             Ok(MergeApi {
                 state,
                 merge_commit_sha: Some(s),
-            }) if state == "merged" && sha_valido(&s) => Informe::nuevo(MERGE_PR, Resultado::Ok)
+            }) if state == "merged" && es_sha(&s) => Informe::nuevo(MERGE_PR, Resultado::Ok)
                 .con("pr", pr.to_string())
                 .con("commit", corto(&s)),
             // Mergeado aunque la respuesta no traiga un sha legible.
@@ -865,7 +866,7 @@ impl Plataforma for GitLab {
     }
 
     fn firma_commit(&self, sha: &str) -> Paso<Firma> {
-        if !sha_valido(sha) {
+        if !es_sha(sha) {
             return Err(uso(FIRMA_COMMIT, "sha-invalido", &t::SHA_COMPLETO));
         }
         let r = self.con.pedir(
@@ -1104,7 +1105,7 @@ impl GitLab {
             PERMISO_LECTURA,
             self.ep(&Endpoint::Rama("develop")),
         )?;
-        if !sha_valido(&develop.commit.id) {
+        if !es_sha(&develop.commit.id) {
             return Err(self.con.invalida_por(op, &t::RAMA_DESTINO_O_SHA));
         }
         let (_, ruta) = self.ep(&Endpoint::Estados(&develop.commit.id));
diff --git a/crates/tc2/src/plataforma/operaciones.rs b/crates/tc2/src/plataforma/operaciones.rs
index 828cefe..3234203 100644
--- a/crates/tc2/src/plataforma/operaciones.rs
+++ b/crates/tc2/src/plataforma/operaciones.rs
@@ -8,10 +8,11 @@
 
 use std::cell::OnceCell;
 
-use super::conexion::{rama_valida, rol_no_valido, sha_valido, uso};
+use super::conexion::{rama_valida, rol_no_valido, uso};
 use super::credenciales::Rol;
 use super::{Paso, PrAbierto, ReglasLeidas, puertas};
 use crate::contrato::{Informe, Resultado, Valor};
+use crate::git::es_sha;
 use crate::i18n::catalogo::plataforma as t;
 use crate::i18n::{Mensaje, Texto};
 
@@ -99,7 +100,7 @@ pub(crate) fn abrir_pr(
 /// Entrada de `merge-pr`: el sha completo (sin llamar si no vale) y despues
 /// la persona de la lista.
 pub(crate) fn entrada_merge(sha: &str, exigir_persona: impl FnOnce() -> Paso<()>) -> Paso<()> {
-    if !sha_valido(sha) {
+    if !es_sha(sha) {
         return Err(uso(MERGE_PR, "sha-invalido", &t::SHA_ESPERADO_COMPLETO));
     }
     exigir_persona()
@@ -157,13 +158,14 @@ pub(crate) fn prs_abiertos(
         if !p.propio || !rama_valida(&p.rama) {
             continue;
         }
-        if !sha_valido(&p.sha) {
+        let sha = p.sha.to_ascii_lowercase();
+        if !es_sha(&sha) {
             return Err(invalida());
         }
         v.push(PrAbierto {
             numero: p.numero,
             rama: p.rama,
-            sha: p.sha.to_ascii_lowercase(),
+            sha,
             borrador: p.borrador,
         });
     }
diff --git a/crates/tc2/src/verificacion/ejecutar.rs b/crates/tc2/src/verificacion/ejecutar.rs
index cf27b5c..fc12f0f 100644
--- a/crates/tc2/src/verificacion/ejecutar.rs
+++ b/crates/tc2/src/verificacion/ejecutar.rs
@@ -153,7 +153,7 @@ fn crear_captura() -> Option<PathBuf> {
     use ring::rand::SecureRandom;
     let mut azar = [0u8; 16];
     ring::rand::SystemRandom::new().fill(&mut azar).ok()?;
-    let nombre = crate::confianza::cierre::sha_hex(&azar);
+    let nombre = distribucion::sha256::hex(&azar);
     let ruta = std::env::temp_dir().join(format!("tc2-verificar-{}.log", &nombre[..32]));
     std::fs::File::options()
         .write(true)
diff --git a/crates/tc2/src/verificacion/informe.rs b/crates/tc2/src/verificacion/informe.rs
index 52b8c24..0c2de59 100644
--- a/crates/tc2/src/verificacion/informe.rs
+++ b/crates/tc2/src/verificacion/informe.rs
@@ -87,13 +87,12 @@ pub fn leer(texto: &str) -> Result<Informe, String> {
             informe.perfil
         ));
     }
-    if let Some(commit) = &informe.commit {
-        let hex = |c: char| c.is_ascii_digit() || ('a'..='f').contains(&c);
-        if commit.len() != 40 || !commit.chars().all(hex) {
-            return Err(format!(
-                "informe de verificacion: commit no valido «{commit}»"
-            ));
-        }
+    if let Some(commit) = &informe.commit
+        && !crate::git::es_sha(commit)
+    {
+        return Err(format!(
+            "informe de verificacion: commit no valido «{commit}»"
+        ));
     }
     for (campo, fecha) in [("inicio", &informe.inicio), ("fin", &informe.fin)] {
         if !es_fecha_utc(fecha) {
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-153/tarea.md                                                           | 39 ---------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-153/planificacion/brainstorm/peticion-unificador-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-153/planificacion/plan-final.md                       |  0
 tareas/02-en-curso/TASK-153/tarea.md                                                            | 78 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 78 insertions(+), 39 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `es_sha` (crates/tc2/src/git/mod.rs:175) ~ `es_sha` (crates/tc2/src/hallazgos/orden.rs:609), `es_sha` (xtask/src/workflows.rs:415)
- `ramas` (crates/tc2/src/plataforma/conexion.rs:297) ~ `ramas` (crates/tc2/src/init/inventario.rs:574)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `ramas` (crates/tc2/src/plataforma/conexion.rs:297) ~ `el_id_de_app_numerico_no_admite_ceros_a_la_izquierda` (crates/tc2/src/plataforma/credenciales.rs:333): 100 %
- `es_sha` (crates/tc2/src/git/mod.rs:175) ~ `es_sha` (crates/tc2/src/hallazgos/orden.rs:609): 93 %
- `ramas` (crates/tc2/src/plataforma/conexion.rs:297) ~ `solo_redirecciones_https_a_github` (crates/tc2/src/descarga.rs:525): 92 %
- `ramas` (crates/tc2/src/plataforma/conexion.rs:297) ~ `rutas_de_tarea_md` (crates/tc2/src/estado/tareas.rs:175): 92 %

