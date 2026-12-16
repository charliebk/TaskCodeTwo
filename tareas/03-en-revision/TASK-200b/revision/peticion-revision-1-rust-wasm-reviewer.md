# Peticion de revision — TASK-200b (ronda 1)

- Tarea: TASK-200b — revert, congelacion y publicacion (parte b de TASK-200)
- Rama revisada: feature/task-200-tc2-actualizar-deshacer-revert-por-pr-y
- Rama base: develop
- Commit revisado (HEAD): ccb9bb0265e5846ea8b2f6ea46977d39832ffa91
- Fecha: 2026-12-16
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-200b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-200b/tarea.md
- tareas/03-en-revision/TASK-200b/planificacion/
- crates/tc2/src/git/mod.rs
- crates/tc2/src/hallazgos/orden.rs
- crates/tc2/src/huella.rs
- crates/tc2/src/i18n/catalogo/actualizar.rs
- crates/tc2/src/migrar/aplicar.rs
- crates/tc2/src/migrar/deshacer.rs
- crates/tc2/src/migrar/historia.rs
- crates/tc2/tests/actualizar_proyecto.rs

## Commits a revisar (git log develop..HEAD)

````
ccb9bb02 chore(TASK-200b): resultado y autorrevision
2e554fda test(TASK-200b): deshacer-existente y conflicto no tocan nada
1f795ff2 feat(TASK-200b): actualizar --deshacer revierte, congela y publica
05511e7c refactor(TASK-200b): publicar_ramas con la orden a repetir y pr_pendiente
2e54abdd refactor(TASK-200b): extrae lleva_trailer, adelantar_estado y arbol_de_fusion
ac1f1fa5 chore(TASK-200b): tarea en curso
e00cdd73 merge(TASK-200b): develop en feature/task-200-tc2-actualizar-deshacer-revert-por-pr-y para seguir con la parte
````

## Diff de tu dominio (8 fichero(s) de 10; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/git/mod.rs b/crates/tc2/src/git/mod.rs
index c464993d..28aa201c 100644
--- a/crates/tc2/src/git/mod.rs
+++ b/crates/tc2/src/git/mod.rs
@@ -175,6 +175,30 @@ pub(crate) fn contiene(git: &Git, dir: &Path, op: &str, sha: &str, referencia: &
         && es_ancestro(git, dir, op, sha, referencia)?)
 }
 
