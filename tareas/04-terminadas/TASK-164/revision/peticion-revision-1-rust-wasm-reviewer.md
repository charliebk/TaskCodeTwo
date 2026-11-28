# Peticion de revision — TASK-164 (ronda 1)

- Tarea: TASK-164 — Regla 4D: Seleccion
- Rama revisada: fix/task-164-regla-4d-seleccion
- Rama base: develop
- Commit revisado (HEAD): 509a08aaf027722f76623ef1f957eb54c41ca606
- Fecha: 2026-11-27
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-164 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-164/tarea.md
- tareas/03-en-revision/TASK-164/planificacion/
- crates/tc2/src/plan/heuristica.rs
- crates/tc2/src/seleccion/catalogo.rs
- crates/tc2/src/seleccion/mod.rs
- crates/tc2/src/seleccion/orden.rs
- crates/tc2/src/tarea/modelo.rs
- crates/tc2/tests/revisoras.rs
- crates/tc2/tests/seleccion.rs

## Commits a revisar (git log develop..HEAD)

````
509a08a chore(TASK-164): autorrevision rust-wasm-reviewer
640c669 chore(TASK-164): resultado y autorrevision
439e24f style(TASK-164): cargo fmt
cde6e58 fix(TASK-164): 4D-70 ilegibles del inventario a avisos sin --plugin
74454f4 fix(TASK-164): 4D-71 agentes del proyecto de la base en el inventario
d272cff test(TASK-164): 4D-73 aserciones propias por estrato
5bbe145 test(TASK-164): 4D-72 la muestra repite la seleccion con catalogo e inventario permutados
771ccb6 docs(TASK-164): 4D-74 comentario del modelo sin roles ampliado
9b3b0ec chore(TASK-164): tarea en curso
````

## Diff de tu dominio (7 fichero(s) de 7; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/plan/heuristica.rs b/crates/tc2/src/plan/heuristica.rs
index ec9c8b8..83daeb4 100644
--- a/crates/tc2/src/plan/heuristica.rs
+++ b/crates/tc2/src/plan/heuristica.rs
@@ -283,7 +283,7 @@ pub fn por_nivel(nivel: &str) -> u8 {
         .unwrap_or(0)
 }
 
