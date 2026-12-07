# Peticion de revision — TASK-058b (ronda 1)

- Tarea: TASK-058b — hallazgos por severidad y «a la primera» (parte b de TASK-058)
- Rama revisada: feature/task-058-f8-1-metricas-tiempo-por-fase-rondas-hal
- Rama base: develop
- Commit revisado (HEAD): 4e40c6fe53bd4e5e9982a54a6d7436ec685c3558
- Fecha: 2026-12-07
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-058b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-058b/tarea.md
- tareas/03-en-revision/TASK-058b/planificacion/
- crates/tc2/src/i18n/catalogo/metricas.rs
- crates/tc2/src/lote/informe.rs
- crates/tc2/src/metricas/agregado.rs
- crates/tc2/src/metricas/fila.rs
- crates/tc2/src/metricas/fuente.rs
- crates/tc2/src/metricas/hallazgos.rs
- crates/tc2/src/metricas/mod.rs
- crates/tc2/tests/metricas.rs

## Commits a revisar (git log develop..HEAD)

````
4e40c6fe fix(TASK-058b): clippy en metricas hallazgos
d046bb14 style(TASK-058b): cargo fmt
07e62a08 docs(TASK-058b): autorrevision 4D con commit
df19850c feat(TASK-058b): hallazgos por severidad y a la primera en tc2 metricas
b03dbc31 chore(TASK-058b): tarea en curso
4b3047cf merge(TASK-058b): develop en feature/task-058-f8-1-metricas-tiempo-por-fase-rondas-hal para seguir con la parte
````

## Diff de tu dominio (8 fichero(s) de 8; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/metricas.rs b/crates/tc2/src/i18n/catalogo/metricas.rs
index df45530e..17bbbd22 100644
--- a/crates/tc2/src/i18n/catalogo/metricas.rs
+++ b/crates/tc2/src/i18n/catalogo/metricas.rs
@@ -14,19 +14,23 @@ crate::i18n::textos! {
         en: "{repo} has neither develop nor HEAD with commits: there are no tasks to measure",
     }
     CABECERA_FILAS {
-        es: "| proyecto | tarea | estado | version | plan a finish (min) | diseno | curso | revision | rondas | tokens diseno | tokens impl. | tokens revision |",
-        en: "| project | task | state | version | plan to finish (min) | design | in progress | review | rounds | design tokens | impl. tokens | review tokens |",
+        es: "| proyecto | tarea | estado | version | plan a finish (min) | diseno | curso | revision | rondas | a la primera | hallazgos (C/I/M) | tokens diseno | tokens impl. | tokens revision |",
+        en: "| project | task | state | version | plan to finish (min) | design | in progress | review | rounds | first time | findings (C/I/M) | design tokens | impl. tokens | review tokens |",
     }
     CABECERA_VERSIONES {
-        es: "| proyecto | version | tareas | plan a finish (mediana, min) | con revision | rondas medias | tokens diseno | tokens impl. | tokens revision |",
-        en: "| project | version | tasks | plan to finish (median, min) | reviewed | mean rounds | design tokens | impl. tokens | review tokens |",
+        es: "| proyecto | version | tareas | plan a finish (mediana, min) | con revision | a la primera | rondas medias | tokens diseno | tokens impl. | tokens revision |",
+        en: "| project | version | tasks | plan to finish (median, min) | reviewed | first time | mean rounds | design tokens | impl. tokens | review tokens |",
+    }
+    CABECERA_HALLAZGOS_VERSIONES {
+        es: "| proyecto | version | con tabla | sin tabla | CRITICO | IMPORTANTE | MENOR | desconocida |",
+        en: "| project | version | with table | without table | CRITICAL | IMPORTANT | MINOR | unknown |",
     }
     SIN_VERSION {
         es: "sin version",
         en: "no version",
     }
     NOTA_VERSIONES {
-        es: "Solo terminadas, por la version del ultimo finish de ## Transiciones (sin version: nunca se deduce por fecha). Plan a finish: calendario del primer plan al ultimo finish sin pausas ni tope, mediana de las tareas con dato (n). Rondas: mayor N de revision/informe-revision-N, media de las revisadas. Tokens: media en M de las que tienen dato (n). «—» = sin dato.",
-        en: "Finished tasks only, by the version of the last finish in ## Transiciones (no version: never inferred from the date). Plan to finish: calendar time from the first plan to the last finish without pauses or cap, median of the tasks with data (n). Rounds: highest N of revision/informe-revision-N, mean over reviewed tasks. Tokens: mean in M of those with data (n). «—» = no data.",
+        es: "Solo terminadas, por la version del ultimo finish de ## Transiciones (sin version: nunca se deduce por fecha). Plan a finish: calendario del primer plan al ultimo finish sin pausas ni tope, mediana de las tareas con dato (n). «A la primera» y rondas medias, de las revisadas (una ronda y veredicto aprobada o verde en ronda 1). Hallazgos: suma de las tareas con tabla en todos los informes (una vez por revisor+ID); «sin tabla» aparte, no como cero. Tokens: media en M de las que tienen dato (n). «—» = sin dato.",
+        en: "Finished tasks only, by the version of the last finish in ## Transiciones (no version: never inferred from the date). Plan to finish: calendar time from the first plan to the last finish without pauses or cap, median of the tasks with data (n). «First time» and mean rounds over reviewed tasks (one round and approved verdict or green in round 1). Findings: sum over tasks with a findings table in every report (once per reviewer+ID); «without table» counted separately, not as zero. Tokens: mean in M of those with data (n). «—» = no data.",
     }
 }
diff --git a/crates/tc2/src/lote/informe.rs b/crates/tc2/src/lote/informe.rs
index 6b5d1f4d..0255c032 100644
--- a/crates/tc2/src/lote/informe.rs
+++ b/crates/tc2/src/lote/informe.rs
@@ -272,6 +272,9 @@ mod tests {
             revision_min: None,
             rondas,
             tokens,
+            hallazgos: crate::metricas::hallazgos::ResumenHallazgos::default(),
+            veredicto_ronda1: None,
+            a_la_primera: false,
         }
     }
 
