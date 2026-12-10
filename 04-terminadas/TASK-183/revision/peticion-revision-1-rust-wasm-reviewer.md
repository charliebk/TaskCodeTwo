# Peticion de revision — TASK-183 (ronda 1)

- Tarea: TASK-183 — unificar los comparadores de globs
- Rama revisada: fix/task-183-unificar-los-comparadores-de-globs
- Rama base: develop
- Commit revisado (HEAD): 1cc7d20706b83e4bd231011965b2e5827dbc3d1a
- Fecha: 2026-12-10
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-183 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-183/tarea.md
- tareas/03-en-revision/TASK-183/planificacion/
- crates/tc2/src/carril.rs
- crates/tc2/src/confianza/cierre.rs
- crates/tc2/src/config/validar.rs
- crates/tc2/src/glob.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/revision/operacion.rs
- crates/tc2/src/seleccion/dominios.rs
- crates/tc2/src/seleccion/mod.rs

## Commits a revisar (git log develop..HEAD)

````
1cc7d207 chore(TASK-183): autorrevision
0870972e fix(TASK-183): crate::glob, el comparador comun de confianza, carril y seleccion
2e5335ac chore(TASK-183): tarea en curso
````

## Diff de tu dominio (8 fichero(s) de 8; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/carril.rs b/crates/tc2/src/carril.rs
index a20faf10..a49e4510 100644
--- a/crates/tc2/src/carril.rs
+++ b/crates/tc2/src/carril.rs
@@ -404,16 +404,13 @@ pub fn minimo<S: AsRef<str>>(
             .get(&c)
             .map(|v| {
                 v.iter()
-                    .map(|g| crate::confianza::cierre::compilar_glob(g).ok())
+                    .map(|g| crate::glob::compilar(g, crate::glob::Mayusculas::SegunSistema).ok())
                     .collect()
             })
             .unwrap_or_default()
     };
     let (alto, fix) = (globs(Carril::RiesgoAlto), globs(Carril::Fix));
-    let casa = |gs: &[Option<globset::GlobMatcher>], ruta: &str| {
-        gs.iter()
-            .any(|g| g.as_ref().is_none_or(|g| g.is_match(ruta)))
-    };
+    let casa = crate::glob::casa_alguno;
     let mut mayor: Option<(Carril, String)> = None;
     for r in rutas {
         let partes: Vec<&str> = r
diff --git a/crates/tc2/src/confianza/cierre.rs b/crates/tc2/src/confianza/cierre.rs
index e5e1f3ed..da90478e 100644
--- a/crates/tc2/src/confianza/cierre.rs
+++ b/crates/tc2/src/confianza/cierre.rs
@@ -17,7 +17,7 @@ use std::collections::{BTreeMap, BTreeSet, HashMap};
 use std::path::Path;
 use std::time::UNIX_EPOCH;
 
-use globset::{GlobBuilder, GlobMatcher};
+use globset::GlobMatcher;
 use serde::{Deserialize, Serialize};
 
 /// Extensiones de lo que se ejecuta como script (`""`: sin extension).
@@ -240,29 +240,15 @@ pub enum ErrorCierre {
     },
 }
 
