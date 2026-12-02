# Peticion de revision — TASK-056b (ronda 1)

- Tarea: TASK-056b — orden tc2 release (parte b de TASK-056)
- Rama revisada: feature/task-056-f7-3-release-y-hotfix-con-tag-y-notas-de
- Rama base: develop
- Commit revisado (HEAD): e9884e9b7be8c2c9485eb008ab992cd8af06c5f3
- Fecha: 2026-12-02
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-056b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-056b/tarea.md
- tareas/03-en-revision/TASK-056b/planificacion/
- crates/distribucion/src/lib.rs
- crates/tc2/src/actualizar_cli.rs
- crates/tc2/src/git/mod.rs
- crates/tc2/src/git/notas.rs
- crates/tc2/src/i18n/catalogo/mod.rs
- crates/tc2/src/i18n/catalogo/release.rs
- crates/tc2/src/i18n/catalogo/terminar.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/metricas/agregado.rs
- crates/tc2/src/plataforma/prueba.rs
- crates/tc2/src/release/mod.rs
- crates/tc2/src/terminar/mod.rs
- crates/tc2/tests/comun/plataforma.rs
- crates/tc2/tests/release.rs
- crates/tc2/tests/terminar.rs

## Commits a revisar (git log develop..HEAD)

````
e9884e9b docs(TASK-056b): autorrevision 4D
411012eb test(TASK-056b): T6 sin merge ni tag con las puertas sin ok
01550cc8 test(TASK-056b): T6, T6b, T6c y T6d de release con el doble comun
c222d7ea feat(TASK-056b): orden tc2 release vX.Y.Z
57640831 refactor(TASK-056b): integrar_pr comun, merge con segundo padre y comparar en distribucion
61827127 chore(TASK-056b): tarea en curso
4ee6d64d merge(TASK-056b): develop en feature/task-056-f7-3-release-y-hotfix-con-tag-y-notas-de para seguir con la parte
````

## Diff de tu dominio (15 fichero(s) de 15; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/distribucion/src/lib.rs b/crates/distribucion/src/lib.rs
index 45bee9dd..d4deb463 100644
--- a/crates/distribucion/src/lib.rs
+++ b/crates/distribucion/src/lib.rs
@@ -11,6 +11,8 @@
 pub mod fecha;
 pub mod sha256;
 
+use std::cmp::Ordering;
+
 /// Protocolo entre el plugin y el CLI (ADR F1-14, punto 5): sube cuando
 /// cambia algo que el plugin usa (subcomandos, `--json`, codigos de salida).
 /// Vive aqui para que `tc2 version --json` y `cargo xtask cli-lock` den el
@@ -172,6 +174,60 @@ pub fn version_valida(v: &str) -> bool {
         && sufijo.is_none_or(sufijo_valido)
 }
 
+/// Compara dos versiones `X.Y.Z[-pre]` con las reglas de semver: el nucleo
+/// por numeros y, a igual nucleo, una prerelease es anterior a la estable;
+/// entre prereleases, identificador a identificador (los numericos por valor
+/// y antes que los alfanumericos). `None` si alguna no es una version
+/// ([`version_valida`]). La unica comparacion de versiones de `tc2`.
+pub fn comparar(a: &str, b: &str) -> Option<Ordering> {
+    let (na, pa) = partes_version(a)?;
+    let (nb, pb) = partes_version(b)?;
+    Some(na.cmp(&nb).then_with(|| match (pa, pb) {
+        (None, None) => Ordering::Equal,
+        (None, Some(_)) => Ordering::Greater,
+        (Some(_), None) => Ordering::Less,
+        (Some(x), Some(y)) => comparar_pre(x, y),
+    }))
+}
+
+fn partes_version(v: &str) -> Option<([u64; 3], Option<&str>)> {
+    if !version_valida(v) {
+        return None;
+    }
+    let (nucleo, pre) = match v.split_once('-') {
+        Some((n, p)) => (n, Some(p)),
+        None => (v, None),
+    };
+    let mut n = [0u64; 3];
+    for (i, p) in nucleo.split('.').enumerate() {
+        *n.get_mut(i)? = p.parse().ok()?;
+    }
+    Some((n, pre))
+}
+
+fn comparar_pre(a: &str, b: &str) -> Ordering {
+    let mut ia = a.split('.');
+    let mut ib = b.split('.');
+    loop {
+        match (ia.next(), ib.next()) {
+            (None, None) => return Ordering::Equal,
+            (None, Some(_)) => return Ordering::Less,
+            (Some(_), None) => return Ordering::Greater,
+            (Some(x), Some(y)) => {
+                let o = match (x.parse::<u64>(), y.parse::<u64>()) {
+                    (Ok(m), Ok(n)) => m.cmp(&n),
+                    (Ok(_), Err(_)) => Ordering::Less,
+                    (Err(_), Ok(_)) => Ordering::Greater,
+                    (Err(_), Err(_)) => x.cmp(y),
+                };
+                if o != Ordering::Equal {
+                    return o;
+                }
+            }
+        }
+    }
+}
+
 /// El sufijo de una version o de un tag de prerelease: no vacio, con
 /// alfanumericos, `.` y `-`. La unica regla para [`version_valida`] y
 /// [`clase_de_tag`] (4D-92).
