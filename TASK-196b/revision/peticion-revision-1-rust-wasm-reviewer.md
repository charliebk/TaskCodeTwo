# Peticion de revision — TASK-196b (ronda 1)

- Tarea: TASK-196b — token, secreto y lote E2E real (parte b de TASK-196)
- Rama revisada: feature/task-196-revision-ia-sin-api-de-pago-subagente-o
- Rama base: develop
- Commit revisado (HEAD): 33cc939e93a6429b9962d1864bcea88a187dc151
- Fecha: 2026-12-15
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-196b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-196b/tarea.md
- tareas/03-en-revision/TASK-196b/planificacion/
- crates/tc2/src/plataforma/entorno_git.rs
- crates/tc2/tests/agente_git/equipo.rs
- crates/tc2/tests/agente_git/mod.rs
- crates/tc2/tests/git_push.rs
- crates/tc2/tests/lote.rs
- crates/tc2/tests/plataforma_e2e.rs

## Commits a revisar (git log develop..HEAD)

````
33cc939e chore(TASK-196b): resultado del lote real y autorrevision
3dc82dfb test(TASK-196b): el worktree del lote real es relativo al clon
d7a20f80 fix(TASK-196b): el agente vacia las cabeceras previas antes de su token
3e83a0c8 test(TASK-196b): lote_real_contra_github con la CI y la revision IA reales
234e97ce Merge branch 'develop' into feature/task-196-revision-ia-sin-api-de-pago-subagente-o
b55c45f6 chore(TASK-196b): progreso, humo bloqueado por el plugin privado
e87310c0 test(TASK-196b): el doble de lote filtra el origen del check como GitHub
e6b19dee chore(TASK-196b): tarea en curso
d9c80d98 merge(TASK-196b): develop en feature/task-196-revision-ia-sin-api-de-pago-subagente-o para seguir con la parte
````

## Diff de tu dominio (6 fichero(s) de 6; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/plataforma/entorno_git.rs b/crates/tc2/src/plataforma/entorno_git.rs
index a7fc826e..5e89018b 100644
--- a/crates/tc2/src/plataforma/entorno_git.rs
+++ b/crates/tc2/src/plataforma/entorno_git.rs
@@ -6,7 +6,11 @@
 //! `GIT_CONFIG_COUNT`, `GIT_CONFIG_KEY_<n>` y `GIT_CONFIG_VALUE_<n>` (config
 //! de ambito «command», Git >= 2.31) se define
 //! `http.<url>.extraheader = Authorization: Basic <base64(usuario:token)>`,
-//! limitado a la URL del remoto, y, si se da, el autor y committer con
+//! limitado a la URL del remoto, precedida de un valor vacio que vacia la
+//! lista de cabeceras de git (TASK-196b: si el clon ya trae otra, como la
+//! que deja `actions/checkout` en `.git/config` o la de quien lanza, git
+//! mandaria dos `Authorization` y GitHub responde 400), y, si se da, el
+//! autor y committer con
 //! `GIT_AUTHOR_*`/`GIT_COMMITTER_*`. Ni el registro del puerto `Git` ni los
 //! argumentos de los hijos de git (`git-remote-https`) lo ven.
 //!
@@ -70,10 +74,11 @@ fn usuario(p: Proveedor) -> &'static str {
 /// `https://github.com/`; la cabecera solo va a las URL que empiezan asi)
 /// con `token` y, si se da, firme como `autor` (`review` solo empuja: sin
 /// autor, los commits siguen con la identidad local). La cabecera es un
-/// lote de una entrada de `GIT_CONFIG_*` numerado desde 0:
+/// lote de dos entradas de `GIT_CONFIG_*` numerado desde 0 (la vacia que
+/// borra las cabeceras previas y la del token):
 /// [`crate::git::Git::con_entorno`] lo renumera tras las entradas que
