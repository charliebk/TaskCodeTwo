# Peticion de revision — TASK-058c (ronda 1)

- Tarea: TASK-058c — minutos de CI repetidos por la API (parte c de TASK-058)
- Rama revisada: feature/task-058-f8-1-metricas-tiempo-por-fase-rondas-hal
- Rama base: develop
- Commit revisado (HEAD): f4b2224be3c9fd1918da3531e17a2fceb3873e0b
- Fecha: 2026-12-07
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-058c (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-058c/tarea.md
- tareas/03-en-revision/TASK-058c/planificacion/
- crates/tc2/src/i18n/catalogo/metricas.rs
- crates/tc2/src/i18n/catalogo/plataforma.rs
- crates/tc2/src/metricas/ci.rs
- crates/tc2/src/metricas/fuente.rs
- crates/tc2/src/metricas/mod.rs
- crates/tc2/src/plataforma/github.rs
- crates/tc2/src/plataforma/mod.rs
- crates/tc2/tests/metricas.rs
- crates/tc2/tests/plataforma.rs

## Commits a revisar (git log develop..HEAD)

````
f4b2224b docs(TASK-058c): autorrevision rust-wasm-reviewer
951833b5 docs(TASK-058c): autorrevision 4D con commit
e2d93bb7 feat(TASK-058c): minutos de CI repetidos via Plataforma en tc2 metricas
69f7de40 chore(TASK-058c): tarea en curso
bdb1a795 merge(TASK-058c): develop en feature/task-058-f8-1-metricas-tiempo-por-fase-rondas-hal para seguir con la parte
````

## Diff de tu dominio (9 fichero(s) de 9; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/metricas.rs b/crates/tc2/src/i18n/catalogo/metricas.rs
index 17bbbd22..b8967cdc 100644
--- a/crates/tc2/src/i18n/catalogo/metricas.rs
+++ b/crates/tc2/src/i18n/catalogo/metricas.rs
@@ -33,4 +33,16 @@ crate::i18n::textos! {
         es: "Solo terminadas, por la version del ultimo finish de ## Transiciones (sin version: nunca se deduce por fecha). Plan a finish: calendario del primer plan al ultimo finish sin pausas ni tope, mediana de las tareas con dato (n). «A la primera» y rondas medias, de las revisadas (una ronda y veredicto aprobada o verde en ronda 1). Hallazgos: suma de las tareas con tabla en todos los informes (una vez por revisor+ID); «sin tabla» aparte, no como cero. Tokens: media en M de las que tienen dato (n). «—» = sin dato.",
         en: "Finished tasks only, by the version of the last finish in ## Transiciones (no version: never inferred from the date). Plan to finish: calendar time from the first plan to the last finish without pauses or cap, median of the tasks with data (n). «First time» and mean rounds over reviewed tasks (one round and approved verdict or green in round 1). Findings: sum over tasks with a findings table in every report (once per reviewer+ID); «without table» counted separately, not as zero. Tokens: mean in M of those with data (n). «—» = no data.",
     }
+    CABECERA_CI {
+        es: "| proyecto | tarea | pr | pares (arbol, perfil) con mas de una ejecutada |",
+        en: "| project | task | pr | (tree, profile) pairs with more than one executed |",
+    }
+    CABECERA_CI_REPO {
+        es: "| proyecto | pares (arbol, perfil) con mas de una ejecutada |",
+        en: "| project | (tree, profile) pairs with more than one executed |",
+    }
+    NOTA_CI {
+        es: "CI repetidos: pares (arbol, perfil) con mas de una linea «ejecutada» en check-run verdes verificacion (app Actions) leidos por la API. No son minutos de reloj. «—» = no se leyo (sin credencial, sin PR, GitLab o fallo).",
+        en: "Repeated CI: (tree, profile) pairs with more than one «ejecutada» line in green verificacion check-runs (Actions app) read via the API. Not wall-clock minutes. «—» = not read (no credential, no PR, GitLab, or failure).",
+    }
 }
diff --git a/crates/tc2/src/i18n/catalogo/plataforma.rs b/crates/tc2/src/i18n/catalogo/plataforma.rs
index 583aad4e..aceed903 100644
--- a/crates/tc2/src/i18n/catalogo/plataforma.rs
+++ b/crates/tc2/src/i18n/catalogo/plataforma.rs
@@ -342,6 +342,10 @@ crate::i18n::textos! {
         es: "esta plataforma no publica el check revision-ia (la revision IA en CI solo existe en GitHub): no hay informe que leer",
         en: "this platform does not publish the revision-ia check (AI review in CI only exists on GitHub): there is no report to read",
     }
