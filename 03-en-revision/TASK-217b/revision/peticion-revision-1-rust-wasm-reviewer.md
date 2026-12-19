# Peticion de revision — TASK-217b (ronda 1)

- Tarea: TASK-217b — tc2 no actua en un proyecto sin migrar (parte b de TASK-217)
- Rama revisada: feature/task-217-convivencia-de-tc2-y-taskcode-0-23-en-la
- Rama base: develop
- Commit revisado (HEAD): 2ef32f245f3b239f45b59072aa79acdfc126f919
- Fecha: 2026-12-19
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-217b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-217b/tarea.md
- tareas/03-en-revision/TASK-217b/planificacion/
- crates/tc2/src/progreso/mod.rs
- crates/tc2/tests/ciclo.rs
- crates/tc2/tests/comun/remoto.rs
- crates/tc2/tests/plugin.rs
- crates/tc2/tests/progreso.rs

## Commits a revisar (git log develop..HEAD)

````
2ef32f24 docs(TASK-217b): resultado y autorrevision
f4cd48a6 test(TASK-217b): el plugin de tc2 no declara hooks
13feed69 feat(TASK-217b): la status line de tc2 queda vacia fuera del formato 2
5d0e2d08 chore(TASK-217b): tarea en curso
bcc30c41 merge(TASK-217b): develop en feature/task-217-convivencia-de-tc2-y-taskcode-0-23-en-la para seguir con la parte
````

## Diff de tu dominio (5 fichero(s) de 5; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/progreso/mod.rs b/crates/tc2/src/progreso/mod.rs
index 7a7ee26f..e2802ce2 100644
--- a/crates/tc2/src/progreso/mod.rs
+++ b/crates/tc2/src/progreso/mod.rs
@@ -14,8 +14,10 @@
 //!   fichero `gitdir:` con `commondir`), y lee uno o pocos ficheros. Dentro
 //!   de `.taskcodetwo/worktrees/<ID>` la tarea es esa; en el principal, la
 //!   de calculo mas reciente y `+N en curso`. Con un lote en marcha, mas
-//!   ` · lote <nombre>: ...` (o solo eso, entre dos tareas). Siempre una
-//!   linea y codigo 0.
+//!   ` · lote <nombre>: ...` (o solo eso, entre dos tareas). Siempre codigo
+//!   0; la linea queda vacia en un repo cuyo `.taskcode/config.yml` no
+//!   existe o no es de formato 2 (TASK-217b: en un proyecto sin migrar solo
+//!   actua la 0.16/0.23).
 
 pub mod calculo;
 pub mod fichero;
@@ -37,6 +39,10 @@ pub const ESTADO: &str = "estado";
 /// Bytes como mucho de un fichero `.git` o `commondir`.
 const LIMITE_GIT: u64 = 4096;
 
+/// Bytes como mucho del `.taskcode/config.yml` que mira la status line (el
+/// tope de un fichero externo, [`crate::lectura::MAX_BYTES`]).
+const LIMITE_CONFIG: u64 = 1 << 20;
+
 /// Un repo encontrado sin lanzar git.
 #[derive(Debug, Clone, PartialEq, Eq)]
 pub struct Repo {
@@ -203,12 +209,31 @@ fn restante_de(
     })
 }
 
+/// Si el proyecto del repo de carpeta comun `comun` no es de `tc2`: su
+/// `.taskcode/config.yml` (en el principal, la carpeta de encima de
+/// `comun`) no existe o es de la 0.16 ([`crate::config::Motivo::Formato`]).
+/// Cualquier otro fallo (no se lee, pasa del tope, YAML roto, esquema) no lo
+/// dice: un proyecto de `tc2` con la config danada sigue con su linea.
+fn sin_formato_2(comun: &Path) -> bool {
+    let ruta = comun.join("..").join(crate::config::RUTA);
+    match crate::lectura::con_tope(&ruta, LIMITE_CONFIG) {
+        Err(e) => e.kind() == std::io::ErrorKind::NotFound,
+        Ok(Some(b)) => crate::config::leer(&String::from_utf8_lossy(&b))
+            .is_err_and(|e| e.motivo == crate::config::Motivo::Formato),
+        Ok(None) => false,
+    }
+}
+
 /// La linea de progreso para la carpeta `dir` a las `ahora`: la de la tarea
