# Peticion de revision — TASK-189 (ronda 2)

- Tarea: TASK-189 — Hooks del proyecto en tc2 guardar y en los push de codigo
- Rama revisada: feature/task-189-hooks-del-proyecto-en-tc2-guardar-y-en-l
- Rama base: develop
- Commit revisado (HEAD): 43fabaca54c7164bc83c3b0f51101cd23fc915a2
- Fecha: 2026-12-14
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-189 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde a097daa1042717122c6d09909cad0ba302b8a61b (el commit revisado en la ronda anterior)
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
informe de esta ronda (informe-revision-2-code-quality-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-189/tarea.md
- tareas/03-en-revision/TASK-189/planificacion/
- crates/tc2/src/git/puerto.rs
- crates/tc2/src/git/remoto.rs
- crates/tc2/src/i18n/catalogo/git.rs
- crates/tc2/tests/git_push.rs
- docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md
- docs/adr/F1-8-seguridad-modelo-de-amenazas.md

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 2 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/git/remoto.rs:362 (publicar/intento_push) | informe-revision-1-code-quality-reviewer.md |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/git/remoto.rs:527 | informe-revision-1-code-quality-reviewer.md |

## Commits a revisar (git log a097daa1042717122c6d09909cad0ba302b8a61b..HEAD)

````
43fabaca chore(TASK-189): autorrevision ronda 2
51bc0121 fix(TASK-189): ronda 1, pre-push que falla sin reintentos y tests del guardia
fc1c3709 chore(TASK-189): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff a097daa1042717122c6d09909cad0ba302b8a61b..HEAD)

