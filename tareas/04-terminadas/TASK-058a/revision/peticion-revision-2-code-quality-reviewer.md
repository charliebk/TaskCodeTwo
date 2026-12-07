# Peticion de revision — TASK-058a (ronda 2)

- Tarea: TASK-058a — nucleo metricas, fuente de la 0.16 y orden (parte a de TASK-058)
- Rama revisada: feature/task-058-f8-1-metricas-tiempo-por-fase-rondas-hal
- Rama base: develop
- Commit revisado (HEAD): dfb23a0097e3c0ab19643525921d1ec45244dc1b
- Fecha: 2026-12-01
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-058a (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 688672ae0a33fa53f61465a6dd0740b3729a9d83 (el commit revisado en la ronda anterior)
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

- tareas/03-en-revision/TASK-058a/tarea.md
- tareas/03-en-revision/TASK-058a/planificacion/
- crates/tc2/src/metricas/agregado.rs
- crates/tc2/src/metricas/fila.rs
- crates/tc2/src/metricas/fuente.rs
- crates/tc2/src/metricas/mod.rs
- crates/tc2/tests/metricas.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 1 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/metricas/mod.rs:133 | informe-revision-1-code-quality-reviewer.md |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/metricas/agregado.rs:81 | informe-revision-1-code-quality-reviewer.md |

## Commits a revisar (git log 688672ae0a33fa53f61465a6dd0740b3729a9d83..HEAD)

````
dfb23a00 docs(TASK-058a): ronda 1 con IMPORTANTE es cambios-solicitados
11437baf docs(TASK-058a): ronda extra 2
c0bd903b docs(TASK-058a): ronda 1, estado de los hallazgos
85ba6568 fix(TASK-058a): ronda 1, tests de --hasta y mediana, proyecto por la raiz del repo
f82fa0e7 chore(TASK-058a): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 688672ae0a33fa53f61465a6dd0740b3729a9d83..HEAD)

````diff
diff --git a/crates/tc2/src/metricas/agregado.rs b/crates/tc2/src/metricas/agregado.rs
index 3d496f2d..17332bf2 100644
--- a/crates/tc2/src/metricas/agregado.rs
+++ b/crates/tc2/src/metricas/agregado.rs
@@ -169,4 +169,32 @@ mod tests {
         assert_eq!(g[1].rondas_media, None);
         assert_eq!(redondeo(2.0 / 3.0, 2), 0.67);
     }
+
+    /// La cifra de plan a finish es la mediana, no la media: con 10, 20 y
+    /// 90 es 20 (la media seria 40).
+    #[test]
+    fn mediana_y_no_media() {
+        let filas: Vec<Fila> = [10.0, 90.0, 20.0]
+            .iter()
+            .map(|t| f(Some("0.16.1"), TERMINADA, Some(*t), None))
+            .collect();
+        let g = por_version(&filas);
+        assert_eq!(g.first().and_then(|x| x.mediana_total_min), Some(20.0));
+    }
+
+    /// La media de tokens se redondea a la unidad como `Math.round` de
+    /// taskctl: [1, 2] da 2, no 1,5.
+    #[test]
+    fn media_de_tokens_redondeada_a_la_unidad() {
+        let c = cifra([Some(1), None, Some(2)].into_iter());
+        assert_eq!(
+            c,
+            CifraTokens {
+                suma: 3,
+                con_dato: 2,
+                media: Some(2.0)
+            }
+        );
+        assert_eq!(cifra([None].into_iter()).media, None);
+    }
 }
diff --git a/crates/tc2/src/metricas/fila.rs b/crates/tc2/src/metricas/fila.rs
index 79725cf2..fdcadcd2 100644
--- a/crates/tc2/src/metricas/fila.rs
+++ b/crates/tc2/src/metricas/fila.rs
@@ -170,13 +170,13 @@ fn duraciones(cuerpo: &Cuerpo, f: &mut Fila) {
 }
 
 #[cfg(test)]
