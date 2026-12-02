# Peticion de revision — TASK-054a (ronda 1)

- Tarea: TASK-054a — modelo de puertas y operacion Terminar (parte a de TASK-054)
- Rama revisada: feature/task-054-f7-1-finish-merge-en-develop-por-la-cola
- Rama base: develop
- Commit revisado (HEAD): b63915f140a22be097cd75493c15413d47b2d1a6
- Fecha: 2026-12-01
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-054a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-054a/tarea.md
- tareas/03-en-revision/TASK-054a/planificacion/
- crates/tc2/src/ciclo/mod.rs
- crates/tc2/src/ciclo/operacion.rs
- crates/tc2/src/i18n/catalogo/ciclo.rs
- crates/tc2/src/plataforma/puertas.rs

## Commits a revisar (git log develop..HEAD)

````
b63915f1 docs(TASK-054a): constancia de autorrevision
b7f56b53 docs(TASK-054a): autorrevision 4D
3f295ddf feat(TASK-054a): operacion Terminar en la rama de estado y modelo de puertas por base
7f490ea1 chore(TASK-054a): tarea en curso
````

## Diff de tu dominio (4 fichero(s) de 4; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/ciclo/mod.rs b/crates/tc2/src/ciclo/mod.rs
index d71aa404..25bca187 100644
--- a/crates/tc2/src/ciclo/mod.rs
+++ b/crates/tc2/src/ciclo/mod.rs
@@ -64,7 +64,9 @@ use crate::toma::Entorno;
 use crate::transcripcion::{Medida, medir};
 
 pub use liberar::{DIAS_POR_DEFECTO, Dejar, LIBERAR, Liberar, REASIGNAR, Reasignar};
-pub use operacion::{DESCARTAR, Descartar, MOTIVO_MAX, Pausar, motivo_valido, nota_valida};
+pub use operacion::{
+    DESCARTAR, Descartar, MOTIVO_MAX, Pausar, TERMINAR, Terminar, motivo_valido, nota_valida,
+};
 
 /// Reconstruye una operacion de este modulo desde su anotacion (para el
 /// catalogo): las de [`operacion`] y las de [`liberar`].
diff --git a/crates/tc2/src/ciclo/operacion.rs b/crates/tc2/src/ciclo/operacion.rs
index 3f8b73cf..52a7b933 100644
--- a/crates/tc2/src/ciclo/operacion.rs
+++ b/crates/tc2/src/ciclo/operacion.rs
@@ -1,5 +1,5 @@
-//! Descartar, pausar y reanudar una tarea como operaciones de la rama de
-//! estado (F3-7; ADR F1-2 y F1-9). Como [`crate::toma::Tomar`], pasan por el
+//! Descartar, pausar, reanudar y terminar una tarea como operaciones de la
+//! rama de estado (F3-7 y F7-1; ADR F1-2 y F1-9). Como [`crate::toma::Tomar`], pasan por el
 //! punto unico de escritura y deciden solo con el estado que reciben; leen
 //! unicamente el `tarea.md` de su tarea y lo reescriben: frontmatter, una
 //! fila nueva en `## Transiciones` y el resto byte a byte.
@@ -29,6 +29,9 @@
 //!   `...|<instante>|<commit>|<nota>|<sesion>|<fase>|<e>|<cw>|<cr>|<s>`. La
 //!   re-ejecucion nunca vuelve a medir: una pendiente sin cifra (las de
 //!   TASK-172a) se aplica sin coste, y una con la cifra ilegible, tambien.
+//! - [`Terminar`] (F7-1): de `en-revision` a `terminada` con la fila
+//!   `finish`, detras del merge en la plataforma; ya terminada,
+//!   `sin-cambios`. Exige red.
 
 use std::cell::Cell;
 
@@ -42,12 +45,17 @@ use crate::identidad::Quien;
 use crate::metricas::FASES_TOKENS;
 use crate::plan::operacion::modo_de_fila;
 use crate::tarea::{
-    ABIERTOS, Aplicado, Asignado, Coste, Cuerpo, DESCARTADA, PAUSA, REANUDAR, Retomada, Tarea, Uso,
+    ABIERTOS, Aplicado, Asignado, Coste, Cuerpo, DESCARTADA, EN_REVISION, PAUSA, REANUDAR,
+    Retomada, TERMINADA, Tarea, Uso,
 };
 
 /// Nombre de `descartar`, de su operacion y de su fila de transicion.
 pub const DESCARTAR: &str = "descartar";
 
+/// Nombre de la operacion de `finish` y de su fila de transicion (la fase
+/// `finish` que leen la estimacion y las metricas).
+pub const TERMINAR: &str = "finish";
+
 /// Largo maximo del motivo de un descarte, en caracteres: cabe en una
 /// linea del ROADMAP y en la anotacion del commit.
 pub const MOTIVO_MAX: usize = 500;
