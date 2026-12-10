# Peticion de revision — TASK-181 (ronda 1)

- Tarea: TASK-181 — helper comun del parseo del id de tarea en las ordenes
- Rama revisada: fix/task-181-helper-comun-del-parseo-del-id-de-tarea
- Rama base: develop
- Commit revisado (HEAD): 07c440cea1036403107720d64f5d35b4f756277c
- Fecha: 2026-12-10
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-181 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-181/tarea.md
- tareas/03-en-revision/TASK-181/planificacion/
- crates/tc2/src/auto/mod.rs
- crates/tc2/src/ciclo/mod.rs
- crates/tc2/src/plan/mod.rs
- crates/tc2/src/revision/mod.rs
- crates/tc2/src/tarea/mod.rs
- crates/tc2/src/tarea/modelo.rs
- crates/tc2/src/terminar/mod.rs
- crates/tc2/src/toma/mod.rs

## Commits a revisar (git log develop..HEAD)

````
07c440ce chore(TASK-181): autorrevision
d88216ca fix(TASK-181): id_primero e id_unico para el [id] de las ordenes
78ff56a1 chore(TASK-181): tarea en curso
````

## Diff de tu dominio (8 fichero(s) de 8; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/auto/mod.rs b/crates/tc2/src/auto/mod.rs
index 185d19ee..0489af0c 100644
--- a/crates/tc2/src/auto/mod.rs
+++ b/crates/tc2/src/auto/mod.rs
@@ -76,11 +76,9 @@ pub fn orden(args: &[String], e: &revision::Entorno<'_>) -> Informe {
             .con("motivo", motivo)
             .diagnostico(&txt::USO_AUTO)
     };
-    match args {
-        [id] if crate::tarea::id_valido(id) => auto_en(e, id),
-        [_] => uso("id-invalido"),
-        [] => uso("sin-id"),
-        _ => uso("argumentos-de-mas"),
+    match crate::tarea::id_unico(args) {
+        Ok(id) => auto_en(e, id),
+        Err(motivo) => uso(motivo),
     }
 }
 