-mod tests {
+pub(crate) mod tests {
     use super::*;
     use crate::tarea::ErrorTarea;
 
     /// Un `tarea.md` de la 0.16 con `filas` de `## Transiciones`
     /// (`fecha | fase | version`).
-    fn doc_016(filas: &[(&str, &str, &str)]) -> Result<Documento, ErrorTarea> {
+    pub(crate) fn md_016(filas: &[(&str, &str, &str)]) -> String {
         let mut t = String::from(
             "---\nid: TASK-001\ntitulo: \"Uno\"\ntipo: feature\nsprint: 1\netiquetas: []\ncomplejidad: media\nmodelo_sugerido: sonnet\nestado: terminada\nplan_aprobado: true\nrama: feature/task-001-uno\nasignado_a: ana\nagente_revisor: general-purpose\nskills_recomendados: []\nregla_seleccion_skill: null\nultimo_commit_revisado: null\nrevision_codex: false\ntokens_diseno: null\ntokens_implementacion: 1000\ntokens_revision: null\ncreado: 2026-11-01\nactualizado: 2026-11-01\ndependencias: []\n---\n## Objetivo\n\nUno.\n\n## Transiciones\n\n| fecha | fase | modo | decidido_por | version |\n|---|---|---|---|---|\n",
         );
@@ -185,7 +185,12 @@ mod tests {
                 "| {fecha} | {fase} | manual | persona | {version} |\n"
             ));
         }
-        crate::tarea::leer(&t)
+        t
+    }
+
+    /// [`md_016`] leido.
+    pub(crate) fn doc_016(filas: &[(&str, &str, &str)]) -> Result<Documento, ErrorTarea> {
+        crate::tarea::leer(&md_016(filas))
     }
 
     /// Criterio 1: un hueco de 3 h sin eventos con una pausa de 1 h dentro
diff --git a/crates/tc2/src/metricas/fuente.rs b/crates/tc2/src/metricas/fuente.rs
index 21ab7f19..4a7b5199 100644
--- a/crates/tc2/src/metricas/fuente.rs
+++ b/crates/tc2/src/metricas/fuente.rs
@@ -12,7 +12,7 @@
 //! Solo lectura: ni `fetch`, ni worktree, ni ficheros.
 
 use std::collections::BTreeMap;
-use std::path::Path;
+use std::path::{Path, PathBuf};
 
 use super::NOMBRE;
 use super::fila::{Fila, fila};
@@ -104,15 +104,29 @@ impl Estado for Fuente016<'_> {
     }
 }
 
-/// El estado de las tareas del repo de `dir`: la rama de estado si la
-/// hay; si no, las carpetas de la 0.16 de `develop` (o `HEAD`).
-pub fn abrir<'a>(g: &'a Git, dir: &Path) -> Result<Box<dyn Estado + 'a>, Informe> {
-    match estado::leer(g, dir) {
-        Ok(v) => return Ok(Box::new(v)),
+/// Un repo abierto: su raiz (la del worktree principal, la misma desde una
+/// subcarpeta o desde un worktree de tarea) y el estado de sus tareas.
+pub struct Abierto<'a> {
+    /// Raiz del worktree principal.
+    pub raiz: PathBuf,
+    /// Sus tareas.
+    pub estado: Box<dyn Estado + 'a>,
+}
+
+/// El repo de `dir`: la rama de estado si la hay; si no, las carpetas de la
+/// 0.16 de `develop` (o `HEAD`).
+pub fn abrir<'a>(g: &'a Git, dir: &Path) -> Result<Abierto<'a>, Informe> {
+    let principal = git::localizar_principal(g, dir).map_err(|i| i.renombrado(NOMBRE))?;
+    match estado::leer(g, &principal) {
+        Ok(v) => {
+            return Ok(Abierto {
+                raiz: principal,
+                estado: Box::new(v),
+            });
+        }
         Err(i) if i.valor("motivo") == Some("sin-rama-de-estado") => {}
         Err(i) => return Err(i.renombrado(NOMBRE)),
     }