-/// ya tengan el puerto y el proceso, sin pisarlas. Pasadas a otro `Command`
-/// a mano, ocupan la entrada 0.
+/// ya tengan el puerto y el proceso, sin pisarlas, y git las lee despues.
+/// Pasadas a otro `Command` a mano, ocupan las entradas 0 y 1.
 pub fn entorno_git(
     proveedor: Proveedor,
     url_remoto: &str,
@@ -82,11 +87,14 @@ pub fn entorno_git(
 ) -> Vec<(OsString, OsString)> {
     let basica = STANDARD.encode(format!("{}:{}", usuario(proveedor), token.exponer()));
     let par = |k: &str, v: String| (OsString::from(k), OsString::from(v));
+    let clave = format!("http.{url_remoto}.extraheader");
     let mut v = vec![
-        par("GIT_CONFIG_COUNT", "1".to_owned()),
-        par("GIT_CONFIG_KEY_0", format!("http.{url_remoto}.extraheader")),
+        par("GIT_CONFIG_COUNT", "2".to_owned()),
+        par("GIT_CONFIG_KEY_0", clave.clone()),
+        par("GIT_CONFIG_VALUE_0", String::new()),
+        par("GIT_CONFIG_KEY_1", clave),
         par(
-            "GIT_CONFIG_VALUE_0",
+            "GIT_CONFIG_VALUE_1",
             format!("Authorization: Basic {basica}"),
         ),
     ];
@@ -152,12 +160,15 @@ mod tests {
         for (p, basica) in casos {
             let url = "https://forja.example/o/r.git";
             let v = p.entorno_push(url).unwrap_or_default();
-            assert_eq!(
-                valor(&v, "GIT_CONFIG_KEY_0"),
-                Some("http.https://forja.example/o/r.git.extraheader")
-            );
+            // TASK-196b: primero el valor vacio que borra las cabeceras que
+            // ya traiga el clon, despues la del token, con la misma clave.
+            let clave = Some("http.https://forja.example/o/r.git.extraheader");
+            assert_eq!(valor(&v, "GIT_CONFIG_COUNT"), Some("2"));
+            assert_eq!(valor(&v, "GIT_CONFIG_KEY_0"), clave);
+            assert_eq!(valor(&v, "GIT_CONFIG_VALUE_0"), Some(""));
+            assert_eq!(valor(&v, "GIT_CONFIG_KEY_1"), clave);
             let esperado = format!("Authorization: Basic {}", STANDARD.encode(basica));
-            assert_eq!(valor(&v, "GIT_CONFIG_VALUE_0"), Some(esperado.as_str()));
+            assert_eq!(valor(&v, "GIT_CONFIG_VALUE_1"), Some(esperado.as_str()));
             assert_eq!(valor(&v, "GIT_AUTHOR_NAME"), None);
             for mala in [
                 "git@forja.example:o/r.git",
````

## Excluido del diff (10 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-196b/tarea.md                                                                        | 46 ----------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-196b/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-196b/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-196b/planificacion/brainstorm/peticion-brainstorm-testing-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-196b/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-196b/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-196b/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-196b/planificacion/brainstorm/salida-brainstorm-testing-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-196b/planificacion/plan-final.md                                    |  0
 tareas/02-en-curso/TASK-196b/tarea.md                                                                         | 82 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 10 files changed, 82 insertions(+), 46 deletions(-)
````

## Tests del diff (5 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/agente_git/equipo.rs" ":(literal)crates/tc2/tests/agente_git/mod.rs" ":(literal)crates/tc2/tests/git_push.rs" ":(literal)crates/tc2/tests/lote.rs" ":(literal)crates/tc2/tests/plataforma_e2e.rs"
````

````
crates/tc2/tests/agente_git/equipo.rs |  15 ++----------
 crates/tc2/tests/agente_git/mod.rs    |  19 ++++++++++++++-
 crates/tc2/tests/git_push.rs          |  67 ++++++++++++++++++++++++++++++++++++++++++++++++++++
 crates/tc2/tests/lote.rs              |   9 ++++++-
 crates/tc2/tests/plataforma_e2e.rs    | 201 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 5 files changed, 296 insertions(+), 15 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

