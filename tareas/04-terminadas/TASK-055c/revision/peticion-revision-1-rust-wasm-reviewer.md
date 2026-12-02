# Peticion de revision — TASK-055c (ronda 1)

- Tarea: TASK-055c — finish exige Regla 4D en el ultimo informe de revision (parte c de TASK-055)
- Rama revisada: feature/task-055-f7-2-resultado-obligatorio-en-cada-tarea
- Rama base: develop
- Commit revisado (HEAD): 1b488fc5788a0f10fa10936503c81bebf40401cf
- Fecha: 2026-12-02
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-055c (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-055c/tarea.md
- tareas/03-en-revision/TASK-055c/planificacion/
- crates/tc2/src/ciclo/mod.rs
- crates/tc2/src/ciclo/operacion.rs
- crates/tc2/src/estado/prueba.rs
- crates/tc2/src/i18n/catalogo/ciclo.rs
- crates/tc2/src/revision/guardar.rs
- crates/tc2/src/terminar/mod.rs
- crates/tc2/tests/terminar.rs

## Commits a revisar (git log develop..HEAD)

````
1b488fc5 docs(TASK-055c): autorrevision 4D
5f426cd5 feat(TASK-055c): finish exige la Regla 4D en el informe de la ultima ronda
ae1c732c chore(TASK-055c): tarea en curso
581ded5e merge(TASK-055c): develop en feature/task-055-f7-2-resultado-obligatorio-en-cada-tarea para seguir con la parte
````

## Diff de tu dominio (7 fichero(s) de 7; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/ciclo/mod.rs b/crates/tc2/src/ciclo/mod.rs
index ffc2f20d..2846f46b 100644
--- a/crates/tc2/src/ciclo/mod.rs
+++ b/crates/tc2/src/ciclo/mod.rs
@@ -65,7 +65,8 @@ use crate::transcripcion::{Medida, medir};
 
 pub use liberar::{DIAS_POR_DEFECTO, Dejar, LIBERAR, Liberar, REASIGNAR, Reasignar};
 pub use operacion::{
-    DESCARTAR, Descartar, MOTIVO_MAX, Pausar, TERMINAR, Terminar, motivo_valido, nota_valida,
+    DESCARTAR, Descartar, MOTIVO_MAX, Pausar, REGLA_4D_SIN_INFORME, REGLA_4D_SIN_SECCION, TERMINAR,
+    Terminar, motivo_valido, nota_valida,
 };
 
 /// Reconstruye una operacion de este modulo desde su anotacion (para el
diff --git a/crates/tc2/src/ciclo/operacion.rs b/crates/tc2/src/ciclo/operacion.rs
index 9b12d9ae..e3506a1e 100644
--- a/crates/tc2/src/ciclo/operacion.rs
+++ b/crates/tc2/src/ciclo/operacion.rs
@@ -33,7 +33,10 @@
 //!   `finish`, detras del merge en la plataforma; ya terminada,
 //!   `sin-cambios`. Sin `## Resultado` relleno (F7-2,
 //!   [`Cuerpo::resultado_relleno`]), `rechazada
-//!   motivo=resultado-sin-rellenar`. Exige red.
+//!   motivo=resultado-sin-rellenar`. Sin informe de la revision IA
+//!   guardado, `motivo=regla-4d-sin-informe`; con alguno de la ronda mas
+//!   alta sin la seccion `## Regla 4D` completa, `motivo=regla-4d-sin-seccion`
+//!   (TASK-055c, [`informes_de_ultima_ronda`]). Exige red.
 
 use std::cell::Cell;
 
@@ -42,11 +45,13 @@ use crate::estado::{
     tarea_propia,
 };
 use crate::fecha::instante;
+use crate::hallazgos::regla_4d_completa;
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::ciclo as txt;
 use crate::identidad::Quien;
 use crate::metricas::FASES_TOKENS;
 use crate::plan::operacion::modo_de_fila;
+use crate::revision::guardar::informes_de_ultima_ronda;
 use crate::tarea::{
     ABIERTOS, Aplicado, Asignado, Coste, Cuerpo, DESCARTADA, EN_REVISION, PAUSA, REANUDAR,
     Retomada, TERMINADA, Tarea, Uso,
@@ -59,6 +64,15 @@ pub const DESCARTAR: &str = "descartar";
 /// `finish` que leen la estimacion y las metricas).
 pub const TERMINAR: &str = "finish";
 
+/// Motivo del rechazo de [`Terminar`] sin ningun informe de la revision IA
+/// guardado (TASK-055c); se arregla relanzando `tc2 review`.
+pub const REGLA_4D_SIN_INFORME: &str = "regla-4d-sin-informe";
+
+/// Motivo del rechazo de [`Terminar`] con algun informe de la ronda mas alta
+/// sin la seccion de la Regla 4D completa (TASK-055c); se arregla
+/// relanzando `tc2 review`.
+pub const REGLA_4D_SIN_SECCION: &str = "regla-4d-sin-seccion";
+
 /// Largo maximo del motivo de un descarte, en caracteres: cabe en una
 /// linea del ROADMAP y en la anotacion del commit.
 pub const MOTIVO_MAX: usize = 500;
@@ -261,6 +275,22 @@ impl Operacion for Terminar {
                 &self.base.id,
             ));
         }