-/// Compila un glob de `confianza_incluye` como se comparan las rutas del
-/// cierre: con `./` inicial quitado (como lo admite el validador), `*` sin
-/// cruzar `/` y sin distinguir mayusculas en Windows y macOS.
-pub fn compilar_glob(glob: &str) -> Result<GlobMatcher, String> {
-    let mut g = glob;
-    while let Some(r) = g.strip_prefix("./") {
-        g = r;
-    }
-    GlobBuilder::new(g)
-        .literal_separator(true)
-        .case_insensitive(cfg!(any(windows, target_os = "macos")))
-        .build()
-        .map(|g| g.compile_matcher())
-        .map_err(|e| e.kind().to_string())
-}
-
 fn compilar_globs(incluye: &[String]) -> Result<Vec<GlobMatcher>, ErrorCierre> {
     incluye
         .iter()
         .map(|g| {
-            compilar_glob(g).map_err(|error| ErrorCierre::Glob {
-                glob: g.clone(),
-                error,
+            crate::glob::compilar(g, crate::glob::Mayusculas::SegunSistema).map_err(|error| {
+                ErrorCierre::Glob {
+                    glob: g.clone(),
+                    error,
+                }
             })
         })
         .collect()
diff --git a/crates/tc2/src/config/validar.rs b/crates/tc2/src/config/validar.rs
index 7000ac50..41b6d445 100644
--- a/crates/tc2/src/config/validar.rs
+++ b/crates/tc2/src/config/validar.rs
@@ -250,7 +250,7 @@ pub(crate) fn comprobar(regla: Regla, s: &str) -> Option<Mensaje> {
             } else if regla == Regla::GlobAcotado {
                 // `confianza_incluye`: un glob que no compila no se ignora
                 // (F1-8 decision 5, falla cerrado).
-                crate::confianza::cierre::compilar_glob(s)
+                crate::glob::compilar(s, crate::glob::Mayusculas::SegunSistema)
                     .err()
                     .map(|e| Mensaje::nuevo(&t::GLOB_NO_COMPILA).con("error", e))
             } else {
diff --git a/crates/tc2/src/glob.rs b/crates/tc2/src/glob.rs
new file mode 100644
index 00000000..3181d56d
--- /dev/null
+++ b/crates/tc2/src/glob.rs
@@ -0,0 +1,68 @@
+//! El comparador de globs de tc2 (TASK-183): lo usan la confianza, el
+//! carril, el metodo de revision y la seleccion de revisoras.
+
+use globset::{GlobBuilder, GlobMatcher};
+
+/// Como se comparan las mayusculas.
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+pub enum Mayusculas {
+    /// Sin distinguirlas en Windows y macOS, como su sistema de ficheros.
+    SegunSistema,
+    /// Sin distinguirlas nunca (la seleccion de revisoras, F1-15 decision 3).
+    Iguales,
+}
+
+/// Compila `glob` como se comparan las rutas en tc2: con los `./` iniciales
+/// quitados (como lo admite el validador) y `*` sin cruzar `/`.
+pub fn compilar(glob: &str, mayusculas: Mayusculas) -> Result<GlobMatcher, String> {
+    let mut g = glob;
+    while let Some(r) = g.strip_prefix("./") {
+        g = r;
+    }
+    let sin_mayusculas = match mayusculas {
+        Mayusculas::SegunSistema => cfg!(any(windows, target_os = "macos")),
+        Mayusculas::Iguales => true,
+    };
+    GlobBuilder::new(g)
+        .literal_separator(true)
+        .case_insensitive(sin_mayusculas)
+        .build()
+        .map(|g| g.compile_matcher())
+        .map_err(|e| e.kind().to_string())
+}
+
+/// `ruta` casa con alguno de `globs`; un glob que no compilo (`None`) casa
+/// con todo: falla cerrado (lo comparten el carril y el metodo de revision).
+pub fn casa_alguno(globs: &[Option<GlobMatcher>], ruta: &str) -> bool {
+    globs
+        .iter()
+        .any(|g| g.as_ref().is_none_or(|g| g.is_match(ruta)))
+}
+
+#[cfg(test)]
+mod tests {
+    use super::{Mayusculas, casa_alguno, compilar};
+
+    /// TASK-183: `./` quitado, `*` sin cruzar `/`, `Iguales` sin
+    /// mayusculas en cualquier sistema y el glob invalido que casa con todo.
+    #[test]
+    fn el_comparador_comun() -> Result<(), String> {
+        let g = compilar("././src/*.rs", Mayusculas::Iguales)?;
+        assert!(g.is_match("src/a.rs"));
+        assert!(g.is_match("SRC/A.RS"));
+        assert!(!g.is_match("src/x/a.rs"));
+        let s = compilar("src/*.rs", Mayusculas::SegunSistema)?;
+        assert_eq!(
+            s.is_match("SRC/A.RS"),
+            cfg!(any(windows, target_os = "macos"))
+        );
+        assert!(compilar("src/[", Mayusculas::Iguales).is_err());
+        let globs = vec![compilar("docs/**", Mayusculas::Iguales).ok()];
+        assert!(!casa_alguno(&globs, "src/a.rs"));
+        assert!(casa_alguno(&globs, "docs/x.md"));
+        let con_invalido = vec![globs[0].clone(), None];
+        assert!(casa_alguno(&con_invalido, "src/a.rs"));
+        assert!(!casa_alguno(&[], "src/a.rs"));
+        Ok(())
+    }
+}
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index 6b6dc462..2a95efcd 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -46,6 +46,7 @@ pub mod estado;
 pub mod estimacion;
 pub mod fecha;
 pub mod git;
+pub mod glob;
 pub mod grafo;
 pub mod hallazgos;
 pub mod huella;
diff --git a/crates/tc2/src/revision/operacion.rs b/crates/tc2/src/revision/operacion.rs
index 6baaf8e6..7c9f7f7e 100644
--- a/crates/tc2/src/revision/operacion.rs
+++ b/crates/tc2/src/revision/operacion.rs
@@ -230,13 +230,9 @@ pub(super) fn metodo_con_dato(
     };
     let globs: Vec<_> = globs
         .iter()
-        .map(|g| crate::confianza::cierre::compilar_glob(g).ok())
+        .map(|g| crate::glob::compilar(g, crate::glob::Mayusculas::SegunSistema).ok())
         .collect();
-    let toca = rutas.iter().any(|r| {
-        globs
-            .iter()
-            .any(|g| g.as_ref().is_none_or(|g| g.is_match(r)))
-    });
+    let toca = rutas.iter().any(|r| crate::glob::casa_alguno(&globs, r));
     if !toca || cuerpo.dato_que_lo_motiva() {
         return Ok(());
     }
diff --git a/crates/tc2/src/seleccion/dominios.rs b/crates/tc2/src/seleccion/dominios.rs
index bba147e8..75ee193d 100644
--- a/crates/tc2/src/seleccion/dominios.rs
+++ b/crates/tc2/src/seleccion/dominios.rs
@@ -71,7 +71,7 @@ pub fn dominios(
             Senal::Palabra => casa_palabra(&texto, &valor),
             Senal::Ruta => {
                 let g = super::globs(std::slice::from_ref(&valor));
-                rutas.iter().any(|r| g.is_match(super::normalizar(r)))
+                rutas.iter().any(|r| super::casa(&g, &super::normalizar(r)))
             }
         };
         if ok {
diff --git a/crates/tc2/src/seleccion/mod.rs b/crates/tc2/src/seleccion/mod.rs
index 8fe5f961..0ad26d84 100644
--- a/crates/tc2/src/seleccion/mod.rs
+++ b/crates/tc2/src/seleccion/mod.rs
@@ -21,7 +21,7 @@ pub mod tabla;
 
 use std::collections::BTreeMap;
 
-use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
+use globset::GlobMatcher;
 
 use crate::carril::Carril;
 use crate::inventario::{Inventario, Tipo};
@@ -127,21 +127,19 @@ pub fn modelo_api(modelo: &str) -> &'static str {
     }
 }
 
-/// Los patrones de una revisora como un conjunto de globs: sin distinguir
-/// mayusculas (F1-15 decision 3) y con `*` sin cruzar `/`. Un patron que no
-/// es un glob valido no casa con nada.
-fn globs(patrones: &[String]) -> GlobSet {
-    let mut b = GlobSetBuilder::new();
-    for p in patrones {
-        if let Ok(g) = GlobBuilder::new(p)
-            .case_insensitive(true)
-            .literal_separator(true)
-            .build()
-        {
-            b.add(g);
-        }
-    }
-    b.build().unwrap_or_else(|_| GlobSet::empty())
+/// Los patrones de una revisora con el comparador comun ([`crate::glob`]):
+/// sin distinguir mayusculas (F1-15 decision 3). Un patron que no es un glob
+/// valido no casa con nada (no se compila).
+fn globs(patrones: &[String]) -> Vec<GlobMatcher> {
+    patrones
+        .iter()
+        .filter_map(|p| crate::glob::compilar(p, crate::glob::Mayusculas::Iguales).ok())
+        .collect()
+}
+
+/// `ruta` casa con alguno de `globs`.
+fn casa(globs: &[GlobMatcher], ruta: &str) -> bool {
+    globs.iter().any(|g| g.is_match(ruta))
 }
 
 /// Ruta con `/` y sin `./` delante.
@@ -161,7 +159,7 @@ struct Casan {
 fn casar(rutas: &[String], cat: &Catalogo) -> Casan {
     let mut por_revisora: BTreeMap<String, Vec<String>> = BTreeMap::new();
     let mut sueltas = Vec::new();
-    let conjuntos: Vec<(&str, GlobSet)> = cat
+    let conjuntos: Vec<(&str, Vec<GlobMatcher>)> = cat
         .revisoras()
         .iter()
         .filter(|r| !r.fallback && !r.patrones.is_empty())
@@ -170,7 +168,7 @@ fn casar(rutas: &[String], cat: &Catalogo) -> Casan {
     for ruta in rutas {
         let mut alguna = false;
         for (id, g) in &conjuntos {
-            if g.is_match(ruta) {
+            if casa(g, ruta) {
                 alguna = true;
                 por_revisora
                     .entry((*id).to_owned())
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-183/planificacion/brainstorm/peticion-unificador-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-183/planificacion/plan-final.md                       | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-183/tarea.md                                          | 8 +++++++-
 3 files changed, 7 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `casa` (crates/tc2/src/seleccion/mod.rs:141) ~ `casa` (crates/tc2/src/git/guardar.rs:90), `casa` (crates/tc2/src/regla4d/alcance.rs:66)