````diff
diff --git a/crates/tc2/src/git/puerto.rs b/crates/tc2/src/git/puerto.rs
index 09f652b5..50183125 100644
--- a/crates/tc2/src/git/puerto.rs
+++ b/crates/tc2/src/git/puerto.rs
@@ -427,6 +427,11 @@ impl Git {
     /// y de operaciones (estado, aprobaciones, worktrees, fetch, tags)
     /// siguen sin hooks (F9-5). Un puerto [`Git::derivado`] (entorno del
     /// agente, con su token) no los ejecuta nunca.
+    /// Si `commit` y `push` corren ahora con los hooks del proyecto.
+    pub(crate) fn con_hooks(&self) -> bool {
+        self.hooks.get()
+    }
+
     pub(crate) fn hooks_de_la_persona(&self) -> HooksDeLaPersona<'_> {
         let antes = self.hooks.replace(!self.de_agente);
         HooksDeLaPersona { git: self, antes }
@@ -913,12 +918,22 @@ mod tests {
             let _a = agente.hooks_de_la_persona();
             assert!(!sin_hooks_en(&g, Subcomando::Commit));
             assert!(!sin_hooks_en(&g, Subcomando::Push));
-            for sub in [Subcomando::Fetch, Subcomando::Add, Subcomando::UpdateRef] {
+            for sub in [
+                Subcomando::Fetch,
+                Subcomando::Add,
+                Subcomando::UpdateRef,
+                Subcomando::Tag,
+            ] {
                 assert!(sin_hooks_en(&g, sub), "{}", sub.nombre());
             }
             for sub in [Subcomando::Commit, Subcomando::Push] {
                 assert!(sin_hooks_en(&agente, sub), "agente: {}", sub.nombre());
             }
+            // Un guardia anidado devuelve, al soltarse, el estado de antes.
+            {
+                let _otro = g.hooks_de_la_persona();
+            }
+            assert!(!sin_hooks_en(&g, Subcomando::Commit), "anidado");
         }
         assert!(sin_hooks_en(&g, Subcomando::Commit));
         assert!(sin_hooks_en(&g, Subcomando::Push));
diff --git a/crates/tc2/src/git/remoto.rs b/crates/tc2/src/git/remoto.rs
index d5f77db6..7acefe5b 100644
--- a/crates/tc2/src/git/remoto.rs
+++ b/crates/tc2/src/git/remoto.rs
@@ -149,8 +149,9 @@ pub(crate) fn error_local(op: &str, detalle: &str) -> Informe {
 }
 
 /// Que hacer tras un push que no salio, segun el resultado.
-pub(crate) fn que_hacer_al_publicar(r: Resultado) -> &'static Texto {
+pub(crate) fn que_hacer_al_publicar(r: Resultado, motivo: &str) -> &'static Texto {
     match r {
+        Resultado::Denegada if motivo == MOTIVO_HOOK_LOCAL => &txt::QUE_HACER_HOOK_LOCAL,
         Resultado::Denegada => &txt::QUE_HACER_DENEGADA,
         Resultado::Error => &txt::QUE_HACER_ERROR_LOCAL,
         _ => &txt::QUE_HACER_SIN_RED,
@@ -173,7 +174,7 @@ pub(crate) fn informe_publicacion(
     i.con("intentos", p.intentos.to_string()).diagnostico(
         Mensaje::nuevo(texto)
             .con("ultimo", p.ultimo)
-            .con_mensaje("que_hacer", que_hacer_al_publicar(p.resultado)),
+            .con_mensaje("que_hacer", que_hacer_al_publicar(p.resultado, p.motivo)),
     )
 }
 
@@ -247,6 +248,10 @@ fn traer(git: &Git, dir: &Path, op: &str) -> Paso<Informe> {
     Ok(Informe::nuevo(op, r).con("remoto", REMOTO))
 }
 
+/// Motivo de la `denegada` de un push que paro un hook local de la persona
+/// (su pre-push, TASK-189).
+pub(crate) const MOTIVO_HOOK_LOCAL: &str = "hook-local";
+
 /// Como termino un intento de push, leido de `git push --porcelain`.
 enum Intento {
     Publicado,
@@ -285,6 +290,16 @@ fn intento_push(git: &Git, dir: &Path, op: &str, refspec: &str) -> Paso<Intento>
         _ if resumen.starts_with("[remote rejected]") => {
             Intento::Fallo(resumen.to_owned(), Some("remoto-rechaza"))
         }
+        // Con los hooks de la persona (TASK-189), un pre-push que sale con
+        // error para el push antes de la red: sin linea de porcelana ni
+        // `fatal:` de git. No es falta de red: no se reintenta (correria el
+        // hook otra vez).
+        None if git.con_hooks()
+            && s.stderr.contains("failed to push some refs")
+            && !s.stderr.contains("fatal:") =>
+        {
+            Intento::Fallo(s.primera_linea_error(), Some(MOTIVO_HOOK_LOCAL))
+        }
         _ => {
             let detalle = if resumen.is_empty() {
                 s.primera_linea_error()
diff --git a/crates/tc2/src/i18n/catalogo/git.rs b/crates/tc2/src/i18n/catalogo/git.rs
index d9f16f7c..a309b3d2 100644
--- a/crates/tc2/src/i18n/catalogo/git.rs
+++ b/crates/tc2/src/i18n/catalogo/git.rs
@@ -110,6 +110,10 @@ crate::i18n::textos! {
         es: "el remoto deniega el push: revisa sus reglas, tus permisos o avisa a la persona",
         en: "the remote denies the push: check its rules, your permissions or tell the person",
     }
+    QUE_HACER_HOOK_LOCAL {
+        es: "un hook del proyecto (pre-push) paro el push: corrige lo que dice y vuelve a publicar",
+        en: "a project hook (pre-push) stopped the push: fix what it says and publish again",
+    }
     QUE_HACER_ERROR_LOCAL {
         es: "fallo local de git: revisa los permisos de la carpeta del repo",
         en: "local git failure: check the permissions of the repo folder",
diff --git a/docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md b/docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md
index 1014e726..2a7877c5 100644
--- a/docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md
+++ b/docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md
@@ -588,3 +588,10 @@ con su evidencia en los tests de `crates/tc2/tests/estado_*.rs`:
 - Adenda (2026-11-28, TASK-166, 4D-85): la decisión 3 dice que la PoC comprueba con una lista permitida de subcomandos y argumentos, pero el puerto `Git` (`crates/tc2/src/git/puerto.rs`) lo hace en forma mixta y esta adenda lo deja escrito. Los subcomandos van con lista permitida: solo se lanza lo que nombra `enum Subcomando` (`puerto.rs:22`). Los argumentos van con lista prohibida por subcomando (`es_prohibido_solo`, `puerto.rs:653-686`: `--force*` en todos, `push -f/-d/--delete/--mirror/--prune/--all/+/:`, `branch -f/-d/-D/-m/-M/-c/-C`, `worktree -f`, `tag -d/-f/-s/-u`, `merge --abort`, `commit --amend` y las firmas fuera de `ejecutar_firmado`, `read-tree -u/-m/--reset/--prefix`), que `es_prohibido` (`puerto.rs:642`) despliega en los grupos de opciones cortas (`push -qf` cuenta como `-q -f`) y cierra ante la duda (un valor pegado como `-mfoo` también se despliega). Las formas exactas sí son lista permitida: `update-ref` solo con `<ref> <nuevo> [<viejo>]` o `-d <ref> <viejo>` bajo `PREFIJO_REFS_PROPIAS` (`forma_de_update_ref`, `puerto.rs:624`), `pull` solo con `--ff-only` (`puerto.rs:613`) y las entradas por stdin de la adenda de TASK-127. La «lista permitida de subcomandos y argumentos» de la decisión 3 se refiere al detector de la PoC B2b (H9), no al puerto; pasar los argumentos del puerto a lista permitida es una decisión aparte, de riesgo alto para una ola de tests.
 - Adenda (2026-12-02, TASK-056, F7-3; decisión de Carlos, puntos 4 y 6 del plan de TASK-056): dos filas de la decisión cambian. **Sin comando `hotfix`**: D1a lo ponía en la superficie pública, pero un hotfix es una tarea más, `tc2 new --tipo hotfix` + `start` (que ya sale del último tag de `origin/main`, adenda de TASK-033) + `review` + `finish`, como dice la [decisión 2 de F1-3](F1-3-flujo-de-ramas-worktrees-release.md); un comando aparte duplicaría ese ciclo. La superficie queda en `start`, `review`, `finish`, `release`, `init`, `doctor`, `guardar` y `actualizar-rama`, `validar-base` lo usa solo `start` y `tag-anotado`, `release` y `finish` de un hotfix. **`notas-release` sin fichero**: la fila decía «reescribe el mismo fichero»; las notas van en la descripción del PR de release y en el mensaje del tag anotado (`tag-anotado` gana el mensaje), sin fichero en el repo, porque el fichero de notas será el CHANGELOG de TASK-057, que las consumirá. `notas-release` es de solo lectura: una línea por merge del primer padre desde el tag anterior, con el filtro de F1-3 (divergencia 1) y el título y la referencia del PR (`#N` en GitHub, `!N` en GitLab; la rama en un merge de la 0.16; el asunto en cualquier otro). El último tag lo da una sola función (`git::ultimo_tag`), la misma de `start`.
 - Adenda (2026-12-02, TASK-057, F7-4): las notas de `notas-release` acaban también en el `CHANGELOG.md` de la rama de estado (adenda de TASK-057 en [F1-1](F1-1-carpeta-fija-y-rama-de-estado.md)), con las mismas líneas que el mensaje del tag y por el punto único de escritura (`release::changelog::publicar`), sin operaciones Git nuevas. `release` lo escribe tras el tag (paso 2 o 5) y el `finish` de un hotfix entre el tag de parche y la vuelta a `develop`; un fallo de esa transacción sale con su informe antes de la vuelta y repetir lo rehace. Las dos líneas ganan `changelog=<escrito|sin-cambios>`: `release ok tag=vX.Y.Z commit=<c> [pr=<n>] notas=<k> changelog=…` y `finish … [tag=vX.Y.Z changelog=… [vuelta=<n>]]`. Con el tag ya publicado y sin su sección, `release` sale `ok` (antes `sin-cambios`) porque escribe algo; repetir sigue en `sin-cambios`.
+
+## Adenda (TASK-189) — motivo `hook-local`
+
+`denegada` suma `motivo=hook-local`: el push de la rama de la tarea corre
+ahora el pre-push del proyecto (decisión de la TASK-189, adenda en F1-8), y
+si ese hook sale con error el push se para antes de la red. No se reintenta.
+
diff --git a/docs/adr/F1-8-seguridad-modelo-de-amenazas.md b/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
index b35883cc..74ab985f 100644
--- a/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
+++ b/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
@@ -1019,7 +1019,9 @@ Límites, para no reabrir F9-5:
   y de `lote`, con el token del bot) no ejecuta nunca hooks: un hook
   versionado por un PR no ve ese token.
 - Un hook que falla hace fallar `guardar` o el push, como en el git de la
-  persona.
+  persona. Un pre-push que falla da `denegada motivo=hook-local`, una sola
+  vez: no se toma por falta de red ni se reintenta (el hook correría otra
+  vez).
 
 Tests: `git::puerto::tests::los_hooks_de_la_persona_solo_en_commit_y_push` y
 `tests/git_push.rs::guardar_y_push_corren_los_hooks_del_proyecto`;
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff a097daa1042717122c6d09909cad0ba302b8a61b..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-189/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-189/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-189/revision/informe-revision-1-code-quality-reviewer.md         |  28 +++++++++++
 tareas/03-en-revision/TASK-189/revision/informe-revision-1-rust-wasm-reviewer.md            |  28 +++++++++++
 tareas/03-en-revision/TASK-189/revision/peticion-revision-1-code-quality-reviewer.md        | 115 ++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-189/revision/peticion-revision-1-rust-wasm-reviewer.md           | 272 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-189/tarea.md                                    |  18 +++++--
 7 files changed, 458 insertions(+), 3 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff a097daa1042717122c6d09909cad0ba302b8a61b..HEAD -- ":(literal)crates/tc2/tests/git_push.rs"
````

````
crates/tc2/tests/git_push.rs | 31 +++++++++++++++++++++++++++++--
 1 file changed, 29 insertions(+), 2 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