@@ -326,6 +382,28 @@ pub fn cli_lock(tag: &str, version: &str, texto_sumas: &str) -> Result<String, S
 mod tests {
     use super::*;
 
+    /// TASK-027, criterio 3: orden de versiones con prereleases.
+    #[test]
+    fn comparar_versiones_con_prerelease() {
+        use Ordering::{Equal, Greater, Less};
+        for (a, b, o) in [
+            ("1.0.0", "1.0.0", Equal),
+            ("1.0.0", "1.0.1", Less),
+            ("1.10.0", "1.9.0", Greater),
+            ("2.0.0-rc.1", "2.0.0", Less),
+            ("2.0.0", "2.0.0-rc.1", Greater),
+            ("2.0.0-rc.2", "2.0.0-rc.10", Less),
+            ("2.0.0-alpha", "2.0.0-alpha.1", Less),
+            ("2.0.0-1", "2.0.0-alpha", Less),
+            ("2.0.0-beta", "2.0.0-alpha", Greater),
+            ("1.9.9", "2.0.0-rc.1", Less),
+        ] {
+            assert_eq!(comparar(a, b), Some(o), "{a} {b}");
+        }
+        assert_eq!(comparar("1.0", "1.0.0"), None);
+        assert_eq!(comparar("1.0.0", "x"), None);
+    }
+
     /// 4D-06: la unica regla de SHA de commit admite SHA-1 y SHA-256 en
     /// minusculas y nada mas.
     #[test]
diff --git a/crates/tc2/src/actualizar_cli.rs b/crates/tc2/src/actualizar_cli.rs
index 01a4ffbb..1f35b282 100644
--- a/crates/tc2/src/actualizar_cli.rs
+++ b/crates/tc2/src/actualizar_cli.rs
@@ -38,59 +38,6 @@ pub const NOMBRE: &str = "actualizar";
 
 pub use crate::instalacion::{Modo, detectar_modo, limpiar_old, ruta_old};
 
-/// Compara dos versiones `X.Y.Z[-pre]` con las reglas de semver: el nucleo
-/// por numeros y, a igual nucleo, una prerelease es anterior a la estable;
-/// entre prereleases, identificador a identificador (los numericos por valor
-/// y antes que los alfanumericos). `None` si alguna no es una version.
-pub fn comparar(a: &str, b: &str) -> Option<Ordering> {
-    let (na, pa) = partes_version(a)?;
-    let (nb, pb) = partes_version(b)?;
-    Some(na.cmp(&nb).then_with(|| match (pa, pb) {
-        (None, None) => Ordering::Equal,
-        (None, Some(_)) => Ordering::Greater,
-        (Some(_), None) => Ordering::Less,
-        (Some(x), Some(y)) => comparar_pre(x, y),
-    }))
-}
-
-fn partes_version(v: &str) -> Option<([u64; 3], Option<&str>)> {
-    if !distribucion::version_valida(v) {
-        return None;
-    }
-    let (nucleo, pre) = match v.split_once('-') {
-        Some((n, p)) => (n, Some(p)),
-        None => (v, None),
-    };
-    let mut n = [0u64; 3];
-    for (i, p) in nucleo.split('.').enumerate() {
-        *n.get_mut(i)? = p.parse().ok()?;
-    }
-    Some((n, pre))
-}
-
-fn comparar_pre(a: &str, b: &str) -> Ordering {
-    let mut ia = a.split('.');
-    let mut ib = b.split('.');
-    loop {
-        match (ia.next(), ib.next()) {
-            (None, None) => return Ordering::Equal,
-            (None, Some(_)) => return Ordering::Less,
-            (Some(_), None) => return Ordering::Greater,
-            (Some(x), Some(y)) => {
-                let o = match (x.parse::<u64>(), y.parse::<u64>()) {
-                    (Ok(m), Ok(n)) => m.cmp(&n),
-                    (Ok(_), Err(_)) => Ordering::Less,
-                    (Err(_), Ok(_)) => Ordering::Greater,
-                    (Err(_), Err(_)) => x.cmp(y),
-                };
-                if o != Ordering::Equal {
-                    return o;
-                }
-            }
-        }
-    }
-}
-
 /// Opciones de la orden.
 #[derive(Debug, Clone, PartialEq, Eq, Default)]
 pub struct Opciones {
@@ -204,9 +151,9 @@ fn elegir(pares: &[(String, String)], target: Target, tag: Option<&str>) -> Opti
                 || t.strip_prefix(p.version.as_str())
                     .is_some_and(|r| r.starts_with('-'))
         }),
-        None => {
-            candidatos.max_by(|a, b| comparar(&a.version, &b.version).unwrap_or(Ordering::Equal))
-        }
+        None => candidatos.max_by(|a, b| {
+            distribucion::comparar(&a.version, &b.version).unwrap_or(Ordering::Equal)
+        }),
     }
 }
 
@@ -285,7 +232,7 @@ pub fn actualizar(
             );
     };
     let actual = crate::VERSION;
-    let orden = comparar(actual, &publicado.version);
+    let orden = distribucion::comparar(actual, &publicado.version);
     // Sin --version solo se sube; con --version se instala esa, salvo si ya
     // es la que hay.
     let nada_que_hacer = match op.version {
@@ -877,28 +824,6 @@ mod tests {
         );
     }
 