+    VERIFICACION_DE_RAMA_NO_SOPORTADA {
+        es: "esta plataforma no publica la linea arbol= del check verificacion en la API (en GitLab vive en el artefacto y nadie la lee): no hay minutos de CI repetidos que medir",
+        en: "this platform does not expose the arbol= line of the verificacion check via the API (on GitLab it lives in the artifact and nobody reads it): there are no repeated CI minutes to measure",
+    }
     REVISION_SIN_CHECK {
         es: "el PR {pr} aun no tiene terminado el check revision-ia de la App {origen} en {sha}: espera a que acabe el workflow revision-ia y vuelve a lanzar tc2 review",
         en: "PR {pr} does not yet have a finished revision-ia check from App {origen} on {sha}: wait for the revision-ia workflow to finish and run tc2 review again",
diff --git a/crates/tc2/src/metricas/ci.rs b/crates/tc2/src/metricas/ci.rs
new file mode 100644
index 00000000..f5a21e29
--- /dev/null
+++ b/crates/tc2/src/metricas/ci.rs
@@ -0,0 +1,142 @@
+//! Minutos de CI «repetidos» (F8-1 parte c, TASK-058c): pares
+//! `(arbol, perfil)` con mas de una linea `ejecutada` en el resumen del
+//! check `verificacion` (F5-2). No son minutos de reloj: la linea no lleva
+//! duracion. La cifra 15 de 44 de TASK-403 sale de ficheros locales de
+//! ToolsaWeb y no se reproduce por la API ([`NOTA_TASK_403`]).
+
+use std::collections::HashMap;
+
+/// Nota fija (texto y JSON): la cifra de TASK-403 no es medible por la API.
+pub const NOTA_TASK_403: &str = "la cifra 15 de 44 de TASK-403 (ToolsaWeb) sale de \
+.estado/verificar-selectiva.txt y .estado/verificar-completa.txt; la linea \
+arbol= del check verificacion no lleva duracion y no se reproduce por la API";
+
+/// Una linea F5-2 parseada (`arbol` y `perfil`); el resto de campos no
+/// entran en el conteo.
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub struct Linea {
+    pub arbol: String,
+    pub perfil: String,
+    /// Solo `ejecutada` suma; `reutilizada de <sha>` no.
+    pub ejecutada: bool,
+}
+
+/// Parsea una linea `arbol=… perfil=… … ejecutada|reutilizada de …`.
+/// Otras lineas del resumen (p. ej. `perfiles=`) dan `None`.
+pub fn parsear_linea(texto: &str) -> Option<Linea> {
+    let t = texto.trim();
+    if !t.starts_with("arbol=") {
+        return None;
+    }
+    let mut arbol = None;
+    let mut perfil = None;
+    let mut ejecutada = None;
+    let mut resto = t;
+    // Campos clave=valor hasta el estado, que no lleva `=`.
+    while let Some(eq) = resto.find('=') {
+        let clave = &resto[..eq];
+        let despues = &resto[eq + 1..];
+        let (valor, siguiente) = match despues.find(' ') {
+            Some(i) => (&despues[..i], &despues[i + 1..]),
+            None => (despues, ""),
+        };
+        match clave {
+            "arbol" => arbol = Some(valor.to_owned()),
+            "perfil" => perfil = Some(valor.to_owned()),
+            _ => {}
+        }
+        resto = siguiente;
+        if resto.is_empty() {
+            break;
+        }
+        // El estado no es clave=valor.
+        if !resto.contains('=') {
+            ejecutada = if resto == "ejecutada" || resto.starts_with("ejecutada ") {
+                Some(true)
+            } else if resto.starts_with("reutilizada") {
+                Some(false)
+            } else {
+                None
+            };
+            break;
+        }
+    }
+    Some(Linea {
+        arbol: arbol?,
+        perfil: perfil?,
+        ejecutada: ejecutada?,
+    })
+}
+
+/// Cuantas lineas `arbol=` hay en un resumen de check (una por linea).
+pub fn lineas_de_resumen(resumen: &str) -> Vec<Linea> {
+    resumen.lines().filter_map(parsear_linea).collect()
+}
+
+/// Numero de pares `(arbol, perfil)` con mas de una `ejecutada` en el saco.
+pub fn repetidas(lineas: &[Linea]) -> u64 {
+    let mut por_par: HashMap<(&str, &str), u64> = HashMap::new();
+    for l in lineas {
+        if l.ejecutada {
+            *por_par
+                .entry((l.arbol.as_str(), l.perfil.as_str()))
+                .or_default() += 1;
+        }
+    }
+    por_par.values().filter(|&&n| n > 1).count() as u64
+}
+
+#[cfg(test)]
+#[allow(clippy::unwrap_used)]
+mod tests {
+    use super::*;
+
+    fn ej(arbol: &str, perfil: &str, ejecutada: bool) -> Linea {
+        Linea {
+            arbol: arbol.into(),
+            perfil: perfil.into(),
+            ejecutada,
+        }
+    }
+
+    /// Criterio 1: dos `ejecutada` del mismo par → 1; con `reutilizada`, 0.
+    #[test]
+    fn repetidas_si_el_par_tiene_dos_ejecutadas() {
+        let dos = [ej("aaa", "rapida", true), ej("aaa", "rapida", true)];
+        assert_eq!(repetidas(&dos), 1);
+        let mezcla = [ej("aaa", "rapida", true), ej("aaa", "rapida", false)];
+        assert_eq!(repetidas(&mezcla), 0);
+        let texto = "arbol=aaa perfil=rapida runner=r clave=k local=h origen=deadbeef ejecutada\n\
+             arbol=aaa perfil=rapida runner=r clave=k local=h origen=cafebabe reutilizada de deadbeef\n";
+        let l = lineas_de_resumen(texto);
+        assert_eq!(l.len(), 2);
+        assert!(l[0].ejecutada);
+        assert!(!l[1].ejecutada);
+        assert_eq!(repetidas(&l), 0);
+    }
+
+    /// Criterio 1: una ejecutada por PR no es repeticion; juntas en el repo, si.
+    #[test]
+    fn el_repo_no_suma_las_tareas() {
+        let pr1 = [ej("aaa", "rapida", true)];
+        let pr2 = [ej("aaa", "rapida", true)];
+        assert_eq!(repetidas(&pr1), 0);
+        assert_eq!(repetidas(&pr2), 0);
+        let mut repo = pr1.to_vec();
+        repo.extend_from_slice(&pr2);
+        assert_eq!(repetidas(&repo), 1);
+    }
+
+    #[test]
+    fn parsear_ignora_otras_lineas() {
+        assert!(parsear_linea("perfiles=rapida,completa").is_none());
+        assert!(parsear_linea("").is_none());
+        let l = parsear_linea(
+            "  arbol=abc perfil=completa runner=ubuntu clave=1 local=2 origen=abc ejecutada  ",
+        )
+        .unwrap();
+        assert_eq!(l.arbol, "abc");
+        assert_eq!(l.perfil, "completa");
+        assert!(l.ejecutada);
+    }
+}
diff --git a/crates/tc2/src/metricas/fuente.rs b/crates/tc2/src/metricas/fuente.rs
index bec562bb..403e3617 100644
--- a/crates/tc2/src/metricas/fuente.rs
+++ b/crates/tc2/src/metricas/fuente.rs
@@ -148,12 +148,25 @@ pub fn abrir<'a>(g: &'a Git, dir: &Path) -> Result<Abierto<'a>, Informe> {
     })
 }
 
