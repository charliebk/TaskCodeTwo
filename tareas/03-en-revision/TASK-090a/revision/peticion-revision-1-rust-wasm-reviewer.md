# Peticion de revision — TASK-090a (ronda 1)

- Tarea: TASK-090a — error guardado al cerrar y resumen de finish (parte a de TASK-090)
- Rama revisada: feature/task-090-f8-7-metricas-finales-de-cada-tarea-y-de
- Rama base: develop
- Commit revisado (HEAD): 4a63f6fc2da6ede0da8c819e480ef4f46718f114
- Fecha: 2026-12-09
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-090a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-090a/tarea.md
- tareas/03-en-revision/TASK-090a/planificacion/
- crates/tc2/src/ciclo/operacion.rs
- crates/tc2/src/estimacion/duracion.rs
- crates/tc2/src/estimacion/estimar.rs
- crates/tc2/src/estimacion/mod.rs
- crates/tc2/src/i18n/catalogo/metricas.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/metricas/fuente.rs
- crates/tc2/src/metricas/mod.rs
- crates/tc2/src/metricas/resumen.rs
- crates/tc2/src/tarea/cuerpo.rs
- crates/tc2/src/terminar/mod.rs
- crates/tc2/tests/terminar.rs

## Commits a revisar (git log develop..HEAD)

````
4a63f6fc chore(TASK-090a): autorrevision
7c0eb7b6 test(TASK-090a): quita una asercion que no podia fallar
dafcaf85 feat(TASK-090a): finish escribe ## Duracion y da el resumen de la tarea
57a0eca4 chore(TASK-090a): tarea en curso
````

## Diff de tu dominio (12 fichero(s) de 12; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/ciclo/operacion.rs b/crates/tc2/src/ciclo/operacion.rs
index 32bd2914..80371b8e 100644
--- a/crates/tc2/src/ciclo/operacion.rs
+++ b/crates/tc2/src/ciclo/operacion.rs
@@ -38,12 +38,13 @@
 //!   alta sin la seccion `## Regla 4D` completa, `motivo=regla-4d-sin-seccion`
 //!   (TASK-055c, [`informes_de_ultima_ronda`]). Exige red.
 
-use std::cell::Cell;
+use std::cell::{Cell, RefCell};
 
 use crate::estado::{
     AnotacionConDueno, Cambio, Dueno, Estado, Fallo, Operacion, cambio_de_fase, por_estado,
     tarea_propia,
 };
+use crate::estimacion::{Commits, duracion, error_de_tarea};
 use crate::fecha::instante;
 use crate::hallazgos::regla_4d_completa;
 use crate::i18n::Mensaje;
@@ -137,9 +138,22 @@ impl Lanzada {
 
     /// El `tarea.md` con `actualizado` de hoy y la fila `fase`, con el modo
     /// congelado en `plan` ([`modo_de_fila`]).
-    pub(super) fn escribir(&self, mut t: Tarea, mut cuerpo: Cuerpo, fase: &str) -> Vec<Cambio> {
+    pub(super) fn escribir(&self, t: Tarea, cuerpo: Cuerpo, fase: &str) -> Vec<Cambio> {
+        self.escribir_con(t, cuerpo, fase, |_, _| {})
+    }
+
+    /// Como [`Lanzada::escribir`], y antes de escribir `despues` ve la tarea
+    /// y el cuerpo ya con la fila `fase` y puede tocar el cuerpo (el
+    /// `## Duracion` de `finish`, F8-7).
+    pub(super) fn escribir_con(
+        &self,
+        mut t: Tarea,
+        mut cuerpo: Cuerpo,
+        fase: &str,
+        despues: impl FnOnce(&Tarea, &mut Cuerpo),
+    ) -> Vec<Cambio> {
         let modo = modo_de_fila(&cuerpo);
-        vec![cambio_de_fase(
+        let mut cambio = cambio_de_fase(
             &self.id,
             &mut t,
             &mut cuerpo,
@@ -147,7 +161,10 @@ impl Lanzada {
             fase,
             &modo,
             self.decidido_por,
-        )]
+        );
+        despues(&t, &mut cuerpo);
+        cambio.contenido = t.escribir(&cuerpo);
+        vec![cambio]
     }
 
     /// El `tarea.md` con `actualizado` de hoy y sin fila nueva.
@@ -223,22 +240,55 @@ impl Operacion for Descartar {
 
 /// Terminar la tarea `id` tras su merge en `develop` (F7-1, TASK-054):
 /// de `en-revision` a `terminada` con su fila `finish`, la fase que ya leen
-/// la estimacion y las metricas. El resto del `tarea.md`, incluido un
+/// la estimacion y las metricas, y en el mismo commit su `## Duracion`
+/// (F8-7, TASK-090a): la estimacion guardada frente al real, medido con la
+/// fila `finish` ya puesta. El resto del `tarea.md`, incluido un
 /// `## Resultado` ya escrito, byte a byte: exigirlo es F7-2.
 #[derive(Debug)]
 pub struct Terminar {
     pub(super) base: Lanzada,
+    /// Los commits de `develop` para el real (un `git log` leido antes de
+    /// la transaccion, como en `start`); sin ellos, `historia: sin-log`.
+    commits: Commits,
+    /// La tarea escrita en el ultimo intento (para el resumen de `finish`).
+    escrito: RefCell<Option<(Tarea, Cuerpo)>>,
 }
 
 impl Terminar {
     /// El cierre de `id` por `quien` en el instante `ahora` (segundos desde
     /// 1970, UTC).
     pub fn nueva(id: &str, quien: &Quien, ahora: u64) -> Self {
+        Self::con_base(Lanzada::nueva(
+            id,
+            quien.asignado(),
+            quien.decidido_por(),
+            ahora,
+        ))
+    }
+
+    /// Sin commits leidos: el real sale de `tarea.md` y `## Duracion` lo
+    /// dice (`historia: sin-log`) hasta [`Terminar::con_commits`].
+    fn con_base(base: Lanzada) -> Self {
         Self {
-            base: Lanzada::nueva(id, quien.asignado(), quien.decidido_por(), ahora),
+            base,
+            commits: Commits::sin_log(),
+            escrito: RefCell::new(None),
         }
     }
 
+    /// Los commits de `develop` para medir el real (F8-7).
+    #[must_use]
+    pub fn con_commits(mut self, commits: Commits) -> Self {
+        self.commits = commits;
+        self
+    }
+
+    /// La tarea como quedo escrita en el ultimo intento (`None` si no se
+    /// escribio: ya estaba terminada o se rechazo).
+    pub fn escrito(&self) -> Option<(Tarea, Cuerpo)> {
+        self.escrito.borrow().clone()
+    }
+
     /// Quien lleva la tarea si la rechazo por ser de otra persona (para
     /// [`crate::estado::con_dueno`] desde `finish`).
     pub(crate) fn dueno(&self) -> &Dueno {
@@ -292,7 +342,16 @@ impl Operacion for Terminar {
             ));
         }
         TERMINADA.clone_into(&mut t.estado);
-        Ok(self.base.escribir(t, cuerpo, TERMINAR))
+        let id = &self.base.id;
+        let cambios = self.base.escribir_con(t, cuerpo, TERMINAR, |t, c| {
+            let medida = error_de_tarea(t, c, self.commits.de_tarea(id));
+            c.poner_seccion(
+                duracion::SECCION,
+                duracion::escribir(&medida, !self.commits.leido()),
+            );
+            self.escrito.replace(Some((t.clone(), c.clone())));
+        });
+        Ok(cambios)
     }
 }
 
@@ -475,9 +534,12 @@ pub fn desde_anotacion(a: &str) -> Option<Box<dyn Operacion>> {
             base: Lanzada::nueva(id, asignado, "agente", crate::fecha::ahora()),
             motivo: resto.to_owned(),
         })),