-    let principal = git::localizar_principal(g, dir).map_err(|i| i.renombrado(NOMBRE))?;
     let mut commit = None;
     for r in ["refs/heads/develop", "HEAD"] {
         commit = git::commit_de(g, &principal, NOMBRE, r)?;
@@ -128,7 +142,10 @@ pub fn abrir<'a>(g: &'a Git, dir: &Path) -> Result<Box<dyn Estado + 'a>, Informe
             ));
     };
     let vista = Vista::nueva(g, &principal, Some(c)).map_err(|i| i.renombrado(NOMBRE))?;
-    Ok(Box::new(Fuente016::nueva(vista)))
+    Ok(Abierto {
+        raiz: principal,
+        estado: Box::new(Fuente016::nueva(vista)),
+    })
 }
 
 /// Las filas de las tareas de `estado`, de `proyecto`, y cuantos
@@ -192,4 +209,27 @@ mod tests {
         );
         assert!(claves.iter().all(|r| !r.starts_with("tareas/")));
     }
+
+    /// Solo cuentan los informes de `revision/` mismo (uno en una
+    /// subcarpeta no es una ronda) y un `tarea.md` que no se lee cuenta en
+    /// `ilegibles`, sin fila.
+    #[test]
+    fn informes_en_subcarpeta_e_ilegibles() -> Result<(), Fallo> {
+        let md =
+            crate::metricas::fila::tests::md_016(&[("2026-11-01T10:00:00Z", "finish", "0.16.1")]);
+        let e = crate::estado::prueba::EnMemoria::de_rutas(&[
+            ("TASK-001/tarea.md", md),
+            ("TASK-001/revision/informe-revision-1.md", "x".to_owned()),
+            (
+                "TASK-001/revision/rondas/informe-revision-9.md",
+                "x".to_owned(),
+            ),
+            ("TASK-002/tarea.md", "no es un tarea.md".to_owned()),
+        ]);
+        let (f, ilegibles) = filas(&e, "p")?;
+        assert_eq!(f.len(), 1);
+        assert_eq!(f.first().and_then(|x| x.rondas), Some(1));
+        assert_eq!(ilegibles, 1);
+        Ok(())
+    }
 }
diff --git a/crates/tc2/src/metricas/mod.rs b/crates/tc2/src/metricas/mod.rs
index 3e6bffdb..7325a4ab 100644
--- a/crates/tc2/src/metricas/mod.rs
+++ b/crates/tc2/src/metricas/mod.rs
@@ -75,22 +75,36 @@ fn opciones(args: &[String]) -> Result<Opciones, Informe> {
     Ok(o)
 }
 