diff --git a/crates/tc2/src/metricas/agregado.rs b/crates/tc2/src/metricas/agregado.rs
index c31670b2..524b1eb2 100644
--- a/crates/tc2/src/metricas/agregado.rs
+++ b/crates/tc2/src/metricas/agregado.rs
@@ -44,6 +44,16 @@ pub struct GrupoVersion {
     pub rondas_media: Option<f64>,
     /// Tokens por fase ([`super::fila::FASES_TOKENS`]).
     pub tokens: [CifraTokens; 5],
+    /// Terminadas con revision que aprobaron en ronda 1.
+    pub aprobadas_primera: usize,
+    /// Porcentaje (un decimal) sobre [`Self::con_revision`]; `None` si es 0.
+    pub pct_aprobada_primera: Option<f64>,
+    /// Con tabla de hallazgos en todos los informes.
+    pub con_hallazgos: usize,
+    /// Revisadas con algun informe sin tabla (sin dato, no cero).
+    pub sin_tabla_hallazgos: usize,
+    /// Suma de hallazgos por severidad de las tareas con tabla.
+    pub hallazgos_por_severidad: [u32; 4],
 }
 
 /// `x` redondeado a `decimales` como `Math.round` de taskctl (a la mitad,
@@ -74,14 +84,40 @@ fn resumen(version: Option<String>, filas: &[&Fila]) -> GrupoVersion {
         )
     });
     let tok = |i: usize| cifra(filas.iter().map(|f| f.tokens.get(i).copied().flatten()));
+    let revisadas: Vec<&Fila> = filas
+        .iter()
+        .copied()
+        .filter(|f| f.rondas.is_some())
+        .collect();
+    let con_tabla: Vec<&Fila> = revisadas
+        .iter()
+        .filter(|f| f.hallazgos.por_severidad.is_some())
+        .copied()
+        .collect();
+    let aprobadas = revisadas.iter().filter(|f| f.a_la_primera).count();
+    let pct_aprobada_primera = (!revisadas.is_empty())
+        .then(|| redondeo(aprobadas as f64 / revisadas.len() as f64 * 100.0, 1));
+    let mut hallazgos_por_severidad = [0u32; 4];
+    for f in &con_tabla {
+        if let Some(c) = f.hallazgos.por_severidad {
+            for (i, v) in c.iter().enumerate() {
+                hallazgos_por_severidad[i] = hallazgos_por_severidad[i].saturating_add(*v);
+            }
+        }
+    }
     GrupoVersion {
         version,
         n: filas.len(),
         con_total: totales.len(),
         mediana_total_min: mediana(&totales),
-        con_revision: rondas.len(),
+        con_revision: revisadas.len(),
         rondas_media,
         tokens: [tok(0), tok(1), tok(2), tok(3), tok(4)],
+        aprobadas_primera: aprobadas,
+        pct_aprobada_primera,
+        con_hallazgos: con_tabla.len(),
+        sin_tabla_hallazgos: revisadas.len().saturating_sub(con_tabla.len()),
+        hallazgos_por_severidad,
     }
 }
 
