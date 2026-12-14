# Peticion de revision — TASK-189 (ronda 3)

- Tarea: TASK-189 — Hooks del proyecto en tc2 guardar y en los push de codigo
- Rama revisada: feature/task-189-hooks-del-proyecto-en-tc2-guardar-y-en-l
- Rama base: develop
- Commit revisado (HEAD): 21337df63a9e673ac601070704af838dfbf8f312
- Fecha: 2026-12-14
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-189 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 43fabaca54c7164bc83c3b0f51101cd23fc915a2 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (7 hallazgo(s)))

## Instrucciones para el agente revisor (verificacion acotada)

Eres un revisor INDEPENDIENTE del agente que implemento. La rama ya paso una
revision completa: esta ronda verifica las correcciones de la ronda anterior,
no vuelve a revisar la rama entera ni los MENORES de la ronda anterior (tu
tabla solo trae CRITICOS e IMPORTANTES). Haz esto, y nada mas:

1. Comprueba, uno por uno, que cada hallazgo pendiente de tu tabla de abajo
   queda resuelto por el diff de esta ronda (los marcados `corregido` tambien:
   verificalo, no lo des por bueno). Para un CRITICO o IMPORTANTE, reproduce el
   fallo original y comprueba que ya no ocurre; puedes leer el repo entero si la
   causa no esta en el diff.
2. Ejecuta la suite (o el comando de verificacion del proyecto) sobre el commit
   revisado y di el resultado: verificar sin ejecutar no vale. Si esta peticion
   ya trae la verificacion de la ronda en verde para ese mismo commit, no la
   repitas: cita ese resultado y corre solo los tests de lo que verificas.
3. Busca en el diff de esta ronda el fallo que la correccion abre: es justo
   donde se cuelan los fallos nuevos. Si encuentras uno, construye el caso que
   lo rompe antes de reportarlo.

Solo abre un hallazgo NUEVO si es CRITICO o si lo introduce la propia correccion
(algo que el diff de esta ronda rompe). Lo demas que veas fuera de eso va como
nota al final del informe, no en la tabla: no abre otra ronda.

