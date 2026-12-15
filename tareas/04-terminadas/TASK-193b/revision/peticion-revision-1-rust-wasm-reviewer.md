# Peticion de revision — TASK-193b (ronda 1)

- Tarea: TASK-193b — release, cli.lock por PR e instalacion real (parte b de TASK-193)
- Rama revisada: feature/task-193-plugin-instalable-desde-el-marketplace-n
- Rama base: develop
- Commit revisado (HEAD): 402fca56b4b0d381f0a6fb5584f07b521e4ab9cf
- Fecha: 2026-12-15
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-193b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-193b/tarea.md
- tareas/03-en-revision/TASK-193b/planificacion/
- Cargo.toml
- crates/distribucion/src/lib.rs
- crates/tc2/tests/actualizar_cli.rs
- crates/tc2/tests/plugin.rs
- xtask/src/lanzadores.rs

## Commits a revisar (git log develop..HEAD)

````
402fca56 chore(TASK-193b): criterios y autorrevision
05b8d3a9 fix(TASK-193b): url https en el marketplace y evidencia de la instalacion real
9e0865a7 feat(TASK-193b): plugin/cli.lock de v0.1.0-rc.1 y su test en xtask
181c8654 fix(TASK-193b): los instaladores aceptan el binario con la version completa de una rc
07b2e7bb feat(TASK-193b): version 0.1.0-rc.1, tag con sufijo en la version es prerelease y orden de release del plugin
1f56b371 chore(TASK-193b): tarea en curso
22592158 merge(TASK-193b): develop en feature/task-193-plugin-instalable-desde-el-marketplace-n para seguir con la parte
````

## Diff de tu dominio (5 fichero(s) de 11; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/Cargo.toml b/Cargo.toml
index ae970159..f19b994d 100644
--- a/Cargo.toml
+++ b/Cargo.toml
@@ -5,7 +5,7 @@ resolver = "3"
 members = ["crates/distribucion", "crates/tc2", "xtask"]
 
 [workspace.package]
-version = "0.0.0"
+version = "0.1.0-rc.1"
 edition = "2024"
 rust-version = "1.100"
 license = "MIT"
diff --git a/crates/distribucion/src/lib.rs b/crates/distribucion/src/lib.rs
index 35d7d4ed..2b537581 100644
--- a/crates/distribucion/src/lib.rs
+++ b/crates/distribucion/src/lib.rs
@@ -348,7 +348,9 @@ pub enum Clase {
 
 /// El tag tiene que ser `v<version>` (estable) o `v<version>-<sufijo>`
 /// (prerelease), con `<version>` la del workspace: asi el `tc2 --version` del
-/// binario publicado coincide con el tag.
+/// binario publicado coincide con el tag. Si la version del workspace ya
+/// lleva sufijo (`0.1.0-rc.1`), `v<version>` es una prerelease (TASK-193b):
+/// el binario dice la rc y su cache del lanzador no se mezcla con la estable.
 pub fn clase_de_tag(tag: &str, version: &str) -> Result<Clase, String> {
     let error = || format!("el tag «{tag}» no es v{version} ni v{version}-<sufijo>");
     let resto = tag
@@ -356,7 +358,11 @@ pub fn clase_de_tag(tag: &str, version: &str) -> Result<Clase, String> {
         .and_then(|r| r.strip_prefix(version))
         .ok_or_else(error)?;
     if resto.is_empty() {
-        return Ok(Clase::Estable);
+        return Ok(if version.contains('-') {
+            Clase::Prerelease
+        } else {
+            Clase::Estable
+        });
     }
     match resto.strip_prefix('-') {
         Some(sufijo) if sufijo_valido(sufijo) => Ok(Clase::Prerelease),
@@ -619,6 +625,12 @@ mod tests {
             clase_de_tag("v0.0.0-prueba.1", "0.0.0"),
             Ok(Clase::Prerelease)
         );
+        // Version del workspace con sufijo: su propio tag es prerelease.
+        assert_eq!(
+            clase_de_tag("v0.1.0-rc.1", "0.1.0-rc.1"),
+            Ok(Clase::Prerelease)
+        );
+        assert!(clase_de_tag("v0.1.0", "0.1.0-rc.1").is_err());
         for malo in [
             "v0.0.1",
             "0.0.0",
diff --git a/xtask/src/lanzadores.rs b/xtask/src/lanzadores.rs
index f195016f..6e06e285 100644
--- a/xtask/src/lanzadores.rs
+++ b/xtask/src/lanzadores.rs
@@ -302,6 +302,39 @@ fn el_cr_de_un_cli_lock_con_crlf_no_entra_en_los_valores() {
     assert_eq!(ps1, Ok(esperado), "{PS1}");
 }
 
+/// El `plugin/cli.lock` del repo (TASK-193b) es el de la release de la
+/// version del workspace, leido por los dos lanzadores: misma version, la
+/// base de `v<version>`, el protocolo de `distribucion` y un fichero por
+/// target. Lo genera `cargo xtask cli-lock` desde el `SHA256SUMS` publicado
+/// (docs/distribucion/releases.md); subir la version sin regenerarlo falla
+/// aqui.
+#[test]
+fn el_cli_lock_del_plugin_es_el_de_la_version_del_workspace() {
+    let version = env!("CARGO_PKG_VERSION");
+    let base = format!("https://github.com/charliebk/TaskCodeTwo/releases/download/v{version}/");
+    let (sh, ps1) = leer_lock_con_los_dos(&leer_del_repo("plugin/cli.lock"));
+    for (lanzador, leido) in [(SH, sh), (PS1, ps1)] {
+        let leido = leido.unwrap_or_else(|e| panic!("{lanzador}: {e}"));
+        let lineas: Vec<&str> = leido.lines().collect();
+        assert_eq!(lineas.len(), TARGETS.len(), "{lanzador}: {leido}");
+        for (linea, t) in lineas.iter().zip(TARGETS) {
+            let campos: Vec<&str> = linea.split('|').collect();
+            assert_eq!(
+                campos[..5],
+                [
+                    "1",
+                    version,
+                    &format!("{PROTOCOLO}-{PROTOCOLO}"),
+                    &base,
+                    &t.fichero(version),
+                ],
+                "{lanzador}: {linea}"
+            );
+            assert_eq!(campos[5].len(), 64, "{lanzador}: {linea}");
+        }
+    }
+}
+
 /// La regla de version de los dos lanzadores es la de
 /// `distribucion::version_valida`, caso a caso (incluidos los que sacarian
 /// la ruta de la cache).
````

## Excluido del diff (9 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
Cargo.lock                                                                                                    |  6 +++---
 plugin/cli.lock                                                                                               | 13 +++++++++++++
 tareas/{01-en-diseno => 02-en-curso}/TASK-193b/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-193b/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-193b/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-193b/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-193b/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-193b/planificacion/plan-final.md                                    |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-193b/tarea.md                                                       | 21 ++++++++++++++-------
 9 files changed, 30 insertions(+), 10 deletions(-)
````

## Tests del diff (2 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/actualizar_cli.rs" ":(literal)crates/tc2/tests/plugin.rs"
````

````
crates/tc2/tests/actualizar_cli.rs | 4 +++-
 crates/tc2/tests/plugin.rs         | 7 ++++++-
 2 files changed, 9 insertions(+), 2 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