-        TERMINAR => Some(Box::new(Terminar {
-            base: Lanzada::nueva(id, asignado, "agente", resto.parse().ok()?),
-        })),
+        TERMINAR => Some(Box::new(Terminar::con_base(Lanzada::nueva(
+            id,
+            asignado,
+            "agente",
+            resto.parse().ok()?,
+        )))),
         PAUSA | REANUDAR => {
             let campos: Vec<&str> = resto.split('|').collect();
             let ahora: u64 = campos.first()?.parse().ok()?;
@@ -586,6 +648,10 @@ mod tests {
         crate::estado::prueba::fila(fase, "agente")
     }
 
+    /// El `## Duracion` de una tarea sin `estimacion` cerrada sin `git log`
+    /// (TASK-090a, criterio 3: el motivo, sin cifras).
+    const SIN_DURACION: &str = "## Duracion\n\nmotivo: sin-estimacion\nhistoria: sin-log\n\n";
+
     /// C1 (unitario): desde cada estado de origen, `estado: descartada`, el
     /// motivo, `actualizado` y la fila; asignado, rama y el resto, igual.
     #[test]
@@ -665,6 +731,7 @@ mod tests {
         let esperado = antes
             .replace("estado: \"en-revision\"", "estado: \"terminada\"")
             .replace("actualizado: \"2026-11-01\"", "actualizado: \"2026-11-17\"")
+            .replace("## Transiciones", &format!("{SIN_DURACION}## Transiciones"))
             + &fila("finish");
         assert_eq!(texto(&r), esperado);
         assert!(op.exige_red());
@@ -689,6 +756,69 @@ mod tests {
         assert!(desde_anotacion("finish|TASK-001|7|ana|x").is_none());
     }
 
+    /// TASK-090a, criterios 2 y 3 (unitario): con estimacion y real, el
+    /// commit de cierre lleva `terminada`, la fila `finish` y `## Duracion`
+    /// antes de `## Transiciones`, con las fases, `total` y `agente`
+    /// (estimado el del plan, real el total); con los commits leidos, sin
+    /// `historia: sin-log`. Sin `review`, el motivo y ninguna cifra.
+    #[test]
+    fn terminar_escribe_duracion_en_el_commit_de_cierre() {
+        let est = "estimacion:\n  calculada: \"2026-11-10\"\n  nivel: \"fase\"\n  n: 5\n  por_fase: {implementacion: [30, 50], rondas: [10, 20]}\n  total: [45, 80]\n  agente: 50\n";
+        let fila_en = |hace: u64, fase: &str| {
+            format!(
+                "| {} | {fase} | manual | persona | 0.1 |\n",
+                crate::fecha::instante(AHORA - hace)
+            )
+        };
+        let base = md("TASK-001", "en-revision", Some(ana().asignado()))
+            .replace("estimacion: null\n", est)
+            .replace(
+                "<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>",
+                "Hecho.\n\n- sin hallazgos",
+            );
+        let con_review = format!(
+            "{base}{}{}",
+            fila_en(3600, "start"),
+            fila_en(1200, "review")
+        );
+        let log = format!(
+            "{}\u{1f}\u{1f}{}\u{1f}feat(TASK-001): a\n",
+            "a".repeat(40),
+            AHORA - 1800
+        );
+        let op = Terminar::nueva("TASK-001", &ana(), AHORA).con_commits(Commits::de_log(&log));
+        let escrito = texto(&op.aplicar(&con_informes(con_review, &[('a', 1)])));
+        assert!(escrito.contains("estado: \"terminada\""), "{escrito}");
+        assert!(escrito.ends_with(&fila("finish")), "{escrito}");
+        let d = escrito.find("## Duracion").unwrap_or(usize::MAX);
+        let t = escrito.find("## Transiciones");
+        assert!(t.is_some_and(|t| d < t), "{escrito}");
+        let leida = duracion::leer(&Cuerpo::leer(&escrito)).unwrap_or_default();
+        let fases: Vec<&str> = leida.filas.iter().map(|f| f.fase.as_str()).collect();
+        assert_eq!(
+            fases,
+            ["implementacion", "rondas", "total", "agente"],
+            "{escrito}"
+        );
+        let (total, agente) = (leida.fila("total"), leida.fila("agente"));
+        assert_eq!(agente.map(|a| a.estimado), Some(50));
+        assert_eq!(agente.map(|a| a.real), total.map(|t| t.real));
+        assert!(leida.motivo.is_none() && !leida.sin_log, "{escrito}");
+        let estado_escrito = op.escrito().map(|(t, _)| t.estado);
+        assert_eq!(estado_escrito.as_deref(), Some(TERMINADA));
+
+        let sin_review = format!("{base}{}", fila_en(3600, "start"));
+        let op = Terminar::nueva("TASK-001", &ana(), AHORA);
+        let escrito = texto(&op.aplicar(&con_informes(sin_review, &[('a', 1)])));
+        let leida = duracion::leer(&Cuerpo::leer(&escrito)).unwrap_or_default();
+        assert_eq!(
+            leida.motivo.as_deref(),
+            Some("sin-real:sin-review"),
+            "{escrito}"
+        );
+        assert!(leida.filas.is_empty() && leida.sin_log, "{escrito}");
+    }
+
     /// TASK-055a (unitario): `en-revision` sin `## Resultado`, con la
     /// seccion en blanco o con el hueco de la plantilla sale `rechazada
     /// motivo=resultado-sin-rellenar` sin escribir; relleno, pasa a
@@ -718,6 +848,7 @@ mod tests {
         let esperado = relleno
             .replace("estado: \"en-revision\"", "estado: \"terminada\"")
             .replace("actualizado: \"2026-11-01\"", "actualizado: \"2026-11-17\"")
+            .replace("## Transiciones", &format!("{SIN_DURACION}## Transiciones"))
             + &fila("finish");
         let escrito = texto(&r);
         assert_eq!(escrito, esperado);
diff --git a/crates/tc2/src/estimacion/duracion.rs b/crates/tc2/src/estimacion/duracion.rs
new file mode 100644
index 00000000..aec24741
--- /dev/null
+++ b/crates/tc2/src/estimacion/duracion.rs
@@ -0,0 +1,189 @@
+//! La seccion `## Duracion` de `tarea.md` (F8-7; ADR F1-9 y F1-17 D4a): el
+//! error de la estimacion guardada frente al real, que `finish` escribe al
+//! cerrar y que las metricas leen. Este modulo es el unico dueno del
+//! formato:
+//!
+//! ```text
+//! ## Duracion
+//!
+//! | fase | estimado_min | real_min | error_min | relativo | razon |
+//! |---|---|---|---|---|---|
+//! | implementacion | 52 | 40 | 12 | 0.30 | 1.30 |
+//! | total | 96 | 70 | 26 | 0.37 | 1.37 |
+//! | agente | 60 | 70 | 10 | 0.14 | 0.86 |
+//! ```
+//!
+//! Sin cifras, `motivo: <sin-estimacion|sin-real:<causa>|...>` en vez de la
+//! tabla (nunca ceros inventados); si el `git log` fallo, ademas
+//! `historia: sin-log`.
+
+use super::{ErrorFase, Medida, SIN_LOG, SinError, minutos};
+use crate::tarea::Cuerpo;
+
+/// Titulo de la seccion.
+pub const SECCION: &str = "Duracion";
+
+const CABECERA: &str = "| fase | estimado_min | real_min | error_min | relativo | razon |";
+const SEPARADOR: &str = "|---|---|---|---|---|---|";
+const MOTIVO: &str = "motivo: ";
+const HISTORIA: &str = "historia: ";
+
+/// Una fila de la tabla: minutos enteros y las dos razones con dos
+/// decimales.
+#[derive(Debug, Clone, PartialEq)]
+pub struct FilaDuracion {
+    /// `implementacion`, `rondas`, `cierre`, `total` o `agente`.
+    pub fase: String,
+    pub estimado: u64,
+    pub real: u64,
+    pub error: u64,
+    /// |estimado - real| / real.
+    pub relativo: f64,
+    /// estimado / real.
+    pub razon: f64,
+}
+
+/// Lo que dice `## Duracion`.
+#[derive(Debug, Clone, PartialEq, Default)]
+pub struct Duracion {
+    /// Las filas, en el orden escrito (vacias si hay motivo).
+    pub filas: Vec<FilaDuracion>,
+    /// Por que no hay cifras.
+    pub motivo: Option<String>,
+    /// El real se midio sin los commits de `develop`.
+    pub sin_log: bool,
+}
+
+impl Duracion {
+    /// La fila de `fase`.
+    pub fn fila(&self, fase: &str) -> Option<&FilaDuracion> {
+        self.filas.iter().find(|f| f.fase == fase)
+    }
+}
+
+fn fila_de(x: &ErrorFase) -> String {
+    format!(
+        "| {} | {} | {} | {} | {:.2} | {:.2} |\n",
+        x.fase,
+        minutos(x.estimado),
+        minutos(x.real),
+        minutos(x.absoluto),
+        x.relativo,
+        x.razon
+    )
+}
+
+/// La seccion entera (con su titulo y la linea en blanco final) de la
+/// medida `m` de [`super::error_de_tarea`].
+pub fn escribir(m: &Result<Medida, SinError>, sin_log: bool) -> String {
+    let mut t = format!("## {SECCION}\n\n");
+    match m {
+        Ok(m) => {
+            t.push_str(&format!("{CABECERA}\n{SEPARADOR}\n"));
+            for x in m.errores.iter().chain(&m.agente) {
+                t.push_str(&fila_de(x));
+            }
+        }
+        Err(e) => t.push_str(&format!("{MOTIVO}{}\n", e.motivo())),
+    }
+    if sin_log {
+        t.push_str(&format!("{HISTORIA}{SIN_LOG}\n"));
+    }
+    t.push('\n');
+    t
+}
+
+fn leer_fila(linea: &str) -> Option<FilaDuracion> {
+    let celdas: Vec<&str> = linea
+        .trim()
+        .strip_prefix('|')?
+        .strip_suffix('|')?
+        .split('|')
+        .map(str::trim)
+        .collect();
+    let [fase, estimado, real, error, relativo, razon] = celdas.as_slice() else {
+        return None;
+    };
+    Some(FilaDuracion {
+        fase: (*fase).to_owned(),
+        estimado: estimado.parse().ok()?,
+        real: real.parse().ok()?,
+        error: error.parse().ok()?,
+        relativo: relativo.parse().ok()?,
+        razon: razon.parse().ok()?,
+    })
+}
+
+/// `## Duracion` de `c`, si la tiene. Las lineas que no son de la forma se
+/// ignoran.
+pub fn leer(c: &Cuerpo) -> Option<Duracion> {
+    let s = c.seccion(SECCION)?;
+    let mut d = Duracion::default();
+    for linea in s.texto.lines() {
+        let l = linea.trim();
+        if let Some(m) = l.strip_prefix(MOTIVO) {
+            d.motivo = Some(m.trim().to_owned());
+        } else if l.strip_prefix(HISTORIA).map(str::trim) == Some(SIN_LOG) {
+            d.sin_log = true;
+        } else if l != CABECERA && l != SEPARADOR {
+            d.filas.extend(leer_fila(l));
+        }
+    }
+    Some(d)
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+    use crate::estimacion::Descarte;
+    use crate::estimacion::estimar::error_fase;
+
+    fn con(texto: &str) -> Cuerpo {
+        let mut c = Cuerpo::con_enunciado("Algo", &["a".to_owned()]);
+        c.poner_seccion(SECCION, texto.to_owned());
+        c
+    }
+
+    /// TASK-090a, criterio 2: lo que se escribe se lee igual (minutos
+    /// enteros, razones con dos decimales, la fila del agente al final).
+    #[test]
+    fn escribir_y_leer_la_tabla() {
+        let m = Medida {
+            errores: vec![
+                error_fase("implementacion", 52.0, 40.0),
+                error_fase("total", 96.0, 70.0),
+            ],
+            agente: Some(error_fase("agente", 60.0, 70.0)),
+        };
+        let texto = escribir(&Ok(m), false);
+        assert!(
+            texto.contains("| implementacion | 52 | 40 | 12 | 0.30 | 1.30 |\n"),
+            "{texto}"
+        );
+        let d = leer(&con(&texto)).unwrap_or_default();
+        assert_eq!(d.motivo, None);
+        assert!(!d.sin_log);
+        let fases: Vec<&str> = d.filas.iter().map(|f| f.fase.as_str()).collect();
+        assert_eq!(fases, ["implementacion", "total", "agente"]);
+        assert_eq!(
+            d.fila("total")
+                .map(|f| (f.estimado, f.real, f.error, f.relativo)),
+            Some((96, 70, 26, 0.37))
+        );
+    }
+
+    /// TASK-090a, criterio 3: sin cifras, el motivo y ninguna fila; sin el
+    /// `git log`, `historia: sin-log`.
+    #[test]
+    fn sin_cifras_solo_el_motivo() {
+        let texto = escribir(&Err(SinError::SinReal(Descarte::SinReview)), true);
+        assert_eq!(
+            texto,
+            "## Duracion\n\nmotivo: sin-real:sin-review\nhistoria: sin-log\n\n"
+        );
+        let d = leer(&con(&texto)).unwrap_or_default();
+        assert_eq!(d.motivo.as_deref(), Some("sin-real:sin-review"));
+        assert!(d.sin_log && d.filas.is_empty());
+        assert_eq!(leer(&Cuerpo::con_enunciado("x", &["a".to_owned()])), None);
+    }
+}
diff --git a/crates/tc2/src/estimacion/estimar.rs b/crates/tc2/src/estimacion/estimar.rs
index f290da46..cce873f7 100644
--- a/crates/tc2/src/estimacion/estimar.rs
+++ b/crates/tc2/src/estimacion/estimar.rs
@@ -355,22 +355,29 @@ pub struct ErrorFase {
     pub razon: f64,
 }
 
+/// El error de `estimado` frente a `real` en la fase `fase` (con real de
+/// al menos 1 min en la base, como la PoC).
+pub fn error_fase(fase: &'static str, estimado: f64, real: f64) -> ErrorFase {
+    let base = real.max(1.0);
+    let absoluto = (estimado - real).abs();
+    ErrorFase {
+        fase,
+        estimado,
+        real,
+        absoluto,
+        relativo: absoluto / base,
+        razon: estimado / base,
+    }
+}
+
 /// El error de `e` frente a `r` por fase y en total, de las que `e` tiene
-/// cifra (D4a de TASK-083: funcion pura; la escritura al cerrar es de F8-7).
+/// cifra (D4a de TASK-083: funcion pura; la escritura al cerrar es de F8-7,
+/// [`super::duracion`]).
 pub fn error(e: &Estimacion, r: &Real) -> Vec<ErrorFase> {
     let mut v = Vec::new();
     let mut uno = |fase: &'static str, est: Option<Rango>, real: f64| {
         if let Some(est) = est {
-            let base = real.max(1.0);
-            let absoluto = (est.mediana - real).abs();
-            v.push(ErrorFase {
-                fase,
-                estimado: est.mediana,
-                real,
-                absoluto,
-                relativo: absoluto / base,
-                razon: est.mediana / base,
-            });
+            v.push(error_fase(fase, est.mediana, real));
         }
     };
     if let Some(p) = &e.por_fase {
diff --git a/crates/tc2/src/estimacion/mod.rs b/crates/tc2/src/estimacion/mod.rs
index 3354e177..612ded35 100644
--- a/crates/tc2/src/estimacion/mod.rs
+++ b/crates/tc2/src/estimacion/mod.rs
@@ -15,6 +15,7 @@
 //!   sin escribir; `tc2 estimar --error TASK-NNN` mide la guardada frente al
 //!   real (solo lectura, D4a).
 
+pub mod duracion;
 pub mod estimar;
 mod forma;
 pub mod historico;
@@ -294,8 +295,61 @@ fn decimales(x: f64) -> (String, String) {
     (p, c)
 }
 
+/// Por que una tarea no da error de estimacion (los motivos de
+/// `estimar --error` y de `## Duracion`).
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub enum SinError {
+    /// La tarea no tiene `estimacion`.
+    SinEstimacion,
+    /// La `estimacion` no se entiende (con el error de la lectura).
+    Ilegible(String),
+    /// No hay real (con la causa).
+    SinReal(Descarte),
+    /// La estimacion no tiene ninguna cifra (`nivel: sin-datos`).
+    SinCifras,
+}
+
+impl SinError {
+    /// El motivo en `## Duracion` (`sin-real:sin-review`...).
+    pub fn motivo(&self) -> String {
+        match self {
+            Self::SinEstimacion => "sin-estimacion".to_owned(),
+            Self::Ilegible(_) => "estimacion-ilegible".to_owned(),
+            Self::SinReal(d) => format!("sin-real:{}", d.motivo()),
+            Self::SinCifras => "sin-cifras".to_owned(),
+        }
+    }
+}
+
+/// El error de la estimacion guardada de una tarea frente a su real: el de
+/// cada fase y el total ([`error`]) y, si el plan traia la del agente (D1a),
+/// el de esta frente al real total.
+#[derive(Debug, Clone, PartialEq)]
+pub struct Medida {
+    pub errores: Vec<ErrorFase>,
+    pub agente: Option<ErrorFase>,
+}
+
+/// La [`Medida`] de `t` con su cuerpo `c` y los instantes de sus commits
+/// (F8-7): la usan `estimar --error` y `finish`, que la guarda en
+/// `## Duracion`. Mide la estimacion guardada, sin recalcularla (D4 de
+/// TASK-090: fuera de muestra).
+pub fn error_de_tarea(t: &Tarea, c: &Cuerpo, commits: Vec<i64>) -> Result<Medida, SinError> {
+    let crudo = t.estimacion().ok_or(SinError::SinEstimacion)?;
+    let est = Estimacion::leer(crudo).map_err(SinError::Ilegible)?;
+    let real = real::real(&eventos(c, commits)).map_err(SinError::SinReal)?;
+    let errores = error(&est, &real);
+    if errores.is_empty() {
+        return Err(SinError::SinCifras);
+    }
+    let agente = est
+        .agente
+        .map(|a| estimar::error_fase("agente", a as f64, real.total()));
+    Ok(Medida { errores, agente })
+}
+
 /// `estimar --error TASK-NNN`: la estimacion guardada frente al real por
-/// fase y en total (D4a: solo lectura; guardarlo al cerrar es de F8-7).
+/// fase y en total (D4a: solo lectura; lo guarda al cerrar `finish`, F8-7).
 fn medir(e: &Entorno<'_>, id: &str) -> (Informe, Option<String>) {
     let rechazada = |motivo: &str, m: Mensaje| {
         (
@@ -310,33 +364,28 @@ fn medir(e: &Entorno<'_>, id: &str) -> (Informe, Option<String>) {
         Ok(x) => x,
         Err(i) => return (i, None),
     };
-    let Some(crudo) = t.estimacion() else {
-        return rechazada("sin-estimacion", Mensaje::nuevo(&txt::SIN_ESTIMACION));
-    };
-    let est = match Estimacion::leer(crudo) {
-        Ok(x) => x,
-        Err(err) => {
+    let errores = match error_de_tarea(&t, &c, commits.de_tarea(id)) {
+        Ok(m) => m.errores,
+        Err(SinError::SinEstimacion) => {
+            return rechazada("sin-estimacion", Mensaje::nuevo(&txt::SIN_ESTIMACION));
+        }
+        Err(SinError::Ilegible(err)) => {
             return rechazada(
                 "estimacion-ilegible",
                 Mensaje::nuevo(&txt::ESTIMACION_ILEGIBLE).con("error", err),
             );
         }
-    };
-    let real = match real::real(&eventos(&c, commits.de_tarea(id))) {
-        Ok(r) => r,
-        Err(d) => {
-            let (mut i, _) = rechazada(
+        Err(SinError::SinReal(d)) => {
+            let (i, _) = rechazada(
                 "sin-real",
                 Mensaje::nuevo(&txt::SIN_REAL).con("motivo", d.motivo()),
             );
-            i = i.con("causa", d.motivo());
-            return (i, None);
+            return (i.con("causa", d.motivo()), None);
+        }
+        Err(SinError::SinCifras) => {
+            return rechazada("sin-cifras", Mensaje::nuevo(&txt::SIN_CIFRAS));
         }
     };
-    let errores = error(&est, &real);
-    if errores.is_empty() {
-        return rechazada("sin-cifras", Mensaje::nuevo(&txt::SIN_CIFRAS));
-    }
     let mut i = con_historia(
         Informe::nuevo(NOMBRE, Resultado::Ok).con("id", id),
         &commits,
diff --git a/crates/tc2/src/i18n/catalogo/metricas.rs b/crates/tc2/src/i18n/catalogo/metricas.rs
index ec293522..2d7e7318 100644
--- a/crates/tc2/src/i18n/catalogo/metricas.rs
+++ b/crates/tc2/src/i18n/catalogo/metricas.rs
@@ -65,6 +65,22 @@ crate::i18n::textos! {
         es: "Acierto de la eleccion (F8-6), solo tareas terminadas: por (dimension, valor, rol, estrato), tokens y puntos medios de las tareas con dato (hallazgos CRITICO 5, IMPORTANTE 3, MENOR 1; en diseno e implementacion solo los que llegaron a la ronda 1). Indice (en M, como los tokens): tokens / (1 + puntos) en revision, tokens x (1 + puntos) en diseno e implementacion; mayor, peor. Peor con diferencia clara si su indice es al menos 1,5 veces el del mejor, entre grupos con 3 tareas o mas. El modelo es el anotado en la tarea, no el usado (## Coste no lo guarda). Los tokens de una fase cuentan enteros para cada agente o skill del rol: se comparan tareas con X frente a tareas con Y, no un coste marginal. Escapados: IMPORTANTES o CRITICOS de puerta-seguridad sin el rol de riesgos en el diseno o sin revisora del dominio (solo tareas 2.0).",
         en: "Choice accuracy (F8-6), finished tasks only: per (dimension, value, role, stratum), mean tokens and points of the tasks with data (findings CRITICAL 5, IMPORTANT 3, MINOR 1; in design and implementation only those that reached round 1). Index (in M, like the tokens): tokens / (1 + points) in review, tokens x (1 + points) in design and implementation; higher is worse. Worst with a clear difference if its index is at least 1.5 times the best one, among groups with 3 tasks or more. The model is the one written in the task, not the one used (## Coste does not record it). A phase's tokens count in full for each agent or skill of the role: tasks with X are compared with tasks with Y, not a marginal cost. Escaped: IMPORTANT or CRITICAL puerta-seguridad findings without the risk role in design or without a domain reviewer (2.0 tasks only).",
     }
+    CABECERA_RESUMEN {
+        es: "Resumen de {id} (F8-7): la estimacion guardada frente al real",
+        en: "Summary of {id} (F8-7): the saved estimate against the actual",
+    }
+    CABECERA_RESUMEN_FASES {
+        es: "| fase | estimado_min | real_min | error_min | relativo |",
+        en: "| phase | estimated_min | actual_min | error_min | relative |",
+    }
+    RESUMEN_SIN_DURACION {
+        es: "sin cifras de duracion: {motivo}",
+        en: "no duration figures: {motivo}",
+    }
+    CABECERA_RESUMEN_COSTE {
+        es: "| tokens | rondas | critico | importante | menor |",
+        en: "| tokens | rounds | critical | important | minor |",
+    }
     VERSION_SIN_TAREAS {
         es: "ningun proyecto tiene tareas terminadas con la version de cierre {version}: mira las versiones con --por-version",
         en: "no project has finished tasks with closing version {version}: see the versions with --por-version",
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index 7e31f25d..c078c720 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -207,9 +207,20 @@ where
         revision::NOMBRE => de_una_tarea(revision::NOMBRE, (json, idioma), |e| {
             orden_review(&resto, e)
         }),
-        terminar::NOMBRE => de_una_tarea(terminar::NOMBRE, (json, idioma), |e| {
-            con_plataforma(e, |r| terminar::orden(&resto, r))
-        }),
+        terminar::NOMBRE => {
+            let mut resumen = None;
+            let mut s = de_una_tarea(terminar::NOMBRE, (json, idioma), |e| {
+                con_plataforma(e, |r| {
+                    let (i, x) = terminar::orden(&resto, r);
+                    resumen = x;
+                    i
+                })
+            });
+            if let Some(r) = resumen {
+                r.poner_en(&mut s, json, idioma);
+            }
+            s
+        }
         auto::NOMBRE => de_una_tarea(auto::NOMBRE, (json, idioma), |e| orden_auto(&resto, e)),
         lote::NOMBRE if resto.iter().any(|a| a == lote::INFORME) => {
             orden_lote_informe(&resto, json, idioma)
diff --git a/crates/tc2/src/metricas/fuente.rs b/crates/tc2/src/metricas/fuente.rs
index 403e3617..49376d12 100644
--- a/crates/tc2/src/metricas/fuente.rs
+++ b/crates/tc2/src/metricas/fuente.rs
@@ -174,18 +174,31 @@ pub fn filas(estado: &dyn Estado, proyecto: &str) -> Result<FilasConRama, Fallo>
             continue;
         };
         let carpeta = ruta.split_once('/').map_or("", |(c, _)| c);
-        let prefijo = format!("{carpeta}/revision/");
-        let archivos = revision_de(&rutas, carpeta);
-        let rutas_rev: Vec<String> = archivos.iter().map(|n| format!("{prefijo}{n}")).collect();
-        let nombres: Vec<&str> = archivos.iter().map(String::as_str).collect();
-        let leidos = estado.leer_varios(&rutas_rev)?;
-        let f = fila(proyecto, doc, &nombres);
         ramas.push(rama_de(doc));
-        filas.push(con_hallazgos(f, doc, &nombres, &leidos));
+        filas.push(fila_de_tarea(estado, &rutas, proyecto, carpeta, doc)?);
     }
     Ok((filas, ramas, ilegibles))
 }
 
+/// La fila de `doc`, la tarea de la carpeta `carpeta` de `estado` (cuyas
+/// rutas son `rutas`), con los hallazgos de sus informes de revision: la de
+/// `tc2 metricas` y la del resumen de `finish` (F8-7).
+pub fn fila_de_tarea(
+    estado: &dyn Estado,
+    rutas: &[String],
+    proyecto: &str,
+    carpeta: &str,
+    doc: &crate::tarea::Documento,
+) -> Result<Fila, Fallo> {
+    let prefijo = format!("{carpeta}/revision/");
+    let archivos = revision_de(rutas, carpeta);
+    let rutas_rev: Vec<String> = archivos.iter().map(|n| format!("{prefijo}{n}")).collect();
+    let nombres: Vec<&str> = archivos.iter().map(String::as_str).collect();
+    let leidos = estado.leer_varios(&rutas_rev)?;
+    let f = fila(proyecto, doc, &nombres);
+    Ok(con_hallazgos(f, doc, &nombres, &leidos))
+}
+
 /// Los nombres de los ficheros de `<carpeta>/revision/` (sin subcarpetas).
 pub(crate) fn revision_de(rutas: &[String], carpeta: &str) -> Vec<String> {
     let prefijo = format!("{carpeta}/revision/");
diff --git a/crates/tc2/src/metricas/mod.rs b/crates/tc2/src/metricas/mod.rs
index 5ed2866f..b9392f54 100644
--- a/crates/tc2/src/metricas/mod.rs
+++ b/crates/tc2/src/metricas/mod.rs
@@ -33,6 +33,7 @@ pub mod fuente;
 pub mod hallazgos;
 pub mod informe;
 pub mod presupuesto;
+pub mod resumen;
 
 use std::collections::BTreeMap;
 use std::path::{Path, PathBuf};
diff --git a/crates/tc2/src/metricas/resumen.rs b/crates/tc2/src/metricas/resumen.rs
new file mode 100644
index 00000000..b18a66f5
--- /dev/null
+++ b/crates/tc2/src/metricas/resumen.rs
@@ -0,0 +1,211 @@
+//! El resumen de una tarea al cerrarla (F8-7, TASK-090a): la estimacion
+//! guardada frente al real por fase (de su `## Duracion`), los tokens, las
+//! rondas y los hallazgos (de su [`Fila`]). Lo da `finish` detras de su
+//! linea (o, con `--json`, en el hermano `resumen`); un `finish` repetido
+//! da el mismo, porque se lee de lo escrito.
+
+use serde_json::{Value, json};
+
+use super::fila::Fila;
+use super::{celda, millones};
+use crate::Salida;
+use crate::estimacion::duracion::Duracion;
+use crate::i18n::catalogo::metricas as txt;
+use crate::i18n::{Idioma, Mensaje};
+
+/// Lo que se cuenta al cerrar una tarea.
+#[derive(Debug, Clone, PartialEq)]
+pub struct Resumen {
+    pub id: String,
+    /// `## Duracion`, si la tiene.
+    pub duracion: Option<Duracion>,
+    pub tokens: Option<u64>,
+    pub rondas: Option<u32>,
+    /// CRITICO, IMPORTANTE y MENOR.
+    pub hallazgos: Option<[u32; 3]>,
+}
+
+impl Resumen {
+    /// El de la tarea de `fila` con su `## Duracion` ([`crate::estimacion::duracion::leer`]).
+    pub fn de(fila: &Fila, duracion: Option<Duracion>) -> Self {
+        Self {
+            id: fila.id.clone(),
+            duracion,
+            tokens: fila.tokens_total(),
+            rondas: fila.rondas,
+            hallazgos: fila.hallazgos.por_severidad.map(|[c, i, m, _]| [c, i, m]),
+        }
+    }
+
+    /// Las tablas en texto, con una linea en blanco delante.
+    pub fn texto(&self, idioma: Idioma) -> String {
+        let msj = |m| Mensaje::nuevo(m).texto(idioma);
+        let mut t = format!(
+            "\n{}\n",
+            Mensaje::nuevo(&txt::CABECERA_RESUMEN)
+                .con("id", self.id.as_str())
+                .texto(idioma)
+        );
+        match &self.duracion {
+            Some(d) if d.motivo.is_none() && !d.filas.is_empty() => {
+                t.push_str(&format!(
+                    "{}\n|{}\n",
+                    msj(&txt::CABECERA_RESUMEN_FASES),
+                    "---|".repeat(5)
+                ));
+                for f in &d.filas {
+                    t.push_str(&format!(
+                        "| {} | {} | {} | {} | {:.2} |\n",
+                        f.fase, f.estimado, f.real, f.error, f.relativo
+                    ));
+                }
+            }
+            otro => {
+                let motivo = otro
+                    .as_ref()
+                    .and_then(|d| d.motivo.clone())
+                    .unwrap_or_else(|| "sin-duracion".to_owned());
+                t.push_str(
+                    &Mensaje::nuevo(&txt::RESUMEN_SIN_DURACION)
+                        .con("motivo", motivo)
+                        .texto(idioma),
+                );
+                t.push('\n');
+            }
+        }
+        let h = |i: usize| celda(self.hallazgos, |x| x[i].to_string());
+        t.push_str(&format!(
+            "{}\n|{}\n| {} | {} | {} | {} | {} |\n",
+            msj(&txt::CABECERA_RESUMEN_COSTE),
+            "---|".repeat(5),
+            celda(self.tokens, |n| millones(n as f64)),
+            celda(self.rondas, |n| n.to_string()),
+            h(0),
+            h(1),
+            h(2),
+        ));
+        t
+    }
+
+    /// El hermano `resumen` de la linea en JSON.
+    pub fn json(&self) -> Value {
+        let duracion = self.duracion.as_ref().map(|d| {
+            let filas: Vec<Value> = d
+                .filas
+                .iter()
+                .map(|f| {
+                    json!({
+                        "fase": f.fase,
+                        "estimado_min": f.estimado,
+                        "real_min": f.real,
+                        "error_min": f.error,
+                        "relativo": f.relativo,
+                        "razon": f.razon,
+                    })
+                })
+                .collect();
+            json!({"filas": filas, "motivo": d.motivo, "sin_log": d.sin_log})
+        });
+        json!({
+            "id": self.id,
+            "duracion": duracion,
+            "tokens": self.tokens,
+            "rondas": self.rondas,
+            "hallazgos": self.hallazgos.map(|[c, i, m]| {
+                json!({"critico": c, "importante": i, "menor": m})
+            }),
+        })
+    }
+
+    /// `s` (la salida de `finish`) con el resumen: en texto, detras de la
+    /// linea; en JSON, en el hermano `resumen`.
+    pub fn poner_en(&self, s: &mut Salida, json: bool, idioma: Idioma) {
+        if !json {
+            s.stdout.push_str(&self.texto(idioma));
+            return;
+        }
+        if let Ok(Value::Object(mut raiz)) = serde_json::from_str::<Value>(s.stdout.trim()) {
+            raiz.insert("resumen".to_owned(), self.json());
+            s.stdout = format!("{}\n", Value::Object(raiz));
+        }
+    }
+}
+
+#[cfg(test)]
+#[allow(clippy::unwrap_used)]
+mod tests {
+    use super::*;
+    use crate::contrato::{Informe, Resultado};
+    use crate::estimacion::duracion::FilaDuracion;
+    use crate::metricas::fila::fila_vacia;
+
+    fn resumen(duracion: Option<Duracion>) -> Resumen {
+        let mut f = fila_vacia(
+            "",
+            "TASK-001",
+            "terminada",
+            [Some(1_200_000), None, Some(300_000), None, None],
+        );
+        f.rondas = Some(2);
+        f.hallazgos.por_severidad = Some([0, 1, 3, 0]);
+        Resumen::de(&f, duracion)
+    }
+
+    /// TASK-090a, criterio 4: en texto, el resumen va detras de la linea de
+    /// `finish` (estimado frente a real por fase, tokens, rondas y
+    /// hallazgos); con `--json`, en el hermano `resumen` de la misma linea.
+    /// Que repetir `finish` da el mismo, en `tests/terminar.rs`.
+    #[test]
+    fn finish_resumen_detras_de_la_linea_y_repetible() {
+        let d = Duracion {
+            filas: vec![FilaDuracion {
+                fase: "total".to_owned(),
+                estimado: 96,
+                real: 70,
+                error: 26,
+                relativo: 0.37,
+                razon: 1.37,
+            }],
+            ..Duracion::default()
+        };
+        let r = resumen(Some(d));
+        let i = Informe::nuevo("finish", Resultado::Ok).con("id", "TASK-001");
+        let mut s = i.salida_en(false, Idioma::Es);
+        let linea = s.stdout.clone();
+        r.poner_en(&mut s, false, Idioma::Es);
+        assert!(s.stdout.starts_with(&linea), "{}", s.stdout);
+        let resto = &s.stdout[linea.len()..];
+        assert!(resto.contains("Resumen de TASK-001"), "{resto}");
+        assert!(
+            resto.contains("| total | 96 | 70 | 26 | 0.37 |\n"),
+            "{resto}"
+        );
+        assert!(resto.ends_with("| 1,5 M | 2 | 0 | 1 | 3 |\n"), "{resto}");
+
+        let mut s = i.salida_en(true, Idioma::Es);
+        r.poner_en(&mut s, true, Idioma::Es);
+        let v: Value = serde_json::from_str(s.stdout.trim()).unwrap();
+        assert_eq!(v["resultado"], "ok", "{v}");
+        assert_eq!(v["resumen"]["duracion"]["filas"][0]["real_min"], 70, "{v}");
+        assert_eq!(v["resumen"]["hallazgos"]["menor"], 3, "{v}");
+        assert_eq!(v["resumen"]["tokens"], 1_500_000, "{v}");
+    }
+
+    /// TASK-090a, criterio 3: sin cifras, el motivo y ningun numero
+    /// inventado; sin `## Duracion`, `sin-duracion`.
+    #[test]
+    fn resumen_sin_cifras_da_el_motivo() {
+        let d = Duracion {
+            motivo: Some("sin-real:sin-review".to_owned()),
+            ..Duracion::default()
+        };
+        let t = resumen(Some(d)).texto(Idioma::Es);
+        assert!(
+            t.contains("sin cifras de duracion: sin-real:sin-review\n"),
+            "{t}"
+        );
+        assert!(!t.contains("| fase |"), "{t}");
+        let t = resumen(None).texto(Idioma::En);
+        assert!(t.contains("no duration figures: sin-duracion\n"), "{t}");
+    }
+}
diff --git a/crates/tc2/src/tarea/cuerpo.rs b/crates/tc2/src/tarea/cuerpo.rs
index 343563d6..4f1e1fab 100644
--- a/crates/tc2/src/tarea/cuerpo.rs
+++ b/crates/tc2/src/tarea/cuerpo.rs
@@ -351,8 +351,17 @@ impl Cuerpo {
             texto.push_str(&format!("{NOTA_RETOMADA}{n}\n"));
         }
         texto.push('\n');
-        if let Some(i) = ya {
-            self.secciones[i].texto = texto;
+        self.poner_seccion(RETOMADA, texto);
+    }
+
+    /// Pone la seccion `titulo` con `texto` (con su encabezado `## titulo` y
+    /// la linea en blanco final): si ya esta, la reemplaza; si no, la crea
+    /// justo antes de `## Transiciones`, o al final sin ella. El resto del
+    /// cuerpo queda byte a byte, salvo la linea en blanco que separa la
+    /// seccion de la anterior (`## Retomada`; `## Duracion` de F8-7).
+    pub fn poner_seccion(&mut self, titulo: &str, texto: String) {
+        if let Some(s) = self.secciones.iter_mut().find(|s| s.titulo == titulo) {
+            s.texto = texto;
             return;
         }
         let i = self
@@ -367,7 +376,7 @@ impl Cuerpo {
         self.secciones.insert(
             i,
             Seccion {
-                titulo: RETOMADA.to_owned(),
+                titulo: titulo.to_owned(),
                 texto,
             },
         );
diff --git a/crates/tc2/src/terminar/mod.rs b/crates/tc2/src/terminar/mod.rs
index dfaef149..cac79e9b 100644
--- a/crates/tc2/src/terminar/mod.rs
+++ b/crates/tc2/src/terminar/mod.rs
@@ -23,14 +23,18 @@
 //!    (`rechazada` y `esperando` salen tal cual, sin escribir); despues
 //!    [`Plataforma::merge_pr`] con el `sha` evaluado.
 //! 4. `en-revision` -> `terminada` por el punto unico de escritura, con el
-//!    `ROADMAP.md` en el mismo commit.
+//!    `ROADMAP.md` y el `## Duracion` de la tarea en el mismo commit (F8-7:
+//!    la estimacion guardada frente al real, con los commits de `develop`
+//!    leidos tras el merge).
 //! 5. El worktree de la tarea como en `descartar` (la rama se conserva) y
 //!    `develop` del principal al dia (`develop=`).
 //!
 //! Linea: `finish ok id=TASK-NNN rama=<r> [pr=<n>] [tag=vX.Y.Z
 //! changelog=<escrito|sin-cambios> [vuelta=<n>]]
 //! worktree=<...> develop=<actualizado|al-dia|no-actualizado
-//! develop-motivo=<m>>`.
+//! develop-motivo=<m>>`. Detras, el resumen de la tarea
+//! ([`Resumen`]: estimado frente a real por fase, tokens, rondas y
+//! hallazgos); con `--json`, en el hermano `resumen`.
 
 mod hotfix;
 
@@ -41,9 +45,12 @@ use crate::ciclo::{self, Terminar};
 use crate::config;
 use crate::contrato::{Informe, Resultado};
 use crate::estado::{self, Fallo, Operacion, como_orden};
+use crate::estimacion;
 use crate::git::{self, Git, Paso};
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::terminar as txt;
+use crate::metricas::fuente::fila_de_tarea;
+use crate::metricas::resumen::Resumen;
 use crate::plataforma::{Plataforma, PrAbierto, Rol, puertas};
 use crate::revision;
 
@@ -57,8 +64,9 @@ pub(crate) const DEVELOP: &str = "develop";
 /// Rama en la que se publican las releases y los hotfix.
 pub(crate) const MAIN: &str = "main";
 
-/// `finish TASK-NNN` (sin `--json`, que quita `lib.rs`).
-pub fn orden(args: &[String], e: &revision::Entorno<'_>) -> Informe {
+/// `finish TASK-NNN` (sin `--json`, que quita `lib.rs`) y, si cerro, el
+/// resumen de la tarea (F8-7), que `lib.rs` pone detras de la linea.
+pub fn orden(args: &[String], e: &revision::Entorno<'_>) -> (Informe, Option<Resumen>) {
     let uso = |motivo: &str| {
         Informe::nuevo(NOMBRE, Resultado::Uso)
             .con("motivo", motivo)
@@ -66,21 +74,36 @@ pub fn orden(args: &[String], e: &revision::Entorno<'_>) -> Informe {
     };
     match args {
         [id] if crate::tarea::id_valido(id) => terminar_en(e, id),
-        [_] => uso("id-invalido"),
-        [] => uso("sin-id"),
-        _ => uso("argumentos-de-mas"),
+        [_] => (uso("id-invalido"), None),
+        [] => (uso("sin-id"), None),
+        _ => (uso("argumentos-de-mas"), None),
     }
 }
 
-/// `finish` de la tarea `id` en el repo de `e`.
-pub fn terminar_en(e: &revision::Entorno<'_>, id: &str) -> Informe {
-    let i = match paso(e, id) {
-        Ok(i) | Err(i) => i,
+/// `finish` de la tarea `id` en el repo de `e`, con su resumen si cerro.
+pub fn terminar_en(e: &revision::Entorno<'_>, id: &str) -> (Informe, Option<Resumen>) {
+    let (i, r) = match paso(e, id) {
+        Ok((i, r)) => (i, r),
+        Err(i) => (i, None),
     };
-    como_orden(i, NOMBRE, "id", id)
+    (como_orden(i, NOMBRE, "id", id), r)
 }
 
-fn paso(e: &revision::Entorno<'_>, id: &str) -> Result<Informe, Informe> {
+/// El resumen de `id` (F8-7) como quedo escrita por `op` o, si ya estaba
+/// terminada, como esta en `vista`. Sin poder leerla, ninguno: el cierre
+/// ya esta hecho y no se tumba por el resumen.
+fn resumen_de(vista: &dyn estado::Estado, op: &Terminar, id: &str) -> Option<Resumen> {
+    let (t, c) = match op.escrito() {
+        Some(x) => x,
+        None => estado::tarea_de(vista, id).ok()?,
+    };
+    let duracion = estimacion::duracion::leer(&c);
+    let doc = crate::tarea::Documento::Formato2(t, c);
+    let fila = fila_de_tarea(vista, &vista.rutas(), "", id, &doc).ok()?;
+    Some(Resumen::de(&fila, duracion))
+}
+
+fn paso(e: &revision::Entorno<'_>, id: &str) -> Result<(Informe, Option<Resumen>), Informe> {
     let (g, dir) = (e.base.git, e.base.dir);
     // 1. Lo de ahora del remoto y el cierre en seco.
     let principal = git::traer(g, dir, NOMBRE)?;
@@ -116,6 +139,17 @@ fn paso(e: &revision::Entorno<'_>, id: &str) -> Result<Informe, Informe> {
         claves.push(("rama", rama));
         claves.extend(de_la_rama);
     }
+    // El real de `## Duracion` (F8-7) con los commits de la tarea, que se
+    // reconocen por el asunto: ya mergeada, despues de traer `develop`.
+    let op = if cambios.is_empty() {
+        op
+    } else {
+        let commits = match git::traer(g, dir, NOMBRE) {
+            Ok(_) => estimacion::commits_de(g, dir),
+            Err(_) => estimacion::Commits::sin_log(),
+        };
+        op.con_commits(commits)
+    };
     let con_claves = |mut i: Informe| {
         for (k, v) in &claves {
             i = i.con(k, v.as_str());
@@ -128,9 +162,10 @@ fn paso(e: &revision::Entorno<'_>, id: &str) -> Result<Informe, Informe> {
         return Err(estado::con_dueno(con_claves(tr), op.dueno().login()));
     }
     // 5. El worktree (la rama sigue) y `develop` al dia.
+    let resumen = resumen_de(&vista, &op, id);
     let i = ciclo::con_worktree(con_claves(tr), g, &principal, dir, id);
     let d = git::actualizar_principal(g, dir, DEVELOP);
-    Ok(match d.resultado {
+    let i = match d.resultado {
         Resultado::Ok => i.con("develop", "actualizado"),
         Resultado::SinCambios => i.con("develop", "al-dia"),
         _ => {
@@ -138,7 +173,8 @@ fn paso(e: &revision::Entorno<'_>, id: &str) -> Result<Informe, Informe> {
             i.con("develop", "no-actualizado")
                 .con("develop-motivo", motivo)
         }
-    })
+    };
+    Ok((i, resumen))
 }
 
 /// El merge del PR de la tarea `id`: el de [`integrar_pr`] con la rama
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-090a/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-090a/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-090a/tarea.md                                    | 8 +++++++-
 3 files changed, 7 insertions(+), 1 deletion(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/terminar.rs"
````

````
crates/tc2/tests/terminar.rs | 37 ++++++++++++++++++++++++++++++++-----
 1 file changed, 32 insertions(+), 5 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `escribir` (crates/tc2/src/ciclo/operacion.rs:141) ~ `escribir` (crates/tc2/src/espejo.rs:71), `escribir` (crates/tc2/src/estado/dueno.rs:81), `escribir` (crates/tc2/src/inventario.rs:961) y 7 mas
- `escribir_con` (crates/tc2/src/ciclo/operacion.rs:148) ~ `escribir_en` (crates/tc2/src/progreso/mod.rs:330), `escribir_en` (crates/tc2/src/roadmap/mod.rs:544), `escribir_json` (crates/tc2/src/hallazgos/orden.rs:343)
- `con_commits` (crates/tc2/src/ciclo/operacion.rs:281) ~ `con_commits` (crates/tc2/src/alta.rs:362), `con_commits` (crates/tc2/src/importar/mod.rs:102), `con_commits` (crates/tc2/src/toma/operacion.rs:107)
- `fila` (crates/tc2/src/estimacion/duracion.rs:59) ~ `fila` (crates/tc2/src/auto/fase.rs:248), `fila` (crates/tc2/src/ciclo/operacion.rs:585), `Fila` (crates/tc2/src/doctor/capacidades.rs:49) y 10 mas
- `escribir` (crates/tc2/src/estimacion/duracion.rs:78) ~ `escribir` (crates/tc2/src/ciclo/operacion.rs:140), `escribir` (crates/tc2/src/espejo.rs:71), `escribir` (crates/tc2/src/estado/dueno.rs:81) y 8 mas
- `leer` (crates/tc2/src/estimacion/duracion.rs:119) ~ `leer` (crates/tc2/src/config/mod.rs:476), `leer` (crates/tc2/src/estado/dueno.rs:100), `leer` (crates/tc2/src/estado/frescura.rs:211) y 29 mas
- `con` (crates/tc2/src/estimacion/duracion.rs:141) ~ `con` (crates/tc2/src/contrato.rs:115), `con` (crates/tc2/src/doctor/mod.rs:94), `con` (crates/tc2/src/i18n/mod.rs:128) y 6 mas
- `error_fase` (crates/tc2/src/estimacion/estimar.rs:360) ~ `ErrorFase` (crates/tc2/src/estimacion/estimar.rs:343)
- `motivo` (crates/tc2/src/estimacion/mod.rs:314) ~ `Motivo` (crates/tc2/src/config/mod.rs:360), `motivo` (crates/tc2/src/desinstalar/texto.rs:40), `Motivo` (crates/tc2/src/doctor/capacidades.rs:129) y 12 mas
- `Medida` (crates/tc2/src/estimacion/mod.rs:328) ~ `media` (crates/tc2/src/metricas/acierto.rs:293), `medido` (crates/tc2/src/ciclo/operacion.rs:882), `Medida` (crates/tc2/src/transcripcion.rs:209)
- `error_de_tarea` (crates/tc2/src/estimacion/mod.rs:337) ~ `ErrorTarea` (crates/tc2/src/tarea/mod.rs:47)
- `Resumen` (crates/tc2/src/metricas/resumen.rs:18) ~ `Resumen` (crates/tc2/src/doctor/mod.rs:159), `resumen` (crates/tc2/src/doctor/mod.rs:439), `resumen` (crates/tc2/src/metricas/agregado.rs:78) y 3 mas
- `texto` (crates/tc2/src/metricas/resumen.rs:41) ~ `texto` (crates/tc2/src/actualizar_cli.rs:391), `texto` (crates/tc2/src/config/claves.rs:100), `texto` (crates/tc2/src/config/claves.rs:181) y 41 mas
- `json` (crates/tc2/src/metricas/resumen.rs:91) ~ `json` (crates/tc2/src/contrato.rs:172), `json` (crates/tc2/src/contrato.rs:308), `json` (crates/tc2/src/desinstalar/mod.rs:219) y 12 mas
- `resumen` (crates/tc2/src/metricas/resumen.rs:142) ~ `Resumen` (crates/tc2/src/doctor/mod.rs:159), `resumen` (crates/tc2/src/doctor/mod.rs:439), `resumen` (crates/tc2/src/metricas/agregado.rs:78) y 3 mas
- ... y 2 mas (tope 15)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `escribir` (crates/tc2/src/ciclo/operacion.rs:141) ~ `escribir` (crates/tc2/src/estimacion/duracion.rs:78)
- `Resumen` (crates/tc2/src/metricas/resumen.rs:18) ~ `resumen` (crates/tc2/src/metricas/resumen.rs:142)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `escrito` (crates/tc2/src/ciclo/operacion.rs:288) ~ `fallos` (crates/tc2/src/plan/aprobar.rs:328): 100 %
- `FilaDuracion` (crates/tc2/src/estimacion/duracion.rs:34) ~ `CierreAceptado` (crates/tc2/src/hallazgos/mod.rs:428): 100 %
- `FilaDuracion` (crates/tc2/src/estimacion/duracion.rs:34) ~ `Anotacion` (crates/tc2/src/hallazgos/mod.rs:1737): 100 %
- `FilaDuracion` (crates/tc2/src/estimacion/duracion.rs:34) ~ `Grupo` (crates/tc2/src/metricas/acierto.rs:174): 100 %
- `fila` (crates/tc2/src/estimacion/duracion.rs:59) ~ `plugin` (crates/tc2/src/inventario.rs:194): 100 %
- `fila` (crates/tc2/src/estimacion/duracion.rs:59) ~ `revisora` (crates/tc2/src/seleccion/catalogo.rs:113): 100 %
- `orden` (crates/tc2/src/terminar/mod.rs:69) ~ `orden_con_solape` (crates/tc2/src/toma/mod.rs:75): 95 %

