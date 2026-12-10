# Peticion de revision — TASK-176 (ronda 2)

- Tarea: TASK-176 — avisos de desviacion y diluvio de la Regla 4D
- Rama revisada: feature/task-176-avisos-de-desviacion-y-diluvio-de-la-reg
- Rama base: develop
- Commit revisado (HEAD): b6a2686ef3da11f3ae65f6315e2f452322baa528
- Fecha: 2026-12-10
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-176 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 0cb3f67854fc1053c8ba55b3a5b205788afd7540 (el commit revisado en la ronda anterior)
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
informe de esta ronda (informe-revision-2-rust-wasm-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-176/tarea.md
- tareas/03-en-revision/TASK-176/planificacion/
- crates/tc2/src/regla4d/alcance.rs
- crates/tc2/tests/git_ciclo.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 2 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/regla4d/alcance.rs:58 | informe-revision-1-rust-wasm-reviewer.md |

## Commits a revisar (git log 0cb3f67854fc1053c8ba55b3a5b205788afd7540..HEAD)

````
b6a2686e chore(TASK-176): informe de la ronda 1 y autorrevision de las correcciones
5498a328 fix(TASK-176): ronda 1, carpetas citadas sin barra final, rutas del plan mas estrictas y numstat de un renombrado probado
1f4af15c chore(TASK-176): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 0cb3f67854fc1053c8ba55b3a5b205788afd7540..HEAD)

````diff
diff --git a/crates/tc2/src/regla4d/alcance.rs b/crates/tc2/src/regla4d/alcance.rs
index 7b93d8e8..a9c97efb 100644
--- a/crates/tc2/src/regla4d/alcance.rs
+++ b/crates/tc2/src/regla4d/alcance.rs
@@ -31,22 +31,29 @@ fn fuera_del_diluvio(ruta: &str) -> bool {
 }
 
 /// Los textos entre comillas invertidas de `plan` que parecen una ruta
