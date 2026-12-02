# Peticion de revision — TASK-056c (ronda 1)

- Tarea: TASK-056c — hotfix por review y finish y release reproducible (parte c de TASK-056)
- Rama revisada: feature/task-056-f7-3-release-y-hotfix-con-tag-y-notas-de
- Rama base: develop
- Commit revisado (HEAD): 950c12329efaff9ca8f52b9af4c63454611c3e14
- Fecha: 2026-12-02
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-056c (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-056c/tarea.md
- tareas/03-en-revision/TASK-056c/planificacion/
- crates/distribucion/src/lib.rs
- crates/tc2/src/carril.rs
- crates/tc2/src/i18n/catalogo/release.rs
- crates/tc2/src/i18n/catalogo/revision.rs
- crates/tc2/src/i18n/catalogo/terminar.rs
- crates/tc2/src/release/mod.rs
- crates/tc2/src/revision/mod.rs
- crates/tc2/src/tarea/mod.rs
- crates/tc2/src/tarea/modelo.rs
- crates/tc2/src/terminar/hotfix.rs
- crates/tc2/src/terminar/mod.rs
- crates/tc2/tests/comun/plataforma.rs
- crates/tc2/tests/revision.rs
- crates/tc2/tests/terminar.rs

## Commits a revisar (git log develop..HEAD)

````
950c1232 docs(TASK-056c): autorrevision 4D
f58e6469 test(TASK-056c): ciclo release hotfix release, hotfix sin release previa y review de hotfix contra main
89352c42 feat(TASK-056c): hotfix por review y finish con tag de parche y vuelta a develop
808426c6 chore(TASK-056c): tarea en curso
caebf5f4 merge(TASK-056c): develop en feature/task-056-f7-3-release-y-hotfix-con-tag-y-notas-de para seguir con la parte
````

## Diff de tu dominio (14 fichero(s) de 14; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/distribucion/src/lib.rs b/crates/distribucion/src/lib.rs
index d4deb463..5ab04bf7 100644
--- a/crates/distribucion/src/lib.rs
+++ b/crates/distribucion/src/lib.rs
@@ -190,6 +190,17 @@ pub fn comparar(a: &str, b: &str) -> Option<Ordering> {
     }))
 }
 