@@ -115,6 +151,7 @@ pub fn por_version(filas: &[Fila]) -> Vec<GrupoVersion> {
 
 #[cfg(test)]
 mod tests {
+    use super::super::hallazgos::ResumenHallazgos;
     use super::*;
 
     fn f(version: Option<&str>, estado: &str, total: Option<f64>, rondas: Option<u32>) -> Fila {
@@ -130,6 +167,9 @@ mod tests {
             revision_min: None,
             rondas,
             tokens: [None, Some(3), None, None, None],
+            hallazgos: ResumenHallazgos::default(),
+            veredicto_ronda1: None,
+            a_la_primera: false,
         }
     }
 
diff --git a/crates/tc2/src/metricas/fila.rs b/crates/tc2/src/metricas/fila.rs
index d91ff28f..aa95e1ee 100644
--- a/crates/tc2/src/metricas/fila.rs
+++ b/crates/tc2/src/metricas/fila.rs
@@ -10,9 +10,10 @@
 //!   estimacion): diseno del primer `plan` al primer `start`, curso de ahi a
 //!   la primera `review`, revision de ahi al ultimo `finish`, y total del
 //!   primer `plan` al ultimo `finish`;
-//! - rondas: el mayor N de `revision/informe-revision-N[-revisor].md`;
-//!   ninguna sin informes (no es 0);
-//! - tokens: los del frontmatter (`None` = sin registrar, no 0).
+//! - rondas: el mayor N de `revision/informe-revision-N[-revisor].md` (0.16)
+//!   o de `revision-ia-*.json` (2.0); ninguna sin informes (no es 0);
+//! - tokens: los del frontmatter (`None` = sin registrar, no 0);
+//! - hallazgos y «a la primera» (TASK-058b): [`super::hallazgos`].
 //!
 //! Una tarea con alguna fila de solo dia (`AAAA-MM-DD`, anteriores a
 //! TASK-052 de la 0.16) no tiene duraciones: taskctl las daba en dias
@@ -22,8 +23,14 @@
 //! Puro: no lee git ni ficheros.
 
 use crate::estimacion::real::{Paso, sin_pausas, ventanas_pausa};
+use crate::hallazgos::InformeTarea;
 use crate::tarea::{Cuerpo, Documento, FilaTransicion};
 
+use super::hallazgos::{
+    Informe016, ResumenHallazgos, VeredictoInforme, aprobada_a_la_primera_016,
+    aprobada_a_la_primera_20, resumir_016, resumir_20, veredicto_ronda1_016, veredicto_ronda1_20,
+};
+
 /// Las fases de los tokens, en el orden de [`Fila::tokens`] (F8-2: cinco
 /// fases; `operaciones_git` guarda bytes de salida de CLI, no usage de
 /// asistente).
@@ -60,6 +67,12 @@ pub struct Fila {
     pub rondas: Option<u32>,
     /// Tokens (o bytes en `operaciones_git`) por fase ([`FASES_TOKENS`]).
     pub tokens: [Option<u64>; 5],
+    /// Hallazgos sumados (una vez por revisor+id); ver [`ResumenHallazgos`].
+    pub hallazgos: ResumenHallazgos,
+    /// Veredicto de la ronda 1 (0.16); `None` sin informes de ronda 1.
+    pub veredicto_ronda1: Option<VeredictoInforme>,
+    /// Si cerro a la primera (una ronda y veredicto aprobada / verde).
+    pub a_la_primera: bool,
 }
 
 impl Fila {
@@ -90,21 +103,32 @@ fn marca(f: &FilaTransicion<'_>) -> Option<(i64, bool)> {
 /// La ronda de un nombre `informe-revision-N[-revisor].md` (revisor en
 /// `[a-z0-9-]`, como `INFORME_REVISION_RE` de taskctl); otro nombre, `None`.
 pub fn ronda_de_informe(nombre: &str) -> Option<u32> {
+    revisor_de_informe(nombre).map(|(r, _)| r)
+}
+
+/// Ronda y revisor de `informe-revision-N[-revisor].md`; otro nombre, `None`.
+pub fn revisor_de_informe(nombre: &str) -> Option<(u32, &str)> {
     let resto = nombre
         .strip_prefix("informe-revision-")?
         .strip_suffix(".md")?;
     let (num, revisor) = match resto.split_once('-') {
-        Some((n, r)) => (n, Some(r)),
-        None => (resto, None),
+        Some((n, r)) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => (n, Some(r)),
+        None if resto.bytes().all(|b| b.is_ascii_digit()) => (resto, None),
+        _ => return None,
     };
     let revisor_ok = revisor.is_none_or(|r| {
         !r.is_empty()
             && r.bytes()
                 .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
     });
-    (revisor_ok && !num.is_empty() && num.bytes().all(|b| b.is_ascii_digit()))
-        .then(|| num.parse().ok())
-        .flatten()
+    if !revisor_ok || num.is_empty() {
+        return None;
+    }
+    Some((num.parse().ok()?, revisor.unwrap_or("")))
+}
+
+fn es_revision_ia(nombre: &str) -> bool {
+    nombre.starts_with("revision-ia-") && nombre.ends_with(".json")
 }
 
 /// La fila de `doc` en `proyecto`, con los nombres de los ficheros de su
@@ -126,25 +150,87 @@ pub fn fila(proyecto: &str, doc: &Documento, informes: &[&str]) -> Fila {
         ),
         Documento::Formato2(t, c) => (&t.id, &t.estado, t.tokens_por_fase(), c),
     };
-    let rondas = informes
+    let mut f = fila_vacia(proyecto, id, estado, tokens);
+    let solo_nombres: Vec<&str> = informes
         .iter()
-        .filter_map(|n| ronda_de_informe(n))
-        .max()
-        .filter(|n| *n > 0);
-    let mut f = Fila {
+        .filter(|n| ronda_de_informe(n).is_some() || es_revision_ia(n))
+        .copied()
+        .collect();
+    f.rondas = rondas_de_nombres(&solo_nombres);
+    duraciones(cuerpo, &mut f);
+    f
+}
+
+fn fila_vacia(proyecto: &str, id: &str, estado: &str, tokens: [Option<u64>; 5]) -> Fila {
+    Fila {
         proyecto: proyecto.to_owned(),
-        id: id.clone(),
-        estado: estado.clone(),
+        id: id.to_owned(),
+        estado: estado.to_owned(),
         version_cierre: None,
         dia_cierre: None,
         total_min: None,
         diseno_min: None,
         curso_min: None,
         revision_min: None,
-        rondas,
+        rondas: None,
         tokens,
-    };
-    duraciones(cuerpo, &mut f);
+        hallazgos: ResumenHallazgos::default(),
+        veredicto_ronda1: None,
+        a_la_primera: false,
+    }
+}
+
+fn rondas_de_nombres(informes: &[&str]) -> Option<u32> {
+    informes
+        .iter()
+        .filter_map(|n| ronda_de_informe(n))
+        .max()
+        .filter(|n| *n > 0)
+}
+
+/// Completa hallazgos y rondas 2.0 desde los blobs de `revision/` ya leidos.
+pub fn con_hallazgos(
+    mut f: Fila,
+    doc: &Documento,
+    nombres: &[&str],
+    contenidos: &[Option<String>],
+) -> Fila {
+    let mut md: Vec<Informe016<'_>> = Vec::new();
+    let mut json: Vec<InformeTarea> = Vec::new();
+    for (nombre, texto) in nombres.iter().zip(contenidos) {
+        let Some(texto) = texto.as_deref() else {
+            continue;
+        };
+        if let Some((ronda, revisor)) = revisor_de_informe(nombre) {
+            md.push(Informe016 {
+                fichero: nombre,
+                ronda,
+                revisor,
+                texto,
+            });
+        } else if es_revision_ia(nombre)
+            && let Ok(inf) = serde_json::from_str::<InformeTarea>(texto)
+        {
+            json.push(inf);
+        }
+    }
+    match doc {
+        Documento::Formato2(..) if !json.is_empty() => {
+            f.rondas = json.iter().map(|i| i.ronda).max().filter(|n| *n > 0);
+            let v1 = veredicto_ronda1_20(&json);
+            f.hallazgos = resumir_20(&json);
+            f.veredicto_ronda1 = None;
+            f.a_la_primera = aprobada_a_la_primera_20(f.rondas, v1);
+        }
+        _ => {
+            f.hallazgos = resumir_016(&md);
+            f.veredicto_ronda1 = veredicto_ronda1_016(&md);
+            if f.rondas.is_none() {
+                f.rondas = rondas_de_nombres(nombres);
+            }
+            f.a_la_primera = aprobada_a_la_primera_016(f.rondas, f.veredicto_ronda1);
+        }
+    }
     f
 }
 
diff --git a/crates/tc2/src/metricas/fuente.rs b/crates/tc2/src/metricas/fuente.rs
index bc73c875..bec562bb 100644
--- a/crates/tc2/src/metricas/fuente.rs
+++ b/crates/tc2/src/metricas/fuente.rs
@@ -15,7 +15,7 @@ use std::collections::BTreeMap;
 use std::path::{Path, PathBuf};
 
 use super::NOMBRE;
-use super::fila::{Fila, fila};
+use super::fila::{Fila, con_hallazgos, fila};
 use crate::contrato::{Informe, Resultado};
 use crate::estado::{self, Estado, Fallo, Vista};
 use crate::git::{self, Git};
@@ -161,24 +161,40 @@ pub fn filas(estado: &dyn Estado, proyecto: &str) -> Result<(Vec<Fila>, usize),
             continue;
         };
         let carpeta = ruta.split_once('/').map_or("", |(c, _)| c);
-        filas.push(fila(proyecto, doc, &informes_de(&rutas, carpeta)));
+        let prefijo = format!("{carpeta}/revision/");
+        let archivos = revision_de(&rutas, carpeta);
+        let rutas_rev: Vec<String> = archivos.iter().map(|n| format!("{prefijo}{n}")).collect();
+        let nombres: Vec<&str> = archivos.iter().map(String::as_str).collect();
+        let leidos = estado.leer_varios(&rutas_rev)?;
+        let f = fila(proyecto, doc, &nombres);
+        filas.push(con_hallazgos(f, doc, &nombres, &leidos));
     }
     Ok((filas, ilegibles))
 }
 
