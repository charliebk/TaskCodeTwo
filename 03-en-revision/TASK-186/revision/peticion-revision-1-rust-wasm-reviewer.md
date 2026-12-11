# Peticion de revision — TASK-186 (ronda 1)

- Tarea: TASK-186 — historia de la rama de estado de tc2 actualizar (parte b de TASK-064b)
- Rama revisada: feature/task-186-historia-de-la-rama-de-estado-de-tc2-act
- Rama base: develop
- Commit revisado (HEAD): 11563d768c3cac2c4ee294cf7cd761b83c152a8d
- Fecha: 2026-12-11
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-186 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-186/tarea.md
- tareas/03-en-revision/TASK-186/planificacion/
- crates/tc2/src/estado/mod.rs
- crates/tc2/src/estado/transaccion.rs
- crates/tc2/src/git/estado.rs
- crates/tc2/src/git/puerto.rs
- crates/tc2/src/i18n/catalogo/actualizar.rs
- crates/tc2/src/migrar.rs
- crates/tc2/src/migrar/historia.rs

## Commits a revisar (git log develop..HEAD)

````
11563d76 chore(TASK-186): autorrevision
8073b913 test(TASK-186): plan distinto y rama de estado que diverge
dacf58a7 feat(TASK-186): historia de la rama de estado de tc2 actualizar
03893454 chore(TASK-186): tarea en curso
````

