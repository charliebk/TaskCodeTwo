# Peticion de revision — TASK-151 (ronda 1)

- Tarea: TASK-151 — Regla 4D: Identidad de tarea y arreglo de formato-1
- Rama revisada: fix/task-151-regla-4d-identidad-de-tarea-y-arreglo-de
- Rama base: develop
- Commit revisado (HEAD): 784e7723743d96b53e86274fb32e86fd3ebe1544
- Fecha: 2026-11-26
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-151 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-151/tarea.md
- tareas/03-en-revision/TASK-151/planificacion/
- crates/tc2/src/alta.rs
- crates/tc2/src/ciclo/mod.rs
- crates/tc2/src/estado/dueno.rs
- crates/tc2/src/estado/mod.rs
- crates/tc2/src/estado/tareas.rs
- crates/tc2/src/estimacion/mod.rs
- crates/tc2/src/git/mod.rs
- crates/tc2/src/git/rama.rs
- crates/tc2/src/git/worktree.rs
- crates/tc2/src/hallazgos/orden.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/plan/mod.rs
- crates/tc2/src/progreso/fichero.rs
- crates/tc2/src/progreso/mod.rs
- crates/tc2/src/revision/mod.rs
- crates/tc2/src/seleccion/orden.rs
- crates/tc2/src/tarea/mod.rs
- crates/tc2/src/tarea/modelo.rs
- crates/tc2/src/toma/mod.rs
- crates/tc2/tests/toma.rs

## Commits a revisar (git log develop..HEAD)

````
784e772 chore(TASK-151): autorrevision rust-wasm-reviewer
83866f4 chore(TASK-151): resultado y autorrevision
e8fe8b7 fix(TASK-151): 4D-01 sin el envoltorio git::es_id
15db12c fix(TASK-151): 4D-03 AnotacionConDueno lee el numero de hito
5511e4b fix(TASK-151): 4D-02 una sola decision del arreglo de formato-1
da70dd9 fix(TASK-151): 4D-01 una sola regla de ID de tarea
05a864f chore(TASK-151): tarea en curso
````

## Diff de tu dominio (20 fichero(s) de 20; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/alta.rs b/crates/tc2/src/alta.rs
index 1aa2c96..a098083 100644
--- a/crates/tc2/src/alta.rs
+++ b/crates/tc2/src/alta.rs
@@ -533,11 +533,6 @@ pub struct Parecida {
     pub parecido: Parecido,
 }
 
-/// `TASK-<cifras>/tarea.md`.
-fn es_tarea_md(ruta: &str) -> bool {
-    numero(ruta).is_some() && ruta.split_once('/').is_some_and(|(_, r)| r == "tarea.md")
-}
-
 /// Todos los `tarea.md` del estado, de los dos formatos, en orden de ruta y
 /// leidos en un solo proceso (F2-4b) con [`crate::estado::tareas`]: los
 /// mismos sirven para las parecidas ([`de_formato2`]) y para el historico de
