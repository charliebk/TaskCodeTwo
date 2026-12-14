# Peticion de revision — TASK-189 (ronda 4)

- Tarea: TASK-189 — Hooks del proyecto en tc2 guardar y en los push de codigo
- Rama revisada: feature/task-189-hooks-del-proyecto-en-tc2-guardar-y-en-l
- Rama base: develop
- Commit revisado (HEAD): 4e0dc5eff3c2f47160b6451327ba5768735372d6
- Fecha: 2026-12-14
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-189 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 21337df63a9e673ac601070704af838dfbf8f312 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (6 hallazgo(s)))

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
informe de esta ronda (informe-revision-4-code-quality-reviewer.md), sin borrar la peticion.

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

## Hallazgos de la ronda 3 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/git/remoto.rs:286 (intento_push) | informe-revision-3-code-quality-reviewer.md |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/tests/git_push.rs (bloque actualizar_rama) | informe-revision-3-code-quality-reviewer.md |
| IMP-3 | IMPORTANTE | corregido | crates/tc2/src/git/puerto.rs (pre_push_fallido) | informe-revision-3-code-quality-reviewer.md |

## Commits a revisar (git log 21337df63a9e673ac601070704af838dfbf8f312..HEAD)

````
4e0dc5ef chore(TASK-189): autorrevision ronda 4
aad52465 fix(TASK-189): ronda 3, traza filtrada por el sid del push
f4971c22 chore(TASK-189): peticion de revision ronda 3
````

## Diff desde la ronda anterior (git diff 21337df63a9e673ac601070704af838dfbf8f312..HEAD)

````diff
diff --git a/crates/tc2/src/git/puerto.rs b/crates/tc2/src/git/puerto.rs
index ea7c4f0a..456a3f90 100644
--- a/crates/tc2/src/git/puerto.rs
+++ b/crates/tc2/src/git/puerto.rs
@@ -711,12 +711,18 @@ impl Git {
 }
 
 /// El codigo distinto de 0 del pre-push en una traza trace2 de git (un
