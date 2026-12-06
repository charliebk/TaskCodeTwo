# Peticion de revision — TASK-059 (ronda 1)

- Tarea: TASK-059 — F8-2 Presupuesto de tokens por carril con desglose
- Rama revisada: feature/task-059-f8-2-presupuesto-de-tokens-por-carril-co
- Rama base: develop
- Commit revisado (HEAD): fb55fbb4a5f8f23aa1c55db22134b9ca1f854198
- Fecha: 2026-12-05
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-059 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-059/tarea.md
- tareas/03-en-revision/TASK-059/planificacion/
- crates/tc2/src/carril.rs
- crates/tc2/src/config/claves.rs
- crates/tc2/src/config/mod.rs
- crates/tc2/src/lote/informe.rs
- crates/tc2/src/metricas/agregado.rs
- crates/tc2/src/metricas/fila.rs
- crates/tc2/src/metricas/mod.rs
- crates/tc2/src/metricas/presupuesto.rs
- crates/tc2/src/plan/operacion.rs
- crates/tc2/src/tarea/coste.rs
- crates/tc2/src/tarea/mod.rs
- crates/tc2/src/tarea/modelo.rs
- crates/tc2/tests/metricas.rs

## Commits a revisar (git log develop..HEAD)

````
fb55fbb4 docs(TASK-059): cita el commit en la autorrevision 4D
c6085a60 feat(TASK-059): presupuesto de tokens por carril y desglose en 5 fases
09632383 chore(TASK-059): tarea en curso
````

## Diff de tu dominio (13 fichero(s) de 14; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/carril.rs b/crates/tc2/src/carril.rs
index 5e347240..3dc7be29 100644
--- a/crates/tc2/src/carril.rs
+++ b/crates/tc2/src/carril.rs
@@ -245,6 +245,8 @@ pub struct Politica {
     pub paradas: Vec<Fase>,
     /// Si puede ir en un lote (F1-16).
     pub lote: bool,
+    /// Tope de tokens del carril (F8-2); `None` sin tope.
+    pub presupuesto_tokens: Option<u64>,
 }
 
 impl Politica {
@@ -263,6 +265,7 @@ impl Politica {
                 vec![Fase::MergePr]
             },
             lote: carril != Carril::RiesgoAlto,
+            presupuesto_tokens: None,
         }
     }
 
@@ -286,6 +289,11 @@ impl Politica {
             p.lote = false;
         }
         p.perfil = p.perfil.max(c.perfil.unwrap_or(Perfil::Rapida));
+        // El tope mas estricto gana (menor cifra); sin tope previo, se toma el de la config.
+        p.presupuesto_tokens = match (p.presupuesto_tokens, c.presupuesto_tokens) {
+            (None, t) | (t, None) => t,
+            (Some(a), Some(b)) => Some(a.min(b)),
+        };
         p
     }
 
@@ -306,6 +314,10 @@ impl Politica {
             self.anadir(*f);
         }
         self.lote &= otra.lote;
+        self.presupuesto_tokens = match (self.presupuesto_tokens, otra.presupuesto_tokens) {
+            (None, t) | (t, None) => t,
+            (Some(a), Some(b)) => Some(a.min(b)),
+        };
         self
     }
 }
@@ -344,6 +356,7 @@ pub fn politica(
                     aprobaciones: 1,
                     paradas: vec![Fase::MergePr, Fase::Tag],
                     lote: false,
+                    presupuesto_tokens: None,
                 },
                 "hotfix" if rama.starts_with(crate::tarea::PREFIJO_HOTFIX) => Politica {
                     base: "main",
@@ -353,6 +366,7 @@ pub fn politica(
                     aprobaciones: 1,
                     paradas: vec![Fase::MergePr, Fase::Tag],
                     lote: false,
+                    presupuesto_tokens: None,
                 },
                 _ => return Err("sin-fila"),
             };
@@ -487,6 +501,7 @@ pub fn accion(
 }
 
 #[cfg(test)]
+#[allow(clippy::expect_used, clippy::unwrap_used)]
 mod tests {
     use super::*;
 
@@ -525,6 +540,7 @@ mod tests {
                     revisoras_extra: Vec::new(),
                     lote: None,
                     perfil: None,
+                    presupuesto_tokens: None,
                 },
             );
             x