+/// `git merge-tree --write-tree <args>`: el arbol de la mezcla, sin tocar
+/// arbol de trabajo, indice ni refs. `None` si la mezcla tiene conflictos
+/// (codigo 1); otro codigo, o un 0 sin SHA en la primera linea, es `error`.
+/// Lo usan el diff incremental de `hallazgos desde` y el revert de
+/// `actualizar --deshacer` (TASK-200).
+pub(crate) fn arbol_de_fusion(
+    git: &Git,
+    dir: &Path,
+    op: &str,
+    args: &[&str],
+) -> Paso<Option<String>> {
+    let mut todos = vec!["--write-tree"];
+    todos.extend_from_slice(args);
+    let s = correr(git, dir, op, Subcomando::MergeTree, &todos)?;
+    let arbol = s.stdout.lines().next().unwrap_or_default().trim();
+    match s.codigo {
+        0 if es_sha(arbol) => Ok(Some(arbol.to_owned())),
+        1 => Ok(None),
+        _ => Err(Informe::nuevo(op, Resultado::Error)
+            .con("git", Subcomando::MergeTree.nombre())
+            .diagnostico(git_fallo(Subcomando::MergeTree, &s))),
+    }
+}
+
 /// Rama local en la que esta `dir`, o `None` si HEAD esta suelto.
 pub(crate) fn rama_actual(git: &Git, dir: &Path, op: &str) -> Paso<Option<String>> {
     let s = exigir(
diff --git a/crates/tc2/src/hallazgos/orden.rs b/crates/tc2/src/hallazgos/orden.rs
index 6a87d99c..c06e13de 100644
--- a/crates/tc2/src/hallazgos/orden.rs
+++ b/crates/tc2/src/hallazgos/orden.rs
@@ -666,26 +666,10 @@ pub fn desde_incremental(
         Ok(false) => {}
         Err(_) => return (None, "git"),
     }
-    let Ok(s) = crate::git::correr(
-        g,
-        dir,
-        NOMBRE,
-        Subcomando::MergeTree,
-        &["--write-tree", "--no-messages", anterior, &mb],
-    ) else {
-        return (None, "git");
-    };
-    let arbol = s
-        .stdout
-        .lines()
-        .next()
-        .unwrap_or_default()
-        .trim()
-        .to_owned();
-    match s.codigo {
-        0 if es_sha(&arbol) => (Some(arbol), "merge"),
-        1 => (None, "conflicto"),
-        _ => (None, "git"),
+    match crate::git::arbol_de_fusion(g, dir, NOMBRE, &["--no-messages", anterior, &mb]) {
+        Ok(Some(arbol)) => (Some(arbol), "merge"),
+        Ok(None) => (None, "conflicto"),
+        Err(_) => (None, "git"),
     }
 }
 
diff --git a/crates/tc2/src/huella.rs b/crates/tc2/src/huella.rs
index 3b785056..caf46144 100644
--- a/crates/tc2/src/huella.rs
+++ b/crates/tc2/src/huella.rs
@@ -38,6 +38,11 @@ pub const RAMA_ESTADO: &str = concat!(nombre!(), "/tareas");
 /// punto 4): la persona la integra cuando quiere.
 pub const RAMA_FORMATO_2: &str = "actualizar/formato-2";
 
+/// Rama del revert de la migracion que deja `tc2 actualizar --deshacer`
+/// (TASK-200) para su PR. No es una [`crate::git::RamaPropia`]: `tc2` nunca
+/// la borra (F1-5).
+pub const RAMA_DESHACER: &str = "actualizar/deshacer";
+
 /// Prefijo de las unicas refs que escribe la 2.0 (y `update-ref` acepta).
 pub const PREFIJO_REFS: &str = concat!("refs/", nombre!(), "/");
 
diff --git a/crates/tc2/src/i18n/catalogo/actualizar.rs b/crates/tc2/src/i18n/catalogo/actualizar.rs
index 8ef03fdc..deeebbb2 100644
--- a/crates/tc2/src/i18n/catalogo/actualizar.rs
+++ b/crates/tc2/src/i18n/catalogo/actualizar.rs
@@ -39,8 +39,8 @@ crate::i18n::textos! {
         en: "this tc2 speaks protocol {protocolo} and {rango} is required; it was installed by {gestor}: motivo=protocolo-incompatible arreglo=\"update tc2 with {gestor}\"",
     }
     USO_ACTUALIZAR {
-        es: "uso: actualizar --simular [--inventario <fichero>] [--config <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; --config da los valores de la config de la 2.0 que la 0.16 no tiene) | actualizar --plan <hash> [--inventario <fichero>] [--config <fichero>] [--json] (aplica el plan si sigue siendo el de --simular y nada lo bloquea, y publica sus ramas para abrir el PR) | actualizar --deshacer [--json] (tras el merge del PR de la migracion, prepara su revert por otro PR; de momento solo comprueba que hay una migracion terminada y su merge, sin tocar nada) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
-        en: "usage: actualizar --simular [--inventario <file>] [--config <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; --config gives the 2.0 config values that 0.16 lacks) | actualizar --plan <hash> [--inventario <file>] [--config <file>] [--json] (applies the plan if it is still the one from --simular and nothing blocks it, and publishes its branches to open the PR) | actualizar --deshacer [--json] (after the merge of the migration PR, prepares its revert through another PR; for now it only checks that there is a finished migration and its merge, without touching anything) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
+        es: "uso: actualizar --simular [--inventario <fichero>] [--config <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; --config da los valores de la config de la 2.0 que la 0.16 no tiene) | actualizar --plan <hash> [--inventario <fichero>] [--config <fichero>] [--json] (aplica el plan si sigue siendo el de --simular y nada lo bloquea, y publica sus ramas para abrir el PR) | actualizar --deshacer [--json] (tras el merge del PR de la migracion, deja su revert en actualizar/deshacer y la rama de estado congelada, las publica sin forzar ni borrar nada y pide el PR del revert) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
+        en: "usage: actualizar --simular [--inventario <file>] [--config <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; --config gives the 2.0 config values that 0.16 lacks) | actualizar --plan <hash> [--inventario <file>] [--config <file>] [--json] (applies the plan if it is still the one from --simular and nothing blocks it, and publishes its branches to open the PR) | actualizar --deshacer [--json] (after the merge of the migration PR, leaves its revert on actualizar/deshacer and the state branch frozen, publishes both without forcing or deleting anything and asks for the revert PR) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
     }
     INVENTARIO_INVALIDO {
         es: "el inventario de lo hecho a mano no vale: {error}",
@@ -127,20 +127,26 @@ crate::i18n::textos! {
         en: "{n} hand-made practices have no place in 2.0 (the lines above); resolve them and simulate again",
     }
     ESPERANDO_PR {
-        es: "la migracion esta puesta y publicada en {estado} y {rama}; falta abrir el PR de {rama} a {base} y mergearlo: gh pr create --base {base} --head {rama} (GitHub) o glab mr create --target-branch {base} --source-branch {rama} (GitLab)",
-        en: "the migration is in place and published on {estado} and {rama}; the PR from {rama} to {base} still has to be opened and merged: gh pr create --base {base} --head {rama} (GitHub) or glab mr create --target-branch {base} --source-branch {rama} (GitLab)",
+        es: "la migracion esta puesta y publicada en {estado} y {rama}; falta abrir el PR de {rama} a {base} y mergearlo: {abrir}",
+        en: "the migration is in place and published on {estado} and {rama}; the PR from {rama} to {base} still has to be opened and merged: {abrir}",
+    }
+    /// Las ordenes para abrir el PR de `{rama}` a `{base}`, en el hueco
+    /// `{abrir}` de `ESPERANDO_PR` y `DESHACER_PR`.
+    ABRIR_PR {
+        es: "gh pr create --base {base} --head {rama} (GitHub) o glab mr create --target-branch {base} --source-branch {rama} (GitLab)",
+        en: "gh pr create --base {base} --head {rama} (GitHub) or glab mr create --target-branch {base} --source-branch {rama} (GitLab)",
     }
     PUBLICACION_A_MEDIAS {
-        es: "push: {ultimo}; {que_hacer}. La migracion queda puesta (el marcador dice completa): repite --plan para reintentar el push",
-        en: "push failed: {ultimo}; {que_hacer}. The migration stays in place (the marker says complete): run --plan again to retry the push",
+        es: "push: {ultimo}; {que_hacer}. Lo local ya esta hecho: repite {orden} para reintentar el push",
+        en: "push failed: {ultimo}; {que_hacer}. The local part is already done: run {orden} again to retry the push",
     }
     RAMA_REMOTA_DIVERGE {
-        es: "origin/{rama} ya apunta a otro commit, no a {sha}, el de la migracion (otro clon o una migracion anterior la publico): no se fuerza y repetir --plan no lo arregla. Compara origin/{rama} con {sha} (git fetch origin y git log origin/{rama}); si lo de origin sobra, borra esa rama remota a mano y repite --plan; si no, resuelvelo con quien la publico",
-        en: "origin/{rama} already points to another commit, not to {sha}, the migration's one (another clone or an earlier migration published it): it is not forced and running --plan again does not fix it. Compare origin/{rama} with {sha} (git fetch origin and git log origin/{rama}); if what is on origin is not needed, delete that remote branch by hand and run --plan again; if not, sort it out with whoever published it",
+        es: "origin/{rama} ya apunta a otro commit, no a {sha}, el que se publica (otro clon o una ejecucion anterior la publico): no se fuerza y repetir {orden} no lo arregla. Compara origin/{rama} con {sha} (git fetch origin y git log origin/{rama}); si lo de origin sobra, borra esa rama remota a mano y repite {orden}; si no, resuelvelo con quien la publico",
+        en: "origin/{rama} already points to another commit, not to {sha}, the one being published (another clone or an earlier run published it): it is not forced and running {orden} again does not fix it. Compare origin/{rama} with {sha} (git fetch origin and git log origin/{rama}); if what is on origin is not needed, delete that remote branch by hand and run {orden} again; if not, sort it out with whoever published it",
     }
     REF_OCUPADA {
-        es: "el remoto tenia origin/{rama} bloqueada por otro push en curso y no la actualizo; no es una divergencia. La migracion queda puesta (el marcador dice completa): repite --plan para reintentar el push",
-        en: "the remote had origin/{rama} locked by another push in progress and did not update it; it is not a divergence. The migration stays in place (the marker says complete): run --plan again to retry the push",
+        es: "el remoto tenia origin/{rama} bloqueada por otro push en curso y no la actualizo; no es una divergencia. Lo local ya esta hecho: repite {orden} para reintentar el push",
+        en: "the remote had origin/{rama} locked by another push in progress and did not update it; it is not a divergence. The local part is already done: run {orden} again to retry the push",
     }
     SIN_REMOTO {
         es: "el repo no tiene remoto origin: la migracion publica sus ramas para abrir el PR; anade origin y repite --plan (no se ha cambiado nada)",
@@ -158,9 +164,17 @@ crate::i18n::textos! {
         es: "ni origin/{rama} ni {rama} tienen un merge cuyo segundo padre sea {formato2}, la punta de actualizar/formato-2 que publico la migracion: no se ha tocado nada. Si el PR ya se mergeo, haz git fetch y repite --deshacer (tc2 no hace fetch); si se mergeo con squash o rebase no hay merge que deshacer por PR: revierte a mano esos commits con git revert en una rama nueva y abre su PR",
         en: "neither origin/{rama} nor {rama} has a merge whose second parent is {formato2}, the tip of actualizar/formato-2 that the migration published: nothing was touched. If the PR was already merged, run git fetch and repeat --deshacer (tc2 does not fetch); if it was merged with squash or rebase there is no merge to undo through a PR: revert those commits by hand with git revert on a new branch and open its PR",
     }
-    DESHACER_SIN_IMPLEMENTAR {
-        es: "el merge {merge} de la migracion esta en {rama}, pero esta version de tc2 aun no sabe deshacerlo: no se ha tocado nada",
-        en: "the migration merge {merge} is in {rama}, but this tc2 version cannot undo it yet: nothing was touched",
+    DESHACER_PR {
+        es: "el revert de la migracion esta en {rama} y la rama {estado} queda congelada, las dos publicadas; falta abrir el PR de {rama} a {base} y mergearlo: {abrir}",
+        en: "the revert of the migration is on {rama} and the branch {estado} is frozen, both published; the PR from {rama} to {base} still has to be opened and merged: {abrir}",
+    }
+    CONFLICTO_DESHACER {
+        es: "revertir el merge {merge} sobre {punta} da conflictos (algo posterior toca lo mismo): no se ha tocado nada. Haz el revert a mano (git revert -m 1 {merge}) en una rama nueva y abre su PR",
+        en: "reverting the merge {merge} on top of {punta} conflicts (something later touches the same): nothing was touched. Revert it by hand (git revert -m 1 {merge}) on a new branch and open its PR",
+    }
+    DESHACER_EXISTENTE {
+        es: "ya hay una rama {rama} que no es el revert del merge {merge} (no lleva la linea Deshace: {merge}): no se ha tocado nada. Mirala; si sobra, borrala a mano y repite --deshacer",
+        en: "there is already a branch {rama} that is not the revert of the merge {merge} (it lacks the line Deshace: {merge}): nothing was touched. Look at it; if it is not needed, delete it by hand and run --deshacer again",
     }
     WORKTREE_ENLAZADO {
         es: "la migracion se aplica desde la carpeta principal del repo, no desde un worktree enlazado",
diff --git a/crates/tc2/src/migrar/aplicar.rs b/crates/tc2/src/migrar/aplicar.rs
index d45af2c9..ca70ef5f 100644
--- a/crates/tc2/src/migrar/aplicar.rs
+++ b/crates/tc2/src/migrar/aplicar.rs
@@ -19,8 +19,8 @@ use crate::contrato::{Informe, Resultado};
 use crate::estado::Cerrojo;
 use crate::git::remoto::{informe_publicacion, publicar};
 use crate::git::{self, ESPERAS_PUSH, Git, RamaPropia, Subcomando};
-use crate::i18n::Mensaje;
 use crate::i18n::catalogo::actualizar as txt;
+use crate::i18n::{Mensaje, Texto};
 
 /// La linea de `info/exclude` que monta `tareas/` (parte d).
 const EXCLUDE_TAREAS: &str = "/tareas/";
@@ -177,12 +177,12 @@ pub(super) fn reanudar(
 /// publicar sus dos ramas con [`publicar_ramas`], que con la ref ya al dia
 /// no publica nada (corte entre los dos push, ADR F1-12). Las dos al dia, o
 /// sin SHA en el marcador: `sin-cambios motivo=terminada`; alguna publicada:
-/// [`esperando_pr`] con `reintento=si` (decision de Carlos en TASK-199); un
+/// [`migracion_pr`] con `reintento=si` (decision de Carlos en TASK-199); un
 /// push que falla: su informe con el marcador. Nunca deshace ni toca refs
 /// locales ni el marcador.
 pub(super) fn reintentar(g: &Git, principal: &Path, comun: &Path, m: &Marcador) -> Informe {
     match publicar_marcador(g, principal, comun, m) {
-        Ok(true) => esperando_pr(m).con("reintento", "si"),
+        Ok(true) => migracion_pr(m).con("reintento", "si"),
         Ok(false) => Informe::nuevo(NOMBRE, Resultado::SinCambios)
             .con("motivo", "terminada")
             .diagnostico(
@@ -217,7 +217,7 @@ pub(super) fn deshacer_no_reanudable(
 /// claves. En verde, el marcador pasa a `completa` antes del primer push
 /// (ADR F1-12, corte entre los dos push: una migracion completa nunca se
 /// deshace) y se publican las dos ramas ([`publicar_ramas`]): `Ok` es
-/// [`esperando_pr`], con el clon en `actualizar/formato-2` y `tareas/`
+/// [`migracion_pr`], con el clon en `actualizar/formato-2` y `tareas/`
 /// montada. Un fallo hasta escribir `completa` lanza la vuelta atras (lleva
 /// `vuelta-atras=hecha` o la parada); un push que falla, no: sale el
 /// informe de la publicacion con `marcador=<ruta>` y el siguiente `--plan`
@@ -239,7 +239,7 @@ fn cierre(
             t.escribir(comun).map(|()| t)
         });
     match terminado {
-        Ok(t) => publicar_marcador(g, principal, comun, &t).map(|_| esperando_pr(&t)),
+        Ok(t) => publicar_marcador(g, principal, comun, &t).map(|_| migracion_pr(&t)),
         Err(i) => Err(match vuelta_atras(g, principal, comun, m) {
             Ok(()) => i.con("vuelta-atras", "hecha"),
             Err((paso, v)) => parada(i, paso, v, comun),
@@ -267,7 +267,7 @@ fn publicar_marcador(
     let Some(ramas) = ramas_de(m) else {
         return Ok(false);
     };
-    publicar_ramas(g, principal, &ramas)
+    publicar_ramas(g, principal, &ramas, "--plan")
         .map_err(|i| i.con("marcador", marcador::ruta(comun).display().to_string()))
 }
 
@@ -277,12 +277,15 @@ fn publicar_marcador(
 /// primera que no sale: un non-fast-forward es `rechazada
 /// motivo=no-fast-forward` (la rama remota diverge, no se reintenta), salvo
 /// que fuera contencion en el remoto (`rechazada motivo=ref-ocupada`:
-/// repetir `--plan` lo arregla); el resto, con [`informe_publicacion`]. `true` si alguna se
-/// publico (`false`: todas estaban ya al dia).
+/// repetir lo arregla); el resto, con [`informe_publicacion`]. Los
+/// diagnosticos nombran `orden`, la que hay que repetir (`--plan` o
+/// `--deshacer`, TASK-200). `true` si alguna se publico (`false`: todas
+/// estaban ya al dia).
 pub(super) fn publicar_ramas(
     g: &Git,
     principal: &Path,
     ramas: &[(&str, &str)],
+    orden: &str,
 ) -> Result<bool, Informe> {
     let mut nuevo = false;
     for (rama, sha) in ramas {
@@ -296,7 +299,11 @@ pub(super) fn publicar_ramas(
                 return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
                     .con("motivo", "ref-ocupada")
                     .con("rama", *rama)
-                    .diagnostico(Mensaje::nuevo(&txt::REF_OCUPADA).con("rama", *rama)));
+                    .diagnostico(
+                        Mensaje::nuevo(&txt::REF_OCUPADA)
+                            .con("rama", *rama)
+                            .con("orden", orden),
+                    ));
             }
             // La rama remota ya apunta a otro commit (otro clon, una
             // migracion anterior): reintentar no lo arregla.
@@ -307,38 +314,59 @@ pub(super) fn publicar_ramas(
                     .diagnostico(
                         Mensaje::nuevo(&txt::RAMA_REMOTA_DIVERGE)
                             .con("rama", *rama)
-                            .con("sha", *sha),
+                            .con("sha", *sha)
+                            .con("orden", orden),
                     ));
             }
             _ => {
-                return Err(informe_publicacion(
-                    NOMBRE,
-                    p,
-                    ("rama", *rama),
-                    &txt::PUBLICACION_A_MEDIAS,
-                ));
+                let mut i =
+                    informe_publicacion(NOMBRE, p, ("rama", *rama), &txt::PUBLICACION_A_MEDIAS);
+                i.diagnostico = i.diagnostico.map(|d| d.con("orden", orden));
+                return Err(i);
             }
         }
     }
     Ok(nuevo)
 }
 
-/// `esperando motivo=pr` (7) con el hash del plan, `rama` y `base` del PR
-/// (la rama previa del marcador) y, en el diagnostico, las ordenes para
-/// abrirlo con `gh` y `glab` (decisiones de Carlos en TASK-199).
-fn esperando_pr(m: &Marcador) -> Informe {
-    let rama = RamaPropia::Formato2.nombre();
-    Informe::nuevo(NOMBRE, Resultado::Esperando)
-        .con("motivo", "pr")
-        .con("plan", m.plan.as_str())
-        .con("rama", rama)
-        .con("base", m.rama.as_str())
-        .diagnostico(
-            Mensaje::nuevo(&txt::ESPERANDO_PR)
-                .con("rama", rama)
-                .con("base", m.rama.as_str())
-                .con("estado", RamaPropia::Estado.nombre()),
-        )
+/// El PR de la migracion de `m`: [`pr_pendiente`] con el hash del plan,
+/// `actualizar/formato-2` y la rama previa del marcador como base.
+fn migracion_pr(m: &Marcador) -> Informe {
+    pr_pendiente(
+        Some(&m.plan),
+        RamaPropia::Formato2.nombre(),
+        &m.rama,
+        &txt::ESPERANDO_PR,
+    )
+}
+
+/// `esperando motivo=pr` (7) con `plan=<hash>` si lo hay, `rama` y `base`
+/// del PR y, en el diagnostico, `texto` con las ordenes para abrirlo con
+/// `gh` y `glab` ([`txt::ABRIR_PR`] en su hueco `{abrir}`; decisiones de
+/// Carlos en TASK-199). Lo usan la migracion y `--deshacer` (TASK-200).
+pub(super) fn pr_pendiente(
+    plan: Option<&str>,
+    rama: &str,
+    base: &str,
+    texto: &'static Texto,
+) -> Informe {
+    let i = Informe::nuevo(NOMBRE, Resultado::Esperando).con("motivo", "pr");
+    let i = match plan {
+        Some(p) => i.con("plan", p),
+        None => i,
+    };
+    i.con("rama", rama).con("base", base).diagnostico(
+        Mensaje::nuevo(texto)
+            .con("rama", rama)
+            .con("base", base)
+            .con("estado", RamaPropia::Estado.nombre())
+            .con_mensaje(
+                "abrir",
+                Mensaje::nuevo(&txt::ABRIR_PR)
+                    .con("rama", rama)
+                    .con("base", base),
+            ),
+    )
 }
 
 /// [`criterio::evaluar`] sobre la base (`m.sha`) y la rama de estado del
diff --git a/crates/tc2/src/migrar/deshacer.rs b/crates/tc2/src/migrar/deshacer.rs
index f9b027d3..f1f64a85 100644
--- a/crates/tc2/src/migrar/deshacer.rs
+++ b/crates/tc2/src/migrar/deshacer.rs
@@ -2,84 +2,128 @@
 //! merge del PR de la migracion, su revert por otro PR y la rama de estado
 //! congelada, sin forzar ni borrar nada (F1-5).
 //!
-//! La orden va en dos fases y ninguna ref se escribe antes de acabar la
-//! primera. Esta parte (TASK-200a) solo tiene la primera, la de lectura:
-//! abre el clon con el cerrojo ([`super::abrir_clon`]), exige un marcador
-//! con `completa: true` (si no, `rechazada motivo=sin-migracion`) y
-//! localiza el merge de `actualizar/formato-2` en la rama base
-//! ([`localizar_merge`]; si no esta, `rechazada motivo=sin-merge`). No pasa
-//! por `preparar_aplicacion`: con una migracion terminada reintentaria el
-//! push y con una a medias la desharia. Nada escribe refs ni toca el arbol.
+//! [`ejecutar`] abre el clon con el cerrojo ([`super::abrir_clon`]) y lo
+//! tiene hasta el final. La orden va en dos fases y ninguna ref se escribe
+//! antes de acabar la primera:
 //!
-//! Con todo valido sale, de momento, `rechazada motivo=sin-implementar`
-//! con el merge localizado: es transitorio y lo quita TASK-200b, que anade
-//! la segunda fase (revert, congelacion, publicacion y desmontaje).
+//! 1. Lectura y objetos ([`leer`], [`revertir`], [`congelar`]): exige un
+//!    marcador con `completa: true` (si no, `rechazada
+//!    motivo=sin-migracion`), localiza el merge de `actualizar/formato-2` en
+//!    la rama base ([`localizar_merge`]; si no esta, `rechazada
+//!    motivo=sin-merge`), construye el revert con `merge-tree` y
+//!    `commit-tree`, sin tocar arbol de trabajo ni indice (con conflictos,
+//!    `rechazada motivo=conflicto`), y el commit de congelacion de la rama
+//!    de estado. No pasa por `preparar_aplicacion`: con una migracion
+//!    terminada reintentaria el push y con una a medias la desharia.
+//! 2. Refs, primero lo local y despues la red: `actualizar/deshacer` (solo
+//!    si no existia), la rama de estado por fast-forward
+//!    ([`historia::adelantar_estado`]), [`aplicar::desmontar`] y
+//!    [`aplicar::publicar_ramas`] de las dos; sale `esperando motivo=pr
+//!    rama=actualizar/deshacer` (7).
+//!
+//! Repetir es idempotente por refs: una `actualizar/deshacer` con
+//! `Deshace: <merge>` y una punta de estado con `Congelada-por: <revert>`
+//! se reutilizan, asi que solo se republica. Una `actualizar/deshacer` sin
+//! esa linea es de otro: `rechazada motivo=deshacer-existente` sin tocar
+//! nada. El marcador no se toca.
 
 use std::path::Path;
 
+use super::historia::{adelantar_estado, lleva_trailer};
 use super::marcador::{self, Marcador};
-use super::{NOMBRE, abrir_clon};
+use super::{NOMBRE, abrir_clon, aplicar};
 use crate::contrato::{Informe, Resultado};
 use crate::git::{self, Git, Subcomando};
+use crate::huella::{RAMA_DESHACER, RAMA_ESTADO};
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::actualizar as txt;
 
 /// La orden `actualizar --deshacer` en `dir`: el informe que sale.
 pub(super) fn orden(g: &Git, dir: &Path) -> Informe {
-    match leer(g, dir) {
-        // Transitorio (TASK-200a): TASK-200b sigue aqui con la fase de refs.
-        Ok((m, merge)) => Informe::nuevo(NOMBRE, Resultado::Rechazada)
-            .con("motivo", "sin-implementar")
-            .con("merge", merge.as_str())
-            .diagnostico(
-                Mensaje::nuevo(&txt::DESHACER_SIN_IMPLEMENTAR)
-                    .con("merge", merge)
-                    .con("rama", m.rama),
-            ),
-        Err(i) => i,
-    }
+    ejecutar(g, dir).unwrap_or_else(|i| i)
+}
+
+/// El merge de la migracion y la punta de la rama base en la que se
+/// encontro: el revert va encima de esa punta.
+struct Merge {
+    sha: String,
+    punta: String,
 }
 
-/// La fase de lectura: el marcador de una migracion terminada y el merge
-/// de su `actualizar/formato-2` en la rama base. El cerrojo del clon se
-/// tiene hasta el final.
-fn leer(g: &Git, dir: &Path) -> Result<(Marcador, String), Informe> {
+/// Las dos fases con el cerrojo del clon tomado hasta el final.
+fn ejecutar(g: &Git, dir: &Path) -> Result<Informe, Informe> {
     let (principal, comun, _cerrojo) = abrir_clon(g, dir)?;
+    let (m, merge) = leer(g, &principal, &comun)?;
+    // Fase 1: solo objetos.
+    let (revert, nuevo) = revertir(g, &principal, &merge)?;
+    let congelada = congelar(g, &principal, &m, &revert)?;
+    // Fase 2: lo local y despues la red.
+    if nuevo {
+        git::exigir(
+            g,
+            &principal,
+            NOMBRE,
+            Subcomando::Branch,
+            &[RAMA_DESHACER, &revert],
+        )?;
+    }
+    adelantar_estado(g, &principal, &congelada)?;
+    aplicar::desmontar(g, &principal, &m).map_err(|(paso, i)| i.con("paso", paso))?;
+    aplicar::publicar_ramas(
+        g,
+        &principal,
+        &[(RAMA_ESTADO, &congelada), (RAMA_DESHACER, &revert)],
+        "--deshacer",
+    )?;
+    Ok(aplicar::pr_pendiente(
+        None,
+        RAMA_DESHACER,
+        &m.rama,
+        &txt::DESHACER_PR,
+    ))
+}
+
+/// La fase de lectura: el marcador de una migracion terminada (con las
+/// puntas de sus dos ramas) y el merge de su `actualizar/formato-2` en la
+/// rama base.
+fn leer(g: &Git, principal: &Path, comun: &Path) -> Result<(Marcador, Merge), Informe> {
     let sin_migracion = || {
         Informe::nuevo(NOMBRE, Resultado::Rechazada)
             .con("motivo", "sin-migracion")
             .diagnostico(
                 Mensaje::nuevo(&txt::SIN_MIGRACION)
-                    .con("ruta", marcador::ruta(&comun).display().to_string()),
+                    .con("ruta", marcador::ruta(comun).display().to_string()),
             )
     };
-    // Sin la punta de `actualizar/formato-2` no hay merge que buscar: un
-    // marcador `completa` siempre la tiene (TASK-199).
-    let m = match marcador::leer(&comun)? {
-        Some(m) if m.completa && m.formato2.is_some() => m,
+    // Sin la punta de `actualizar/formato-2` no hay merge que buscar, ni
+    // rama de estado que congelar sin la suya: un marcador `completa`
+    // siempre las tiene (TASK-199).
+    let m = match marcador::leer(comun)? {
+        Some(m) if m.completa && m.formato2.is_some() && m.estado.is_some() => m,
         _ => return Err(sin_migracion()),
     };
-    let merge = localizar_merge(g, &principal, &m)?;
+    let merge = localizar_merge(g, principal, &m)?;
     Ok((m, merge))
 }
 
 /// El merge de la migracion de `m`: en `git log --first-parent --merges`
 /// de `origin/<m.rama>` y despues de la `<m.rama>` local, acotado con
-/// `^<m.sha>`, el primero cuyo segundo padre es `m.formato2`. `tc2` no hace
-/// `fetch` (decision 2 de TASK-200). Sin el (aun sin merge, `origin`
-/// desactualizado, squash o rebase): `rechazada motivo=sin-merge`.
-fn localizar_merge(g: &Git, principal: &Path, m: &Marcador) -> Result<String, Informe> {
+/// `^<m.sha>`, el primero cuyo segundo padre es `m.formato2`, con la punta
+/// en la que se encontro. `tc2` no hace `fetch` (decision 2 de TASK-200).
+/// Sin el (aun sin merge, `origin` desactualizado, squash o rebase):
+/// `rechazada motivo=sin-merge`.
+fn localizar_merge(g: &Git, principal: &Path, m: &Marcador) -> Result<Merge, Informe> {
     let formato2 = m.formato2.as_deref().unwrap_or_default();
     // `^<m.sha>` solo acota el coste del recorrido: el merge de la
     // migracion es posterior a `m.sha`, asi que no cambia el resultado.
     let acotado = format!("^{}", m.sha);
-    for punta in [
+    for rama in [
         format!("refs/remotes/origin/{}", m.rama),
         format!("refs/heads/{}", m.rama),
     ] {
-        if git::commit_de(g, principal, NOMBRE, &punta)?.is_none() {
+        let Some(punta) = git::commit_de(g, principal, NOMBRE, &rama)? else {
             continue;
-        }
+        };
         let log = git::exigir(
             g,
             principal,
@@ -100,8 +144,8 @@ fn localizar_merge(g: &Git, principal: &Path, m: &Marcador) -> Result<String, In
             let _primero = campos.next()?;
             (campos.next()? == formato2).then(|| sha.to_owned())
         });
-        if let Some(merge) = merge {
-            return Ok(merge);
+        if let Some(sha) = merge {
+            return Ok(Merge { sha, punta });
         }
     }
     Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
@@ -114,12 +158,103 @@ fn localizar_merge(g: &Git, principal: &Path, m: &Marcador) -> Result<String, In
         ))
 }
 
+/// El trailer del revert del merge `sha`.
+fn deshace(sha: &str) -> String {
+    format!("Deshace: {sha}")
+}
+
+/// El trailer de la congelacion por el revert `sha`.
+fn congelada_por(sha: &str) -> String {
+    format!("Congelada-por: {sha}")
+}
+
+/// El revert del merge y si hay que crear su rama. Una
+/// `actualizar/deshacer` local con `Deshace: <merge>` es el de una vez
+/// anterior y se reutiliza; sin esa linea, `rechazada
+/// motivo=deshacer-existente`. Si no existe, `git revert -m 1 <merge>`
+/// sobre `merge.punta` sin tocar arbol de trabajo ni indice: el arbol de
+/// `merge-tree --merge-base=<merge> <punta> <merge>^1` (con conflictos,
+/// `rechazada motivo=conflicto`) en un `commit-tree` con padre la punta.
+/// Solo escribe objetos.
+fn revertir(g: &Git, principal: &Path, merge: &Merge) -> Result<(String, bool), Informe> {
+    let trailer = deshace(&merge.sha);
+    let local = format!("refs/heads/{RAMA_DESHACER}");
+    if let Some(r) = git::commit_de(g, principal, NOMBRE, &local)? {
+        if lleva_trailer(g, principal, &r, &trailer)? {
+            return Ok((r, false));
+        }
+        return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
+            .con("motivo", "deshacer-existente")
+            .con("rama", RAMA_DESHACER)
+            .diagnostico(
+                Mensaje::nuevo(&txt::DESHACER_EXISTENTE)
+                    .con("rama", RAMA_DESHACER)
+                    .con("merge", merge.sha.as_str()),
+            ));
+    }
+    let base = format!("--merge-base={}", merge.sha);
+    let primer_padre = format!("{}^1", merge.sha);
+    let Some(arbol) =
+        git::arbol_de_fusion(g, principal, NOMBRE, &[&base, &merge.punta, &primer_padre])?
+    else {
+        return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
+            .con("motivo", "conflicto")
+            .con("merge", merge.sha.as_str())
+            .diagnostico(
+                Mensaje::nuevo(&txt::CONFLICTO_DESHACER)
+                    .con("merge", merge.sha.as_str())
+                    .con("punta", merge.punta.as_str()),
+            ));
+    };
+    let mensaje = format!("taskcodetwo: deshace la migracion a formato 2\n\n{trailer}\n");
+    let revert = git::exigir(
+        g,
+        principal,
+        NOMBRE,
+        Subcomando::CommitTree,
+        &[&arbol, "-p", &merge.punta, "-m", &mensaje],
+    )?;
+    Ok((revert.trim().to_owned(), true))
+}
+
+/// El commit que congela la rama de estado: sobre su punta local (o la del
+/// marcador si no esta), con el mismo arbol y `Congelada-por: <revert>`.
+/// Si la punta ya lleva esa linea (una vez anterior), es ella. Solo
+/// escribe objetos; la rama la adelanta la fase 2.
+fn congelar(g: &Git, principal: &Path, m: &Marcador, revert: &str) -> Result<String, Informe> {
+    let trailer = congelada_por(revert);
+    let local = git::commit_de(g, principal, NOMBRE, &format!("refs/heads/{RAMA_ESTADO}"))?;
+    let punta = match local.or_else(|| m.estado.clone()) {
+        Some(p) => p,
+        None => {
+            return Err(
+                Informe::nuevo(NOMBRE, Resultado::Error).con("motivo", "sin-rama-de-estado")
+            );
+        }
+    };
+    if lleva_trailer(g, principal, &punta, &trailer)? {
+        return Ok(punta);
+    }
+    let arbol = format!("{punta}^{{tree}}");
+    let mensaje = format!("taskcodetwo: rama de estado congelada\n\n{trailer}\n");
+    Ok(git::exigir(
+        g,
+        principal,
+        NOMBRE,
+        Subcomando::CommitTree,
+        &[&arbol, "-p", &punta, "-m", &mensaje],
+    )?
+    .trim()
+    .to_owned())
+}
+
 #[cfg(test)]
 #[allow(clippy::unwrap_used)]
 mod tests {
     use super::*;
-    use crate::git::prueba::sh;
+    use crate::git::prueba::{Carpeta, sh};
     use crate::migrar::historia::tests::repo_016;
+    use std::path::PathBuf;
 
     /// C2 de TASK-200a: sin marcador, con uno que no dice `completa` o con
     /// uno `completa` sin la punta de `actualizar/formato-2`,
@@ -193,4 +328,147 @@ mod tests {
             texto
         );
     }
+
+    /// `repo_016` con un bare vacio como `origin`, una rama de estado
+    /// huerfana, `actualizar/formato-2` (un commit que quita `tareas/`)
+    /// mergeada con `--no-ff` en `develop` y el marcador `completa` con sus
+    /// SHA: la carpeta, el puerto, el repo, el bare, la punta de estado y
+    /// el merge.
+    fn mergeado(nombre: &str) -> (Carpeta, Git, PathBuf, PathBuf, String, String) {
+        let (d, g) = repo_016(nombre);
+        let r = d.join("repo");
+        let comun = r.join(".git");
+        let base = sh(&d, &r, &["rev-parse", "HEAD"]).unwrap();
+        sh(
+            &d,
+            &d,
+            &["init", "-q", "--bare", "-b", "develop", "remoto.git"],
+        )
+        .unwrap();
+        let b = d.join("remoto.git");
+        sh(&d, &r, &["remote", "add", "origin", b.to_str().unwrap()]).unwrap();
+        let estado = sh(
+            &d,
+            &r,
+            &["commit-tree", &format!("{base}:tareas"), "-m", "estado"],
+        )
+        .unwrap();
+        sh(&d, &r, &["branch", "taskcodetwo/tareas", &estado]).unwrap();
+        sh(&d, &r, &["switch", "-q", "-c", "actualizar/formato-2"]).unwrap();
+        sh(&d, &r, &["rm", "-q", "-r", "tareas"]).unwrap();
+        sh(&d, &r, &["commit", "-q", "-m", "formato 2"]).unwrap();
+        let formato2 = sh(&d, &r, &["rev-parse", "HEAD"]).unwrap();
+        sh(&d, &r, &["switch", "-q", "develop"]).unwrap();
+        sh(
+            &d,
+            &r,
+            &[
+                "merge",
+                "-q",
+                "--no-ff",
+                "-m",
+                "merge",
+                "actualizar/formato-2",
+            ],
+        )
+        .unwrap();
+        let merge = sh(&d, &r, &["rev-parse", "HEAD"]).unwrap();
+        Marcador {
+            version: marcador::VERSION,
+            plan: "a".repeat(64),
+            rama: "develop".into(),
+            sha: base,
+            exclude_tareas: true,
+            formato2: Some(formato2),
+            estado: Some(estado.clone()),
+            completa: true,
+        }
+        .escribir(&comun)
+        .unwrap();
+        (d, g, r, b, estado, merge)
+    }
+
+    /// C3 de TASK-200b: con un merge `--no-ff` de `actualizar/formato-2` en
+    /// `develop` y el marcador `completa`, dos `--deshacer` dan la misma
+    /// linea `esperando motivo=pr`; las refs locales y las del bare quedan
+    /// en los mismos SHA y hay un solo commit `Congelada-por:` sobre la
+    /// punta de estado del marcador: repetir solo republica.
+    #[test]
+    fn repetir_solo_republica() {
+        let (d, g, r, b, estado, _) = mergeado("deshacer-repetir");
+        let ramas = ["actualizar/deshacer", "taskcodetwo/tareas"];
+        let foto = || {
+            ramas.map(|rama| {
+                let local = sh(&d, &r, &["rev-parse", &format!("refs/heads/{rama}")]).unwrap();
+                let remota = sh(&d, &b, &["rev-parse", &format!("refs/heads/{rama}")]).unwrap();
+                assert_eq!(local, remota, "{rama}");
+                local
+            })
+        };
+        let primera = orden(&g, &r);
+        assert_eq!(primera.resultado, Resultado::Esperando, "{primera:?}");
+        let antes = foto();
+        let segunda = orden(&g, &r);
+        assert_eq!(segunda.linea(), primera.linea());
+        assert_eq!(foto(), antes);
+        let congelada = &antes[1];
+        assert_eq!(
+            sh(&d, &r, &["rev-parse", &format!("{congelada}^")]).unwrap(),
+            estado
+        );
+        assert_eq!(
+            sh(
+                &d,
+                &r,
+                &["rev-list", "--count", &format!("{estado}..{congelada}")]
+            )
+            .unwrap(),
+            "1"
+        );
+        assert!(
+            sh(&d, &r, &["log", "-1", "--format=%B", congelada])
+                .unwrap()
+                .contains(&format!("Congelada-por: {}", antes[0]))
+        );
+    }
+
+    /// Riesgos de TASK-200b: una `actualizar/deshacer` local sin
+    /// `Deshace: <merge>` da `rechazada motivo=deshacer-existente`, y un
+    /// revert con conflictos (un commit posterior vuelve a crear
+    /// `tareas/ROADMAP.md` con otro contenido) `rechazada
+    /// motivo=conflicto merge=<merge>`; ninguno toca refs (clon y bare),
+    /// `status` ni worktrees.
+    #[test]
+    fn existente_y_conflicto_no_tocan_nada() {
+        let (d, g, r, b, _, merge) = mergeado("deshacer-rechazos");
+        let foto = || {
+            [
+                sh(&d, &r, &["for-each-ref"]).unwrap(),
+                sh(&d, &b, &["for-each-ref"]).unwrap(),
+                sh(&d, &r, &["status", "--porcelain"]).unwrap(),
+                sh(&d, &r, &["worktree", "list", "--porcelain"]).unwrap(),
+            ]
+        };
+        sh(&d, &r, &["branch", "actualizar/deshacer", "develop"]).unwrap();
+        let antes = foto();
+        let i = orden(&g, &r);
+        assert_eq!(
+            i.linea(),
+            "actualizar rechazada motivo=deshacer-existente rama=actualizar/deshacer"
+        );
+        assert_eq!(foto(), antes);
+
+        sh(&d, &r, &["branch", "-D", "actualizar/deshacer"]).unwrap();
+        std::fs::create_dir_all(r.join("tareas")).unwrap();
+        std::fs::write(r.join("tareas/ROADMAP.md"), "otro\n").unwrap();
+        sh(&d, &r, &["add", "tareas/ROADMAP.md"]).unwrap();
+        sh(&d, &r, &["commit", "-q", "-m", "otro roadmap"]).unwrap();
+        let antes = foto();
+        let i = orden(&g, &r);
+        assert_eq!(
+            i.linea(),
+            format!("actualizar rechazada motivo=conflicto merge={merge}")
+        );
+        assert_eq!(foto(), antes);
+    }
 }
diff --git a/crates/tc2/src/migrar/historia.rs b/crates/tc2/src/migrar/historia.rs
index 4bb19af1..e130fba1 100644
--- a/crates/tc2/src/migrar/historia.rs
+++ b/crates/tc2/src/migrar/historia.rs
@@ -260,6 +260,20 @@ fn trailer(base: &str) -> String {
     format!("Migrado-desde: {base}")
 }
 
+/// Si el mensaje del commit `c` tiene una linea que es `trailer` entera
+/// (sin los espacios de los lados): `Migrado-desde:` en [`raiz`] y
+/// `Deshace:` y `Congelada-por:` en `--deshacer` (TASK-200).
+pub(super) fn lleva_trailer(
+    g: &Git,
+    principal: &Path,
+    c: &str,
+    trailer: &str,
+) -> Result<bool, Informe> {
+    Ok(ge::mensaje_de(g, principal, NOMBRE, c)?
+        .lines()
+        .any(|l| l.trim() == trailer))
+}
+
 /// La historia ya construida sobre `base` cuya punta de formato 2 es
 /// `estado` y cuya rama de formato 2 es `rama_formato2`, releida del repo
 /// sin `git subtree` (TASK-187e): el aplanado es `estado` o su padre (si
@@ -275,19 +289,16 @@ pub fn raiz(
     rama_formato2: &str,
 ) -> Result<Option<Historia>, Informe> {
     let commit = |r: &str| git::commit_de(g, principal, NOMBRE, r);
-    let lleva_trailer = |c: &str| -> Result<bool, Informe> {
-        Ok(ge::mensaje_de(g, principal, NOMBRE, c)?
-            .lines()
-            .any(|l| l.trim() == trailer(base)))
-    };
+    let del_base = trailer(base);
+    let con_trailer = |c: &str| lleva_trailer(g, principal, c, &del_base);
     let Some(formato2) = commit(estado)? else {
         return Ok(None);
     };
-    let aplanado = if lleva_trailer(&formato2)? {
+    let aplanado = if con_trailer(&formato2)? {
         formato2.clone()
     } else {
         match commit(&format!("{formato2}^"))? {
-            Some(p) if lleva_trailer(&p)? => p,
+            Some(p) if con_trailer(&p)? => p,
             _ => return Ok(None),
         }
     };
@@ -332,7 +343,16 @@ pub fn fijar(g: &Git, principal: &Path, h: &Historia) -> Result<(), Informe> {
             &[RAMA_FORMATO_2, &h.rama_formato2],
         )?;
     }
-    match crate::estado::adelantar(g, principal, &h.formato2).map_err(|i| i.renombrado(NOMBRE))? {
+    adelantar_estado(g, principal, &h.formato2)
+}
+
+/// Lleva `taskcodetwo/tareas` (y `tareas/` si esta montada) a `sha` solo
+/// por fast-forward ([`crate::estado::adelantar`]); ya en `sha`, no hace
+/// nada. Si no puede (diverge, `tareas/` con cambios), `rechazada
+/// motivo=rama-de-estado`. Lo usan [`fijar`] y la congelacion de
+/// `--deshacer` (TASK-200).
+pub(super) fn adelantar_estado(g: &Git, principal: &Path, sha: &str) -> Result<(), Informe> {
+    match crate::estado::adelantar(g, principal, sha).map_err(|i| i.renombrado(NOMBRE))? {
         Tareas::SinMontar | Tareas::AlDia => Ok(()),
         otra => Err(rechazada(
             "rama-de-estado",
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-200b/tarea.md                                                     | 48 ------------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-200b/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-200b/planificacion/plan-final.md                 |  0
 tareas/02-en-curso/TASK-200b/tarea.md                                                      | 75 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 75 insertions(+), 48 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/actualizar_proyecto.rs"
````

````
crates/tc2/tests/actualizar_proyecto.rs | 237 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++------------------
 1 file changed, 210 insertions(+), 27 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Merge` (crates/tc2/src/migrar/deshacer.rs:48) ~ `Merge` (crates/tc2/src/git/notas.rs:79), `merge` (crates/tc2/src/lote/primer_padre.rs:136), `merges` (crates/tc2/tests/plataforma_e2e.rs:1150)
- `ejecutar` (crates/tc2/src/migrar/deshacer.rs:54) ~ `ejecutar` (crates/tc2/src/estado/transaccion.rs:242), `ejecutar` (crates/tc2/src/git/puerto.rs:444), `ejecutar` (crates/tc2/src/lib.rs:119) y 2 mas
- `leer` (crates/tc2/src/migrar/deshacer.rs:89) ~ `leer` (crates/tc2/src/config/mod.rs:476), `leer` (crates/tc2/src/estado/dueno.rs:100), `leer` (crates/tc2/src/estado/frescura.rs:211) y 32 mas
- `adelantar_estado` (crates/tc2/src/migrar/historia.rs:354) ~ `adelantar_editada` (crates/tc2/src/roadmap/mod.rs:601)