-/// evento JSON por linea), o `None` si no corrio o salio bien.
+/// evento JSON por linea), o `None` si no corrio o salio bien. Solo cuentan
+/// los eventos del git del push (el `sid` del primer evento): un git que
+/// lance el propio hook hereda la traza y escribe en ella sus hijos, con
+/// otro `sid` (ronda 3 de revision de TASK-189).
 fn pre_push_fallido(traza: &str) -> Option<i64> {
-    let eventos: Vec<serde_json::Value> = traza
+    let todos: Vec<serde_json::Value> = traza
         .lines()
         .filter_map(|l| serde_json::from_str(l).ok())
         .collect();
+    let sid = todos.first()?["sid"].as_str()?.to_owned();
+    let eventos: Vec<&serde_json::Value> =
+        todos.iter().filter(|e| e["sid"] == sid.as_str()).collect();
     let id = eventos
         .iter()
         .find(|e| e["event"] == "child_start" && e["hook_name"] == "pre-push")?["child_id"]
@@ -987,6 +993,30 @@ mod tests {
         assert!(sin_hooks_en(&g, Subcomando::Push));
     }
 
+    /// Ronda 3 de revision de TASK-189: un git que lanza el propio pre-push
+    /// escribe en la misma traza, con otro `sid` y sus propios `child_id`;
+    /// solo cuentan los del git del push.
+    #[test]
+    fn el_pre_push_fallido_se_lee_solo_del_git_del_push() {
+        let ev = |sid: &str, resto: &str| format!("{{\"sid\":\"{sid}\",{resto}}}");
+        let traza = |hijo_codigo: i64, hook_codigo: i64| {
+            [
+                ev("P", r#""event":"version""#),
+                ev("P", r#""event":"child_start","child_id":0,"child_class":"transport/file""#),
+                ev("P", r#""event":"child_start","child_id":1,"child_class":"hook","hook_name":"pre-push""#),
+                ev("P/H", r#""event":"version""#),
+                ev("P/H", r#""event":"child_start","child_id":1,"child_class":"?""#),
+                ev("P/H", &format!(r#""event":"child_exit","child_id":1,"code":{hijo_codigo}"#)),
+                ev("P", &format!(r#""event":"child_exit","child_id":1,"code":{hook_codigo}"#)),
+                ev("P", r#""event":"child_exit","child_id":0,"code":0"#),
+            ]
+            .join("\n")
+        };
+        assert_eq!(pre_push_fallido(&traza(0, 1)), Some(1));
+        assert_eq!(pre_push_fallido(&traza(5, 0)), None);
+        assert_eq!(pre_push_fallido(&ev("P", r#""event":"version""#)), None);
+    }
+
     /// TASK-192 (N3 de la auditoria externa): el `core.hooksPath` que pone
     /// el puerto hace que git busque cada hook bajo algo que existe y no es
     /// una carpeta, donde no se puede crear nada. Con `/dev/null` en Windows
diff --git a/crates/tc2/src/git/remoto.rs b/crates/tc2/src/git/remoto.rs
index 5e29c99f..7de1ec9e 100644
--- a/crates/tc2/src/git/remoto.rs
+++ b/crates/tc2/src/git/remoto.rs
@@ -279,13 +279,14 @@ fn intento_push(git: &Git, dir: &Path, op: &str, refspec: &str) -> Paso<Intento>
     let flag = linea.and_then(|l| l.chars().next());
     let resumen = linea.and_then(|l| l.split('\t').nth(2)).unwrap_or("");
     Ok(match flag {
+        Some('=') if s.exito() => Intento::AlDia,
+        Some(' ' | '*') if s.exito() => Intento::Publicado,
         // Con los hooks de la persona (TASK-189), el pre-push del proyecto
         // salio con error (segun la traza de git, no el texto del hook):
         // el push se paro antes de enviar nada. No es falta de red: no se
-        // reintenta (correria el hook otra vez).
+        // reintenta (correria el hook otra vez). Un push que salio bien
+        // manda sobre la traza (arriba).
         _ if hook.is_some() => Intento::Fallo(s.primera_linea_error(), Some(MOTIVO_HOOK_LOCAL)),
-        Some('=') if s.exito() => Intento::AlDia,
-        Some(' ' | '*') if s.exito() => Intento::Publicado,
         Some('!') if resumen.starts_with("[rejected]") => Intento::NoFastForward,
         _ if resumen.starts_with("[remote rejected]") && es_contencion(resumen) => {
             Intento::NoFastForward
diff --git a/docs/adr/F1-8-seguridad-modelo-de-amenazas.md b/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
index 1fe9de1a..aaf3871d 100644
--- a/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
+++ b/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
@@ -1023,7 +1023,13 @@ Límites, para no reabrir F9-5:
   vez: no se toma por falta de red ni se reintenta (el hook correría otra
   vez). Se sabe por la traza trace2 de git (`GIT_TRACE2_EVENT`, en una
   carpeta propia recién creada que se borra después: el `child_exit` del
-  hook `pre-push`), no por el texto que escriba el hook.
+  hook `pre-push` del propio git del push, filtrado por su `sid`: un git
+  que lance el hook escribe en la misma traza y no cuenta), no por el texto
+  que escriba el hook. Límites: si esa carpeta no se puede crear no hay
+  traza y el fallo se clasifica como antes (podría reintentarse); durante
+  ese push, un `GIT_TRACE2_EVENT` de la persona queda sustituido; un fallo
+  de red dentro del propio hook (p. ej. LFS sin red) es `hook-local`, porque
+  fue el hook quien paró el push.
 
 Tests: `git::puerto::tests::los_hooks_de_la_persona_solo_en_commit_y_push` y
 `tests/git_push.rs::guardar_y_push_corren_los_hooks_del_proyecto`;
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 21337df63a9e673ac601070704af838dfbf8f312..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/03-en-revision/TASK-189/revision/informe-revision-2-code-quality-reviewer.md  |  72 +++++++++++++++++++++++----
 tareas/03-en-revision/TASK-189/revision/informe-revision-2-rust-wasm-reviewer.md     |  57 ++++++++++++++++++----
 tareas/03-en-revision/TASK-189/revision/informe-revision-3-code-quality-reviewer.md  |  28 +++++++++++
 tareas/03-en-revision/TASK-189/revision/informe-revision-3-rust-wasm-reviewer.md     |  28 +++++++++++
 tareas/03-en-revision/TASK-189/revision/peticion-revision-3-code-quality-reviewer.md | 286 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-189/revision/peticion-revision-3-rust-wasm-reviewer.md    | 285 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-189/tarea.md                                              |  21 +++++---
 7 files changed, 752 insertions(+), 25 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff 21337df63a9e673ac601070704af838dfbf8f312..HEAD -- ":(literal)crates/tc2/tests/git_push.rs"
````

````
crates/tc2/tests/git_push.rs | 3 ++-
 1 file changed, 2 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

