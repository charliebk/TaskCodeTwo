# Peticion de revision — TASK-155 (ronda 2)

- Tarea: TASK-155 — Regla 4D: Preambulo de ordenes con dueno
- Rama revisada: fix/task-155-regla-4d-preambulo-de-ordenes-con-dueno
- Rama base: develop
- Commit revisado (HEAD): 085de3b06000337d93827e4f770fc163dfd2ea65
- Fecha: 2026-11-26
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-155 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 0848468e918d8ec7a96150b9c159d4a27301c623 (el commit revisado en la ronda anterior)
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

- tareas/03-en-revision/TASK-155/tarea.md
- tareas/03-en-revision/TASK-155/planificacion/
- crates/tc2/src/ciclo/liberar.rs
- crates/tc2/src/estado/tareas.rs
- crates/tc2/src/revision/mod.rs
- crates/tc2/src/toma/mod.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 1 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/estado/tareas.rs:71 | informe-revision-1-rust-wasm-reviewer.md |

## Commits a revisar (git log 0848468e918d8ec7a96150b9c159d4a27301c623..HEAD)

````
085de3b fix(TASK-155): IMP-1 Fallo::de_tarea en todos los rechazos con id y MEN-2 ruta por el id pedido
1ed5580 chore(TASK-155): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 0848468e918d8ec7a96150b9c159d4a27301c623..HEAD)

