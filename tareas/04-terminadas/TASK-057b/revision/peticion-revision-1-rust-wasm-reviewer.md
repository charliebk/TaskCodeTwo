# Peticion de revision — TASK-057b (ronda 1)

- Tarea: TASK-057b — hotfix, convergencia y adendas de ADR (parte b de TASK-057)
- Rama revisada: feature/task-057-f7-4-changelog-generado-al-publicar-no-e
- Rama base: develop
- Commit revisado (HEAD): 2748f86d7fe6261bfb98dea40be881be4027ad3f
- Fecha: 2026-12-02
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-057b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-057b/tarea.md
- tareas/03-en-revision/TASK-057b/planificacion/
- crates/tc2/src/release/changelog.rs
- crates/tc2/src/release/mod.rs
- crates/tc2/src/terminar/hotfix.rs
- crates/tc2/src/terminar/mod.rs
- crates/tc2/tests/terminar.rs

## Commits a revisar (git log develop..HEAD)

````
2748f86d docs(TASK-057b): autorrevision 4D
e60363c9 docs(TASK-057b): adendas de CHANGELOG.md en F1-1, F1-4 y F1-11
b039e68f test(TASK-057b): CHANGELOG tras hotfix, convergencia y release posterior
e6c88130 feat(TASK-057b): el hotfix de finish publica su seccion del CHANGELOG
95c816d7 chore(TASK-057b): tarea en curso
cf4c49cf merge(TASK-057b): develop en feature/task-057-f7-4-changelog-generado-al-publicar-no-e para seguir con la parte
````

## Diff de tu dominio (5 fichero(s) de 8; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/release/changelog.rs b/crates/tc2/src/release/changelog.rs
index 9ea1d54c..80e6f31d 100644
--- a/crates/tc2/src/release/changelog.rs
+++ b/crates/tc2/src/release/changelog.rs
@@ -12,7 +12,7 @@
 
 use std::path::Path;
 
-use crate::contrato::Informe;
+use crate::contrato::{Informe, Resultado};
 use crate::estado::{self, Cambio, Catalogo, Contexto, Estado, Fallo, Operacion};
 use crate::git::Git;
 
@@ -120,19 +120,31 @@ impl Operacion for PublicarChangelog {
     }
 }
 
+/// Valor de la clave `changelog=` cuando la transaccion escribio la seccion.
+pub(crate) const ESCRITO: &str = "escrito";
+
+/// Valor de la clave `changelog=` cuando la seccion ya estaba.
+const SIN_CAMBIOS: &str = "sin-cambios";
+
 /// La seccion de `tag` con `notas` y la fecha de hoy (UTC) en el
 /// `CHANGELOG.md` de la rama de estado, por la transaccion lanzada desde
-/// `dir` (sin regenerar `ROADMAP.md`). `ok` si la escribio, `sin-cambios`
-/// si ya estaba.
+/// `dir` (sin regenerar `ROADMAP.md`). El valor de la clave `changelog=`:
+/// [`ESCRITO`] si la escribio, `sin-cambios` si ya estaba; con otro
+/// resultado, `Err` con el informe de la transaccion (repetir lo rehace).
 pub(crate) fn publicar(
     g: &Git,
     dir: &Path,
     catalogo: Catalogo<'_>,
     tag: &str,
     notas: &[String],
-) -> Informe {
+) -> Result<&'static str, Informe> {
     let op = PublicarChangelog::nueva(tag, &crate::fecha::hoy(), notas);
-    estado::transaccion(&Contexto::nuevo(g, dir, catalogo, None), &op)
+    let c = estado::transaccion(&Contexto::nuevo(g, dir, catalogo, None), &op);
+    match c.resultado {
+        Resultado::Ok => Ok(ESCRITO),
+        Resultado::SinCambios => Ok(SIN_CAMBIOS),
+        _ => Err(c),
+    }
 }
 
 #[cfg(test)]
diff --git a/crates/tc2/src/release/mod.rs b/crates/tc2/src/release/mod.rs
index 2731e359..eb0da9de 100644
--- a/crates/tc2/src/release/mod.rs
+++ b/crates/tc2/src/release/mod.rs
@@ -26,7 +26,8 @@
 //!    las notas como mensaje ([`terminar::tag_sobre_merge`]).
 //!
 //! Tras el tag (paso 2 o 5), su seccion con esas notas en el `CHANGELOG.md`
-//! de la rama de estado ([`changelog::publicar`], TASK-057); si la
+//! de la rama de estado ([`changelog::publicar`], TASK-057); si la escribe,
+//! la release sale `ok` aunque el tag ya estuviera (paso 2); si la
 //! transaccion falla, sale su informe y repetir la release lo rehace.
 //!
 //! Linea: `release ok tag=vX.Y.Z commit=<c> [pr=<n>] notas=<k>
@@ -165,19 +166,19 @@ fn paso(e: &revision::Entorno<'_>, tag: &str) -> Result<Informe, Informe> {
 }
 
 /// `i` con `changelog=escrito|sin-cambios` tras poner la seccion de `tag`