-/// Los nombres de los ficheros de `<carpeta>/revision/` mismo entre `rutas`
-/// (uno en una subcarpeta no es una ronda): lo que [`fila`] espera en
-/// `informes`. Lo comparten `filas` y el informe del lote (TASK-087e).
-pub(crate) fn informes_de<'r>(rutas: &'r [String], carpeta: &str) -> Vec<&'r str> {
+/// Los nombres de los ficheros de `<carpeta>/revision/` (sin subcarpetas).
+pub(crate) fn revision_de(rutas: &[String], carpeta: &str) -> Vec<String> {
     let prefijo = format!("{carpeta}/revision/");
     rutas
         .iter()
         .filter_map(|r| r.strip_prefix(prefijo.as_str()))
         .filter(|n| !n.contains('/'))
+        .map(str::to_owned)
+        .collect()
+}
+
+/// Los nombres como referencias (informe del lote, TASK-087e).
+pub(crate) fn informes_de<'r>(rutas: &'r [String], carpeta: &str) -> Vec<&'r str> {
+    let prefijo = format!("{carpeta}/revision/");
+    rutas
+        .iter()
+        .filter_map(|r| r.strip_prefix(&prefijo))
+        .filter(|n| !n.contains('/'))
         .collect()
 }
 
 #[cfg(test)]
+#[allow(clippy::unwrap_used)]
 mod tests {
     use super::*;
 
@@ -238,4 +254,29 @@ mod tests {
         assert_eq!(ilegibles, 1);
         Ok(())
     }
+
+    /// Criterio 1: `revision-ia-*.json` fija rondas y hallazgos en formato 2.
+    #[test]
+    fn fila_20_desde_revision_ia() -> Result<(), Fallo> {
+        use crate::hallazgos::{Dictamen, InformeTarea};
+
+        let t = "---\nformato: 2\nid: TASK-001\ntitulo: \"x\"\ntipo: feature\nsprint: 8\netiquetas: []\ncomplejidad: null\ncarril: null\nestado: terminada\nmotivo: null\nplan_aprobado: false\nrama: null\nasignado_a: null\nroles:\n  diseno: {modelo: null, skills: [], regla: null}\n  implementacion: {modelo: null, skills: [], regla: null}\n  revision: {agente: null, modelo: null, skills: [], regla: null}\nestimacion: null\ntokens_diseno: null\ntokens_implementacion: null\ntokens_revision: null\ntokens_verificacion: null\ntokens_operaciones_git: null\ncreado: 2026-12-05\nactualizado: 2026-12-05\ndependencias: []\n---\n## Objetivo\n\nx.\n";
+        let json = serde_json::to_string(&InformeTarea::nuevo(
+            "TASK-001",
+            (1, &"a".repeat(40), 1),
+            ("success", Dictamen::Verde),
+            "r",
+            Vec::new(),
+        ))
+        .unwrap();
+        let e = crate::estado::prueba::EnMemoria::de_rutas(&[
+            ("TASK-001/tarea.md", t.to_owned()),
+            ("TASK-001/revision/revision-ia-aaaaaaaaaaaa.json", json),
+        ]);
+        let (f, _) = filas(&e, "p")?;
+        assert_eq!(f.len(), 1);
+        assert_eq!(f[0].rondas, Some(1));
+        assert!(f[0].a_la_primera);
+        Ok(())
+    }
 }