-/// Las filas de las tareas de `estado`, de `proyecto`, y cuantos
-/// `tarea.md` no se pudieron leer.
-pub fn filas(estado: &dyn Estado, proyecto: &str) -> Result<(Vec<Fila>, usize), Fallo> {
+/// La rama declarada en el frontmatter (`None` si falta o esta vacia).
+fn rama_de(doc: &crate::tarea::Documento) -> Option<String> {
+    match doc {
+        crate::tarea::Documento::Formato1(t, _) => (!t.rama.is_empty()).then(|| t.rama.clone()),
+        crate::tarea::Documento::Formato2(t, _) => t.rama.clone().filter(|r| !r.is_empty()),
+    }
+}
+
+/// Filas, rama de cada una (paralela a las filas; no entra en [`Fila`]) e
+/// ilegibles.
+pub type FilasConRama = (Vec<Fila>, Vec<Option<String>>, usize);
+
+/// Las filas de las tareas de `estado`, de `proyecto`, la rama de cada una
+/// y cuantos `tarea.md` no se pudieron leer.
+pub fn filas(estado: &dyn Estado, proyecto: &str) -> Result<FilasConRama, Fallo> {
     let rutas = estado.rutas();
     let leidas = estado::tareas(estado, &rutas)?;
     let mut filas = Vec::new();
+    let mut ramas = Vec::new();
     let mut ilegibles = 0;
     for (ruta, doc) in &leidas {
         let Ok(doc) = doc else {
@@ -167,9 +180,10 @@ pub fn filas(estado: &dyn Estado, proyecto: &str) -> Result<(Vec<Fila>, usize),
         let nombres: Vec<&str> = archivos.iter().map(String::as_str).collect();
         let leidos = estado.leer_varios(&rutas_rev)?;
         let f = fila(proyecto, doc, &nombres);
+        ramas.push(rama_de(doc));
         filas.push(con_hallazgos(f, doc, &nombres, &leidos));
     }
-    Ok((filas, ilegibles))
+    Ok((filas, ramas, ilegibles))
 }
 
 /// Los nombres de los ficheros de `<carpeta>/revision/` (sin subcarpetas).
@@ -248,8 +262,9 @@ mod tests {
             ),
             ("TASK-002/tarea.md", "no es un tarea.md".to_owned()),
         ]);
-        let (f, ilegibles) = filas(&e, "p")?;
+        let (f, ramas, ilegibles) = filas(&e, "p")?;
         assert_eq!(f.len(), 1);
+        assert_eq!(ramas.len(), 1);
         assert_eq!(f.first().and_then(|x| x.rondas), Some(1));
         assert_eq!(ilegibles, 1);
         Ok(())
@@ -273,7 +288,7 @@ mod tests {
             ("TASK-001/tarea.md", t.to_owned()),
             ("TASK-001/revision/revision-ia-aaaaaaaaaaaa.json", json),
         ]);
-        let (f, _) = filas(&e, "p")?;
+        let (f, _, _) = filas(&e, "p")?;
         assert_eq!(f.len(), 1);
         assert_eq!(f[0].rondas, Some(1));
         assert!(f[0].a_la_primera);