@@ -585,9 +601,36 @@ mod tests {
             revisoras_extra: Vec::new(),
             lote: None,
             perfil: None,
+            presupuesto_tokens: None,
         }
     }
 
+    /// F8-2: el tope del carril llega a la politica; el mas estricto gana.
+    #[test]
+    fn presupuesto_tokens_del_carril() {
+        let mut cfg = Config::suelo();
+        cfg.politica_carriles.insert(
+            Carril::Fix,
+            PoliticaCarril {
+                presupuesto_tokens: Some(5000),
+                ..pc()
+            },
+        );
+        let p = politica(Carril::Fix, "fix", ("develop", "x"), &cfg)
+            .expect("fix contra develop tiene fila");
+        assert_eq!(p.presupuesto_tokens, Some(5000));
+        assert!(crate::metricas::dictamen(Some(5001), p.presupuesto_tokens).excede());
+        assert!(!crate::metricas::dictamen(Some(5000), p.presupuesto_tokens).excede());
+        // Mutacion: leer lote.presupuesto_tokens no aplica (sigue None en suelo).
+        assert_eq!(
+            Config::suelo()
+                .lote
+                .as_ref()
+                .and_then(|l| l.presupuesto_tokens),
+            None
+        );
+    }
+
     /// Configuraciones validas que endurecen (las de la PoC D de F1-10).
     fn configs() -> Vec<Config> {
         let mut v = vec![Config::suelo()];
diff --git a/crates/tc2/src/config/claves.rs b/crates/tc2/src/config/claves.rs
index a08b493e..cc1d3a90 100644
--- a/crates/tc2/src/config/claves.rs
+++ b/crates/tc2/src/config/claves.rs
@@ -351,6 +351,10 @@ fn politica_de(c: Carril) -> Campo {
                 },
                 "perfil de verificacion; no baja del suelo",
             ),
+            opcional_entero(
+                "presupuesto_tokens",
+                "tope de tokens del carril (suma de fases con dato); ausente, sin tope",
+            ),
         ]),
         "endurece la fila del carril",
     )
diff --git a/crates/tc2/src/config/mod.rs b/crates/tc2/src/config/mod.rs
index 8ccb61f7..9be02537 100644
--- a/crates/tc2/src/config/mod.rs
+++ b/crates/tc2/src/config/mod.rs
@@ -90,6 +90,8 @@ pub struct PoliticaCarril {
     pub lote: Option<bool>,
     /// Perfil, nunca por debajo del suelo.
     pub perfil: Option<Perfil>,
+    /// Tope de tokens (suma de fases con dato) del carril (F8-2); `None` sin tope.
+    pub presupuesto_tokens: Option<u64>,
 }
 
 /// `verificacion` (F1-11, tabla `esquema`).