-    /// TASK-027, criterio 3: orden de versiones con prereleases.
-    #[test]
-    fn comparar_versiones_con_prerelease() {
-        use Ordering::{Equal, Greater, Less};
-        for (a, b, o) in [
-            ("1.0.0", "1.0.0", Equal),
-            ("1.0.0", "1.0.1", Less),
-            ("1.10.0", "1.9.0", Greater),
-            ("2.0.0-rc.1", "2.0.0", Less),
-            ("2.0.0", "2.0.0-rc.1", Greater),
-            ("2.0.0-rc.2", "2.0.0-rc.10", Less),
-            ("2.0.0-alpha", "2.0.0-alpha.1", Less),
-            ("2.0.0-1", "2.0.0-alpha", Less),
-            ("2.0.0-beta", "2.0.0-alpha", Greater),
-            ("1.9.9", "2.0.0-rc.1", Less),
-        ] {
-            assert_eq!(comparar(a, b), Some(o), "{a} {b}");
-        }
-        assert_eq!(comparar("1.0", "1.0.0"), None);
-        assert_eq!(comparar("1.0.0", "x"), None);
-    }
-
     #[test]
     fn opciones_de_la_orden() {
         let v = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
diff --git a/crates/tc2/src/git/mod.rs b/crates/tc2/src/git/mod.rs
index 31cf142b..7bb74dce 100644
--- a/crates/tc2/src/git/mod.rs
+++ b/crates/tc2/src/git/mod.rs
@@ -28,7 +28,7 @@ pub use guardar::{
     DIRECTORIOS_SECRETO, DIRECTORIOS_SECRETO_RAIZ, EXCEPCIONES_SECRETO, PATRONES_SECRETO,
     TAMANO_MAX, guardar, guardar_todo,
 };
-pub use notas::notas_release;
+pub use notas::{merge_con_segundo_padre, notas_release};
 pub use puerto::{ErrorGit, Git, PREFIJO_REFS_PROPIAS, SalidaCruda, SalidaGit, Subcomando};
 pub use rama::{
     comprobar_id, comprobar_id_salvo, crear_rama_y_worktree, fechas_de_ramas, ids_con_rama,
@@ -38,7 +38,7 @@ pub use remoto::{
     ESPERAS_PUSH, FalloRemoto, actualizar_principal, actualizar_rama, clasificar_fallo_remoto,
     fetch, push,
 };
-pub use tag::{tag_anotado, ultimo_tag};
+pub use tag::{es_tag_de_release, tag_anotado, ultimo_tag};
 pub use worktree::{quitar_worktree, worktree_publicado};
 
 use std::path::{Component, Path, PathBuf};
diff --git a/crates/tc2/src/git/notas.rs b/crates/tc2/src/git/notas.rs
index 472f34af..fc91de24 100644
--- a/crates/tc2/src/git/notas.rs
+++ b/crates/tc2/src/git/notas.rs
@@ -3,7 +3,7 @@
 
 use std::path::Path;
 
-use super::{Git, Paso, Subcomando, es_ancestro, exigir};
+use super::{Git, Paso, Subcomando, commit_de, es_ancestro, exigir};
 use crate::contrato::{Informe, Resultado};
 
 /// Las notas de una release: una linea por merge del primer padre en
@@ -23,6 +23,50 @@ pub fn notas_release(
         return Err(Informe::nuevo(op, Resultado::Uso).con("motivo", "argumento-invalido"));
     }
     let rango = desde.map_or_else(|| hasta.to_owned(), |d| format!("{d}..{hasta}"));
+    let mut notas = Vec::new();
+    for m in merges_del_primer_padre(git, dir, op, &rango)? {
+        if let (Some(d), Some(s)) = (desde, m.segundo.as_deref())
+            && es_ancestro(git, dir, op, s, d)?
+        {
+            continue;
+        }
+        notas.push(linea_de_merge(&m.mensaje));
+    }
+    Ok(notas)
+}
+
+/// El merge del primer padre de `en` (p. ej. `origin/main`) cuyo segundo
+/// padre es exactamente el commit de `padre` (p. ej. el `sha` de un PR
+/// mergeado u `origin/develop`), del mas nuevo al mas viejo, o `None` si no
+/// hay ninguno (o `padre` no existe). Nunca la punta a ciegas: es el commit
+/// que pone el tag de una release (F7-3).
+pub fn merge_con_segundo_padre(
+    git: &Git,
+    dir: &Path,
+    op: &str,
+    en: &str,
+    padre: &str,
+) -> Paso<Option<String>> {
+    let Some(padre) = commit_de(git, dir, op, padre)? else {
+        return Ok(None);
+    };
+    Ok(merges_del_primer_padre(git, dir, op, en)?
+        .into_iter()
+        .find(|m| m.segundo.as_deref() == Some(padre.as_str()))
+        .map(|m| m.commit))
+}
+
+/// Un merge del primer padre: su commit, su segundo padre y su mensaje.
+struct Merge {
+    commit: String,
+    segundo: Option<String>,
+    mensaje: String,
+}
+
+/// Los merges del primer padre de `rango`, del mas nuevo al mas viejo: el
+/// unico parser del `log --first-parent --merges` de las notas y del merge
+/// de una release.
+fn merges_del_primer_padre(git: &Git, dir: &Path, op: &str, rango: &str) -> Paso<Vec<Merge>> {
     let log = exigir(
         git,
         dir,
@@ -31,23 +75,30 @@ pub fn notas_release(
         &[
             "--first-parent",
             "--merges",
-            "--format=%P%x1f%B%x1e",
-            &rango,
+            "--format=%H%x1f%P%x1f%B%x1e",
+            rango,
             "--",
         ],
     )?;
-    let mut notas = Vec::new();
-    for registro in log.split('\x1e').map(str::trim).filter(|r| !r.is_empty()) {
-        let (padres, mensaje) = registro.split_once('\x1f').unwrap_or((registro, ""));
-        let segundo = padres.split_whitespace().nth(1);
-        if let (Some(d), Some(s)) = (desde, segundo)
-            && es_ancestro(git, dir, op, s, d)?
-        {
-            continue;
-        }
-        notas.push(linea_de_merge(mensaje));
-    }
-    Ok(notas)
+    Ok(log
+        .split('\x1e')
+        .map(str::trim)
+        .filter(|r| !r.is_empty())
+        .map(|registro| {
+            let mut campos = registro.splitn(3, '\x1f');
+            let commit = campos.next().unwrap_or_default().to_owned();
+            let segundo = campos
+                .next()
+                .and_then(|p| p.split_whitespace().nth(1))
+                .map(str::to_owned);
+            let mensaje = campos.next().unwrap_or_default().to_owned();
+            Merge {
+                commit,
+                segundo,
+                mensaje,
+            }
+        })
+        .collect())
 }
 
 /// La linea de notas de un mensaje de merge:
diff --git a/crates/tc2/src/i18n/catalogo/mod.rs b/crates/tc2/src/i18n/catalogo/mod.rs
index b408c415..81820777 100644
--- a/crates/tc2/src/i18n/catalogo/mod.rs
+++ b/crates/tc2/src/i18n/catalogo/mod.rs
@@ -47,6 +47,7 @@ modulos!(
     plan,
     plataforma,
     progreso,
+    release,
     revision,
     roadmap,
     seleccion,
diff --git a/crates/tc2/src/i18n/catalogo/release.rs b/crates/tc2/src/i18n/catalogo/release.rs
new file mode 100644
index 00000000..39f9ad5c
--- /dev/null
+++ b/crates/tc2/src/i18n/catalogo/release.rs
@@ -0,0 +1,28 @@
+//! Mensajes de `tc2 release` (F7-3).
+
+crate::i18n::textos! {
+    USO_RELEASE {
+        es: "uso: release [--json] vX.Y.Z",
+        en: "usage: release [--json] vX.Y.Z",
+    }
+    VERSION_NO_MAYOR {
+        es: "la version {tag} no es mayor que la ultima publicada en main ({ultimo}): pide una mayor",
+        en: "version {tag} is not greater than the last one published on main ({ultimo}): ask for a greater one",
+    }
+    NADA_QUE_PUBLICAR {
+        es: "develop no tiene merges nuevos desde {desde}: no hay nada que publicar en {tag}",
+        en: "develop has no new merges since {desde}: there is nothing to publish in {tag}",
+    }
+    REQUIERE_PERSONA {
+        es: "develop ya esta en main sin PR abierto: solo una persona pone el tag {tag} sobre ese merge; lanza tc2 release {tag} desde una terminal",
+        en: "develop is already in main with no open PR: only a person puts tag {tag} on that merge; run tc2 release {tag} from a terminal",
+    }
+    MERGE_NO_ENCONTRADO {
+        es: "no hay en main un merge cuyo segundo padre sea {padre}: release no pone el tag {tag} sobre la punta a ciegas",
+        en: "main has no merge whose second parent is {padre}: release does not put tag {tag} on the tip blindly",
+    }
+    ESPERANDO_PR {
+        es: "PR {pr} de develop a main abierto con las notas de {tag}: relanza tc2 release {tag} cuando sus puertas esten en verde",
+        en: "PR {pr} from develop to main open with the notes of {tag}: run tc2 release {tag} again when its gates are green",
+    }
+}
diff --git a/crates/tc2/src/i18n/catalogo/terminar.rs b/crates/tc2/src/i18n/catalogo/terminar.rs
index c6c88118..8c7bb94e 100644
--- a/crates/tc2/src/i18n/catalogo/terminar.rs
+++ b/crates/tc2/src/i18n/catalogo/terminar.rs
@@ -14,7 +14,7 @@ crate::i18n::textos! {
         en: "branch {rama} of task {id} has no open PR and is not merged into develop: open it with tc2 review {id}",
     }
     PUERTAS_SIN_ORIGEN {
-        es: "la configuracion de la base no da el origen de los checks de la puerta de {base} (plataforma y revisor_id): finish no mergea sin poder evaluarlos",
-        en: "the base configuration does not give the origin of the checks of the {base} gate (plataforma and revisor_id): finish does not merge without evaluating them",
+        es: "la configuracion de la base no da el origen de los checks de la puerta de {base} (plataforma y revisor_id): {orden} no mergea sin poder evaluarlos",
+        en: "the base configuration does not give the origin of the checks of the {base} gate (plataforma and revisor_id): {orden} does not merge without evaluating them",
     }
 }
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index da4ca203..ee232e19 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -62,6 +62,7 @@ pub mod plataforma;
 pub mod proceso;
 pub mod progreso;
 pub mod recursos;
+pub mod release;
 pub mod revision;
 pub mod roadmap;
 pub mod seleccion;
@@ -208,6 +209,7 @@ where
             orden_lote_informe(&resto, json, idioma)
         }
         lote::NOMBRE => de_una_tarea(lote::NOMBRE, (json, idioma), |e| orden_lote(&resto, e)),
+        release::NOMBRE => orden_release(&resto).salida_en(json, idioma),
         seleccion::orden::NOMBRE => orden_revisoras(&resto).salida_en(json, idioma),
         seleccion::orden::SELECCION => orden_seleccion(&resto).salida_en(json, idioma),
         hallazgos::orden::NOMBRE => hallazgos::orden::orden(&resto, json, idioma),
@@ -655,6 +657,19 @@ fn orden_lote_informe(args: &[String], json: bool, idioma: Idioma) -> Salida {
     s
 }
 
+/// `release [--json] vX.Y.Z` (F7-3) en la carpeta actual: sin tarea, con el
+/// entorno de `review` (como `lote --informe`).
+fn orden_release(args: &[String]) -> Informe {
+    let dir = match tablero::carpeta_actual(release::NOMBRE) {
+        Ok(d) => d,
+        Err(i) => return i,
+    };
+    let g = git::Git::nuevo();
+    transicion(&dir, &g, fecha::ahora(), |e| {
+        con_plataforma(e, |r| release::orden(args, r))
+    })
+}
+
 /// El entorno de `review` sobre el de `e`, con el adaptador de la
 /// plataforma de `origin`.
 fn con_plataforma(
diff --git a/crates/tc2/src/metricas/agregado.rs b/crates/tc2/src/metricas/agregado.rs
index 17332bf2..7beb701b 100644
--- a/crates/tc2/src/metricas/agregado.rs
+++ b/crates/tc2/src/metricas/agregado.rs
@@ -2,7 +2,7 @@
 //! de `calcularPorVersion` de taskctl 0.16 (`src/core/versiones-metricas.ts`):
 //!
 //! - solo las tareas `terminada`; las de cada version, en orden semver
-//!   ([`crate::actualizar_cli::comparar`]); las que no tienen version, en un
+//!   ([`distribucion::comparar`]); las que no tienen version, en un
 //!   grupo aparte al final (nunca se reparten por fecha);
 //! - rondas medias con dos decimales, sobre las tareas con informes;
 //! - tokens por fase: suma, cuantas tienen dato y media redondeada a la
@@ -93,7 +93,7 @@ pub fn por_version(filas: &[Fila]) -> Vec<GrupoVersion> {
         .iter()
         .filter_map(|f| f.version_cierre.as_deref())
         .collect();
-    versiones.sort_by(|a, b| crate::actualizar_cli::comparar(a, b).unwrap_or(a.cmp(b)));
+    versiones.sort_by(|a, b| distribucion::comparar(a, b).unwrap_or(a.cmp(b)));
     versiones.dedup();
     let de = |v: Option<&str>| -> Vec<&Fila> {
         terminadas
diff --git a/crates/tc2/src/plataforma/prueba.rs b/crates/tc2/src/plataforma/prueba.rs
index 55ce05d4..8fc801cf 100644
--- a/crates/tc2/src/plataforma/prueba.rs
+++ b/crates/tc2/src/plataforma/prueba.rs
@@ -3,7 +3,8 @@
 //! `#[path]` para que haya una sola copia (4D-29).
 
 #[path = "../../tests/comun/plataforma.rs"]
-#[allow(clippy::panic)]
+// `Apuntes` y `Nada` solo los usan los tests de integracion.
+#[allow(clippy::panic, dead_code)]
 mod comun;
 
 pub(crate) use comun::{Doble, Parcial};
diff --git a/crates/tc2/src/release/mod.rs b/crates/tc2/src/release/mod.rs
new file mode 100644
index 00000000..de7571e7
--- /dev/null
+++ b/crates/tc2/src/release/mod.rs
@@ -0,0 +1,189 @@
+//! `tc2 release [--json] vX.Y.Z` (F7-3, TASK-056b): abre el PR
+//! `develop` -> `main` con las notas, lo mergea por la plataforma con las
+//! puertas de `main` y pone el tag anotado sobre el merge. Repetirla
+//! converge.
+//!
+//! 1. Lo de ahora del remoto ([`git::traer`]). Un argumento que no es
+//!    `vX.Y.Z` ([`git::es_tag_de_release`]) es `uso`, sin red.
+//! 2. El tag ya existe en `origin/main` y `develop` no trae nada nuevo
+//!    desde el: [`git::tag_anotado`] sobre su propio commit (`sin-cambios`,
+//!    o lo publica si faltaba), sin conectar.
+//! 3. La version tiene que ser mayor que el ultimo tag de `origin/main`
+//!    ([`distribucion::comparar`]; si no, `rechazada motivo=version-no-mayor`)
+//!    y `develop` tiene que traer merges nuevos desde el
+//!    ([`git::notas_release`]; si no, `rechazada motivo=nada-que-publicar`).
+//! 4. Con `origin/develop` ya en `origin/main`, solo falta el tag: lo pone
+//!    solo una persona (`rechazada motivo=requiere-persona`), sin
+//!    plataforma, sobre el merge cuyo segundo padre es `origin/develop`.
+//!    Si no, el merge del PR `develop` -> `main` de
+//!    [`terminar::integrar_pr`]; sin PR, lo abre con las notas (idempotente)
+//!    y sale `esperando pr=<n>`.
+//! 5. Con el merge hecho, el tag sobre el merge de `origin/main` cuyo
+//!    segundo padre es lo mergeado ([`git::merge_con_segundo_padre`]; sin
+//!    el, `rechazada motivo=merge-no-encontrado`, nunca la punta a ciegas),
+//!    con las notas como mensaje.
+//!
+//! Linea: `release ok tag=vX.Y.Z commit=<c> [pr=<n>] notas=<k>`.
+
+use std::cmp::Ordering;
+use std::path::Path;
+
+use crate::contrato::{Informe, Resultado};
+use crate::estado::{Fallo, como_orden};
+use crate::git::{self, Git, Paso};
+use crate::i18n::Mensaje;
+use crate::i18n::catalogo::release as txt;
+use crate::identidad::Quien;
+use crate::plataforma::Plataforma;
+use crate::{revision, terminar};
+
+/// Nombre de la orden.
+pub const NOMBRE: &str = "release";
+
+/// Rama de la que sale la release.
+const DEVELOP: &str = "develop";
+
+/// Rama en la que se publica.
+const MAIN: &str = "main";
+
+/// `release vX.Y.Z` (sin `--json`, que quita `lib.rs`).
+pub fn orden(args: &[String], e: &revision::Entorno<'_>) -> Informe {
+    let uso = |motivo: &str| {
+        Informe::nuevo(NOMBRE, Resultado::Uso)
+            .con("motivo", motivo)
+            .diagnostico(&txt::USO_RELEASE)
+    };
+    match args {
+        [tag] if git::es_tag_de_release(tag) => release_en(e, tag),
+        [_] => uso("version-invalida"),
+        [] => uso("sin-version"),
+        _ => uso("argumentos-de-mas"),
+    }
+}
+
+/// `release` de `tag` (ya validado) en el repo de `e`.
+pub fn release_en(e: &revision::Entorno<'_>, tag: &str) -> Informe {
+    let i = match paso(e, tag) {
+        Ok(i) | Err(i) => i,
+    };
+    como_orden(i, NOMBRE, "tag", tag)
+}
+
+fn paso(e: &revision::Entorno<'_>, tag: &str) -> Result<Informe, Informe> {
+    let g = e.base.git;
+    let principal = git::traer(g, e.base.dir, NOMBRE)?;
+    let p = principal.as_path();
+    let (main, develop) = (git::en_origin(MAIN), git::en_origin(DEVELOP));
+    // 2. Ya publicada y sin nada nuevo en `develop`: converge sin conectar.
+    let propio = format!("refs/tags/{tag}");
+    if let Some(c) = git::commit_de(g, p, NOMBRE, &propio)?
+        && git::es_ancestro(g, p, NOMBRE, &c, &main)?
+        && git::notas_release(g, p, NOMBRE, Some(tag), &develop)?.is_empty()
+    {
+        return Ok(git::tag_anotado(g, p, tag, tag, &c, e.esperas));
+    }
+    // 3. Version mayor que la ultima y algo que publicar.
+    let ultimo = git::ultimo_tag(g, p, NOMBRE, &main)?;
+    if let Some(u) = &ultimo {
+        let version = |t: &str| t.trim_start_matches('v').to_owned();
+        if distribucion::comparar(&version(tag), &version(u)) != Some(Ordering::Greater) {
+            return Err(Fallo::rechazada(
+                "version-no-mayor",
+                Mensaje::nuevo(&txt::VERSION_NO_MAYOR)
+                    .con("tag", tag)
+                    .con("ultimo", u.as_str()),
+            )
+            .informe(NOMBRE)
+            .con("ultimo", u.as_str()));
+        }
+    }
+    let notas = git::notas_release(g, p, NOMBRE, ultimo.as_deref(), &develop)?;
+    if notas.is_empty() {
+        let desde = ultimo.clone().unwrap_or_else(|| MAIN.to_owned());
+        return Err(Fallo::rechazada(
+            "nada-que-publicar",
+            Mensaje::nuevo(&txt::NADA_QUE_PUBLICAR)
+                .con("tag", tag)
+                .con("desde", desde),
+        )
+        .informe(NOMBRE));
+    }
+    // 4. El merge (o el que ya estaba hecho) y lo que se mergeo.
+    let (padre, pr) = if git::es_ancestro(g, p, NOMBRE, &develop, &main)? {
+        if !matches!((e.base.quien)()?, Quien::Persona(_)) {
+            return Err(Fallo::rechazada(
+                "requiere-persona",
+                Mensaje::nuevo(&txt::REQUIERE_PERSONA).con("tag", tag),
+            )
+            .informe(NOMBRE));
+        }
+        (develop, None)
+    } else {
+        let titulo = format!("Release {tag}");
+        let cuerpo = notas.join("\n");
+        let sin_pr = |pl: &dyn Plataforma| Err(abrir(pl, tag, &titulo, &cuerpo));
+        let ramas = (DEVELOP, MAIN);
+        // `sin_pr` nunca da `Ok`: sin PR mergeado no hay release que seguir.
+        let Some(pr) = terminar::integrar_pr(e, p, NOMBRE, ramas, sin_pr)? else {
+            return Err(Informe::nuevo(NOMBRE, Resultado::Error));
+        };
+        git::traer(g, p, NOMBRE)?;
+        (pr.sha, Some(pr.numero))
+    };
+    // 5. El tag sobre el merge de `main` cuyo segundo padre es lo mergeado.
+    let con_pr = |i: Informe| match pr {
+        Some(n) => i.con("pr", n.to_string()),
+        None => i,
+    };
+    let (t, k) = poner_tag(g, p, (tag, &padre), ultimo.as_deref(), e.esperas).map_err(con_pr)?;
+    if !t.resultado.es_exito() {
+        return Err(con_pr(t));
+    }
+    let commit = t.valor("commit").unwrap_or_default().to_owned();
+    let i = con_pr(Informe::nuevo(NOMBRE, t.resultado).con("commit", commit));
+    Ok(i.con("notas", k.to_string()))
+}
+
+/// Sin PR de `develop` a `main`: lo abre (o da el que ya este abierto) con
+/// `titulo` y las notas, y la release queda `esperando pr=<n>`; si no se
+/// pudo abrir, el informe de `abrir-pr`.
+fn abrir(pl: &dyn Plataforma, tag: &str, titulo: &str, cuerpo: &str) -> Informe {
+    let a = pl.abrir_pr(DEVELOP, MAIN, titulo, cuerpo);
+    match (a.resultado, a.valor("pr")) {
+        (Resultado::Ok | Resultado::SinCambios, Some(n)) => {
+            Informe::nuevo(NOMBRE, Resultado::Esperando)
+                .con("pr", n)
+                .diagnostico(
+                    Mensaje::nuevo(&txt::ESPERANDO_PR)
+                        .con("pr", n)
+                        .con("tag", tag),
+                )
+        }
+        _ => a,
+    }
+}
+
+/// El tag anotado `tag` sobre el merge de `origin/main` cuyo segundo padre
+/// es `padre`, con las notas de `ultimo..padre` como mensaje; sin ese merge,
+/// `rechazada motivo=merge-no-encontrado`. Con el informe, cuantas notas.
+fn poner_tag(
+    g: &Git,
+    p: &Path,
+    (tag, padre): (&str, &str),
+    ultimo: Option<&str>,
+    esperas: &[std::time::Duration],
+) -> Paso<(Informe, usize)> {
+    let main = git::en_origin(MAIN);
+    let Some(merge) = git::merge_con_segundo_padre(g, p, NOMBRE, &main, padre)? else {
+        return Err(Fallo::rechazada(
+            "merge-no-encontrado",
+            Mensaje::nuevo(&txt::MERGE_NO_ENCONTRADO)
+                .con("tag", tag)
+                .con("padre", padre),
+        )
+        .informe(NOMBRE));
+    };
+    let notas = git::notas_release(g, p, NOMBRE, ultimo, padre)?;
+    let t = git::tag_anotado(g, p, tag, &notas.join("\n"), &merge, esperas);
+    Ok((t, notas.len()))
+}
diff --git a/crates/tc2/src/terminar/mod.rs b/crates/tc2/src/terminar/mod.rs
index 8d8269d6..e21852fb 100644
--- a/crates/tc2/src/terminar/mod.rs
+++ b/crates/tc2/src/terminar/mod.rs
@@ -28,6 +28,8 @@
 //! Linea: `finish ok id=TASK-NNN rama=<r> [pr=<n>] worktree=<...>
 //! develop=<actualizado|al-dia|no-actualizado develop-motivo=<m>>`.
 
+use std::path::Path;
+
 use crate::ciclo::{self, Terminar};
 use crate::config;
 use crate::contrato::{Informe, Resultado};
@@ -35,7 +37,7 @@ use crate::estado::{self, Fallo, Operacion, como_orden};
 use crate::git;
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::terminar as txt;
-use crate::plataforma::{Rol, puertas};
+use crate::plataforma::{Plataforma, PrAbierto, Rol, puertas};
 use crate::revision;
 
 /// Nombre de la orden y de la operacion de la rama de estado.
@@ -123,18 +125,47 @@ fn paso(e: &revision::Entorno<'_>, id: &str) -> Result<Informe, Informe> {
     })
 }
 
-/// El merge del PR de `rama` contra `base` si sus puertas estan en verde:
-/// `Ok(Some(pr))` mergeado, `Ok(None)` si ya estaba en `origin/<base>` sin
-/// PR abierto; `Err` con el rechazo, la espera o el fallo, sin escribir.
+/// El merge del PR de la tarea `id`: el de [`integrar_pr`] con la rama
+/// «sin PR» de `finish`: si la rama ya esta en `origin/<base>`, el merge ya
+/// esta hecho (`Ok(None)`); si no, `rechazada motivo=sin-pr`.
 fn integrar(
     e: &revision::Entorno<'_>,
-    principal: &std::path::Path,
+    principal: &Path,
     id: &str,
     (rama, base): (&str, &str),
 ) -> Result<Option<u64>, Informe> {
     let g = e.base.git;
+    let sin_pr = |_: &dyn Plataforma| {
+        let (r, b) = (git::en_origin(rama), git::en_origin(base));
+        if git::es_ancestro(g, principal, NOMBRE, &r, &b)? {
+            return Ok(None);
+        }
+        Err(
+            Fallo::de_tarea("sin-pr", Mensaje::nuevo(&txt::SIN_PR).con("rama", rama), id)
+                .informe(NOMBRE),
+        )
+    };
+    let pr = integrar_pr(e, principal, NOMBRE, (rama, base), sin_pr)?;
+    Ok(pr.map(|p| p.numero))
+}
+
+/// El merge del PR abierto de `rama` contra `base` si sus puertas estan en
+/// verde (lo comun de `finish` y `release`): el modelo de la puerta de
+/// `base` con su origen de la configuracion (sin el, `rechazada
+/// motivo=puertas-sin-origen` antes de conectar), el PR de la rama leido con
+/// la persona, sus puertas y `merge-pr` con el `sha` evaluado.
+/// `Ok(Some(pr))` mergeado; sin PR abierto, lo que diga `sin_pr` (con la
+/// plataforma ya conectada); `Err` con el rechazo, la espera o el fallo, sin
+/// escribir. Los `Err` llevan `rama=` (y `pr=` si lo hay); `op` es la orden.
+pub(crate) fn integrar_pr(
+    e: &revision::Entorno<'_>,
+    principal: &Path,
+    op: &str,
+    (rama, base): (&str, &str),
+    sin_pr: impl FnOnce(&dyn Plataforma) -> Result<Option<PrAbierto>, Informe>,
+) -> Result<Option<PrAbierto>, Informe> {
     let con_rama = |i: Informe| i.con("rama", rama);
-    let modelo = config::de_base(g, principal)
+    let modelo = config::de_base(e.base.git, principal)
         .ok()
         .and_then(|c| c.plataforma)
         .and_then(|p| puertas::modelo_de_base(p.proveedor, p.revisor_id, base).ok());
@@ -142,9 +173,11 @@ fn integrar(
         return Err(con_rama(
             Fallo::rechazada(
                 "puertas-sin-origen",
-                Mensaje::nuevo(&txt::PUERTAS_SIN_ORIGEN).con("base", base),
+                Mensaje::nuevo(&txt::PUERTAS_SIN_ORIGEN)
+                    .con("base", base)
+                    .con("orden", op),
             )
-            .informe(NOMBRE),
+            .informe(op),
         ));
     };
     let p = (e.conectar)().map_err(con_rama)?;
@@ -154,17 +187,7 @@ fn integrar(
         .into_iter()
         .find(|x| x.rama == rama);
     let Some(abierto) = abierto else {
-        let (r, b) = (
-            format!("{}/{rama}", git::REMOTO),
-            format!("{}/{base}", git::REMOTO),
-        );
-        if git::es_ancestro(g, principal, NOMBRE, &r, &b).map_err(con_rama)? {
-            return Ok(None);
-        }
-        return Err(con_rama(
-            Fallo::de_tarea("sin-pr", Mensaje::nuevo(&txt::SIN_PR).con("rama", rama), id)
-                .informe(NOMBRE),
-        ));
+        return sin_pr(p.as_ref()).map_err(con_rama);
     };
     let con_pr = |i: Informe| con_rama(i).con("pr", abierto.numero.to_string());
     let puertas = p.estado_puertas(Rol::Persona, abierto.numero, &modelo);
@@ -175,5 +198,5 @@ fn integrar(
     if m.resultado != Resultado::Ok {
         return Err(con_pr(m));
     }
-    Ok(Some(abierto.numero))
+    Ok(Some(abierto))
 }
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-056b/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-056b/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-056b/tarea.md                                    | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````

## Tests del diff (3 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/comun/plataforma.rs" ":(literal)crates/tc2/tests/release.rs" ":(literal)crates/tc2/tests/terminar.rs"
````

````
crates/tc2/tests/comun/plataforma.rs |  55 ++++++++++++++++++++++++++++++--
 crates/tc2/tests/release.rs          | 272 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 crates/tc2/tests/terminar.rs         |  46 ++-------------------------
 3 files changed, 327 insertions(+), 46 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `comparar` (crates/distribucion/src/lib.rs:182) ~ `comparar` (crates/tc2/src/actualizar_cli.rs:45), `comparar` (crates/tc2/src/roadmap/mod.rs:423)
- `partes_version` (crates/distribucion/src/lib.rs:193) ~ `partes_version` (crates/tc2/src/actualizar_cli.rs:56)
- `comparar_pre` (crates/distribucion/src/lib.rs:208) ~ `comparar_pre` (crates/tc2/src/actualizar_cli.rs:71)
- `comparar_versiones_con_prerelease` (crates/distribucion/src/lib.rs:387) ~ `comparar_versiones_con_prerelease` (crates/tc2/src/actualizar_cli.rs:882)
- `Merge` (crates/tc2/src/git/notas.rs:60) ~ `merge` (crates/tc2/src/lote/primer_padre.rs:136)
- `orden` (crates/tc2/src/release/mod.rs:50) ~ `orden` (crates/tc2/src/actualizar_cli.rs:138), `orden` (crates/tc2/src/auto/mod.rs:73), `orden` (crates/tc2/src/confianza/mod.rs:294) y 21 mas
- `paso` (crates/tc2/src/release/mod.rs:72) ~ `Paso` (crates/tc2/src/auto/fase.rs:44), `paso` (crates/tc2/src/auto/mod.rs:171), `paso` (crates/tc2/src/estado/montaje.rs:161) y 11 mas
- `abrir` (crates/tc2/src/release/mod.rs:150) ~ `abrir` (crates/tc2/src/confianza/mod.rs:96), `abrir` (crates/tc2/src/metricas/fuente.rs:118)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `comparar` (crates/distribucion/src/lib.rs:182) ~ `comparar` (crates/tc2/src/actualizar_cli.rs:45): 100 %
- `comparar_pre` (crates/distribucion/src/lib.rs:208) ~ `comparar_pre` (crates/tc2/src/actualizar_cli.rs:71): 100 %
- `comparar_versiones_con_prerelease` (crates/distribucion/src/lib.rs:387) ~ `comparar_versiones_con_prerelease` (crates/tc2/src/actualizar_cli.rs:882): 100 %
- `release_en` (crates/tc2/src/release/mod.rs:65) ~ `terminar_en` (crates/tc2/src/terminar/mod.rs:63): 100 %
- `orden` (crates/tc2/src/release/mod.rs:50) ~ `orden` (crates/tc2/src/auto/mod.rs:73): 98 %
- `orden` (crates/tc2/src/release/mod.rs:50) ~ `orden` (crates/tc2/src/terminar/mod.rs:48): 98 %
- `partes_version` (crates/distribucion/src/lib.rs:193) ~ `partes_version` (crates/tc2/src/actualizar_cli.rs:56): 94 %
- `orden` (crates/tc2/src/release/mod.rs:50) ~ `orden` (crates/tc2/src/revision/mod.rs:88): 93 %
- `release_en` (crates/tc2/src/release/mod.rs:65) ~ `review_en` (crates/tc2/src/revision/mod.rs:103): 88 %