diff --git a/crates/tc2/src/ciclo/mod.rs b/crates/tc2/src/ciclo/mod.rs
index 1a527564..b5e856eb 100644
--- a/crates/tc2/src/ciclo/mod.rs
+++ b/crates/tc2/src/ciclo/mod.rs
@@ -105,12 +105,11 @@ fn uso(nombre: &str, motivo: &str, m: impl Into<Mensaje>) -> Informe {
 /// `uso motivo=motivo-invalido`. Nada se lee ni se escribe antes.
 pub fn orden_descartar(args: &[String], e: &Entorno<'_>) -> Informe {
     let u = |motivo: &str| uso(DESCARTAR, motivo, &txt::USO_DESCARTAR);
-    match args {
-        [] => u("sin-id"),
-        [id, ..] if !crate::tarea::id_valido(id) => u("id-invalido"),
-        [_] => u("sin-motivo"),
-        [id, m] if motivo_valido(m) => descartar_en(e, id, m),
-        [_, _] => uso(
+    match crate::tarea::id_primero(args) {
+        Err(motivo) => u(motivo),
+        Ok((_, [])) => u("sin-motivo"),
+        Ok((id, [m])) if motivo_valido(m) => descartar_en(e, id, m),
+        Ok((_, [_])) => uso(
             DESCARTAR,
             "motivo-invalido",
             Mensaje::nuevo(&txt::MOTIVO_INVALIDO).con("max", MOTIVO_MAX.to_string()),
@@ -126,12 +125,11 @@ pub fn orden_descartar(args: &[String], e: &Entorno<'_>) -> Informe {
 /// guardar`), como `tc2 guardar`: el repo va antes que las rutas.
 pub fn orden_resultado(args: &[String], e: &Entorno<'_>) -> Informe {
     let u = |motivo: &str| uso(resultado::NOMBRE, motivo, &txt::USO_RESULTADO);
-    let (id, fichero) = match args {
-        [] => return u("sin-id"),
-        [id, ..] if !crate::tarea::id_valido(id) => return u("id-invalido"),
-        [_] => return u("sin-fichero"),
-        [id, f] => (id, f),
-        _ => return u("argumentos-de-mas"),
+    let (id, fichero) = match crate::tarea::id_primero(args) {
+        Err(motivo) => return u(motivo),
+        Ok((_, [])) => return u("sin-fichero"),
+        Ok((id, [f])) => (id, f),
+        Ok(_) => return u("argumentos-de-mas"),
     };
     let i = match paso_resultado(e, id, fichero) {
         Ok(i) | Err(i) => i,
@@ -163,11 +161,10 @@ fn paso_resultado(e: &Entorno<'_>, id: &str, fichero: &str) -> Result<Informe, I
 /// que va igual entrecomillada que suelta.
 pub fn orden_autorrevision(args: &[String], e: &Entorno<'_>) -> Informe {
     let u = |motivo: &str| uso(autorrevision::NOMBRE, motivo, &txt::USO_AUTORREVISION);
-    let (id, linea) = match args {
-        [] => return u("sin-id"),
-        [id, ..] if !crate::tarea::id_valido(id) => return u("id-invalido"),
-        [_] => return u("sin-linea"),
-        [id, resto @ ..] => (id, resto.join(" ")),
+    let (id, linea) = match crate::tarea::id_primero(args) {
+        Err(motivo) => return u(motivo),
+        Ok((_, [])) => return u("sin-linea"),
+        Ok((id, resto)) => (id, resto.join(" ")),
     };
     let i = match paso_autorrevision(e, id, &linea) {
         Ok(i) | Err(i) => i,
@@ -258,11 +255,9 @@ pub fn orden_pausa(
 /// `liberar TASK-NNN` (sin `--json`, que quita `lib.rs`).
 pub fn orden_liberar(args: &[String], e: &Entorno<'_>) -> Informe {
     let u = |motivo: &str| uso(LIBERAR, motivo, &txt::USO_LIBERAR);
-    match args {
-        [id] if crate::tarea::id_valido(id) => dejar_en(e, id, None),
-        [_] => u("id-invalido"),
-        [] => u("sin-id"),
-        _ => u("argumentos-de-mas"),
+    match crate::tarea::id_unico(args) {
+        Ok(id) => dejar_en(e, id, None),
+        Err(motivo) => u(motivo),
     }
 }
 
@@ -270,12 +265,11 @@ pub fn orden_liberar(args: &[String], e: &Entorno<'_>) -> Informe {
 /// login, `uso motivo=sin-login`. Nada se lee ni se escribe antes.
 pub fn orden_reasignar(args: &[String], e: &Entorno<'_>) -> Informe {
     let u = |motivo: &str| uso(REASIGNAR, motivo, &txt::USO_REASIGNAR);
-    match args {
-        [] => u("sin-id"),
-        [id, ..] if !crate::tarea::id_valido(id) => u("id-invalido"),
-        [_] => u("sin-login"),
-        [id, login] => dejar_en(e, id, Some(login)),
-        _ => u("argumentos-de-mas"),
+    match crate::tarea::id_primero(args) {
+        Err(motivo) => u(motivo),
+        Ok((_, [])) => u("sin-login"),
+        Ok((id, [login])) => dejar_en(e, id, Some(login)),
+        Ok(_) => u("argumentos-de-mas"),
     }
 }
 
diff --git a/crates/tc2/src/plan/mod.rs b/crates/tc2/src/plan/mod.rs
index 259c3268..90a19bd4 100644
--- a/crates/tc2/src/plan/mod.rs
+++ b/crates/tc2/src/plan/mod.rs
@@ -110,13 +110,12 @@ fn orden_plan(args: &[String], e: &Entorno<'_>) -> Informe {
 }
 
 fn orden_guardar(args: &[String], e: &Entorno<'_>) -> Informe {
-    let (id, destino, fichero) = match args {
-        [] => return uso("sin-id"),
-        [id, ..] if !crate::tarea::id_valido(id) => return uso("id-invalido"),
-        [_] => return uso("sin-destino"),
-        [_, _] => return uso("sin-fichero"),
-        [id, d, f] => (id, d, f),
-        _ => return uso("argumentos-de-mas"),
+    let (id, destino, fichero) = match crate::tarea::id_primero(args) {
+        Err(motivo) => return uso(motivo),
+        Ok((_, [])) => return uso("sin-destino"),
+        Ok((_, [_])) => return uso("sin-fichero"),
+        Ok((id, [d, f])) => (id, d, f),
+        Ok(_) => return uso("argumentos-de-mas"),
     };
     if destino_valido(destino).is_none() {
         let nombres: Vec<&str> = roles::todos().map(|r| r.id).collect();
diff --git a/crates/tc2/src/revision/mod.rs b/crates/tc2/src/revision/mod.rs
index ac40c541..e1693119 100644
--- a/crates/tc2/src/revision/mod.rs
+++ b/crates/tc2/src/revision/mod.rs
@@ -92,11 +92,9 @@ pub fn orden(args: &[String], e: &Entorno<'_>) -> Informe {
             .con("motivo", motivo)
             .diagnostico(&txt::USO_REVIEW)
     };
-    match args {
-        [id] if crate::tarea::id_valido(id) => review_en(e, id),
-        [_] => uso("id-invalido"),
-        [] => uso("sin-id"),
-        _ => uso("argumentos-de-mas"),
+    match crate::tarea::id_unico(args) {
+        Ok(id) => review_en(e, id),
+        Err(motivo) => uso(motivo),
     }
 }
 
diff --git a/crates/tc2/src/tarea/mod.rs b/crates/tc2/src/tarea/mod.rs
index 171445a9..d249462b 100644
--- a/crates/tc2/src/tarea/mod.rs
+++ b/crates/tc2/src/tarea/mod.rs
@@ -26,8 +26,8 @@ pub use cuerpo::{
 pub use modelo::{
     ABIERTOS, Asignado, CERRADOS, COMPLEJIDADES, DESCARTADA, EN_CURSO, EN_DISENO, EN_REVISION,
     ESTADOS, Heredado, LOGIN_MAX, PLANIFICADA, PREFIJO_HOTFIX, PREFIJO_LOTE, REGLAS, Rol, Roles,
-    TERMINADA, TIPOS, Tarea, TareaV1, base_de, id_de_carpeta, id_valido, login_valido,
-    rama_de_lote_valida, titulo_valido,
+    TERMINADA, TIPOS, Tarea, TareaV1, base_de, id_de_carpeta, id_primero, id_unico, id_valido,
+    login_valido, rama_de_lote_valida, titulo_valido,
 };
 
 /// Un `tarea.md` leido.
diff --git a/crates/tc2/src/tarea/modelo.rs b/crates/tc2/src/tarea/modelo.rs
index 72906efd..d57f75d1 100644
--- a/crates/tc2/src/tarea/modelo.rs
+++ b/crates/tc2/src/tarea/modelo.rs
@@ -168,6 +168,26 @@ pub fn id_valido(id: &str) -> bool {
     resto.len() >= 3 && resto.bytes().all(|b| b.is_ascii_digit())
 }
 
+/// El `[id]` de una orden que empieza por el ID de la tarea y el resto de
+/// sus argumentos; el `Err` es el motivo de uso (`sin-id` o `id-invalido`)
+/// (TASK-181: lo comparten review, auto, start, finish y las de ciclo).
+pub fn id_primero(args: &[String]) -> Result<(&str, &[String]), &'static str> {
+    match args {
+        [] => Err("sin-id"),
+        [id, ..] if !id_valido(id) => Err("id-invalido"),
+        [id, resto @ ..] => Ok((id, resto)),
+    }
+}
+
+/// Como [`id_primero`] para una orden que solo recibe el ID: con mas
+/// argumentos, `argumentos-de-mas`.
+pub fn id_unico(args: &[String]) -> Result<&str, &'static str> {
+    match id_primero(args)? {
+        (id, []) => Ok(id),
+        _ => Err("argumentos-de-mas"),
+    }
+}
+
 /// El ID de la carpeta de tarea `carpeta`, con el prefijo `TASK-` comparado
 /// sin mayusculas (una `task-013/` puesta a mano es la `TASK-013`) y el resto
 /// segun [`id_valido`]. `None` si no es una carpeta de tarea.
@@ -1075,7 +1095,24 @@ impl TareaV1 {
 
 #[cfg(test)]
 mod tests {
-    use super::{ABIERTOS, CERRADOS, ESTADOS, ESTADOS_V1, id_de_carpeta};
+    use super::{ABIERTOS, CERRADOS, ESTADOS, ESTADOS_V1, id_de_carpeta, id_primero, id_unico};
+
+    /// TASK-181: el `[id]` de las ordenes, con sus motivos de uso.
+    #[test]
+    fn id_primero_e_id_unico() {
+        let a = |v: &[&str]| v.iter().map(|x| (*x).to_owned()).collect::<Vec<String>>();
+        assert_eq!(id_primero(&a(&[])), Err("sin-id"));
+        assert_eq!(id_primero(&a(&["TASK-1", "x"])), Err("id-invalido"));
+        let resto = a(&["x"]);
+        assert_eq!(
+            id_primero(&a(&["TASK-001", "x"])),
+            Ok(("TASK-001", resto.as_slice()))
+        );
+        assert_eq!(id_unico(&a(&[])), Err("sin-id"));
+        assert_eq!(id_unico(&a(&["task-001"])), Err("id-invalido"));
+        assert_eq!(id_unico(&a(&["TASK-001a"])), Ok("TASK-001a"));
+        assert_eq!(id_unico(&a(&["TASK-001", "x"])), Err("argumentos-de-mas"));
+    }
 
     /// 4D-62 (venia de `alta`): `ABIERTOS` y `CERRADOS` parten `ESTADOS` en
     /// dos, sin solaparse, y el formato 1 es el 2 sin `descartada`. Si el
diff --git a/crates/tc2/src/terminar/mod.rs b/crates/tc2/src/terminar/mod.rs
index a11aa798..3b2654cc 100644
--- a/crates/tc2/src/terminar/mod.rs
+++ b/crates/tc2/src/terminar/mod.rs
@@ -72,11 +72,9 @@ pub fn orden(args: &[String], e: &revision::Entorno<'_>) -> (Informe, Option<Res
             .con("motivo", motivo)
             .diagnostico(&txt::USO_FINISH)
     };
-    match args {
-        [id] if crate::tarea::id_valido(id) => terminar_en(e, id),
-        [_] => (uso("id-invalido"), None),
-        [] => (uso("sin-id"), None),
-        _ => (uso("argumentos-de-mas"), None),
+    match crate::tarea::id_unico(args) {
+        Ok(id) => terminar_en(e, id),
+        Err(motivo) => (uso(motivo), None),
     }
 }
 
diff --git a/crates/tc2/src/toma/mod.rs b/crates/tc2/src/toma/mod.rs
index 977fed5e..b42a4d40 100644
--- a/crates/tc2/src/toma/mod.rs
+++ b/crates/tc2/src/toma/mod.rs
@@ -78,11 +78,9 @@ pub fn orden_con_solape(args: &[String], e: &Entorno<'_>) -> (Informe, Option<So
             .con("motivo", motivo)
             .diagnostico(&txt::USO_START)
     };
-    match args {
-        [id] if crate::tarea::id_valido(id) => start_con_solape(e, id),
-        [_] => (uso("id-invalido"), None),
-        [] => (uso("sin-id"), None),
-        _ => (uso("argumentos-de-mas"), None),
+    match crate::tarea::id_unico(args) {
+        Ok(id) => start_con_solape(e, id),
+        Err(motivo) => (uso(motivo), None),
     }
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
tareas/{01-en-diseno => 02-en-curso}/TASK-181/planificacion/brainstorm/peticion-unificador-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-181/planificacion/plan-final.md                       | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-181/tarea.md                                          | 8 +++++++-
 3 files changed, 7 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

