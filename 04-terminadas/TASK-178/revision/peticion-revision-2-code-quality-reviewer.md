# Peticion de revision — TASK-178 (ronda 2)

- Tarea: TASK-178 — candidatos 4D en el prompt del revisor IA de CI
- Rama revisada: feature/task-178-candidatos-4d-en-el-prompt-del-revisor-i
- Rama base: develop
- Commit revisado (HEAD): 6357edca3a8b77d203444d8706daaeb23dafccc9
- Fecha: 2026-12-10
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-178 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 213478eeb4c2fab464d187e6075f86d680512dab (el commit revisado en la ronda anterior)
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

- tareas/03-en-revision/TASK-178/tarea.md
- tareas/03-en-revision/TASK-178/planificacion/
- crates/tc2/src/hallazgos/orden.rs
- crates/tc2/src/hallazgos/prompt.rs
- xtask/src/workflows.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 1 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/hallazgos/prompt.rs:157 | informe-revision-1-code-quality-reviewer.md |
| IMP-2 | IMPORTANTE | corregido | xtask/src/workflows.rs:2370 | informe-revision-1-code-quality-reviewer.md |

## Commits a revisar (git log 213478eeb4c2fab464d187e6075f86d680512dab..HEAD)

````
6357edca chore(TASK-178): informes de la ronda 1 y autorrevision
c10e45a1 fix(TASK-178): ronda 1, el lint protege el criterio 2 del workflow
ec02f162 fix(TASK-178): ronda 1, cerca de los candidatos probada y candidatos=si de las partes
b2d5b0fd chore(TASK-178): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 213478eeb4c2fab464d187e6075f86d680512dab..HEAD)

````diff
diff --git a/crates/tc2/src/hallazgos/orden.rs b/crates/tc2/src/hallazgos/orden.rs
index f9e136a8..289bebe5 100644
--- a/crates/tc2/src/hallazgos/orden.rs
+++ b/crates/tc2/src/hallazgos/orden.rs
@@ -986,10 +986,7 @@ fn prompt(a: &[String]) -> Result<Informe, Informe> {
         .con("bytes", texto.len().to_string())
         .con("cortado", si(partes.cortado()))
         .con("abiertos", si(partes.abiertos.is_some()))
-        .con(
-            "candidatos",
-            si(texto.contains("\n## Candidatos 4D de la rama\n")),
-        ))
+        .con("candidatos", si(partes.candidatos().is_some())))
 }
 
 #[cfg(test)]
@@ -1150,7 +1147,11 @@ mod tests {
             std::fs::write(&p, t)?;
             Ok(p.to_str().ok_or("ruta no UTF-8")?.to_owned())
         };
-        let (ctx, diff, vacio) = (f("ctx.txt", "c")?, f("diff.txt", "d")?, f("vacio.md", "")?);
+        let (ctx, diff, vacio) = (
+            f("ctx.txt", "\n## Candidatos 4D de la rama\n")?,
+            f("diff.txt", "d")?,
+            f("vacio.md", "")?,
+        );
         let cand = f("cand.md", "## Candidatos 4D\n\n- `a.rs:1` ~ `b.rs:1`\n")?;
         let salida = d.join("p.md").to_str().ok_or("ruta no UTF-8")?.to_owned();
         for (extra, si) in [(Some(&cand), "si"), (Some(&vacio), "no"), (None, "no")] {
diff --git a/crates/tc2/src/hallazgos/prompt.rs b/crates/tc2/src/hallazgos/prompt.rs
index 0fd59e2d..74487745 100644
--- a/crates/tc2/src/hallazgos/prompt.rs
+++ b/crates/tc2/src/hallazgos/prompt.rs
@@ -48,6 +48,11 @@ impl Partes<'_> {
     pub fn cortado(&self) -> bool {
         self.bytes > self.tope
     }
+
+    /// Los candidatos 4D, si hay alguno (un fichero vacio no pone seccion).
+    pub fn candidatos(&self) -> Option<&str> {
+        self.candidatos.filter(|c| !c.trim().is_empty())
+    }
 }
 
 /// `t` cortado a `tope` bytes sin partir un caracter.
@@ -110,11 +115,11 @@ Estos hallazgos siguen abiertos; cierra solo los que el diff arregla (ver «Lo q
             abiertos,
         ));
     }