## Diff de tu dominio (7 fichero(s) de 7; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/estado/mod.rs b/crates/tc2/src/estado/mod.rs
index a28a64e6..3e40a812 100644
--- a/crates/tc2/src/estado/mod.rs
+++ b/crates/tc2/src/estado/mod.rs
@@ -48,6 +48,7 @@ pub use tareas::{
 pub use transaccion::{
     Catalogo, Contexto, Fallo, Operacion, Politica, Roadmap, como_orden, transaccion,
 };
+pub(crate) use transaccion::{Tareas, adelantar};
 
 /// Rama huerfana del estado (ADR F1-1; nombre en [`crate::huella`]).
 pub const RAMA: &str = crate::huella::RAMA_ESTADO;
diff --git a/crates/tc2/src/estado/transaccion.rs b/crates/tc2/src/estado/transaccion.rs
index 00221f8b..617bfd28 100644
--- a/crates/tc2/src/estado/transaccion.rs
+++ b/crates/tc2/src/estado/transaccion.rs
@@ -182,7 +182,7 @@ enum Intento {
 
 /// Como quedo la rama local y `tareas/` tras publicar.
 #[derive(Debug, Clone, Copy, PartialEq, Eq)]
-enum Tareas {
+pub(crate) enum Tareas {
     /// `tareas/` montada y adelantada.
     AlDia,
     /// Sin montar: se adelanto (o creo) la rama local.
@@ -194,7 +194,7 @@ enum Tareas {
 }
 
 impl Tareas {
-    fn texto(self) -> &'static str {
+    pub(crate) fn texto(self) -> &'static str {
         match self {
             Self::AlDia => "al-dia",
             Self::SinMontar => "sin-montar",
@@ -594,7 +594,7 @@ fn sin_red(
 
 /// Lleva la rama local `taskcodetwo/tareas` (y `tareas/` si esta montada) a
 /// `sha`, solo por fast-forward.
-fn adelantar(git: &Git, principal: &Path, sha: &str) -> Result<Tareas, Informe> {
+pub(crate) fn adelantar(git: &Git, principal: &Path, sha: &str) -> Result<Tareas, Informe> {
     let local = commit_de(git, principal, OP, &rama_local())?;
     if let Some(l) = &local
         && !es_ancestro(git, principal, OP, l, sha)?
diff --git a/crates/tc2/src/git/estado.rs b/crates/tc2/src/git/estado.rs
index abdc2cc6..ca9045bd 100644
--- a/crates/tc2/src/git/estado.rs
+++ b/crates/tc2/src/git/estado.rs
@@ -310,6 +310,132 @@ fn hashear(git: &Git, dir: &Path, op: &str, rutas: &str, n: usize) -> Paso<Vec<S
     }
 }
 
+/// Las lineas de `update-index --index-info` de `cambios`, con sus blobs ya
+/// escritos en el almacen. Rutas y entradas van por stdin, no por
+/// argumentos: con muchos ficheros la linea de ordenes pasaria del tope de
+/// Windows (unos 32 K caracteres) y los procesos no crecen con el numero de
+/// cambios (TASK-127).
+fn entradas_de_cambios(
+    git: &Git,
+    dir: &Path,
+    op: &str,
+    tmp: &Temporal,
+    cambios: &[Cambio],
+) -> Paso<String> {
+    let mut rutas = String::new();
+    for (i, c) in cambios.iter().enumerate() {
+        let f = tmp.0.join(format!("blob-{i}"));
+        std::fs::write(&f, c.contenido.as_bytes()).map_err(|e| {
+            Informe::nuevo(op, Resultado::Error).diagnostico(error_de_fichero(&f, &e))
+        })?;
+        rutas.push_str(&texto(op, &f)?);
+        rutas.push('\n');
+    }
+    let shas = hashear(git, dir, op, &rutas, cambios.len())?;
+    let mut entradas = String::new();
+    for (c, sha) in cambios.iter().zip(&shas) {
+        entradas.push_str(&format!("100644 {sha}\t{}\0", c.ruta));
+    }
+    Ok(entradas)
+}
+
+/// Un fichero de un arbol tal cual: modo, objeto y ruta (`ls-tree -r`).
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub(crate) struct Entrada {
+    pub modo: String,
+    pub sha: String,
+    pub ruta: String,
+}
+
+/// Los ficheros de `commit` con su modo y su objeto, en el orden de git,
+/// con un solo `ls-tree -r -z`.
+pub(crate) fn entradas_de_arbol(
+    git: &Git,
+    dir: &Path,
+    op: &str,
+    commit: &str,
+) -> Paso<Vec<Entrada>> {
+    let s = exigir(
+        git,
+        dir,
+        op,
+        Subcomando::LsTree,
+        &["-r", "-z", "--end-of-options", commit],
+    )?;
+    // Cada entrada: `<modo> <tipo> <objeto>\t<ruta>`.
+    Ok(s.split('\0')
+        .filter_map(|e| {
+            let (cabeza, ruta) = e.split_once('\t')?;
+            let mut c = cabeza.split(' ');
+            let modo = c.next()?.to_owned();
+            let sha = c.nth(1)?.to_owned();
+            Some(Entrada {
+                modo,
+                sha,
+                ruta: ruta.to_owned(),
+            })
+        })
+        .collect())
+}
+
+/// Solo para la migracion de `tc2 actualizar` (TASK-186): un commit con
+/// exactamente `entradas` (objetos que ya estan en el almacen, byte a byte y
+/// con su modo) mas `cambios`, que pisan la entrada de su misma ruta, y
+/// `padre` como padre. A diferencia de [`construir_commit`], el arbol no
+/// parte del de `padre`: lo que no esta en `entradas` no esta (el aplanado
+/// renombra y la rama de formato 2 quita `tareas/`). No mueve ninguna rama.
+pub(crate) fn construir_commit_de_entradas(
+    git: &Git,
+    dir: &Path,
+    op: &str,
+    padre: Option<&str>,
+    entradas: &[Entrada],
+    cambios: &[Cambio],
+    mensaje: &str,
+) -> Paso<String> {
+    // Solo los cambios: las entradas ya estan en un arbol de git (las de la
+    // rama de formato 2 son el codigo del proyecto, con sus nombres).
+    if let Some(malo) = cambios
+        .iter()
+        .map(|c| c.ruta.as_str())
+        .find(|r| !ruta_valida(r))
+    {
+        return Err(Informe::nuevo(op, Resultado::Error)
+            .con("motivo", "ruta-invalida")
+            .diagnostico(Mensaje::nuevo(&txt::RUTA_INVALIDA_EN_ESTADO).con("ruta", malo)));
+    }
+    let comun = dir_comun(git, dir, op)?;
+    let tmp = Temporal::nueva(&comun, op)?;
+    let indice = tmp.0.join("indice");
+    let mut lineas: String = entradas
+        .iter()
+        .filter(|e| !cambios.iter().any(|c| c.ruta == e.ruta))
+        .map(|e| format!("{} {}\t{}\0", e.modo, e.sha, e.ruta))
+        .collect();
+    if !cambios.is_empty() {
+        lineas.push_str(&entradas_de_cambios(git, dir, op, &tmp, cambios)?);
+    }
+    if !lineas.is_empty() {
+        con_entrada(
+            git,
+            dir,
+            op,
+            Subcomando::UpdateIndex,
+            Some(&indice),
+            lineas.as_bytes(),
+        )?;
+    }
+    let arbol = con_indice(git, dir, op, Subcomando::WriteTree, &[], &indice)?;
+    let mut args = vec![arbol.trim()];
+    if let Some(p) = padre {
+        args.extend(["-p", p]);
+    }
+    args.extend(["-m", mensaje]);
+    Ok(exigir(git, dir, op, Subcomando::CommitTree, &args)?
+        .trim()
+        .to_owned())
+}
+
 /// Como se sella el commit de la rama de estado (F4-2).
 #[derive(Debug, Clone, Default, PartialEq, Eq)]
 pub enum Sello {
@@ -366,24 +492,7 @@ pub(crate) fn construir_commit_sellado(
         con_indice(git, dir, op, Subcomando::ReadTree, &[b], &indice)?;
     }
     if !cambios.is_empty() {
-        // Rutas y entradas van por stdin, no por argumentos: con muchos
-        // ficheros la linea de ordenes pasaria del tope de Windows (unos
-        // 32 K caracteres) y los procesos no crecen con el numero de cambios
-        // (TASK-127).
-        let mut rutas = String::new();
-        for (i, c) in cambios.iter().enumerate() {
-            let f = tmp.0.join(format!("blob-{i}"));
-            std::fs::write(&f, c.contenido.as_bytes()).map_err(|e| {
-                Informe::nuevo(op, Resultado::Error).diagnostico(error_de_fichero(&f, &e))
-            })?;
-            rutas.push_str(&texto(op, &f)?);
-            rutas.push('\n');
-        }
-        let shas = hashear(git, dir, op, &rutas, cambios.len())?;
-        let mut entradas = String::new();
-        for (c, sha) in cambios.iter().zip(&shas) {
-            entradas.push_str(&format!("100644 {sha}\t{}\0", c.ruta));
-        }
+        let entradas = entradas_de_cambios(git, dir, op, &tmp, cambios)?;
         con_entrada(
             git,
             dir,
diff --git a/crates/tc2/src/git/puerto.rs b/crates/tc2/src/git/puerto.rs
index 74b41331..1180a3c9 100644
--- a/crates/tc2/src/git/puerto.rs
+++ b/crates/tc2/src/git/puerto.rs
@@ -69,8 +69,9 @@ pub enum Subcomando {
     ShowRef,
     /// `git status`
     Status,
-    /// `git subtree` (solo `split -P tareas <sha>`: crea commits, no mueve
-    /// ninguna rama; la historia de `tc2 actualizar`, ADR F1-12 punto 3)
+    /// `git subtree` (solo `split -P tareas <sha>`, que crea commits y no
+    /// mueve ninguna rama, y `-h`, la sonda; la historia de
+    /// `tc2 actualizar`, ADR F1-12 punto 3)
     Subtree,
     /// `git switch` (solo `switch -q <rama>`: ni crea ni descarta)
     Switch,
@@ -647,7 +648,9 @@ fn comprobar_argumentos(sub: Subcomando, args: &[&str]) -> Result<(), ErrorGit>
     if sub == Subcomando::UpdateRef && !forma_de_update_ref(args) {
         return prohibido(&args.join(" "));
     }
+    // `-h` es la sonda de que `git subtree` esta instalado (TASK-186).
     if sub == Subcomando::Subtree
+        && !matches!(args, ["-h"])
         && !matches!(args, ["split", "-P", "tareas", sha] if super::es_sha(sha))
     {
         return prohibido(&args.join(" "));
@@ -1139,7 +1142,7 @@ mod tests {
     fn subtree_y_switch_solo_en_su_forma() {
         let git = git_sin_binario();
         let sha = "a".repeat(40);
-        let malos: [(Subcomando, Vec<&str>); 12] = [
+        let malos: [(Subcomando, Vec<&str>); 14] = [
             (Subcomando::Subtree, vec!["split", "-P", "tareas"]),
             (Subcomando::Subtree, vec!["split", "-P", "otra", &sha]),
             (Subcomando::Subtree, vec!["split", "-P", "tareas", "HEAD"]),
@@ -1148,6 +1151,8 @@ mod tests {
                 vec!["split", "-P", "tareas", &sha, "--rejoin"],
             ),
             (Subcomando::Subtree, vec!["add", "-P", "tareas", &sha]),
+            (Subcomando::Subtree, vec!["-h", "x"]),
+            (Subcomando::Subtree, vec!["--help"]),
             (
                 Subcomando::Subtree,
                 vec!["push", "-P", "tareas", "origin", "x"],
@@ -1165,6 +1170,7 @@ mod tests {
         }
         for (sub, args) in [
             (Subcomando::Subtree, vec!["split", "-P", "tareas", &sha]),
+            (Subcomando::Subtree, vec!["-h"]),
             (Subcomando::Switch, vec!["-q", "develop"]),
         ] {
             let r = git.ejecutar(Path::new("."), sub, &args);
diff --git a/crates/tc2/src/i18n/catalogo/actualizar.rs b/crates/tc2/src/i18n/catalogo/actualizar.rs
index f82e0e80..7b7109a1 100644
--- a/crates/tc2/src/i18n/catalogo/actualizar.rs
+++ b/crates/tc2/src/i18n/catalogo/actualizar.rs
@@ -102,6 +102,30 @@ crate::i18n::textos! {
         es: "linea {linea}: la clave \"{clave}\" esta repetida",
         en: "line {linea}: the key \"{clave}\" is repeated",
     }
+    SIN_SUBTREE {
+        es: "git subtree no esta instalado (en algunas distribuciones es un paquete aparte, git-subtree); sin el no se puede llevar la historia de tareas/ a la rama de estado",
+        en: "git subtree is not installed (in some distributions it is a separate package, git-subtree); without it the history of tareas/ cannot be moved to the state branch",
+    }
+    RAMA_PREVIA {
+        es: "la rama {rama} ya existe; borrala o renombrala antes de migrar (la migracion no la toca)",
+        en: "the branch {rama} already exists; delete or rename it before migrating (the migration does not touch it)",
+    }
+    TAREA_SIN_HASH {
+        es: "{tarea} no tiene un tarea.md que la 2.0 lea; corrigelo en la 0.16 antes de migrar",
+        en: "{tarea} has no tarea.md that 2.0 can read; fix it in 0.16 before migrating",
+    }
+    HASH_DISTINTO {
+        es: "{tarea} ya no es como en el plan; vuelve a simular",
+        en: "{tarea} is no longer as in the plan; simulate again",
+    }
+    DESTINO_REPETIDO {
+        es: "dos ficheros de tareas/ irian a {ruta}",
+        en: "two files of tareas/ would go to {ruta}",
+    }
+    NO_SE_ADELANTO {
+        es: "la rama {rama} no se pudo adelantar ({estado})",
+        en: "the branch {rama} could not be advanced ({estado})",
+    }
     CONFIG_CLAVE {
         es: "con la traduccion de la 0.16, {clave}: {error}",
         en: "with the 0.16 translation, {clave}: {error}",
diff --git a/crates/tc2/src/migrar.rs b/crates/tc2/src/migrar.rs
index 7f165532..ae95c879 100644
--- a/crates/tc2/src/migrar.rs
+++ b/crates/tc2/src/migrar.rs
@@ -26,6 +26,7 @@
 
 pub mod adopcion;
 pub mod formato2;
+pub mod historia;
 
 use std::collections::{BTreeMap, BTreeSet};
 use std::path::{Path, PathBuf};
@@ -167,6 +168,39 @@ fn motivo(doc: &Documento) -> Option<String> {
     (!parrafo.is_empty()).then(|| parrafo.join(" "))
 }
 
+/// El `tarea.md` de formato 2 de una tarea de formato 1 ya leida, o el
+/// motivo por el que bloquea si la 2.0 no lo lee (`sin-motivo`, una
+/// archivada sin `## Descartada`; `no-convertible`, cualquier otro caso);
+/// `None` si la tarea no es de formato 1. El hash del plan y la historia
+/// (TASK-186) salen de aqui, asi que no pueden discrepar.
+fn convertida(
+    doc: &Documento,
+    partes: &crate::tarea::yaml::Partes<'_>,
+    estado: &str,
+    motivo: Option<String>,
+) -> Option<Result<String, &'static str>> {
+    let Documento::Formato1(v1, _) = doc else {
+        return None;
+    };
+    let sin_motivo = estado == "descartada" && motivo.is_none();
+    let nuevo = formato2::tarea(v1, partes.cuerpo, estado, motivo);
+    Some(if crate::tarea::leer(&nuevo).is_ok() {
+        Ok(nuevo)
+    } else if sin_motivo {
+        Err("sin-motivo")
+    } else {
+        Err("no-convertible")
+    })
+}
+
+/// [`convertida`] desde el texto de un `tarea.md` de la 0.16 en `estado`.
+pub(crate) fn tarea_2(texto: &str, estado: &str) -> Option<Result<String, &'static str>> {
+    let doc = crate::tarea::leer(texto).ok()?;
+    let partes = crate::tarea::yaml::partir(texto).ok()?;
+    let m = (estado == "descartada").then(|| motivo(&doc)).flatten();
+    convertida(&doc, &partes, estado, m)
+}
+
 /// Los movimientos de las tareas de la vista: una accion por tarea, en
 /// orden de carpeta e ID. Devuelve tambien las precondiciones (tareas a
 /// medias) y los totales.
@@ -248,15 +282,13 @@ fn movimientos(vista: &Vista<'_>, plan: &mut Plan) -> Result<Vec<Accion>, Inform
         // `## Descartada` no tiene motivo y el ADR dice «a pedir» (decision
         // de Carlos: la persona lo escribe en la 0.16 antes de aplicar).
         let mut bloquea = None;
-        if let (Some(Ok(Documento::Formato1(v1, _))), Some(p)) = (&doc, &partes) {
-            let sin_motivo = estado == "descartada" && m.is_none();
-            let nuevo = formato2::tarea(v1, p.cuerpo, estado, m);
-            if crate::tarea::leer(&nuevo).is_ok() {
-                a = a.con("hash", distribucion::sha256::hex(nuevo.as_bytes()));
-            } else if sin_motivo {
-                bloquea = Some("sin-motivo");
-            } else {
-                bloquea = Some("no-convertible");
+        if let (Some(Ok(d)), Some(p)) = (&doc, &partes) {
+            match convertida(d, p, estado, m) {
+                Some(Ok(nuevo)) => {
+                    a = a.con("hash", distribucion::sha256::hex(nuevo.as_bytes()));
+                }
+                Some(Err(motivo)) => bloquea = Some(motivo),
+                None => {}
             }
         }
         acciones.push(a);
diff --git a/crates/tc2/src/migrar/historia.rs b/crates/tc2/src/migrar/historia.rs
new file mode 100644
index 00000000..ce35a444
--- /dev/null
+++ b/crates/tc2/src/migrar/historia.rs
@@ -0,0 +1,621 @@
+//! La historia de `tc2 actualizar` (TASK-186; ADR F1-12 punto 3): los
+//! commits que pasan `tareas/` de la 0.16 a la rama de estado de la 2.0 y el
+//! proyecto a formato 2, construidos con plumbing sobre el SHA `base` (no
+//! sobre `HEAD`) y sin tocar ningun worktree ni el indice del repo.
+//!
+//! [`construir`] solo crea objetos:
+//! 1. el split (`git subtree split -P tareas <base>`), huerfano y con la
+//!    historia de `tareas/`;
+//! 2. el aplanado: los mismos objetos, byte a byte y con su modo, en
+//!    `<ID>/...` en vez de `<carpeta>/<ID-slug>/...`, sin los `.gitkeep` de
+//!    las carpetas y con el trailer `Migrado-desde: <base>`;
+//! 3. el commit de formato 2: cada `tarea.md` convertido por
+//!    [`super::tarea_2`], el mismo camino que el `hash` del plan;
+//! 4. la rama de formato 2: el arbol de `base` sin `tareas/`, con `/tareas/`
+//!    en el `.gitignore` y la config de formato 2, y `base` como padre.
+//!
+//! [`fijar`] escribe las dos refs al final: `actualizar/formato-2` con
+//! `branch` (sin `-f`) y `taskcodetwo/tareas` con
+//! [`crate::estado::adelantar`], solo por fast-forward. Ni `switch` ni
+//! montaje ni vuelta atras: son de TASK-187, que es quien la despacha.
+
+use std::collections::{BTreeMap, BTreeSet};
+use std::path::Path;
+
+use super::{CARPETAS, NOMBRE, Plan};
+use crate::contrato::{Informe, Resultado};
+use crate::estado::Tareas;
+use crate::git::estado::{self as ge, Entrada};
+use crate::git::{self, Cambio, Git, Subcomando};
+use crate::huella::{RAMA_ESTADO, RAMA_FORMATO_2};
+use crate::i18n::Mensaje;
+use crate::i18n::catalogo::actualizar as txt;
+
+/// Los SHA de los cuatro commits de la historia.
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub struct Historia {
+    pub split: String,
+    pub aplanado: String,
+    pub formato2: String,
+    pub rama_formato2: String,
+}
+
+/// Una tarea del plan: su carpeta bajo `tareas/`, su destino, su estado y
+/// el hash del `tarea.md` de formato 2.
+struct Movimiento<'a> {
+    origen: &'a str,
+    destino: &'a str,
+    estado: &'a str,
+    hash: Option<&'a str>,
+}
+
+fn rechazada(motivo: &'static str, m: Mensaje) -> Informe {
+    Informe::nuevo(NOMBRE, Resultado::Rechazada)
+        .con("motivo", motivo)
+        .diagnostico(m)
+}
+
+/// Si `git subtree` esta instalado (en Alpine y en Fedora/RHEL es un
+/// paquete aparte): `git subtree -h` lo dice sin escribir nada. Sin el,
+/// `rechazada motivo=sin-subtree`.
+pub fn comprobar_subtree(g: &Git, principal: &Path) -> Result<(), Informe> {
+    let s = git::correr(g, principal, NOMBRE, Subcomando::Subtree, &["-h"])?;
+    if format!("{}{}", s.stdout, s.stderr).contains("git subtree") {
+        Ok(())
+    } else {
+        Err(rechazada("sin-subtree", Mensaje::nuevo(&txt::SIN_SUBTREE)))
+    }
+}
+
+/// Una rama de estado o de formato 2 que ya existe no se toca: el split es
+/// huerfano y no la adelanta por fast-forward (decision de Carlos,
+/// 2026-12-11).
+fn sin_ramas_previas(g: &Git, principal: &Path) -> Result<(), Informe> {
+    for (rama, motivo) in [
+        (RAMA_ESTADO, "rama-de-estado-previa"),
+        (RAMA_FORMATO_2, "rama-formato-2-previa"),
+    ] {
+        if git::commit_de(g, principal, NOMBRE, &format!("refs/heads/{rama}"))?.is_some() {
+            return Err(rechazada(
+                motivo,
+                Mensaje::nuevo(&txt::RAMA_PREVIA).con("rama", rama),
+            ));
+        }
+    }
+    Ok(())
+}
+
+fn movimientos(plan: &Plan) -> Vec<Movimiento<'_>> {
+    plan.acciones
+        .iter()
+        .filter(|a| a.clase == "tarea")
+        .filter_map(|a| {
+            let valor = |k: &str| {
+                a.extra
+                    .iter()
+                    .find(|(c, _)| *c == k)
+                    .map(|(_, v)| v.as_str())
+            };
+            Some(Movimiento {
+                origen: a.ruta.strip_prefix("tareas/")?,
+                destino: valor("a")?,
+                estado: valor("estado")?,
+                hash: valor("hash"),
+            })
+        })
+        .collect()
+}
+
+/// Las entradas del split en su sitio de la 2.0: lo de una carpeta de tarea
+/// del plan pasa a `<destino>/...`; el `.gitkeep` de una carpeta de estado
+/// se va (ADR F1-12); lo demas (`ROADMAP.md`, ficheros sueltos) se queda
+/// donde esta. Dos entradas en la misma ruta son un error.
+fn aplanar(entradas: &[Entrada], movs: &[Movimiento<'_>]) -> Result<Vec<Entrada>, Informe> {
+    let por_origen: BTreeMap<&str, &str> = movs.iter().map(|m| (m.origen, m.destino)).collect();
+    let mut vistas = BTreeSet::new();
+    let mut v = Vec::with_capacity(entradas.len());
+    for e in entradas {
+        let mut partes = e.ruta.splitn(3, '/');
+        let (carpeta, id, resto) = (partes.next(), partes.next(), partes.next());
+        let ruta = match (carpeta, id, resto) {
+            (Some(c), Some(i), Some(r)) if por_origen.contains_key(format!("{c}/{i}").as_str()) => {
+                format!("{}/{r}", por_origen[format!("{c}/{i}").as_str()])
+            }
+            (Some(c), Some(".gitkeep"), None) if CARPETAS.iter().any(|(k, _)| *k == c) => {
+                continue;
+            }
+            _ => e.ruta.clone(),
+        };
+        if !vistas.insert(ruta.clone()) {
+            return Err(rechazada(
+                "destino-repetido",
+                Mensaje::nuevo(&txt::DESTINO_REPETIDO).con("ruta", ruta),
+            ));
+        }
+        v.push(Entrada { ruta, ..e.clone() });
+    }
+    Ok(v)
+}
+
+/// El `.gitignore` con `/tareas/`, si no la ignoraba ya: en la 2.0
+/// `tareas/` es el worktree de la rama de estado (ADR F1-1).
+fn con_tareas_ignoradas(gitignore: &str) -> String {
+    let ya = gitignore
+        .lines()
+        .any(|l| matches!(l.trim(), "tareas" | "tareas/" | "/tareas" | "/tareas/"));
+    if ya {
+        return gitignore.to_owned();
+    }
+    let mut s = gitignore.to_owned();
+    if !s.is_empty() && !s.ends_with('\n') {
+        s.push('\n');
+    }
+    s.push_str("/tareas/\n");
+    s
+}
+
+/// Los cuatro commits de la historia sobre `base`, sin escribir ninguna
+/// ref. `plan` es el que dio [`super::planificar`] sobre `base` y
+/// `config_2`, la config de formato 2 ya convertida (`--config`).
+pub fn construir(
+    g: &Git,
+    principal: &Path,
+    base: &str,
+    plan: &Plan,
+    config_2: &str,
+) -> Result<Historia, Informe> {
+    comprobar_subtree(g, principal)?;
+    sin_ramas_previas(g, principal)?;
+    let movs = movimientos(plan);
+    if let Some(m) = movs.iter().find(|m| m.hash.is_none()) {
+        return Err(rechazada(
+            "no-convertible",
+            Mensaje::nuevo(&txt::TAREA_SIN_HASH).con("tarea", m.origen),
+        ));
+    }
+    let split = git::exigir(
+        g,
+        principal,
+        NOMBRE,
+        Subcomando::Subtree,
+        &["split", "-P", "tareas", base],
+    )?;
+    let split = split.lines().last().unwrap_or_default().trim().to_owned();
+    let aplanadas = aplanar(&ge::entradas_de_arbol(g, principal, NOMBRE, &split)?, &movs)?;
+    let aplanado = ge::construir_commit_de_entradas(
+        g,
+        principal,
+        NOMBRE,
+        Some(&split),
+        &aplanadas,
+        &[],
+        &format!("taskcodetwo: tareas/ aplanada\n\nMigrado-desde: {base}\n"),
+    )?;
+
+    let rutas: Vec<String> = movs
+        .iter()
+        .map(|m| format!("tareas/{}/tarea.md", m.origen))
+        .collect();
+    let refs: Vec<&str> = rutas.iter().map(String::as_str).collect();
+    let textos = ge::leer_blobs(g, principal, NOMBRE, base, &refs)?;
+    let mut cambios = Vec::with_capacity(movs.len());
+    for (m, texto) in movs.iter().zip(textos) {
+        let nuevo = match texto.as_deref().and_then(|t| super::tarea_2(t, m.estado)) {
+            Some(Ok(n)) => n,
+            _ => {
+                return Err(rechazada(
+                    "no-convertible",
+                    Mensaje::nuevo(&txt::TAREA_SIN_HASH).con("tarea", m.origen),
+                ));
+            }
+        };
+        if Some(distribucion::sha256::hex(nuevo.as_bytes()).as_str()) != m.hash {
+            return Err(rechazada(
+                "plan-distinto",
+                Mensaje::nuevo(&txt::HASH_DISTINTO).con("tarea", m.origen),
+            ));
+        }
+        cambios.push(Cambio::nuevo(format!("{}/tarea.md", m.destino), nuevo));
+    }
+    let formato2 = ge::construir_commit(
+        g,
+        principal,
+        NOMBRE,
+        Some(&aplanado),
+        &cambios,
+        "taskcodetwo: tareas en formato 2\n",
+    )?
+    .unwrap_or_else(|| aplanado.clone());
+
+    let codigo: Vec<Entrada> = ge::entradas_de_arbol(g, principal, NOMBRE, base)?
+        .into_iter()
+        .filter(|e| !e.ruta.starts_with("tareas/"))
+        .collect();
+    let gitignore = ge::leer_blobs(g, principal, NOMBRE, base, &[".gitignore"])?
+        .pop()
+        .flatten()
+        .unwrap_or_default();
+    let rama_formato2 = ge::construir_commit_de_entradas(
+        g,
+        principal,
+        NOMBRE,
+        Some(base),
+        &codigo,
+        &[
+            Cambio::nuevo(".gitignore", con_tareas_ignoradas(&gitignore)),
+            Cambio::nuevo(crate::config::RUTA, config_2),
+        ],
+        "taskcodetwo: proyecto en formato 2\n",
+    )?;
+    Ok(Historia {
+        split,
+        aplanado,
+        formato2,
+        rama_formato2,
+    })
+}
+
+/// Escribe las refs de `h`: `actualizar/formato-2` y, por fast-forward,
+/// `taskcodetwo/tareas`. No cambia de rama ni monta `tareas/`.
+pub fn fijar(g: &Git, principal: &Path, h: &Historia) -> Result<(), Informe> {
+    git::exigir(
+        g,
+        principal,
+        NOMBRE,
+        Subcomando::Branch,
+        &[RAMA_FORMATO_2, &h.rama_formato2],
+    )?;
+    match crate::estado::adelantar(g, principal, &h.formato2).map_err(|i| i.renombrado(NOMBRE))? {
+        Tareas::SinMontar | Tareas::AlDia => Ok(()),
+        otra => Err(rechazada(
+            "rama-de-estado",
+            Mensaje::nuevo(&txt::NO_SE_ADELANTO)
+                .con("rama", RAMA_ESTADO)
+                .con("estado", otra.texto()),
+        )),
+    }
+}
+
+#[cfg(test)]
+#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
+mod tests {
+    use super::*;
+    use crate::git::prueba::{Carpeta, aislar, carpeta, entorno, sh};
+
+    const DECLARADA: &str = "verificacion:\n  shell: 'bash'\n  perfiles:\n    completa:\n      runner: {github: 'linux'}\n";
+    const CONFIG_016: &str = "rama_base: develop\nmodo_flujo: automatico\ncomando_verificacion: cargo test\ntimeout_verificacion: 60\n";
+
+    fn tarea_016(id: &str, cuerpo: &str) -> String {
+        format!(
+            "---\nid: {id}\ntitulo: \"Uno\"\ntipo: feature\nsprint: 1\netiquetas: []\ncomplejidad: media\nmodelo_sugerido: sonnet\nestado: planificada\nplan_aprobado: false\nrama: feature/x\nasignado_a: ana\nagente_revisor: general-purpose\nskills_recomendados: []\nregla_seleccion_skill: null\nultimo_commit_revisado: null\nrevision_codex: false\ntokens_diseno: null\ntokens_implementacion: null\ntokens_revision: null\ncreado: 2026-11-01\nactualizado: 2026-11-01\ndependencias: []\n---\n## Objetivo\n\nUno.\n{cuerpo}"
+        )
+    }
+
+    fn entrada(modo: &str, ruta: &str) -> Entrada {
+        Entrada {
+            modo: modo.to_owned(),
+            sha: "a".repeat(40),
+            ruta: ruta.to_owned(),
+        }
+    }
+
+    /// C1 (ligero): el renombre sale del plan, conserva modo y objeto, quita
+    /// el `.gitkeep` de las carpetas de estado y deja lo demas; dos destinos
+    /// iguales son un error.
+    #[test]
+    fn aplanar_desde_el_plan() {
+        let movs = [
+            Movimiento {
+                origen: "00-planificadas/TASK-001-uno",
+                destino: "TASK-001",
+                estado: "planificada",
+                hash: Some("x"),
+            },
+            Movimiento {
+                origen: "04-terminadas/TASK-002",
+                destino: "TASK-002",
+                estado: "terminada",
+                hash: Some("y"),
+            },
+        ];
+        let entradas = [
+            entrada("100644", "00-planificadas/.gitkeep"),
+            entrada("100644", "00-planificadas/TASK-001-uno/tarea.md"),
+            entrada("100755", "04-terminadas/TASK-002/planificacion/x.sh"),
+            entrada("100644", "ROADMAP.md"),
+            entrada("100644", ".gitkeep"),
+            entrada("100644", "00-planificadas/LEEME.md"),
+        ];
+        let v = aplanar(&entradas, &movs).unwrap();
+        let rutas: Vec<(&str, &str)> = v
+            .iter()
+            .map(|e| (e.modo.as_str(), e.ruta.as_str()))
+            .collect();
+        assert_eq!(
+            rutas,
+            [
+                ("100644", "TASK-001/tarea.md"),
+                ("100755", "TASK-002/planificacion/x.sh"),
+                ("100644", "ROADMAP.md"),
+                ("100644", ".gitkeep"),
+                ("100644", "00-planificadas/LEEME.md"),
+            ]
+        );
+        assert!(v.iter().all(|e| e.sha == "a".repeat(40)));
+        let choque = [
+            entrada("100644", "04-terminadas/TASK-002/tarea.md"),
+            entrada("100644", "TASK-002/tarea.md"),
+        ];
+        let r = aplanar(&choque, &movs);
+        assert!(
+            matches!(&r, Err(i) if i.valor("motivo") == Some("destino-repetido")),
+            "{r:?}"
+        );
+    }
+
+    /// Un repo de la 0.16 con dos tareas en dos carpetas, un binario, un
+    /// ejecutable, el `.gitkeep`, `ROADMAP.md` y codigo fuera de `tareas/`.
+    fn repo_016(nombre: &str) -> (Carpeta, Git) {
+        let d = carpeta(&format!("historia-{nombre}")).unwrap();
+        aislar(&d).unwrap();
+        let r = d.join("repo");
+        sh(&d, &d, &["init", "-q", "-b", "develop", "repo"]).unwrap();
+        let escribir = |ruta: &str, bytes: &[u8]| {
+            let f = r.join(ruta);
+            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
+            std::fs::write(f, bytes).unwrap();
+        };
+        escribir("tareas/00-planificadas/.gitkeep", b"");
+        escribir(
+            "tareas/00-planificadas/TASK-001/tarea.md",
+            tarea_016("TASK-001", "").as_bytes(),
+        );
+        escribir(
+            "tareas/04-terminadas/TASK-002/tarea.md",
+            tarea_016("TASK-002", "").as_bytes(),
+        );
+        escribir(
+            "tareas/04-terminadas/TASK-002/planificacion/dato.bin",
+            &[0, 159, 146, 150, 255, 10],
+        );
+        escribir(
+            "tareas/04-terminadas/TASK-002/planificacion/x.sh",
+            b"echo hola\n",
+        );
+        escribir("tareas/ROADMAP.md", b"# Roadmap\n");
+        escribir(".taskcode/config.yml", CONFIG_016.as_bytes());
+        escribir(".gitignore", b"target/");
+        escribir("src/a.rs", b"fn main() {}\n");
+        sh(&d, &r, &["add", "-A"]).unwrap();
+        sh(
+            &d,
+            &r,
+            &[
+                "update-index",
+                "--chmod=+x",
+                "tareas/04-terminadas/TASK-002/planificacion/x.sh",
+            ],
+        )
+        .unwrap();
+        sh(&d, &r, &["commit", "-q", "-m", "0.16"]).unwrap();
+        let g = Git::nuevo().con_entorno(entorno(&d));
+        (d, g)
+    }
+
+    fn preparar(d: &Carpeta, g: &Git) -> (std::path::PathBuf, String, Plan, String) {
+        let r = d.join("repo");
+        let base = sh(d, &r, &["rev-parse", "HEAD"]).unwrap();
+        let plan = super::super::planificar(g, &r, None, Some(DECLARADA)).unwrap();
+        let config_2 = super::super::formato2::config(CONFIG_016, DECLARADA).unwrap();
+        (r, base, plan, config_2)
+    }
+
+    /// C1, C2 y C3 (pesado): los cuatro commits sobre la base, dos veces con
+    /// los mismos arboles y sin mover ninguna ref; despues `fijar` escribe
+    /// solo las dos ramas, sin `update-ref` sobre `refs/heads/`, y una
+    /// segunda migracion ve la rama de estado y se niega.
+    #[test]
+    fn historia_en_un_repo_real() {
+        let (d, g) = repo_016("real");
+        let (r, base, plan, config_2) = preparar(&d, &g);
+        let refs = |r: &Path| sh(&d, r, &["for-each-ref"]).unwrap();
+        let antes = refs(&r);
+        let h = construir(&g, &r, &base, &plan, &config_2).unwrap();
+        assert_eq!(refs(&r), antes, "construir no mueve refs");
+        assert_eq!(sh(&d, &r, &["status", "--porcelain"]).unwrap(), "");
+        let arbol = |c: &str| sh(&d, &r, &["rev-parse", &format!("{c}^{{tree}}")]).unwrap();
+
+        // El split: huerfano y con el arbol de `tareas/` de la base.
+        assert!(sh(&d, &r, &["merge-base", &h.split, &base]).is_err());
+        assert_eq!(
+            arbol(&h.split),
+            sh(&d, &r, &["rev-parse", &format!("{base}:tareas")]).unwrap()
+        );
+        // El aplanado: solo renombres (y la `D` del `.gitkeep`), byte a byte.
+        let cambios = sh(
+            &d,
+            &r,
+            &[
+                "diff-tree",
+                "-r",
+                "-M",
+                "--name-status",
+                &h.split,
+                &h.aplanado,
+            ],
+        )
+        .unwrap();
+        for l in cambios.lines() {
+            assert!(
+                l.starts_with("R100\t") || l == "D\t00-planificadas/.gitkeep",
+                "{cambios}"
+            );
+        }
+        assert_eq!(cambios.lines().count(), 5, "{cambios}");
+        assert!(
+            sh(&d, &r, &["log", "-1", "--format=%B", &h.aplanado])
+                .unwrap()
+                .contains(&format!("Migrado-desde: {base}"))
+        );
+        let blob = |c: &str, p: &str| sh(&d, &r, &["rev-parse", &format!("{c}:{p}")]).unwrap();
+        assert_eq!(
+            blob(&h.aplanado, "TASK-002/planificacion/dato.bin"),
+            blob(
+                &base,
+                "tareas/04-terminadas/TASK-002/planificacion/dato.bin"
+            )
+        );
+        assert!(
+            sh(
+                &d,
+                &r,
+                &["ls-tree", &h.aplanado, "TASK-002/planificacion/x.sh"]
+            )
+            .unwrap()
+            .starts_with("100755 ")
+        );
+        // El formato 2: el `tarea.md` con el hash del plan.
+        let t1 = sh(
+            &d,
+            &r,
+            &[
+                "cat-file",
+                "blob",
+                &format!("{}:TASK-001/tarea.md", h.formato2),
+            ],
+        )
+        .unwrap();
+        let hash = plan
+            .acciones
+            .iter()
+            .find(|a| a.ruta == "tareas/00-planificadas/TASK-001")
+            .and_then(|a| a.extra.iter().find(|(k, _)| *k == "hash"))
+            .map(|(_, v)| v.clone())
+            .unwrap();
+        // `sh` recorta: el fichero acaba en salto de linea.
+        assert_eq!(
+            distribucion::sha256::hex(format!("{t1}\n").as_bytes()),
+            hash
+        );
+        // La rama de formato 2: la base sin `tareas/`, con el `.gitignore`
+        // y la config, y la base de padre.
+        let ficheros = sh(&d, &r, &["ls-tree", "-r", "--name-only", &h.rama_formato2]).unwrap();
+        assert_eq!(ficheros, ".gitignore\n.taskcode/config.yml\nsrc/a.rs");
+        assert_eq!(
+            sh(
+                &d,
+                &r,
+                &["show", &format!("{}:.gitignore", h.rama_formato2)]
+            )
+            .unwrap(),
+            "target/\n/tareas/"
+        );
+        assert_eq!(
+            sh(
+                &d,
+                &r,
+                &["show", &format!("{}:.taskcode/config.yml", h.rama_formato2)]
+            )
+            .unwrap(),
+            config_2.trim_end()
+        );
+        assert_eq!(
+            sh(&d, &r, &["rev-parse", &format!("{}^", h.rama_formato2)]).unwrap(),
+            base
+        );
+
+        // Dos veces, los mismos arboles.
+        let otra = construir(&g, &r, &base, &plan, &config_2).unwrap();
+        for (a, b) in [
+            (&h.split, &otra.split),
+            (&h.aplanado, &otra.aplanado),
+            (&h.formato2, &otra.formato2),
+            (&h.rama_formato2, &otra.rama_formato2),
+        ] {
+            assert_eq!(arbol(a), arbol(b));
+        }
+
+        // `fijar`: solo las dos ramas; HEAD y el arbol, igual.
+        let g2 = Git::nuevo().con_entorno(entorno(&d));
+        fijar(&g2, &r, &h).unwrap();
+        assert!(
+            g2.registro()
+                .iter()
+                .all(|l| !(l.contains("update-ref") && l.contains("refs/heads/"))),
+            "{:?}",
+            g2.registro()
+        );
+        assert_eq!(
+            sh(&d, &r, &["rev-parse", "refs/heads/actualizar/formato-2"]).unwrap(),
+            h.rama_formato2
+        );
+        assert_eq!(
+            sh(&d, &r, &["rev-parse", "refs/heads/taskcodetwo/tareas"]).unwrap(),
+            h.formato2
+        );
+        assert_eq!(sh(&d, &r, &["rev-parse", "HEAD"]).unwrap(), base);
+        assert_eq!(
+            sh(&d, &r, &["symbolic-ref", "HEAD"]).unwrap(),
+            "refs/heads/develop"
+        );
+        assert_eq!(sh(&d, &r, &["status", "--porcelain"]).unwrap(), "");
+
+        // Con la rama de estado ya creada, se niega antes de escribir.
+        let antes = refs(&r);
+        let e = construir(&g, &r, &base, &plan, &config_2).unwrap_err();
+        assert_eq!(e.valor("motivo"), Some("rama-de-estado-previa"));
+        assert_eq!(e.resultado, Resultado::Rechazada);
+        assert_eq!(refs(&r), antes);
+    }
+
+    /// Un plan cuyo `hash` ya no es el del `tarea.md` sale `rechazada
+    /// motivo=plan-distinto`; y si la rama de estado aparece entre
+    /// `construir` y `fijar` sin ser antepasada (`adelantar` da `diverge`),
+    /// `rechazada motivo=rama-de-estado` y la rama sigue donde estaba.
+    #[test]
+    fn plan_distinto_y_rama_que_diverge() {
+        let (d, g) = repo_016("distinto");
+        let (r, base, plan, config_2) = preparar(&d, &g);
+        let mut otro = plan.clone();
+        for a in otro.acciones.iter_mut().filter(|a| a.clase == "tarea") {
+            for (k, v) in a.extra.iter_mut() {
+                if *k == "hash" {
+                    *v = "0".repeat(64);
+                }
+            }
+        }
+        let e = construir(&g, &r, &base, &otro, &config_2).unwrap_err();
+        assert_eq!(e.valor("motivo"), Some("plan-distinto"), "{e:?}");
+
+        let h = construir(&g, &r, &base, &plan, &config_2).unwrap();
+        sh(&d, &r, &["branch", "taskcodetwo/tareas", &base]).unwrap();
+        let e = fijar(&g, &r, &h).unwrap_err();
+        assert_eq!(e.valor("motivo"), Some("rama-de-estado"), "{e:?}");
+        assert_eq!(e.resultado, Resultado::Rechazada);
+        assert_eq!(
+            sh(&d, &r, &["rev-parse", "taskcodetwo/tareas"]).unwrap(),
+            base
+        );
+    }
+
+    /// C4 (pesado): sin `git subtree` (un `GIT_EXEC_PATH` vacio), sale
+    /// `rechazada motivo=sin-subtree` sin crear refs ni objetos.
+    #[test]
+    fn sin_subtree_no_escribe_nada() {
+        let (d, g) = repo_016("sin-subtree");
+        let (r, base, plan, config_2) = preparar(&d, &g);
+        let vacia = d.join("exec-vacio");
+        std::fs::create_dir_all(&vacia).unwrap();
+        let mut ent = entorno(&d);
+        ent.push(("GIT_EXEC_PATH".into(), vacia.into_os_string()));
+        let sin = Git::nuevo().con_entorno(ent);
+        let objetos = || sh(&d, &r, &["count-objects", "-v"]).unwrap();
+        let (refs, antes) = (sh(&d, &r, &["for-each-ref"]).unwrap(), objetos());
+        let e = construir(&sin, &r, &base, &plan, &config_2).unwrap_err();
+        assert_eq!(e.valor("motivo"), Some("sin-subtree"), "{e:?}");
+        assert_eq!(e.resultado, Resultado::Rechazada);
+        assert_eq!(sh(&d, &r, &["for-each-ref"]).unwrap(), refs);
+        assert_eq!(objetos(), antes);
+        assert!(comprobar_subtree(&g, &r).is_ok());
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
tareas/{01-en-diseno => 02-en-curso}/TASK-186/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-186/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-186/tarea.md                                    | 8 +++++++-
 3 files changed, 7 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Tareas` (crates/tc2/src/estado/transaccion.rs:185) ~ `tarea` (crates/tc2/src/ciclo/modelos.rs:134), `tarea` (crates/tc2/src/ciclo/operacion.rs:123), `tarea` (crates/tc2/src/lote/mod.rs:883) y 11 mas
- `texto` (crates/tc2/src/estado/transaccion.rs:197) ~ `texto` (crates/tc2/src/actualizar_cli.rs:391), `texto` (crates/tc2/src/config/claves.rs:100), `texto` (crates/tc2/src/config/claves.rs:181) y 41 mas
- `Entrada` (crates/tc2/src/git/estado.rs:344) ~ `Entrada` (crates/tc2/src/alta.rs:31), `Entrada` (crates/tc2/src/confianza/mod.rs:142), `Entrada` (crates/tc2/src/estimacion/forma.rs:86) y 10 mas
- `tarea_2` (crates/tc2/src/migrar.rs:197) ~ `tarea` (crates/tc2/src/ciclo/modelos.rs:134), `tarea` (crates/tc2/src/ciclo/operacion.rs:123), `tarea` (crates/tc2/src/lote/mod.rs:883) y 12 mas
- `Historia` (crates/tc2/src/migrar/historia.rs:36) ~ `historia` (crates/tc2/src/git/mod.rs:192), `Historia` (crates/tc2/src/init/inventario.rs:479)
- `Movimiento` (crates/tc2/src/migrar/historia.rs:45) ~ `movimientos` (crates/tc2/src/migrar.rs:173)
- `rechazada` (crates/tc2/src/migrar/historia.rs:52) ~ `rechazada` (crates/tc2/src/estado/transaccion.rs:49)
- `movimientos` (crates/tc2/src/migrar/historia.rs:88) ~ `movimientos` (crates/tc2/src/migrar.rs:173)
- `aplanar` (crates/tc2/src/migrar/historia.rs:113) ~ `aplazar` (crates/tc2/src/plan_dato.rs:19), `aplazar` (crates/tc2/src/plan_dato.rs:127)
- `tarea_016` (crates/tc2/src/migrar/historia.rs:288) ~ `tarea_016` (crates/tc2/tests/actualizar_proyecto.rs:18)
- `entrada` (crates/tc2/src/migrar/historia.rs:294) ~ `Entrada` (crates/tc2/src/alta.rs:31), `Entrada` (crates/tc2/src/confianza/mod.rs:142), `Entrada` (crates/tc2/src/estimacion/forma.rs:86) y 10 mas
- `repo_016` (crates/tc2/src/migrar/historia.rs:358) ~ `repo_016` (crates/tc2/tests/metricas.rs:194)
- `preparar` (crates/tc2/src/migrar/historia.rs:405) ~ `preparar` (crates/tc2/src/git/rama.rs:300), `preparar` (crates/tc2/src/roadmap/mod.rs:515), `preparar` (crates/tc2/tests/comun/remoto.rs:85) y 1 mas

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `Tareas` (crates/tc2/src/estado/transaccion.rs:185) ~ `tarea_2` (crates/tc2/src/migrar.rs:197)
- `Entrada` (crates/tc2/src/git/estado.rs:344) ~ `entrada` (crates/tc2/src/migrar/historia.rs:294)
- `Movimiento` (crates/tc2/src/migrar/historia.rs:45) ~ `movimientos` (crates/tc2/src/migrar/historia.rs:88)

