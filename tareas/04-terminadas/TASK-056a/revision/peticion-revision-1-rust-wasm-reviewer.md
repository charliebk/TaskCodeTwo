# Peticion de revision — TASK-056a (ronda 1)

- Tarea: TASK-056a — primitivas Git de tag y notas (parte a de TASK-056)
- Rama revisada: feature/task-056-f7-3-release-y-hotfix-con-tag-y-notas-de
- Rama base: develop
- Commit revisado (HEAD): ab75316fa133987c003e6d91124bf8b3219a1044
- Fecha: 2026-12-02
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-056a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-056a/tarea.md
- tareas/03-en-revision/TASK-056a/planificacion/
- crates/tc2/src/git/mod.rs
- crates/tc2/src/git/notas.rs
- crates/tc2/src/git/tag.rs
- crates/tc2/src/toma/mod.rs
- crates/tc2/tests/git_casos_limite.rs
- crates/tc2/tests/git_ciclo.rs
- crates/tc2/tests/git_push.rs

## Commits a revisar (git log develop..HEAD)

````
ab75316f docs(TASK-056a): autorrevision 4D
d37eba39 docs(TASK-056a): adenda de F1-4, sin comando hotfix y notas de release sin fichero
477e24f0 feat(TASK-056a): primitivas git ultimo_tag, notas_release y mensaje en tag_anotado
9772847c chore(TASK-056a): tarea en curso
````

## Diff de tu dominio (7 fichero(s) de 8; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/git/mod.rs b/crates/tc2/src/git/mod.rs
index 5e77df2c..31cf142b 100644
--- a/crates/tc2/src/git/mod.rs
+++ b/crates/tc2/src/git/mod.rs
@@ -13,6 +13,7 @@
 mod diff;
 pub(crate) mod estado;
 mod guardar;
+mod notas;
 #[cfg(test)]
 pub(crate) mod prueba;
 mod puerto;
@@ -27,6 +28,7 @@ pub use guardar::{
     DIRECTORIOS_SECRETO, DIRECTORIOS_SECRETO_RAIZ, EXCEPCIONES_SECRETO, PATRONES_SECRETO,
     TAMANO_MAX, guardar, guardar_todo,
 };
