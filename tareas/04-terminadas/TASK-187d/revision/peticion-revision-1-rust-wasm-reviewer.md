# Peticion de revision — TASK-187d (ronda 1)

- Tarea: TASK-187d — comprobar HEAD, switch y montaje (55 min; criterio 4, y 2 y 3 desde el switch) (parte d de TASK-187)
- Rama revisada: feature/task-187-transaccion-vuelta-atras-y-reanudacion-d
- Rama base: develop
- Commit revisado (HEAD): 0d47a97858f5bac0942f928ed1919d62e4e7a44f
- Fecha: 2026-12-12
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-187d (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-187d/tarea.md
- tareas/03-en-revision/TASK-187d/planificacion/
- crates/tc2/src/desinstalar/proyecto.rs
- crates/tc2/src/estado/mod.rs
- crates/tc2/src/estado/montaje.rs
- crates/tc2/src/git/mod.rs
- crates/tc2/src/git/worktree.rs
- crates/tc2/src/i18n/catalogo/actualizar.rs
- crates/tc2/src/i18n/guarda.rs
- crates/tc2/src/migrar.rs
- crates/tc2/src/migrar/aplicar.rs
- crates/tc2/tests/actualizar_proyecto.rs

## Commits a revisar (git log develop..HEAD)

````
0d47a978 chore(TASK-187d): autorrevision
f1c70df0 test(TASK-187d): el mismo plan tras la vuelta atras del montaje
81c0991b feat(TASK-187d): comprobar HEAD, switch y montaje con vuelta atras
810877d7 chore(TASK-187d): tarea en curso
805a0bfe merge(TASK-187d): develop en feature/task-187-transaccion-vuelta-atras-y-reanudacion-d para seguir con la parte
````

## Diff de tu dominio (10 fichero(s) de 11; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/desinstalar/proyecto.rs b/crates/tc2/src/desinstalar/proyecto.rs
index 919f1ee2..4babdb68 100644
--- a/crates/tc2/src/desinstalar/proyecto.rs
+++ b/crates/tc2/src/desinstalar/proyecto.rs
@@ -20,7 +20,6 @@ use crate::huella::{self, RAMA_ESTADO};
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::desinstalar as txt;
 use crate::lectura::opcional;
-use crate::plan_dato::externo;
 
 /// Si la carpeta `dir` esta dentro de `ruta` (o es ella).
 fn dentro(dir: &Path, ruta: &Path) -> bool {
@@ -371,10 +370,7 @@ pub(super) fn cerrojo_libre(c: &Contexto<'_>) -> Result<(), Informe> {
 // hueco `{error}` de `FALLO_AL_APLICAR` (A7-07): se traduce al escribir.
 
 pub(super) fn quitar_worktree(git: &Git, principal: &Path, ruta: &Path) -> Result<(), Mensaje> {
-    let r = ruta.to_str().ok_or_else(|| externo(t(ruta)))?;
-    exigir(git, principal, NOMBRE, Subcomando::Worktree, &["remove", r])
-        .map(|_| ())
-        .map_err(|i| i.mensaje())
+    crate::git::quitar_en(git, principal, NOMBRE, ruta).map_err(|i| i.mensaje())
 }
 
 pub(super) fn podar(git: &Git, principal: &Path) -> Result<(), Mensaje> {
diff --git a/crates/tc2/src/estado/mod.rs b/crates/tc2/src/estado/mod.rs
index 44814578..6c7c5e70 100644
--- a/crates/tc2/src/estado/mod.rs
+++ b/crates/tc2/src/estado/mod.rs
@@ -41,7 +41,7 @@ pub use dueno::{AnotacionConDueno, Dueno, con_arreglo, con_dueno, tarea_propia};
 pub use frescura::{Frescura, Marca, Remoto, hace, sincronizado_texto};
 pub(crate) use lectura::referencia_de_lectura;
 pub use lectura::{Estado, Local, Vista, leer, leer_fresco, local_de, sincronizado_en};
-pub use montaje::{Previsto, montar, montar_con, previsto};
+pub use montaje::{Previsto, montar, montar_bajo, montar_con, previsto};
 pub use tareas::{
     Leida, cambio_de_fase, de_otra_persona, es_tarea_md, leidas, por_estado, tarea_de, tareas,
 };
diff --git a/crates/tc2/src/estado/montaje.rs b/crates/tc2/src/estado/montaje.rs
index 10409406..0d43e422 100644
--- a/crates/tc2/src/estado/montaje.rs
+++ b/crates/tc2/src/estado/montaje.rs
@@ -156,6 +156,34 @@ pub fn montar_con(git: &Git, dir: &Path, politica: Politica) -> Informe {
     paso(git, dir, politica, true).unwrap_or_else(|i| i.renombrado(OP))
 }
 
+/// Como [`montar`], con el cerrojo del clon ya tomado por quien llama
+/// (`tc2 actualizar --plan`, TASK-187d): no lo toma otra vez, que esperaria
+/// a si mismo. No crea la rama: si no existe, error `RAMA_SIGUE_SIN_EXISTIR`
+/// (la migracion la crea antes con `fijar`). `_cerrojo` solo prueba que hay
+/// un cerrojo tomado; debe ser el del clon de `dir`.
+pub fn montar_bajo(git: &Git, dir: &Path, _cerrojo: &Cerrojo) -> Informe {
+    let hecho = localizar_principal(git, dir).and_then(|principal| {
+        let comun = dir_comun(git, &principal, OP)?;
+        match bajo_cerrojo(git, &principal, &comun)? {
+            Montaje::Hecho(i) => Ok(i),
+            Montaje::Crear => Err(rama_sin_crear()),
+        }
+    });
+    hecho.unwrap_or_else(|i| i.renombrado(OP))
+}
+
+fn rama_sin_crear() -> Informe {
+    Informe::nuevo(OP, Resultado::Error)
+        .diagnostico(Mensaje::nuevo(&txt::RAMA_SIGUE_SIN_EXISTIR).con("rama", RAMA))
+}
+
+/// Lo que deja [`bajo_cerrojo`]: el informe del montaje, o que falta crear
+/// la rama (eso lo decide quien tiene el cerrojo).
+enum Montaje {
+    Hecho(Informe),
+    Crear,
+}
+
 /// `puede_crear`: si puede crear la rama con una transaccion; tras crearla
 /// se vuelve a entrar una vez, ya sin poder crear, para montarla.
 fn paso(git: &Git, dir: &Path, politica: Politica, puede_crear: bool) -> Result<Informe, Informe> {
@@ -175,6 +203,30 @@ fn paso(git: &Git, dir: &Path, politica: Politica, puede_crear: bool) -> Result<
                 .diagnostico(Mensaje::nuevo(&txt::CERROJO_ERROR).con("error", e.to_string())));
         }
     };
+    match bajo_cerrojo(git, &principal, &comun)? {
+        Montaje::Hecho(i) => Ok(i),
+        Montaje::Crear if !puede_crear => Err(rama_sin_crear()),
+        Montaje::Crear => {
+            // La transaccion toma el cerrojo ella misma: se suelta antes y,
+            // creada la rama, se vuelve a empezar para montarla.
+            drop(cerrojo);
+            // Inicializar no lleva ROADMAP: el primero lo escribe la primera
+            // operacion (con la zona de por defecto).
+            let mut c = Contexto::nuevo(git, &principal, &ninguna, None);
+            c.politica = politica;
+            let i = transaccion(&c, &Inicializar);
+            if !i.resultado.es_exito() {
+                return Ok(i.renombrado(OP));
+            }
+            paso(git, dir, politica, false)
+        }
+    }
+}
+
+/// El montaje con el cerrojo del clon `comun` ya tomado: clasifica, trae la
+/// rama del remoto si hace falta y la monta; si no existe en ningun sitio,
+/// [`Montaje::Crear`].
+fn bajo_cerrojo(git: &Git, principal: &Path, comun: &Path) -> Result<Montaje, Informe> {
     let carpeta = principal.join(CARPETA);
     let ok = |r: Resultado, commit: Option<String>| {
         let i = Informe::nuevo(OP, r).con("rama", RAMA).con("ruta", CARPETA);
@@ -184,41 +236,45 @@ fn paso(git: &Git, dir: &Path, politica: Politica, puede_crear: bool) -> Result<
         }
     };
 
-    let previsto = previsto_en(git, &principal)?;
+    let previsto = previsto_en(git, principal)?;
     match &previsto {
         Previsto::Montada => {
-            excluir(git, &principal, OP, &format!("/{CARPETA}/"))?;
-            return Ok(ok(Resultado::SinCambios, None));
+            excluir(git, principal, OP, &format!("/{CARPETA}/"))?;
+            return Ok(Montaje::Hecho(ok(Resultado::SinCambios, None)));
         }
         Previsto::OtraRuta(ruta) => {
-            return Ok(Informe::nuevo(OP, Resultado::Rechazada)
-                .con("rama", RAMA)
-                .con("motivo", "montada-en-otra-ruta")
-                .diagnostico(
-                    Mensaje::nuevo(&txt::MONTADA_EN_OTRA_RUTA)
-                        .con("rama", RAMA)
-                        .con("ruta", ruta.display().to_string()),
-                ));
+            return Ok(Montaje::Hecho(
+                Informe::nuevo(OP, Resultado::Rechazada)
+                    .con("rama", RAMA)
+                    .con("motivo", "montada-en-otra-ruta")
+                    .diagnostico(
+                        Mensaje::nuevo(&txt::MONTADA_EN_OTRA_RUTA)
+                            .con("rama", RAMA)
+                            .con("ruta", ruta.display().to_string()),
+                    ),
+            ));
         }
         Previsto::Ocupada => {
-            return Ok(Informe::nuevo(OP, Resultado::Rechazada)
-                .con("ruta", CARPETA)
-                .con("motivo", "tareas-ocupada")
-                .diagnostico(Mensaje::nuevo(&txt::CARPETA_OCUPADA).con("carpeta", CARPETA)));
+            return Ok(Montaje::Hecho(
+                Informe::nuevo(OP, Resultado::Rechazada)
+                    .con("ruta", CARPETA)
+                    .con("motivo", "tareas-ocupada")
+                    .diagnostico(Mensaje::nuevo(&txt::CARPETA_OCUPADA).con("carpeta", CARPETA)),
+            ));
         }
-        Previsto::SinRed(detalle) => return Ok(sin_red(detalle)),
-        Previsto::Denegada(f, detalle) => return Ok(denegada(*f, detalle)),
+        Previsto::SinRed(detalle) => return Ok(Montaje::Hecho(sin_red(detalle))),
+        Previsto::Denegada(f, detalle) => return Ok(Montaje::Hecho(denegada(*f, detalle))),
         Previsto::Local | Previsto::DelRemoto | Previsto::Crear => {}
     }
     // Un registro de la rama cuya carpeta se borro impide volver a montarla.
-    if worktrees(git, &principal, OP)?
+    if worktrees(git, principal, OP)?
         .iter()
         .any(|w| w.rama.as_deref() == Some(RAMA) && !w.ruta.exists())
     {
-        exigir(git, &principal, OP, Subcomando::Worktree, &["prune"])?;
+        exigir(git, principal, OP, Subcomando::Worktree, &["prune"])?;
     }
 
-    let remoto = hay_remoto(git, &principal, OP)?;
+    let remoto = hay_remoto(git, principal, OP)?;
     let local = format!("refs/heads/{RAMA}");
     let remota = format!("refs/remotes/{REMOTO}/{RAMA}");
 
@@ -226,34 +282,21 @@ fn paso(git: &Git, dir: &Path, politica: Politica, puede_crear: bool) -> Result<
     if previsto == Previsto::DelRemoto {
         // El mismo `fetch` que la transaccion y la lectura fresca: con
         // exito renueva la marca de la ultima sincronizacion.
-        let marca = Marca::en(&comun);
-        match traer_estado(git, &principal, &marca, crate::fecha::ahora())?.repartir(OP)? {
+        let marca = Marca::en(comun);
+        match traer_estado(git, principal, &marca, crate::fecha::ahora())?.repartir(OP)? {
             Repartida::Hecha => {
-                exigir(git, &principal, OP, Subcomando::Branch, &[RAMA, &remota])?;
+                exigir(git, principal, OP, Subcomando::Branch, &[RAMA, &remota])?;
             }
             // Desaparecio del remoto entre la lectura y el fetch.
             Repartida::SinRama => crear = true,
-            Repartida::SinRed { primera } => return Ok(sin_red(&primera)),
-            Repartida::Denegada { fallo, primera, .. } => return Ok(denegada(fallo, &primera)),
+            Repartida::SinRed { primera } => return Ok(Montaje::Hecho(sin_red(&primera))),
+            Repartida::Denegada { fallo, primera, .. } => {
+                return Ok(Montaje::Hecho(denegada(fallo, &primera)));
+            }
         }
     }
     if crear {
-        if !puede_crear {
-            return Err(Informe::nuevo(OP, Resultado::Error)
-                .diagnostico(Mensaje::nuevo(&txt::RAMA_SIGUE_SIN_EXISTIR).con("rama", RAMA)));
-        }
-        // La transaccion toma el cerrojo ella misma: se suelta antes y,
-        // creada la rama, se vuelve a empezar para montarla.
-        drop(cerrojo);
-        // Inicializar no lleva ROADMAP: el primero lo escribe la primera
-        // operacion (con la zona de por defecto).
-        let mut c = Contexto::nuevo(git, &principal, &ninguna, None);
-        c.politica = politica;
-        let i = transaccion(&c, &Inicializar);
-        if !i.resultado.es_exito() {
-            return Ok(i.renombrado(OP));
-        }
-        return paso(git, dir, politica, false);
+        return Ok(Montaje::Crear);
     }
 
     let ruta = carpeta.to_str().ok_or_else(|| {
@@ -261,17 +304,17 @@ fn paso(git: &Git, dir: &Path, politica: Politica, puede_crear: bool) -> Result<
     })?;
     exigir(
         git,
-        &principal,
+        principal,
         OP,
         Subcomando::Worktree,
         &["add", "-q", ruta, RAMA],
     )?;
-    excluir(git, &principal, OP, &format!("/{CARPETA}/"))?;
+    excluir(git, principal, OP, &format!("/{CARPETA}/"))?;
     if remoto
-        && let Some(r) = commit_de(git, &principal, OP, &remota)?
-        && let Some(l) = commit_de(git, &principal, OP, &local)?
+        && let Some(r) = commit_de(git, principal, OP, &remota)?
+        && let Some(l) = commit_de(git, principal, OP, &local)?
         && l != r
-        && es_ancestro(git, &principal, OP, &l, &r)?
+        && es_ancestro(git, principal, OP, &l, &r)?
     {
         // Lo publicado va por delante de la rama local: fast-forward.
         let _ = correr(
@@ -283,7 +326,7 @@ fn paso(git: &Git, dir: &Path, politica: Politica, puede_crear: bool) -> Result<
         );
     }
     let head = commit_de(git, &carpeta, OP, "HEAD")?;
-    Ok(ok(Resultado::Ok, head))
+    Ok(Montaje::Hecho(ok(Resultado::Ok, head)))
 }
 
 fn sin_red(detalle: &str) -> Informe {
diff --git a/crates/tc2/src/git/mod.rs b/crates/tc2/src/git/mod.rs
index 2bdbcaec..fe4271a5 100644
--- a/crates/tc2/src/git/mod.rs
+++ b/crates/tc2/src/git/mod.rs
@@ -42,6 +42,7 @@ pub use remoto::{
     fetch, push,
 };
 pub use tag::{es_tag_de_release, tag_anotado, ultimo_tag};
+pub(crate) use worktree::quitar_en;
 pub use worktree::{quitar_worktree, worktree_publicado};
 
 use std::path::{Component, Path, PathBuf};
diff --git a/crates/tc2/src/git/worktree.rs b/crates/tc2/src/git/worktree.rs
index d5ebb41a..d1726786 100644
--- a/crates/tc2/src/git/worktree.rs
+++ b/crates/tc2/src/git/worktree.rs
@@ -101,3 +101,13 @@ fn quitar(git: &Git, dir: &Path, id: &str) -> Paso<Informe> {
         .con("id", id)
         .con("rama", rama.as_str()))
 }
+
+/// Quita el worktree de `ruta` sin forzar (el puerto no deja `--force`):
+/// con cambios o bloqueado, git lo rechaza y el fallo vuelve con `op`. Lo
+/// usan `tc2 desinstalar` y la vuelta atras de `tc2 actualizar`.
+pub(crate) fn quitar_en(git: &Git, principal: &Path, op: &str, ruta: &Path) -> Paso<()> {
+    let r = ruta.to_str().ok_or_else(|| {
+        Informe::nuevo(op, Resultado::Error).diagnostico(&txt::RUTA_WORKTREE_NO_UTF8)
+    })?;
+    exigir(git, principal, op, Subcomando::Worktree, &["remove", r]).map(|_| ())
+}
diff --git a/crates/tc2/src/i18n/catalogo/actualizar.rs b/crates/tc2/src/i18n/catalogo/actualizar.rs
index fa38bc17..37c6eb10 100644
--- a/crates/tc2/src/i18n/catalogo/actualizar.rs
+++ b/crates/tc2/src/i18n/catalogo/actualizar.rs
@@ -143,8 +143,12 @@ crate::i18n::textos! {
         en: "the marker {ruta} cannot be understood ({error}): nothing was touched. Open it by hand: if its SHAs can still be read, delete the branches {formato2} and {estado} only if they are still at them; if not, compare those branches with git log before deleting them. Then remove /tareas/ from .git/info/exclude if you did not add it, delete .git/subtree-cache and the marker folder, and run --simular again",
     }
     DESHACER_A_MANO {
-        es: "Para deshacerla a mano: borra las ramas {formato2} y {estado} si siguen en los SHA de \"formato2\" y \"estado\" del marcador {ruta} (git update-ref -d refs/heads/<rama> <sha>), quita la linea /tareas/ de .git/info/exclude si \"exclude_tareas\" es true, y borra .git/subtree-cache y la carpeta del marcador; despues repite --simular",
-        en: "To undo it by hand: delete the branches {formato2} and {estado} if they are still at the \"formato2\" and \"estado\" SHAs of the marker {ruta} (git update-ref -d refs/heads/<branch> <sha>), remove the /tareas/ line from .git/info/exclude if \"exclude_tareas\" is true, and delete .git/subtree-cache and the marker folder; then run --simular again",
+        es: "Para deshacerla a mano: si tareas/ es un worktree de {estado}, quitalo sin forzar (git worktree remove tareas); si HEAD esta en {formato2}, vuelve a la rama \"rama\" del marcador (git switch <rama>); borra las ramas {formato2} y {estado} si siguen en los SHA de \"formato2\" y \"estado\" del marcador {ruta} (git update-ref -d refs/heads/<rama> <sha>), quita la linea /tareas/ de .git/info/exclude si \"exclude_tareas\" es true, y borra .git/subtree-cache y la carpeta del marcador; despues repite --simular",
+        en: "To undo it by hand: if tareas/ is a worktree of {estado}, remove it without forcing (git worktree remove tareas); if HEAD is on {formato2}, go back to the \"rama\" branch of the marker (git switch <branch>); delete the branches {formato2} and {estado} if they are still at the \"formato2\" and \"estado\" SHAs of the marker {ruta} (git update-ref -d refs/heads/<branch> <sha>), remove the /tareas/ line from .git/info/exclude if \"exclude_tareas\" is true, and delete .git/subtree-cache and the marker folder; then run --simular again",
+    }
+    HEAD_MOVIDO {
+        es: "HEAD ya no esta en {sha}, el commit de {rama} con el que empezo la migracion: no se cambia de rama; repite --simular",
+        en: "HEAD is no longer at {sha}, the {rama} commit the migration started from: the branch is not switched; run --simular again",
     }
     VUELTA_PARADA {
         es: "la vuelta atras se paro en el paso {paso}: {parada}. {deshacer}",
diff --git a/crates/tc2/src/i18n/guarda.rs b/crates/tc2/src/i18n/guarda.rs
index fb57f385..4320c1fd 100644
--- a/crates/tc2/src/i18n/guarda.rs
+++ b/crates/tc2/src/i18n/guarda.rs
@@ -21,7 +21,6 @@ const EXTERNOS: &[(&str, usize)] = &[
     ("plan_dato.rs", 1),
     // `plan_dato::externo` sobre errores del sistema o de git (A7-07).
     ("desinstalar/mod.rs", 5),
-    ("desinstalar/proyecto.rs", 1),
     // `git::rama::borrar_propia`: la primera linea de error de git al borrar
     // una rama propia (desinstalar y la vuelta atras de actualizar).
     ("git/rama.rs", 1),
diff --git a/crates/tc2/src/migrar.rs b/crates/tc2/src/migrar.rs
index 5a57629b..b5fba9fa 100644
--- a/crates/tc2/src/migrar.rs
+++ b/crates/tc2/src/migrar.rs
@@ -716,7 +716,7 @@ fn con_acciones(acciones: &[&Accion], fin: Salida, json: bool) -> Salida {
 struct Aplicacion {
     principal: PathBuf,
     comun: PathBuf,
-    _cerrojo: crate::estado::Cerrojo,
+    cerrojo: crate::estado::Cerrojo,
 }
 
 /// Antes de planificar, en este orden: fuera de un repo, el mismo rechazo
@@ -759,14 +759,14 @@ fn preparar_aplicacion(g: &Git, dir: &Path) -> Result<Aplicacion, Informe> {
     Ok(Aplicacion {
         principal,
         comun,
-        _cerrojo: cerrojo,
+        cerrojo,
     })
 }
 
 /// `--plan <hash>` con el plan ya calculado y el cerrojo tomado. Un rechazo
 /// de [`aplicar::validar`] lleva delante las lineas de sus causas y no
 /// escribe nada; si nada lo impide, [`aplicar::ejecutar`] escribe hasta
-/// `fijar` y lo deshace (el ensayo de TASK-187c), y sale `rechazada
+/// `fijar`, cambia y monta, y lo deshace (el ensayo de TASK-187c y 187d), y sale `rechazada
 /// motivo=sin-aplicar` (3), porque esta version aun no aplica (decision de
 /// Carlos: que un script no lo tome por un exito). Ya en formato 2 no hay
 /// nada que aplicar.
@@ -787,7 +787,7 @@ fn orden_plan(
         )
     } else {
         match aplicar::validar(plan, esperado)
-            .and_then(|()| aplicar::ejecutar(g, &a.principal, &a.comun, plan))
+            .and_then(|()| aplicar::ejecutar(g, &a.principal, &a.comun, &a.cerrojo, plan))
         {
             Err(i) => (aplicar::causas(plan, &i), i),
             Ok(()) => (
@@ -845,7 +845,7 @@ mod tests {
         let a = Aplicacion {
             principal: comun.to_path_buf(),
             comun: comun.to_path_buf(),
-            _cerrojo: crate::estado::Cerrojo::tomar(&comun, std::time::Duration::ZERO).unwrap(),
+            cerrojo: crate::estado::Cerrojo::tomar(&comun, std::time::Duration::ZERO).unwrap(),
         };
         let s = orden_plan(&Git::nuevo(), &a, &plan, &"0".repeat(64), false, Idioma::Es);
         assert_eq!(s.codigo, Resultado::SinCambios.codigo(), "{}", s.stdout);
diff --git a/crates/tc2/src/migrar/aplicar.rs b/crates/tc2/src/migrar/aplicar.rs
index 6afc9732..1f833a62 100644
--- a/crates/tc2/src/migrar/aplicar.rs
+++ b/crates/tc2/src/migrar/aplicar.rs
@@ -1,16 +1,18 @@
 //! `tc2 actualizar --plan <hash>` (F9-2, TASK-187b y TASK-187c; ADR F1-12
 //! punto 4): aplica solo el plan que la persona simulo. [`validar`] dice si
 //! se puede; [`ejecutar`] escribe el marcador, la historia y las ramas hasta
-//! `fijar` y, mientras el switch y el montaje (parte d) no existan, lo
-//! deshace entero con [`vuelta_atras`]: un ensayo que deja el repo como
-//! estaba (decision de Carlos en TASK-187c).
+//! `fijar`, cambia a `actualizar/formato-2` y monta `tareas/` (TASK-187d) y,
+//! mientras no haya criterio de salida ni reanudacion, lo deshace entero con
+//! [`vuelta_atras`]: un ensayo que deja el repo como estaba (decisiones de
+//! Carlos en TASK-187c y TASK-187d).
 
 use std::path::Path;
 
 use super::marcador::{self, Marcador};
 use super::{Accion, NOMBRE, Plan, historia};
 use crate::contrato::{Informe, Resultado};
-use crate::git::{self, Git, RamaPropia};
+use crate::estado::Cerrojo;
+use crate::git::{self, Git, RamaPropia, Subcomando};
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::actualizar as txt;
 
@@ -65,10 +67,10 @@ fn config_a_declarar(hash: String) -> Informe {
         .diagnostico(&txt::CONFIG_A_DECLARAR)
 }
 
-/// Aplica `plan`, ya validado, con el cerrojo del clon tomado: marcador,
+/// Aplica `plan`, ya validado, con el `cerrojo` del clon tomado: marcador,
 /// historia ([`historia::construir`]), segunda escritura del marcador con
-/// los SHA de las ramas, [`historia::fijar`] y, de momento, la vuelta atras
-/// entera. La cache de `git subtree` se borra tras `construir`, salga bien o
+/// los SHA de las ramas, [`historia::fijar`], el switch y el montaje
+/// ([`cambiar_y_montar`]) y, de momento, la vuelta atras entera. La cache de `git subtree` se borra tras `construir`, salga bien o
 /// mal (MEN-3 de TASK-186). Un fallo lanza la vuelta atras y sale con su
 /// informe y `vuelta-atras=hecha`, o `vuelta-atras=parada paso=<paso>` si la
 /// vuelta atras no pudo acabar (el marcador se queda).
@@ -76,6 +78,7 @@ pub(super) fn ejecutar(
     g: &Git,
     principal: &Path,
     comun: &Path,
+    cerrojo: &Cerrojo,
     plan: &Plan,
 ) -> Result<(), Informe> {
     // `validar` ya descarto los dos casos: sin commit no hay plan.
@@ -97,7 +100,8 @@ pub(super) fn ejecutar(
         formato2: None,
         estado: None,
     };
-    let hecho = hasta_fijar(g, principal, comun, plan, base, config_2, &mut m);
+    let hecho = hasta_fijar(g, principal, comun, plan, base, config_2, &mut m)
+        .and_then(|()| cambiar_y_montar(g, principal, cerrojo, &m));
     match (hecho, vuelta_atras(g, principal, comun, &m)) {
         (Ok(()), Ok(())) => Ok(()),
         (Err(i), Ok(())) => Err(i.con("vuelta-atras", "hecha")),
@@ -186,13 +190,58 @@ fn con_la_cache<T>(h: Result<T, Informe>, cache: Result<(), Informe>) -> Result<
     }
 }
 
+/// Tras `fijar`: si HEAD ya no es el SHA del marcador (la persona hizo un
+/// commit mientras), `rechazada motivo=head-movido` sin switch; si no, switch
+/// a `actualizar/formato-2` y [`crate::estado::montar_bajo`] con el cerrojo de
+/// aplicar. Un montaje que no es exito es un fallo, con su informe.
+fn cambiar_y_montar(
+    g: &Git,
+    principal: &Path,
+    cerrojo: &Cerrojo,
+    m: &Marcador,
+) -> Result<(), Informe> {
+    let head = git::commit_de(g, principal, NOMBRE, "HEAD")?;
+    if head.as_deref() != Some(m.sha.as_str()) {
+        return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
+            .con("motivo", "head-movido")
+            .con("rama", m.rama.as_str())
+            .diagnostico(
+                Mensaje::nuevo(&txt::HEAD_MOVIDO)
+                    .con("rama", m.rama.as_str())
+                    .con("sha", m.sha.as_str()),
+            ));
+    }
+    cambiar(g, principal, RamaPropia::Formato2.nombre())?;
+    let i = crate::estado::montar_bajo(g, principal, cerrojo);
+    if i.resultado.es_exito() {
+        Ok(())
+    } else {
+        Err(i.renombrado(NOMBRE))
+    }
+}
+
+/// `git switch` a `rama`, sin crearla desde el remoto.
+fn cambiar(g: &Git, principal: &Path, rama: &str) -> Result<(), Informe> {
+    git::exigir(
+        g,
+        principal,
+        NOMBRE,
+        Subcomando::Switch,
+        &["-q", "--no-guess", rama],
+    )
+    .map(|_| ())
+}
+
 /// `<comun>/subtree-cache`, la cache que deja `git subtree split`.
 fn borrar_cache_subtree(comun: &Path) -> Result<(), Informe> {
     let c = comun.join("subtree-cache");
     crate::escritura::borrar_carpeta(&c).map_err(|e| git::rama::informe_de_fichero(NOMBRE, &c, &e))
 }
 
-/// Deshace lo que dice `m`, en orden: las ramas (solo por CAS con los SHA
+/// Deshace lo que dice `m`, en orden: el worktree de la rama de estado (sin
+/// forzar) y la vuelta a la rama previa si HEAD esta en
+/// `actualizar/formato-2` (los dos se deducen del repo, no del marcador:
+/// TASK-187d), las ramas (solo por CAS con los SHA
 /// del marcador: una punta que ya no coincide es `rechazada
 /// motivo=rama-movida` sin borrar), la linea de `info/exclude` si la anadio,
 /// la cache de `git subtree` y la carpeta del marcador, la ultima. Para en el
@@ -203,6 +252,23 @@ pub(super) fn vuelta_atras(
     comun: &Path,
     m: &Marcador,
 ) -> Result<(), (&'static str, Informe)> {
+    // La rama de estado la acaba de crear `fijar`: un worktree suyo es el
+    // del montaje.
+    if m.estado.is_some() {
+        let estado = RamaPropia::Estado.nombre();
+        let wt = git::worktrees(g, principal, NOMBRE).map_err(|i| ("worktree", i))?;
+        if let Some(w) = wt.iter().find(|w| w.rama.as_deref() == Some(estado)) {
+            git::quitar_en(g, principal, NOMBRE, &w.ruta).map_err(|i| ("worktree", i))?;
+        }
+    }
+    let formato2 = RamaPropia::Formato2.nombre();
+    if git::rama_actual(g, principal, NOMBRE)
+        .map_err(|i| ("rama-previa", i))?
+        .as_deref()
+        == Some(formato2)
+    {
+        cambiar(g, principal, &m.rama).map_err(|i| ("rama-previa", i))?;
+    }
     let ramas = [
         (RamaPropia::Estado, m.estado.as_deref()),
         (RamaPropia::Formato2, m.formato2.as_deref()),
@@ -429,4 +495,109 @@ mod tests {
             assert!(!marcador::ruta(&comun).parent().unwrap().exists());
         }
     }
+
+    type Montado = (
+        crate::git::prueba::Carpeta,
+        Git,
+        std::path::PathBuf,
+        Marcador,
+        Cerrojo,
+        String,
+    );
+
+    fn tomar(comun: &Path) -> Cerrojo {
+        Cerrojo::tomar(comun, std::time::Duration::ZERO).unwrap()
+    }
+
+    fn rama(d: &Path, r: &Path) -> String {
+        sh(d, r, &["rev-parse", "--abbrev-ref", "HEAD"]).unwrap()
+    }
+
+    /// Un repo de la 0.16 hasta `fijar`, con el cerrojo tomado, y sus refs
+    /// de antes.
+    fn fijado(nombre: &str) -> Montado {
+        let (d, g) = repo_016(nombre);
+        let (r, base, plan, config_2) = preparar(&d, &g);
+        let comun = r.join(".git");
+        let antes = sh(&d, &r, &["for-each-ref"]).unwrap();
+        let c = tomar(&comun);
+        let mut m = marcador(None, None, true);
+        m.sha = base.clone();
+        hasta_fijar(&g, &r, &comun, &plan, &base, &config_2, &mut m).unwrap();
+        (d, g, r, m, c, antes)
+    }
+
+    /// C1: un commit en la rama de la persona tras simular hace que HEAD ya
+    /// no sea el SHA del marcador: `head-movido` sin switch, la vuelta atras
+    /// hecha y la rama de la persona con su commit.
+    #[test]
+    fn head_movido_aborta_sin_switch() {
+        let (d, g) = repo_016("aplicar-head-movido");
+        let (r, base, mut plan, config_2) = preparar(&d, &g);
+        plan.base = Some(base);
+        plan.config_2 = Some(config_2);
+        sh(&d, &r, &["commit", "-q", "--allow-empty", "-m", "otro"]).unwrap();
+        let nuevo = sh(&d, &r, &["rev-parse", "HEAD"]).unwrap();
+        let antes = sh(&d, &r, &["for-each-ref"]).unwrap();
+        let comun = r.join(".git");
+        let c = tomar(&comun);
+        let e = ejecutar(&g, &r, &comun, &c, &plan).unwrap_err();
+        assert_eq!(e.resultado, Resultado::Rechazada);
+        assert_eq!(e.valor("motivo"), Some("head-movido"));
+        assert_eq!(e.valor("vuelta-atras"), Some("hecha"));
+        assert_eq!(sh(&d, &r, &["for-each-ref"]).unwrap(), antes);
+        assert_eq!(rama(&d, &r), "develop");
+        assert_eq!(sh(&d, &r, &["rev-parse", "HEAD"]).unwrap(), nuevo);
+        assert_eq!(marcador::leer(&comun).unwrap(), None);
+    }
+
+    /// C2 y C3: con el cerrojo de aplicar tomado, switch a
+    /// `actualizar/formato-2` y `tareas/` montada como worktree de la rama de
+    /// estado; la vuelta atras quita el worktree, vuelve a `develop` y deja
+    /// las refs y el arbol como estaban.
+    #[test]
+    fn switch_y_montaje_con_el_cerrojo_tomado() {
+        let (d, g, r, m, c, antes) = fijado("aplicar-montaje");
+        cambiar_y_montar(&g, &r, &c, &m).unwrap();
+        assert_eq!(rama(&d, &r), RamaPropia::Formato2.nombre());
+        let wt = git::worktrees(&g, &r, NOMBRE).unwrap();
+        assert!(
+            wt.iter()
+                .any(|w| w.rama.as_deref() == Some(RamaPropia::Estado.nombre())
+                    && git::misma_ruta(&w.ruta, &r.join("tareas"))),
+            "{wt:?}"
+        );
+        vuelta_atras(&g, &r, &r.join(".git"), &m).unwrap();
+        assert_eq!(rama(&d, &r), "develop");
+        assert_eq!(sh(&d, &r, &["for-each-ref"]).unwrap(), antes);
+        assert_eq!(sh(&d, &r, &["status", "--porcelain"]).unwrap(), "");
+        assert_eq!(git::worktrees(&g, &r, NOMBRE).unwrap().len(), 1);
+    }
+
+    /// C2: un montaje que no es exito (`tareas/` ocupada por un fichero sin
+    /// versionar) es un fallo con su motivo; la vuelta atras vuelve igual.
+    #[test]
+    fn montaje_que_no_es_exito_es_fallo() {
+        let (d, g, r, m, c, antes) = fijado("aplicar-montaje-ocupada");
+        std::fs::write(r.join("tareas").join("suelto.txt"), "x").unwrap();
+        let e = cambiar_y_montar(&g, &r, &c, &m).unwrap_err();
+        assert_eq!(e.valor("motivo"), Some("tareas-ocupada"));
+        vuelta_atras(&g, &r, &r.join(".git"), &m).unwrap();
+        assert_eq!(rama(&d, &r), "develop");
+        assert_eq!(sh(&d, &r, &["for-each-ref"]).unwrap(), antes);
+    }
+
+    /// C3: un worktree bloqueado no se quita a la fuerza: la vuelta atras se
+    /// para en `worktree` y el marcador se queda.
+    #[test]
+    fn worktree_bloqueado_para_sin_forzar() {
+        let (d, g, r, m, c, _) = fijado("aplicar-worktree-bloqueado");
+        cambiar_y_montar(&g, &r, &c, &m).unwrap();
+        sh(&d, &r, &["worktree", "lock", "tareas"]).unwrap();
+        let comun = r.join(".git");
+        let (paso, _) = vuelta_atras(&g, &r, &comun, &m).unwrap_err();
+        assert_eq!(paso, "worktree");
+        assert!(r.join("tareas").join(".git").exists());
+        assert_eq!(marcador::leer(&comun).unwrap(), Some(m));
+    }
 }
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-187d/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-187d/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-187d/tarea.md                                    | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/actualizar_proyecto.rs"
````

````
crates/tc2/tests/actualizar_proyecto.rs | 35 +++++++++++++++++++++++++++++++++++
 1 file changed, 35 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `quitar_en` (crates/tc2/src/git/worktree.rs:108) ~ `quitar_en` (crates/tc2/src/progreso/mod.rs:311)
- `cambiar` (crates/tc2/src/migrar/aplicar.rs:224) ~ `cambiar` (xtask/src/workflows.rs:1159)
- `tomar` (crates/tc2/src/migrar/aplicar.rs:508) ~ `tomar` (crates/tc2/src/estado/cerrojo.rs:37), `Tomar` (crates/tc2/src/toma/operacion.rs:52), `tocar` (crates/tc2/tests/solape.rs:68) y 1 mas
- `rama` (crates/tc2/src/migrar/aplicar.rs:512) ~ `rama` (crates/tc2/src/alta.rs:379), `rama` (crates/tc2/src/doctor/estado.rs:44), `rama` (crates/tc2/src/toma/operacion.rs:130) y 2 mas