@@ -196,6 +204,52 @@ impl Operacion for Descartar {
     }
 }
 
+/// Terminar la tarea `id` tras su merge en `develop` (F7-1, TASK-054):
+/// de `en-revision` a `terminada` con su fila `finish`, la fase que ya leen
+/// la estimacion y las metricas. El resto del `tarea.md`, incluido un
+/// `## Resultado` ya escrito, byte a byte: exigirlo es F7-2.
+#[derive(Debug)]
+pub struct Terminar {
+    pub(super) base: Lanzada,
+}
+
+impl Terminar {
+    /// El cierre de `id` por `quien` en el instante `ahora` (segundos desde
+    /// 1970, UTC).
+    pub fn nueva(id: &str, quien: &Quien, ahora: u64) -> Self {
+        Self {
+            base: Lanzada::nueva(id, quien.asignado(), quien.decidido_por(), ahora),
+        }
+    }
+}
+
+impl Operacion for Terminar {
+    fn nombre(&self) -> &str {
+        TERMINAR
+    }
+
+    fn anotacion(&self) -> String {
+        self.base.anotacion(TERMINAR, &self.base.ahora.to_string())
+    }
+
+    fn exige_red(&self) -> bool {
+        // Va detras de un merge en la plataforma: sin red no hay nada.
+        true
+    }
+
+    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
+        let (mut t, cuerpo) = self.base.tarea(estado, TERMINAR)?;
+        match t.estado.as_str() {
+            // Ya terminada (un `finish` repetido tras el merge): nada.
+            TERMINADA => return Ok(Vec::new()),
+            EN_REVISION => {}
+            otro => return Err(por_estado(&self.base.id, otro, TERMINAR, &[EN_REVISION])),
+        }
+        TERMINADA.clone_into(&mut t.estado);
+        Ok(self.base.escribir(t, cuerpo, TERMINAR))
+    }
+}
+
 /// Pausar (o reanudar) la tarea `id` (RF-08).
 #[derive(Debug)]
 pub struct Pausar {
@@ -331,7 +385,8 @@ impl Operacion for Pausar {
 /// Reconstruye una operacion de este modulo desde su anotacion (para el
 /// catalogo): `descartar|TASK-NNN|<id>|<login>|<motivo>`,
 /// `pausa|TASK-NNN|<id>|<login>|<instante>[|<commit>|<nota>[|<sesion>|<fase>|<e>|<cw>|<cr>|<s>]]` o
-/// `reanudar|TASK-NNN|<id>|<login>|<instante>`. Se re-ejecuta
+/// `reanudar|TASK-NNN|<id>|<login>|<instante>` o
+/// `finish|TASK-NNN|<id>|<login>|<instante>`. Se re-ejecuta
 /// sin persona delante: `decidido_por: agente`, como en
 /// [`crate::toma::desde_anotacion`].
 pub fn desde_anotacion(a: &str) -> Option<Box<dyn Operacion>> {
@@ -347,6 +402,9 @@ pub fn desde_anotacion(a: &str) -> Option<Box<dyn Operacion>> {
             base: Lanzada::nueva(id, asignado, "agente", crate::fecha::ahora()),
             motivo: resto.to_owned(),
         })),
+        TERMINAR => Some(Box::new(Terminar {
+            base: Lanzada::nueva(id, asignado, "agente", resto.parse().ok()?),
+        })),
         PAUSA | REANUDAR => {
             let campos: Vec<&str> = resto.split('|').collect();
             let ahora: u64 = campos.first()?.parse().ok()?;
@@ -480,6 +538,48 @@ mod tests {
         }
     }
 
+    /// TASK-054a T6 (unitario): `en-revision` pasa a `terminada` con la fila
+    /// `finish` y el `## Resultado` escrito, byte a byte; ya terminada, nada;
+    /// `en-curso` u otro estado abierto, `estado-no-valido`; descartada,
+    /// `descartada`; de otra persona,
+    /// rechazada. La anotacion va y vuelve.
+    #[test]
+    fn terminar_solo_desde_en_revision() {
+        let yo = ana().asignado();
+        let antes = md("TASK-001", "en-revision", Some(yo.clone())).replace(
+            "<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>",
+            "Hecho | con `finish`.\n\n- sin hallazgos",
+        );
+        assert!(antes.contains("Hecho | con `finish`."), "{antes}");
+        let op = Terminar::nueva("TASK-001", &ana(), AHORA);
+        let r = op.aplicar(&estado(&[("TASK-001", antes.clone())]));
+        let esperado = antes
+            .replace("estado: \"en-revision\"", "estado: \"terminada\"")
+            .replace("actualizado: \"2026-11-01\"", "actualizado: \"2026-11-17\"")
+            + &fila("finish");
+        assert_eq!(texto(&r), esperado);
+        assert!(op.exige_red());
+        assert_eq!(op.nombre(), "finish");
+        let ya = md("TASK-001", "terminada", Some(yo.clone()));
+        assert_eq!(op.aplicar(&estado(&[("TASK-001", ya)])), Ok(Vec::new()));
+        for (e, esperado) in [
+            ("planificada", "estado-no-valido"),
+            ("en-diseno", "estado-no-valido"),
+            ("en-curso", "estado-no-valido"),
+            (DESCARTADA, "descartada"),
+        ] {
+            let s = estado(&[("TASK-001", md("TASK-001", e, Some(yo.clone())))]);
+            assert_eq!(motivo(&op.aplicar(&s)), Some(esperado), "{e}");
+        }
+        let beto = Asignado::persona(9, "beto");
+        let s = estado(&[("TASK-001", md("TASK-001", "en-revision", beto))]);
+        assert_eq!(motivo(&op.aplicar(&s)), Some("de-otra-persona"));
+        assert_eq!(op.anotacion(), format!("finish|TASK-001|7|ana|{AHORA}"));
+        let vuelta = desde_anotacion(&op.anotacion()).map(|o| o.anotacion());
+        assert_eq!(vuelta, Some(op.anotacion()));
+        assert!(desde_anotacion("finish|TASK-001|7|ana|x").is_none());
+    }
+
     /// C9 y C10 (unitarios): la pausa anade su fila sin tocar estado,
     /// asignado ni rama; repetirla no escribe; reanudar anade la suya y
     /// reanudar sin pausa no escribe.
diff --git a/crates/tc2/src/i18n/catalogo/ciclo.rs b/crates/tc2/src/i18n/catalogo/ciclo.rs
index ed2f6009..b1f92300 100644
--- a/crates/tc2/src/i18n/catalogo/ciclo.rs
+++ b/crates/tc2/src/i18n/catalogo/ciclo.rs
@@ -63,7 +63,7 @@ crate::i18n::textos! {
         en: "the reason for discarding cannot be empty or contain line breaks or control characters, and has at most {max} characters",
     }
     DE_OTRA_PERSONA {
-        es: "la tarea {id} la lleva {login}: solo quien la lleva (o cualquiera, si no la lleva nadie) puede descartarla, pausarla o reanudarla",
-        en: "task {id} is taken by {login}: only whoever has it (or anyone, if nobody has it) can discard, pause or resume it",
+        es: "la tarea {id} la lleva {login}: solo quien la lleva (o cualquiera, si no la lleva nadie) puede descartarla, pausarla, reanudarla o terminarla",
+        en: "task {id} is taken by {login}: only whoever has it (or anyone, if nobody has it) can discard, pause, resume or finish it",
     }
 }