+pub use notas::notas_release;
 pub use puerto::{ErrorGit, Git, PREFIJO_REFS_PROPIAS, SalidaCruda, SalidaGit, Subcomando};
 pub use rama::{
     comprobar_id, comprobar_id_salvo, crear_rama_y_worktree, fechas_de_ramas, ids_con_rama,
@@ -36,7 +38,7 @@ pub use remoto::{
     ESPERAS_PUSH, FalloRemoto, actualizar_principal, actualizar_rama, clasificar_fallo_remoto,
     fetch, push,
 };
-pub use tag::tag_anotado;
+pub use tag::{tag_anotado, ultimo_tag};
 pub use worktree::{quitar_worktree, worktree_publicado};
 
 use std::path::{Component, Path, PathBuf};
diff --git a/crates/tc2/src/git/notas.rs b/crates/tc2/src/git/notas.rs
new file mode 100644
index 00000000..472f34af
--- /dev/null
+++ b/crates/tc2/src/git/notas.rs
@@ -0,0 +1,222 @@
+//! `notas-release`: una linea por PR integrado en una release (F7-3), con el
+//! filtro de la divergencia 1 del ADR F1-3.
+
+use std::path::Path;
+
+use super::{Git, Paso, Subcomando, es_ancestro, exigir};
+use crate::contrato::{Informe, Resultado};
+
+/// Las notas de una release: una linea por merge del primer padre en
+/// `desde..hasta` (o en toda la historia de `hasta` sin `desde`), del mas
+/// nuevo al mas viejo, con el formato de [`linea_de_merge`]. Se omiten los
+/// merges cuyo segundo padre ya esta contenido en `desde` (ADR F1-3,
+/// divergencia 1): la vuelta a `develop` de un hotfix ya publicado.
+pub fn notas_release(
+    git: &Git,
+    dir: &Path,
+    op: &str,
+    desde: Option<&str>,
+    hasta: &str,
+) -> Paso<Vec<String>> {
+    let valido = |r: &str| !r.is_empty() && !r.starts_with('-') && !r.contains("..");
+    if !valido(hasta) || desde.is_some_and(|d| !valido(d)) {
+        return Err(Informe::nuevo(op, Resultado::Uso).con("motivo", "argumento-invalido"));
+    }
+    let rango = desde.map_or_else(|| hasta.to_owned(), |d| format!("{d}..{hasta}"));
+    let log = exigir(
+        git,
+        dir,
+        op,
+        Subcomando::Log,
+        &[
+            "--first-parent",
+            "--merges",
+            "--format=%P%x1f%B%x1e",
+            &rango,
+            "--",
+        ],
+    )?;
+    let mut notas = Vec::new();
+    for registro in log.split('\x1e').map(str::trim).filter(|r| !r.is_empty()) {
+        let (padres, mensaje) = registro.split_once('\x1f').unwrap_or((registro, ""));
+        let segundo = padres.split_whitespace().nth(1);
+        if let (Some(d), Some(s)) = (desde, segundo)
+            && es_ancestro(git, dir, op, s, d)?
+        {
+            continue;
+        }
+        notas.push(linea_de_merge(mensaje));
+    }
+    Ok(notas)
+}
+
+/// La linea de notas de un mensaje de merge:
+/// - GitHub (`Merge pull request #N from <rama>` y el titulo en el cuerpo):
+///   `<titulo> (#N)`, o la rama si no hay cuerpo.
+/// - GitLab (`Merge branch 'x' into 'y'`, el titulo y `See merge request
+///   grupo/p!N`): `<titulo> (!N)`.
+/// - TaskCode 0.16 (`merge(<tipo>): <rama> -> <base>`): la rama.
+/// - Cualquier otro: el asunto tal cual.
+pub(crate) fn linea_de_merge(mensaje: &str) -> String {
+    let mut lineas = mensaje.lines().map(str::trim);
+    let asunto = lineas.next().unwrap_or_default();
+    let cuerpo: Vec<&str> = lineas.filter(|l| !l.is_empty()).collect();
+    let numero = |n: &str| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit());
+    if let Some((n, rama)) = asunto
+        .strip_prefix("Merge pull request #")
+        .and_then(|r| r.split_once(" from "))
+        && numero(n)
+    {
+        let titulo = cuerpo.first().copied().unwrap_or(rama);
+        return format!("{titulo} (#{n})");
+    }
+    const MR: &str = "See merge request ";
+    if asunto.starts_with("Merge branch '")
+        && let Some(n) = cuerpo
+            .iter()
+            .find_map(|l| l.strip_prefix(MR))
+            .and_then(|r| r.rsplit_once('!'))
+            .map(|(_, n)| n)
+            .filter(|n| numero(n))
+        && let Some(titulo) = cuerpo.iter().find(|l| !l.starts_with(MR))
+    {
+        return format!("{titulo} (!{n})");
+    }
+    if let Some((rama, _)) = asunto
+        .strip_prefix("merge(")
+        .and_then(|r| r.split_once("): "))
+        .and_then(|(_, r)| r.rsplit_once(" -> "))
+    {
+        return rama.to_owned();
+    }
+    asunto.to_owned()
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+    use crate::git::prueba;
+
+    /// T4: el formato reconoce GitHub (`#N`), GitLab (`!N`) y el merge de la
+    /// 0.16, y lo demas cae al asunto.
+    #[test]
+    fn linea_de_merge_de_cada_plataforma_y_respaldo() {
+        assert_eq!(
+            linea_de_merge("Merge pull request #12 from o/feature/a\n\nTASK-001 login\n"),
+            "TASK-001 login (#12)"
+        );
+        assert_eq!(
+            linea_de_merge("Merge pull request #7 from o/feature/a"),
+            "o/feature/a (#7)"
+        );
+        assert_eq!(
+            linea_de_merge(
+                "Merge branch 'feature/b' into 'develop'\n\nTASK-002 informes\n\nSee merge request grupo/p!34"
+            ),
+            "TASK-002 informes (!34)"
+        );
+        assert_eq!(
+            linea_de_merge("merge(feature): feature/task-055-resultado -> develop"),
+            "feature/task-055-resultado"
+        );
+        // Sin numero valido o sin la linea del merge request: el asunto.
+        assert_eq!(
+            linea_de_merge("Merge pull request #x from o/a\n\nTitulo"),
+            "Merge pull request #x from o/a"
+        );
+        assert_eq!(
+            linea_de_merge("Merge branch 'a' into 'b'\n\nTitulo"),
+            "Merge branch 'a' into 'b'"
+        );
+        assert_eq!(linea_de_merge("Arreglo a mano\n\ncuerpo"), "Arreglo a mano");
+    }
+
+    /// Merge `--no-ff` de `rama` en la rama actual con `mensaje`.
+    fn mergear(raiz: &Path, dir: &Path, rama: &str, mensaje: &str) -> prueba::R<()> {
+        prueba::sh(raiz, dir, &["merge", "-q", "--no-ff", "-m", mensaje, rama])?;
+        Ok(())
+    }
+
+    /// Commit en una rama nueva `rama` desde `base` que escribe `fichero`.
+    fn rama_con_commit(
+        raiz: &Path,
+        dir: &Path,
+        (rama, base): (&str, &str),
+        fichero: &str,
+    ) -> prueba::R<()> {
+        prueba::sh(raiz, dir, &["checkout", "-q", "-b", rama, base])?;
+        std::fs::write(dir.join(fichero), rama)?;
+        prueba::sh(raiz, dir, &["add", fichero])?;
+        prueba::sh(raiz, dir, &["commit", "-q", "-m", rama])?;
+        Ok(())
+    }
+
+    /// T3: la historia del PoC 3 de F1-3 (release v0.1.0, TASK-010 en
+    /// `develop`, hotfix v0.1.1 con su vuelta a `develop` y release v0.2.0).
+    /// Las notas de v0.2.0 omiten la vuelta del hotfix, ya publicada en
+    /// v0.1.1, y no repiten lo de v0.1.0; sin `desde`, todos los merges.
+    #[test]
+    fn notas_de_v0_2_0_omiten_la_vuelta_del_hotfix() -> prueba::R<()> {
+        let raiz = prueba::carpeta("git-notas")?;
+        prueba::aislar(&raiz)?;
+        prueba::sh(&raiz, &raiz, &["init", "-q", "-b", "develop", "repo"])?;
+        let r = raiz.join("repo");
+        let sh = |args: &[&str]| prueba::sh(&raiz, &r, args);
+        sh(&["commit", "-q", "--allow-empty", "-m", "inicial"])?;
+        sh(&["branch", "main"])?;
+        rama_con_commit(&raiz, &r, ("feature/a", "develop"), "a.txt")?;
+        sh(&["checkout", "-q", "develop"])?;
+        mergear(
+            &raiz,
+            &r,
+            "feature/a",
+            "Merge pull request #1 from o/feature/a\n\nTASK-008 alta",
+        )?;
+        sh(&["checkout", "-q", "main"])?;
+        mergear(
+            &raiz,
+            &r,
+            "develop",
+            "Merge pull request #2 from o/develop\n\nRelease v0.1.0",
+        )?;
+        sh(&["tag", "-a", "-m", "v0.1.0", "v0.1.0"])?;
+        rama_con_commit(&raiz, &r, ("feature/b", "develop"), "informes.txt")?;
+        sh(&["checkout", "-q", "develop"])?;
+        mergear(
+            &raiz,
+            &r,
+            "feature/b",
+            "Merge pull request #4 from o/feature/b\n\nTASK-010 informes",
+        )?;
+        rama_con_commit(&raiz, &r, ("hotfix/c", "v0.1.0"), "c.txt")?;
+        sh(&["checkout", "-q", "main"])?;
+        mergear(
+            &raiz,
+            &r,
+            "hotfix/c",
+            "Merge pull request #5 from o/hotfix/c\n\nTASK-009 hotfix",
+        )?;
+        sh(&["tag", "-a", "-m", "v0.1.1", "v0.1.1"])?;
+        sh(&["checkout", "-q", "develop"])?;
+        mergear(
+            &raiz,
+            &r,
+            "hotfix/c",
+            "Merge pull request #6 from o/hotfix/c\n\nTASK-009 vuelta",
+        )?;
+        let git = Git::nuevo().con_entorno(prueba::entorno(&raiz));
+        let notas =
+            notas_release(&git, &r, "release", Some("v0.1.1"), "develop").map_err(|i| i.linea())?;
+        assert_eq!(notas, vec!["TASK-010 informes (#4)".to_owned()]);
+        let todas = notas_release(&git, &r, "release", None, "develop").map_err(|i| i.linea())?;
+        assert_eq!(
+            todas,
+            vec![
+                "TASK-009 vuelta (#6)".to_owned(),
+                "TASK-010 informes (#4)".to_owned(),
+                "TASK-008 alta (#1)".to_owned(),
+            ]
+        );
+        Ok(())
+    }
+}
diff --git a/crates/tc2/src/git/tag.rs b/crates/tc2/src/git/tag.rs
index e4bb2101..b90e46df 100644
--- a/crates/tc2/src/git/tag.rs
+++ b/crates/tc2/src/git/tag.rs
@@ -9,23 +9,26 @@ use crate::contrato::{Informe, Resultado, corto};
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::git as txt;
 