-/// y, con un lote en marcha, su tramo detras (o solo el tramo).
+/// y, con un lote en marcha, su tramo detras (o solo el tramo). Vacia si el
+/// proyecto no es de formato 2 ([`sin_formato_2`], TASK-217b).
 pub fn linea_en(dir: &Path, ahora: u64) -> String {
     let Some(repo) = buscar(dir) else {
         return linea::SIN_TAREA.to_owned();
     };
+    if sin_formato_2(&repo.comun) {
+        return String::new();
+    }
     let carpeta = fichero::carpeta(&repo.comun);
     let tarea = linea_de_tarea(&repo, &carpeta, ahora);
     let lote = lote::mas_reciente(&carpeta).map(|p| {
@@ -437,6 +462,60 @@ mod tests {
     use super::*;
     use crate::git::prueba::carpeta as dir;
 
+    /// Crea la carpeta comun `comun` (`<principal>/.git`) y el
+    /// `.taskcode/config.yml` de formato 2 del principal: un proyecto de
+    /// `tc2`, donde la status line habla (TASK-217b).
+    fn formato_2(comun: &Path) -> std::io::Result<()> {
+        std::fs::create_dir_all(comun)?;
+        let config = comun.join("..").join(crate::config::RUTA);
+        std::fs::create_dir_all(config.parent().unwrap_or(comun))?;
+        std::fs::write(config, crate::config::texto_minimo())
+    }
+
+    /// TASK-217b: la status line calla sin `.taskcode/config.yml` o con la
+    /// de la 0.16 (sin `---` o sin `formato: 2`); con la de formato 2, o con
+    /// una que falla por otra cosa (YAML roto, de un formato mas nuevo),
+    /// sigue con su linea.
+    #[test]
+    fn calla_fuera_del_formato_2() -> std::io::Result<()> {
+        let raiz = dir("progreso-busca-formato")?;
+        let principal = raiz.join("p");
+        let comun = principal.join(".git");
+        std::fs::create_dir_all(&comun)?;
+        assert_eq!(linea_en(&principal, 0), "");
+        let config = principal.join(crate::config::RUTA);
+        std::fs::create_dir_all(principal.join(".taskcode"))?;
+        for (texto, calla) in [
+            ("rama_base: develop\n", true),
+            ("---\nrama_base: develop\n", true),
+            ("---\nformato: 1\n", true),
+            ("---\nformato: 2\n", false),
+            ("---\nformato: 3\n", false),
+            ("---\nformato: [2\n", false),
+        ] {
+            std::fs::write(&config, texto)?;
+            let esperada = if calla { "" } else { linea::SIN_TAREA };
+            assert_eq!(linea_en(&principal, 0), esperada, "{texto}");
+        }
+        // Un worktree de tarea mira la config del principal.
+        std::fs::write(&config, "rama_base: develop\n")?;
+        let wt = principal
+            .join(".taskcodetwo")
+            .join("worktrees")
+            .join("TASK-001");
+        std::fs::create_dir_all(&wt)?;
+        std::fs::write(wt.join(".git"), "gitdir: ../../../.git/worktrees/TASK-001")?;
+        std::fs::create_dir_all(comun.join("worktrees").join("TASK-001"))?;
+        std::fs::write(
+            comun.join("worktrees").join("TASK-001").join("commondir"),
+            "../..",
+        )?;
+        assert_eq!(linea_en(&wt, 0), "");
+        std::fs::write(&config, crate::config::texto_minimo())?;
+        assert_eq!(linea_en(&wt, 0), linea::SIN_TAREA);
+        Ok(())
+    }
+
     /// La busqueda sin git: `.git` carpeta o fichero (`gitdir:` relativo o
     /// absoluto, con `commondir`), desde una subcarpeta; en un worktree de
     /// tarea, su ID.
@@ -548,7 +627,7 @@ mod tests {
         // tarea: el JSON que no vale da la linea de esa carpeta.
         let principal = raiz.join("p");
         let comun = principal.join(".git");
-        std::fs::create_dir_all(&comun)?;
+        formato_2(&comun)?;
         fichero::escribir(
             &fichero::carpeta(&comun),
             &fichero::tests::ejemplo("TASK-001"),
@@ -567,7 +646,7 @@ mod tests {
         let raiz = dir("progreso-busca-seguir")?;
         let principal = raiz.join("p");
         let comun = principal.join(".git");
-        std::fs::create_dir_all(&comun)?;
+        formato_2(&comun)?;
         let carpeta = fichero::carpeta(&comun);
         let p = fichero::tests::ejemplo("TASK-001");
         fichero::escribir(&carpeta, &p)?;
@@ -656,7 +735,7 @@ mod tests {
         let raiz = dir("progreso-busca-admin")?;
         let principal = raiz.join("p");
         let comun = principal.join(".git");
-        std::fs::create_dir_all(&comun)?;
+        formato_2(&comun)?;
         let carpeta = fichero::carpeta(&comun);
         let p = fichero::tests::ejemplo("TASK-001");
         fichero::escribir(&carpeta, &p)?;
@@ -696,7 +775,7 @@ mod tests {
         let raiz = dir("progreso-busca-principal")?;
         let principal = raiz.join("p");
         let comun = principal.join(".git");
-        std::fs::create_dir_all(&comun)?;
+        formato_2(&comun)?;
         let carpeta = fichero::carpeta(&comun);
         assert_eq!(linea_en(&principal, 2_000), linea::SIN_TAREA);
         let mut a = fichero::tests::ejemplo("TASK-001");
@@ -733,6 +812,14 @@ mod tests {
             .join("TASK-003");
         std::fs::create_dir_all(&wt3)?;
         std::fs::write(wt3.join(".git"), "gitdir: ../../../.git/worktrees/TASK-003")?;
+        // Con su `commondir`, como lo deja `git worktree add`: sin el, la
+        // carpeta comun seria la administrativa y no se veria la config del
+        // principal (TASK-217b).
+        std::fs::create_dir_all(comun.join("worktrees").join("TASK-003"))?;
+        std::fs::write(
+            comun.join("worktrees").join("TASK-003").join("commondir"),
+            "../..",
+        )?;
         assert_eq!(linea_en(&wt3, 1_000), linea::SIN_TAREA);
         Ok(())
     }
@@ -746,7 +833,7 @@ mod tests {
         let raiz = dir("progreso-busca-lote")?;
         let principal = raiz.join("p");
         let comun = principal.join(".git");
-        std::fs::create_dir_all(&comun)?;
+        formato_2(&comun)?;
         let carpeta = fichero::carpeta(&comun);
         let json = format!(
             "{{\"cwd\":{}}}",
@@ -775,7 +862,7 @@ mod tests {
         let raiz = dir("progreso-busca-lote-seguir")?;
         let principal = raiz.join("p");
         let comun = principal.join(".git");
-        std::fs::create_dir_all(&comun)?;
+        formato_2(&comun)?;
         let carpeta = fichero::carpeta(&comun);
         lote::escribir(&carpeta, &lote::tests::ejemplo())?;
         let vueltas = std::cell::Cell::new(0);
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-217b/tarea.md                                                     | 40 ----------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-217b/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-217b/planificacion/plan-final.md                 |  0
 tareas/02-en-curso/TASK-217b/tarea.md                                                      | 58 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 58 insertions(+), 40 deletions(-)
````

## Tests del diff (4 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/ciclo.rs" ":(literal)crates/tc2/tests/comun/remoto.rs" ":(literal)crates/tc2/tests/plugin.rs" ":(literal)crates/tc2/tests/progreso.rs"
````

````
crates/tc2/tests/ciclo.rs        |  4 +++-
 crates/tc2/tests/comun/remoto.rs |  5 +++++
 crates/tc2/tests/plugin.rs       | 34 ++++++++++++++++++++++++++++++++++
 crates/tc2/tests/progreso.rs     | 67 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++------
 4 files changed, 103 insertions(+), 7 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

