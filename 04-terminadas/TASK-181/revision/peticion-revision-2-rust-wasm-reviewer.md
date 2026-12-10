# Peticion de revision — TASK-181 (ronda 2)

- Tarea: TASK-181 — helper comun del parseo del id de tarea en las ordenes
- Rama revisada: fix/task-181-helper-comun-del-parseo-del-id-de-tarea
- Rama base: develop
- Commit revisado (HEAD): 78dcf2e6b7a36702be358c88bdf426af6f76ea76
- Fecha: 2026-12-10
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-181 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 07c440cea1036403107720d64f5d35b4f756277c (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (2 hallazgo(s)))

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
informe de esta ronda (informe-revision-2-rust-wasm-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-181/tarea.md
- tareas/03-en-revision/TASK-181/planificacion/
- crates/tc2/src/ciclo/mod.rs
- crates/tc2/src/plan/mod.rs
- crates/tc2/src/tarea/modelo.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 1 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/tarea/modelo.rs:184 | informe-revision-1-rust-wasm-reviewer.md |

## Commits a revisar (git log 07c440cea1036403107720d64f5d35b4f756277c..HEAD)

````
78dcf2e6 chore(TASK-181): ronda 1 con cambios solicitados
bcc30dab fix(TASK-181): argumentos-de-mas antes del id en id_unico; pausa y plan con id_primero
f1f3f260 chore(TASK-181): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 07c440cea1036403107720d64f5d35b4f756277c..HEAD)

````diff
diff --git a/crates/tc2/src/ciclo/mod.rs b/crates/tc2/src/ciclo/mod.rs
index b5e856eb..d968c2c8 100644
--- a/crates/tc2/src/ciclo/mod.rs
+++ b/crates/tc2/src/ciclo/mod.rs
@@ -221,16 +221,15 @@ pub fn orden_pausa(
     } else {
         (PAUSA, &txt::USO_PAUSA)
     };
-    let id = match args.first() {
-        None => return uso(nombre, "sin-id", m),
-        Some(id) if !crate::tarea::id_valido(id) => return uso(nombre, "id-invalido", m),
-        Some(id) => id,
+    let (id, resto) = match crate::tarea::id_primero(args) {
+        Ok(par) => par,
+        Err(motivo) => return uso(nombre, motivo, m),
     };
     let mut o = OpcionesPausa {
         claude,
         ..OpcionesPausa::default()
     };
-    let mut resto = args.get(1..).unwrap_or_default().iter();
+    let mut resto = resto.iter();
     while let Some(opcion) = resto.next() {
         let (hueco, sin_valor) = match opcion.as_str() {
             OPCION_NOTA if !reanudar && o.nota.is_none() => (&mut o.nota, "sin-nota"),
diff --git a/crates/tc2/src/plan/mod.rs b/crates/tc2/src/plan/mod.rs
index 90a19bd4..bf9c1ce5 100644
--- a/crates/tc2/src/plan/mod.rs
+++ b/crates/tc2/src/plan/mod.rs
@@ -89,12 +89,10 @@ pub fn orden(args: &[String], e: &Entorno<'_>) -> Informe {
 }
 
 fn orden_plan(args: &[String], e: &Entorno<'_>) -> Informe {
-    let Some((id, resto)) = args.split_first() else {
-        return uso("sin-id");
+    let (id, resto) = match crate::tarea::id_primero(args) {
+        Ok(par) => par,
+        Err(motivo) => return uso(motivo),
     };
-    if !crate::tarea::id_valido(id) {
-        return uso("id-invalido");
-    }
     let mut carril = None;
     let mut it = resto.iter();
     while let Some(a) = it.next() {
diff --git a/crates/tc2/src/tarea/modelo.rs b/crates/tc2/src/tarea/modelo.rs
index d57f75d1..0103fdd0 100644
--- a/crates/tc2/src/tarea/modelo.rs
+++ b/crates/tc2/src/tarea/modelo.rs
@@ -180,12 +180,13 @@ pub fn id_primero(args: &[String]) -> Result<(&str, &[String]), &'static str> {
 }
 
 /// Como [`id_primero`] para una orden que solo recibe el ID: con mas
-/// argumentos, `argumentos-de-mas`.
+/// argumentos, `argumentos-de-mas` antes de mirar el ID (IMP-1 de la ronda
+/// 1 de TASK-181: es el motivo que daban esas ordenes).
 pub fn id_unico(args: &[String]) -> Result<&str, &'static str> {
-    match id_primero(args)? {
-        (id, []) => Ok(id),
-        _ => Err("argumentos-de-mas"),
+    if args.len() > 1 {
+        return Err("argumentos-de-mas");
     }
+    id_primero(args).map(|(id, _)| id)
 }
 
 /// El ID de la carpeta de tarea `carpeta`, con el prefijo `TASK-` comparado
@@ -1112,6 +1113,7 @@ mod tests {
         assert_eq!(id_unico(&a(&["task-001"])), Err("id-invalido"));
         assert_eq!(id_unico(&a(&["TASK-001a"])), Ok("TASK-001a"));
         assert_eq!(id_unico(&a(&["TASK-001", "x"])), Err("argumentos-de-mas"));
+        assert_eq!(id_unico(&a(&["TASK-1", "x"])), Err("argumentos-de-mas"));
     }
 
     /// 4D-62 (venia de `alta`): `ABIERTOS` y `CERRADOS` parten `ESTADOS` en
````

## Excluido del diff (5 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 07c440cea1036403107720d64f5d35b4f756277c..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-181/planificacion/brainstorm/peticion-unificador-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-181/planificacion/plan-final.md                       |   0
 tareas/03-en-revision/TASK-181/revision/informe-revision-1-rust-wasm-reviewer.md                  |  43 ++++++++++++
 tareas/03-en-revision/TASK-181/revision/peticion-revision-1-rust-wasm-reviewer.md                 | 339 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-181/tarea.md                                          |  16 ++++-
 5 files changed, 395 insertions(+), 3 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

