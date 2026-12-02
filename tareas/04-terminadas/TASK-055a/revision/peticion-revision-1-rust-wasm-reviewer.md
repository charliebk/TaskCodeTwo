# Peticion de revision — TASK-055a (ronda 1)

- Tarea: TASK-055a — Resultado obligatorio en finish y autorrevision en la peticion de implementacion (parte a de TASK-055)
- Rama revisada: feature/task-055-f7-2-resultado-obligatorio-en-cada-tarea
- Rama base: develop
- Commit revisado (HEAD): 9ee531e6b60ae42c271a6ee70014d3905a0f4552
- Fecha: 2026-12-02
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-055a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-055a/tarea.md
- tareas/03-en-revision/TASK-055a/planificacion/
- crates/tc2/src/auto/mod.rs
- crates/tc2/src/ciclo/operacion.rs
- crates/tc2/src/i18n/catalogo/ciclo.rs
- crates/tc2/src/tarea/cuerpo.rs
- crates/tc2/src/terminar/mod.rs
- crates/tc2/tests/terminar.rs

## Commits a revisar (git log develop..HEAD)

````
9ee531e6 docs(TASK-055a): constancia de autorrevision
f26fe9a9 docs(TASK-055a): autorrevision 4D
ae586c38 feat(TASK-055a): la skill auto pide la autorrevision 4D al implementador
bb239b92 test(TASK-055a): finish sin Resultado relleno rechaza sin merge
f50849a5 feat(TASK-055a): finish exige el Resultado relleno
13954222 chore(TASK-055a): tarea en curso
````