diff --git a/crates/tc2/src/metricas/mod.rs b/crates/tc2/src/metricas/mod.rs
index ce6849af..08b24699 100644
--- a/crates/tc2/src/metricas/mod.rs
+++ b/crates/tc2/src/metricas/mod.rs
@@ -1,22 +1,23 @@
 //! Metricas de las tareas (F8-1): tiempo por fase, rondas, hallazgos,
-//! «a la primera» y tokens por tarea y por version de cierre (TASK-058a/b),
-//! con las cifras de la medicion de la 0.16
+//! «a la primera», tokens y CI repetidos por tarea y por version de cierre
+//! (TASK-058a/b/c), con las cifras de la medicion de la 0.16
 //! (`docs/auditoria/EFECTO-016-2026-11-13.md`).
 //!
 //! - [`fila`](mod@fila): la fila de una tarea, pura.
 //! - [`agregado`]: [`por_version`], puro.
 //! - [`fuente`]: de donde se leen las tareas (la rama de estado o, sin ella,
 //!   las carpetas de la 0.16 de `develop`).
+//! - [`ci`]: pares `(arbol, perfil)` con mas de una `ejecutada` (F5-2).
 //! - `tc2 metricas [--json] [--por-version] [--hasta AAAA-MM-DD] [--repo
 //!   DIR]...`: la linea `metricas ok proyectos=... tareas=N terminadas=M
 //!   ilegibles=K` y, detras, la tabla por tarea o, con `--por-version`, la
-//!   de cada proyecto y version. `--hasta` deja las tareas cuyo ultimo
-//!   `finish` es de ese dia o anterior (una sin `finish` fechado no entra).
-//!   Con `--json`, la linea en JSON con `filas` o `por_version` al lado.
-//!
-//! Los minutos de CI repetidos (parte c, TASK-058c) no estan aqui todavia.
+//!   de cada proyecto y version, mas la tabla de CI y la nota de TASK-403.
+//!   `--hasta` deja las tareas cuyo ultimo `finish` es de ese dia o anterior
+//!   (una sin `finish` fechado no entra). Con `--json`, la linea en JSON con
+//!   `filas` o `por_version` y el hermano `ci`.
 
 pub mod agregado;
+pub mod ci;
 pub mod fila;
 pub mod fuente;
 pub mod hallazgos;
@@ -31,8 +32,10 @@ use crate::contrato::{Informe, Resultado, valor_de};
 use crate::git::Git;
 use crate::i18n::catalogo::metricas as txt;
 use crate::i18n::{Idioma, Mensaje};
+use crate::plataforma::{Paso, Personas, Plataforma, Rol};
 
 pub use agregado::{CifraTokens, GrupoVersion, por_version};
