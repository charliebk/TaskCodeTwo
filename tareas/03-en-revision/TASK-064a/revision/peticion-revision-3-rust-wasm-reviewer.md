# Peticion de revision — TASK-064a (ronda 3)

- Tarea: TASK-064a — conversion a formato 2 y plan con hash de contenido (parte a de TASK-064)
- Rama revisada: feature/task-064-f9-2-taskctl-actualizar
- Rama base: develop
- Commit revisado (HEAD): 1fd984ebf0e165f0abeaf417f3b916c60f12877d
- Fecha: 2026-12-11
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-064a (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 7e7d830002d4016018855d1d316f7d3b1e865997 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (4 hallazgo(s)))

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
informe de esta ronda (informe-revision-3-rust-wasm-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-064a/tarea.md
- tareas/03-en-revision/TASK-064a/planificacion/
- crates/tc2/src/importar/fichero.rs
- crates/tc2/src/migrar/formato2.rs

## Hallazgos de la ronda 2 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/migrar.rs:244 | informe-revision-2-rust-wasm-reviewer.md |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/migrar/formato2.rs:13 | informe-revision-2-rust-wasm-reviewer.md |
| IMP-3 | IMPORTANTE | corregido | crates/tc2/src/migrar/formato2.rs:304 | informe-revision-2-rust-wasm-reviewer.md |
| NUEVO-1 | IMPORTANTE | corregido | crates/tc2/src/migrar/formato2.rs:70 | informe-revision-2-rust-wasm-reviewer.md |

## Commits a revisar (git log 7e7d830002d4016018855d1d316f7d3b1e865997..HEAD)

````
1fd984eb chore(TASK-064a): ronda extra 3 decidida por Carlos
f326eff2 chore(TASK-064a): estado de NUEVO-1 y autorrevision de la ronda 2
3dc9993b fix(TASK-064a): valor entre comillas con comentario detras (NUEVO-1 de la ronda 2)
e6261f9e chore(TASK-064a): peticion de revision ronda 2
````

## Diff desde la ronda anterior (git diff 7e7d830002d4016018855d1d316f7d3b1e865997..HEAD)

````diff
diff --git a/crates/tc2/src/importar/fichero.rs b/crates/tc2/src/importar/fichero.rs
index 38b72b8b..6e4e6458 100644
--- a/crates/tc2/src/importar/fichero.rs
+++ b/crates/tc2/src/importar/fichero.rs
@@ -247,8 +247,8 @@ fn cabecera(lineas: &[&str]) -> Result<(Option<String>, Option<u32>, usize), Err
     Ok((nombre, sprint, fin + 1))
 }
 
-/// `"x"` o `'x'` → `x` (tambien la config plana de la 0.16, [`crate::migrar::formato2`]).
-pub(crate) fn sin_comillas(v: &str) -> &str {
+/// `"x"` o `'x'` → `x`.
+fn sin_comillas(v: &str) -> &str {
     for q in ['"', '\''] {
         if let Some(s) = v.strip_prefix(q).and_then(|s| s.strip_suffix(q)) {
             return s;
diff --git a/crates/tc2/src/migrar/formato2.rs b/crates/tc2/src/migrar/formato2.rs
index ec611e5c..916c0803 100644
--- a/crates/tc2/src/migrar/formato2.rs
+++ b/crates/tc2/src/migrar/formato2.rs
@@ -10,7 +10,6 @@ use serde_json::{Map, Value};
 use crate::config::CLAVES_016;
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::actualizar as txt;
-use crate::importar::fichero::sin_comillas;
 use crate::tarea::{Cuerpo, Tarea, TareaV1};
 
 /// Claves de la config de la 0.16 que cambian de nombre, con su ruta en la
@@ -68,9 +67,15 @@ pub fn plana_016(texto: &str) -> Vec<(String, Value)> {
 }
 
 fn valor_016(v: &str) -> Value {
-    let sin = sin_comillas(v);
-    if sin.len() != v.len() {
-        return Value::String(sin.to_owned());
+    // Entre comillas, hasta la que cierra (sin escapes); detras solo puede
+    // haber un comentario (NUEVO-1 de la ronda 2).
+    if let Some(q) = v.chars().next().filter(|c| *c == '"' || *c == '\'')
+        && let Some(fin) = v[1..].find(q)
+    {
+        let resto = v[1 + fin + 1..].trim_start();
+        if resto.is_empty() || resto.starts_with('#') {
+            return Value::String(v[1..1 + fin].to_owned());
+        }
     }
     escalar(v.split_once(" #").map_or(v, |(x, _)| x).trim_end())
 }
@@ -259,6 +264,16 @@ mod tests {
                 ("e".to_owned(), Value::from("x#y")),
             ]
         );
+        // NUEVO-1 de la ronda 2: comillas con un comentario detras.
+        assert_eq!(
+            plana_016("a: \"x\" # nota\nb: 'y' #c\nc: \"3\"#d\nd: \"a\" b\n"),
+            vec![
+                ("a".to_owned(), Value::from("x")),
+                ("b".to_owned(), Value::from("y")),
+                ("c".to_owned(), Value::from("3")),
+                ("d".to_owned(), Value::from("\"a\" b")),
+            ]
+        );
     }
 
     /// C1 y C2 de TASK-064a: la tarea convertida se lee como formato 2 con
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 7e7d830002d4016018855d1d316f7d3b1e865997..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/03-en-revision/TASK-064a/revision/informe-revision-2-rust-wasm-reviewer.md  |  51 +++++++++++++++
 tareas/03-en-revision/TASK-064a/revision/peticion-revision-2-rust-wasm-reviewer.md | 383 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-064a/tarea.md                                           |  14 +++-
 3 files changed, 447 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `sin_comillas` (crates/tc2/src/importar/fichero.rs:251) ~ `sin_comillas` (crates/tc2/src/seleccion/tabla.rs:151), `sin_comillas` (xtask/src/workflows.rs:292)