## Diff de tu dominio (6 fichero(s) de 7; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/auto/mod.rs b/crates/tc2/src/auto/mod.rs
index f5fbe423..a725d6d4 100644
--- a/crates/tc2/src/auto/mod.rs
+++ b/crates/tc2/src/auto/mod.rs
@@ -414,6 +414,28 @@ fn tras_review(
 mod tests {
     use super::*;
 
+    /// TASK-055a: la vineta `delegar=implementacion|correccion` de la skill
+    /// `auto` (quien lanza al implementador) exige, antes de la revision y
+    /// anotado en `## Autorrevision`, las tres comprobaciones de la Regla 4D.
+    #[test]
+    fn skill_auto_pide_la_autorrevision_al_implementador() {
+        const SKILL: &str = include_str!("../../../../plugin/skills/auto/SKILL.md");
+        let vineta = SKILL
+            .split("\n   - ")
+            .find(|v| v.contains("`delegar=implementacion` o `delegar=correccion`"))
+            .map(|v| v.split_whitespace().collect::<Vec<_>>().join(" "))
+            .unwrap_or_default();
+        for exigencia in [
+            "Antes de pedir la revision",
+            "anotala en `## Autorrevision` de `tarea.md`",
+            "busca el helper existente antes de crear uno",
+            "cita el criterio de aceptacion que motiva cada cambio",
+            "comprueba por mutacion cada test nuevo",
+        ] {
+            assert!(vineta.contains(exigencia), "{exigencia}: {vineta}");
+        }
+    }
+
     /// La linea: continuar es `ok`; una puerta de la persona, `esperando`;
     /// una guarda, `rechazada` con diagnostico.
     #[test]
diff --git a/crates/tc2/src/ciclo/operacion.rs b/crates/tc2/src/ciclo/operacion.rs
index e5b3c6dd..9b12d9ae 100644
--- a/crates/tc2/src/ciclo/operacion.rs
+++ b/crates/tc2/src/ciclo/operacion.rs
@@ -31,7 +31,9 @@
 //!   TASK-172a) se aplica sin coste, y una con la cifra ilegible, tambien.
 //! - [`Terminar`] (F7-1): de `en-revision` a `terminada` con la fila
 //!   `finish`, detras del merge en la plataforma; ya terminada,
-//!   `sin-cambios`. Exige red.
+//!   `sin-cambios`. Sin `## Resultado` relleno (F7-2,
+//!   [`Cuerpo::resultado_relleno`]), `rechazada
+//!   motivo=resultado-sin-rellenar`. Exige red.
 
 use std::cell::Cell;
 
@@ -40,6 +42,7 @@ use crate::estado::{
     tarea_propia,
 };
 use crate::fecha::instante;
+use crate::i18n::Mensaje;
 use crate::i18n::catalogo::ciclo as txt;
 use crate::identidad::Quien;
 use crate::metricas::FASES_TOKENS;
@@ -251,6 +254,13 @@ impl Operacion for Terminar {
             EN_REVISION => {}
             otro => return Err(por_estado(&self.base.id, otro, TERMINAR, &[EN_REVISION])),
         }
+        if !cuerpo.resultado_relleno() {
+            return Err(Fallo::de_tarea(
+                "resultado-sin-rellenar",
+                Mensaje::nuevo(&txt::RESULTADO_SIN_RELLENAR),
+                &self.base.id,
+            ));
+        }
         TERMINADA.clone_into(&mut t.estado);
         Ok(self.base.escribir(t, cuerpo, TERMINAR))
     }
@@ -586,6 +596,44 @@ mod tests {
         assert!(desde_anotacion("finish|TASK-001|7|ana|x").is_none());
     }
 
+    /// TASK-055a (unitario): `en-revision` sin `## Resultado`, con la
+    /// seccion en blanco o con el hueco de la plantilla sale `rechazada
+    /// motivo=resultado-sin-rellenar` sin escribir; relleno, pasa a
+    /// `terminada` con el `## Resultado` byte a byte.
+    #[test]
+    fn terminar_exige_resultado() {
+        let yo = ana().asignado();
+        let con_hueco = md("TASK-001", "en-revision", Some(yo));
+        // `## Resultado` de la plantilla cambiado por `resultado`.
+        let antes = con_hueco.find("## Resultado\n").unwrap_or_default();
+        let desde = con_hueco.find("## Transiciones").unwrap_or_default();
+        assert!(antes > 0 && desde > antes, "{con_hueco}");
+        let con =
+            |resultado: &str| format!("{}{resultado}{}", &con_hueco[..antes], &con_hueco[desde..]);
+        let op = Terminar::nueva("TASK-001", &ana(), AHORA);
+        for (caso, texto_md) in [
+            ("hueco", con_hueco.clone()),
+            ("ausente", con("")),
+            ("en blanco", con("## Resultado\n\n  \n\n")),
+        ] {
+            let r = op.aplicar(&estado(&[("TASK-001", texto_md)]));
+            assert_eq!(motivo(&r), Some("resultado-sin-rellenar"), "{caso}");
+        }
+        let resultado = "## Resultado\n\nHecho: `finish` exige esto.\n\n- sin hallazgos\n\n";
+        let relleno = con(resultado);
+        let r = op.aplicar(&estado(&[("TASK-001", relleno.clone())]));
+        let esperado = relleno
+            .replace("estado: \"en-revision\"", "estado: \"terminada\"")
+            .replace("actualizado: \"2026-11-01\"", "actualizado: \"2026-11-17\"")
+            + &fila("finish");
+        let escrito = texto(&r);
+        assert_eq!(escrito, esperado);
+        let seccion = Cuerpo::leer(&escrito)
+            .seccion("Resultado")
+            .map(|s| s.texto.clone());
+        assert_eq!(seccion.as_deref(), Some(resultado));
+    }
+
     /// C9 y C10 (unitarios): la pausa anade su fila sin tocar estado,
     /// asignado ni rama; repetirla no escribe; reanudar anade la suya y
     /// reanudar sin pausa no escribe.
diff --git a/crates/tc2/src/i18n/catalogo/ciclo.rs b/crates/tc2/src/i18n/catalogo/ciclo.rs
index b1f92300..68c4928f 100644
--- a/crates/tc2/src/i18n/catalogo/ciclo.rs
+++ b/crates/tc2/src/i18n/catalogo/ciclo.rs
@@ -1,5 +1,6 @@
 //! Mensajes de `tc2 descartar`, `tc2 pausa` y `tc2 reanudar` (F3-7) y de
-//! `tc2 liberar` y `tc2 reasignar` (F3-10).
+//! `tc2 liberar` y `tc2 reasignar` (F3-10), y los rechazos de la operacion
+//! de `tc2 finish` (F7-1 y F7-2).
 
 crate::i18n::textos! {
     USO_LIBERAR {
@@ -66,4 +67,8 @@ crate::i18n::textos! {
         es: "la tarea {id} la lleva {login}: solo quien la lleva (o cualquiera, si no la lleva nadie) puede descartarla, pausarla, reanudarla o terminarla",
         en: "task {id} is taken by {login}: only whoever has it (or anyone, if nobody has it) can discard, pause, resume or finish it",
     }
+    RESULTADO_SIN_RELLENAR {
+        es: "la tarea {id} no tiene la seccion ## Resultado rellena: escribe en su tarea.md que se hizo, las divergencias con el plan y los hallazgos no corregidos y por que (sin el texto de la plantilla) y vuelve a lanzar tc2 finish",
+        en: "task {id} has no filled-in ## Resultado section: write in its tarea.md what was done, the deviations from the plan and the findings not fixed and why (without the template text) and run tc2 finish again",
+    }
 }
diff --git a/crates/tc2/src/tarea/cuerpo.rs b/crates/tc2/src/tarea/cuerpo.rs
index b1728ca2..bd2ffb33 100644
--- a/crates/tc2/src/tarea/cuerpo.rs
+++ b/crates/tc2/src/tarea/cuerpo.rs
@@ -30,6 +30,9 @@ const PLANTILLA: &str = "## Objetivo
 const OBJETIVO_PLANTILLA: &str = "<que se quiere y por que>";
 /// Hueco del criterio en la plantilla.
 const CRITERIO_PLANTILLA: &str = "- [ ] <criterio comprobable>";
+/// Hueco del resultado en la plantilla: con el, `## Resultado` esta sin
+/// rellenar ([`Cuerpo::resultado_relleno`]).
+const RESULTADO_PLANTILLA: &str = "<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>";
 
 /// Una linea de texto libre que no abre seccion ni cerca: si empieza (con
 /// hasta 3 espacios) por `#`, `` ` `` o `~`, se le antepone `\`.
@@ -180,6 +183,14 @@ impl Cuerpo {
         self.secciones.iter().find(|s| s.titulo == titulo)
     }
 
+    /// Si `## Resultado` esta relleno (F7-2): la seccion existe, tiene texto
+    /// detras del titulo y no conserva el hueco de la plantilla.
+    pub fn resultado_relleno(&self) -> bool {
+        self.seccion("Resultado")
+            .and_then(|s| s.texto.split_once('\n'))
+            .is_some_and(|(_, t)| !t.trim().is_empty() && !t.contains(RESULTADO_PLANTILLA))
+    }
+
     /// Anade una fila a la tabla de `## Transiciones` (F1-9: la escribe el
     /// CLI en cada transicion), justo detras de su ultima fila; el resto del
     /// cuerpo queda byte a byte. Sin tabla, la crea con su cabecera al final
@@ -447,6 +458,21 @@ mod tests {
         assert_eq!(p.secciones.len(), 5);
     }
 
+    /// TASK-055a: la plantilla (con el hueco) no esta rellena; con texto si;
+    /// el hueco en otra seccion no cuenta; sin seccion o en blanco, no.
+    #[test]
+    fn resultado_relleno_si_hay_texto_que_no_es_el_hueco() {
+        assert!(!Cuerpo::plantilla().resultado_relleno());
+        let con = |r: &str| Cuerpo::leer(&format!("## Objetivo\n\nx\n\n## Resultado{r}"));
+        assert!(con("\n\nHecho.\n").resultado_relleno());
+        assert!(!con("").resultado_relleno());
+        assert!(!con("\n \n\t\n").resultado_relleno());
+        assert!(!con(&format!("\n\nHecho y {RESULTADO_PLANTILLA}\n")).resultado_relleno());
+        let fuera = format!("## Objetivo\n\n{RESULTADO_PLANTILLA}\n\n## Resultado\n\nHecho.\n");
+        assert!(Cuerpo::leer(&fuera).resultado_relleno());
+        assert!(!Cuerpo::leer("## Objetivo\n\nHecho.\n").resultado_relleno());
+    }
+
     #[test]
     fn enunciado_en_la_plantilla_sin_romper_las_secciones() {
         assert_eq!(Cuerpo::con_enunciado("", &[]), Cuerpo::plantilla());
diff --git a/crates/tc2/src/terminar/mod.rs b/crates/tc2/src/terminar/mod.rs
index 32492a78..9a0a16e9 100644
--- a/crates/tc2/src/terminar/mod.rs
+++ b/crates/tc2/src/terminar/mod.rs
@@ -5,7 +5,8 @@
 //! Une piezas que ya existen (las de `review` y `descartar`):
 //!
 //! 1. `fetch`, el estado y quien la lanza; [`Terminar`] en seco: sus
-//!    rechazos (de otra persona, no `en-revision`) salen sin conectar. Ya
+//!    rechazos (de otra persona, no `en-revision`, `## Resultado` sin
+//!    rellenar) salen sin conectar. Ya
 //!    `terminada`, salta al paso 5 (repetir converge a `sin-cambios`).
 //! 2. La rama y su base con la guarda de `review`
 //!    ([`revision::rama_y_base`]); `main` y `lote/*`,
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-055a/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-055a/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-055a/tarea.md                                    | 10 +++++++++-
 3 files changed, 9 insertions(+), 1 deletion(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/terminar.rs"
````

````
crates/tc2/tests/terminar.rs | 46 ++++++++++++++++++++++++++++++++++++++++++++--
 1 file changed, 44 insertions(+), 2 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