+        // TASK-055c: la Regla 4D en el informe de la ronda mas alta.
+        let informes = informes_de_ultima_ronda(estado, &self.base.id)?;
+        let falta = if informes.is_empty() {
+            Some((REGLA_4D_SIN_INFORME, &txt::REGLA_4D_SIN_INFORME))
+        } else if !informes.iter().all(|md| regla_4d_completa(md)) {
+            Some((REGLA_4D_SIN_SECCION, &txt::REGLA_4D_SIN_SECCION))
+        } else {
+            None
+        };
+        if let Some((motivo, texto)) = falta {
+            return Err(Fallo::de_tarea(
+                motivo,
+                Mensaje::nuevo(texto),
+                &self.base.id,
+            ));
+        }
         TERMINADA.clone_into(&mut t.estado);
         Ok(self.base.escribir(t, cuerpo, TERMINAR))
     }
@@ -481,13 +511,23 @@ fn campo(texto: &str, vale: fn(&str) -> bool) -> Option<Option<String>> {
 #[cfg(test)]
 mod tests {
     use super::*;
-    use crate::estado::prueba::{AHORA, Extra, ana, estado, motivo, texto};
+    use crate::estado::prueba::{AHORA, EnMemoria, Extra, ana, estado, guardado, motivo, texto};
 
     /// Sin plan aprobado ni filas de transicion.
     fn md(id: &str, estado: &str, asignado: Option<Asignado>) -> String {
         crate::estado::prueba::md(id, estado, asignado, Extra::default())
     }
 
+    /// TASK-001 con ese `tarea.md` y los informes guardados de cada
+    /// `(commit, ronda)` (lo que exige `finish` desde TASK-055c).
+    fn con_informes(tarea: String, informes: &[(char, u32)]) -> EnMemoria {
+        let mut ficheros = vec![("TASK-001/tarea.md".to_owned(), tarea)];
+        for (c, ronda) in informes {
+            ficheros.extend(guardado("TASK-001", *c, *ronda));
+        }
+        EnMemoria(ficheros.into_iter().collect())
+    }
+
     /// La fila que anade el agente de Ana.
     fn fila(fase: &str) -> String {
         crate::estado::prueba::fila(fase, "agente")
@@ -568,7 +608,7 @@ mod tests {
         );
         assert!(antes.contains("Hecho | con `finish`."), "{antes}");
         let op = Terminar::nueva("TASK-001", &ana(), AHORA);
-        let r = op.aplicar(&estado(&[("TASK-001", antes.clone())]));
+        let r = op.aplicar(&con_informes(antes.clone(), &[('a', 1)]));
         let esperado = antes
             .replace("estado: \"en-revision\"", "estado: \"terminada\"")
             .replace("actualizado: \"2026-11-01\"", "actualizado: \"2026-11-17\"")
@@ -621,7 +661,7 @@ mod tests {
         }
         let resultado = "## Resultado\n\nHecho: `finish` exige esto.\n\n- sin hallazgos\n\n";
         let relleno = con(resultado);
-        let r = op.aplicar(&estado(&[("TASK-001", relleno.clone())]));
+        let r = op.aplicar(&con_informes(relleno.clone(), &[('a', 1)]));
         let esperado = relleno
             .replace("estado: \"en-revision\"", "estado: \"terminada\"")
             .replace("actualizado: \"2026-11-01\"", "actualizado: \"2026-11-17\"")
@@ -634,6 +674,51 @@ mod tests {
         assert_eq!(seccion.as_deref(), Some(resultado));
     }
 
+    /// TASK-055c criterios 1 y 2 (unitario): con `## Resultado` relleno y
+    /// sin informes guardados, `regla-4d-sin-informe`. La ronda mas alta
+    /// manda: una ronda vieja sin la seccion no frena; la ultima sin la
+    /// seccion, sin `- Diluvio:` o empatada con otra que no la trae da
+    /// `regla-4d-sin-seccion`. Nada se escribe al rechazar.
+    #[test]
+    fn terminar_exige_regla_4d() {
+        let tarea = md("TASK-001", "en-revision", Some(ana().asignado())).replace(
+            "<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>",
+            "Hecho.",
+        );
+        let op = Terminar::nueva("TASK-001", &ana(), AHORA);
+        let r = op.aplicar(&estado(&[("TASK-001", tarea.clone())]));
+        assert_eq!(motivo(&r), Some("regla-4d-sin-informe"));
+        // Quita de los `.md` de esos commits la seccion entera o una linea.
+        let sin = |informes: &[(char, u32)], quitar: &str, commits: &str| {
+            let mut s = con_informes(tarea.clone(), informes);
+            for (ruta, texto) in &mut s.0 {
+                let de_esos = commits
+                    .chars()
+                    .any(|c| ruta.contains(&format!("revision-ia-{c}")));
+                if ruta.ends_with(".md") && de_esos {
+                    *texto = texto.replace(quitar, "");
+                }
+            }
+            op.aplicar(&s)
+        };
+        let vieja_sin = sin(&[('a', 1), ('b', 2)], "## Regla 4D", "a");
+        assert_eq!(motivo(&vieja_sin), None, "{vieja_sin:?}");
+        assert_eq!(vieja_sin.map(|c| c.len()), Ok(1));
+        for (caso, r) in [
+            (
+                "ultima sin seccion",
+                sin(&[('b', 1), ('a', 2)], "## Regla 4D", "a"),
+            ),
+            (
+                "ultima sin diluvio",
+                sin(&[('a', 2)], "- Diluvio: cumple\n", "a"),
+            ),
+            ("empate", sin(&[('b', 2), ('c', 2)], "## Regla 4D", "c")),
+        ] {
+            assert_eq!(motivo(&r), Some("regla-4d-sin-seccion"), "{caso}");
+        }
+    }
+
     /// C9 y C10 (unitarios): la pausa anade su fila sin tocar estado,
     /// asignado ni rama; repetirla no escribe; reanudar anade la suya y
     /// reanudar sin pausa no escribe.
diff --git a/crates/tc2/src/estado/prueba.rs b/crates/tc2/src/estado/prueba.rs
index 8dca733b..74217546 100644
--- a/crates/tc2/src/estado/prueba.rs
+++ b/crates/tc2/src/estado/prueba.rs
@@ -3,13 +3,16 @@
 //! leer lo que devuelve una operacion, el catalogo vacio de los escenarios
 //! con git real (4D-30), y el instante fijo, la persona de los escenarios, el
 //! `tarea.md` de partida y la fila de transicion que anade una operacion
-//! (A7-04; aqui desde 4D-31, antes en `ciclo::prueba`).
+//! (A7-04; aqui desde 4D-31, antes en `ciclo::prueba`), y un informe de
+//! revision IA guardado (TASK-055c).
 
 use std::collections::BTreeMap;
 
 use super::{Cambio, Estado, Fallo, Operacion};
+use crate::hallazgos::{Dictamen, InformeTarea};
 use crate::identidad::{Cuenta, Quien};
 use crate::plataforma::Proveedor;
+use crate::revision::GuardarRevision;
 use crate::tarea::{Asignado, Cuerpo, DESCARTADA, Tarea};
 
 /// Catalogo de anotaciones que no reconoce ninguna.
@@ -72,6 +75,26 @@ pub(crate) fn fila(fase: &str, por: &str) -> String {
     )
 }
 
+/// El informe en verde, sin hallazgos, de la ronda `ronda` de la tarea `id`
+/// sobre el commit de 40 caracteres `c` (TASK-055c).
+pub(crate) fn informe(id: &str, c: char, ronda: u32) -> InformeTarea {
+    InformeTarea::nuevo(
+        id,
+        (1, &c.to_string().repeat(40), ronda),
+        ("success", Dictamen::Verde),
+        "r",
+        Vec::new(),
+    )
+}
+
+/// El JSON y el `.md` de [`informe`] con sus rutas, como los publica
+/// [`GuardarRevision`] (Ana).
+pub(crate) fn guardado(id: &str, c: char, ronda: u32) -> [(String, String); 2] {
+    GuardarRevision::nueva(id, &ana(), &informe(id, c, ronda))
+        .ficheros()
+        .map(|(r, t)| (r, t.to_owned()))
+}
+
 /// Estado en memoria: ruta -> contenido.
 pub(crate) struct EnMemoria(pub(crate) BTreeMap<String, String>);
 
diff --git a/crates/tc2/src/i18n/catalogo/ciclo.rs b/crates/tc2/src/i18n/catalogo/ciclo.rs
index 68c4928f..00da2f09 100644
--- a/crates/tc2/src/i18n/catalogo/ciclo.rs
+++ b/crates/tc2/src/i18n/catalogo/ciclo.rs
@@ -1,6 +1,6 @@
 //! Mensajes de `tc2 descartar`, `tc2 pausa` y `tc2 reanudar` (F3-7) y de
 //! `tc2 liberar` y `tc2 reasignar` (F3-10), y los rechazos de la operacion
-//! de `tc2 finish` (F7-1 y F7-2).
+//! de `tc2 finish` (F7-1 y F7-2, con la Regla 4D de TASK-055c).
 
 crate::i18n::textos! {
     USO_LIBERAR {
@@ -71,4 +71,12 @@ crate::i18n::textos! {
         es: "la tarea {id} no tiene la seccion ## Resultado rellena: escribe en su tarea.md que se hizo, las divergencias con el plan y los hallazgos no corregidos y por que (sin el texto de la plantilla) y vuelve a lanzar tc2 finish",
         en: "task {id} has no filled-in ## Resultado section: write in its tarea.md what was done, the deviations from the plan and the findings not fixed and why (without the template text) and run tc2 finish again",
     }
+    REGLA_4D_SIN_INFORME {
+        es: "la tarea {id} no tiene guardado ningun informe de su revision IA en la rama de estado: vuelve a lanzar tc2 review {id} (lee el check revision-ia terminado y lo guarda) y despues tc2 finish",
+        en: "task {id} has no AI review report saved on the state branch: run tc2 review {id} again (it reads the finished revision-ia check and saves it) and then tc2 finish",
+    }
+    REGLA_4D_SIN_SECCION {
+        es: "el informe de la ultima ronda de la revision IA de la tarea {id} no trae la seccion ## Regla 4D con una linea por cada D: vuelve a lanzar tc2 review {id} para republicarlo y despues tc2 finish",
+        en: "the report of the last AI review round of task {id} has no ## Regla 4D section with one line per D: run tc2 review {id} again to republish it and then tc2 finish",
+    }
 }
diff --git a/crates/tc2/src/revision/guardar.rs b/crates/tc2/src/revision/guardar.rs
index 9c112564..2d603707 100644
--- a/crates/tc2/src/revision/guardar.rs
+++ b/crates/tc2/src/revision/guardar.rs
@@ -14,6 +14,9 @@
 //! - El mismo contenido que ya esta publicado: `sin-cambios`. No toca
 //!   `tarea.md`.
 //! - Exige red: el contenido no cabe en la anotacion.
+//!
+//! `finish` lee aqui los informes de la ronda mas alta
+//! ([`informes_de_ultima_ronda`], TASK-055c) para exigir su Regla 4D.
 
 use crate::estado::{
     AnotacionConDueno, Cambio, Dueno, Estado, Fallo, Operacion, por_estado, tarea_propia,
@@ -58,14 +61,67 @@ impl GuardarRevision {
 
     /// Ruta del JSON en la rama de estado.
     pub fn ruta_json(&self) -> String {
-        format!("{}/{CARPETA}/revision-ia-{}.json", self.id, self.sha12)
+        ruta(&self.id, &self.sha12, "json")
     }
 
-    fn ruta_md(&self) -> String {
-        format!("{}/{CARPETA}/revision-ia-{}.md", self.id, self.sha12)
+    /// Los dos ficheros que publica, con su ruta: el JSON y el `.md`.
+    pub(crate) fn ficheros(&self) -> [(String, &str); 2] {
+        [
+            (self.ruta_json(), &self.json),
+            (ruta(&self.id, &self.sha12, "md"), &self.md),
+        ]
     }
 }
 
+/// Ruta en la rama de estado del informe del commit `sha12` de la tarea
+/// `id` con la extension `ext`: la unica, la usan quien escribe
+/// ([`GuardarRevision`]) y quien lee ([`informes_de_ultima_ronda`]).
+fn ruta(id: &str, sha12: &str, ext: &str) -> String {
+    format!("{id}/{CARPETA}/revision-ia-{sha12}.{ext}")
+}
+
+/// Los `.md` de los informes guardados de la tarea `id` en su ronda mas alta
+/// (TASK-055c): todos los empatados en ella (una ronda `ligera` no sube la
+/// ronda), en el orden de sus rutas. La ronda sale del JSON, no del nombre:
+/// un JSON ilegible no cuenta y un `.md` ausente cuenta como `""`. Sin
+/// ninguno legible, vacio.
+pub(crate) fn informes_de_ultima_ronda(
+    estado: &dyn Estado,
+    id: &str,
+) -> Result<Vec<String>, Fallo> {
+    // El molde sin sha ni extension: `{id}/revision/revision-ia-`.
+    let molde = ruta(id, "", "");
+    let inicio = molde.trim_end_matches('.');
+    let rutas = estado.rutas();
+    let shas: Vec<&str> = rutas
+        .iter()
+        .filter_map(|r| r.strip_prefix(inicio)?.strip_suffix(".json"))
+        .collect();
+    let jsons: Vec<String> = shas.iter().map(|s| ruta(id, s, "json")).collect();
+    let rondas: Vec<(u32, &str)> = estado
+        .leer_varios(&jsons)?
+        .into_iter()
+        .zip(&shas)
+        .filter_map(|(texto, sha)| {
+            let informe: InformeTarea = serde_json::from_str(texto.as_deref()?).ok()?;
+            Some((informe.ronda, *sha))
+        })
+        .collect();
+    let Some(alta) = rondas.iter().map(|(r, _)| *r).max() else {
+        return Ok(Vec::new());
+    };
+    let mds: Vec<String> = rondas
+        .iter()
+        .filter(|(r, _)| *r == alta)
+        .map(|(_, s)| ruta(id, s, "md"))
+        .collect();
+    Ok(estado
+        .leer_varios(&mds)?
+        .into_iter()
+        .map(Option::unwrap_or_default)
+        .collect())
+}
+
 impl Operacion for GuardarRevision {
     fn nombre(&self) -> &str {
         NOMBRE_OP
@@ -100,11 +156,66 @@ impl Operacion for GuardarRevision {
             return Err(por_estado(&self.id, &t.estado, NOMBRE, &[EN_REVISION]));
         }
         let mut cambios = Vec::new();
-        for (ruta, contenido) in [(self.ruta_json(), &self.json), (self.ruta_md(), &self.md)] {
-            if estado.leer(&ruta)?.as_deref() != Some(contenido.as_str()) {
-                cambios.push(Cambio::nuevo(ruta, contenido.clone()));
+        for (ruta, contenido) in self.ficheros() {
+            if estado.leer(&ruta)?.as_deref() != Some(contenido) {
+                cambios.push(Cambio::nuevo(ruta, contenido.to_owned()));
             }
         }
         Ok(cambios)
     }
 }
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+    use crate::estado::prueba::{EnMemoria, Extra, ana, guardado, informe, md};
+
+    /// TASK-055c criterio 2 (unitario): la ronda sale del JSON, no del
+    /// nombre. Los sha12 van en orden contrario a sus rondas (`a` es la 3,
+    /// `f` la 1); `c` empata en la 3 sin `.md` (cuenta `""`); `e` dice ronda
+    /// 9 con un campo de mas (ilegible, no cuenta).
+    #[test]
+    fn ultima_ronda_por_ronda_no_por_nombre() {
+        let mut ficheros: Vec<(String, String)> = Vec::new();
+        for (c, ronda) in [('a', 3), ('f', 1), ('c', 3), ('e', 9)] {
+            ficheros.extend(guardado("TASK-001", c, ronda));
+        }
+        let md_a = ficheros[1].1.clone();
+        ficheros.retain(|(r, _)| !r.contains("revision-ia-cccccccccccc.md"));
+        for (r, t) in &mut ficheros {
+            if r.contains("revision-ia-eeeeeeeeeeee.json") {
+                *t = t.replacen('{', "{\n  \"extra\": 1,", 1);
+            }
+        }
+        let s = EnMemoria(ficheros.into_iter().collect());
+        assert!(md_a.contains("aaaaaaaaaaaa"), "{md_a}");
+        assert_eq!(
+            informes_de_ultima_ronda(&s, "TASK-001"),
+            Ok(vec![md_a, String::new()])
+        );
+        assert_eq!(informes_de_ultima_ronda(&s, "TASK-002"), Ok(Vec::new()));
+    }
+
+    /// TASK-055c criterio 3 (unitario): con el JSON ya publicado y un `.md`
+    /// antiguo sin la seccion de la Regla 4D, repetir el guardado da un solo
+    /// cambio, el del `.md`, con la seccion.
+    #[test]
+    fn aplicar_republica_md_antiguo() {
+        let yo = ana().asignado();
+        let [json, (ruta_md, md_nuevo)] = guardado("TASK-001", 'a', 2);
+        let antiguo = md_nuevo
+            .split_once("\n## Regla 4D")
+            .map(|(antes, _)| antes.to_owned())
+            .unwrap_or_default();
+        assert!(!antiguo.is_empty() && antiguo != md_nuevo);
+        let tarea = md("TASK-001", EN_REVISION, Some(yo), Extra::default());
+        let s = EnMemoria::de_rutas(&[
+            ("TASK-001/tarea.md", tarea),
+            (json.0.as_str(), json.1.clone()),
+            (ruta_md.as_str(), antiguo),
+        ]);
+        let r =
+            GuardarRevision::nueva("TASK-001", &ana(), &informe("TASK-001", 'a', 2)).aplicar(&s);
+        assert_eq!(r, Ok(vec![Cambio::nuevo(ruta_md, md_nuevo)]));
+    }
+}
diff --git a/crates/tc2/src/terminar/mod.rs b/crates/tc2/src/terminar/mod.rs
index 9a0a16e9..8d8269d6 100644
--- a/crates/tc2/src/terminar/mod.rs
+++ b/crates/tc2/src/terminar/mod.rs
@@ -6,7 +6,8 @@
 //!
 //! 1. `fetch`, el estado y quien la lanza; [`Terminar`] en seco: sus
 //!    rechazos (de otra persona, no `en-revision`, `## Resultado` sin
-//!    rellenar) salen sin conectar. Ya
+//!    rellenar, sin la Regla 4D en el ultimo informe de la revision IA con
+//!    `arreglo=tc2 review TASK-NNN`) salen sin conectar. Ya
 //!    `terminada`, salta al paso 5 (repetir converge a `sin-cambios`).
 //! 2. La rama y su base con la guarda de `review`
 //!    ([`revision::rama_y_base`]); `main` y `lote/*`,
@@ -73,9 +74,19 @@ fn paso(e: &revision::Entorno<'_>, id: &str) -> Result<Informe, Informe> {
     let vista = estado::leer(g, dir)?;
     let quien = (e.base.quien)()?;
     let op = Terminar::nueva(id, &quien, e.base.ahora);
-    let cambios = op
-        .aplicar(&vista)
-        .map_err(|f| estado::con_dueno(f.informe(NOMBRE), op.dueno().login()))?;
+    let cambios = op.aplicar(&vista).map_err(|f| {
+        let i = estado::con_dueno(f.informe(NOMBRE), op.dueno().login());
+        // Sin la Regla 4D en el ultimo informe, relanzar `review` lo guarda.
+        let regla_4d = matches!(
+            i.valor("motivo"),
+            Some(ciclo::REGLA_4D_SIN_INFORME | ciclo::REGLA_4D_SIN_SECCION)
+        );
+        if regla_4d {
+            i.con("arreglo", format!("tc2 review {id}"))
+        } else {
+            i
+        }
+    })?;
     // 2 y 3. Si falta terminarla, el merge (o el que ya estaba hecho).
     let mut claves: Vec<(&str, String)> = Vec::new();
     if !cambios.is_empty() {
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-055c/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-055c/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-055c/tarea.md                                    | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/terminar.rs"
````

````
crates/tc2/tests/terminar.rs | 49 +++++++++++++++++++++++++++++++++++++++++++++++--
 1 file changed, 47 insertions(+), 2 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `informe` (crates/tc2/src/estado/prueba.rs:80) ~ `informe` (crates/tc2/src/config/mod.rs:417), `Informe` (crates/tc2/src/contrato.rs:90), `informe` (crates/tc2/src/descarga.rs:157) y 10 mas
- `guardado` (crates/tc2/src/estado/prueba.rs:92) ~ `Guardada` (crates/tc2/src/identidad.rs:182), `Guardado` (crates/tc2/src/revision/mod.rs:379)
- `ficheros` (crates/tc2/src/revision/guardar.rs:68) ~ `fichero` (crates/distribucion/src/lib.rs:142), `Fichero` (crates/tc2/src/confianza/cierre.rs:34), `fichero` (crates/tc2/src/lectura.rs:149) y 2 mas
- `ruta` (crates/tc2/src/revision/guardar.rs:79) ~ `ruta` (crates/tc2/src/estado/frescura.rs:205), `ruta` (crates/tc2/src/hallazgos/orden.rs:128), `ruta` (crates/tc2/src/identidad.rs:221) y 8 mas

