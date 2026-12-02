# Peticion de revision — TASK-057a (ronda 1)

- Tarea: TASK-057a — CHANGELOG en la rama de estado al publicar una release (parte a de TASK-057)
- Rama revisada: feature/task-057-f7-4-changelog-generado-al-publicar-no-e
- Rama base: develop
- Commit revisado (HEAD): d4ad2f952b7d66fb7ce6f657a532c230edb4e8f7
- Fecha: 2026-12-02
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-057a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-057a/tarea.md
- tareas/03-en-revision/TASK-057a/planificacion/
- crates/tc2/src/config/validar.rs
- crates/tc2/src/estado/mod.rs
- crates/tc2/src/estado/tareas.rs
- crates/tc2/src/i18n/catalogo/config.rs
- crates/tc2/src/release/changelog.rs
- crates/tc2/src/release/mod.rs
- crates/tc2/src/terminar/mod.rs
- crates/tc2/tests/terminar.rs

## Commits a revisar (git log develop..HEAD)

````
d4ad2f95 docs(TASK-057a): autorrevision 4D
8b958e9c test(TASK-057a): CHANGELOG de la release en la rama de estado y finish sin tocarlo
6be03c2c feat(TASK-057a): CHANGELOG en la rama de estado al publicar una release
689d5283 chore(TASK-057a): tarea en curso
````