Clasifica cada hallazgo como
CRITICO (perdida de datos, corrupcion de estado, el comando hace lo
contrario de lo que dice), IMPORTANTE (comportamiento incorrecto en un
caso real, no de borde) o MENOR (todo lo demas). Un "sin hallazgos"
explicito tambien vale; inventar hallazgos, no. En la tabla, cada hallazgo pendiente que ya este
resuelto va como `corregido`; el que no, `abierto`. Vuelca tu salida en el
informe de esta ronda (informe-revision-3-code-quality-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-189/tarea.md
- tareas/03-en-revision/TASK-189/planificacion/
- crates/tc2/src/git/puerto.rs
- crates/tc2/src/git/remoto.rs
- crates/tc2/tests/git_push.rs
- docs/adr/F1-8-seguridad-modelo-de-amenazas.md

## Hallazgos de la ronda 2 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 2 hallazgo(s) MENOR de la ronda 2 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/git/remoto.rs:297 (intento_push) | informe-revision-2-code-quality-reviewer.md |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/tests/git_push.rs (bloque actualizar_rama) | informe-revision-2-code-quality-reviewer.md |

## Commits a revisar (git log 43fabaca54c7164bc83c3b0f51101cd23fc915a2..HEAD)

````
21337df6 chore(TASK-189): autorrevision ronda 3
dc273512 fix(TASK-189): ronda 2, pre-push fallido por la traza trace2 de git
f03968b3 chore(TASK-189): peticion de revision ronda 2
````

## Diff desde la ronda anterior (git diff 43fabaca54c7164bc83c3b0f51101cd23fc915a2..HEAD)

````diff
diff --git a/crates/tc2/src/git/puerto.rs b/crates/tc2/src/git/puerto.rs
index 50183125..ea7c4f0a 100644
--- a/crates/tc2/src/git/puerto.rs
+++ b/crates/tc2/src/git/puerto.rs
@@ -12,6 +12,7 @@ use std::io::Write as _;
 use std::path::Path;
 use std::process::{Command, Stdio};
 use std::sync::OnceLock;
+use std::sync::atomic::{AtomicU64, Ordering};
 
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::git as txt;
@@ -427,11 +428,6 @@ impl Git {
     /// y de operaciones (estado, aprobaciones, worktrees, fetch, tags)
     /// siguen sin hooks (F9-5). Un puerto [`Git::derivado`] (entorno del
     /// agente, con su token) no los ejecuta nunca.
-    /// Si `commit` y `push` corren ahora con los hooks del proyecto.
-    pub(crate) fn con_hooks(&self) -> bool {
-        self.hooks.get()
-    }
-
     pub(crate) fn hooks_de_la_persona(&self) -> HooksDeLaPersona<'_> {
         let antes = self.hooks.replace(!self.de_agente);
         HooksDeLaPersona { git: self, antes }
@@ -668,6 +664,40 @@ impl Git {
         cmd
     }
 
+    /// Como [`Git::ejecutar`] con `push`, y ademas el codigo con el que
+    /// salio el pre-push del proyecto si corrio y fallo (TASK-189). Solo con
+    /// [`Git::hooks_de_la_persona`]: git lo deja en su traza trace2
+    /// (`child_start` con `hook_name` y su `child_exit`), que se escribe en
+    /// una carpeta propia recien creada y se borra despues. Sin hooks, o si
+    /// esa carpeta no se puede crear, `None`.
+    pub(crate) fn push_con_traza(
+        &self,
+        dir: &Path,
+        args: &[&str],
+    ) -> Result<(SalidaGit, Option<i64>), ErrorGit> {
+        comprobar_argumentos(Subcomando::Push, args)?;
+        let mut cmd = self.comando(dir, Subcomando::Push, args, None);
+        static N: AtomicU64 = AtomicU64::new(0);
+        let carpeta = std::env::temp_dir().join(format!(
+            "tc2-traza-push-{}-{}",
+            std::process::id(),
+            N.fetch_add(1, Ordering::Relaxed)
+        ));
+        // `create_dir` falla si ya existe: nadie mas puede haber dejado alli
+        // un enlace hacia otro fichero.
+        let traza = (self.hooks.get() && std::fs::create_dir(&carpeta).is_ok())
+            .then(|| carpeta.join("traza.json"));
+        if let Some(t) = &traza {
+            cmd.env("GIT_TRACE2_EVENT", t);
+        }
+        let s = salida(cmd.output());
+        let hook = traza
+            .and_then(|t| std::fs::read_to_string(t).ok())
+            .and_then(|t| pre_push_fallido(&t));
+        let _ = std::fs::remove_dir_all(&carpeta);
+        Ok((s?, hook))
+    }
+
     fn lanzar(
         &self,
         dir: &Path,
@@ -680,6 +710,24 @@ impl Git {
     }
 }
 
+/// El codigo distinto de 0 del pre-push en una traza trace2 de git (un
+/// evento JSON por linea), o `None` si no corrio o salio bien.
+fn pre_push_fallido(traza: &str) -> Option<i64> {
+    let eventos: Vec<serde_json::Value> = traza
+        .lines()
+        .filter_map(|l| serde_json::from_str(l).ok())
+        .collect();
+    let id = eventos
+        .iter()
+        .find(|e| e["event"] == "child_start" && e["hook_name"] == "pre-push")?["child_id"]
+        .as_i64()?;
+    let codigo = eventos
+        .iter()
+        .find(|e| e["event"] == "child_exit" && e["child_id"].as_i64() == Some(id))?["code"]
+        .as_i64()?;
+    (codigo != 0).then_some(codigo)
+}
+
 /// La [`SalidaGit`] de un proceso terminado: codigo (`-1` si lo mato una
 /// senal), stdout y stderr en UTF-8 con perdida. Si no llego a lanzarse,
 /// [`ErrorGit::Lanzar`].
diff --git a/crates/tc2/src/git/remoto.rs b/crates/tc2/src/git/remoto.rs
index 7acefe5b..5e29c99f 100644
--- a/crates/tc2/src/git/remoto.rs
+++ b/crates/tc2/src/git/remoto.rs
@@ -6,7 +6,7 @@ use std::time::Duration;
 
 use super::{
     Git, Paso, REMOTO, SalidaGit, Subcomando, commit_de, correr, entradas_status, es_ancestro,
-    es_protegida, exigir, git_fallo, localizar_principal, rama_actual,
+    es_protegida, exigir, git_fallo, lanzado, localizar_principal, rama_actual,
 };
 use crate::contrato::{Informe, Resultado, corto};
 use crate::i18n::catalogo::git as txt;
@@ -266,12 +266,10 @@ enum Intento {
 }
 
 fn intento_push(git: &Git, dir: &Path, op: &str, refspec: &str) -> Paso<Intento> {
-    let s = correr(
-        git,
-        dir,
+    let (s, hook) = lanzado(
         op,
         Subcomando::Push,
-        &["--porcelain", REMOTO, refspec],
+        git.push_con_traza(dir, &["--porcelain", REMOTO, refspec]),
     )?;
     // Linea de porcelana: `<flag>\t<origen>:<destino>\t<resumen>`.
     let linea = s
@@ -281,6 +279,11 @@ fn intento_push(git: &Git, dir: &Path, op: &str, refspec: &str) -> Paso<Intento>
     let flag = linea.and_then(|l| l.chars().next());
     let resumen = linea.and_then(|l| l.split('\t').nth(2)).unwrap_or("");
     Ok(match flag {
+        // Con los hooks de la persona (TASK-189), el pre-push del proyecto
+        // salio con error (segun la traza de git, no el texto del hook):
+        // el push se paro antes de enviar nada. No es falta de red: no se
+        // reintenta (correria el hook otra vez).
+        _ if hook.is_some() => Intento::Fallo(s.primera_linea_error(), Some(MOTIVO_HOOK_LOCAL)),
         Some('=') if s.exito() => Intento::AlDia,
         Some(' ' | '*') if s.exito() => Intento::Publicado,
         Some('!') if resumen.starts_with("[rejected]") => Intento::NoFastForward,
@@ -290,16 +293,6 @@ fn intento_push(git: &Git, dir: &Path, op: &str, refspec: &str) -> Paso<Intento>
         _ if resumen.starts_with("[remote rejected]") => {
             Intento::Fallo(resumen.to_owned(), Some("remoto-rechaza"))
         }
-        // Con los hooks de la persona (TASK-189), un pre-push que sale con
-        // error para el push antes de la red: sin linea de porcelana ni
-        // `fatal:` de git. No es falta de red: no se reintenta (correria el
-        // hook otra vez).
-        None if git.con_hooks()
-            && s.stderr.contains("failed to push some refs")
-            && !s.stderr.contains("fatal:") =>
-        {
-            Intento::Fallo(s.primera_linea_error(), Some(MOTIVO_HOOK_LOCAL))
-        }
         _ => {
             let detalle = if resumen.is_empty() {
                 s.primera_linea_error()
diff --git a/docs/adr/F1-8-seguridad-modelo-de-amenazas.md b/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
index 74ab985f..1fe9de1a 100644
--- a/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
+++ b/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
@@ -1021,7 +1021,9 @@ Límites, para no reabrir F9-5:
 - Un hook que falla hace fallar `guardar` o el push, como en el git de la
   persona. Un pre-push que falla da `denegada motivo=hook-local`, una sola
   vez: no se toma por falta de red ni se reintenta (el hook correría otra
-  vez).
+  vez). Se sabe por la traza trace2 de git (`GIT_TRACE2_EVENT`, en una
+  carpeta propia recién creada que se borra después: el `child_exit` del
+  hook `pre-push`), no por el texto que escriba el hook.
 
 Tests: `git::puerto::tests::los_hooks_de_la_persona_solo_en_commit_y_push` y
 `tests/git_push.rs::guardar_y_push_corren_los_hooks_del_proyecto`;
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 43fabaca54c7164bc83c3b0f51101cd23fc915a2..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/03-en-revision/TASK-189/revision/informe-revision-1-code-quality-reviewer.md  |  94 ++++++++++++++++++++++++++++++++++----
 tareas/03-en-revision/TASK-189/revision/informe-revision-1-rust-wasm-reviewer.md     |  46 +++++++++++++++----
 tareas/03-en-revision/TASK-189/revision/informe-revision-2-code-quality-reviewer.md  |  28 ++++++++++++
 tareas/03-en-revision/TASK-189/revision/informe-revision-2-rust-wasm-reviewer.md     |  28 ++++++++++++
 tareas/03-en-revision/TASK-189/revision/peticion-revision-2-code-quality-reviewer.md | 263 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-189/revision/peticion-revision-2-rust-wasm-reviewer.md    | 262 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-189/tarea.md                                              |  13 +++++-
 7 files changed, 714 insertions(+), 20 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff 43fabaca54c7164bc83c3b0f51101cd23fc915a2..HEAD -- ":(literal)crates/tc2/tests/git_push.rs"
````

````
crates/tc2/tests/git_push.rs | 4 +++-
 1 file changed, 3 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