diff --git a/crates/tc2/src/lote/informe.rs b/crates/tc2/src/lote/informe.rs
index 82a9737b..6b5d1f4d 100644
--- a/crates/tc2/src/lote/informe.rs
+++ b/crates/tc2/src/lote/informe.rs
@@ -259,7 +259,7 @@ mod tests {
 
     const T0: u64 = 1_800_000_000;
 
-    fn fila(id: &str, rondas: Option<u32>, tokens: [Option<u64>; 3]) -> Fila {
+    fn fila(id: &str, rondas: Option<u32>, tokens: [Option<u64>; 5]) -> Fila {
         Fila {
             proyecto: String::new(),
             id: id.to_owned(),
@@ -332,12 +332,16 @@ mod tests {
         ]);
         let fuera = vec![("TASK-009".to_owned(), "plan-sin-firmar")];
         let filas = vec![
-            fila("TASK-001", Some(2), [Some(100), Some(1000), Some(200)]),
-            fila("TASK-002", Some(1), [None, Some(500), None]),
-            fila("TASK-003", Some(3), [None, None, None]),
-            fila("TASK-005", None, [None, Some(50), None]),
+            fila(
+                "TASK-001",
+                Some(2),
+                [Some(100), Some(1000), Some(200), None, None],
+            ),
+            fila("TASK-002", Some(1), [None, Some(500), None, None, None]),
+            fila("TASK-003", Some(3), [None, None, None, None, None]),
+            fila("TASK-005", None, [None, Some(50), None, None, None]),
             // No es del lote: no cuenta.
-            fila("TASK-009", Some(1), [Some(9999), None, None]),
+            fila("TASK-009", Some(1), [Some(9999), None, None, None, None]),
         ];
         (d, fuera, filas)
     }
diff --git a/crates/tc2/src/metricas/agregado.rs b/crates/tc2/src/metricas/agregado.rs
index 7beb701b..c31670b2 100644
--- a/crates/tc2/src/metricas/agregado.rs
+++ b/crates/tc2/src/metricas/agregado.rs
@@ -43,7 +43,7 @@ pub struct GrupoVersion {
     /// Media de sus rondas, con dos decimales.
     pub rondas_media: Option<f64>,
     /// Tokens por fase ([`super::fila::FASES_TOKENS`]).
-    pub tokens: [CifraTokens; 3],
+    pub tokens: [CifraTokens; 5],
 }
 
 /// `x` redondeado a `decimales` como `Math.round` de taskctl (a la mitad,
@@ -81,7 +81,7 @@ fn resumen(version: Option<String>, filas: &[&Fila]) -> GrupoVersion {
         mediana_total_min: mediana(&totales),
         con_revision: rondas.len(),
         rondas_media,
-        tokens: [tok(0), tok(1), tok(2)],
+        tokens: [tok(0), tok(1), tok(2), tok(3), tok(4)],
     }
 }
 
@@ -129,7 +129,7 @@ mod tests {
             curso_min: None,
             revision_min: None,
             rondas,
-            tokens: [None, Some(3), None],
+            tokens: [None, Some(3), None, None, None],
         }
     }
 
diff --git a/crates/tc2/src/metricas/fila.rs b/crates/tc2/src/metricas/fila.rs
index a5167cb9..d91ff28f 100644
--- a/crates/tc2/src/metricas/fila.rs
+++ b/crates/tc2/src/metricas/fila.rs
@@ -24,8 +24,16 @@
 use crate::estimacion::real::{Paso, sin_pausas, ventanas_pausa};
 use crate::tarea::{Cuerpo, Documento, FilaTransicion};
 
-/// Las fases de los tokens, en el orden de [`Fila::tokens`].
-pub const FASES_TOKENS: [&str; 3] = ["diseno", "implementacion", "revision"];
+/// Las fases de los tokens, en el orden de [`Fila::tokens`] (F8-2: cinco
+/// fases; `operaciones_git` guarda bytes de salida de CLI, no usage de
+/// asistente).
+pub const FASES_TOKENS: [&str; 5] = [
+    "diseno",
+    "implementacion",
+    "revision",
+    "verificacion",
+    "operaciones_git",
+];
 
 /// Lo que se mide de una tarea.
 #[derive(Debug, Clone, PartialEq)]