-/// (llevan `/` o una extension, sin espacios), sin el `:linea` del final.
+/// (llevan `/` o una extension que no es solo de cifras, sin espacios, ni
+/// `*` ni `\`), sin el `:linea` ni el `#ancla` del final.
 pub fn rutas_del_plan(plan: &str) -> Vec<String> {
     let mut v: Vec<String> = Vec::new();
     for (i, trozo) in plan.split('`').enumerate() {
-        if i % 2 == 0 || trozo.is_empty() || trozo.contains(char::is_whitespace) {
+        if i % 2 == 0
+            || trozo.is_empty()
+            || trozo.contains(|c: char| c.is_whitespace() || c == '*' || c == '\\')
+        {
             continue;
         }
         let ruta = trozo
-            .split_once(':')
-            .map_or(trozo, |(r, _)| r)
+            .split([':', '#'])
+            .next()
+            .unwrap_or(trozo)
             .trim_start_matches("./");
         let nombre = ruta.rsplit('/').next().unwrap_or(ruta);
         let extension = nombre.rsplit_once('.').is_some_and(|(a, e)| {
-            !a.is_empty() && !e.is_empty() && e.chars().all(|c| c.is_ascii_alphanumeric())
+            !a.is_empty()
+                && e.chars().any(|c| c.is_ascii_alphabetic())
+                && e.chars().all(|c| c.is_ascii_alphanumeric())
         });
-        if (ruta.contains('/') || extension) && !v.iter().any(|r| r == ruta) {
+        if !ruta.is_empty() && (ruta.contains('/') || extension) && !v.iter().any(|r| r == ruta) {
             v.push(ruta.to_owned());
         }
     }
@@ -54,12 +61,14 @@ pub fn rutas_del_plan(plan: &str) -> Vec<String> {
 }
 
 /// Si `ruta` (del diff, desde la raiz) es la `citada` o esta dentro: igual,
-/// acabada en `/<citada>`, o dentro de la carpeta `citada/`.
+/// acabada en `/<citada>`, o dentro de la carpeta `citada`, con `/` final o
+/// sin el (`crates/tc2/src`, como la citan los planes: H1 de la ronda 1).
 fn casa(ruta: &str, citada: &str) -> bool {
-    match citada.strip_suffix('/') {
-        Some(carpeta) => ruta.starts_with(citada) || ruta.contains(&format!("/{carpeta}/")),
-        None => ruta == citada || ruta.ends_with(&format!("/{citada}")),
-    }
+    let carpeta = citada.strip_suffix('/').unwrap_or(citada);
+    ruta == citada
+        || ruta.ends_with(&format!("/{citada}"))
+        || ruta.starts_with(&format!("{carpeta}/"))
+        || ruta.contains(&format!("/{carpeta}/"))
 }
 
 /// Las rutas de `diff` que no casan con ninguna de `citadas`, sin las que
@@ -147,7 +156,9 @@ mod tests {
     fn rutas_del_plan_quita_linea_y_descarta_lo_que_no_es_ruta() {
         let plan = "Toca `crates/tc2/src/git/diff.rs:128-146`, `revision/mod.rs` y \
                     `lib.rs`; la carpeta `crates/tc2/src/regla4d/`. No son rutas: \
-                    `tc2 review`, `plan_aprobado`, `1.5`? y `.gitignore`. Repetida: `lib.rs`.";
+                    `tc2 review`, `plan_aprobado`, `1.5`, `v1.2`, `src/*.rs`, \
+                    `crates\\tc2\\x.rs` y `.gitignore`. Repetida: `lib.rs`. Con ancla: \
+                    `docs/guia.md#uso`.";
         assert_eq!(
             rutas_del_plan(plan),
             s(&[
@@ -155,11 +166,30 @@ mod tests {
                 "revision/mod.rs",
                 "lib.rs",
                 "crates/tc2/src/regla4d/",
-                "1.5",
+                "docs/guia.md",
             ])
         );
     }
 
+    /// H1 de la ronda 1: los planes citan carpetas sin `/` final.
+    #[test]
+    fn carpeta_citada_sin_barra_final() {
+        let diff = s(&[
+            "crates/tc2/src/regla4d/alcance.rs",
+            "xtask/src/regla4d/x.rs",
+        ]);
+        assert!(desviadas(&diff, &s(&["regla4d"])).is_empty());
+        assert_eq!(
+            desviadas(&diff, &s(&["crates/tc2/src/regla4d"])),
+            s(&["xtask/src/regla4d/x.rs"])
+        );
+        // Sin casar por prefijo suelto: `src/regla` no es la carpeta `regla4d`.
+        assert_eq!(
+            desviadas(&diff[..1], &s(&["src/regla"])),
+            diff[..1].to_vec()
+        );
+    }
+
     #[test]
     fn desviadas_por_sufijo_carpeta_y_excluidas() {
         let citadas = s(&["revision/mod.rs", "crates/tc2/src/regla4d/", "lib.rs"]);
````

## Excluido del diff (5 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 0cb3f67854fc1053c8ba55b3a5b205788afd7540..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-176/planificacion/brainstorm/peticion-unificador-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-176/planificacion/plan-final.md                       |   0
 tareas/03-en-revision/TASK-176/revision/informe-revision-1-rust-wasm-reviewer.md                  |  50 +++++++++
 tareas/03-en-revision/TASK-176/revision/peticion-revision-1-rust-wasm-reviewer.md                 | 521 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-176/tarea.md                                          |  16 ++-
 5 files changed, 584 insertions(+), 3 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff 0cb3f67854fc1053c8ba55b3a5b205788afd7540..HEAD -- ":(literal)crates/tc2/tests/git_ciclo.rs"
````

````
crates/tc2/tests/git_ciclo.rs | 32 ++++++++++++++++++++++++++++++++
 1 file changed, 32 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