+/// La version del parche siguiente a `v` (`X.Y.Z` -> `X.Y.Z+1`), la de un
+/// hotfix (F7-3). `None` si `v` no es una version estable (sin sufijo de
+/// prerelease) o si el resultado deja de ser una version ([`version_valida`]).
+pub fn siguiente_parche(v: &str) -> Option<String> {
+    let ([x, y, z], None) = partes_version(v)? else {
+        return None;
+    };
+    let siguiente = format!("{x}.{y}.{}", z.checked_add(1)?);
+    version_valida(&siguiente).then_some(siguiente)
+}
+
 fn partes_version(v: &str) -> Option<([u64; 3], Option<&str>)> {
     if !version_valida(v) {
         return None;
@@ -404,6 +415,18 @@ mod tests {
         assert_eq!(comparar("1.0.0", "x"), None);
     }
 
+    /// TASK-056c T7c: el parche siguiente suma uno al parche por numero (no
+    /// al menor ni por texto); lo que no es una version estable da `None`.
+    #[test]
+    fn siguiente_parche_suma_uno_al_parche() {
+        assert_eq!(siguiente_parche("0.1.0").as_deref(), Some("0.1.1"));
+        assert_eq!(siguiente_parche("0.1.9").as_deref(), Some("0.1.10"));
+        assert_eq!(siguiente_parche("2.10.99").as_deref(), Some("2.10.100"));
+        for v in ["0.1", "x", "0.1.0-rc.1", "", "0.1.999999999"] {
+            assert_eq!(siguiente_parche(v), None, "{v}");
+        }
+    }
+
     /// 4D-06: la unica regla de SHA de commit admite SHA-1 y SHA-256 en
     /// minusculas y nada mas.
     #[test]
diff --git a/crates/tc2/src/carril.rs b/crates/tc2/src/carril.rs
index 56f32f40..5e347240 100644
--- a/crates/tc2/src/carril.rs
+++ b/crates/tc2/src/carril.rs
@@ -345,7 +345,7 @@ pub fn politica(
                     paradas: vec![Fase::MergePr, Fase::Tag],
                     lote: false,
                 },
-                "hotfix" if rama.starts_with("hotfix/") => Politica {
+                "hotfix" if rama.starts_with(crate::tarea::PREFIJO_HOTFIX) => Politica {
                     base: "main",
                     roles_min: 1,
                     plan: false,
diff --git a/crates/tc2/src/i18n/catalogo/release.rs b/crates/tc2/src/i18n/catalogo/release.rs
index 39f9ad5c..38be46bb 100644
--- a/crates/tc2/src/i18n/catalogo/release.rs
+++ b/crates/tc2/src/i18n/catalogo/release.rs
@@ -17,10 +17,6 @@ crate::i18n::textos! {
         es: "develop ya esta en main sin PR abierto: solo una persona pone el tag {tag} sobre ese merge; lanza tc2 release {tag} desde una terminal",
         en: "develop is already in main with no open PR: only a person puts tag {tag} on that merge; run tc2 release {tag} from a terminal",
     }
-    MERGE_NO_ENCONTRADO {
-        es: "no hay en main un merge cuyo segundo padre sea {padre}: release no pone el tag {tag} sobre la punta a ciegas",
-        en: "main has no merge whose second parent is {padre}: release does not put tag {tag} on the tip blindly",
-    }
     ESPERANDO_PR {
         es: "PR {pr} de develop a main abierto con las notas de {tag}: relanza tc2 release {tag} cuando sus puertas esten en verde",
         en: "PR {pr} from develop to main open with the notes of {tag}: run tc2 release {tag} again when its gates are green",
diff --git a/crates/tc2/src/i18n/catalogo/revision.rs b/crates/tc2/src/i18n/catalogo/revision.rs
index 38af9bda..73a38bdf 100644
--- a/crates/tc2/src/i18n/catalogo/revision.rs
+++ b/crates/tc2/src/i18n/catalogo/revision.rs
@@ -14,8 +14,8 @@ crate::i18n::textos! {
         en: "task {id} has no branch: start it with tc2 start {id}",
     }
     CARRIL_NO_SOPORTADO {
-        es: "la rama {rama} de la tarea {id} no va contra develop: review solo abre PR contra develop por ahora (los hotfix llegan con F7)",
-        en: "branch {rama} of task {id} does not target develop: review only opens PRs against develop for now (hotfixes come with F7)",
+        es: "la rama {rama} de la tarea {id} va contra main sin ser hotfix/*: review abre PR contra develop, contra el lote de la tarea o, solo desde hotfix/*, contra main",
+        en: "branch {rama} of task {id} targets main without being hotfix/*: review opens PRs against develop, against the task batch or, only from hotfix/*, against main",
     }
     SIN_WORKTREE {
         es: "la tarea {id} no tiene su worktree en {ruta} con la rama {rama}: lanza tc2 start {id} para recrearlo y repite",
diff --git a/crates/tc2/src/i18n/catalogo/terminar.rs b/crates/tc2/src/i18n/catalogo/terminar.rs
index 8c7bb94e..2335ff2e 100644
--- a/crates/tc2/src/i18n/catalogo/terminar.rs
+++ b/crates/tc2/src/i18n/catalogo/terminar.rs
@@ -6,8 +6,20 @@ crate::i18n::textos! {
         en: "usage: finish [--json] TASK-NNN",
     }
     CARRIL_NO_SOPORTADO {
-        es: "la rama {rama} de la tarea {id} no va contra develop: finish solo integra en develop por ahora (los lotes los integra lote y los hotfix llegan con F7)",
-        en: "branch {rama} of task {id} does not target develop: finish only merges into develop for now (batches are merged by lote and hotfixes come with F7)",
+        es: "la rama {rama} de la tarea {id} no va contra develop ni es un hotfix/* contra main: finish integra en develop y los hotfix/* en main (los lotes los integra lote)",
+        en: "branch {rama} of task {id} neither targets develop nor is a hotfix/* against main: finish merges into develop and hotfix/* into main (batches are merged by lote)",
+    }
+    SIN_RELEASE_PREVIA {
+        es: "main no tiene ningun tag vX.Y.Z: el hotfix {rama} de la tarea {id} no tiene version que parchear; publica antes una release con tc2 release",
+        en: "main has no vX.Y.Z tag: hotfix {rama} of task {id} has no version to patch; publish a release first with tc2 release",
+    }
+    ESPERANDO_VUELTA {
+        es: "hotfix {rama} de la tarea {id} en main con el tag {tag}; PR {pr} de vuelta a develop abierto: relanza tc2 finish {id} cuando sus puertas esten en verde",
+        en: "hotfix {rama} of task {id} in main with tag {tag}; PR {pr} back to develop open: run tc2 finish {id} again when its gates are green",
+    }
+    MERGE_NO_ENCONTRADO {
+        es: "no hay en main un merge cuyo segundo padre sea {padre}: {orden} no pone el tag sobre la punta a ciegas",
+        en: "main has no merge whose second parent is {padre}: {orden} does not put the tag on the tip blindly",
     }
     SIN_PR {
         es: "la rama {rama} de la tarea {id} no tiene PR abierto ni esta integrada en develop: abrelo con tc2 review {id}",
diff --git a/crates/tc2/src/release/mod.rs b/crates/tc2/src/release/mod.rs
index 12d5b84f..98f2225e 100644
--- a/crates/tc2/src/release/mod.rs
+++ b/crates/tc2/src/release/mod.rs
@@ -18,36 +18,30 @@
 //!    solo una persona (`rechazada motivo=requiere-persona`), sin
 //!    plataforma, sobre el merge cuyo segundo padre es `origin/develop`.
 //!    Si no, el merge del PR `develop` -> `main` de
-//!    [`terminar::integrar_pr`]; sin PR, lo abre con las notas (idempotente)
-//!    y sale `esperando pr=<n>`.
+//!    [`terminar::integrar_pr`]; sin PR, lo abre con las notas (idempotente,
+//!    [`terminar::abrir_esperando`]) y sale `esperando pr=<n>`.
 //! 5. Con el merge hecho, el tag sobre el merge de `origin/main` cuyo
-//!    segundo padre es lo mergeado ([`git::merge_con_segundo_padre`]; sin
-//!    el, `rechazada motivo=merge-no-encontrado`, nunca la punta a ciegas),
-//!    con las notas como mensaje.
+//!    segundo padre es lo mergeado ([`terminar::merge_en_main`]; sin el,
+//!    `rechazada motivo=merge-no-encontrado`, nunca la punta a ciegas), con
+//!    las notas como mensaje ([`terminar::tag_sobre_merge`]).
 //!
 //! Linea: `release ok tag=vX.Y.Z commit=<c> [pr=<n>] notas=<k>`.
 
 use std::cmp::Ordering;
-use std::path::Path;
 
 use crate::contrato::{Informe, Resultado};
 use crate::estado::{Fallo, como_orden};
-use crate::git::{self, Git, Paso};
+use crate::git;
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::release as txt;
 use crate::identidad::Quien;
 use crate::plataforma::Plataforma;
-use crate::{revision, terminar};
+use crate::revision;
+use crate::terminar::{self, DEVELOP, MAIN};
 
 /// Nombre de la orden.
 pub const NOMBRE: &str = "release";
 
-/// Rama de la que sale la release.
-const DEVELOP: &str = "develop";
-
-/// Rama en la que se publica.
-const MAIN: &str = "main";
-
 /// `release vX.Y.Z` (sin `--json`, que quita `lib.rs`).
 pub fn orden(args: &[String], e: &revision::Entorno<'_>) -> Informe {
     let uso = |motivo: &str| {
@@ -124,7 +118,11 @@ fn paso(e: &revision::Entorno<'_>, tag: &str) -> Result<Informe, Informe> {
     } else {
         let titulo = format!("Release {tag}");
         let cuerpo = notas.join("\n");
-        let sin_pr = |pl: &dyn Plataforma| Err(abrir(pl, tag, &titulo, &cuerpo));
+        let sin_pr = |pl: &dyn Plataforma| {
+            let pr = (DEVELOP, MAIN, titulo.as_str(), cuerpo.as_str());
+            let diag = Mensaje::nuevo(&txt::ESPERANDO_PR).con("tag", tag);
+            Err(terminar::abrir_esperando(pl, NOMBRE, pr, ("pr", diag)))
+        };
         let ramas = (DEVELOP, MAIN);
         // `sin_pr` nunca da `Ok`: sin PR mergeado no hay release que seguir.
         let Some(pr) = terminar::integrar_pr(e, p, NOMBRE, ramas, sin_pr)? else {
@@ -138,7 +136,10 @@ fn paso(e: &revision::Entorno<'_>, tag: &str) -> Result<Informe, Informe> {
         Some(n) => i.con("pr", n.to_string()),
         None => i,
     };
-    let (t, k) = poner_tag(g, p, (tag, &padre), ultimo.as_deref(), e.esperas).map_err(con_pr)?;
+    let merge = terminar::merge_en_main(g, p, NOMBRE, &padre).map_err(con_pr)?;
+    let notas = (ultimo.as_deref(), padre.as_str());
+    let (t, k) =
+        terminar::tag_sobre_merge(g, p, NOMBRE, (tag, &merge), notas, e.esperas).map_err(con_pr)?;
     if !t.resultado.es_exito() {
         return Err(con_pr(t));
     }
@@ -146,47 +147,3 @@ fn paso(e: &revision::Entorno<'_>, tag: &str) -> Result<Informe, Informe> {
     let i = con_pr(Informe::nuevo(NOMBRE, t.resultado).con("commit", commit));
     Ok(i.con("notas", k.to_string()))
 }
-
-/// Sin PR de `develop` a `main`: lo abre (o da el que ya este abierto) con
-/// `titulo` y las notas, y la release queda `esperando pr=<n>`; si no se
-/// pudo abrir, el informe de `abrir-pr`.
-fn abrir(pl: &dyn Plataforma, tag: &str, titulo: &str, cuerpo: &str) -> Informe {
-    let a = pl.abrir_pr(DEVELOP, MAIN, titulo, cuerpo);
-    match (a.resultado, a.valor("pr")) {
-        (Resultado::Ok | Resultado::SinCambios, Some(n)) => {
-            Informe::nuevo(NOMBRE, Resultado::Esperando)
-                .con("pr", n)
-                .diagnostico(
-                    Mensaje::nuevo(&txt::ESPERANDO_PR)
-                        .con("pr", n)
-                        .con("tag", tag),
-                )
-        }
-        _ => a,
-    }
-}
-
-/// El tag anotado `tag` sobre el merge de `origin/main` cuyo segundo padre
-/// es `padre`, con las notas de `ultimo..padre` como mensaje; sin ese merge,
-/// `rechazada motivo=merge-no-encontrado`. Con el informe, cuantas notas.
-fn poner_tag(
-    g: &Git,
-    p: &Path,
-    (tag, padre): (&str, &str),
-    ultimo: Option<&str>,
-    esperas: &[std::time::Duration],
-) -> Paso<(Informe, usize)> {
-    let main = git::en_origin(MAIN);
-    let Some(merge) = git::merge_con_segundo_padre(g, p, NOMBRE, &main, padre)? else {
-        return Err(Fallo::rechazada(
-            "merge-no-encontrado",
-            Mensaje::nuevo(&txt::MERGE_NO_ENCONTRADO)
-                .con("tag", tag)
-                .con("padre", padre),
-        )
-        .informe(NOMBRE));
-    };
-    let notas = git::notas_release(g, p, NOMBRE, ultimo, padre)?;
-    let t = git::tag_anotado(g, p, tag, &notas.join("\n"), &merge, esperas);
-    Ok((t, notas.len()))
-}
diff --git a/crates/tc2/src/revision/mod.rs b/crates/tc2/src/revision/mod.rs
index 2e6f6f86..347e99e7 100644
--- a/crates/tc2/src/revision/mod.rs
+++ b/crates/tc2/src/revision/mod.rs
@@ -1,5 +1,6 @@
 //! `tc2 review [--json] TASK-NNN` (F6-2): empuja la rama de la tarea y abre
-//! su PR contra su base (`develop`, o su lote con `base:`, F4-7) con la
+//! su PR contra su base (`develop`, su lote con `base:`, F4-7, o `main` para
+//! `hotfix/*`, F7-3) con la
 //! identidad del agente (ADR F1-6, decision 1;
 //! adenda F6-2), pasa la tarea a `en-revision` y dice como esta el check
 //! `revision-ia`.
@@ -195,9 +196,9 @@ pub fn revision_ia(p: &dyn Plataforma, pr: u64, revisor_id: Option<u64>) -> &'st
 }
 
 /// La rama de la tarea `t` y su base, si la orden `nombre` la admite: sin
-/// rama, `sin-rama`; base `main` (y `lote/*` si no `con_lote`),
-/// `carril-no-soportado` con `rama=` y el texto `carril` de la orden. Lo
-/// usan `review` y `finish`.
+/// rama, `sin-rama`; base `main` desde una rama que no es `hotfix/*` (y
+/// `lote/*` si no `con_lote`), `carril-no-soportado` con `rama=` y el texto
+/// `carril` de la orden. Lo usan `review` y `finish`.
 pub(crate) fn rama_y_base(
     t: &Tarea,
     nombre: &str,
@@ -211,7 +212,8 @@ pub(crate) fn rama_y_base(
         );
     };
     let base = t.base_en(&rama).to_owned();
-    if base == "main" || (!con_lote && base.starts_with(crate::tarea::PREFIJO_LOTE)) {
+    let main_sin_hotfix = base == "main" && !rama.starts_with(crate::tarea::PREFIJO_HOTFIX);
+    if main_sin_hotfix || (!con_lote && base.starts_with(crate::tarea::PREFIJO_LOTE)) {
         return Err(Fallo::de_tarea(
             "carril-no-soportado",
             Mensaje::nuevo(carril).con("rama", rama.as_str()),
@@ -236,7 +238,8 @@ fn paso(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
         return Err(estado::con_dueno(i, sondeo.dueno.login()));
     }
     let (t, cuerpo) = estado::tarea_de(&vista, id).map_err(|f| f.informe(NOMBRE))?;
-    // 3. La rama, contra `develop` (D3) o su lote (F4-7) y con su worktree.
+    // 3. La rama, contra `develop` (D3), su lote (F4-7) o `main` si es un
+    // hotfix (F7-3), y con su worktree.
     let (rama, base) = rama_y_base(&t, NOMBRE, &txt::CARRIL_NO_SOPORTADO, true)?;
     let wt = principal.join(git::CARPETA_WORKTREES).join(id);
     let registrado = wt.exists()
@@ -568,9 +571,11 @@ mod tests {
         );
     }
 
-    /// TASK-054b T8: la guarda de rama y base de `review` y `finish`: sin
-    /// rama, `sin-rama`; `main`, `carril-no-soportado` con `rama=`; un lote
-    /// solo si la orden lo admite; `develop`, la rama y su base.
+    /// TASK-054b T8 y TASK-056c T8: la guarda de rama y base de `review` y
+    /// `finish`: sin rama, `sin-rama`; `hotfix/*` contra `main`, la rama y
+    /// `main` (con lote o sin el); otra rama contra `main`,
+    /// `carril-no-soportado` con `rama=`; un lote solo si la orden lo admite;
+    /// `develop`, la rama y su base.
     #[test]
     fn rama_y_base_de_la_tarea() {
         let txt = &txt::CARRIL_NO_SOPORTADO;
@@ -583,16 +588,23 @@ mod tests {
             Some("sin-rama")
         );
         t.rama = Some("hotfix/task-001-uno".to_owned());
-        let main = rama_y_base(&t, NOMBRE, txt, true).err();
-        assert_eq!(
-            main.as_ref().and_then(|i| i.valor("motivo")),
-            Some("carril-no-soportado")
-        );
-        assert_eq!(
-            main.as_ref().and_then(|i| i.valor("rama")),
-            Some("hotfix/task-001-uno")
-        );
+        let hotfix = Ok(("hotfix/task-001-uno".to_owned(), "main".to_owned()));
+        assert_eq!(rama_y_base(&t, NOMBRE, txt, true), hotfix);
+        assert_eq!(rama_y_base(&t, NOMBRE, txt, false), hotfix);
+        // Otra rama contra `main` (solo en memoria: `base:` no admite `main`).
         t.rama = Some("feature/task-001-uno".to_owned());
+        t.base = Some("main".to_owned());
+        for con_lote in [true, false] {
+            let main = rama_y_base(&t, NOMBRE, txt, con_lote).err();
+            assert_eq!(
+                main.as_ref().and_then(|i| i.valor("motivo")),
+                Some("carril-no-soportado")
+            );
+            assert_eq!(
+                main.as_ref().and_then(|i| i.valor("rama")),
+                Some("feature/task-001-uno")
+            );
+        }
         t.base = Some("lote/uno".to_owned());
         assert_eq!(
             rama_y_base(&t, NOMBRE, txt, true),
diff --git a/crates/tc2/src/tarea/mod.rs b/crates/tc2/src/tarea/mod.rs
index 7a39c55c..0544d8b3 100644
--- a/crates/tc2/src/tarea/mod.rs
+++ b/crates/tc2/src/tarea/mod.rs
@@ -22,9 +22,9 @@ pub use coste::{Aplicado, Coste, FASE_PAUSA, FilaCoste, Uso};
 pub use cuerpo::{Cuerpo, FilaTransicion, PAUSA, REANUDAR, Retomada, Seccion, Transicion};
 pub use modelo::{
     ABIERTOS, Asignado, CERRADOS, COMPLEJIDADES, DESCARTADA, EN_CURSO, EN_DISENO, EN_REVISION,
-    ESTADOS, Heredado, LOGIN_MAX, PLANIFICADA, PREFIJO_LOTE, REGLAS, Rol, Roles, TERMINADA, TIPOS,
-    Tarea, TareaV1, base_de, id_de_carpeta, id_valido, login_valido, rama_de_lote_valida,
-    titulo_valido,
+    ESTADOS, Heredado, LOGIN_MAX, PLANIFICADA, PREFIJO_HOTFIX, PREFIJO_LOTE, REGLAS, Rol, Roles,
+    TERMINADA, TIPOS, Tarea, TareaV1, base_de, id_de_carpeta, id_valido, login_valido,
+    rama_de_lote_valida, titulo_valido,
 };
 
 /// Un `tarea.md` leido.
diff --git a/crates/tc2/src/tarea/modelo.rs b/crates/tc2/src/tarea/modelo.rs
index 198905e4..f0ef7bdc 100644
--- a/crates/tc2/src/tarea/modelo.rs
+++ b/crates/tc2/src/tarea/modelo.rs
@@ -75,6 +75,10 @@ pub(crate) const OPCIONALES: [&str; 2] = ["lote", "base"];
 /// Prefijo de la rama de un lote (ADR F1-3, prefijo reservado; F1-16).
 pub const PREFIJO_LOTE: &str = "lote/";
 
+/// Prefijo de la rama de un hotfix (ADR F1-3): sale del ultimo tag de
+/// `main` y vuelve a `main` (F7-3).
+pub const PREFIJO_HOTFIX: &str = "hotfix/";
+
 /// `lote/<nombre>` con un nombre de letras minusculas ASCII, cifras, `-`,
 /// `_` o `.`, que empieza por letra o cifra y no pasa de 64 caracteres: la
 /// rama de un lote (F4-7). Es lo unico que admite la clave `base:`. Lo que
@@ -99,7 +103,7 @@ pub fn rama_de_lote_valida(rama: &str) -> bool {
 pub fn base_de<'a>(base: Option<&'a str>, rama: &str) -> &'a str {
     match base {
         Some(b) => b,
-        None if rama.starts_with("hotfix/") => "main",
+        None if rama.starts_with(PREFIJO_HOTFIX) => "main",
         None => "develop",
     }
 }
diff --git a/crates/tc2/src/terminar/hotfix.rs b/crates/tc2/src/terminar/hotfix.rs
new file mode 100644
index 00000000..a1bfbfd2
--- /dev/null
+++ b/crates/tc2/src/terminar/hotfix.rs
@@ -0,0 +1,114 @@
+//! El hotfix de `finish` (F7-3, TASK-056c): una tarea `hotfix/*` contra
+//! `main` se integra en tres etapas antes de pasar a `terminada`, y cada
+//! etapa la decide el estado de Git (repetir converge):
+//!
+//! a. La rama aun no esta en `origin/main`: sin ningun tag de release en
+//!    `origin/main`, `rechazada motivo=sin-release-previa` sin conectar; si
+//!    lo hay, el merge de su PR en `main` ([`super::integrar`]).
+//! b. El tag de parche ([`distribucion::siguiente_parche`] del ultimo tag de
+//!    antes del merge, el del primer padre del merge) sobre el merge de
+//!    `main` cuyo segundo padre es la rama, con su nota como mensaje.
+//! c. La rama aun no esta en `origin/develop`: el merge de su PR de vuelta a
+//!    `develop` ([`super::integrar_pr`]); sin PR, lo abre y sale `esperando
+//!    vuelta=<n> tag=<t>`, con la tarea aun `en-revision`.
+
+use std::path::Path;
+
+use super::{DEVELOP, MAIN, NOMBRE};
+use crate::contrato::{Informe, Resultado};
+use crate::estado::Fallo;
+use crate::git;
+use crate::i18n::Mensaje;
+use crate::i18n::catalogo::terminar as txt;
+use crate::plataforma::Plataforma;
+use crate::revision;
+use crate::tarea::Tarea;
+
+/// Las claves de la linea de `finish` que deja el hotfix de la tarea `t`
+/// en la rama `rama`: `pr=` (el merge en `main`, si se hizo ahora), `tag=`
+/// y `vuelta=` (el merge en `develop`, si se hizo ahora). `Err` con el
+/// rechazo, la espera o el fallo, con las claves que ya hubiera.
+pub(super) fn integrar(
+    e: &revision::Entorno<'_>,
+    principal: &Path,
+    t: &Tarea,
+    rama: &str,
+) -> Result<Vec<(&'static str, String)>, Informe> {
+    let g = e.base.git;
+    let id = t.id.as_str();
+    let en_rama = git::en_origin(rama);
+    let sin_release = || {
+        Fallo::de_tarea(
+            "sin-release-previa",
+            Mensaje::nuevo(&txt::SIN_RELEASE_PREVIA).con("rama", rama),
+            id,
+        )
+        .informe(NOMBRE)
+        .con("rama", rama)
+    };
+    let mut claves: Vec<(&'static str, String)> = Vec::new();
+    // a. El merge en `main`, solo con una release que parchear.
+    let padre = if git::es_ancestro(g, principal, NOMBRE, &en_rama, &git::en_origin(MAIN))? {
+        en_rama.clone()
+    } else {
+        if git::ultimo_tag(g, principal, NOMBRE, &git::en_origin(MAIN))?.is_none() {
+            return Err(sin_release());
+        }
+        let pr = super::integrar(e, principal, id, (rama, MAIN))?;
+        git::traer(g, principal, NOMBRE)?;
+        match pr {
+            Some(pr) => {
+                claves.push(("pr", pr.numero.to_string()));
+                pr.sha
+            }
+            None => en_rama.clone(),
+        }
+    };
+    // Los `Err` llevan `rama=` y las claves de lo ya hecho, sin repetir las
+    // que traiga (los de `integrar_pr` ya llevan `rama=`, y `pr=` si es el de
+    // la vuelta).
+    let con = |i: Informe, claves: &[(&str, String)]| {
+        let rama = ("rama", rama.to_owned());
+        std::iter::once(&rama)
+            .chain(claves)
+            .fold(i, |i, (k, v)| match i.valor(k) {
+                Some(_) => i,
+                None => i.con(k, v.as_str()),
+            })
+    };
+    // b. El tag de parche sobre el merge, desde el ultimo tag de antes de el.
+    let merge = super::merge_en_main(g, principal, NOMBRE, &padre).map_err(|i| con(i, &claves))?;
+    let Some(ultimo) = git::ultimo_tag(g, principal, NOMBRE, &format!("{merge}^1"))? else {
+        return Err(con(sin_release(), &claves));
+    };
+    let Some(tag) = distribucion::siguiente_parche(ultimo.trim_start_matches('v')) else {
+        return Err(con(Informe::nuevo(NOMBRE, Resultado::Error), &claves));
+    };
+    let tag = format!("v{tag}");
+    let notas = (Some(ultimo.as_str()), merge.as_str());
+    let (ti, _) = super::tag_sobre_merge(g, principal, NOMBRE, (&tag, &merge), notas, e.esperas)
+        .map_err(|i| con(i, &claves))?;
+    if !ti.resultado.es_exito() {
+        return Err(con(ti, &claves));
+    }
+    claves.push(("tag", tag.clone()));
+    // c. La vuelta a `develop`: sin PR, lo abre y espera.
+    if !git::es_ancestro(g, principal, NOMBRE, &en_rama, &git::en_origin(DEVELOP))? {
+        let (titulo, cuerpo) = (revision::titulo_pr(t), revision::cuerpo_pr(t));
+        let sin_pr = |pl: &dyn Plataforma| {
+            let pr = (rama, DEVELOP, titulo.as_str(), cuerpo.as_str());
+            let diag = Mensaje::nuevo(&txt::ESPERANDO_VUELTA)
+                .con("rama", rama)
+                .con("id", id)
+                .con("tag", tag.as_str());
+            Err(super::abrir_esperando(pl, NOMBRE, pr, ("vuelta", diag)))
+        };
+        let vuelta = super::integrar_pr(e, principal, NOMBRE, (rama, DEVELOP), sin_pr)
+            .map_err(|i| con(i, &claves))?;
+        git::traer(g, principal, NOMBRE)?;
+        if let Some(v) = vuelta {
+            claves.push(("vuelta", v.numero.to_string()));
+        }
+    }
+    Ok(claves)
+}
diff --git a/crates/tc2/src/terminar/mod.rs b/crates/tc2/src/terminar/mod.rs
index e21852fb..83fcbc0d 100644
--- a/crates/tc2/src/terminar/mod.rs
+++ b/crates/tc2/src/terminar/mod.rs
@@ -10,8 +10,10 @@
 //!    `arreglo=tc2 review TASK-NNN`) salen sin conectar. Ya
 //!    `terminada`, salta al paso 5 (repetir converge a `sin-cambios`).
 //! 2. La rama y su base con la guarda de `review`
-//!    ([`revision::rama_y_base`]); `main` y `lote/*`,
-//!    `carril-no-soportado`. El modelo de la puerta de la base con su origen
+//!    ([`revision::rama_y_base`]); `lote/*` y `main` desde una rama que no
+//!    es `hotfix/*`, `carril-no-soportado`. Un `hotfix/*` contra `main` sigue
+//!    el flujo de [`hotfix`] (merge en `main`, tag de parche y vuelta a
+//!    `develop`) antes del paso 4. El modelo de la puerta de la base con su origen
 //!    de la configuracion ([`puertas::modelo_de_base`]); sin el,
 //!    `rechazada motivo=puertas-sin-origen` antes de conectar.
 //! 3. El PR abierto de la rama ([`Plataforma::prs_abiertos`] con la
@@ -25,16 +27,20 @@
 //! 5. El worktree de la tarea como en `descartar` (la rama se conserva) y
 //!    `develop` del principal al dia (`develop=`).
 //!
-//! Linea: `finish ok id=TASK-NNN rama=<r> [pr=<n>] worktree=<...>
-//! develop=<actualizado|al-dia|no-actualizado develop-motivo=<m>>`.
+//! Linea: `finish ok id=TASK-NNN rama=<r> [pr=<n>] [tag=vX.Y.Z [vuelta=<n>]]
+//! worktree=<...> develop=<actualizado|al-dia|no-actualizado
+//! develop-motivo=<m>>`.
+
+mod hotfix;
 
 use std::path::Path;
+use std::time::Duration;
 
 use crate::ciclo::{self, Terminar};
 use crate::config;
 use crate::contrato::{Informe, Resultado};
 use crate::estado::{self, Fallo, Operacion, como_orden};
-use crate::git;
+use crate::git::{self, Git, Paso};
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::terminar as txt;
 use crate::plataforma::{Plataforma, PrAbierto, Rol, puertas};
@@ -43,8 +49,12 @@ use crate::revision;
 /// Nombre de la orden y de la operacion de la rama de estado.
 pub const NOMBRE: &str = ciclo::TERMINAR;
 
-/// Rama del principal que se pone al dia tras el merge.
-const DEVELOP: &str = "develop";
+/// Rama del principal que se pone al dia tras el merge, de la que sale una
+/// release y a la que vuelve un hotfix.
+pub(crate) const DEVELOP: &str = "develop";
+
+/// Rama en la que se publican las releases y los hotfix.
+pub(crate) const MAIN: &str = "main";
 
 /// `finish TASK-NNN` (sin `--json`, que quita `lib.rs`).
 pub fn orden(args: &[String], e: &revision::Entorno<'_>) -> Informe {
@@ -94,11 +104,16 @@ fn paso(e: &revision::Entorno<'_>, id: &str) -> Result<Informe, Informe> {
     if !cambios.is_empty() {
         let (t, _) = estado::tarea_de(&vista, id).map_err(|f| f.informe(NOMBRE))?;
         let (rama, base) = revision::rama_y_base(&t, NOMBRE, &txt::CARRIL_NO_SOPORTADO, false)?;
-        let pr = integrar(e, &principal, id, (&rama, &base))?;
+        let de_la_rama = if base == MAIN {
+            hotfix::integrar(e, &principal, &t, &rama)?
+        } else {
+            let pr = integrar(e, &principal, id, (&rama, &base))?;
+            pr.map(|p| ("pr", p.numero.to_string()))
+                .into_iter()
+                .collect()
+        };
         claves.push(("rama", rama));
-        if let Some(n) = pr {
-            claves.push(("pr", n.to_string()));
-        }
+        claves.extend(de_la_rama);
     }
     let con_claves = |mut i: Informe| {
         for (k, v) in &claves {
@@ -133,7 +148,7 @@ fn integrar(
     principal: &Path,
     id: &str,
     (rama, base): (&str, &str),
-) -> Result<Option<u64>, Informe> {
+) -> Result<Option<PrAbierto>, Informe> {
     let g = e.base.git;
     let sin_pr = |_: &dyn Plataforma| {
         let (r, b) = (git::en_origin(rama), git::en_origin(base));
@@ -145,8 +160,62 @@ fn integrar(
                 .informe(NOMBRE),
         )
     };
-    let pr = integrar_pr(e, principal, NOMBRE, (rama, base), sin_pr)?;
-    Ok(pr.map(|p| p.numero))
+    integrar_pr(e, principal, NOMBRE, (rama, base), sin_pr)
+}
+
+/// Sin PR de `rama` a `base`: lo abre (o da el que ya este abierto) con
+/// `titulo` y `cuerpo`, y la orden `op` queda `esperando` con el numero en
+/// la clave `clave` y el diagnostico `diag` con su `pr`; si no se pudo
+/// abrir, el informe de `abrir-pr`. Lo comun de `release` (el PR
+/// `develop` -> `main`) y del hotfix de `finish` (la vuelta a `develop`).
+pub(crate) fn abrir_esperando(
+    pl: &dyn Plataforma,
+    op: &str,
+    (rama, base, titulo, cuerpo): (&str, &str, &str, &str),
+    (clave, diag): (&str, Mensaje),
+) -> Informe {
+    let a = pl.abrir_pr(rama, base, titulo, cuerpo);
+    match (a.resultado, a.valor("pr")) {
+        (Resultado::Ok | Resultado::SinCambios, Some(n)) => {
+            Informe::nuevo(op, Resultado::Esperando)
+                .con(clave, n)
+                .diagnostico(diag.con("pr", n))
+        }
+        _ => a,
+    }
+}
+
+/// El merge del primer padre de `origin/main` cuyo segundo padre es `padre`
+/// ([`git::merge_con_segundo_padre`]): el unico sitio del tag de una release
+/// o de un hotfix. Sin el, `rechazada motivo=merge-no-encontrado` de la
+/// orden `op`, nunca la punta a ciegas.
+pub(crate) fn merge_en_main(g: &Git, p: &Path, op: &str, padre: &str) -> Paso<String> {
+    let main = git::en_origin(MAIN);
+    git::merge_con_segundo_padre(g, p, op, &main, padre)?.ok_or_else(|| {
+        Fallo::rechazada(
+            "merge-no-encontrado",
+            Mensaje::nuevo(&txt::MERGE_NO_ENCONTRADO)
+                .con("padre", padre)
+                .con("orden", op),
+        )
+        .informe(op)
+    })
+}
+
+/// El tag anotado `tag` sobre `merge` (el de [`merge_en_main`]) con las
+/// notas de `ultimo..hasta` ([`git::notas_release`]) como mensaje; repetirlo
+/// sobre el mismo commit converge. Con el informe, cuantas notas.
+pub(crate) fn tag_sobre_merge(
+    g: &Git,
+    p: &Path,
+    op: &str,
+    (tag, merge): (&str, &str),
+    (ultimo, hasta): (Option<&str>, &str),
+    esperas: &[Duration],
+) -> Paso<(Informe, usize)> {
+    let notas = git::notas_release(g, p, op, ultimo, hasta)?;
+    let t = git::tag_anotado(g, p, tag, &notas.join("\n"), merge, esperas);
+    Ok((t, notas.len()))
 }
 
 /// El merge del PR abierto de `rama` contra `base` si sus puertas estan en
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-056c/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-056c/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-056c/tarea.md                                    | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````

## Tests del diff (3 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/comun/plataforma.rs" ":(literal)crates/tc2/tests/revision.rs" ":(literal)crates/tc2/tests/terminar.rs"
````

````
crates/tc2/tests/comun/plataforma.rs |  10 +++--
 crates/tc2/tests/revision.rs         |  31 ++++++++++++++-
 crates/tc2/tests/terminar.rs         | 321 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++---------------
 3 files changed, 328 insertions(+), 34 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `integrar` (crates/tc2/src/terminar/hotfix.rs:31) ~ `integrar` (crates/tc2/src/lote/mod.rs:909), `integrar` (crates/tc2/src/terminar/mod.rs:131)