@@ -552,7 +547,7 @@ pub(crate) fn leidas(estado: &dyn Estado, rutas: &[String]) -> Result<Vec<Leida>
 pub(crate) fn de_formato2(leidas: &[Leida]) -> Vec<Tarea> {
     leidas
         .iter()
-        .filter(|(r, _)| es_tarea_md(r))
+        .filter(|(r, _)| numero(r).is_some())
         .filter_map(|(_, d)| match d {
             Ok(Documento::Formato2(t, _)) => Some(t.clone()),
             _ => None,
@@ -628,20 +623,13 @@ pub fn formato_id(n: u32) -> String {
     format!("{PREFIJO}{n:03}")
 }
 
-/// El numero de la carpeta de tarea del primer componente de `ruta`. El
-/// prefijo se compara sin mayusculas, como compara las rutas la transaccion:
-/// una `task-013/` puesta a mano tambien ocupa el 13.
+/// El numero de la carpeta de tarea ([`crate::tarea::id_de_carpeta`]) del
+/// primer componente de `ruta`: una `task-013/` puesta a mano tambien ocupa
+/// el 13. Las carpetas con sufijo de troceo no dan numero (su parte con
+/// letra no se lee como cifras): no cuentan para el siguiente ID.
 fn numero(ruta: &str) -> Option<u32> {
-    let primero = ruta.split('/').next()?;
-    let prefijo = primero.get(..PREFIJO.len())?;
-    if !prefijo.eq_ignore_ascii_case(PREFIJO) {
-        return None;
-    }
-    let cifras = primero.get(PREFIJO.len()..)?;
-    if cifras.is_empty() || !cifras.bytes().all(|b| b.is_ascii_digit()) {
-        return None;
-    }
-    cifras.parse().ok()
+    let id = crate::tarea::id_de_carpeta(ruta.split('/').next()?)?;
+    id.get(PREFIJO.len()..)?.parse().ok()
 }
 
 /// Siguiente ID: el maximo de las carpetas `TASK-<cifras>` y de los IDs con
@@ -1033,15 +1021,6 @@ mod tests {
                 "warning: there are already open tasks with the same or a similar title: TASK-009 \"Exprotar informes\" (similarity 0.86)"
             )
         );
-        assert!(es_tarea_md("TASK-007/tarea.md") && es_tarea_md("task-7/tarea.md"));
-        for r in [
-            "TASK-007/plan.md",
-            "TASK-007/x/tarea.md",
-            "notas/tarea.md",
-            "TASK-x/tarea.md",
-        ] {
-            assert!(!es_tarea_md(r), "{r}");
-        }
     }
 
     /// `ABIERTOS` es `tarea::ESTADOS` menos los dos de cierre: si el modelo
diff --git a/crates/tc2/src/ciclo/mod.rs b/crates/tc2/src/ciclo/mod.rs
index 1559b38..4290b4a 100644
--- a/crates/tc2/src/ciclo/mod.rs
+++ b/crates/tc2/src/ciclo/mod.rs
@@ -40,7 +40,7 @@ pub(crate) mod prueba;
 use std::path::Path;
 
 use crate::contrato::{Informe, Resultado};
-use crate::estado::{self, Operacion, como_orden, con_dueno};
+use crate::estado::{self, Operacion, como_orden, con_arreglo, con_dueno};
 use crate::git::{self, Git};
 use crate::i18n::catalogo::ciclo as txt;
 use crate::i18n::{Mensaje, Texto};
@@ -76,7 +76,7 @@ pub fn orden_descartar(args: &[String], e: &Entorno<'_>) -> Informe {
     let u = |motivo: &str| uso(DESCARTAR, motivo, &txt::USO_DESCARTAR);
     match args {
         [] => u("sin-id"),
-        [id, ..] if !git::es_id(id) => u("id-invalido"),
+        [id, ..] if !crate::tarea::id_valido(id) => u("id-invalido"),
         [_] => u("sin-motivo"),
         [id, m] if motivo_valido(m) => descartar_en(e, id, m),
         [_, _] => uso(
@@ -96,7 +96,7 @@ pub fn orden_pausa(args: &[String], reanudar: bool, e: &Entorno<'_>) -> Informe
         (PAUSA, &txt::USO_PAUSA)
     };
     match args {
-        [id] if git::es_id(id) => pausa_en(e, id, reanudar),
+        [id] if crate::tarea::id_valido(id) => pausa_en(e, id, reanudar),
         [_] => uso(nombre, "id-invalido", m),
         [] => uso(nombre, "sin-id", m),
         _ => uso(nombre, "argumentos-de-mas", m),
@@ -107,7 +107,7 @@ pub fn orden_pausa(args: &[String], reanudar: bool, e: &Entorno<'_>) -> Informe
 pub fn orden_liberar(args: &[String], e: &Entorno<'_>) -> Informe {
     let u = |motivo: &str| uso(LIBERAR, motivo, &txt::USO_LIBERAR);
     match args {
-        [id] if git::es_id(id) => dejar_en(e, id, None),
+        [id] if crate::tarea::id_valido(id) => dejar_en(e, id, None),
         [_] => u("id-invalido"),
         [] => u("sin-id"),
         _ => u("argumentos-de-mas"),
@@ -120,7 +120,7 @@ pub fn orden_reasignar(args: &[String], e: &Entorno<'_>) -> Informe {
     let u = |motivo: &str| uso(REASIGNAR, motivo, &txt::USO_REASIGNAR);
     match args {
         [] => u("sin-id"),
-        [id, ..] if !git::es_id(id) => u("id-invalido"),
+        [id, ..] if !crate::tarea::id_valido(id) => u("id-invalido"),
         [_] => u("sin-login"),
         [id, login] => dejar_en(e, id, Some(login)),
         _ => u("argumentos-de-mas"),
@@ -294,8 +294,7 @@ fn con_rechazo(mut i: Informe, d: &Dejar) -> Informe {
             }
             i = i.con("umbral", d.umbral().to_string());
         }
-        Some("formato-1") => i = i.con("arreglo", "tc2 actualizar"),
-        _ => {}
+        _ => i = con_arreglo(i),
     }
     if matches!(i.valor("motivo"), Some("activa" | "requiere-persona"))
         && let Some(l) = d.dueno()
@@ -601,4 +600,16 @@ formato: 9
         );
         Ok(())
     }
+
+    /// TASK-151 (4D-02): el rechazo `formato-1` de `liberar` lleva el
+    /// arreglo comun ([`con_arreglo`]).
+    #[test]
+    fn liberar_una_tarea_de_la_016_dice_el_arreglo() {
+        let op = Liberar::nueva("TASK-001", &persona(1001, "ana"), 0, None, 3);
+        let r = Informe::nuevo(LIBERAR, Resultado::Rechazada).con("motivo", "formato-1");
+        assert_eq!(
+            con_rechazo(r, op.dejar()).linea(),
+            "liberar rechazada motivo=formato-1 arreglo=tc2%20actualizar"
+        );
+    }
 }
diff --git a/crates/tc2/src/estado/dueno.rs b/crates/tc2/src/estado/dueno.rs
index d2d0320..529a815 100644
--- a/crates/tc2/src/estado/dueno.rs
+++ b/crates/tc2/src/estado/dueno.rs
@@ -44,7 +44,8 @@ pub fn tarea_propia(
 pub struct AnotacionConDueno<'a> {
     /// Nombre de la operacion (`start`, `review`, `descartar`...).
     pub orden: &'a str,
-    /// La tarea (en `approve-hito`, el numero del hito).
+    /// La tarea (en `approve-hito`, el numero del hito; [`Self::leer`] lo
+    /// lee igual).
     pub id: &'a str,
     /// Quien la lanza.
     pub asignado: Asignado,
@@ -69,15 +70,22 @@ impl<'a> AnotacionConDueno<'a> {
         s
     }
 
-    /// La anotacion de `a`, si tiene la forma: un ID de tarea, una cuenta
-    /// numerica y un login que valen ([`Asignado::persona`]). `None` si no.
+    /// La anotacion de `a`, si tiene la forma: un ID de tarea (en
+    /// `approve-hito`, el numero del hito tal como lo escribe
+    /// [`crate::plan::AprobarHito`]), una cuenta numerica y un login que
+    /// valen ([`Asignado::persona`]). `None` si no.
     pub fn leer(a: &'a str) -> Option<Self> {
         let mut partes = a.splitn(5, '|');
         let orden = partes.next()?;
         let id = partes.next()?;
         let cuenta: u64 = partes.next()?.parse().ok()?;
         let asignado = Asignado::persona(cuenta, partes.next()?)?;
-        crate::git::es_id(id).then_some(Self {
+        let id_vale = if orden == crate::plan::aprobar::NOMBRE_HITO {
+            id.parse::<u32>().is_ok_and(|n| n.to_string() == id)
+        } else {
+            crate::tarea::id_valido(id)
+        };
+        id_vale.then_some(Self {
             orden,
             id,
             asignado,
@@ -87,18 +95,27 @@ impl<'a> AnotacionConDueno<'a> {
 }
 
 /// Un rechazo con lo que sabe la operacion (A8-09): el login de quien lleva
-/// la tarea (`asignado=`) o el arreglo de una tarea de la 0.16. Cualquier
-/// otro resultado queda como esta.
+/// la tarea (`asignado=`) o el arreglo de una tarea de la 0.16
+/// ([`con_arreglo`]). Cualquier otro resultado queda como esta.
 pub fn con_dueno(mut i: Informe, dueno: Option<String>) -> Informe {
     if i.resultado != Resultado::Rechazada {
         return i;
     }
-    match (i.valor("motivo"), dueno) {
-        (Some("de-otra-persona"), Some(l)) => i = i.con("asignado", l),
-        (Some("formato-1"), _) => i = i.con("arreglo", "tc2 actualizar"),
-        _ => {}
+    if let (Some("de-otra-persona"), Some(l)) = (i.valor("motivo"), dueno) {
+        i = i.con("asignado", l);
+    }
+    con_arreglo(i)
+}
+
+/// Un rechazo `motivo=formato-1` (una tarea de la 0.16) con su arreglo,
+/// `arreglo=tc2 actualizar`. Se decide solo aqui para todas las ordenes;
+/// cualquier otro informe queda como esta.
+pub fn con_arreglo(i: Informe) -> Informe {
+    if i.resultado == Resultado::Rechazada && i.valor("motivo") == Some("formato-1") {
+        i.con("arreglo", "tc2 actualizar")
+    } else {
+        i
     }
-    i
 }
 
 #[cfg(test)]
@@ -217,4 +234,46 @@ mod tests {
             "plan error motivo=de-otra-persona"
         );
     }
+
+    /// TASK-151 (4D-03): en `approve-hito` el id es el numero del hito y se
+    /// lee; en las demas ordenes un numero no es un ID de tarea.
+    #[test]
+    fn anotacion_de_approve_hito_ida_y_vuelta() {
+        let ana = Asignado::persona(7, "ana").unwrap_or_else(|| unreachable!());
+        let a = AnotacionConDueno {
+            orden: "approve-hito",
+            id: "4",
+            asignado: ana,
+            resto: None,
+        };
+        assert_eq!(a.escribir(), "approve-hito|4|7|ana");
+        assert_eq!(AnotacionConDueno::leer("approve-hito|4|7|ana"), Some(a));
+        for mala in [
+            "start|4|7|ana",
+            "approve|4|7|ana",
+            "approve-hito|TASK-004|7|ana",
+            "approve-hito|04|7|ana",
+            "approve-hito|+4|7|ana",
+            "approve-hito||7|ana",
+        ] {
+            assert_eq!(AnotacionConDueno::leer(mala), None, "{mala}");
+        }
+    }
+
+    /// TASK-151 (4D-02): el arreglo de `formato-1` se decide en un solo
+    /// sitio para todas las ordenes, y solo en un rechazo con ese motivo.
+    #[test]
+    fn el_arreglo_de_formato_1_es_el_mismo_en_todas_las_ordenes() {
+        for orden in ["start", "liberar", "plan"] {
+            let r = Informe::nuevo(orden, Resultado::Rechazada).con("motivo", "formato-1");
+            assert_eq!(
+                con_arreglo(r).linea(),
+                format!("{orden} rechazada motivo=formato-1 arreglo=tc2%20actualizar")
+            );
+        }
+        let otro = Informe::nuevo("start", Resultado::Rechazada).con("motivo", "tomada");
+        assert_eq!(con_arreglo(otro).linea(), "start rechazada motivo=tomada");
+        let error = Informe::nuevo("start", Resultado::Error).con("motivo", "formato-1");
+        assert_eq!(con_arreglo(error).linea(), "start error motivo=formato-1");
+    }
 }
diff --git a/crates/tc2/src/estado/mod.rs b/crates/tc2/src/estado/mod.rs
index 31f7255..be82a4f 100644
--- a/crates/tc2/src/estado/mod.rs
+++ b/crates/tc2/src/estado/mod.rs
@@ -37,7 +37,7 @@ mod transaccion;
 
 pub use crate::git::{Cambio, Sello};
 pub use cerrojo::Cerrojo;
-pub use dueno::{AnotacionConDueno, con_dueno, tarea_propia};
+pub use dueno::{AnotacionConDueno, con_arreglo, con_dueno, tarea_propia};
 pub use frescura::{Frescura, Marca, Remoto, hace, sincronizado_texto};
 pub(crate) use lectura::referencia_de_lectura;
 pub use lectura::{Estado, Local, Vista, leer, leer_fresco, local_de, sincronizado_en};
diff --git a/crates/tc2/src/estado/tareas.rs b/crates/tc2/src/estado/tareas.rs
index 942390e..1e71911 100644
--- a/crates/tc2/src/estado/tareas.rs
+++ b/crates/tc2/src/estado/tareas.rs
@@ -9,25 +9,11 @@ use crate::i18n::catalogo::comun as txt;
 use crate::i18n::{Mensaje, Texto};
 use crate::tarea::{Asignado, Cuerpo, Documento, ErrorTarea, Tarea};
 
-/// Prefijo de las carpetas de tarea.
-const PREFIJO: &str = "TASK-";
-
-/// `TASK-<cifras>[a-z]/tarea.md` en la raiz (la rama de estado es plana,
-/// ADR F1-1). El prefijo se compara sin mayusculas, como el alta.
+/// `<carpeta de tarea>/tarea.md` en la raiz (la rama de estado es plana,
+/// ADR F1-1), con la carpeta segun [`crate::tarea::id_de_carpeta`].
 pub fn es_tarea_md(ruta: &str) -> bool {
-    let Some((carpeta, "tarea.md")) = ruta.split_once('/') else {
-        return false;
-    };
-    let (Some(prefijo), Some(resto)) = (carpeta.get(..PREFIJO.len()), carpeta.get(PREFIJO.len()..))
-    else {
-        return false;
-    };
-    let cifras = resto
-        .strip_suffix(|c: char| c.is_ascii_lowercase())
-        .unwrap_or(resto);
-    prefijo.eq_ignore_ascii_case(PREFIJO)
-        && !cifras.is_empty()
-        && cifras.bytes().all(|b| b.is_ascii_digit())
+    ruta.split_once('/')
+        .is_some_and(|(c, r)| r == "tarea.md" && crate::tarea::id_de_carpeta(c).is_some())
 }
 
 /// Un `tarea.md` con su ruta y su lectura.
@@ -198,6 +184,9 @@ mod tests {
         for r in [
             "ROADMAP.md",
             "TASK-/tarea.md",
+            // TASK-151 (4D-01): menos de tres cifras ya no es una tarea.
+            "TASK-1/tarea.md",
+            "TASK-01/tarea.md",
             "TASK-01ab/tarea.md",
             "TASK-001/plan.md",
             "TASK-001/x/tarea.md",
diff --git a/crates/tc2/src/estimacion/mod.rs b/crates/tc2/src/estimacion/mod.rs
index 89b66eb..5fc4d93 100644
--- a/crates/tc2/src/estimacion/mod.rs
+++ b/crates/tc2/src/estimacion/mod.rs
@@ -193,7 +193,7 @@ pub fn orden(args: &[String], e: &Entorno<'_>) -> (Informe, Option<String>) {
         )
     };
     let con_id = |id: &str, f: &dyn Fn(&str) -> (Informe, Option<String>)| {
-        if git::es_id(id) {
+        if crate::tarea::id_valido(id) {
             f(id)
         } else {
             uso("id-invalido")
diff --git a/crates/tc2/src/git/mod.rs b/crates/tc2/src/git/mod.rs
index 6545076..187523c 100644
--- a/crates/tc2/src/git/mod.rs
+++ b/crates/tc2/src/git/mod.rs
@@ -254,12 +254,6 @@ pub(crate) fn entradas_status(salida: &str) -> Vec<(String, String)> {
         .collect()
 }
 
-/// `TASK-NNN` con al menos tres cifras.
-pub(crate) fn es_id(id: &str) -> bool {
-    id.strip_prefix("TASK-")
-        .is_some_and(|n| n.len() >= 3 && n.bytes().all(|b| b.is_ascii_digit()))
-}
-
 /// Nombre de la rama de una tarea (ADR F1-3): `<tipo>/<task-nnn>-<slug>`.
 pub fn nombre_de_rama(id: &str, tipo: &str, slug: &str) -> String {
     format!("{tipo}/{}-{slug}", id.to_lowercase())
@@ -273,6 +267,7 @@ pub fn worktree_relativo(id: &str) -> String {
 #[cfg(test)]
 mod tests {
     use super::*;
+    use crate::tarea::id_valido;
 
     #[test]
     fn status_z_con_renombrado_y_espacios() {
@@ -301,8 +296,10 @@ mod tests {
 
     #[test]
     fn ids_ramas_y_bases() {
-        assert!(es_id("TASK-007") && es_id("TASK-1234"));
-        assert!(!es_id("TASK-7") && !es_id("task-007") && !es_id("TASK-00a"));
+        assert!(id_valido("TASK-007") && id_valido("TASK-1234"));
+        assert!(!id_valido("TASK-7") && !id_valido("task-007") && !id_valido("TASK-00a"));
+        // TASK-151 (4D-01): la misma regla que el `id:` de la tarea.
+        assert!(id_valido("TASK-012a") && !id_valido("TASK-01ab") && !id_valido("TASK-012A"));
         assert_eq!(
             nombre_de_rama("TASK-007", "feature", "login"),
             "feature/task-007-login"
diff --git a/crates/tc2/src/git/rama.rs b/crates/tc2/src/git/rama.rs
index 6b63ee6..a706b01 100644
--- a/crates/tc2/src/git/rama.rs
+++ b/crates/tc2/src/git/rama.rs
@@ -7,7 +7,7 @@ use std::path::{Path, PathBuf};
 use super::estado::hay_remoto;
 use super::remoto::consultar_remoto;
 use super::{
-    CARPETA_WORKTREES, Git, Paso, REMOTO, Subcomando, commit_de, correr, es_id, exigir, misma_ruta,
+    CARPETA_WORKTREES, Git, Paso, REMOTO, Subcomando, commit_de, correr, exigir, misma_ruta,
     nombre_de_rama, worktree_relativo, worktrees,
 };
 use crate::contrato::{Informe, Resultado, corto};
@@ -63,7 +63,7 @@ pub fn comprobar_id(git: &Git, dir: &Path, id: &str) -> Informe {
 /// `*/task-nnn-*` sigue siendo `ocupada`.
 pub fn comprobar_id_salvo(git: &Git, dir: &Path, id: &str, propia: Option<&str>) -> Informe {
     const OP: &str = "comprobar-id";
-    if !es_id(id) {
+    if !crate::tarea::id_valido(id) {
         return Informe::nuevo(OP, Resultado::Uso).con("motivo", "id-invalido");
     }
     match ramas_del_id(git, dir, OP, id).map(|r| ramas_ajenas(r, propia)) {
@@ -201,7 +201,7 @@ pub(crate) fn rama_valida(op: &str, id: &str, tipo: &str, slug: &str) -> Paso<St
         && slug
             .bytes()
             .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
-    if !es_id(id) {
+    if !crate::tarea::id_valido(id) {
         Err(Informe::nuevo(op, Resultado::Uso).con("motivo", "id-invalido"))
     } else if !tipo_ok {
         Err(Informe::nuevo(op, Resultado::Uso).con("motivo", "tipo-invalido"))
@@ -553,6 +553,10 @@ mod tests {
             ("a/b/task-1-x", Some(1)),
             ("feature/task-10", Some(10)),
             ("feature/task-12-s/sub", Some(12)),
+            // TASK-151 (4D-01): la rama de una parte de un troceo no ocupa
+            // el numero ni tapa un componente valido.
+            ("feature/task-012a-x", None),
+            ("a/task-012a/task-7-x", Some(7)),
             ("fix/task-0042-x", Some(42)),
             ("task-7-raiz", None),
             ("feature/xtask-9-z", None),
diff --git a/crates/tc2/src/git/worktree.rs b/crates/tc2/src/git/worktree.rs
index 375da0c..d8ee3c8 100644
--- a/crates/tc2/src/git/worktree.rs
+++ b/crates/tc2/src/git/worktree.rs
@@ -5,7 +5,7 @@ use std::path::Path;
 
 use super::rama::renombrar;
 use super::{
-    CARPETA_WORKTREES, Git, Paso, REMOTO, Subcomando, commit_de, es_ancestro, es_id, exigir,
+    CARPETA_WORKTREES, Git, Paso, REMOTO, Subcomando, commit_de, es_ancestro, exigir,
     localizar_principal, misma_ruta, worktree_relativo, worktrees,
 };
 use crate::contrato::{Informe, Resultado};
@@ -82,7 +82,7 @@ pub fn quitar_worktree(git: &Git, dir: &Path, id: &str) -> Informe {
 
 fn quitar(git: &Git, dir: &Path, id: &str) -> Paso<Informe> {
     const OP: &str = "quitar-worktree";
-    if !es_id(id) {
+    if !crate::tarea::id_valido(id) {
         return Err(Informe::nuevo(OP, Resultado::Uso).con("motivo", "id-invalido"));
     }
     let principal = localizar_principal(git, dir).map_err(|i| renombrar(i, OP))?;
diff --git a/crates/tc2/src/hallazgos/orden.rs b/crates/tc2/src/hallazgos/orden.rs
index 5a22b3f..7c114eb 100644
--- a/crates/tc2/src/hallazgos/orden.rs
+++ b/crates/tc2/src/hallazgos/orden.rs
@@ -527,7 +527,7 @@ fn ronda(a: &[String]) -> Result<Informe, Informe> {
         &["--rutas", "--tarea", "--origen", "--salida"],
         &["--check-runs", "--anotaciones"],
     )?;
-    comprobar(&o, "--tarea", crate::git::es_id, "id-invalido")?;
+    comprobar(&o, "--tarea", crate::tarea::id_valido, "id-invalido")?;
     let origen = o.una("--origen").as_deref().map(id_de_app).transpose()?;
     let (checks, anotaciones, tarea) = (
         o.rutas("--check-runs"),
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index 9174b18..b7aee49 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -901,7 +901,6 @@ mod tests {
             (vec!["start"], "sin-id"),
             (vec!["start", "TASK-1"], "id-invalido"),
             (vec!["start", "task-001"], "id-invalido"),
-            (vec!["start", "TASK-001a"], "id-invalido"),
             (
                 vec!["start", "--json", "TASK-001", "x"],
                 "argumentos-de-mas",
diff --git a/crates/tc2/src/plan/mod.rs b/crates/tc2/src/plan/mod.rs
index 113ef7c..98304b1 100644
--- a/crates/tc2/src/plan/mod.rs
+++ b/crates/tc2/src/plan/mod.rs
@@ -91,7 +91,7 @@ fn orden_plan(args: &[String], e: &Entorno<'_>) -> Informe {
     let Some((id, resto)) = args.split_first() else {
         return uso("sin-id");
     };
-    if !git::es_id(id) {
+    if !crate::tarea::id_valido(id) {
         return uso("id-invalido");
     }
     let mut carril = None;
@@ -111,7 +111,7 @@ fn orden_plan(args: &[String], e: &Entorno<'_>) -> Informe {
 fn orden_guardar(args: &[String], e: &Entorno<'_>) -> Informe {
     let (id, destino, fichero) = match args {
         [] => return uso("sin-id"),
-        [id, ..] if !git::es_id(id) => return uso("id-invalido"),
+        [id, ..] if !crate::tarea::id_valido(id) => return uso("id-invalido"),
         [_] => return uso("sin-destino"),
         [_, _] => return uso("sin-fichero"),
         [id, d, f] => (id, d, f),
@@ -181,7 +181,7 @@ pub fn orden_approve(args: &[String], e: &Entorno<'_>) -> Informe {
     if id == HITO {
         return orden_approve_hito(resto, e);
     }
-    if !git::es_id(id) {
+    if !crate::tarea::id_valido(id) {
         return uso_approve("id-invalido");
     }
     let mut fichero = None;
@@ -245,7 +245,7 @@ fn orden_approve_hito(args: &[String], e: &Entorno<'_>) -> Informe {
     match resto.first().map(String::as_str) {
         None => aprobar_hito_en(e, hito),
         Some(x) if es_decidido_por(x) => decidido_por(),
-        Some(x) if git::es_id(x) => uso_approve("hito-con-id"),
+        Some(x) if crate::tarea::id_valido(x) => uso_approve("hito-con-id"),
         Some("--pedir-cambios") => uso_approve("hito-con-pedir-cambios"),
         Some(_) => uso_approve("argumentos-de-mas"),
     }
diff --git a/crates/tc2/src/progreso/fichero.rs b/crates/tc2/src/progreso/fichero.rs
index 2713e83..e528c18 100644
--- a/crates/tc2/src/progreso/fichero.rs
+++ b/crates/tc2/src/progreso/fichero.rs
@@ -81,7 +81,7 @@ impl Progreso {
     /// Si lo leido tiene la forma que escribe este `tc2`.
     pub fn valido(&self) -> bool {
         self.version == VERSION
-            && crate::git::es_id(&self.id)
+            && crate::tarea::id_valido(&self.id)
             && matches!(self.fase.as_str(), "implementacion" | "rondas")
             && self
                 .faltan
@@ -229,7 +229,7 @@ pub fn ids(carpeta: &Path) -> Vec<String> {
         .filter_map(|e| {
             let n = e.file_name().into_string().ok()?;
             let id = n.strip_suffix(".json")?;
-            crate::git::es_id(id).then(|| id.to_owned())
+            crate::tarea::id_valido(id).then(|| id.to_owned())
         })
         .collect();
     v.sort();
diff --git a/crates/tc2/src/progreso/mod.rs b/crates/tc2/src/progreso/mod.rs
index c410496..dd8a879 100644
--- a/crates/tc2/src/progreso/mod.rs
+++ b/crates/tc2/src/progreso/mod.rs
@@ -73,7 +73,8 @@ fn id_de_worktree(raiz: &Path) -> Option<String> {
         abuelo.file_name()?.to_str()?,
         padre.file_name()?.to_str()?
     );
-    (carpeta == crate::huella::CARPETA_WORKTREES && crate::git::es_id(id)).then(|| id.to_owned())
+    (carpeta == crate::huella::CARPETA_WORKTREES && crate::tarea::id_valido(id))
+        .then(|| id.to_owned())
 }
 
 /// Busca el repo de `desde` subiendo por sus carpetas, sin lanzar git.
diff --git a/crates/tc2/src/revision/mod.rs b/crates/tc2/src/revision/mod.rs
index d6650f5..4893480 100644
--- a/crates/tc2/src/revision/mod.rs
+++ b/crates/tc2/src/revision/mod.rs
@@ -94,7 +94,7 @@ pub fn orden(args: &[String], e: &Entorno<'_>) -> Informe {
             .diagnostico(&txt::USO_REVIEW)
     };
     match args {
-        [id] if git::es_id(id) => review_en(e, id),
+        [id] if crate::tarea::id_valido(id) => review_en(e, id),
         [_] => uso("id-invalido"),
         [] => uso("sin-id"),
         _ => uso("argumentos-de-mas"),
diff --git a/crates/tc2/src/seleccion/orden.rs b/crates/tc2/src/seleccion/orden.rs
index 56841be..9d1163d 100644
--- a/crates/tc2/src/seleccion/orden.rs
+++ b/crates/tc2/src/seleccion/orden.rs
@@ -348,7 +348,7 @@ fn args(a: &[String]) -> Result<Args, Informe> {
             "--nul" if !r.nul => r.nul = true,
             "--tarea" if r.tarea.is_none() => {
                 let v = valor()?;
-                if !crate::git::es_id(&v) {
+                if !crate::tarea::id_valido(&v) {
                     return Err(uso("id-invalido"));
                 }
                 r.tarea = Some(v);
@@ -556,7 +556,7 @@ fn paso_seleccion(a: &[String], e: &Entorno<'_>) -> Result<Informe, Informe> {
         match x.as_str() {
             "--tarea-fichero" if fichero.is_none() => fichero = Some(valor()?),
             "--rutas" if rutas_f.is_none() => rutas_f = Some(valor()?),
-            v if id.is_none() && crate::git::es_id(v) => id = Some(v.to_owned()),
+            v if id.is_none() && crate::tarea::id_valido(v) => id = Some(v.to_owned()),
             _ => return Err(uso_seleccion("argumento-desconocido")),
         }
     }
diff --git a/crates/tc2/src/tarea/mod.rs b/crates/tc2/src/tarea/mod.rs
index 1f18919..ce6427b 100644
--- a/crates/tc2/src/tarea/mod.rs
+++ b/crates/tc2/src/tarea/mod.rs
@@ -20,7 +20,7 @@ use std::fmt;
 pub use cuerpo::{Cuerpo, PAUSA, REANUDAR, Seccion, Transicion};
 pub use modelo::{
     Asignado, COMPLEJIDADES, ESTADOS, Heredado, LOGIN_MAX, REGLAS, Rol, Roles, TIPOS, Tarea,
-    TareaV1, id_valido, login_valido, titulo_valido,
+    TareaV1, id_de_carpeta, id_valido, login_valido, titulo_valido,
 };
 
 /// Un `tarea.md` leido.
diff --git a/crates/tc2/src/tarea/modelo.rs b/crates/tc2/src/tarea/modelo.rs
index 576e978..ad6b377 100644
--- a/crates/tc2/src/tarea/modelo.rs
+++ b/crates/tc2/src/tarea/modelo.rs
@@ -116,6 +116,16 @@ pub fn id_valido(id: &str) -> bool {
     resto.len() >= 3 && resto.bytes().all(|b| b.is_ascii_digit())
 }
 
+/// El ID de la carpeta de tarea `carpeta`, con el prefijo `TASK-` comparado
+/// sin mayusculas (una `task-013/` puesta a mano es la `TASK-013`) y el resto
+/// segun [`id_valido`]. `None` si no es una carpeta de tarea.
+pub fn id_de_carpeta(carpeta: &str) -> Option<String> {
+    const PREFIJO: &str = "TASK-";
+    let prefijo = carpeta.get(..PREFIJO.len())?;
+    let id = format!("{PREFIJO}{}", carpeta.get(PREFIJO.len()..)?);
+    (prefijo.eq_ignore_ascii_case(PREFIJO) && id_valido(&id)).then_some(id)
+}
+
 /// `AAAA-MM-DD` con cifras.
 fn fecha_valida(f: &str) -> bool {
     let b = f.as_bytes();
@@ -941,3 +951,38 @@ impl TareaV1 {
         })
     }
 }
+
+#[cfg(test)]
+mod tests {
+    use super::id_de_carpeta;
+
+    /// TASK-151 (4D-01): la carpeta de una tarea sigue la regla del `id:`,
+    /// con el prefijo sin mayusculas. Las de menos de tres cifras (`TASK-1`,
+    /// `TASK-01`) ya no son tareas: su `id:` tampoco se leia.
+    #[test]
+    fn id_de_carpeta_con_la_regla_del_id() {
+        for (carpeta, id) in [
+            ("TASK-001", "TASK-001"),
+            ("TASK-1000", "TASK-1000"),
+            ("TASK-012a", "TASK-012a"),
+            ("task-013", "TASK-013"),
+            ("Task-014b", "TASK-014b"),
+        ] {
+            assert_eq!(id_de_carpeta(carpeta).as_deref(), Some(id), "{carpeta}");
+        }
+        for carpeta in [
+            "TASK-",
+            "TASK-1",
+            "TASK-01",
+            "TASK-1a",
+            "TASK-01ab",
+            "TASK-00A",
+            "TASK-+001",
+            "TÁSK-001",
+            "ñ",
+            "ROADMAP.md",
+        ] {
+            assert_eq!(id_de_carpeta(carpeta), None, "{carpeta}");
+        }
+    }
+}
diff --git a/crates/tc2/src/toma/mod.rs b/crates/tc2/src/toma/mod.rs
index aa22f09..1d7d701 100644
--- a/crates/tc2/src/toma/mod.rs
+++ b/crates/tc2/src/toma/mod.rs
@@ -34,7 +34,7 @@ pub mod operacion;
 use std::path::Path;
 
 use crate::contrato::{Informe, Resultado};
-use crate::estado::{self, Catalogo, Estado, Fallo, Operacion, como_orden};
+use crate::estado::{self, Catalogo, Estado, Fallo, Operacion, como_orden, con_arreglo};
 use crate::git::{self, Git, Subcomando};
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::toma as txt;
@@ -90,7 +90,7 @@ pub fn orden_con_solape(args: &[String], e: &Entorno<'_>) -> (Informe, Option<So
             .diagnostico(&txt::USO_START)
     };
     match args {
-        [id] if git::es_id(id) => start_con_solape(e, id),
+        [id] if crate::tarea::id_valido(id) => start_con_solape(e, id),
         [_] => (uso("id-invalido"), None),
         [] => (uso("sin-id"), None),
         _ => (uso("argumentos-de-mas"), None),
@@ -121,9 +121,8 @@ fn rechazo_de_toma(mut i: Informe, op: &Tomar) -> Informe {
             }
         }
         Some("dependencias-pendientes") => i = i.con_lista("dependencias", op.pendientes()),
-        Some("formato-1") => i = i.con("arreglo", "tc2 actualizar"),
         Some("pausada") => i = i.con("arreglo", "tc2 reanudar"),
-        _ => {}
+        _ => i = con_arreglo(i),
     }
     i
 }
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-151/tarea.md                                                           | 39 ---------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-151/planificacion/brainstorm/peticion-unificador-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-151/planificacion/plan-final.md                       |  0
 tareas/02-en-curso/TASK-151/tarea.md                                                            | 73 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 73 insertions(+), 39 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/toma.rs"
````

````
crates/tc2/tests/toma.rs | 33 +++++++++++++++++++++++++++++++++
 1 file changed, 33 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