-/// El nombre del proyecto de `dir`: su carpeta.
-fn proyecto_de(dir: &Path) -> String {
-    let real = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
-    real.file_name().map_or_else(
-        || real.display().to_string(),
-        |n| n.to_string_lossy().into_owned(),
-    )
+/// La etiqueta de cada raiz de repo: el nombre de su carpeta o, si otra
+/// raiz distinta se llama igual, su ruta entera (las tareas de dos repos
+/// homonimos no se juntan en un proyecto).
+fn etiquetas(raices: &[PathBuf]) -> Vec<String> {
+    let nombre = |r: &PathBuf| {
+        r.file_name().map_or_else(
+            || r.display().to_string(),
+            |n| n.to_string_lossy().into_owned(),
+        )
+    };
+    raices
+        .iter()
+        .map(|r| {
+            let n = nombre(r);
+            if raices.iter().filter(|o| nombre(o) == n).count() > 1 {
+                r.display().to_string()
+            } else {
+                n
+            }
+        })
+        .collect()
 }
 
-/// Las filas del repo de `dir`.
-fn filas_de(g: &Git, dir: &Path) -> Result<(String, Vec<Fila>, usize), Informe> {
-    let estado = fuente::abrir(g, dir)?;
-    let proyecto = proyecto_de(dir);
-    let (filas, ilegibles) =
-        fuente::filas(estado.as_ref(), &proyecto).map_err(|f| f.informe(NOMBRE))?;
-    Ok((proyecto, filas, ilegibles))
+/// Las filas cuyo ultimo `finish` (en el tiempo) es de `hasta` o anterior;
+/// sin `finish` fechado, ninguna. Sin `hasta`, todas.
+fn hasta_el_dia(mut filas: Vec<Fila>, hasta: Option<&str>) -> Vec<Fila> {
+    if let Some(h) = hasta {
+        filas.retain(|f| f.dia_cierre.as_deref().is_some_and(|d| d <= h));
+    }
+    filas
 }
 
 /// `tc2 metricas` (sin `--json`, que quita `lib.rs`) en `dir`.
@@ -104,9 +118,10 @@ pub fn orden(args: &[String], json: bool, idioma: Idioma, dir: &Path, g: &Git) -
     } else {
         o.repos.clone()
     };
-    let mut proyectos = Vec::new();
-    let mut filas = Vec::new();
-    let mut ilegibles = 0;
+    // Un repo por raiz (canonica): dos `--repo` que son el mismo repo, o
+    // una subcarpeta suya, se leen una vez.
+    let mut abiertos: Vec<fuente::Abierto<'_>> = Vec::new();
+    let mut vistos: Vec<PathBuf> = Vec::new();
     for r in &repos {
         if !r.is_dir() {
             return Informe::nuevo(NOMBRE, Resultado::Rechazada)
@@ -116,11 +131,13 @@ pub fn orden(args: &[String], json: bool, idioma: Idioma, dir: &Path, g: &Git) -
                 )
                 .salida_en(json, idioma);
         }
-        match filas_de(g, r) {
-            Ok((p, f, n)) => {
-                proyectos.push(p);
-                filas.extend(f);
-                ilegibles += n;
+        match fuente::abrir(g, r) {
+            Ok(a) => {
+                let clave = std::fs::canonicalize(&a.raiz).unwrap_or_else(|_| a.raiz.clone());
+                if !vistos.contains(&clave) {
+                    vistos.push(clave);
+                    abiertos.push(a);
+                }
             }
             Err(i) => {
                 return i
@@ -129,9 +146,25 @@ pub fn orden(args: &[String], json: bool, idioma: Idioma, dir: &Path, g: &Git) -
             }
         }
     }
-    if let Some(h) = &o.hasta {
-        filas.retain(|f| f.dia_cierre.as_deref().is_some_and(|d| d <= h.as_str()));
+    let raices: Vec<PathBuf> = abiertos.iter().map(|a| a.raiz.clone()).collect();
+    let proyectos = etiquetas(&raices);
+    let mut filas = Vec::new();
+    let mut ilegibles = 0;
+    for ((a, p), raiz) in abiertos.iter().zip(&proyectos).zip(&raices) {
+        match fuente::filas(a.estado.as_ref(), p) {
+            Ok((f, n)) => {
+                filas.extend(f);
+                ilegibles += n;
+            }
+            Err(e) => {
+                return e
+                    .informe(NOMBRE)
+                    .con("repo", raiz.display().to_string())
+                    .salida_en(json, idioma);
+            }
+        }
     }
+    let filas = hasta_el_dia(filas, o.hasta.as_deref());
     let terminadas = filas
         .iter()
         .filter(|f| f.estado == crate::tarea::TERMINADA)
@@ -329,6 +362,50 @@ mod tests {
         Ok(())
     }
 
+    /// `--hasta`: entra la tarea cuyo ultimo `finish` es del mismo dia; no
+    /// la que lo tiene al dia siguiente (aunque el ultimo `finish` del
+    /// fichero sea anterior: cuenta el ultimo en el tiempo) ni la que no
+    /// tiene `finish` fechado. Sin `--hasta`, todas.
+    #[test]
+    fn hasta_por_el_ultimo_finish_en_el_tiempo() -> Result<(), crate::tarea::ErrorTarea> {
+        use fila::tests::doc_016;
+        let mismo_dia = doc_016(&[
+            ("2026-11-13T09:00:00Z", "plan", "0.16.0"),
+            ("2026-11-13T23:59:59Z", "finish", "0.16.0"),
+        ])?;
+        let dia_siguiente = doc_016(&[
+            ("2026-11-14T00:00:01Z", "finish", "0.16.0"),
+            ("2026-11-13T10:00:00Z", "finish", "0.16.0"),
+        ])?;
+        let sin_finish = doc_016(&[("2026-11-10T09:00:00Z", "plan", "0.16.0")])?;
+        let filas = vec![
+            fila("mismo-dia", &mismo_dia, &[]),
+            fila("dia-siguiente", &dia_siguiente, &[]),
+            fila("sin-finish", &sin_finish, &[]),
+        ];
+        let quedan = |h: Option<&str>| -> Vec<String> {
+            hasta_el_dia(filas.clone(), h)
+                .into_iter()
+                .map(|f| f.proyecto)
+                .collect()
+        };
+        assert_eq!(quedan(Some("2026-11-13")), vec!["mismo-dia"]);
+        assert_eq!(quedan(None).len(), 3);
+        Ok(())
+    }
+
+    /// Dos raices distintas con la misma carpeta se rotulan con su ruta (no
+    /// se juntan); las demas, con el nombre de la carpeta.
+    #[test]
+    fn etiquetas_de_repos_homonimos() {
+        let r = |s: &str| PathBuf::from(s);
+        assert_eq!(
+            etiquetas(&[r("C:/a/app"), r("C:/b/app"), r("C:/c/otro")]),
+            vec!["C:/a/app", "C:/b/app", "otro"]
+        );
+        assert_eq!(etiquetas(&[r("C:/a/app")]), vec!["app"]);
+    }
+
     #[test]
     fn formatos_de_celda() {
         assert_eq!(decimal(2.62), "2,62");
````

## Excluido del diff (8 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 688672ae0a33fa53f61465a6dd0740b3729a9d83..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-058a/evidencia-efecto.md                         |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-058a/planificacion/brainstorm/peticion-plan-1.md |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-058a/planificacion/plan-final.md                 |    0
 tareas/03-en-revision/TASK-058a/revision/informe-revision-1-code-quality-reviewer.md         |  112 +++++++++
 tareas/03-en-revision/TASK-058a/revision/informe-revision-1-rust-wasm-reviewer.md            |  105 ++++++++
 tareas/03-en-revision/TASK-058a/revision/peticion-revision-1-code-quality-reviewer.md        |  127 ++++++++++
 tareas/03-en-revision/TASK-058a/revision/peticion-revision-1-rust-wasm-reviewer.md           | 1317 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-058a/tarea.md                                    |   14 +-
 8 files changed, 1672 insertions(+), 3 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff 688672ae0a33fa53f61465a6dd0740b3729a9d83..HEAD -- ":(literal)crates/tc2/tests/metricas.rs"
````

````
crates/tc2/tests/metricas.rs | 35 +++++++++++++++++++++++++++++++++++
 1 file changed, 35 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Abierto` (crates/tc2/src/metricas/fuente.rs:109) ~ `abierto` (crates/tc2/src/hallazgos/mod.rs:1347), `abierto` (crates/tc2/src/hallazgos/mod.rs:2355), `abierto` (crates/tc2/src/plataforma/github.rs:383) y 4 mas
- `abrir` (crates/tc2/src/metricas/fuente.rs:118) ~ `abrir` (crates/tc2/src/confianza/mod.rs:96)
- `etiquetas` (crates/tc2/src/metricas/mod.rs:81) ~ `etiquetas` (crates/tc2/src/plan/roles.rs:223)