## Diff de tu dominio (8 fichero(s) de 9; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/config/validar.rs b/crates/tc2/src/config/validar.rs
index 9c89a01c..7000ac50 100644
--- a/crates/tc2/src/config/validar.rs
+++ b/crates/tc2/src/config/validar.rs
@@ -379,8 +379,11 @@ pub(crate) fn ruta_tareas(r: &str) -> Result<String, &'static Texto> {
     match partes.as_slice() {
         ["tareas", resto @ ..] if !resto.is_empty() => {
             let segunda = resto.first().copied().unwrap_or("");
-            if resto.len() == 1 && segunda.eq_ignore_ascii_case("ROADMAP.md") {
-                Err(&t::ROADMAP_RESERVADA)
+            let generado = [crate::estado::ROADMAP, crate::estado::CHANGELOG]
+                .iter()
+                .any(|g| segunda.eq_ignore_ascii_case(g));
+            if resto.len() == 1 && generado {
+                Err(&t::GENERADOS_RESERVADOS)
             } else if es_carpeta_de_tarea(segunda) {
                 Err(&t::CARPETAS_DE_TAREA_RESERVADAS)
             } else {
@@ -452,6 +455,7 @@ mod tests {
             ("tareas/../docs/x", "bajo tareas/"),
             ("../x", "raiz"),
             ("tareas/roadmap.MD", "ROADMAP"),
+            ("tareas/Changelog.md", "CHANGELOG"),
             ("tareas/task-012/tarea.md", "TASK-NNN"),
             ("tareas/.GIT/x", ".git"),
             ("tareas/aux.md", "Windows"),
diff --git a/crates/tc2/src/estado/mod.rs b/crates/tc2/src/estado/mod.rs
index 37e139bd..a28a64e6 100644
--- a/crates/tc2/src/estado/mod.rs
+++ b/crates/tc2/src/estado/mod.rs
@@ -59,6 +59,10 @@ pub const CARPETA: &str = "tareas";
 /// escribe el generador de la transaccion y lo leen `next` y `roadmap`.
 pub const ROADMAP: &str = "ROADMAP.md";
 
+/// `CHANGELOG.md` en la raiz de la rama de estado (TASK-057): lo escribe
+/// quien publica una release, nunca una rama de codigo.
+pub const CHANGELOG: &str = "CHANGELOG.md";
+
 /// Refs de las operaciones pendientes de publicar (sin red, D2b).
 pub const REFS_PENDIENTES: &str = crate::huella::REFS_PENDIENTES;
 
diff --git a/crates/tc2/src/estado/tareas.rs b/crates/tc2/src/estado/tareas.rs
index 5f7517aa..47053264 100644
--- a/crates/tc2/src/estado/tareas.rs
+++ b/crates/tc2/src/estado/tareas.rs
@@ -289,6 +289,7 @@ mod tests {
         }
         for r in [
             "ROADMAP.md",
+            "CHANGELOG.md",
             "TASK-/tarea.md",
             // TASK-151 (4D-01): menos de tres cifras ya no es una tarea.
             "TASK-1/tarea.md",
diff --git a/crates/tc2/src/i18n/catalogo/config.rs b/crates/tc2/src/i18n/catalogo/config.rs
index 1d9c4016..2e083515 100644
--- a/crates/tc2/src/i18n/catalogo/config.rs
+++ b/crates/tc2/src/i18n/catalogo/config.rs
@@ -256,9 +256,9 @@ crate::i18n::textos! {
         es: "nunca .git",
         en: "never .git",
     }
-    ROADMAP_RESERVADA {
-        es: "tareas/ROADMAP.md es reservada",
-        en: "tareas/ROADMAP.md is reserved",
+    GENERADOS_RESERVADOS {
+        es: "tareas/ROADMAP.md y tareas/CHANGELOG.md son reservadas",
+        en: "tareas/ROADMAP.md and tareas/CHANGELOG.md are reserved",
     }
     CARPETAS_DE_TAREA_RESERVADAS {
         es: "las carpetas tareas/TASK-NNN/ son reservadas",
@@ -301,8 +301,8 @@ crate::i18n::textos! {
         en: "relative glob: no negation (!), absolute paths or .., and never the whole tree (no segment made only of * and .)",
     }
     REGLA_RUTA_TAREAS {
-        es: "ruta normalizada bajo tareas/, sin \\, :, comodines, caracteres de control, nombres reservados de Windows, .git, ~ ni punto o espacio al final de un segmento; nunca tareas/ entera, tareas/ROADMAP.md ni tareas/TASK-NNN/ (sin distinguir mayusculas)",
-        en: "normalized path under tareas/, without \\, :, wildcards, control characters, reserved Windows names, .git, ~ or a dot or space at the end of a segment; never the whole tareas/, tareas/ROADMAP.md or tareas/TASK-NNN/ (case-insensitive)",
+        es: "ruta normalizada bajo tareas/, sin \\, :, comodines, caracteres de control, nombres reservados de Windows, .git, ~ ni punto o espacio al final de un segmento; nunca tareas/ entera, tareas/ROADMAP.md, tareas/CHANGELOG.md ni tareas/TASK-NNN/ (sin distinguir mayusculas)",
+        en: "normalized path under tareas/, without \\, :, wildcards, control characters, reserved Windows names, .git, ~ or a dot or space at the end of a segment; never the whole tareas/, tareas/ROADMAP.md, tareas/CHANGELOG.md or tareas/TASK-NNN/ (case-insensitive)",
     }
     REGLA_CRON {
         es: "expresion cron de 5 campos con sus rangos (minuto, hora, dia, mes, dia de la semana)",
diff --git a/crates/tc2/src/release/changelog.rs b/crates/tc2/src/release/changelog.rs
new file mode 100644
index 00000000..9ea1d54c
--- /dev/null
+++ b/crates/tc2/src/release/changelog.rs
@@ -0,0 +1,200 @@
+//! `CHANGELOG.md` de la rama de estado (F7-4, TASK-057): lo escribe quien
+//! publica una release, con las mismas lineas que el mensaje del tag, por el
+//! punto unico de escritura ([`estado::transaccion`]). Vive junto a
+//! `ROADMAP.md` y nunca en una rama de codigo: ninguna tarea lo toca y el
+//! arbol de `main` sigue siendo el de `develop`.
+//!
+//! - [`con_seccion`] (pura) pone la seccion `## vX.Y.Z (AAAA-MM-DD)` con sus
+//!   `- <nota>` encima de la primera seccion; si la de ese tag ya esta, nada.
+//! - [`PublicarChangelog`] es la operacion de estado; exige red: se calcula
+//!   sobre el estado fresco y nunca queda pendiente.
+//! - [`publicar`] la ejecuta con la fecha de hoy (UTC).
+
+use std::path::Path;
+
+use crate::contrato::Informe;
+use crate::estado::{self, Cambio, Catalogo, Contexto, Estado, Fallo, Operacion};
+use crate::git::Git;
+
+/// Nombre de la operacion de la rama de estado.
+pub const NOMBRE: &str = "changelog";
+
+/// Cabecera fija de un `CHANGELOG.md` nuevo.
+const CABECERA: &str = "# Changelog\n\nLo genera tc2 al publicar (`tc2 release` y el `finish` de un hotfix) con las notas del tag; no se edita a mano.\n\n";
+
+/// Prefijo de la linea de encabezado de una seccion.
+const SECCION: &str = "## ";
+
+/// Si `linea` es el encabezado de la seccion de `tag` (con cualquier fecha:
+/// repetir otro dia tampoco la duplica).
+fn es_de(linea: &str, tag: &str) -> bool {
+    linea
+        .strip_prefix(SECCION)
+        .and_then(|r| r.split(' ').next())
+        .is_some_and(|t| t == tag)
+}
+
+/// El `CHANGELOG.md` `actual` (`None`: no existe) con la seccion de `tag`
+/// del dia `fecha` y sus `notas` delante de la primera seccion; sin
+/// secciones, al final. `None` si la seccion de `tag` ya esta.
+pub fn con_seccion(
+    actual: Option<&str>,
+    tag: &str,
+    fecha: &str,
+    notas: &[String],
+) -> Option<String> {
+    let actual = actual.unwrap_or_default();
+    if actual.lines().any(|l| es_de(l, tag)) {
+        return None;
+    }
+    let mut seccion = format!("{SECCION}{tag} ({fecha})\n");
+    for n in notas {
+        seccion.push_str("- ");
+        seccion.push_str(n);
+        seccion.push('\n');
+    }
+    if actual.is_empty() {
+        return Some(format!("{CABECERA}{seccion}"));
+    }
+    // Primer encabezado al principio de una linea.
+    let primera = actual.match_indices(SECCION).map(|(i, _)| i).find(|i| {
+        actual
+            .get(..*i)
+            .is_some_and(|a| a.is_empty() || a.ends_with('\n'))
+    });
+    Some(match primera.and_then(|i| actual.split_at_checked(i)) {
+        Some((antes, despues)) => format!("{antes}{seccion}\n{despues}"),
+        None => {
+            let mut t = actual.to_owned();
+            if !t.ends_with('\n') {
+                t.push('\n');
+            }
+            if !t.ends_with("\n\n") {
+                t.push('\n');
+            }
+            t.push_str(&seccion);
+            t
+        }
+    })
+}
+
+/// Escribe en la rama de estado la seccion de una release.
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub struct PublicarChangelog {
+    tag: String,
+    fecha: String,
+    notas: Vec<String>,
+}
+
+impl PublicarChangelog {
+    /// La seccion de `tag` del dia `fecha` (`AAAA-MM-DD`) con `notas`.
+    pub fn nueva(tag: &str, fecha: &str, notas: &[String]) -> Self {
+        Self {
+            tag: tag.to_owned(),
+            fecha: fecha.to_owned(),
+            notas: notas.to_vec(),
+        }
+    }
+}
+
+impl Operacion for PublicarChangelog {
+    fn nombre(&self) -> &str {
+        NOMBRE
+    }
+    fn anotacion(&self) -> String {
+        format!("{NOMBRE} {}", self.tag)
+    }
+    fn exige_red(&self) -> bool {
+        // Se calcula sobre el estado fresco: sin red falla y la release se
+        // repite; nunca queda pendiente (no esta en el catalogo).
+        true
+    }
+    fn aplicar(&self, e: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
+        let actual = e.leer(estado::CHANGELOG)?;
+        Ok(
+            con_seccion(actual.as_deref(), &self.tag, &self.fecha, &self.notas)
+                .map(|t| Cambio::nuevo(estado::CHANGELOG, t))
+                .into_iter()
+                .collect(),
+        )
+    }
+}
+
+/// La seccion de `tag` con `notas` y la fecha de hoy (UTC) en el
+/// `CHANGELOG.md` de la rama de estado, por la transaccion lanzada desde
+/// `dir` (sin regenerar `ROADMAP.md`). `ok` si la escribio, `sin-cambios`
+/// si ya estaba.
+pub(crate) fn publicar(
+    g: &Git,
+    dir: &Path,
+    catalogo: Catalogo<'_>,
+    tag: &str,
+    notas: &[String],
+) -> Informe {
+    let op = PublicarChangelog::nueva(tag, &crate::fecha::hoy(), notas);
+    estado::transaccion(&Contexto::nuevo(g, dir, catalogo, None), &op)
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    fn notas(n: &[&str]) -> Vec<String> {
+        n.iter().map(|x| (*x).to_owned()).collect()
+    }
+
+    /// Sin fichero: la cabecera fija y la seccion, byte a byte.
+    #[test]
+    fn sin_fichero_cabecera_y_seccion_exactas() {
+        let t = con_seccion(
+            None,
+            "v0.2.0",
+            "2026-12-02",
+            &notas(&["TASK-010 informes (#4)"]),
+        );
+        assert_eq!(
+            t.as_deref(),
+            Some(
+                "# Changelog\n\nLo genera tc2 al publicar (`tc2 release` y el `finish` de un hotfix) con las notas del tag; no se edita a mano.\n\n## v0.2.0 (2026-12-02)\n- TASK-010 informes (#4)\n"
+            )
+        );
+    }
+
+    /// Con secciones: la nueva encima de la primera y el resto identico.
+    #[test]
+    fn con_secciones_la_nueva_va_encima_y_el_resto_queda() {
+        let antes = con_seccion(None, "v0.1.0", "2026-11-30", &notas(&["a (#1)", "b (#2)"]));
+        let antes = antes.unwrap_or_default();
+        let t = con_seccion(Some(&antes), "v0.1.1", "2026-12-01", &notas(&["c (#3)"]));
+        let t = t.unwrap_or_default();
+        let (cabecera, resto) = antes.split_at(CABECERA.len());
+        assert_eq!(
+            t,
+            format!("{cabecera}## v0.1.1 (2026-12-01)\n- c (#3)\n\n{resto}")
+        );
+        assert!(
+            t.ends_with("## v0.1.0 (2026-11-30)\n- a (#1)\n- b (#2)\n"),
+            "{t}"
+        );
+    }
+
+    /// La seccion del tag ya presente (aun con otra fecha): `None`.
+    #[test]
+    fn seccion_presente_no_cambia_nada() {
+        let t = con_seccion(None, "v0.1.0", "2026-11-30", &notas(&["a (#1)"]));
+        let t = t.unwrap_or_default();
+        assert_eq!(
+            con_seccion(Some(&t), "v0.1.0", "2026-11-30", &notas(&["a (#1)"])),
+            None
+        );
+        assert_eq!(con_seccion(Some(&t), "v0.1.0", "2026-12-24", &[]), None);
+        // Un tag que empieza igual no es el mismo.
+        assert!(con_seccion(Some(&t), "v0.1.0-rc", "2026-12-24", &[]).is_some());
+    }
+
+    /// Exige red: sin red no queda pendiente (no esta en el catalogo).
+    #[test]
+    fn exige_red() {
+        assert!(PublicarChangelog::nueva("v0.1.0", "2026-12-02", &[]).exige_red());
+    }
+}
diff --git a/crates/tc2/src/release/mod.rs b/crates/tc2/src/release/mod.rs
index 98f2225e..2731e359 100644
--- a/crates/tc2/src/release/mod.rs
+++ b/crates/tc2/src/release/mod.rs
@@ -9,7 +9,7 @@
 //!    ([`git::es_merge_del_primer_padre`]; no basta un ancestro cualquiera,
 //!    como la punta de `develop`) y `develop` no trae nada nuevo desde el:
 //!    [`git::tag_anotado`] sobre su propio commit (`sin-cambios`, o lo
-//!    publica si faltaba), sin conectar.
+//!    publica si faltaba), sin conectar a la plataforma.
 //! 3. La version tiene que ser mayor que el ultimo tag de `origin/main`
 //!    ([`distribucion::comparar`]; si no, `rechazada motivo=version-no-mayor`)
 //!    y `develop` tiene que traer merges nuevos desde el
@@ -25,9 +25,17 @@
 //!    `rechazada motivo=merge-no-encontrado`, nunca la punta a ciegas), con
 //!    las notas como mensaje ([`terminar::tag_sobre_merge`]).
 //!
-//! Linea: `release ok tag=vX.Y.Z commit=<c> [pr=<n>] notas=<k>`.
+//! Tras el tag (paso 2 o 5), su seccion con esas notas en el `CHANGELOG.md`
+//! de la rama de estado ([`changelog::publicar`], TASK-057); si la
+//! transaccion falla, sale su informe y repetir la release lo rehace.
+//!
+//! Linea: `release ok tag=vX.Y.Z commit=<c> [pr=<n>] notas=<k>
+//! changelog=<escrito|sin-cambios>`.
+
+pub mod changelog;
 
 use std::cmp::Ordering;
+use std::path::Path;
 
 use crate::contrato::{Informe, Resultado};
 use crate::estado::{Fallo, como_orden};
@@ -77,7 +85,14 @@ fn paso(e: &revision::Entorno<'_>, tag: &str) -> Result<Informe, Informe> {
         && git::es_merge_del_primer_padre(g, p, NOMBRE, &main, &c)?
         && git::notas_release(g, p, NOMBRE, Some(tag), &develop)?.is_empty()
     {
-        return Ok(git::tag_anotado(g, p, tag, tag, &c, e.esperas));
+        let t = git::tag_anotado(g, p, tag, tag, &c, e.esperas);
+        if !t.resultado.es_exito() {
+            return Err(t);
+        }
+        // Las notas del merge, como las calculo el paso 5.
+        let ultimo = git::ultimo_tag(g, p, NOMBRE, &format!("{c}^1"))?;
+        let notas = git::notas_release(g, p, NOMBRE, ultimo.as_deref(), &format!("{c}^2"))?;
+        return con_changelog(e, p, t, tag, &notas);
     }
     // 3. Version mayor que la ultima y algo que publicar.
     let ultimo = git::ultimo_tag(g, p, NOMBRE, &main)?;
@@ -138,12 +153,31 @@ fn paso(e: &revision::Entorno<'_>, tag: &str) -> Result<Informe, Informe> {
     };
     let merge = terminar::merge_en_main(g, p, NOMBRE, &padre).map_err(con_pr)?;
     let notas = (ultimo.as_deref(), padre.as_str());
-    let (t, k) =
+    let (t, notas) =
         terminar::tag_sobre_merge(g, p, NOMBRE, (tag, &merge), notas, e.esperas).map_err(con_pr)?;
     if !t.resultado.es_exito() {
         return Err(con_pr(t));
     }
     let commit = t.valor("commit").unwrap_or_default().to_owned();
     let i = con_pr(Informe::nuevo(NOMBRE, t.resultado).con("commit", commit));
-    Ok(i.con("notas", k.to_string()))
+    let i = i.con("notas", notas.len().to_string());
+    con_changelog(e, p, i, tag, &notas).map_err(con_pr)
+}
+
+/// `i` con `changelog=escrito|sin-cambios` tras poner la seccion de `tag`
+/// con `notas` en el `CHANGELOG.md` de la rama de estado; si la transaccion
+/// falla, su informe (repetir la release lo rehace por el paso 2).
+fn con_changelog(
+    e: &revision::Entorno<'_>,
+    p: &Path,
+    i: Informe,
+    tag: &str,
+    notas: &[String],
+) -> Result<Informe, Informe> {
+    let c = changelog::publicar(e.base.git, p, e.base.catalogo, tag, notas);
+    match c.resultado {
+        Resultado::Ok => Ok(i.con("changelog", "escrito")),
+        Resultado::SinCambios => Ok(i.con("changelog", "sin-cambios")),
+        _ => Err(c),
+    }
 }
diff --git a/crates/tc2/src/terminar/mod.rs b/crates/tc2/src/terminar/mod.rs
index 83fcbc0d..7ba71ef5 100644
--- a/crates/tc2/src/terminar/mod.rs
+++ b/crates/tc2/src/terminar/mod.rs
@@ -204,7 +204,8 @@ pub(crate) fn merge_en_main(g: &Git, p: &Path, op: &str, padre: &str) -> Paso<St
 
 /// El tag anotado `tag` sobre `merge` (el de [`merge_en_main`]) con las
 /// notas de `ultimo..hasta` ([`git::notas_release`]) como mensaje; repetirlo
-/// sobre el mismo commit converge. Con el informe, cuantas notas.
+/// sobre el mismo commit converge. Con el informe, las notas (las lineas
+/// del mensaje, las mismas que lleva el `CHANGELOG.md`).
 pub(crate) fn tag_sobre_merge(
     g: &Git,
     p: &Path,
@@ -212,10 +213,10 @@ pub(crate) fn tag_sobre_merge(
     (tag, merge): (&str, &str),
     (ultimo, hasta): (Option<&str>, &str),
     esperas: &[Duration],
-) -> Paso<(Informe, usize)> {
+) -> Paso<(Informe, Vec<String>)> {
     let notas = git::notas_release(g, p, op, ultimo, hasta)?;
     let t = git::tag_anotado(g, p, tag, &notas.join("\n"), merge, esperas);
-    Ok((t, notas.len()))
+    Ok((t, notas))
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
tareas/{01-en-diseno => 02-en-curso}/TASK-057a/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-057a/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-057a/tarea.md                                    | 10 +++++++++-
 3 files changed, 9 insertions(+), 1 deletion(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/terminar.rs"
````

````
crates/tc2/tests/terminar.rs | 118 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++------------
 1 file changed, 106 insertions(+), 12 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `con_seccion` (crates/tc2/src/release/changelog.rs:40) ~ `con_seleccion` (crates/tc2/src/plan/mod.rs:351), `con_seleccion` (crates/tc2/src/revision/operacion.rs:84), `con_seleccion` (crates/tc2/src/seleccion/orden.rs:290)
- `nueva` (crates/tc2/src/release/changelog.rs:91) ~ `nueva` (crates/tc2/src/alta.rs:54), `nueva` (crates/tc2/src/alta.rs:323), `nueva` (crates/tc2/src/ciclo/liberar.rs:83) y 62 mas
- `nombre` (crates/tc2/src/release/changelog.rs:101) ~ `nombre` (crates/tc2/src/alta.rs:402), `nombre` (crates/tc2/src/auto/fase.rs:24), `nombre` (crates/tc2/src/carril.rs:39) y 53 mas
- `anotacion` (crates/tc2/src/release/changelog.rs:104) ~ `anotacion` (crates/tc2/src/alta.rs:405), `anotacion` (crates/tc2/src/ciclo/liberar.rs:225), `anotacion` (crates/tc2/src/ciclo/liberar.rs:302) y 33 mas
- `exige_red` (crates/tc2/src/release/changelog.rs:107) ~ `exige_red` (crates/tc2/src/alta.rs:408), `exige_red` (crates/tc2/src/ciclo/liberar.rs:229), `exige_red` (crates/tc2/src/ciclo/liberar.rs:312) y 30 mas
- `aplicar` (crates/tc2/src/release/changelog.rs:112) ~ `aplica` (crates/tc2/src/inventario.rs:779), `aplicar` (crates/tc2/src/alta.rs:412), `aplicar` (crates/tc2/src/ciclo/liberar.rs:234) y 36 mas
- `publicar` (crates/tc2/src/release/changelog.rs:127) ~ `publicar` (crates/tc2/src/git/remoto.rs:341), `publicar` (crates/tc2/src/revision/mod.rs:146)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `notas` (crates/tc2/src/release/changelog.rs:142) ~ `rutas` (crates/tc2/src/hallazgos/ronda.rs:411): 100 %
- `notas` (crates/tc2/src/release/changelog.rs:142) ~ `etiquetas` (crates/tc2/src/plan/roles.rs:223): 100 %