-/// Pone `tag` sobre `referencia` y lo publica. Compara con el tag local
-/// (aunque no este publicado) y con el del remoto: en otro commit →
-/// `rechazada` sin publicar nada; en el mismo y publicado → `sin-cambios`.
+/// Pone `tag` sobre `referencia` con `mensaje` y lo publica. Compara con el
+/// tag local (aunque no este publicado) y con el del remoto: en otro commit →
+/// `rechazada` sin publicar nada; en el mismo y publicado → `sin-cambios`
+/// (el mensaje de un tag que ya existe no se compara ni se reescribe).
 pub fn tag_anotado(
     git: &Git,
     dir: &Path,
     tag: &str,
+    mensaje: &str,
     referencia: &str,
     esperas: &[Duration],
 ) -> Informe {
-    tag_paso(git, dir, tag, referencia, esperas).unwrap_or_else(|i| i)
+    tag_paso(git, dir, tag, mensaje, referencia, esperas).unwrap_or_else(|i| i)
 }
 
 fn tag_paso(
     git: &Git,
     dir: &Path,
     tag: &str,
+    mensaje: &str,
     referencia: &str,
     esperas: &[Duration],
 ) -> Paso<Informe> {
@@ -35,7 +38,7 @@ fn tag_paso(
             && !t.starts_with('-')
             && !t.chars().any(|c| c.is_whitespace() || c.is_control())
     };
-    if !valido(tag) || !valido(referencia) {
+    if !valido(tag) || !valido(referencia) || mensaje.trim().is_empty() {
         return Err(Informe::nuevo(OP, Resultado::Uso).con("motivo", "argumento-invalido"));
     }
     let Some(commit) = commit_de(git, dir, OP, referencia)? else {
@@ -72,7 +75,7 @@ fn tag_paso(
             dir,
             OP,
             Subcomando::Tag,
-            &["-a", "-m", tag, "--", tag, &commit],
+            &["-a", "-m", mensaje, "--", tag, &commit],
         )?;
     }
     if remoto.is_none() {
@@ -112,3 +115,95 @@ fn commit_remoto(git: &Git, dir: &Path, op: &str, tag: &str) -> Paso<Option<Stri
     }
     Ok(directo)
 }
+
+/// El ultimo tag (por version, `-v:refname`) de `refs/tags/` contenido en
+/// `referencia` (p. ej. `origin/main`), por su nombre corto, o `None` sin
+/// tags. `referencia` tiene que existir: quien llama lo comprueba antes.
+pub fn ultimo_tag(git: &Git, dir: &Path, op: &str, referencia: &str) -> Paso<Option<String>> {
+    let tags = exigir(
+        git,
+        dir,
+        op,
+        Subcomando::ForEachRef,
+        &[
+            "--merged",
+            referencia,
+            "--sort=-v:refname",
+            "--count=1",
+            "--format=%(refname:strip=2)",
+            "refs/tags/",
+        ],
+    )?;
+    Ok(tags
+        .lines()
+        .map(str::trim)
+        .find(|t| !t.is_empty())
+        .map(str::to_owned))
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+    use crate::git::prueba;
+
+    /// T1: el ultimo tag es el de mayor version (no el mas reciente ni el
+    /// mayor por orden de texto) contenido en la referencia; un tag fuera de
+    /// ella no cuenta, y sin tags, `None`.
+    #[test]
+    fn ultimo_tag_por_version_y_contenido_en_la_referencia() -> prueba::R<()> {
+        let raiz = prueba::carpeta("git-ultimo-tag")?;
+        prueba::aislar(&raiz)?;
+        prueba::sh(&raiz, &raiz, &["init", "-q", "-b", "main", "repo"])?;
+        let r = raiz.join("repo");
+        let sh = |args: &[&str]| prueba::sh(&raiz, &r, args);
+        let git = Git::nuevo().con_entorno(prueba::entorno(&raiz));
+        sh(&["commit", "-q", "--allow-empty", "-m", "inicial"])?;
+        assert_eq!(
+            ultimo_tag(&git, &r, "start", "main").map_err(|i| i.linea())?,
+            None
+        );
+        for v in ["v0.1.0", "v0.10.0", "v0.9.0"] {
+            sh(&["commit", "-q", "--allow-empty", "-m", v])?;
+            sh(&["tag", "-a", "-m", v, v])?;
+        }
+        sh(&["checkout", "-q", "-b", "fuera"])?;
+        sh(&["commit", "-q", "--allow-empty", "-m", "fuera"])?;
+        sh(&["tag", "-a", "-m", "v9.9.9", "v9.9.9"])?;
+        assert_eq!(
+            ultimo_tag(&git, &r, "start", "main").map_err(|i| i.linea())?,
+            Some("v0.10.0".to_owned())
+        );
+        Ok(())
+    }
+
+    /// T5: el tag anotado lleva el mensaje pedido, no su nombre; repetirlo
+    /// sobre el mismo commit con otro mensaje da `sin-cambios` y no lo
+    /// reescribe.
+    #[test]
+    fn tag_anotado_lleva_el_mensaje_y_repetir_da_sin_cambios() -> prueba::R<()> {
+        let raiz = prueba::carpeta("git-tag-mensaje")?;
+        prueba::aislar(&raiz)?;
+        prueba::sh(&raiz, &raiz, &["init", "-q", "--bare", "remoto.git"])?;
+        prueba::sh(&raiz, &raiz, &["clone", "-q", "remoto.git", "clon"])?;
+        let clon = raiz.join("clon");
+        prueba::sh(
+            &raiz,
+            &clon,
+            &["commit", "-q", "--allow-empty", "-m", "uno"],
+        )?;
+        prueba::sh(&raiz, &clon, &["push", "-q", "origin", "HEAD:develop"])?;
+        let git = Git::nuevo().con_entorno(prueba::entorno(&raiz));
+        let esperas = [Duration::ZERO; 2];
+        let notas = "TASK-010 informes (#4)\nTASK-011 export (#5)";
+        let i = tag_anotado(&git, &clon, "v0.2.0", notas, "HEAD", &esperas);
+        assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
+        let contenido =
+            |dir: &Path| prueba::sh(&raiz, dir, &["tag", "-l", "--format=%(contents)", "v0.2.0"]);
+        assert_eq!(contenido(&clon)?, notas);
+        let i = tag_anotado(&git, &clon, "v0.2.0", "otro mensaje", "HEAD", &esperas);
+        assert_eq!(i.resultado, Resultado::SinCambios, "{}", i.linea());
+        assert_eq!(contenido(&clon)?, notas);
+        assert_eq!(contenido(&raiz.join("remoto.git"))?, notas);
+        Ok(())
+    }
+}
diff --git a/crates/tc2/src/toma/mod.rs b/crates/tc2/src/toma/mod.rs
index 4ef79de9..977fed5e 100644
--- a/crates/tc2/src/toma/mod.rs
+++ b/crates/tc2/src/toma/mod.rs
@@ -35,7 +35,7 @@ use std::path::Path;
 
 use crate::contrato::{Informe, Resultado};
 use crate::estado::{self, Catalogo, Estado, Fallo, Operacion, como_orden, con_arreglo};
-use crate::git::{self, Git, Subcomando};
+use crate::git::{self, Git};
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::toma as txt;
 use crate::identidad::Quien;
@@ -265,25 +265,8 @@ fn base_de(
         // `validar-base` lo rechaza con su motivo.
         return Ok(MAIN.to_owned());
     }
-    let tags = git::exigir(
-        g,
-        principal,
-        NOMBRE,
-        Subcomando::ForEachRef,
-        &[
-            "--merged",
-            MAIN,
-            "--sort=-v:refname",
-            "--count=1",
-            "--format=%(refname)",
-            "refs/tags/",
-        ],
-    )?;
-    Ok(tags
-        .lines()
-        .map(str::trim)
-        .find(|t| !t.is_empty())
-        .map_or_else(|| MAIN.to_owned(), str::to_owned))
+    Ok(git::ultimo_tag(g, principal, NOMBRE, MAIN)?
+        .map_or_else(|| MAIN.to_owned(), |t| format!("refs/tags/{t}")))
 }
 
 /// La carpeta `.taskcodetwo/worktrees/TASK-NNN` no existe o es el worktree
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-056a/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-056a/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-056a/tarea.md                                    | 10 +++++++++-
 3 files changed, 9 insertions(+), 1 deletion(-)
````

## Tests del diff (3 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/git_casos_limite.rs" ":(literal)crates/tc2/tests/git_ciclo.rs" ":(literal)crates/tc2/tests/git_push.rs"
````

````
crates/tc2/tests/git_casos_limite.rs | 9 ++++++++-
 crates/tc2/tests/git_ciclo.rs        | 2 +-
 crates/tc2/tests/git_push.rs         | 6 +++---
 3 files changed, 12 insertions(+), 5 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `mergear` (crates/tc2/src/git/notas.rs:135) ~ `merge_pr` (crates/tc2/src/plataforma/github.rs:705), `merge_pr` (crates/tc2/src/plataforma/gitlab.rs:826), `merge_pr` (crates/tc2/src/plataforma/mod.rs:466) y 3 mas
- `rama_con_commit` (crates/tc2/src/git/notas.rs:141) ~ `rama_con_commit` (crates/tc2/tests/plataforma_e2e.rs:101)

