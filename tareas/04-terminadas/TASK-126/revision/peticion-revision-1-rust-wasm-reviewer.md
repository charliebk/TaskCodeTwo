# Peticion de revision — TASK-126 (ronda 1)

- Tarea: TASK-126 — Seguimiento de F3-13: historia=sin-log en new e import y generador de la paridad
- Rama revisada: fix/task-126-seguimiento-de-f3-13-historia-sin-log-en
- Rama base: develop
- Commit revisado (HEAD): 3ce1c1749b98e69625f810dc6607abb14fd36db9
- Fecha: 2026-11-30
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-126 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-126/tarea.md
- tareas/03-en-revision/TASK-126/planificacion/
- crates/tc2/src/alta.rs
- crates/tc2/src/importar/mod.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/toma/mod.rs
- crates/tc2/src/toma/operacion.rs
- crates/tc2/tests/estimacion.rs

## Commits a revisar (git log develop..HEAD)

````
3ce1c174 chore(TASK-126): criterios, resultado y autorrevision
64c05520 test(TASK-126): generador de la paridad con la PoC de F1-17 en el repo
6dc4a82f fix(TASK-126): historia=sin-log en new, import e import --simular
5b6b76c2 chore(TASK-126): tarea en curso
````

## Diff de tu dominio (6 fichero(s) de 8; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/alta.rs b/crates/tc2/src/alta.rs
index b1347c21..b36d3c28 100644
--- a/crates/tc2/src/alta.rs
+++ b/crates/tc2/src/alta.rs
@@ -369,6 +369,12 @@ impl Alta {
         self.estimacion.borrow().clone()
     }
 
+    /// Los commits de `develop` con los que se estimo (para
+    /// [`crate::estimacion::con_historia`]).
+    pub fn commits(&self) -> &Commits {
+        &self.commits
+    }
+
     /// Rama derivada del ID del ultimo intento (F2-4b).
     pub fn rama(&self) -> Option<String> {
         self.id()
diff --git a/crates/tc2/src/importar/mod.rs b/crates/tc2/src/importar/mod.rs
index 944a6931..18e1ea0e 100644
--- a/crates/tc2/src/importar/mod.rs
+++ b/crates/tc2/src/importar/mod.rs
@@ -396,11 +396,13 @@ fn importar_en(
         i
     };
     con_rechazo(&mut i, &op);
-    if i.resultado.es_exito()
-        && let Some(p) = op.plan()
-    {
-        avisos.extend(alta::aviso_descartadas(&p.descartadas));
-        avisos.extend(aviso_sprint_cero(lote.sprint, o.sprint, p.creadas.len()));
+    if i.resultado.es_exito() {
+        // Si el `git log` fallo, `historia=sin-log` (R1-04), tambien al simular.
+        i = crate::estimacion::con_historia(i, &op.commits);
+        if let Some(p) = op.plan() {
+            avisos.extend(alta::aviso_descartadas(&p.descartadas));
+            avisos.extend(aviso_sprint_cero(lote.sprint, o.sprint, p.creadas.len()));
+        }
     }
     i
 }
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index 9e596a70..a0fd8b3d 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -679,6 +679,8 @@ fn orden_new(
                 .insert(2, ("parecidas".to_owned(), contrato::Valor::Lista(ids)));
         }
         i = estimacion::con_claves(i, op.estimacion().as_ref());
+        // Si el `git log` fallo, `historia=sin-log` (R1-04), como `start`.
+        i = estimacion::con_historia(i, op.commits());
         avisos.extend(alta::aviso_descartadas(&op.descartadas()));
     }
     i
diff --git a/crates/tc2/src/toma/mod.rs b/crates/tc2/src/toma/mod.rs
index 5e2d4f79..cabb9d9d 100644
--- a/crates/tc2/src/toma/mod.rs
+++ b/crates/tc2/src/toma/mod.rs
@@ -175,7 +175,6 @@ fn paso(e: &Entorno<'_>, id: &str, s: &mut Option<Solape>) -> Result<Informe, In
     // para la estimacion (F3-13), un solo `git log` antes de la transaccion;
     // cada intento recalcula con el estado fresco.
     let commits = crate::estimacion::commits_de(g, &principal);
-    let leido = commits.leido();
     let op = Tomar::nueva(id, &quien, e.ahora).con_commits(commits);
     let t = crate::roadmap::transaccion_con_roadmap(e.git, e.dir, e.catalogo, &op);
     match t.resultado {
@@ -185,9 +184,7 @@ fn paso(e: &Entorno<'_>, id: &str, s: &mut Option<Solape>) -> Result<Informe, In
             // Las claves de la estimacion publicada (F3-13) y, si el `git
             // log` fallo, `historia=sin-log` (R1-04).
             i = crate::estimacion::con_claves(i, op.estimacion().as_ref());
-            if !leido {
-                i = i.con("historia", crate::estimacion::SIN_LOG);
-            }
+            i = crate::estimacion::con_historia(i, op.commits());
             // El progreso en vivo (F3-12), con lo que ya calculo la toma.
             // Un fallo no cambia el resultado: `progreso=no-escrito`, y
             // `lib.rs` lo avisa por stderr; sin rotar el anterior,
diff --git a/crates/tc2/src/toma/operacion.rs b/crates/tc2/src/toma/operacion.rs
index 03990011..17f43492 100644
--- a/crates/tc2/src/toma/operacion.rs
+++ b/crates/tc2/src/toma/operacion.rs
@@ -116,6 +116,12 @@ impl Tomar {
         self.estimacion.borrow().clone()
     }
 
+    /// Los commits de `develop` con los que se estimo (para
+    /// [`crate::estimacion::con_historia`]).
+    pub fn commits(&self) -> &Commits {
+        &self.commits
+    }
+
     /// Dependencias sin cumplir del ultimo intento.
     pub fn pendientes(&self) -> Vec<String> {
         self.pendientes.borrow().clone()
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-126/tarea.md                                                     | 44 --------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-126/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-126/planificacion/plan-final.md                 |  0
 tareas/02-en-curso/TASK-126/tarea.md                                                      | 95 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 95 insertions(+), 44 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/estimacion.rs"
````

````
crates/tc2/tests/estimacion.rs | 121 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++---
 1 file changed, 118 insertions(+), 3 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `commits` (crates/tc2/src/alta.rs:374) ~ `commit` (crates/tc2/src/estado/lectura.rs:75), `commit` (crates/tc2/tests/plataforma_gitlab_e2e.rs:106), `Commits` (crates/tc2/src/estimacion/historico.rs:24)
- `commits` (crates/tc2/src/toma/operacion.rs:121) ~ `commit` (crates/tc2/src/estado/lectura.rs:75), `commit` (crates/tc2/tests/plataforma_gitlab_e2e.rs:106), `Commits` (crates/tc2/src/estimacion/historico.rs:24)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `commits` (crates/tc2/src/alta.rs:374) ~ `commits` (crates/tc2/src/toma/operacion.rs:121)