````diff
diff --git a/crates/tc2/src/ciclo/liberar.rs b/crates/tc2/src/ciclo/liberar.rs
index 2c33c52..763fdaa 100644
--- a/crates/tc2/src/ciclo/liberar.rs
+++ b/crates/tc2/src/ciclo/liberar.rs
@@ -136,14 +136,14 @@ impl Dejar {
                 && k < self.dias
             {
                 *self.activa.borrow_mut() = Some(k);
-                return Err(Fallo::rechazada(
+                return Err(Fallo::de_tarea(
                     "activa",
                     Mensaje::nuevo(&txt::ACTIVA)
-                        .con("id", id)
                         .con("login", login)
                         .con("dias", k.to_string())
                         .con("umbral", self.dias.to_string())
                         .con("orden", orden),
+                    id,
                 ));
             }
         }
@@ -153,12 +153,12 @@ impl Dejar {
                 .map(|l| format!("@{l}"))
                 .or_else(|| a.heredado().map(str::to_owned))
                 .unwrap_or_default();
-            return Err(Fallo::rechazada(
+            return Err(Fallo::de_tarea(
                 "requiere-persona",
                 Mensaje::nuevo(&txt::REQUIERE_PERSONA)
-                    .con("id", id)
                     .con("quien", quien)
                     .con("orden", orden),
+                id,
             ));
         }
         Ok(())
diff --git a/crates/tc2/src/estado/tareas.rs b/crates/tc2/src/estado/tareas.rs
index f3b791b..330e313 100644
--- a/crates/tc2/src/estado/tareas.rs
+++ b/crates/tc2/src/estado/tareas.rs
@@ -38,7 +38,7 @@ pub fn tareas(estado: &dyn Estado, rutas: &[String]) -> Result<Vec<Leida>, Fallo
 /// `formato-1` (se convierte con `tc2 actualizar`); si no se entiende,
 /// `ilegible`. Los diagnosticos llevan el ID.
 pub fn tarea_de(estado: &dyn Estado, id: &str) -> Result<(Tarea, Cuerpo), Fallo> {
-    let rechazo = |motivo: &str, m: Mensaje| Fallo::rechazada(motivo, m.con("id", id));
+    let rechazo = |motivo: &str, m: Mensaje| Fallo::de_tarea(motivo, m, id);
     let Some(texto) = estado.leer(&format!("{id}/tarea.md"))? else {
         return Err(rechazo("no-existe", Mensaje::nuevo(&txt::TAREA_NO_EXISTE)));
     };
@@ -68,7 +68,7 @@ pub fn de_otra_persona(
     ajena: (&str, &'static Texto),
 ) -> Option<(Fallo, Option<String>)> {
     let a = asignado_a.filter(|a| !a.misma_persona(quien))?;
-    let rechazo = |motivo: &str, m: Mensaje| Fallo::rechazada(motivo, m.con("id", id));
+    let rechazo = |motivo: &str, m: Mensaje| Fallo::de_tarea(motivo, m, id);
     Some(match (a.login(), a.heredado()) {
         (Some(login), _) => (
             rechazo(ajena.0, Mensaje::nuevo(ajena.1).con("login", login)),
@@ -127,7 +127,7 @@ pub fn por_estado(id: &str, estado: &str, orden: &str, admitidos: &[&str]) -> Fa
                 .con("estados", admitidos.join(", ")),
         ),
     };
-    Fallo::rechazada(motivo, m.con("id", id).con("orden", orden))
+    Fallo::de_tarea(motivo, m.con("orden", orden), id)
 }
 
 #[cfg(test)]
@@ -233,7 +233,9 @@ mod tests {
     /// escribieron.
     #[test]
     fn cambio_de_fase_pone_la_fecha_y_la_fila() {
-        let mut t = Tarea::nueva("TASK-007", "Uno", "2026-11-01");
+        // El `id:` del frontmatter difiere a proposito (MEN-2 de la revision
+        // 1): la ruta es la del ID pedido, no la del frontmatter.
+        let mut t = Tarea::nueva("TASK-070", "Uno", "2026-11-01");
         let mut c = Cuerpo::con_enunciado("Que haga algo", &["a".to_owned()]);
         let cambio = cambio_de_fase(
             "TASK-007",
diff --git a/crates/tc2/src/revision/mod.rs b/crates/tc2/src/revision/mod.rs
index 2daeaab..509cdec 100644
--- a/crates/tc2/src/revision/mod.rs
+++ b/crates/tc2/src/revision/mod.rs
@@ -214,16 +214,14 @@ fn paso(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
     // 3. La rama, contra `develop` (D3) y con su worktree.
     let Some(rama) = t.rama.clone() else {
         return Err(
-            Fallo::rechazada("sin-rama", Mensaje::nuevo(&txt::SIN_RAMA).con("id", id))
-                .informe(NOMBRE),
+            Fallo::de_tarea("sin-rama", Mensaje::nuevo(&txt::SIN_RAMA), id).informe(NOMBRE),
         );
     };
     if git::base_de_rama(&rama) != config::BASE {
-        return Err(Fallo::rechazada(
+        return Err(Fallo::de_tarea(
             "carril-no-soportado",
-            Mensaje::nuevo(&txt::CARRIL_NO_SOPORTADO)
-                .con("id", id)
-                .con("rama", rama.as_str()),
+            Mensaje::nuevo(&txt::CARRIL_NO_SOPORTADO).con("rama", rama.as_str()),
+            id,
         )
         .informe(NOMBRE)
         .con("rama", rama.as_str()));
@@ -234,12 +232,12 @@ fn paso(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
             .iter()
             .any(|w| w.rama.as_deref() == Some(rama.as_str()) && git::misma_ruta(&w.ruta, &wt));
     if !registrado {
-        return Err(Fallo::rechazada(
+        return Err(Fallo::de_tarea(
             "sin-worktree",
             Mensaje::nuevo(&txt::SIN_WORKTREE)
-                .con("id", id)
                 .con("ruta", git::worktree_relativo(id))
                 .con("rama", rama.as_str()),
+            id,
         )
         .informe(NOMBRE)
         .con("rama", rama.as_str())
diff --git a/crates/tc2/src/toma/mod.rs b/crates/tc2/src/toma/mod.rs
index e0368ef..59c0b00 100644
--- a/crates/tc2/src/toma/mod.rs
+++ b/crates/tc2/src/toma/mod.rs
@@ -144,11 +144,10 @@ fn paso(e: &Entorno<'_>, id: &str, s: &mut Option<Solape>) -> Result<Informe, In
     };
     let rama = sondeo.rama().unwrap_or_default();
     let Some((tipo, slug)) = git::partes_de_rama(id, &rama) else {
-        return Err(Fallo::rechazada(
+        return Err(Fallo::de_tarea(
             "rama-invalida",
-            Mensaje::nuevo(&txt::RAMA_INVALIDA)
-                .con("id", id)
-                .con("rama", rama.as_str()),
+            Mensaje::nuevo(&txt::RAMA_INVALIDA).con("rama", rama.as_str()),
+            id,
         )
         .informe(NOMBRE)
         .con("rama", rama.as_str()));
@@ -261,11 +260,9 @@ fn en_curso_de(e: &dyn Estado) -> Option<Vec<EnCurso>> {
 /// sin tags, su punta; `release/` no se empieza con `start`.
 fn base_de(g: &Git, principal: &Path, id: &str, rama: &str) -> Result<String, Informe> {
     if rama.starts_with("release/") {
-        return Err(Fallo::rechazada(
-            "tipo-release",
-            Mensaje::nuevo(&txt::TIPO_RELEASE).con("id", id),
-        )
-        .informe(NOMBRE));
+        return Err(
+            Fallo::de_tarea("tipo-release", Mensaje::nuevo(&txt::TIPO_RELEASE), id).informe(NOMBRE),
+        );
     }
     if !rama.starts_with("hotfix/") {
         return Ok(git::base_de_rama(rama).to_owned());
````

## Excluido del diff (5 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 0848468e918d8ec7a96150b9c159d4a27301c623..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-155/planificacion/brainstorm/peticion-unificador-1.md |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-155/planificacion/plan-final.md                       |    0
 tareas/03-en-revision/TASK-155/revision/informe-revision-1-rust-wasm-reviewer.md                  |   28 ++
 tareas/03-en-revision/TASK-155/revision/peticion-revision-1-rust-wasm-reviewer.md                 | 1741 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-155/tarea.md                                          |   12 +-
 5 files changed, 1779 insertions(+), 2 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