-    if let Some(candidatos) = p.candidatos.filter(|c| !c.trim().is_empty()) {
+    if let Some(candidatos) = p.candidatos() {
         s.push_str("\n## Candidatos 4D de la rama\n\n");
         s.push_str(
             "Posibles duplicaciones del PR que encontro `tc2 hallazgos candidatos` (Regla 4D): lineas nuevas que ya estaban en otro fichero de la base. \
-Comprueba en el diff si son duplicacion real antes de anotarlas.\n\n",
+Son de todo el PR: anota solo los de ficheros de tu diff, y comprueba en el si son duplicacion real.\n\n",
         );
         s.push_str(&dato::bloque(
             "Candidatos 4D (rutas y lineas del PR)",
@@ -156,6 +161,14 @@ mod tests {
         // TASK-178: los candidatos, cercados, antes del diff.
         let c = s.find("## Candidatos 4D de la rama").unwrap_or(usize::MAX);
         assert!(c < s.find("## Diff de las rutas").unwrap_or(0), "{s}");
+        // IMP-1 de rust: el texto hostil de los candidatos va en su cerca.
+        assert!(
+            s.contains(&dato::bloque(
+                "Candidatos 4D (rutas y lineas del PR)",
+                hostil
+            )),
+            "{s}"
+        );
         assert!(s.starts_with("Eres la revisora taskcode-plugin:rust-wasm-reviewer de TaskCode"));
         assert!(s.contains("AVISO: el diff ocupa 10 bytes y se ha cortado en 5"));
         assert!(s.ends_with(&format!(
diff --git a/xtask/src/workflows.rs b/xtask/src/workflows.rs
index 85019387..544302b3 100644
--- a/xtask/src/workflows.rs
+++ b/xtask/src/workflows.rs
@@ -2376,6 +2376,20 @@ fn rondas_en_el_workflow(texto: &str) -> Result<(), String> {
             "tc2 hallazgos candidatos --base \"origin/$BASE\" --head \"$HEAD_SHA\"",
             "preparar no saca los candidatos 4D del head",
         ),
+        // Criterio 2 (IMP-2 de calidad, ronda 1): desde la base, y un fallo
+        // de tc2 o de git no para el paso.
+        (
+            "(cd base && tc2 hallazgos candidatos --base \"origin/$BASE\" --head \"$HEAD_SHA\") > \"$salida/candidatos.md\" 2>/dev/null || :",
+            "los candidatos 4D no salen de la base o paran el paso si fallan",
+        ),
+        (
+            "if [ \"$(head -n 1 \"$salida/candidatos.md\")\" = \"## Candidatos 4D\" ]; then",
+            "los candidatos 4D se pasan sin mirar si hay seccion",
+        ),
+        (
+            "candidatos=(--candidatos \"$salida/candidatos.md\")",
+            "el prompt no recibe los candidatos 4D",
+        ),
         (
             "\"${partes[@]}\" \"${candidatos[@]}\"",
             "el prompt no recibe los candidatos 4D",
@@ -3029,7 +3043,27 @@ fn cada_mutacion_del_revisor_da_su_error() {
             .collect()
     });
     // F6-6: una mutacion por regla de las rondas da rojo.
-    let rondas: [(&str, &str, &str); 11] = [
+    let rondas: [(&str, &str, &str); 15] = [
+        (
+            "2>/dev/null || :\n",
+            "2>/dev/null\n",
+            "los candidatos 4D no salen de la base o paran el paso si fallan",
+        ),
+        (
+            "(cd base && tc2 hallazgos candidatos",
+            "(tc2 hallazgos candidatos",
+            "los candidatos 4D no salen de la base o paran el paso si fallan",
+        ),
+        (
+            "\")\" = \"## Candidatos 4D\" ]; then",
+            "\")\" != \"\" ]; then",
+            "los candidatos 4D se pasan sin mirar si hay seccion",
+        ),
+        (
+            "candidatos=(--candidatos \"$salida/candidatos.md\")",
+            "candidatos=()",
+            "el prompt no recibe los candidatos 4D",
+        ),
         (
             " --base \"origin/$BASE\" --head \"$HEAD_SHA\")",
             " --base \"origin/$BASE\")",
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 213478eeb4c2fab464d187e6075f86d680512dab..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-178/planificacion/brainstorm/peticion-unificador-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-178/planificacion/plan-final.md                       |   0
 tareas/03-en-revision/TASK-178/revision/informe-revision-1-code-quality-reviewer.md               |  47 ++++++++
 tareas/03-en-revision/TASK-178/revision/informe-revision-1-rust-wasm-reviewer.md                  |  49 +++++++++
 tareas/03-en-revision/TASK-178/revision/peticion-revision-1-code-quality-reviewer.md              | 129 ++++++++++++++++++++++
 tareas/03-en-revision/TASK-178/revision/peticion-revision-1-rust-wasm-reviewer.md                 | 569 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-178/tarea.md                                          |  18 ++-
 7 files changed, 809 insertions(+), 3 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `candidatos` (crates/tc2/src/hallazgos/prompt.rs:53) ~ `Candidato` (crates/tc2/src/regla4d/duplicacion.rs:32), `candidatos` (crates/tc2/src/confianza/cierre.rs:175), `candidatos` (crates/tc2/src/hallazgos/orden.rs:761) y 2 mas