-/// con `notas` en el `CHANGELOG.md` de la rama de estado; si la transaccion
-/// falla, su informe (repetir la release lo rehace por el paso 2).
+/// con `notas` en el `CHANGELOG.md` de la rama de estado; si la escribio,
+/// `i` sale `ok` (algo se escribio, aunque el tag ya estuviera); si la
+/// transaccion falla, su informe (repetir la release lo rehace por el paso 2).
 fn con_changelog(
     e: &revision::Entorno<'_>,
     p: &Path,
-    i: Informe,
+    mut i: Informe,
     tag: &str,
     notas: &[String],
 ) -> Result<Informe, Informe> {
-    let c = changelog::publicar(e.base.git, p, e.base.catalogo, tag, notas);
-    match c.resultado {
-        Resultado::Ok => Ok(i.con("changelog", "escrito")),
-        Resultado::SinCambios => Ok(i.con("changelog", "sin-cambios")),
-        _ => Err(c),
+    let v = changelog::publicar(e.base.git, p, e.base.catalogo, tag, notas)?;
+    if v == changelog::ESCRITO {
+        i.resultado = Resultado::Ok;
     }
+    Ok(i.con("changelog", v))
 }
diff --git a/crates/tc2/src/terminar/hotfix.rs b/crates/tc2/src/terminar/hotfix.rs
index a1bfbfd2..c0dc6944 100644
--- a/crates/tc2/src/terminar/hotfix.rs
+++ b/crates/tc2/src/terminar/hotfix.rs
@@ -7,7 +7,11 @@
 //!    lo hay, el merge de su PR en `main` ([`super::integrar`]).
 //! b. El tag de parche ([`distribucion::siguiente_parche`] del ultimo tag de
 //!    antes del merge, el del primer padre del merge) sobre el merge de
-//!    `main` cuyo segundo padre es la rama, con su nota como mensaje.
+//!    `main` cuyo segundo padre es la rama, con su nota como mensaje, y su
+//!    seccion con esa nota en el `CHANGELOG.md` de la rama de estado
+//!    ([`changelog::publicar`], F7-4, TASK-057; repetir no la cambia). Si
+//!    esa transaccion falla, sale su informe antes de la vuelta y repetir
+//!    rehace la etapa.
 //! c. La rama aun no esta en `origin/develop`: el merge de su PR de vuelta a
 //!    `develop` ([`super::integrar_pr`]); sin PR, lo abre y sale `esperando
 //!    vuelta=<n> tag=<t>`, con la tarea aun `en-revision`.
@@ -21,12 +25,13 @@ use crate::git;
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::terminar as txt;
 use crate::plataforma::Plataforma;
+use crate::release::changelog;
 use crate::revision;
 use crate::tarea::Tarea;
 
 /// Las claves de la linea de `finish` que deja el hotfix de la tarea `t`
-/// en la rama `rama`: `pr=` (el merge en `main`, si se hizo ahora), `tag=`
-/// y `vuelta=` (el merge en `develop`, si se hizo ahora). `Err` con el
+/// en la rama `rama`: `pr=` (el merge en `main`, si se hizo ahora), `tag=`,
+/// `changelog=` y `vuelta=` (el merge en `develop`, si se hizo ahora). `Err` con el
 /// rechazo, la espera o el fallo, con las claves que ya hubiera.
 pub(super) fn integrar(
     e: &revision::Entorno<'_>,
@@ -86,12 +91,17 @@ pub(super) fn integrar(
     };
     let tag = format!("v{tag}");
     let notas = (Some(ultimo.as_str()), merge.as_str());
-    let (ti, _) = super::tag_sobre_merge(g, principal, NOMBRE, (&tag, &merge), notas, e.esperas)
-        .map_err(|i| con(i, &claves))?;
+    let (ti, notas) =
+        super::tag_sobre_merge(g, principal, NOMBRE, (&tag, &merge), notas, e.esperas)
+            .map_err(|i| con(i, &claves))?;
     if !ti.resultado.es_exito() {
         return Err(con(ti, &claves));
     }
     claves.push(("tag", tag.clone()));
+    // La seccion del parche en el `CHANGELOG.md`, antes de la vuelta.
+    let c = changelog::publicar(g, principal, e.base.catalogo, &tag, &notas)
+        .map_err(|i| con(i, &claves))?;
+    claves.push(("changelog", c.to_owned()));
     // c. La vuelta a `develop`: sin PR, lo abre y espera.
     if !git::es_ancestro(g, principal, NOMBRE, &en_rama, &git::en_origin(DEVELOP))? {
         let (titulo, cuerpo) = (revision::titulo_pr(t), revision::cuerpo_pr(t));
diff --git a/crates/tc2/src/terminar/mod.rs b/crates/tc2/src/terminar/mod.rs
index 7ba71ef5..dfaef149 100644
--- a/crates/tc2/src/terminar/mod.rs
+++ b/crates/tc2/src/terminar/mod.rs
@@ -27,7 +27,8 @@
 //! 5. El worktree de la tarea como en `descartar` (la rama se conserva) y
 //!    `develop` del principal al dia (`develop=`).
 //!
-//! Linea: `finish ok id=TASK-NNN rama=<r> [pr=<n>] [tag=vX.Y.Z [vuelta=<n>]]
+//! Linea: `finish ok id=TASK-NNN rama=<r> [pr=<n>] [tag=vX.Y.Z
+//! changelog=<escrito|sin-cambios> [vuelta=<n>]]
 //! worktree=<...> develop=<actualizado|al-dia|no-actualizado
 //! develop-motivo=<m>>`.
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-057b/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-057b/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-057b/tarea.md                                    | 10 +++++++++-
 3 files changed, 9 insertions(+), 1 deletion(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/terminar.rs"
````

````
crates/tc2/tests/terminar.rs | 62 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 1 file changed, 62 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