diff --git a/crates/tc2/src/metricas/hallazgos.rs b/crates/tc2/src/metricas/hallazgos.rs
new file mode 100644
index 00000000..0bc16142
--- /dev/null
+++ b/crates/tc2/src/metricas/hallazgos.rs
@@ -0,0 +1,475 @@
+//! Hallazgos y «a la primera» para metricas (F8-1, TASK-058b): parsers puros
+//! sobre informes Markdown de la 0.16 y JSON `revision-ia` de la 2.0, con las
+//! reglas de `resumirHallazgos` / `veredictoDeRonda` de taskctl 0.16.
+
+use std::collections::BTreeMap;
+
+use crate::hallazgos::{Dictamen, InformeTarea, Severidad};
+use crate::tabla_md::celdas;
+
+/// CRITICO, IMPORTANTE, MENOR, desconocida (indice en [`ResumenHallazgos::por_severidad`]).
+pub const SEVERIDADES: [&str; 4] = ["CRITICO", "IMPORTANTE", "MENOR", "desconocida"];
+
+/// Lo que dijo un informe de revision de la 0.16 ya leido.
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub struct Informe016<'a> {
+    /// Nombre del fichero en `revision/`.
+    pub fichero: &'a str,
+    pub ronda: u32,
+    /// Sufijo de `informe-revision-N-<revisor>.md`; vacio sin fragmentar.
+    pub revisor: &'a str,
+    pub texto: &'a str,
+}
+
+/// Veredicto de un informe o de una ronda (fail-closed como taskctl).
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+pub enum VeredictoInforme {
+    SinLinea,
+    Pendiente,
+    CambiosSolicitados,
+    Aprobada,
+    Desconocido,
+}
+
+/// Hallazgos de una tarea: una vez por (revisor, id); `por_severidad` es
+/// `None` si falta tabla en algun informe (sin dato, no cero).
+#[derive(Debug, Clone, PartialEq, Eq, Default)]
+pub struct ResumenHallazgos {
+    pub por_severidad: Option<[u32; 4]>,
+    /// Alguno de los informes leidos no tenia tabla bajo `## Hallazgos`.
+    pub sin_tabla: bool,
+}
+
+/// Una fila de hallazgo leida de la tabla 0.16.
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub struct HallazgoLeido {
+    pub id: String,
+    pub severidad: Option<usize>,
+}
+
+/// `true` si `rondas == 1` y el veredicto de la ronda 1 fue aprobada (0.16).
+pub fn aprobada_a_la_primera_016(rondas: Option<u32>, veredicto: Option<VeredictoInforme>) -> bool {
+    rondas == Some(1) && veredicto == Some(VeredictoInforme::Aprobada)
+}
+
+/// `true` si `rondas == 1` y el dictamen de la ronda 1 fue verde (2.0).
+pub fn aprobada_a_la_primera_20(rondas: Option<u32>, veredicto: Option<Dictamen>) -> bool {
+    rondas == Some(1) && veredicto == Some(Dictamen::Verde)
+}
+
+const PREFIJO_VEREDICTO: &str = "- veredicto:";
+
+fn es_linea_veredicto(linea: &str) -> bool {
+    linea
+        .trim()
+        .to_ascii_lowercase()
+        .starts_with(PREFIJO_VEREDICTO)
+}
+
+fn valor_linea_veredicto(linea: &str) -> String {
+    let t = linea.trim();
+    t.get(PREFIJO_VEREDICTO.len()..)
+        .unwrap_or("")
+        .trim()
+        .trim_start_matches(['*', '_', '`'])
+        .trim_end_matches(['*', '_', '`'])
+        .trim()
+        .to_ascii_lowercase()
+}
+
+fn veredicto_aprobado(texto: &str) -> bool {
+    let lineas: Vec<&str> = texto.lines().filter(|l| es_linea_veredicto(l)).collect();
+    if lineas.is_empty() {
+        return false;
+    }
+    lineas.iter().all(|l| {
+        let v = valor_linea_veredicto(l);
+        if v.contains("pendiente") || v.contains("cambios-solicitados") {
+            return false;
+        }
+        v.starts_with("aprobada")
+    })
+}
+
+/// Veredicto de un informe Markdown 0.16.
+pub fn veredicto_informe(texto: &str) -> VeredictoInforme {
+    let lineas: Vec<&str> = texto.lines().filter(|l| es_linea_veredicto(l)).collect();
+    if lineas.is_empty() {
+        return VeredictoInforme::SinLinea;
+    }
+    let valores: Vec<String> = lineas.iter().map(|l| valor_linea_veredicto(l)).collect();
+    if valores.iter().any(|v| v.contains("pendiente")) {
+        return VeredictoInforme::Pendiente;
+    }
+    if valores
+        .iter()
+        .any(|v| v.starts_with("cambios-solicitados") || v.starts_with("cambios solicitados"))
+    {
+        return VeredictoInforme::CambiosSolicitados;
+    }
+    if veredicto_aprobado(texto) {
+        return VeredictoInforme::Aprobada;
+    }
+    VeredictoInforme::Desconocido
+}
+
+/// Veredicto de una ronda con varios informes (revision fragmentada).
+pub fn veredicto_ronda(textos: &[&str]) -> VeredictoInforme {
+    if textos.is_empty() {
+        return VeredictoInforme::SinLinea;
+    }
+    let v: Vec<VeredictoInforme> = textos.iter().map(|t| veredicto_informe(t)).collect();
+    if v.iter()
+        .any(|x| matches!(x, VeredictoInforme::SinLinea | VeredictoInforme::Pendiente))
+    {
+        return VeredictoInforme::Pendiente;
+    }
+    if v.contains(&VeredictoInforme::Desconocido) {
+        return VeredictoInforme::Desconocido;
+    }
+    if v.contains(&VeredictoInforme::CambiosSolicitados) {
+        return VeredictoInforme::CambiosSolicitados;
+    }
+    VeredictoInforme::Aprobada
+}
+
+/// Veredicto de la ronda 1 de informes 0.16; `None` sin informes de ronda 1.
+pub fn veredicto_ronda1_016(informes: &[Informe016<'_>]) -> Option<VeredictoInforme> {
+    let textos: Vec<&str> = informes
+        .iter()
+        .filter(|i| i.ronda == 1)
+        .map(|i| i.texto)
+        .collect();
+    if textos.is_empty() {
+        return None;
+    }
+    Some(veredicto_ronda(&textos))
+}
+
+/// Dictamen de la ronda 1 en JSON 2.0; `None` sin informe de ronda 1.
+pub fn veredicto_ronda1_20(informes: &[InformeTarea]) -> Option<Dictamen> {
+    let r1: Vec<_> = informes.iter().filter(|i| i.ronda == 1).collect();
+    if r1.is_empty() {
+        return None;
+    }
+    if r1.iter().all(|i| i.veredicto == Dictamen::Verde) {
+        Some(Dictamen::Verde)
+    } else if r1.iter().any(|i| i.veredicto == Dictamen::Rojo) {
+        Some(Dictamen::Rojo)
+    } else {
+        Some(r1[0].veredicto)
+    }
+}
+
+fn dentro_de_bloque(lineas: &[&str]) -> Vec<bool> {
+    let mut en = vec![false; lineas.len()];
+    let mut i = 0;
+    while i < lineas.len() {
+        let t = lineas[i].trim_start();
+        let c = if t.starts_with("```") {
+            '`'
+        } else if t.starts_with("~~~") {
+            '~'
+        } else {
+            i += 1;
+            continue;
+        };
+        let len = t.chars().take_while(|x| *x == c).count();
+        let mut j = i + 1;
+        while j < lineas.len() {
+            let lj = lineas[j].trim();
+            let ok = lj.chars().count() >= len
+                && lj.chars().take(len).all(|x| x == c)
+                && lj.chars().skip(len).all(|x| x.is_whitespace());
+            if ok {
+                en[i..=j].fill(true);
+                i = j + 1;
+                break;
+            }
+            j += 1;
+        }
+        if j == lineas.len() {
+            i += 1;
+        }
+    }
+    en
+}
+
+fn normalizar_celda(s: &str) -> String {
+    s.trim().to_string()
+}
+
+fn severidad_de(celda: &str) -> Option<usize> {
+    let primera = normalizar_celda(celda)
+        .split(|c: char| c.is_whitespace() || "() ,;:".contains(c))
+        .next()
+        .unwrap_or("")
+        .trim_matches(['*', '_', '`'])
+        .to_ascii_uppercase();
+    match primera.as_str() {
+        "CRITICO" => Some(0),
+        "IMPORTANTE" => Some(1),
+        "MENOR" => Some(2),
+        "" | "—" | "-" => None,
+        _ => None,
+    }
+}
+
+fn es_marcador_sin_hallazgos(id: &str, severidad: &str, estado: &str) -> bool {
+    let id_l = id.trim();
+    if id_l.eq_ignore_ascii_case("(ninguno)") || id_l.eq_ignore_ascii_case("ninguno") {
+        return true;
+    }
+    if estado.trim().eq_ignore_ascii_case("sin hallazgos") {
+        return true;
+    }
+    let guion = |s: &str| s.trim().chars().all(|c| c == '-' || c == '—' || c == '–');
+    guion(id) && guion(severidad)
+}
+
+fn indice_columna(cabecera: &[&str], nombre: &str) -> Option<usize> {
+    cabecera
+        .iter()
+        .position(|c| c.trim().eq_ignore_ascii_case(nombre))
+}
+
+/// La primera tabla bajo `## Hallazgos` fuera de bloques de codigo; `None` si
+/// no hay tabla reconocible (columnas ID y Estado).
+pub fn leer_tabla_016(texto: &str) -> Option<Vec<HallazgoLeido>> {
+    let owned: Vec<String> = texto.replace('\r', "").lines().map(str::to_owned).collect();
+    let lineas: Vec<&str> = owned.iter().map(String::as_str).collect();
+    let en_bloque = dentro_de_bloque(&lineas);
+    let inicio = lineas.iter().enumerate().find(|(k, l)| {
+        !en_bloque[*k] && l.trim().to_ascii_lowercase().starts_with("## hallazgos")
+    })?;
+    let mut i = inicio.0 + 1;
+    while i < lineas.len() {
+        if en_bloque[i] {
+            i += 1;
+            continue;
+        }
+        let l = lineas[i].trim();
+        if l.starts_with("## ") {
+            return None;
+        }
+        if l.starts_with('|') {
+            break;
+        }
+        i += 1;
+    }
+    if i >= lineas.len() {
+        return None;
+    }
+    let cab = celdas(lineas[i])?;
+    let i_id = indice_columna(&cab, "id")?;
+    let i_estado = indice_columna(&cab, "estado")?;
+    let i_sev = indice_columna(&cab, "severidad");
+    let mut out = Vec::new();
+    i += 1;
+    while i < lineas.len() {
+        let l = lineas[i].trim();
+        if !l.starts_with('|') {
+            break;
+        }
+        if l.chars()
+            .all(|c| c == '|' || c == '-' || c == ':' || c.is_whitespace())
+        {
+            i += 1;
+            continue;
+        }
+        let c = celdas(l)?;
+        let id = c.get(i_id).copied().unwrap_or("").trim();
+        if id.is_empty() || id.to_ascii_lowercase().starts_with("(ej.") {
+            i += 1;
+            continue;
+        }
+        let sev_celda = i_sev.and_then(|ix| c.get(ix).copied()).unwrap_or("");
+        let estado = c.get(i_estado).copied().unwrap_or("");
+        if es_marcador_sin_hallazgos(id, sev_celda, estado) {
+            i += 1;
+            continue;
+        }
+        let severidad = severidad_de(sev_celda);
+        out.push(HallazgoLeido {
+            id: id.to_owned(),
+            severidad,
+        });
+        i += 1;
+    }
+    Some(out)
+}
+
+fn resumir_con_claves(
+    informes: usize,
+    sin_tabla_en: usize,
+    por_clave: BTreeMap<(String, String), Option<usize>>,
+) -> ResumenHallazgos {
+    if informes == 0 || sin_tabla_en > 0 {
+        return ResumenHallazgos {
+            por_severidad: None,
+            sin_tabla: sin_tabla_en > 0,
+        };
+    }
+    let mut conteo = [0u32; 4];
+    for sev in por_clave.values() {
+        let ix = sev.unwrap_or(3);
+        conteo[ix] = conteo[ix].saturating_add(1);
+    }
+    ResumenHallazgos {
+        por_severidad: Some(conteo),
+        sin_tabla: false,
+    }
+}
+
+/// Hallazgos 0.16: una vez por `(revisor, id)`; severidad de la ultima ronda.
+pub fn resumir_016(informes: &[Informe016<'_>]) -> ResumenHallazgos {
+    let mut sin_tabla = 0;
+    let mut por_clave: BTreeMap<(String, String), Option<usize>> = BTreeMap::new();
+    let mut ordenados: Vec<&Informe016<'_>> = informes.iter().collect();
+    ordenados.sort_by(|a, b| a.ronda.cmp(&b.ronda).then_with(|| a.fichero.cmp(b.fichero)));
+    for inf in ordenados {
+        match leer_tabla_016(inf.texto) {
+            None => sin_tabla += 1,
+            Some(filas) => {
+                for h in filas {
+                    let clave = (inf.revisor.to_owned(), h.id.to_ascii_uppercase());
+                    let previo = por_clave.get(&clave).copied().flatten();
+                    let sev = h.severidad.or(previo);
+                    por_clave.insert(clave, sev);
+                }
+            }
+        }
+    }
+    resumir_con_claves(informes.len(), sin_tabla, por_clave)
+}
+
+/// Hallazgos 2.0 desde JSON `revision-ia`: unicos `(revisora, id)`; severidad
+/// de la ronda mas alta que lo reconoce.
+pub fn resumir_20(informes: &[InformeTarea]) -> ResumenHallazgos {
+    if informes.is_empty() {
+        return ResumenHallazgos::default();
+    }
+    let mut por_clave: BTreeMap<(String, String), (u32, Option<usize>)> = BTreeMap::new();
+    for inf in informes {
+        for a in &inf.aceptados {
+            let clave = (a.revisora.clone(), a.hallazgo.id.to_ascii_uppercase());
+            let sev = match a.hallazgo.severidad {
+                Severidad::Critico => Some(0),
+                Severidad::Importante => Some(1),
+                Severidad::Menor => Some(2),
+            };
+            let ronda = a.ronda;
+            match por_clave.get(&clave) {
+                Some((r_prev, s_prev)) if *r_prev > ronda => {}
+                Some((r_prev, s_prev)) if *r_prev == ronda => {
+                    por_clave.insert(clave, (ronda, sev.or(*s_prev)));
+                }
+                _ => {
+                    por_clave.insert(clave, (ronda, sev));
+                }
+            }
+        }
+    }
+    let flat: BTreeMap<(String, String), Option<usize>> =
+        por_clave.into_iter().map(|(k, (_, s))| (k, s)).collect();
+    resumir_con_claves(informes.len(), 0, flat)
+}
+
+#[cfg(test)]
+#[allow(clippy::unwrap_used)]
+mod tests {
+    use super::*;
+    use crate::hallazgos::InformeTarea;
+    use crate::metricas::fila::revisor_de_informe;
+
+    fn inf<'a>(ronda: u32, revisor: &'a str, texto: &'a str) -> Informe016<'a> {
+        Informe016 {
+            fichero: "x.md",
+            ronda,
+            revisor,
+            texto,
+        }
+    }
+
+    const TABLA1: &str = "\
+## Hallazgos
+
+| ID | Severidad | Estado | Fichero |
+|---|---|---|---|
+| MEN-1 | MENOR | corregido | a.rs |
+";
+
+    const TABLA2: &str = "\
+## Hallazgos
+
+| ID | Severidad | Estado | Fichero |
+|---|---|---|---|
+| MEN-1 | IMPORTANTE | corregido | a.rs |
+";
+
+    /// Criterio 1: una vez por revisor+id; severidad de la ultima ronda; sin
+    /// tabla en uno → `por_severidad = None`.
+    #[test]
+    fn resumir_016_cuenta_una_vez_por_revisor_id() {
+        let r = resumir_016(&[inf(1, "rev-a", TABLA1), inf(2, "rev-a", TABLA2)]);
+        assert_eq!(r.por_severidad, Some([0, 1, 0, 0]));
+        let mixto = resumir_016(&[inf(1, "rev-a", TABLA1), inf(2, "rev-a", "# sin tabla\n")]);
+        assert_eq!(mixto.por_severidad, None);
+        assert!(mixto.sin_tabla);
+    }
+
+    /// Criterio 1: solo ronda 1 aprobada cuenta.
+    #[test]
+    fn a_la_primera_solo_ronda_1_aprobada() {
+        let apr = "- Veredicto: aprobada-con-correcciones\n";
+        let cam = "- Veredicto: cambios-solicitados\n";
+        assert!(aprobada_a_la_primera_016(
+            Some(1),
+            Some(veredicto_ronda(&[apr]))
+        ));
+        assert!(!aprobada_a_la_primera_016(
+            Some(1),
+            Some(veredicto_ronda(&[cam]))
+        ));
+        assert!(!aprobada_a_la_primera_016(
+            Some(2),
+            Some(veredicto_ronda(&[apr]))
+        ));
+    }
+
+    #[test]
+    fn leer_tabla_y_veredicto() {
+        assert!(leer_tabla_016(TABLA1).is_some());
+        assert_eq!(
+            veredicto_informe("- Veredicto: pendiente\n"),
+            VeredictoInforme::Pendiente
+        );
+        assert_eq!(
+            veredicto_informe("- Veredicto: **aprobada** con correcciones\n"),
+            VeredictoInforme::Aprobada
+        );
+        let (r, rev) = revisor_de_informe("informe-revision-2-rust-wasm-reviewer.md").unwrap();
+        assert_eq!((r, rev), (2, "rust-wasm-reviewer"));
+    }
+
+    /// Criterio 1: JSON 2.0 con verde en ronda 1 y un MENOR.
+    #[test]
+    fn fuente_20_desde_informe_tarea() {
+        let aceptado: crate::hallazgos::AceptadoDe = serde_json::from_str(
+            r#"{"revisora":"rev:a","hallazgo":{"id":"MEN-1","severidad":"MENOR","clase":"contrato","fichero":"a.txt","linea":1,"descripcion":"d","evidencia":{"tipo":"borde","entrada":"x","esperado":"1","obtenido":"2"}},"ronda":1,"estado":"abierto"}"#,
+        )
+        .unwrap();
+        let informe = InformeTarea::nuevo(
+            "TASK-001",
+            (1, &"c".repeat(40), 1),
+            ("success", Dictamen::Verde),
+            "r",
+            vec![aceptado],
+        );
+        let h = resumir_20(std::slice::from_ref(&informe));
+        assert_eq!(h.por_severidad, Some([0, 0, 1, 0]));
+        assert!(aprobada_a_la_primera_20(Some(1), Some(Dictamen::Verde)));
+        assert_eq!(resumir_20(&[]).por_severidad, None);
+        assert_eq!(informe.ronda, 1);
+    }
+}
diff --git a/crates/tc2/src/metricas/mod.rs b/crates/tc2/src/metricas/mod.rs
index c53179fa..ce6849af 100644
--- a/crates/tc2/src/metricas/mod.rs
+++ b/crates/tc2/src/metricas/mod.rs
@@ -1,6 +1,7 @@
-//! Metricas de las tareas (F8-1, parte a: TASK-058a): tiempo por fase,
-//! rondas y tokens por tarea y por version de cierre, con las cifras de la
-//! medicion de la 0.16 (`docs/auditoria/EFECTO-016-2026-11-13.md`).
+//! Metricas de las tareas (F8-1): tiempo por fase, rondas, hallazgos,
+//! «a la primera» y tokens por tarea y por version de cierre (TASK-058a/b),
+//! con las cifras de la medicion de la 0.16
+//! (`docs/auditoria/EFECTO-016-2026-11-13.md`).
 //!
 //! - [`fila`](mod@fila): la fila de una tarea, pura.
 //! - [`agregado`]: [`por_version`], puro.
@@ -13,12 +14,12 @@
 //!   `finish` es de ese dia o anterior (una sin `finish` fechado no entra).
 //!   Con `--json`, la linea en JSON con `filas` o `por_version` al lado.
 //!
-//! Hallazgos y «a la primera» (parte b) y los minutos de CI repetidos
-//! (parte c) no estan aqui todavia.
+//! Los minutos de CI repetidos (parte c, TASK-058c) no estan aqui todavia.
 
 pub mod agregado;
 pub mod fila;
 pub mod fuente;
+pub mod hallazgos;
 pub mod presupuesto;
 
 use std::path::{Path, PathBuf};
@@ -32,7 +33,12 @@ use crate::i18n::catalogo::metricas as txt;
 use crate::i18n::{Idioma, Mensaje};
 
 pub use agregado::{CifraTokens, GrupoVersion, por_version};
-pub use fila::{FASES_TOKENS, Fila, fila};
+pub use fila::{FASES_TOKENS, Fila, con_hallazgos, fila};
+pub use hallazgos::{
+    Informe016, ResumenHallazgos, SEVERIDADES, VeredictoInforme, aprobada_a_la_primera_016,
+    aprobada_a_la_primera_20, leer_tabla_016, resumir_016, resumir_20, veredicto_informe,
+    veredicto_ronda,
+};
 pub use presupuesto::{Dictamen, SIN_FUENTE, dictamen, motivo_sin_fuente};
 
 /// Nombre de la orden.
@@ -218,6 +224,16 @@ fn con_datos(i: &Informe, idioma: Idioma, (clave, datos): (&str, Value)) -> Sali
     s
 }
 
+fn severidad_json(c: [u32; 4]) -> Value {
+    Value::Object(
+        SEVERIDADES
+            .iter()
+            .zip(c)
+            .map(|(k, v)| ((*k).to_owned(), json!(v)))
+            .collect(),
+    )
+}
+
 fn fila_json(f: &Fila) -> Value {
     json!({
         "proyecto": f.proyecto,
@@ -230,6 +246,9 @@ fn fila_json(f: &Fila) -> Value {
         "curso_min": f.curso_min,
         "revision_min": f.revision_min,
         "rondas": f.rondas,
+        "a_la_primera": f.a_la_primera,
+        "hallazgos_por_severidad": f.hallazgos.por_severidad.map(severidad_json),
+        "sin_tabla_hallazgos": f.hallazgos.sin_tabla,
         "tokens": tokens_json(FASES_TOKENS.iter().zip(f.tokens).map(|(k, v)| (*k, json!(v)))),
     })
 }
@@ -247,6 +266,11 @@ fn grupos_json((proyecto, grupos): &(String, Vec<GrupoVersion>)) -> Value {
             "mediana_total_min": g.mediana_total_min,
             "con_revision": g.con_revision,
             "rondas_media": g.rondas_media,
+            "aprobadas_primera": g.aprobadas_primera,
+            "pct_aprobada_primera": g.pct_aprobada_primera,
+            "con_hallazgos": g.con_hallazgos,
+            "sin_tabla_hallazgos": g.sin_tabla_hallazgos,
+            "hallazgos_por_severidad": severidad_json(g.hallazgos_por_severidad),
             "tokens": tokens_json(FASES_TOKENS.iter().zip(g.tokens).map(|(k, c)| {
                 (*k, json!({"suma": c.suma, "con_dato": c.con_dato, "media": c.media}))
             })),
@@ -273,13 +297,30 @@ fn millones(x: f64) -> String {
     format!("{:.1} M", (x / 1e5).round() / 10.0).replace('.', ",")
 }
 
+fn pct_primera(g: &GrupoVersion) -> String {
+    celda(g.pct_aprobada_primera, |p| {
+        format!("{}% ({})", decimal(p), g.aprobadas_primera)
+    })
+}
+
 fn tabla_filas(filas: &[Fila], idioma: Idioma) -> String {
     let mut t = format!(
         "{}\n|{}\n",
         Mensaje::nuevo(&txt::CABECERA_FILAS).texto(idioma),
-        "---|".repeat(12)
+        "---|".repeat(14)
     );
     for f in filas {
+        let hall = f
+            .hallazgos
+            .por_severidad
+            .map(|c| format!("C{} I{} M{}", c[0], c[1], c[2]))
+            .unwrap_or_else(|| {
+                if f.hallazgos.sin_tabla {
+                    "sin tabla".to_owned()
+                } else {
+                    "—".to_owned()
+                }
+            });
         let mut c = vec![
             f.proyecto.clone(),
             f.id.clone(),
@@ -290,6 +331,12 @@ fn tabla_filas(filas: &[Fila], idioma: Idioma) -> String {
             c.push(celda(m, minutos));
         }
         c.push(celda(f.rondas, |r| r.to_string()));
+        c.push(if f.a_la_primera {
+            "si".to_owned()
+        } else {
+            "no".to_owned()
+        });
+        c.push(hall);
         c.extend(f.tokens.iter().map(|x| celda(*x, |v| v.to_string())));
         t.push_str(&format!("| {} |\n", c.join(" | ")));
     }
@@ -300,7 +347,7 @@ fn tabla_versiones(grupos: &[(String, Vec<GrupoVersion>)], idioma: Idioma) -> St
     let mut t = format!(
         "{}\n|{}\n",
         Mensaje::nuevo(&txt::CABECERA_VERSIONES).texto(idioma),
-        "---|".repeat(9)
+        "---|".repeat(10)
     );
     let sin = Mensaje::nuevo(&txt::SIN_VERSION).texto(idioma);
     for (p, gs) in grupos {
@@ -313,6 +360,7 @@ fn tabla_versiones(grupos: &[(String, Vec<GrupoVersion>)], idioma: Idioma) -> St
                     format!("{} (n={})", minutos(m), g.con_total)
                 }),
                 g.con_revision.to_string(),
+                pct_primera(g),
                 celda(g.rondas_media, decimal),
             ];
             c.extend(
@@ -323,6 +371,27 @@ fn tabla_versiones(grupos: &[(String, Vec<GrupoVersion>)], idioma: Idioma) -> St
             t.push_str(&format!("| {} |\n", c.join(" | ")));
         }
     }
+    t.push_str(&format!(
+        "{}\n|{}\n",
+        Mensaje::nuevo(&txt::CABECERA_HALLAZGOS_VERSIONES).texto(idioma),
+        "---|".repeat(8)
+    ));
+    for (p, gs) in grupos {
+        for g in gs {
+            let s = g.hallazgos_por_severidad;
+            let c = [
+                p.clone(),
+                g.version.clone().unwrap_or_else(|| sin.clone()),
+                g.con_hallazgos.to_string(),
+                g.sin_tabla_hallazgos.to_string(),
+                s[0].to_string(),
+                s[1].to_string(),
+                s[2].to_string(),
+                s[3].to_string(),
+            ];
+            t.push_str(&format!("| {} |\n", c.join(" | ")));
+        }
+    }
     t.push_str(&Mensaje::nuevo(&txt::NOTA_VERSIONES).texto(idioma));
     t.push('\n');
     t
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-058b/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-058b/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-058b/tarea.md                                    | 20 +++++++++++++++++---
 3 files changed, 17 insertions(+), 3 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/metricas.rs"
````

````
crates/tc2/tests/metricas.rs | 48 +++++++++++++++++++++++++++++++++++++++++++++---
 1 file changed, 45 insertions(+), 3 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `es_revision_ia` (crates/tc2/src/metricas/fila.rs:130) ~ `revision_ia` (crates/tc2/src/revision/mod.rs:176), `es_revision_de` (crates/tc2/src/hallazgos/ronda.rs:106)
- `revision_de` (crates/tc2/src/metricas/fuente.rs:176) ~ `revision_ia` (crates/tc2/src/revision/mod.rs:176), `es_revision_de` (crates/tc2/src/hallazgos/ronda.rs:106)
- `informes_de` (crates/tc2/src/metricas/fuente.rs:187) ~ `informe_de` (crates/tc2/src/siguiente.rs:116)
- `veredicto_ronda` (crates/tc2/src/metricas/hallazgos.rs:117) ~ `veredicto_ronda` (crates/tc2/src/hallazgos/mod.rs:1643)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `VeredictoInforme` (crates/tc2/src/metricas/hallazgos.rs:26) ~ `veredicto_informe` (crates/tc2/src/metricas/hallazgos.rs:95)
- `aprobada_a_la_primera_016` (crates/tc2/src/metricas/hallazgos.rs:51) ~ `aprobada_a_la_primera_20` (crates/tc2/src/metricas/hallazgos.rs:56)
- `veredicto_ronda1_016` (crates/tc2/src/metricas/hallazgos.rs:137) ~ `veredicto_ronda1_20` (crates/tc2/src/metricas/hallazgos.rs:150)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `aprobada_a_la_primera_016` (crates/tc2/src/metricas/hallazgos.rs:51) ~ `aprobada_a_la_primera_20` (crates/tc2/src/metricas/hallazgos.rs:56): 100 %