diff --git a/crates/tc2/src/plataforma/puertas.rs b/crates/tc2/src/plataforma/puertas.rs
index 7055df9e..5fdf6fa5 100644
--- a/crates/tc2/src/plataforma/puertas.rs
+++ b/crates/tc2/src/plataforma/puertas.rs
@@ -293,11 +293,20 @@ pub fn checks_del_modelo() -> Vec<&'static str> {
 pub fn origenes(
     proveedor: super::Proveedor,
     revisor_id: Option<u64>,
+) -> Result<Origenes, Vec<&'static str>> {
+    origenes_de(proveedor, revisor_id, &checks_del_modelo())
+}
+
+/// [`origenes`] solo de `checks`.
+fn origenes_de(
+    proveedor: super::Proveedor,
+    revisor_id: Option<u64>,
+    checks: &[&'static str],
 ) -> Result<Origenes, Vec<&'static str>> {
     let revisor = revisor_id.filter(|id| *id != 0);
     let mut o = Origenes::default();
     let mut faltan = Vec::new();
-    for c in checks_del_modelo() {
+    for &c in checks {
         let del_revisor = CHECKS_DEL_REVISOR.contains(&c);
         match (del_revisor, proveedor, revisor) {
             (true, _, Some(id)) => o.checks.push((c.to_owned(), id)),
@@ -313,6 +322,29 @@ pub fn origenes(
     }
 }
 
+/// El modelo que evalua `estado-puertas` antes de mergear un PR contra
+/// `base` (F7-1, TASK-054): los checks de la puerta de `base` en
+/// [`modelo`] con su origen fijo de [`origenes`]. Los de GitLab sin origen
+/// fijo (los del pipeline) no entran: los impone «Pipelines must succeed».
+/// Una base sin puerta en el modelo exige todos sus checks (falla cerrado).
+/// `exigir_impuestas` va vacio: lo impone la plataforma y lo comprueba
+/// `doctor`. Pura. `Err` con los checks que se quedan sin origen.
+pub fn modelo_de_base(
+    proveedor: super::Proveedor,
+    revisor_id: Option<u64>,
+    base: &str,
+) -> Result<super::ModeloPuertas, Vec<&'static str>> {
+    let checks = modelo()
+        .into_iter()
+        .find(|p| p.nombre == base)
+        .map_or_else(checks_del_modelo, |p| p.checks);
+    let o = origenes_de(proveedor, revisor_id, &checks)?;
+    Ok(super::ModeloPuertas {
+        checks: o.checks,
+        exigir_impuestas: Vec::new(),
+    })
+}
+
 /// La puerta traducida a un ruleset de GitHub (la forma de los JSON de la
 /// PoC C de F1-5). Sin `origenes` es la propuesta de `init` (checks sin
 /// `integration_id` y la clave `_nota`, que GitHub no admite); con ellos,
@@ -483,6 +515,36 @@ mod tests {
         assert_eq!(gl.del_pipeline, ["verificacion", "carril"]);
     }
 
+    /// TASK-054a T3 (unitario): el modelo de `develop` lleva sus tres checks
+    /// con su origen; sin revisor, `revision-ia` sin origen; `main` no lo
+    /// necesita; en GitLab solo entran los de origen fijo; una base sin
+    /// puerta exige todos los checks.
+    #[test]
+    fn modelo_de_la_base_para_finish() {
+        use super::super::Proveedor;
+        let d = modelo_de_base(Proveedor::GitHub, Some(99), "develop");
+        let esperado = [
+            ("verificacion".to_owned(), ID_ACTIONS),
+            ("revision-ia".to_owned(), 99),
+            ("carril".to_owned(), ID_ACTIONS),
+        ];
+        assert_eq!(d.as_ref().map(|m| m.checks.as_slice()), Ok(&esperado[..]));
+        assert_eq!(d.map(|m| m.exigir_impuestas), Ok(Vec::new()));
+        for revisor in [None, Some(0)] {
+            let r = modelo_de_base(Proveedor::GitHub, revisor, "develop");
+            assert_eq!(r, Err(vec!["revision-ia"]));
+        }
+        let main = modelo_de_base(Proveedor::GitHub, None, "main").map(|m| m.checks);
+        let solo = |c: &[&str]| -> Vec<(String, u64)> {
+            c.iter().map(|n| ((*n).to_owned(), ID_ACTIONS)).collect()
+        };
+        assert_eq!(main, Ok(solo(&["verificacion", "carril"])));
+        let gl = modelo_de_base(Proveedor::GitLab, Some(7), "develop").map(|m| m.checks);
+        assert_eq!(gl, Ok(vec![("revision-ia".to_owned(), 7)]));
+        let otra = modelo_de_base(Proveedor::GitHub, Some(99), "release/1.0").map(|m| m.checks);
+        assert_eq!(otra, Ok(esperado.to_vec()));
+    }
+
     /// Con origenes, el ruleset lleva el `integration_id` de cada check y no
     /// la `_nota`: es el cuerpo que se envia.
     #[test]
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-054a/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-054a/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-054a/tarea.md                                    | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `nueva` (crates/tc2/src/ciclo/operacion.rs:219) ~ `nueva` (crates/tc2/src/alta.rs:54), `nueva` (crates/tc2/src/alta.rs:323), `nueva` (crates/tc2/src/ciclo/liberar.rs:83) y 58 mas
- `nombre` (crates/tc2/src/ciclo/operacion.rs:227) ~ `nombre` (crates/tc2/src/alta.rs:402), `nombre` (crates/tc2/src/auto/fase.rs:24), `nombre` (crates/tc2/src/carril.rs:39) y 50 mas
- `anotacion` (crates/tc2/src/ciclo/operacion.rs:231) ~ `anotacion` (crates/tc2/src/alta.rs:405), `anotacion` (crates/tc2/src/ciclo/liberar.rs:225), `anotacion` (crates/tc2/src/ciclo/liberar.rs:302) y 29 mas
- `exige_red` (crates/tc2/src/ciclo/operacion.rs:235) ~ `exige_red` (crates/tc2/src/alta.rs:408), `exige_red` (crates/tc2/src/ciclo/liberar.rs:229), `exige_red` (crates/tc2/src/ciclo/liberar.rs:312) y 27 mas
- `aplicar` (crates/tc2/src/ciclo/operacion.rs:240) ~ `aplica` (crates/tc2/src/inventario.rs:779), `aplicar` (crates/tc2/src/alta.rs:412), `aplicar` (crates/tc2/src/ciclo/liberar.rs:234) y 33 mas

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `anotacion` (crates/tc2/src/ciclo/operacion.rs:231) ~ `anotacion` (crates/tc2/src/ciclo/liberar.rs:225): 100 %