-/// Roles que pide un nivel para un tipo: el tope de `hotfix` es un minimo.
+/// Roles que pide un nivel para un tipo: el tope de `hotfix` es un maximo.
 fn con_tope(nivel: &str, tipo: &str) -> u8 {
     let n = por_nivel(nivel);
     if tipo == "hotfix" {
diff --git a/crates/tc2/src/seleccion/catalogo.rs b/crates/tc2/src/seleccion/catalogo.rs
index d341b80..3dbdd60 100644
--- a/crates/tc2/src/seleccion/catalogo.rs
+++ b/crates/tc2/src/seleccion/catalogo.rs
@@ -17,8 +17,9 @@
 //!   skills;
 //! - [`de_instalados`]: los plugins habilitados del inventario, por la
 //!   carpeta que el inventario eligio para cada uno;
-//! - [`de_base`]: `.claude/skills` del proyecto **en la base**
-//!   (`origin/develop`), nunca del worktree del PR (decision 2).
+//! - [`de_base`]: `.claude/skills` y `.claude/agents` del proyecto **en la
+//!   base** (`origin/develop`), nunca del worktree del PR (decision 2); los
+//!   agentes solo entran en el inventario.
 
 use std::path::Path;
 
@@ -187,7 +188,7 @@ pub fn recurso_de(id: &str, texto: &str, ruta: &str) -> Option<Revisora> {
 /// metadatos de seleccion.
 #[derive(Debug, Clone, Default)]
 pub struct Lectura {
-    /// Skills encontradas (para el inventario).
+    /// Skills y agentes encontrados (para el inventario).
     pub entradas: Vec<Entrada>,
     /// Entradas del catalogo (revisoras y skills de diseno o ejecucion).
     pub revisoras: Vec<Revisora>,
@@ -256,9 +257,27 @@ pub fn de_instalados(inv: &Inventario) -> Vec<Revisora> {
     salida
 }
 
-/// Las skills de `.claude/skills` del proyecto en `base` (un commit o una
-/// ref, en produccion `origin/develop`), leidas con git: lo que el PR anada
-/// en su arbol no cuenta (decision 2).
+/// El tipo y el nombre de carpeta o fichero de una ruta del proyecto:
+/// `.claude/skills/<n>/SKILL.md` o `.claude/agents/<n>.md` (`.md` sin
+/// distinguir mayusculas), sin subcarpetas; lo demas, `None`.
+fn de_ruta(ruta: &str) -> Option<(Tipo, &str)> {
+    let (tipo, n) = match ruta.strip_prefix(".claude/skills/") {
+        Some(r) => (Tipo::Skill, r.strip_suffix("/SKILL.md")?),
+        None => {
+            let (n, ext) = ruta.strip_prefix(".claude/agents/")?.rsplit_once('.')?;
+            if !ext.eq_ignore_ascii_case("md") {
+                return None;
+            }
+            (Tipo::Agente, n)
+        }
+    };
+    (!n.is_empty() && !n.contains('/')).then_some((tipo, n))
+}
+
+/// Las skills de `.claude/skills` y los agentes de `.claude/agents` del
+/// proyecto en `base` (un commit o una ref, en produccion `origin/develop`),
+/// leidos con git: lo que el PR anada en su arbol no cuenta (decision 2).
+/// Los agentes van al inventario, nunca al catalogo.
 pub fn de_base(git: &Git, dir: &Path, base: &str) -> Result<Lectura, Informe> {
     const OP: &str = "revisoras";
     let listado = crate::git::exigir(
@@ -274,32 +293,28 @@ pub fn de_base(git: &Git, dir: &Path, base: &str) -> Result<Lectura, Informe> {
             base,
             "--",
             ".claude/skills",
+            ".claude/agents",
         ],
     )?;
-    let rutas: Vec<&str> = listado
+    let (rutas, tipos): (Vec<&str>, Vec<(Tipo, &str)>) = listado
         .lines()
-        .filter(|r| {
-            r.strip_prefix(".claude/skills/")
-                .and_then(|r| r.strip_suffix("/SKILL.md"))
-                .is_some_and(|n| !n.is_empty() && !n.contains('/'))
-        })
-        .collect();
+        .filter_map(|r| de_ruta(r).map(|t| (r, t)))
+        .unzip();
     let contenidos = crate::git::estado::leer_blobs(git, dir, OP, base, &rutas)?;
     let mut l = Lectura::default();
-    for (ruta, texto) in rutas.iter().zip(contenidos) {
+    for ((ruta, (tipo, carpeta)), texto) in rutas.iter().zip(tipos).zip(contenidos) {
         let Some(texto) = texto else { continue };
-        let carpeta = ruta
-            .trim_start_matches(".claude/skills/")
-            .trim_end_matches("/SKILL.md");
         let nombre = inventario::nombre_de(&texto, carpeta);
+        if tipo == Tipo::Skill
+            && let Some(r) = recurso_de(&nombre, &texto, &format!("{base}:{ruta}"))
+        {
+            l.revisoras.push(r);
+        }
         l.entradas.push(Entrada {
-            tipo: Tipo::Skill,
-            id: nombre.clone(),
+            tipo,
+            id: nombre,
             origen: Origen::Proyecto,
         });
-        if let Some(r) = recurso_de(&nombre, &texto, &format!("{base}:{ruta}")) {
-            l.revisoras.push(r);
-        }
     }
     Ok(l)
 }
@@ -342,6 +357,54 @@ mod tests {
         assert!(revisora_de("p:x", &lejos, "x").is_none());
     }
 
+    /// A5-04: `de_base` lee tambien los agentes de `.claude/agents` de la
+    /// base (`<n>.md`, sin subcarpetas) y los da al inventario con origen
+    /// `Proyecto`; un bloque yaml en un agente no lo mete en el catalogo.
+    #[test]
+    fn de_base_lee_los_agentes_del_proyecto() -> crate::git::prueba::R<()> {
+        use crate::git::prueba::{aislar, carpeta, entorno, sh};
+        let raiz = carpeta("catalogo-agentes-de-base")?;
+        aislar(&raiz)?;
+        sh(&raiz, &raiz, &["init", "-q", "-b", "develop", "repo"])?;
+        let repo = raiz.join("repo");
+        let revisor = "```yaml\nrol: revisor\n```\n";
+        for (ruta, texto) in [
+            (
+                ".claude/agents/mi-agente.MD",
+                format!("---\nname: mi-agente\n---\n{revisor}"),
+            ),
+            (".claude/agents/sub/x.md", "---\nname: x\n---\n".to_owned()),
+            (".claude/agents/nota.txt", "nota".to_owned()),
+            (
+                ".claude/skills/s/SKILL.md",
+                format!("---\nname: s\n---\n{revisor}"),
+            ),
+        ] {
+            let f = repo.join(ruta);
+            std::fs::create_dir_all(f.parent().ok_or("sin padre")?)?;
+            std::fs::write(f, texto)?;
+        }
+        sh(&raiz, &repo, &["add", "."])?;
+        sh(&raiz, &repo, &["commit", "-q", "-m", "inicial"])?;
+        let git = Git::nuevo().con_entorno(entorno(&raiz));
+        let l = de_base(&git, &repo, "develop").map_err(|i| i.linea())?;
+        let entrada = |tipo, id: &str| Entrada {
+            tipo,
+            id: id.to_owned(),
+            origen: Origen::Proyecto,
+        };
+        assert_eq!(
+            l.entradas,
+            [
+                entrada(Tipo::Agente, "mi-agente"),
+                entrada(Tipo::Skill, "s")
+            ]
+        );
+        let ids: Vec<&str> = l.revisoras.iter().map(|r| r.id.as_str()).collect();
+        assert_eq!(ids, ["s"]);
+        Ok(())
+    }
+
     #[test]
     fn el_catalogo_no_depende_del_orden() {
         let r = |id: &str| Revisora {
diff --git a/crates/tc2/src/seleccion/mod.rs b/crates/tc2/src/seleccion/mod.rs
index 12916e5..ab9b1a6 100644
--- a/crates/tc2/src/seleccion/mod.rs
+++ b/crates/tc2/src/seleccion/mod.rs
@@ -912,6 +912,7 @@ mod tests {
     }
 
     /// Las tres selecciones de una tarea.
+    #[derive(Debug, PartialEq)]
     struct Tres {
         d: Seleccion,
         i: Seleccion,
@@ -1069,7 +1070,7 @@ mod tests {
         assert_eq!(filas.len(), 10);
         let (cat, inv) = catalogo_muestra(&[]);
         let permitidos = todos();
-        let mut hash = Vec::new();
+        let mut primera = Vec::new();
         for t in &tareas {
             let fila = filas
                 .iter()
@@ -1108,14 +1109,35 @@ mod tests {
                 .map(|x| x.iter().map(|c| c.replace('`', "")).collect())
                 .unwrap_or_default();
             assert_eq!(celdas(&s), esperado, "{}", t.tarea);
-            hash.push(celdas(&s));
+            primera.push((t, texto, carril, cx.to_owned(), s));
         }
-        // Determinista: otra vez, con el catalogo en otro orden, lo mismo.
+        // Determinista: con el catalogo y el inventario en otro orden, la
+        // misma huella (el «mismo hash» de la PoC) y la misma seleccion.
         let mut rs: Vec<Revisora> = cat.revisoras().to_vec();
         rs.extend(cat.otros().iter().cloned());
         rs.reverse();
         let cat2 = Catalogo::nuevo(rs);
-        assert_eq!(cat2, cat);
+        let mut es: Vec<Entrada> = inv.entradas().to_vec();
+        es.reverse();
+        let mut ps = inv.plugins().to_vec();
+        ps.reverse();
+        let inv2 = Inventario::nuevo(es, ps);
+        assert_eq!(cat2.huella(), cat.huella());
+        assert_eq!(inv2.huella(), inv.huella());
+        for (t, texto, carril, cx, s) in &primera {
+            let s2 = tres(
+                &t.tipo,
+                *carril,
+                cx,
+                texto,
+                &t.rutas,
+                &cat2,
+                &inv2,
+                &permitidos,
+                1,
+            );
+            assert_eq!(&s2, s, "{}", t.tarea);
+        }
     }
 
     /// Criterio 2: el modelo cambia con el carril y la complejidad en los
diff --git a/crates/tc2/src/seleccion/orden.rs b/crates/tc2/src/seleccion/orden.rs
index 667887f..9f6929a 100644
--- a/crates/tc2/src/seleccion/orden.rs
+++ b/crates/tc2/src/seleccion/orden.rs
@@ -18,11 +18,11 @@
 //! Inventario y catalogo:
 //! - con `--plugin <nombre>=<dir>` (el revisor en CI, con el plugin a una
 //!   version fijada), solo esos plugins (`<dir>/skills/<n>/SKILL.md`), las
-//!   skills del proyecto en la base y los agentes integrados: no se lee la
-//!   carpeta de Claude Code de la maquina, y el resultado no depende de lo
+//!   skills y los agentes del proyecto en la base y los agentes integrados:
+//!   no se lee la carpeta de Claude Code de la maquina, y el resultado no depende de lo
 //!   que tenga instalado el runner;
 //! - sin `--plugin`, el inventario de la maquina ([`crate::inventario::leer`])
-//!   con las skills del proyecto sustituidas por las de la base.
+//!   con las skills y los agentes del proyecto sustituidos por los de la base.
 //!
 //! Carril y complejidad: con `--tarea`, los de la tarea en la rama de estado
 //! (carril: el mayor del declarado por el tipo y el congelado; complejidad:
@@ -93,11 +93,18 @@ pub struct Fuentes {
     /// Las entradas con metadatos (revisoras y skills de diseno o
     /// ejecucion).
     pub catalogo: Catalogo,
-    /// Avisos (`sin-base`, `sin-skills-de-base` y, con `--plugin`,
-    /// `ilegible:<motivo>:<id>` de lo que no se pudo leer).
+    /// Avisos (`sin-base`, `sin-skills-de-base` y `ilegible:<motivo>:<id>`
+    /// de lo que no se pudo leer: de los `--plugin` o, sin ellos, del
+    /// inventario de la maquina).
     pub avisos: Vec<String>,
 }
 
+/// Los avisos `ilegible:<motivo>:<id>` de lo que no se pudo leer: no
+/// desaparece sin rastro (C8).
+fn avisos_de_ilegibles(i: &[inventario::Incidencia]) -> impl Iterator<Item = String> + '_ {
+    i.iter().map(|i| format!("ilegible:{}:{}", i.motivo, i.id))
+}
+
 /// Inventario y catalogo para `dir` (ver el comentario del modulo).
 pub fn fuentes(
     g: &Git,
@@ -121,6 +128,7 @@ pub fn fuentes(
     let mut lista_plugins = Vec::new();
     if plugins.is_empty() {
         let l = inventario::leer(claude, dir);
+        avisos.extend(avisos_de_ilegibles(&l.ilegibles));
         revisoras.extend(catalogo::de_instalados(&l.inventario));
         entradas.extend(
             l.inventario
@@ -137,12 +145,7 @@ pub fn fuentes(
                 version: None,
             };
             let l = catalogo::de_carpeta(&d.join("skills"), &format!("{nombre}:"), &origen);
-            // Lo que no se lee no desaparece sin rastro (C8).
-            avisos.extend(
-                l.ilegibles
-                    .iter()
-                    .map(|i| format!("ilegible:{}:{}", i.motivo, i.id)),
-            );
+            avisos.extend(avisos_de_ilegibles(&l.ilegibles));
             entradas.extend(l.entradas);
             revisoras.extend(l.revisoras);
         }
diff --git a/crates/tc2/src/tarea/modelo.rs b/crates/tc2/src/tarea/modelo.rs
index e9e669e..c795825 100644
--- a/crates/tc2/src/tarea/modelo.rs
+++ b/crates/tc2/src/tarea/modelo.rs
@@ -72,9 +72,8 @@ pub(crate) const CLAVES: [&str; 21] = [
 /// una tarea de antes se lee y se reescribe byte a byte igual).
 pub(crate) const OPCIONALES: [&str; 1] = ["lote"];
 
-// Sin `zonas` (F1-17) ni `hito` (F1-18) ni el `roles` ampliado de F1-15:
-// hasta que los recoja la tarea que los usa, `zonas` y `hito` se conservan
-// como claves desconocidas.
+// Sin `zonas` (F1-17) ni `hito` (F1-18): se conservan como claves
+// desconocidas.
 
 /// Claves del formato 1 (`TASK_FIELD_ORDER` del plugin 0.16.1).
 pub(crate) const CLAVES_V1: [&str; 22] = [
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-164/tarea.md                                                     |  47 ----------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-164/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-164/planificacion/plan-final.md                 |   0
 tareas/02-en-curso/TASK-164/tarea.md                                                      | 171 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 171 insertions(+), 47 deletions(-)
````

## Tests del diff (2 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/revisoras.rs" ":(literal)crates/tc2/tests/seleccion.rs"
````

````
crates/tc2/tests/revisoras.rs | 19 +++++++++++++++++++
 crates/tc2/tests/seleccion.rs | 57 ++++++++++++++++++++++++++++++++++++++++++++++++---------
 2 files changed, 67 insertions(+), 9 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `de_ruta` (crates/tc2/src/seleccion/catalogo.rs:263) ~ `de_rutas` (crates/tc2/src/estado/prueba.rs:80)