+pub use ci::{Linea, NOTA_TASK_403, lineas_de_resumen, parsear_linea, repetidas};
 pub use fila::{FASES_TOKENS, Fila, con_hallazgos, fila};
 pub use hallazgos::{
     Informe016, ResumenHallazgos, SEVERIDADES, VeredictoInforme, aprobada_a_la_primera_016,
@@ -41,6 +44,22 @@ pub use hallazgos::{
 };
 pub use presupuesto::{Dictamen, SIN_FUENTE, dictamen, motivo_sin_fuente};
 
+/// Una tarea en la tabla de CI: `None` en `repetidas` es «no se leyo» (`—`).
+#[derive(Debug, Clone, PartialEq, Eq)]
+struct CiTarea {
+    proyecto: String,
+    id: String,
+    pr: Option<u64>,
+    repetidas: Option<u64>,
+}
+
+/// Agregado por repo (no es la suma de las tareas).
+#[derive(Debug, Clone, PartialEq, Eq)]
+struct CiRepo {
+    proyecto: String,
+    repetidas: Option<u64>,
+}
+
 /// Nombre de la orden.
 pub const NOMBRE: &str = "metricas";
 
@@ -106,15 +125,6 @@ fn etiquetas(raices: &[PathBuf]) -> Vec<String> {
         .collect()
 }
 
-/// Las filas cuyo ultimo `finish` (en el tiempo) es de `hasta` o anterior;
-/// sin `finish` fechado, ninguna. Sin `hasta`, todas.
-fn hasta_el_dia(mut filas: Vec<Fila>, hasta: Option<&str>) -> Vec<Fila> {
-    if let Some(h) = hasta {
-        filas.retain(|f| f.dia_cierre.as_deref().is_some_and(|d| d <= h));
-    }
-    filas
-}
-
 /// `tc2 metricas` (sin `--json`, que quita `lib.rs`) en `dir`.
 pub fn orden(args: &[String], json: bool, idioma: Idioma, dir: &Path, g: &Git) -> Salida {
     let o = match opciones(args) {
@@ -157,11 +167,13 @@ pub fn orden(args: &[String], json: bool, idioma: Idioma, dir: &Path, g: &Git) -
     let raices: Vec<PathBuf> = abiertos.iter().map(|a| a.raiz.clone()).collect();
     let proyectos = etiquetas(&raices);
     let mut filas = Vec::new();
+    let mut ramas = Vec::new();
     let mut ilegibles = 0;
     for ((a, p), raiz) in abiertos.iter().zip(&proyectos).zip(&raices) {
         match fuente::filas(a.estado.as_ref(), p) {
-            Ok((f, n)) => {
+            Ok((f, r, n)) => {
                 filas.extend(f);
+                ramas.extend(r);
                 ilegibles += n;
             }
             Err(e) => {
@@ -172,16 +184,21 @@ pub fn orden(args: &[String], json: bool, idioma: Idioma, dir: &Path, g: &Git) -
             }
         }
     }
-    let filas = hasta_el_dia(filas, o.hasta.as_deref());
+    // `hasta` filtra filas; las ramas van en paralelo hasta aqui.
+    let (filas, ramas) = hasta_con_ramas(filas, ramas, o.hasta.as_deref());
     let terminadas = filas
         .iter()
         .filter(|f| f.estado == crate::tarea::TERMINADA)
         .count();
-    let i = Informe::nuevo(NOMBRE, Resultado::Ok)
+    let (ci_tareas, ci_repos, sin_leer) = ci_de_filas(&filas, &ramas, &raices, &proyectos, g);
+    let mut i = Informe::nuevo(NOMBRE, Resultado::Ok)
         .con_lista("proyectos", proyectos.clone())
         .con("tareas", filas.len().to_string())
         .con("terminadas", terminadas.to_string())
         .con("ilegibles", ilegibles.to_string());
+    if !sin_leer.is_empty() {
+        i = i.con_lista("ci-sin-leer", sin_leer);
+    }
     let grupos: Vec<(String, Vec<GrupoVersion>)> = if o.por_version {
         proyectos
             .iter()
@@ -193,6 +210,7 @@ pub fn orden(args: &[String], json: bool, idioma: Idioma, dir: &Path, g: &Git) -
     } else {
         Vec::new()
     };
+    let ci_json = ci_json(&ci_tareas, &ci_repos);
     if json {
         let datos = if o.por_version {
             (
@@ -202,7 +220,7 @@ pub fn orden(args: &[String], json: bool, idioma: Idioma, dir: &Path, g: &Git) -
         } else {
             ("filas", Value::Array(filas.iter().map(fila_json).collect()))
         };
-        return con_datos(&i, idioma, datos);
+        return con_datos_y_ci(&i, idioma, datos, ci_json);
     }
     let mut s = i.salida_en(false, idioma);
     let tabla = if o.por_version {
@@ -211,19 +229,218 @@ pub fn orden(args: &[String], json: bool, idioma: Idioma, dir: &Path, g: &Git) -
         tabla_filas(&filas, idioma)
     };
     s.stdout.push_str(&tabla);
+    s.stdout.push_str(&tabla_ci(&ci_tareas, &ci_repos, idioma));
     s
 }
 
-/// La linea en JSON con `datos` como una clave mas de la raiz.
-fn con_datos(i: &Informe, idioma: Idioma, (clave, datos): (&str, Value)) -> Salida {
+/// Filtra por `--hasta` manteniendo las ramas alineadas con las filas.
+fn hasta_con_ramas(
+    filas: Vec<Fila>,
+    ramas: Vec<Option<String>>,
+    hasta: Option<&str>,
+) -> (Vec<Fila>, Vec<Option<String>>) {
+    let Some(h) = hasta else {
+        return (filas, ramas);
+    };
+    let mut f2 = Vec::new();
+    let mut r2 = Vec::new();
+    for (f, r) in filas.into_iter().zip(ramas) {
+        if f.dia_cierre.as_deref().is_some_and(|d| d <= h) {
+            f2.push(f);
+            r2.push(r);
+        }
+    }
+    (f2, r2)
+}
+
+/// Lee CI por tarea y por repo via el puerto; un fallo no tumba la tabla local.
+fn ci_de_filas(
+    filas: &[Fila],
+    ramas: &[Option<String>],
+    raices: &[PathBuf],
+    proyectos: &[String],
+    g: &Git,
+) -> (Vec<CiTarea>, Vec<CiRepo>, Vec<String>) {
+    let mut por_proyecto: Vec<(String, PathBuf)> = proyectos
+        .iter()
+        .cloned()
+        .zip(raices.iter().cloned())
+        .collect();
+    por_proyecto.sort_by(|a, b| a.0.cmp(&b.0));
+    por_proyecto.dedup_by(|a, b| a.0 == b.0);
+
+    let mut ci_tareas = Vec::new();
+    let mut ci_repos = Vec::new();
+    let mut sin_leer = Vec::new();
+    let vacias = Personas::nuevas([]);
+
+    for (proyecto, raiz) in &por_proyecto {
+        let indices: Vec<usize> = filas
+            .iter()
+            .enumerate()
+            .filter(|(_, f)| &f.proyecto == proyecto)
+            .map(|(i, _)| i)
+            .collect();
+
+        let conectar = crate::identidad::conectar_produccion(g, raiz);
+        let conectada = match conectar(&vacias) {
+            Ok(c) => c,
+            Err(_) => {
+                // Sin token / sin origin: todas `—`, la nota sigue.
+                for &i in &indices {
+                    ci_tareas.push(CiTarea {
+                        proyecto: proyecto.clone(),
+                        id: filas[i].id.clone(),
+                        pr: None,
+                        repetidas: None,
+                    });
+                }
+                ci_repos.push(CiRepo {
+                    proyecto: proyecto.clone(),
+                    repetidas: None,
+                });
+                continue;
+            }
+        };
+
+        let mut lineas_repo: Vec<ci::Linea> = Vec::new();
+        let mut intentos = 0usize;
+        let mut fallos = 0usize;
+
+        for &i in &indices {
+            let rama = ramas[i].as_deref();
+            let (pr, repetidas_t, lineas) =
+                match leer_ci_tarea(conectada.plataforma.as_ref(), conectada.rol, rama) {
+                    Ok(v) => {
+                        if rama.is_some() {
+                            intentos += 1;
+                        }
+                        v
+                    }
+                    Err(_) => {
+                        fallos += 1;
+                        intentos += 1;
+                        (None, None, Vec::new())
+                    }
+                };
+            lineas_repo.extend(lineas);
+            ci_tareas.push(CiTarea {
+                proyecto: proyecto.clone(),
+                id: filas[i].id.clone(),
+                pr,
+                repetidas: repetidas_t,
+            });
+        }
+
+        if intentos > 0 && fallos == intentos {
+            sin_leer.push(proyecto.clone());
+            for t in ci_tareas.iter_mut().filter(|t| &t.proyecto == proyecto) {
+                t.repetidas = None;
+                t.pr = None;
+            }
+            ci_repos.push(CiRepo {
+                proyecto: proyecto.clone(),
+                repetidas: None,
+            });
+        } else if intentos > fallos {
+            ci_repos.push(CiRepo {
+                proyecto: proyecto.clone(),
+                repetidas: Some(repetidas(&lineas_repo)),
+            });
+        } else {
+            ci_repos.push(CiRepo {
+                proyecto: proyecto.clone(),
+                repetidas: None,
+            });
+        }
+    }
+
+    (ci_tareas, ci_repos, sin_leer)
+}
+
+/// Una tarea: sin rama → no leido; sin PR → no leido; con PR → conteo.
+fn leer_ci_tarea(
+    p: &dyn Plataforma,
+    rol: Rol,
+    rama: Option<&str>,
+) -> Paso<(Option<u64>, Option<u64>, Vec<ci::Linea>)> {
+    let Some(rama) = rama else {
+        return Ok((None, None, Vec::new()));
+    };
+    match p.verificacion_de_rama(rol, rama)? {
+        None => Ok((None, None, Vec::new())),
+        Some((pr, resumenes)) => {
+            let mut lineas = Vec::new();
+            for s in &resumenes {
+                lineas.extend(lineas_de_resumen(s));
+            }
+            let n = repetidas(&lineas);
+            Ok((Some(pr), Some(n), lineas))
+        }
+    }
+}
+
+fn ci_json(tareas: &[CiTarea], repos: &[CiRepo]) -> Value {
+    json!({
+        "por_tarea": tareas.iter().map(|t| json!({
+            "proyecto": t.proyecto,
+            "id": t.id,
+            "pr": t.pr,
+            "repetidas": t.repetidas,
+        })).collect::<Vec<_>>(),
+        "por_repo": repos.iter().map(|r| json!({
+            "proyecto": r.proyecto,
+            "repetidas": r.repetidas,
+        })).collect::<Vec<_>>(),
+        "nota_task_403": NOTA_TASK_403,
+    })
+}
+
+/// La linea en JSON con `datos` y el hermano `ci`.
+fn con_datos_y_ci(i: &Informe, idioma: Idioma, (clave, datos): (&str, Value), ci: Value) -> Salida {
     let mut s = i.salida_en(true, idioma);
     if let Ok(Value::Object(mut raiz)) = serde_json::from_str::<Value>(&i.json_en(idioma)) {
         raiz.insert(clave.to_owned(), datos);
+        raiz.insert("ci".to_owned(), ci);
         s.stdout = format!("{}\n", Value::Object(raiz));
     }
     s
 }
 
+fn tabla_ci(tareas: &[CiTarea], repos: &[CiRepo], idioma: Idioma) -> String {
+    let mut t = format!(
+        "\n{}\n|{}\n",
+        Mensaje::nuevo(&txt::CABECERA_CI).texto(idioma),
+        "---|".repeat(4)
+    );
+    for x in tareas {
+        t.push_str(&format!(
+            "| {} | {} | {} | {} |\n",
+            x.proyecto,
+            x.id,
+            celda(x.pr, |n| n.to_string()),
+            celda(x.repetidas, |n| n.to_string()),
+        ));
+    }
+    t.push_str(&format!(
+        "{}\n|{}\n",
+        Mensaje::nuevo(&txt::CABECERA_CI_REPO).texto(idioma),
+        "---|".repeat(2)
+    ));
+    for r in repos {
+        t.push_str(&format!(
+            "| {} | {} |\n",
+            r.proyecto,
+            celda(r.repetidas, |n| n.to_string()),
+        ));
+    }
+    t.push_str(&Mensaje::nuevo(&txt::NOTA_CI).texto(idioma));
+    t.push('\n');
+    t.push_str(NOTA_TASK_403);
+    t.push('\n');
+    t
+}
+
 fn severidad_json(c: [u32; 4]) -> Value {
     Value::Object(
         SEVERIDADES
@@ -455,7 +672,9 @@ mod tests {
             fila("sin-finish", &sin_finish, &[]),
         ];
         let quedan = |h: Option<&str>| -> Vec<String> {
-            hasta_el_dia(filas.clone(), h)
+            let n = filas.len();
+            hasta_con_ramas(filas.clone(), vec![None; n], h)
+                .0
                 .into_iter()
                 .map(|f| f.proyecto)
                 .collect()
diff --git a/crates/tc2/src/plataforma/github.rs b/crates/tc2/src/plataforma/github.rs
index 9d7ca51a..0f68a892 100644
--- a/crates/tc2/src/plataforma/github.rs
+++ b/crates/tc2/src/plataforma/github.rs
@@ -25,7 +25,7 @@ use super::puertas::{self, EstadoCheck, Lecturas, Origenes, Puerta};
 use super::{
     Creada, EstadoPuerta, FalloLectura, Firma, LEER_REVISION, ModeloPuertas, Paso, Personas,
     PlanObservado, Plataforma, PrAbierto, Proveedor, PuertasLeidas, ReglasLeidas,
-    RevisionPublicada, Usuario, aplicar_en_lote,
+    RevisionPublicada, Usuario, VERIFICACION_DE_RAMA, aplicar_en_lote,
 };
 use crate::contrato::{Informe, Resultado, corto};
 use crate::git::es_sha;
@@ -60,7 +60,14 @@ enum Endpoint<'a> {
     Usuario,
     Repo,
     Pr(u64),
-    PrsAbiertos { cabeza: &'a str, base: &'a str },
+    PrsAbiertos {
+        cabeza: &'a str,
+        base: &'a str,
+    },
+    /// PRs de `cabeza` en cualquier estado (abierto o cerrado), mas reciente primero.
+    PrsDeCabeza {
+        cabeza: &'a str,
+    },
     TodosLosPrsAbiertos,
     CrearPr,
     Merge(u64),
@@ -71,6 +78,7 @@ enum Endpoint<'a> {
     CheckRunsDeRama(&'a str),
     Anotaciones(u64),
     Reviews(u64),
+    CommitsDelPr(u64),
     PermisosWorkflow,
     Commit(&'a str),
 }
@@ -90,6 +98,13 @@ impl Endpoint<'_> {
                     codificar(base)
                 ),
             ),
+            Self::PrsDeCabeza { cabeza } => (
+                Metodo::Get,
+                format!(
+                    "{r}/pulls?head={}&state=all&per_page=100",
+                    codificar(cabeza)
+                ),
+            ),
             Self::TodosLosPrsAbiertos => {
                 (Metodo::Get, format!("{r}/pulls?state=open&per_page=100"))
             }
@@ -111,12 +126,19 @@ impl Endpoint<'_> {
                 format!("{r}/check-runs/{id}/annotations?per_page=100"),
             ),
             Self::Reviews(n) => (Metodo::Get, format!("{r}/pulls/{n}/reviews?per_page=100")),
+            Self::CommitsDelPr(n) => (Metodo::Get, format!("{r}/pulls/{n}/commits?per_page=100")),
             Self::PermisosWorkflow => (Metodo::Get, format!("{r}/actions/permissions/workflow")),
             Self::Commit(sha) => (Metodo::Get, format!("{r}/commits/{sha}")),
         }
     }
 }
 
+#[derive(Deserialize)]
+struct CommitDePrApi {
+    #[serde(default)]
+    sha: String,
+}
+
 #[derive(Deserialize)]
 struct UsuarioApi {
     #[serde(default)]
@@ -702,6 +724,58 @@ impl Plataforma for GitHub {
         })
     }
 
+    fn verificacion_de_rama(&self, rol: Rol, rama: &str) -> Paso<Option<(u64, Vec<String>)>> {
+        let op = VERIFICACION_DE_RAMA;
+        sin_revisor(op, rol)?;
+        if !rama_valida(rama) {
+            return Err(self.con.invalida_por(op, &t::RAMA_NO_VALIDA));
+        }
+        let permiso = &t::PERMISO_PR_Y_CHECKS;
+        let cabeza = format!("{}:{rama}", self.dueno());
+        let (_, ruta) = self.ep(&Endpoint::PrsDeCabeza { cabeza: &cabeza });
+        let prs: Vec<PrListaApi> = self
+            .con
+            .leer_paginas(op, rol, permiso, ruta, |c| self.con.parsear(op, c))?;
+        // El mas reciente del propio repo (API: created desc).
+        let Some(pr) = prs
+            .into_iter()
+            .find(|p| matches!((&p.head.repo, &p.base.repo), (Some(h), Some(b)) if h.id == b.id))
+        else {
+            return Ok(None);
+        };
+        let (_, ruta) = self.ep(&Endpoint::CommitsDelPr(pr.number));
+        let commits: Vec<CommitDePrApi> = self
+            .con
+            .leer_paginas(op, rol, permiso, ruta, |c| self.con.parsear(op, c))?;
+        let mut resumenes = Vec::new();
+        for c in &commits {
+            if !es_sha(&c.sha) {
+                return Err(self.con.invalida_por(op, &t::SHA_DE_PR_ABIERTO));
+            }
+            let (_, ruta) = self.ep(&Endpoint::CheckRuns(&c.sha));
+            let runs: Vec<ronda::CheckRun> =
+                self.con.leer_paginas(op, rol, permiso, ruta, |cuerpo| {
+                    self.con
+                        .parsear::<CheckRunsRevision>(op, cuerpo)
+                        .map(|x| x.check_runs)
+                })?;
+            for run in runs {
+                let app = run.app.as_ref().map(|a| a.id);
+                if run.name != "verificacion"
+                    || app != Some(puertas::ID_ACTIONS)
+                    || run.status != "completed"
+                    || run.conclusion.as_deref() != Some("success")
+                {
+                    continue;
+                }
+                if let Some(s) = run.output.and_then(|o| o.summary) {
+                    resumenes.push(s);
+                }
+            }
+        }
+        Ok(Some((pr.number, resumenes)))
+    }
+
     fn merge_pr(&self, pr: u64, sha: &str) -> Informe {
         if let Err(i) = entrada_merge(sha, || self.exigir_persona(MERGE_PR)) {
             return i;
diff --git a/crates/tc2/src/plataforma/mod.rs b/crates/tc2/src/plataforma/mod.rs
index 9d0229e2..4eef3265 100644
--- a/crates/tc2/src/plataforma/mod.rs
+++ b/crates/tc2/src/plataforma/mod.rs
@@ -281,6 +281,9 @@ pub enum PlanObservado {
 /// Nombre de la operacion `leer-revision` (adenda F6-5 a F1-4 y F1-13).
 pub const LEER_REVISION: &str = "leer-revision";
 
+/// Nombre de la operacion `verificacion-de-rama` (F8-1 parte c, TASK-058c).
+pub const VERIFICACION_DE_RAMA: &str = "verificacion-de-rama";
+
 /// Lo que `leer-revision` lee del check `revision-ia` terminado (F6-5): la
 /// conclusion, el titulo y el resumen del check, y los aceptados de sus
 /// anotaciones (`raw_details`).
@@ -457,6 +460,20 @@ pub trait Plataforma {
         )
     }
 
+    /// `verificacion-de-rama` (agente o persona; F8-1 parte c): el numero del
+    /// PR mas reciente de `rama` en el propio repo (`state=all`) y los
+    /// resumenes de los check-run verdes `verificacion` de Actions en sus
+    /// commits. Sin PR, `Ok(None)`. Por defecto (GitLab, donde la linea vive
+    /// en un artefacto que nadie lee), `rechazada motivo=no-soportada`.
+    fn verificacion_de_rama(&self, rol: Rol, rama: &str) -> Paso<Option<(u64, Vec<String>)>> {
+        let _ = (rol, rama);
+        Err(
+            Informe::nuevo(VERIFICACION_DE_RAMA, crate::contrato::Resultado::Rechazada)
+                .con("motivo", "no-soportada")
+                .diagnostico(&crate::i18n::catalogo::plataforma::VERIFICACION_DE_RAMA_NO_SOPORTADA),
+        )
+    }
+
     /// `estado-puertas` (agente o persona): checks con su origen,
     /// aprobaciones de personas y rama al dia.
     fn estado_puertas(&self, rol: Rol, pr: u64, modelo: &ModeloPuertas) -> Informe;
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-058c/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-058c/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-058c/tarea.md                                    | 20 +++++++++++++++++---
 3 files changed, 17 insertions(+), 3 deletions(-)
````

## Tests del diff (2 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/metricas.rs" ":(literal)crates/tc2/tests/plataforma.rs"
````

````
crates/tc2/tests/metricas.rs   | 18 ++++++++++++++++++
 crates/tc2/tests/plataforma.rs | 91 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 2 files changed, 109 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Linea` (crates/tc2/src/metricas/ci.rs:17) ~ `linea` (crates/tc2/src/auto/mod.rs:110), `linea` (crates/tc2/src/contrato.rs:153), `linea` (crates/tc2/src/desinstalar/mod.rs:214) y 19 mas
- `rama_de` (crates/tc2/src/metricas/fuente.rs:152) ~ `rama_de` (crates/tc2/src/alta.rs:707), `ramas_de` (crates/tc2/tests/init.rs:677)
- `filas` (crates/tc2/src/metricas/fuente.rs:165) ~ `filas` (crates/tc2/src/seleccion/tabla.rs:126), `filas` (crates/tc2/src/tablero.rs:120), `filas` (crates/tc2/tests/comun/toolsaweb.rs:24)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `verificacion_de_rama` (crates/tc2/src/plataforma/github.rs:727) ~ `verificacion_de_rama` (crates/tc2/src/plataforma/mod.rs:468)