@@ -50,12 +58,12 @@ pub struct Fila {
     pub revision_min: Option<f64>,
     /// Mayor N de los informes de revision.
     pub rondas: Option<u32>,
-    /// Tokens de diseno, implementacion y revision ([`FASES_TOKENS`]).
-    pub tokens: [Option<u64>; 3],
+    /// Tokens (o bytes en `operaciones_git`) por fase ([`FASES_TOKENS`]).
+    pub tokens: [Option<u64>; 5],
 }
 
 impl Fila {
-    /// Los tokens de las 3 fases sumados (las sin registrar no cuentan);
+    /// Los tokens de las fases sumados (las sin registrar no cuentan);
     /// `None` si no hay ninguna registrada.
     pub fn tokens_total(&self) -> Option<u64> {
         self.tokens
@@ -103,18 +111,20 @@ pub fn ronda_de_informe(nombre: &str) -> Option<u32> {
 /// carpeta `revision/` (`informes`).
 pub fn fila(proyecto: &str, doc: &Documento, informes: &[&str]) -> Fila {
     let (id, estado, tokens, cuerpo) = match doc {
+        // Formato 1 (0.16): solo tres fases; las dos de F8-2 quedan sin dato.
         Documento::Formato1(t, c) => (
             &t.id,
             &t.estado,
-            [t.tokens_diseno, t.tokens_implementacion, t.tokens_revision],
-            c,
-        ),
-        Documento::Formato2(t, c) => (
-            &t.id,
-            &t.estado,
-            [t.tokens_diseno, t.tokens_implementacion, t.tokens_revision],
+            [
+                t.tokens_diseno,
+                t.tokens_implementacion,
+                t.tokens_revision,
+                None,
+                None,
+            ],
             c,
         ),
+        Documento::Formato2(t, c) => (&t.id, &t.estado, t.tokens_por_fase(), c),
     };
     let rondas = informes
         .iter()
@@ -222,7 +232,8 @@ pub(crate) mod tests {
         assert_eq!(f.curso_min, Some(50.0));
         assert_eq!(f.revision_min, Some(80.0));
         assert_eq!(f.total_min, Some(140.0));
-        assert_eq!(f.tokens, [None, Some(1000), None]);
+        assert_eq!(f.tokens, [None, Some(1000), None, None, None]);
+        assert_eq!(f.tokens_total(), Some(1000));
         assert_eq!(f.rondas, None);
         let d = doc_016(&[
             ("2026-11-01T09:00:00Z", "plan", "0.16.1"),
@@ -269,6 +280,21 @@ pub(crate) mod tests {
         Ok(())
     }
 
+    /// F8-2: las cinco fases del frontmatter 2 y el total.
+    #[test]
+    fn fila_cinco_fases_y_total() -> Result<(), ErrorTarea> {
+        let mut t = "---\nformato: 2\nid: TASK-059\ntitulo: \"x\"\ntipo: feature\nsprint: 8\netiquetas: []\ncomplejidad: null\ncarril: null\nestado: terminada\nmotivo: null\nplan_aprobado: false\nrama: null\nasignado_a: null\nroles:\n  diseno: {modelo: null, skills: [], regla: null}\n  implementacion: {modelo: null, skills: [], regla: null}\n  revision: {agente: null, modelo: null, skills: [], regla: null}\nestimacion: null\ntokens_diseno: 10\ntokens_implementacion: 20\ntokens_revision: 30\ntokens_verificacion: 40\ntokens_operaciones_git: 50\ncreado: 2026-12-05\nactualizado: 2026-12-05\ndependencias: []\n---\n## Objetivo\n\nx.\n".to_owned();
+        // Sin finish no hay version; basta el desglose.
+        let d = crate::tarea::leer(&t)?;
+        let f = fila("p", &d, &[]);
+        assert_eq!(f.tokens, [Some(10), Some(20), Some(30), Some(40), Some(50)]);
+        assert_eq!(f.tokens_total(), Some(150));
+        // Mutacion: seguir en 3 fases dejaria total 60.
+        assert_ne!(f.tokens_total(), Some(60));
+        let _ = &mut t;
+        Ok(())
+    }
+
     #[test]
     fn rondas_por_el_mayor_informe() -> Result<(), ErrorTarea> {
         let d = doc_016(&[("2026-11-01T10:00:00Z", "finish", "0.16.1")])?;
diff --git a/crates/tc2/src/metricas/mod.rs b/crates/tc2/src/metricas/mod.rs
index 7325a4ab..74a901ec 100644
--- a/crates/tc2/src/metricas/mod.rs
+++ b/crates/tc2/src/metricas/mod.rs
@@ -19,6 +19,7 @@
 pub mod agregado;
 pub mod fila;
 pub mod fuente;
+pub mod presupuesto;
 
 use std::path::{Path, PathBuf};
 
@@ -32,6 +33,7 @@ use crate::i18n::{Idioma, Mensaje};
 
 pub use agregado::{CifraTokens, GrupoVersion, por_version};
 pub use fila::{FASES_TOKENS, Fila, fila};
+pub use presupuesto::{Dictamen, SIN_FUENTE, dictamen};
 
 /// Nombre de la orden.
 pub const NOMBRE: &str = "metricas";
diff --git a/crates/tc2/src/metricas/presupuesto.rs b/crates/tc2/src/metricas/presupuesto.rs
new file mode 100644
index 00000000..ba47c05a
--- /dev/null
+++ b/crates/tc2/src/metricas/presupuesto.rs
@@ -0,0 +1,100 @@
+//! Presupuesto de tokens por carril (F8-2): gasto frente a tope.
+//!
+//! Puro. No lee config ni ficheros: quien llama pasa el gasto
+//! ([`crate::metricas::Fila::tokens_total`] o la suma que corresponda) y el
+//! tope de `politica_carriles.<carril>.presupuesto_tokens`. Distinto del
+//! tope del lote (`lote.presupuesto_tokens`): este es por tarea y carril.
+
+/// Resultado de comparar el gasto con el tope del carril.
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+pub enum Dictamen {
+    /// Sin tope en el carril: no se juzga.
+    SinTope,
+    /// Hay tope y el gasto no lo supera (gasto ausente cuenta como 0).
+    Dentro {
+        /// Tokens gastados (0 si no habia dato).
+        gasto: u64,
+        /// Tope del carril.
+        tope: u64,
+    },
+    /// Hay tope y el gasto lo supera.
+    Excede {
+        /// Tokens gastados.
+        gasto: u64,
+        /// Tope del carril.
+        tope: u64,
+    },
+}
+
+impl Dictamen {
+    /// Si el gasto supera el tope.
+    pub fn excede(self) -> bool {
+        matches!(self, Self::Excede { .. })
+    }
+}
+
+/// Compara `gasto` (`None` = sin registrar, cuenta 0 frente al tope) con
+/// `tope` (`None` = sin presupuesto en el carril).
+pub fn dictamen(gasto: Option<u64>, tope: Option<u64>) -> Dictamen {
+    let Some(tope) = tope else {
+        return Dictamen::SinTope;
+    };
+    let gasto = gasto.unwrap_or(0);
+    if gasto > tope {
+        Dictamen::Excede { gasto, tope }
+    } else {
+        Dictamen::Dentro { gasto, tope }
+    }
+}
+
+/// Motivo cerrado cuando no hay fuente de tokens del host (Grok Build u
+/// otro sin JSONL). No es 0: quien mide no inventa.
+pub const SIN_FUENTE: &str = "sin-fuente";
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    #[test]
+    fn sin_tope_no_juzga() {
+        assert_eq!(dictamen(Some(9_000_000), None), Dictamen::SinTope);
+        assert!(!dictamen(Some(1), None).excede());
+    }
+
+    #[test]
+    fn dentro_y_excede() {
+        assert_eq!(
+            dictamen(Some(100), Some(100)),
+            Dictamen::Dentro {
+                gasto: 100,
+                tope: 100
+            }
+        );
+        assert_eq!(
+            dictamen(Some(101), Some(100)),
+            Dictamen::Excede {
+                gasto: 101,
+                tope: 100
+            }
+        );
+        assert_eq!(
+            dictamen(None, Some(100)),
+            Dictamen::Dentro {
+                gasto: 0,
+                tope: 100
+            }
+        );
+    }
+
+    /// Mutacion: tratar ausencia de gasto como tope (siempre dentro) o como
+    /// exceder; la regla es 0.
+    #[test]
+    fn sin_gasto_cuenta_cero() {
+        assert!(!dictamen(None, Some(1)).excede());
+        assert!(!dictamen(None, Some(0)).excede());
+        assert_eq!(
+            dictamen(None, Some(0)),
+            Dictamen::Dentro { gasto: 0, tope: 0 }
+        );
+    }
+}
diff --git a/crates/tc2/src/plan/operacion.rs b/crates/tc2/src/plan/operacion.rs
index c8b326c6..8a106452 100644
--- a/crates/tc2/src/plan/operacion.rs
+++ b/crates/tc2/src/plan/operacion.rs
@@ -749,6 +749,7 @@ mod tests {
                 revisoras_extra: Vec::new(),
                 lote: None,
                 perfil: None,
+                presupuesto_tokens: None,
             },
         );
         for (por_complejidad, tipo, config, esperado) in [
diff --git a/crates/tc2/src/tarea/coste.rs b/crates/tc2/src/tarea/coste.rs
index 6a6623bd..e946b8cb 100644
--- a/crates/tc2/src/tarea/coste.rs
+++ b/crates/tc2/src/tarea/coste.rs
@@ -239,10 +239,19 @@ fn tokens_de<'t>(t: &'t mut Tarea, fase: &str) -> Option<&'t mut Option<u64>> {
         0 => Some(&mut t.tokens_diseno),
         1 => Some(&mut t.tokens_implementacion),
         2 => Some(&mut t.tokens_revision),
+        3 => Some(&mut t.tokens_verificacion),
+        4 => Some(&mut t.tokens_operaciones_git),
         _ => None,
     }
 }
 
+/// Suma `bytes` de salida de operaciones Git al campo
+/// `tokens_operaciones_git` (F8-2 / D3a cifra 2). No usa la transcripcion.
+pub fn anotar_operaciones_git(t: &mut Tarea, bytes: u64) {
+    let slot = t.tokens_operaciones_git.get_or_insert(0);
+    *slot = slot.saturating_add(bytes);
+}
+
 impl Coste {
     /// Anade a `cuerpo` la fila de lo que crecio la sesion desde lo ya
     /// anotado (con fecha `fecha`, `AAAA-MM-DDTHH:MM:SSZ`) y lo suma a
@@ -333,6 +342,16 @@ mod tests {
         }
     }
 
+    /// F8-2: los bytes de CLI no pasan por la transcripcion.
+    #[test]
+    fn anotar_operaciones_git_suma_bytes() {
+        let mut t = Tarea::nueva("TASK-001", "x", "2026-12-05");
+        anotar_operaciones_git(&mut t, 100);
+        anotar_operaciones_git(&mut t, 50);
+        assert_eq!(t.tokens_operaciones_git, Some(150));
+        assert_eq!(t.tokens_implementacion, None);
+    }
+
     /// C1: la primera vez, una fila `sesion:<id>` de 11 columnas al final
     /// del cuerpo (seccion nueva) y `tokens_implementacion` con su total,
     /// en el mismo `tarea.md`.
diff --git a/crates/tc2/src/tarea/mod.rs b/crates/tc2/src/tarea/mod.rs
index e218a38a..19c38047 100644
--- a/crates/tc2/src/tarea/mod.rs
+++ b/crates/tc2/src/tarea/mod.rs
@@ -18,7 +18,7 @@ pub(crate) mod yaml;
 
 use std::fmt;
 
-pub use coste::{Aplicado, Coste, FASE_PAUSA, FilaCoste, Uso};
+pub use coste::{Aplicado, Coste, FASE_PAUSA, FilaCoste, Uso, anotar_operaciones_git};
 pub use cuerpo::{
     Autorrevision4d, Cuerpo, FilaTransicion, PAUSA, REANUDAR, Retomada, Seccion, Transicion,
 };
diff --git a/crates/tc2/src/tarea/modelo.rs b/crates/tc2/src/tarea/modelo.rs
index f0ef7bdc..72906efd 100644
--- a/crates/tc2/src/tarea/modelo.rs
+++ b/crates/tc2/src/tarea/modelo.rs
@@ -70,7 +70,14 @@ pub(crate) const CLAVES: [&str; 21] = [
 /// Claves opcionales del formato 2: si faltan valen `null` y solo se
 /// escriben con valor, despues de `dependencias` (adenda de TASK-029 a F1-9:
 /// una tarea de antes se lee y se reescribe byte a byte igual).
-pub(crate) const OPCIONALES: [&str; 2] = ["lote", "base"];
+/// `tokens_verificacion` y `tokens_operaciones_git` (F8-2) van aqui para no
+/// romper la ida y vuelta de tareas anteriores a esa tarea.
+pub(crate) const OPCIONALES: [&str; 4] = [
+    "lote",
+    "base",
+    "tokens_verificacion",
+    "tokens_operaciones_git",
+];
 
 /// Prefijo de la rama de un lote (ADR F1-3, prefijo reservado; F1-16).
 pub const PREFIJO_LOTE: &str = "lote/";
@@ -392,6 +399,10 @@ pub struct Tarea {
     pub tokens_diseno: Option<u64>,
     pub tokens_implementacion: Option<u64>,
     pub tokens_revision: Option<u64>,
+    /// Tokens de la fase verificacion (F8-2); opcional.
+    pub tokens_verificacion: Option<u64>,
+    /// Bytes de salida de operaciones Git (F8-2 / D3a cifra 2); opcional.
+    pub tokens_operaciones_git: Option<u64>,
     pub creado: String,
     pub actualizado: String,
     pub dependencias: Vec<String>,
@@ -408,6 +419,19 @@ pub struct Tarea {
     desconocidas: Vec<(String, String)>,
 }
 
+impl Tarea {
+    /// Los cinco valores de [`crate::metricas::FASES_TOKENS`] en ese orden.
+    pub fn tokens_por_fase(&self) -> [Option<u64>; 5] {
+        [
+            self.tokens_diseno,
+            self.tokens_implementacion,
+            self.tokens_revision,
+            self.tokens_verificacion,
+            self.tokens_operaciones_git,
+        ]
+    }
+}
+
 #[derive(Deserialize)]
 struct CrudoV2 {
     formato: Option<u32>,
@@ -428,6 +452,8 @@ struct CrudoV2 {
     tokens_diseno: Option<u64>,
     tokens_implementacion: Option<u64>,
     tokens_revision: Option<u64>,
+    tokens_verificacion: Option<u64>,
+    tokens_operaciones_git: Option<u64>,
     creado: Option<String>,
     actualizado: Option<String>,
     dependencias: Option<Vec<String>>,
@@ -617,6 +643,8 @@ impl Tarea {
             tokens_diseno: None,
             tokens_implementacion: None,
             tokens_revision: None,
+            tokens_verificacion: None,
+            tokens_operaciones_git: None,
             creado: fecha.to_owned(),
             actualizado: fecha.to_owned(),
             dependencias: Vec::new(),
@@ -660,6 +688,8 @@ impl Tarea {
                 ("tokens_diseno", Canon::EnteroONull),
                 ("tokens_implementacion", Canon::EnteroONull),
                 ("tokens_revision", Canon::EnteroONull),
+                ("tokens_verificacion", Canon::EnteroONull),
+                ("tokens_operaciones_git", Canon::EnteroONull),
             ],
         )?;
         let c: CrudoV2 = yaml::decodificar(&partes.yaml())?;
@@ -717,6 +747,8 @@ impl Tarea {
             tokens_diseno: c.tokens_diseno,
             tokens_implementacion: c.tokens_implementacion,
             tokens_revision: c.tokens_revision,
+            tokens_verificacion: c.tokens_verificacion,
+            tokens_operaciones_git: c.tokens_operaciones_git,
             creado: fecha("creado", exigir("creado", c.creado)?)?,
             actualizado: fecha("actualizado", exigir("actualizado", c.actualizado)?)?,
             dependencias: exigir("dependencias", c.dependencias)?
@@ -808,6 +840,20 @@ impl Tarea {
             "tokens_revision",
             &yaml::numero(self.tokens_revision),
         );
+        if self.tokens_verificacion.is_some() {
+            linea(
+                &mut s,
+                "tokens_verificacion",
+                &yaml::numero(self.tokens_verificacion),
+            );
+        }
+        if self.tokens_operaciones_git.is_some() {
+            linea(
+                &mut s,
+                "tokens_operaciones_git",
+                &yaml::numero(self.tokens_operaciones_git),
+            );
+        }
         linea(&mut s, "creado", &yaml::cadena(&self.creado));
         linea(&mut s, "actualizado", &yaml::cadena(&self.actualizado));
         linea(&mut s, "dependencias", &yaml::lista(&self.dependencias));
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-059/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-059/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-059/tarea.md                                    | 7 ++++++-
 3 files changed, 6 insertions(+), 1 deletion(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/metricas.rs"
````

````
crates/tc2/tests/metricas.rs | 15 ++++++++++++---
 1 file changed, 12 insertions(+), 3 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `fila` (crates/tc2/src/lote/informe.rs:262) ~ `fila` (crates/tc2/src/auto/fase.rs:248), `fila` (crates/tc2/src/ciclo/operacion.rs:532), `Fila` (crates/tc2/src/doctor/capacidades.rs:49) y 9 mas
- `Dictamen` (crates/tc2/src/metricas/presupuesto.rs:10) ~ `Dictamen` (crates/tc2/src/hallazgos/mod.rs:1393)
- `dictamen` (crates/tc2/src/metricas/presupuesto.rs:38) ~ `Dictamen` (crates/tc2/src/hallazgos/mod.rs:1393)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `Dictamen` (crates/tc2/src/metricas/presupuesto.rs:10) ~ `dictamen` (crates/tc2/src/metricas/presupuesto.rs:38)

