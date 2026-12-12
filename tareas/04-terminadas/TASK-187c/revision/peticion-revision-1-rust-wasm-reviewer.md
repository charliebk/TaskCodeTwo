# Peticion de revision — TASK-187c (ronda 1)

- Tarea: TASK-187c — marcador y escritura hasta `fijar` (55 min; criterio 10, y 2 y 3 hasta `fijar`) (parte c de TASK-187)
- Rama revisada: feature/task-187-transaccion-vuelta-atras-y-reanudacion-d
- Rama base: develop
- Commit revisado (HEAD): 248d71f1960479f889d8a13dcf3c37e7cfd1f139
- Fecha: 2026-12-12
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-187c (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-187c/tarea.md
- tareas/03-en-revision/TASK-187c/planificacion/
- crates/tc2/src/desinstalar/proyecto.rs
- crates/tc2/src/estado/mod.rs
- crates/tc2/src/git/rama.rs
- crates/tc2/src/i18n/catalogo/actualizar.rs
- crates/tc2/src/i18n/guarda.rs
- crates/tc2/src/migrar.rs
- crates/tc2/src/migrar/aplicar.rs
- crates/tc2/src/migrar/historia.rs
- crates/tc2/src/migrar/marcador.rs
- crates/tc2/tests/actualizar_proyecto.rs

## Commits a revisar (git log develop..HEAD)

````
248d71f1 chore(TASK-187c): autorrevision
79d7fd57 fix(TASK-187c): causa de la parada y mensaje de migracion a medias
76f6615f feat(TASK-187c): marcador, escritura hasta fijar y vuelta atras por CAS
095820cd chore(TASK-187c): tarea en curso
549c6cf1 merge(TASK-187c): develop en feature/task-187-transaccion-vuelta-atras-y-reanudacion-d para seguir con la parte
````

## Diff de tu dominio (10 fichero(s) de 11; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/desinstalar/proyecto.rs b/crates/tc2/src/desinstalar/proyecto.rs
index 04f96f32..919f1ee2 100644
--- a/crates/tc2/src/desinstalar/proyecto.rs
+++ b/crates/tc2/src/desinstalar/proyecto.rs
@@ -158,11 +158,7 @@ pub(super) fn plan(op: &Opciones, c: &Contexto<'_>, v: &mut Vec<Accion>) -> Resu
     if let Some(bytes) = opcional(NOMBRE, &exclude)?
         && let Ok(texto) = String::from_utf8(bytes.clone())
     {
-        let propias = huella::LINEAS_EXCLUDE;
-        let nuevo: String = texto
-            .split_inclusive('\n')
-            .filter(|l| !propias.iter().any(|p| l.trim() == *p))
-            .collect();
+        let nuevo = crate::git::rama::sin_lineas(&texto, &huella::LINEAS_EXCLUDE);
         if nuevo != texto {
             v.push(Accion::con_efecto(
                 t(&exclude),
@@ -400,12 +396,5 @@ pub(super) fn borrar_ref(git: &Git, principal: &Path, r: &str, sha: &str) -> Res
 }
 
 pub(super) fn borrar_rama(git: &Git, principal: &Path, sha: &str) -> Result<(), Mensaje> {
-    let s = git
-        .borrar_rama(principal, crate::git::RamaPropia::Estado, sha)
-        .map_err(|e| e.mensaje())?;
-    if s.exito() {
-        Ok(())
-    } else {
-        Err(externo(s.primera_linea_error()))
-    }
+    crate::git::rama::borrar_propia(git, principal, crate::git::RamaPropia::Estado, sha)
 }
diff --git a/crates/tc2/src/estado/mod.rs b/crates/tc2/src/estado/mod.rs
index 3e40a812..44814578 100644
--- a/crates/tc2/src/estado/mod.rs
+++ b/crates/tc2/src/estado/mod.rs
@@ -36,7 +36,7 @@ mod tareas;
 mod transaccion;
 
 pub use crate::git::{Cambio, Sello};
-pub use cerrojo::Cerrojo;
+pub use cerrojo::{Cerrojo, ErrorCerrojo};
 pub use dueno::{AnotacionConDueno, Dueno, con_arreglo, con_dueno, tarea_propia};
 pub use frescura::{Frescura, Marca, Remoto, hace, sincronizado_texto};
 pub(crate) use lectura::referencia_de_lectura;
diff --git a/crates/tc2/src/git/rama.rs b/crates/tc2/src/git/rama.rs
index 389304c1..80d53fd6 100644
--- a/crates/tc2/src/git/rama.rs
+++ b/crates/tc2/src/git/rama.rs
@@ -235,8 +235,10 @@ fn excluir_worktrees(git: &Git, principal: &Path, op: &str) -> Paso<()> {
     excluir(git, principal, op, &format!("/{CARPETA_WORKTREES}/"))
 }
 
-/// Anade `linea` a `info/exclude` del repo comun si no esta (no versionado).
-pub(crate) fn excluir(git: &Git, principal: &Path, op: &str, linea: &str) -> Paso<()> {
+/// `info/exclude` del repo comun de `principal` y su texto (vacio si no
+/// existe). Solo un fichero ausente cuenta como vacio: si no se puede leer,
+/// no se reescribe (se perderia lo que la persona tenga en el).
+fn leer_exclude(git: &Git, principal: &Path, op: &str) -> Paso<(PathBuf, String)> {
     let comun = exigir(
         git,
         principal,
@@ -244,23 +246,75 @@ pub(crate) fn excluir(git: &Git, principal: &Path, op: &str, linea: &str) -> Pas
         Subcomando::RevParse,
         &["--git-common-dir"],
     )?;
-    let comun = principal.join(comun.trim());
-    let info = comun.join("info");
-    let fichero = info.join("exclude");
-    let error = |e: std::io::Error| {
-        Informe::nuevo(op, Resultado::Error).diagnostico(error_de_fichero(&fichero, &e))
-    };
-    // Solo un fichero ausente cuenta como vacio: si no se puede leer, no se
-    // reescribe (se perderia lo que la persona tenga en el).
-    let actual = match std::fs::read_to_string(&fichero) {
-        Ok(t) => t,
-        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
-        Err(e) => return Err(error(e)),
-    };
-    if actual.lines().any(|l| l.trim() == linea) {
+    let fichero = principal.join(comun.trim()).join("info").join("exclude");
+    match std::fs::read_to_string(&fichero) {
+        Ok(t) => Ok((fichero, t)),
+        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok((fichero, String::new())),
+        Err(e) => Err(error_de_exclude(op, &fichero, &e)),
+    }
+}
+
+fn error_de_exclude(op: &str, fichero: &Path, e: &std::io::Error) -> Informe {
+    Informe::nuevo(op, Resultado::Error).diagnostico(error_de_fichero(fichero, e))
+}
+
+/// Si `info/exclude` del repo comun ya tiene `linea`.
+pub(crate) fn esta_excluida(git: &Git, principal: &Path, op: &str, linea: &str) -> Paso<bool> {
+    let (_, actual) = leer_exclude(git, principal, op)?;
+    Ok(tiene_linea(&actual, linea))
+}
+
+fn tiene_linea(texto: &str, linea: &str) -> bool {
+    texto.lines().any(|l| l.trim() == linea)
+}
+
+/// `texto` sin las lineas que, sin espacios, son una de `lineas` (la
+/// inversa de [`excluir`]); el resto, byte a byte.
+pub(crate) fn sin_lineas(texto: &str, lineas: &[&str]) -> String {
+    texto
+        .split_inclusive('\n')
+        .filter(|l| !lineas.iter().any(|p| l.trim() == *p))
+        .collect()
+}
+
+/// Quita `linea` de `info/exclude` del repo comun si esta (la inversa de
+/// [`excluir`], para la vuelta atras de `tc2 actualizar`).
+pub(crate) fn quitar_exclusion(git: &Git, principal: &Path, op: &str, linea: &str) -> Paso<()> {
+    let (fichero, actual) = leer_exclude(git, principal, op)?;
+    let nuevo = sin_lineas(&actual, &[linea]);
+    if nuevo == actual {
         return Ok(());
     }
-    std::fs::create_dir_all(&info).map_err(error)?;
+    crate::escritura::atomica(&fichero, nuevo.as_bytes())
+        .map_err(|e| error_de_exclude(op, &fichero, &e))
+}
+
+/// Borra la rama propia `rama` si sigue en `sha` (CAS de
+/// [`Git::borrar_rama`]); el fallo, como mensaje.
+pub(crate) fn borrar_propia(
+    git: &Git,
+    dir: &Path,
+    rama: super::RamaPropia,
+    sha: &str,
+) -> Result<(), Mensaje> {
+    let s = git.borrar_rama(dir, rama, sha).map_err(|e| e.mensaje())?;
+    if s.exito() {
+        Ok(())
+    } else {
+        Err(Mensaje::externo(s.primera_linea_error()))
+    }
+}
+
+/// Anade `linea` a `info/exclude` del repo comun si no esta (no versionado).
+pub(crate) fn excluir(git: &Git, principal: &Path, op: &str, linea: &str) -> Paso<()> {
+    let (fichero, actual) = leer_exclude(git, principal, op)?;
+    let error = |e: std::io::Error| error_de_exclude(op, &fichero, &e);
+    if tiene_linea(&actual, linea) {
+        return Ok(());
+    }
+    if let Some(info) = fichero.parent() {
+        std::fs::create_dir_all(info).map_err(error)?;
+    }
     let mut nuevo = actual;
     if !nuevo.is_empty() && !nuevo.ends_with('\n') {
         nuevo.push('\n');
diff --git a/crates/tc2/src/i18n/catalogo/actualizar.rs b/crates/tc2/src/i18n/catalogo/actualizar.rs
index 759f2f08..e491dabc 100644
--- a/crates/tc2/src/i18n/catalogo/actualizar.rs
+++ b/crates/tc2/src/i18n/catalogo/actualizar.rs
@@ -134,6 +134,22 @@ crate::i18n::textos! {
         es: "la migracion se aplica desde la carpeta principal del repo, no desde un worktree enlazado",
         en: "the migration is applied from the main folder of the repo, not from a linked worktree",
     }
+    MIGRACION_A_MEDIAS {
+        es: "hay una migracion a medias (el marcador {ruta}): no se ha tocado nada. Su vuelta atras se paro: borra a mano las ramas que nombra el marcador, si siguen en esos SHA, y despues su carpeta",
+        en: "there is a half-done migration (the marker {ruta}): nothing was touched. Its rollback stopped: delete by hand the branches the marker names, if they are still at those SHAs, and then its folder",
+    }
+    MARCADOR_INVALIDO {
+        es: "el marcador {ruta} no se entiende ({error}): no se ha tocado nada",
+        en: "the marker {ruta} cannot be understood ({error}): nothing was touched",
+    }
+    CONFIG_A_DECLARAR {
+        es: "falta la config de la 2.0: simula y aplica con --config <ruta>",
+        en: "the 2.0 config is missing: simulate and apply with --config <path>",
+    }
+    RAMA_MOVIDA {
+        es: "la rama {rama} ya no esta en {sha}, el commit del marcador: no se borra, la vuelta atras se para y el marcador se conserva",
+        en: "the branch {rama} is no longer at {sha}, the marker's commit: it is not deleted, the rollback stops and the marker is kept",
+    }
     HASH_DISTINTO {
         es: "{tarea} ya no es como en el plan; vuelve a simular",
         en: "{tarea} is no longer as in the plan; simulate again",
diff --git a/crates/tc2/src/i18n/guarda.rs b/crates/tc2/src/i18n/guarda.rs
index 3b7290e9..fb57f385 100644
--- a/crates/tc2/src/i18n/guarda.rs
+++ b/crates/tc2/src/i18n/guarda.rs
@@ -21,7 +21,10 @@ const EXTERNOS: &[(&str, usize)] = &[
     ("plan_dato.rs", 1),
     // `plan_dato::externo` sobre errores del sistema o de git (A7-07).
     ("desinstalar/mod.rs", 5),
-    ("desinstalar/proyecto.rs", 2),
+    ("desinstalar/proyecto.rs", 1),
+    // `git::rama::borrar_propia`: la primera linea de error de git al borrar
+    // una rama propia (desinstalar y la vuelta atras de actualizar).
+    ("git/rama.rs", 1),
     ("init/aplicar.rs", 6),
 ];
 
diff --git a/crates/tc2/src/migrar.rs b/crates/tc2/src/migrar.rs
index 97cf3d49..91ffba1e 100644
--- a/crates/tc2/src/migrar.rs
+++ b/crates/tc2/src/migrar.rs
@@ -28,6 +28,7 @@ pub mod adopcion;
 mod aplicar;
 pub mod formato2;
 pub mod historia;
+mod marcador;
 
 use std::collections::{BTreeMap, BTreeSet};
 use std::path::{Path, PathBuf};
@@ -134,6 +135,11 @@ pub struct Plan {
     /// no estan clasificados.
     pub nombran: usize,
     pub sin_clasificar: usize,
+    /// El commit de `HEAD` que se planifico y la config de la 2.0 ya
+    /// convertida (con `--config`): lo que aplica `--plan` sin volver a
+    /// leerlo. Fuera del hash.
+    pub base: Option<String>,
+    pub config_2: Option<String>,
 }
 
 impl Plan {
@@ -366,10 +372,7 @@ fn estado_real(g: &Git, dir: &Path) -> Result<Vec<Accion>, Informe> {
     let rama = crate::huella::RAMA_ESTADO;
     let existe = git::commit_de(g, dir, NOMBRE, &format!("refs/heads/{rama}"))?.is_some();
     let comun = git::exigir(g, dir, NOMBRE, Subcomando::RevParse, &["--git-common-dir"])?;
-    let marcador = dir
-        .join(comun.trim())
-        .join(crate::huella::CARPETA_COMUN)
-        .join(MARCADOR);
+    let marcador = marcador::ruta(&dir.join(comun.trim()));
     Ok(vec![
         Accion::nueva(
             rama,
@@ -495,14 +498,17 @@ pub fn planificar(
     let Some(c) = git::commit_de(g, &principal, NOMBRE, "HEAD")? else {
         return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada).con("motivo", "sin-commit"));
     };
-    let vista = Vista::nueva(g, &principal, Some(c)).map_err(|i| i.renombrado(NOMBRE))?;
+    let vista = Vista::nueva(g, &principal, Some(c.clone())).map_err(|i| i.renombrado(NOMBRE))?;
     let texto_config = vista
         .leer_varios(&[CONFIG.to_owned()])
         .map_err(error_de)?
         .into_iter()
         .next()
         .flatten();
-    let mut plan = Plan::default();
+    let mut plan = Plan {
+        base: Some(c),
+        ..Plan::default()
+    };
     // IMP-1 de la ronda 1: solo una config sin `---` o sin `formato: 2` es de
     // la 0.16; una de la 2.0 invalida, de un formato mas nuevo o con YAML roto
     // no se migra (el plan la pisaria).
@@ -536,6 +542,7 @@ pub fn planificar(
         .map_err(config_invalida)?;
     let mut acciones = movimientos(&vista, &mut plan)?;
     acciones.extend(config(&plana, convertida.as_deref()));
+    plan.config_2 = convertida;
     let sucio = arbol_sucio(g, &principal)?;
     if sucio > 0 {
         plan.precondiciones += 1;
@@ -635,20 +642,11 @@ fn leer_fichero(dir: &Path, r: &Path) -> Result<String, crate::i18n::Mensaje> {
 
 /// La orden `actualizar --simular` o `actualizar --plan <hash>` en `dir`.
 pub fn orden(args: &[String], g: &Git, dir: &Path, json: bool, idioma: Idioma) -> Salida {
-    let (modo, plan) = match leer_opciones(args).and_then(|o| {
-        // Antes de planificar: `planificar` lee desde el principal y
-        // taparia el worktree (MEN-4 de F9-1). `--simular` si vale ahi.
-        // Fuera de un repo, el mismo rechazo que `--simular` (MEN-3 de la
-        // ronda 1 de TASK-187b).
-        if matches!(o.modo, Some(Modo::Plan(_)))
-            && git::localizar_principal(g, dir)
-                .map_err(|i| i.renombrado(NOMBRE))
-                .and_then(|_| git::estado::es_worktree_enlazado(g, dir, NOMBRE))?
-        {
-            return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
-                .con("motivo", "worktree-enlazado")
-                .diagnostico(&txt::WORKTREE_ENLAZADO));
-        }
+    let (modo, plan, aplicacion) = match leer_opciones(args).and_then(|o| {
+        let aplicacion = match o.modo {
+            Some(Modo::Plan(_)) => Some(preparar_aplicacion(g, dir)?),
+            _ => None,
+        };
         let inventario = match &o.inventario {
             Some(r) => Some(
                 leer_fichero(dir, r)
@@ -662,13 +660,13 @@ pub fn orden(args: &[String], g: &Git, dir: &Path, json: bool, idioma: Idioma) -
             None => None,
         };
         let plan = planificar(g, dir, inventario.as_deref(), declarada.as_deref())?;
-        Ok((o.modo, plan))
+        Ok((o.modo, plan, aplicacion))
     }) {
         Ok(r) => r,
         Err(i) => return i.salida_en(json, idioma),
     };
-    if let Some(Modo::Plan(esperado)) = modo {
-        return orden_plan(&plan, &esperado, json, idioma);
+    if let (Some(Modo::Plan(esperado)), Some(a)) = (modo, &aplicacion) {
+        return orden_plan(g, a, &plan, &esperado, json, idioma);
     }
     let hash = plan.hash();
     let fin = if plan.ya_migrado {
@@ -713,12 +711,71 @@ fn con_acciones(acciones: &[&Accion], fin: Salida, json: bool) -> Salida {
     }
 }
 
-/// `--plan <hash>` con el plan ya calculado: sin escribir nada (TASK-187b).
-/// Un rechazo de [`aplicar::validar`] lleva delante las lineas de sus
-/// causas; si nada lo impide, `rechazada motivo=sin-aplicar` (3), porque
-/// esta version aun no aplica (decision de Carlos: que un script no lo
-/// tome por un exito). Ya en formato 2 no hay nada que aplicar.
-fn orden_plan(plan: &Plan, esperado: &str, json: bool, idioma: Idioma) -> Salida {
+/// Lo que `--plan` prepara antes de planificar: el principal, la carpeta
+/// comun y el cerrojo del clon, tomado hasta el final de la orden.
+struct Aplicacion {
+    principal: PathBuf,
+    comun: PathBuf,
+    _cerrojo: crate::estado::Cerrojo,
+}
+
+/// Antes de planificar, en este orden: fuera de un repo, el mismo rechazo
+/// que `--simular` (MEN-3 de la ronda 1 de TASK-187b); desde un worktree
+/// enlazado, `worktree-enlazado` (`planificar` lee desde el principal y lo
+/// taparia, MEN-4 de F9-1); el cerrojo del clon, sin esperar (`cerrojo`); y
+/// el marcador, leido ya con el cerrojo tomado: si hay uno, `migracion-a-
+/// medias` sin tocar nada (TASK-187c; la reanudacion es de la parte e).
+fn preparar_aplicacion(g: &Git, dir: &Path) -> Result<Aplicacion, Informe> {
+    let principal = git::localizar_principal(g, dir).map_err(|i| i.renombrado(NOMBRE))?;
+    if git::estado::es_worktree_enlazado(g, dir, NOMBRE)? {
+        return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
+            .con("motivo", "worktree-enlazado")
+            .diagnostico(&txt::WORKTREE_ENLAZADO));
+    }
+    let comun = git::estado::dir_comun(g, &principal, NOMBRE)?;
+    let cerrojo = match crate::estado::Cerrojo::tomar(&comun, std::time::Duration::ZERO) {
+        Ok(c) => c,
+        Err(crate::estado::ErrorCerrojo::Ocupado) => {
+            return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
+                .con("motivo", "cerrojo")
+                .diagnostico(&crate::i18n::catalogo::desinstalar::CERROJO_OCUPADO));
+        }
+        Err(crate::estado::ErrorCerrojo::Io(e)) => {
+            return Err(Informe::nuevo(NOMBRE, Resultado::Error).diagnostico(
+                git::rama::error_de_fichero(&crate::huella::en_comun(&comun), &e),
+            ));
+        }
+    };
+    if marcador::leer(&comun)?.is_some() {
+        return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
+            .con("motivo", "migracion-a-medias")
+            .diagnostico(
+                crate::i18n::Mensaje::nuevo(&txt::MIGRACION_A_MEDIAS)
+                    .con("ruta", marcador::ruta(&comun).display().to_string()),
+            ));
+    }
+    Ok(Aplicacion {
+        principal,
+        comun,
+        _cerrojo: cerrojo,
+    })
+}
+
+/// `--plan <hash>` con el plan ya calculado y el cerrojo tomado. Un rechazo
+/// de [`aplicar::validar`] lleva delante las lineas de sus causas y no
+/// escribe nada; si nada lo impide, [`aplicar::ejecutar`] escribe hasta
+/// `fijar` y lo deshace (el ensayo de TASK-187c), y sale `rechazada
+/// motivo=sin-aplicar` (3), porque esta version aun no aplica (decision de
+/// Carlos: que un script no lo tome por un exito). Ya en formato 2 no hay
+/// nada que aplicar.
+fn orden_plan(
+    g: &Git,
+    a: &Aplicacion,
+    plan: &Plan,
+    esperado: &str,
+    json: bool,
+    idioma: Idioma,
+) -> Salida {
     let (causas, fin) = if plan.ya_migrado {
         (
             Vec::new(),
@@ -727,7 +784,9 @@ fn orden_plan(plan: &Plan, esperado: &str, json: bool, idioma: Idioma) -> Salida
                 .con("plan", plan.hash()),
         )
     } else {
-        match aplicar::validar(plan, esperado) {
+        match aplicar::validar(plan, esperado)
+            .and_then(|()| aplicar::ejecutar(g, &a.principal, &a.comun, plan))
+        {
             Err(i) => (aplicar::causas(plan, &i), i),
             Ok(()) => (
                 Vec::new(),
@@ -748,6 +807,7 @@ pub fn es_de_proyecto(args: &[String]) -> bool {
 }
 
 #[cfg(test)]
+#[allow(clippy::unwrap_used)]
 mod tests {
     use super::*;
 
@@ -779,7 +839,13 @@ mod tests {
             ya_migrado: true,
             ..Plan::default()
         };
-        let s = orden_plan(&plan, &"0".repeat(64), false, Idioma::Es);
+        let comun = crate::git::prueba::carpeta("migrar-ya-migrado").unwrap();
+        let a = Aplicacion {
+            principal: comun.to_path_buf(),
+            comun: comun.to_path_buf(),
+            _cerrojo: crate::estado::Cerrojo::tomar(&comun, std::time::Duration::ZERO).unwrap(),
+        };
+        let s = orden_plan(&Git::nuevo(), &a, &plan, &"0".repeat(64), false, Idioma::Es);
         assert_eq!(s.codigo, Resultado::SinCambios.codigo(), "{}", s.stdout);
         assert_eq!(
             s.stdout,
diff --git a/crates/tc2/src/migrar/aplicar.rs b/crates/tc2/src/migrar/aplicar.rs
index 6d28ec78..5bc7f7d9 100644
--- a/crates/tc2/src/migrar/aplicar.rs
+++ b/crates/tc2/src/migrar/aplicar.rs
@@ -1,18 +1,27 @@
-//! `tc2 actualizar --plan <hash>` (F9-2, TASK-187b; ADR F1-12 punto 4):
-//! aplica solo el plan que la persona simulo. En esta parte solo valida, sin
-//! escribir nada; la escritura (marcador, historia, switch y montaje) llega
-//! en las partes c, d y e de TASK-187, que leeran el marcador antes de
-//! [`validar`] sin cambiar su firma.
+//! `tc2 actualizar --plan <hash>` (F9-2, TASK-187b y TASK-187c; ADR F1-12
+//! punto 4): aplica solo el plan que la persona simulo. [`validar`] dice si
+//! se puede; [`ejecutar`] escribe el marcador, la historia y las ramas hasta
+//! `fijar` y, mientras el switch y el montaje (parte d) no existan, lo
+//! deshace entero con [`vuelta_atras`]: un ensayo que deja el repo como
+//! estaba (decision de Carlos en TASK-187c).
 
-use super::{Accion, NOMBRE, Plan};
+use std::path::Path;
+
+use super::marcador::{self, Marcador};
+use super::{Accion, NOMBRE, Plan, historia};
 use crate::contrato::{Informe, Resultado};
+use crate::git::{self, Git, RamaPropia};
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::actualizar as txt;
 
+/// La linea de `info/exclude` que monta `tareas/` (parte d).
+const EXCLUDE_TAREAS: &str = "/tareas/";
+
 /// Por que no se aplica `plan` con el hash `esperado`, en este orden:
 /// `plan-distinto` (el plan recalculado ya no es el simulado: las
 /// precondiciones y los huecos estan dentro de el, asi que hay que volver a
-/// simular), `precondicion` y `hueco-bloqueante`. Todos `Rechazada` (3),
+/// simular), `precondicion`, `hueco-bloqueante` y `config-a-declarar` (sin
+/// `--config` no hay config de la 2.0 que escribir). Todos `Rechazada` (3),
 /// con el hash recalculado en `plan` (ADR F1-12 punto 8, decision de
 /// Carlos en TASK-064b). `Ok` si nada lo impide.
 pub(super) fn validar(plan: &Plan, esperado: &str) -> Result<(), Informe> {
@@ -43,9 +52,154 @@ pub(super) fn validar(plan: &Plan, esperado: &str) -> Result<(), Informe> {
             .con("huecos-bloqueantes", n.clone())
             .diagnostico(Mensaje::nuevo(&txt::HUECOS_BLOQUEANTES).con("n", n)));
     }
+    if plan.config_2.is_none() {
+        return Err(config_a_declarar(hash));
+    }
     Ok(())
 }
 
+fn config_a_declarar(hash: String) -> Informe {
+    Informe::nuevo(NOMBRE, Resultado::Rechazada)
+        .con("motivo", "config-a-declarar")
+        .con("plan", hash)
+        .diagnostico(&txt::CONFIG_A_DECLARAR)
+}
+
+/// Aplica `plan`, ya validado, con el cerrojo del clon tomado: marcador,
+/// historia ([`historia::construir`]), segunda escritura del marcador con
+/// los SHA de las ramas, [`historia::fijar`] y, de momento, la vuelta atras
+/// entera. La cache de `git subtree` se borra tras `construir`, salga bien o
+/// mal (MEN-3 de TASK-186). Un fallo lanza la vuelta atras y sale con su
+/// informe y `vuelta-atras=hecha`, o `vuelta-atras=parada paso=<paso>` si la
+/// vuelta atras no pudo acabar (el marcador se queda).
+pub(super) fn ejecutar(
+    g: &Git,
+    principal: &Path,
+    comun: &Path,
+    plan: &Plan,
+) -> Result<(), Informe> {
+    // `validar` ya descarto los dos casos: sin commit no hay plan.
+    let Some(config_2) = plan.config_2.as_deref() else {
+        return Err(config_a_declarar(plan.hash()));
+    };
+    let Some(base) = plan.base.as_deref() else {
+        return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada).con("motivo", "sin-commit"));
+    };
+    let Some(rama) = git::rama_actual(g, principal, NOMBRE)? else {
+        return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada).con("motivo", "head-desacoplado"));
+    };
+    let mut m = Marcador {
+        version: marcador::VERSION,
+        plan: plan.hash(),
+        rama,
+        sha: base.to_owned(),
+        exclude_tareas: !git::rama::esta_excluida(g, principal, NOMBRE, EXCLUDE_TAREAS)?,
+        formato2: None,
+        estado: None,
+    };
+    let hecho = hasta_fijar(g, principal, comun, plan, base, config_2, &mut m);
+    match (hecho, vuelta_atras(g, principal, comun, &m)) {
+        (Ok(()), Ok(())) => Ok(()),
+        (Ok(()), Err((paso, i))) => Err(parada(i, paso)),
+        (Err(i), Ok(())) => Err(i.con("vuelta-atras", "hecha")),
+        (Err(i), Err((paso, _))) => Err(parada(i, paso)),
+    }
+}
+
+fn parada(i: Informe, paso: &str) -> Informe {
+    i.con("vuelta-atras", "parada").con("paso", paso)
+}
+
+/// Del marcador a `fijar`. La segunda escritura va antes de `fijar` (decision
+/// de Carlos en TASK-187c): si `adelantar` falla con `actualizar/formato-2` ya
+/// creada (MEN-2 de TASK-186), el marcador ya tiene los SHA que borra la
+/// vuelta atras.
+fn hasta_fijar(
+    g: &Git,
+    principal: &Path,
+    comun: &Path,
+    plan: &Plan,
+    base: &str,
+    config_2: &str,
+    m: &mut Marcador,
+) -> Result<(), Informe> {
+    m.escribir(comun)?;
+    let h = historia::construir(g, principal, base, plan, config_2);
+    borrar_cache_subtree(comun)?;
+    let h = h?;
+    m.formato2 = Some(h.rama_formato2.clone());
+    m.estado = Some(h.formato2.clone());
+    m.escribir(comun)?;
+    historia::fijar(g, principal, &h)
+}
+
+/// `<comun>/subtree-cache`, la cache que deja `git subtree split`.
+fn borrar_cache_subtree(comun: &Path) -> Result<(), Informe> {
+    let c = comun.join("subtree-cache");
+    match std::fs::remove_dir_all(&c) {
+        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
+            Err(Informe::nuevo(NOMBRE, Resultado::Error)
+                .diagnostico(git::rama::error_de_fichero(&c, &e)))
+        }
+        _ => Ok(()),
+    }
+}
+
+/// Deshace lo que dice `m`, en orden: las ramas (solo por CAS con los SHA
+/// del marcador: una punta que ya no coincide es `rechazada
+/// motivo=rama-movida` sin borrar), la linea de `info/exclude` si la anadio,
+/// la cache de `git subtree` y la carpeta del marcador, la ultima. Para en el
+/// primer paso que falla, con su nombre, y el marcador se queda.
+pub(super) fn vuelta_atras(
+    g: &Git,
+    principal: &Path,
+    comun: &Path,
+    m: &Marcador,
+) -> Result<(), (&'static str, Informe)> {
+    let ramas = [
+        (RamaPropia::Estado, m.estado.as_deref()),
+        (RamaPropia::Formato2, m.formato2.as_deref()),
+    ];
+    for (rama, sha) in ramas {
+        let Some(sha) = sha else { continue };
+        let punta = git::commit_de(
+            g,
+            principal,
+            NOMBRE,
+            &format!("refs/heads/{}", rama.nombre()),
+        )
+        .map_err(|i| ("ramas", i))?;
+        match punta {
+            None => {}
+            Some(p) if p != sha => {
+                return Err((
+                    "ramas",
+                    Informe::nuevo(NOMBRE, Resultado::Rechazada)
+                        .con("motivo", "rama-movida")
+                        .con("rama", rama.nombre())
+                        .diagnostico(
+                            Mensaje::nuevo(&txt::RAMA_MOVIDA)
+                                .con("rama", rama.nombre())
+                                .con("sha", sha),
+                        ),
+                ));
+            }
+            Some(_) => git::rama::borrar_propia(g, principal, rama, sha).map_err(|msg| {
+                (
+                    "ramas",
+                    Informe::nuevo(NOMBRE, Resultado::Error).diagnostico(msg),
+                )
+            })?,
+        }
+    }
+    if m.exclude_tareas {
+        git::rama::quitar_exclusion(g, principal, NOMBRE, EXCLUDE_TAREAS)
+            .map_err(|i| ("exclude", i))?;
+    }
+    borrar_cache_subtree(comun).map_err(|i| ("subtree-cache", i))?;
+    marcador::borrar_carpeta(comun).map_err(|i| ("marcador", i))
+}
+
 /// Las acciones que explican un rechazo de [`validar`]: las precondiciones
 /// o los huecos que bloquean; ninguna con `plan-distinto`.
 pub(super) fn causas<'a>(plan: &'a Plan, rechazo: &Informe) -> Vec<&'a Accion> {
@@ -104,6 +258,69 @@ mod tests {
         assert_eq!(causas(&p, &e)[0].decision, "hueco-bloqueante");
 
         p.hecho_a_mano = None;
+        let e = validar(&p, &h).unwrap_err();
+        assert_eq!(e.valor("motivo"), Some("config-a-declarar"));
+        assert!(causas(&p, &e).is_empty());
+
+        p.config_2 = Some(String::new());
         assert!(validar(&p, &h).is_ok());
     }
+
+    use crate::git::prueba::sh;
+    use crate::migrar::historia::tests::{preparar, repo_016};
+
+    fn marcador(estado: Option<&str>, formato2: Option<&str>, exclude: bool) -> Marcador {
+        Marcador {
+            version: marcador::VERSION,
+            plan: "a".repeat(64),
+            rama: "develop".into(),
+            sha: "b".repeat(40),
+            exclude_tareas: exclude,
+            formato2: formato2.map(str::to_owned),
+            estado: estado.map(str::to_owned),
+        }
+    }
+
+    /// C2: una rama que ya no esta en el SHA del marcador no se borra, la
+    /// vuelta atras para ahi y el marcador y su carpeta se quedan.
+    #[test]
+    fn rama_movida_rechaza_sin_borrar() {
+        let (d, g) = repo_016("aplicar-rama-movida");
+        let (r, base, plan, config_2) = preparar(&d, &g);
+        let comun = r.join(".git");
+        let h = historia::construir(&g, &r, &base, &plan, &config_2).unwrap();
+        historia::fijar(&g, &r, &h).unwrap();
+        sh(&d, &r, &["branch", "-f", "actualizar/formato-2", &base]).unwrap();
+        let m = marcador(Some(&h.formato2), Some(&h.rama_formato2), false);
+        m.escribir(&comun).unwrap();
+        let (paso, i) = vuelta_atras(&g, &r, &comun, &m).unwrap_err();
+        assert_eq!(paso, "ramas");
+        assert_eq!(i.valor("motivo"), Some("rama-movida"));
+        assert_eq!(i.valor("rama"), Some("actualizar/formato-2"));
+        assert_eq!(
+            sh(&d, &r, &["rev-parse", "refs/heads/actualizar/formato-2"]).unwrap(),
+            base
+        );
+        assert_eq!(marcador::leer(&comun).unwrap(), Some(m));
+    }
+
+    /// C2: la linea `/tareas/` de `info/exclude` se quita solo si el marcador
+    /// dice que la anadio; el resto del fichero queda igual.
+    #[test]
+    fn exclude_solo_si_la_anadio() {
+        let (d, g) = repo_016("aplicar-exclude");
+        let r = d.join("repo");
+        let comun = r.join(".git");
+        let exclude = comun.join("info").join("exclude");
+        for (anadio, queda) in [(false, "a\n/tareas/\nb"), (true, "a\nb")] {
+            std::fs::create_dir_all(exclude.parent().unwrap()).unwrap();
+            std::fs::write(&exclude, "a\n/tareas/\nb").unwrap();
+            let m = marcador(None, None, anadio);
+            m.escribir(&comun).unwrap();
+            vuelta_atras(&g, &r, &comun, &m).unwrap();
+            assert_eq!(std::fs::read_to_string(&exclude).unwrap(), queda);
+            assert_eq!(marcador::leer(&comun).unwrap(), None);
+            assert!(!marcador::ruta(&comun).parent().unwrap().exists());
+        }
+    }
 }
diff --git a/crates/tc2/src/migrar/historia.rs b/crates/tc2/src/migrar/historia.rs
index 6e39cf53..eb0cef63 100644
--- a/crates/tc2/src/migrar/historia.rs
+++ b/crates/tc2/src/migrar/historia.rs
@@ -278,7 +278,7 @@ pub fn fijar(g: &Git, principal: &Path, h: &Historia) -> Result<(), Informe> {
 
 #[cfg(test)]
 #[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
-mod tests {
+pub(super) mod tests {
     use super::*;
     use crate::git::prueba::{Carpeta, aislar, carpeta, entorno, sh};
 
@@ -355,7 +355,7 @@ mod tests {
 
     /// Un repo de la 0.16 con dos tareas en dos carpetas, un binario, un
     /// ejecutable, el `.gitkeep`, `ROADMAP.md` y codigo fuera de `tareas/`.
-    fn repo_016(nombre: &str) -> (Carpeta, Git) {
+    pub(in crate::migrar) fn repo_016(nombre: &str) -> (Carpeta, Git) {
         let d = carpeta(&format!("historia-{nombre}")).unwrap();
         aislar(&d).unwrap();
         let r = d.join("repo");
@@ -406,7 +406,10 @@ mod tests {
         (d, g)
     }
 
-    fn preparar(d: &Carpeta, g: &Git) -> (std::path::PathBuf, String, Plan, String) {
+    pub(in crate::migrar) fn preparar(
+        d: &Carpeta,
+        g: &Git,
+    ) -> (std::path::PathBuf, String, Plan, String) {
         let r = d.join("repo");
         let base = sh(d, &r, &["rev-parse", "HEAD"]).unwrap();
         let plan = super::super::planificar(g, &r, None, Some(DECLARADA)).unwrap();
diff --git a/crates/tc2/src/migrar/marcador.rs b/crates/tc2/src/migrar/marcador.rs
new file mode 100644
index 00000000..9d719572
--- /dev/null
+++ b/crates/tc2/src/migrar/marcador.rs
@@ -0,0 +1,144 @@
+//! El marcador de `tc2 actualizar --plan` (TASK-187c; ADR F1-12 punto 4):
+//! `.git/taskcodetwo/actualizar/previo.json`, con lo que la vuelta atras
+//! necesita para deshacer la migracion. Se escribe de una vez (temporal y
+//! renombrado, [`crate::escritura::atomica`]) y siempre con el cerrojo del
+//! clon tomado.
+
+use std::path::{Path, PathBuf};
+
+use serde::{Deserialize, Serialize};
+
+use super::{MARCADOR, NOMBRE};
+use crate::contrato::{Informe, Resultado};
+use crate::git::rama::error_de_fichero;
+use crate::i18n::Mensaje;
+use crate::i18n::catalogo::actualizar as txt;
+
+/// Version del formato del marcador: otra se rechaza sin tocar nada.
+pub const VERSION: u32 = 1;
+
+/// Lo que se apunta antes de escribir nada y, antes de `fijar`, los SHA de
+/// las ramas que va a crear.
+#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
+pub struct Marcador {
+    pub version: u32,
+    /// Hash del plan que se aplica.
+    pub plan: String,
+    /// Rama y commit previos.
+    pub rama: String,
+    pub sha: String,
+    /// Si `/tareas/` no estaba en `info/exclude`: la vuelta atras la quita.
+    pub exclude_tareas: bool,
+    /// Punta de `actualizar/formato-2` y de la rama de estado, si ya se
+    /// conocen (segunda escritura).
+    pub formato2: Option<String>,
+    pub estado: Option<String>,
+}
+
+/// La ruta del marcador bajo la carpeta comun `comun`.
+pub fn ruta(comun: &Path) -> PathBuf {
+    crate::huella::en_comun(comun).join(MARCADOR)
+}
+
+/// La carpeta del marcador (`.git/taskcodetwo/actualizar/`).
+fn carpeta(comun: &Path) -> PathBuf {
+    ruta(comun)
+        .parent()
+        .map_or_else(|| crate::huella::en_comun(comun), Path::to_path_buf)
+}
+
+fn error(r: &Path, e: &std::io::Error) -> Informe {
+    Informe::nuevo(NOMBRE, Resultado::Error).diagnostico(error_de_fichero(r, e))
+}
+
+/// El marcador de `comun`, si hay. Uno que no se entiende o de otra version
+/// es `rechazada motivo=marcador-invalido`.
+pub fn leer(comun: &Path) -> Result<Option<Marcador>, Informe> {
+    let r = ruta(comun);
+    let texto = match std::fs::read_to_string(&r) {
+        Ok(t) => t,
+        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
+        Err(e) => return Err(error(&r, &e)),
+    };
+    let invalido = |detalle: String| {
+        Informe::nuevo(NOMBRE, Resultado::Rechazada)
+            .con("motivo", "marcador-invalido")
+            .diagnostico(
+                Mensaje::nuevo(&txt::MARCADOR_INVALIDO)
+                    .con("ruta", r.display().to_string())
+                    .con("error", detalle),
+            )
+    };
+    let m: Marcador = serde_json::from_str(&texto).map_err(|e| invalido(e.to_string()))?;
+    if m.version != VERSION {
+        return Err(invalido(format!("version {}", m.version)));
+    }
+    Ok(Some(m))
+}
+
+impl Marcador {
+    /// Escribe el marcador en `comun` de una vez.
+    pub fn escribir(&self, comun: &Path) -> Result<(), Informe> {
+        let r = ruta(comun);
+        let texto =
+            serde_json::to_string_pretty(self).map_err(|e| error(&r, &std::io::Error::other(e)))?;
+        crate::escritura::atomica(&r, format!("{texto}\n").as_bytes()).map_err(|e| error(&r, &e))
+    }
+}
+
+/// Borra la carpeta del marcador entera; si no existe, nada.
+pub fn borrar_carpeta(comun: &Path) -> Result<(), Informe> {
+    let c = carpeta(comun);
+    match std::fs::remove_dir_all(&c) {
+        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(error(&c, &e)),
+        _ => Ok(()),
+    }
+}
+
+#[cfg(test)]
+#[allow(clippy::unwrap_used)]
+mod tests {
+    use super::*;
+    use crate::git::prueba::carpeta as temporal;
+
+    /// C1: lo que se escribe se lee igual, sin temporales al lado, y otra
+    /// version se rechaza.
+    #[test]
+    fn ida_y_vuelta() {
+        let comun = temporal("marcador-ida").unwrap();
+        assert_eq!(leer(&comun).unwrap(), None);
+        let mut m = Marcador {
+            version: VERSION,
+            plan: "a".repeat(64),
+            rama: "develop".into(),
+            sha: "b".repeat(40),
+            exclude_tareas: true,
+            formato2: None,
+            estado: None,
+        };
+        m.escribir(&comun).unwrap();
+        m.formato2 = Some("c".repeat(40));
+        m.estado = Some("d".repeat(40));
+        m.escribir(&comun).unwrap();
+        assert_eq!(leer(&comun).unwrap(), Some(m.clone()));
+        let sueltos: Vec<_> = std::fs::read_dir(carpeta(&comun))
+            .unwrap()
+            .map(|e| e.unwrap().file_name())
+            .collect();
+        assert_eq!(sueltos, ["previo.json"]);
+
+        m.version = VERSION + 1;
+        m.escribir(&comun).unwrap();
+        let i = leer(&comun).unwrap_err();
+        assert_eq!(i.valor("motivo"), Some("marcador-invalido"));
+        std::fs::write(ruta(&comun), "{").unwrap();
+        assert_eq!(
+            leer(&comun).unwrap_err().valor("motivo"),
+            Some("marcador-invalido")
+        );
+
+        borrar_carpeta(&comun).unwrap();
+        assert!(!carpeta(&comun).exists());
+        borrar_carpeta(&comun).unwrap();
+    }
+}
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-187c/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-187c/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-187c/tarea.md                                    | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/actualizar_proyecto.rs"
````

````
crates/tc2/tests/actualizar_proyecto.rs | 191 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++--------
 1 file changed, 182 insertions(+), 9 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `orden_plan` (crates/tc2/src/migrar.rs:771) ~ `orden_plan` (crates/tc2/src/plan/mod.rs:91)
- `ejecutar` (crates/tc2/src/migrar/aplicar.rs:75) ~ `ejecutar` (crates/tc2/src/estado/transaccion.rs:242), `ejecutar` (crates/tc2/src/git/puerto.rs:365), `ejecutar` (crates/tc2/src/lib.rs:119) y 1 mas
- `parada` (crates/tc2/src/migrar/aplicar.rs:109) ~ `parada` (crates/tc2/src/lote/diario.rs:571)
- `repo_016` (crates/tc2/src/migrar/historia.rs:358) ~ `repo_016` (crates/tc2/tests/metricas.rs:194)
- `preparar` (crates/tc2/src/migrar/historia.rs:409) ~ `preparar` (crates/tc2/src/git/rama.rs:300), `preparar` (crates/tc2/src/roadmap/mod.rs:515), `preparar` (crates/tc2/tests/comun/remoto.rs:85) y 1 mas
- `ruta` (crates/tc2/src/migrar/marcador.rs:39) ~ `ruta` (crates/tc2/src/estado/frescura.rs:205), `ruta` (crates/tc2/src/hallazgos/orden.rs:136), `ruta` (crates/tc2/src/identidad.rs:221) y 10 mas
- `carpeta` (crates/tc2/src/migrar/marcador.rs:44) ~ `Carpeta` (crates/tc2/src/git/prueba.rs:14), `carpeta` (crates/tc2/src/git/prueba.rs:37), `carpeta` (crates/tc2/src/progreso/fichero.rs:125) y 2 mas
- `error` (crates/tc2/src/migrar/marcador.rs:50) ~ `error` (crates/tc2/src/estado/transaccion.rs:228), `error` (crates/tc2/src/estimacion/estimar.rs:376), `error` (crates/tc2/src/plataforma/personas.rs:301)
- `leer` (crates/tc2/src/migrar/marcador.rs:56) ~ `leer` (crates/tc2/src/config/mod.rs:476), `leer` (crates/tc2/src/estado/dueno.rs:100), `leer` (crates/tc2/src/estado/frescura.rs:211) y 31 mas
- `escribir` (crates/tc2/src/migrar/marcador.rs:81) ~ `escribir` (crates/tc2/src/ciclo/operacion.rs:141), `escribir` (crates/tc2/src/espejo.rs:71), `escribir` (crates/tc2/src/estado/dueno.rs:81) y 10 mas
- `ida_y_vuelta` (crates/tc2/src/migrar/marcador.rs:107) ~ `ida_y_vuelta` (crates/tc2/src/lote/diario.rs:477)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `marcador` (crates/tc2/src/migrar/aplicar.rs:272) ~ `Marcador` (crates/tc2/src/migrar/marcador.rs:23)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `error_de_exclude` (crates/tc2/src/git/rama.rs:257) ~ `error` (crates/tc2/src/migrar/marcador.rs:50): 100 %
- `Marcador` (crates/tc2/src/migrar/marcador.rs:23) ~ `Ficha` (crates/tc2/src/situacion.rs:20): 100 %

