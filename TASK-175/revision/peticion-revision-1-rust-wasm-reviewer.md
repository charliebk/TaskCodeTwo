# Peticion de revision — TASK-175 (ronda 1)

- Tarea: TASK-175 — orden que escriba la Autorrevision en la rama de estado
- Rama revisada: feature/task-175-orden-que-escriba-la-autorrevision-en-la
- Rama base: develop
- Commit revisado (HEAD): 1ebdb8f02758ea8e82939478cddfde2414cd2ec4
- Fecha: 2026-12-09
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-175 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-175/tarea.md
- tareas/03-en-revision/TASK-175/planificacion/
- crates/tc2/src/ciclo/autorrevision.rs
- crates/tc2/src/ciclo/mod.rs
- crates/tc2/src/i18n/catalogo/ciclo.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/revision/operacion.rs
- crates/tc2/src/tarea/cuerpo.rs
- crates/tc2/src/tarea/mod.rs
- crates/tc2/tests/terminar.rs

## Commits a revisar (git log develop..HEAD)

````
1ebdb8f0 chore(TASK-175): autorrevision
92c366bd refactor(TASK-175): linea_4d sin la comprobacion redundante
d2295ae3 feat(TASK-175): tc2 autorrevision anota la linea 4D en la rama de estado
4ead12cf chore(TASK-175): tarea en curso
````

## Diff de tu dominio (8 fichero(s) de 11; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/ciclo/autorrevision.rs b/crates/tc2/src/ciclo/autorrevision.rs
new file mode 100644
index 00000000..befe3f25
--- /dev/null
+++ b/crates/tc2/src/ciclo/autorrevision.rs
@@ -0,0 +1,206 @@
+//! `tc2 autorrevision TASK-NNN <linea>` como operacion de la rama de estado
+//! (TASK-175): anade la linea de la autorrevision 4D a `## Autorrevision`,
+//! la que `review` exige desde la 2.0.0 (TASK-170b), sin tocar `tareas/` a
+//! mano.
+//!
+//! - Solo con la tarea `en-curso` o `en-revision` (las rondas siguientes
+//!   anotan su `- 4D ronda K` ya en revision) y de quien la lanza.
+//! - La linea tiene que leerse con la misma regla que `review`
+//!   ([`crate::tarea::linea_4d`]); si no, `rechazada
+//!   motivo=linea-4d-invalida`. Una linea por llamada: con un salto dentro,
+//!   tambien.
+//! - Va al final de la seccion, que se crea si falta. La misma linea ya
+//!   anotada: `sin-cambios`. No es una fase: no anade fila de transicion.
+//!   Exige red, como `resultado`.
+
+use super::operacion::Lanzada;
+use crate::estado::{AnotacionConDueno, Cambio, Estado, Fallo, Operacion, por_estado};
+use crate::i18n::Mensaje;
+use crate::i18n::catalogo::ciclo as txt;
+use crate::identidad::Quien;
+use crate::tarea::{AUTORREVISION, EN_CURSO, EN_REVISION, linea_4d};
+
+/// Nombre de la orden y de la operacion.
+pub const NOMBRE: &str = "autorrevision";
+
+/// Anadir `linea` a `## Autorrevision` de la tarea.
+#[derive(Debug)]
+pub struct AnotarAutorrevision {
+    pub(super) base: Lanzada,
+    linea: String,
+}
+
+impl AnotarAutorrevision {
+    /// `autorrevision` de la tarea `id` por `quien`, con la linea tal como
+    /// llego (sin los espacios de alrededor).
+    pub fn nueva(id: &str, quien: &Quien, linea: &str, ahora: u64) -> Self {
+        Self {
+            base: Lanzada::nueva(id, quien.asignado(), quien.decidido_por(), ahora),
+            linea: linea.trim().to_owned(),
+        }
+    }
+}
+
+impl Operacion for AnotarAutorrevision {
+    fn nombre(&self) -> &str {
+        NOMBRE
+    }
+
+    fn anotacion(&self) -> String {
+        AnotacionConDueno {
+            orden: NOMBRE,
+            id: &self.base.id,
+            asignado: self.base.asignado.clone(),
+            resto: None,
+        }
+        .escribir()
+    }
+
+    fn exige_red(&self) -> bool {
+        // La linea no cabe en la anotacion: sin red falla, nunca queda
+        // pendiente (como `resultado`).
+        true
+    }
+
+    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
+        let id = &self.base.id;
+        let (t, mut c) = self.base.tarea(estado, NOMBRE)?;
+        if t.estado != EN_CURSO && t.estado != EN_REVISION {
+            return Err(por_estado(id, &t.estado, NOMBRE, &[EN_CURSO, EN_REVISION]));
+        }
+        if self.linea.contains('\n') || linea_4d(&self.linea).is_none() {
+            return Err(Fallo::de_tarea(
+                "linea-4d-invalida",
+                Mensaje::nuevo(&txt::LINEA_4D_INVALIDA),
+                id,
+            ));
+        }
+        let previas: Vec<String> = c
+            .seccion(AUTORREVISION)
+            .map(|s| {
+                s.texto
+                    .lines()
+                    .skip(1)
+                    .map(str::trim_end)
+                    .filter(|l| !l.is_empty())
+                    .map(str::to_owned)
+                    .collect()
+            })
+            .unwrap_or_default();
+        if previas.iter().any(|l| l.trim() == self.linea) {
+            return Ok(Vec::new());
+        }
+        let mut texto = format!("## {AUTORREVISION}\n\n");
+        for l in previas.iter().chain(std::iter::once(&self.linea)) {
+            texto.push_str(l);
+            texto.push('\n');
+        }
+        texto.push('\n');
+        c.poner_seccion(AUTORREVISION, texto);
+        Ok(vec![Cambio::nuevo(
+            format!("{id}/tarea.md"),
+            t.escribir(&c),
+        )])
+    }
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+    use crate::estado::prueba::{EnMemoria, ana};
+    use crate::tarea::{Asignado, Cuerpo, Tarea};
+    use std::collections::BTreeMap;
+
+    const T0: u64 = 1_800_000_000;
+    const L1: &str = "- 4D — e4dd026f: helper buscado; 2 tests mutados";
+    const L2: &str = "- 4D ronda 2 — 0a1b2c3d: usos buscados, 1 test mutado";
+
+    /// Una tarea `id` en `estado` de ana (o de otra persona), con el cuerpo
+    /// de la plantilla.
+    fn md(id: &str, estado: &str, de_ana: bool) -> String {
+        let mut t = Tarea::nueva(id, "Uno", "2026-11-01");
+        t.estado = estado.to_owned();
+        t.asignado_a = Some(if de_ana {
+            ana().asignado()
+        } else {
+            Asignado::Persona {
+                id: 99,
+                login: "otra".to_owned(),
+            }
+        });
+        t.escribir(&Cuerpo::plantilla())
+    }
+
+    fn anotar(e: &EnMemoria, id: &str, linea: &str) -> Result<Vec<Cambio>, Fallo> {
+        AnotarAutorrevision::nueva(id, &ana(), linea, T0).aplicar(e)
+    }
+
+    fn motivo(r: Result<Vec<Cambio>, Fallo>) -> String {
+        match r {
+            Err(Fallo::Rechazada { motivo, .. }) => motivo,
+            otro => format!("{otro:?}"),
+        }
+    }
+
+    fn una(id: &str, md: String) -> EnMemoria {
+        EnMemoria(BTreeMap::from([(format!("{id}/tarea.md"), md)]))
+    }
+
+    /// C1 de TASK-175: en curso crea `## Autorrevision` antes de
+    /// `## Transiciones` con la linea, que `review` lee como la ultima 4D;
+    /// en revision anade la de la ronda siguiente detras sin tocar la
+    /// primera; la misma linea otra vez, ningun cambio.
+    #[test]
+    fn anota_la_linea_en_curso_y_en_revision() -> Result<(), String> {
+        let e = una("TASK-001", md("TASK-001", "en-curso", true));
+        let c = anotar(&e, "TASK-001", &format!("  {L1} ")).map_err(|f| format!("{f:?}"))?;
+        let texto = c.first().map(|c| c.contenido.clone()).unwrap_or_default();
+        assert!(
+            texto.contains(&format!("\n## {AUTORREVISION}\n\n{L1}\n\n## Transiciones")),
+            "{texto}"
+        );
+        let leer = |s: &str| match crate::tarea::leer(s) {
+            Ok(crate::tarea::Documento::Formato2(_, c)) => c.autorrevision_4d(),
+            otro => Err(format!("{otro:?}")),
+        };
+        assert_eq!(leer(&texto)?.map(|a| a.mutados), Some(2));
+
+        let en_rev = una("TASK-001", texto.replace("en-curso", "en-revision"));
+        let c = anotar(&en_rev, "TASK-001", L2).map_err(|f| format!("{f:?}"))?;
+        let segundo = c.first().map(|c| c.contenido.clone()).unwrap_or_default();
+        assert!(
+            segundo.contains(&format!("{L1}\n{L2}\n\n## Transiciones")),
+            "{segundo}"
+        );
+        assert_eq!(leer(&segundo)?.and_then(|a| a.ronda), Some(2));
+        assert_eq!(
+            anotar(&una("TASK-001", segundo), "TASK-001", L1),
+            Ok(Vec::new())
+        );
+        Ok(())
+    }
+
+    /// C1 de TASK-175: otro estado da `estado-no-valido`; una linea que no
+    /// es 4D, sin `N tests mutados` o con un salto, `linea-4d-invalida`; la
+    /// tarea de otra persona, `de-otra-persona`.
+    #[test]
+    fn estado_linea_o_persona_que_no_valen_se_rechazan() {
+        let e = una("TASK-002", md("TASK-002", "en-diseno", true));
+        assert_eq!(motivo(anotar(&e, "TASK-002", L1)), "estado-no-valido");
+        let e = una("TASK-001", md("TASK-001", "en-curso", true));
+        for mala in [
+            "hecho",
+            "- 4D — e4dd026f: helper buscado",
+            "- 4D — NOHEX123: 1 test mutado",
+            &format!("{L1}\n{L2}"),
+        ] {
+            assert_eq!(
+                motivo(anotar(&e, "TASK-001", mala)),
+                "linea-4d-invalida",
+                "{mala}"
+            );
+        }
+        let e = una("TASK-003", md("TASK-003", "en-curso", false));
+        assert_eq!(motivo(anotar(&e, "TASK-003", L1)), "de-otra-persona");
+    }
+}
diff --git a/crates/tc2/src/ciclo/mod.rs b/crates/tc2/src/ciclo/mod.rs
index 7ce69005..1a527564 100644
--- a/crates/tc2/src/ciclo/mod.rs
+++ b/crates/tc2/src/ciclo/mod.rs
@@ -50,10 +50,16 @@
 //!   de `plan guardar`); despues [`resultado::PonerResultado`] por la
 //!   transaccion, que escribe el `## Resultado` que `finish` exige.
 //!
+//! - `autorrevision [--json] TASK-NNN <linea...>` (TASK-175): los argumentos
+//!   (tras el id, unidos con un espacio, son la linea), `fetch` (exige red)
+//!   y quien la lanza; despues [`autorrevision::AnotarAutorrevision`] por la
+//!   transaccion, que anade la linea 4D que `review` exige.
+//!
 //! Lanzadas desde un worktree de tarea escriben el estado en el principal
 //! (lo localiza la transaccion). El entorno es el de `start`
 //! ([`crate::toma::Entorno`]).
 
+pub mod autorrevision;
 pub mod liberar;
 pub mod operacion;
 pub mod resultado;
@@ -151,6 +157,35 @@ fn paso_resultado(e: &Entorno<'_>, id: &str, fichero: &str) -> Result<Informe, I
     }
 }
 
+/// `autorrevision TASK-NNN <linea...>` (TASK-175; sin `--json`, que quita
+/// `lib.rs`): los argumentos antes de nada; despues el remoto y quien la
+/// lanza. La linea son los argumentos tras el id unidos con un espacio, asi
+/// que va igual entrecomillada que suelta.
+pub fn orden_autorrevision(args: &[String], e: &Entorno<'_>) -> Informe {
+    let u = |motivo: &str| uso(autorrevision::NOMBRE, motivo, &txt::USO_AUTORREVISION);
+    let (id, linea) = match args {
+        [] => return u("sin-id"),
+        [id, ..] if !crate::tarea::id_valido(id) => return u("id-invalido"),
+        [_] => return u("sin-linea"),
+        [id, resto @ ..] => (id, resto.join(" ")),
+    };
+    let i = match paso_autorrevision(e, id, &linea) {
+        Ok(i) | Err(i) => i,
+    };
+    como_orden(i, autorrevision::NOMBRE, "id", id)
+}
+
+fn paso_autorrevision(e: &Entorno<'_>, id: &str, linea: &str) -> Result<Informe, Informe> {
+    git::traer(e.git, e.dir, autorrevision::NOMBRE)?;
+    let quien = (e.quien)()?;
+    let op = autorrevision::AnotarAutorrevision::nueva(id, &quien, linea, e.ahora);
+    let t = crate::roadmap::transaccion_con_roadmap(e.git, e.dir, e.catalogo, &op);
+    match t.resultado {
+        Resultado::Ok | Resultado::SinCambios => Ok(t),
+        _ => Err(con_dueno(t, op.base.dueno.login())),
+    }
+}
+
 /// Opcion de `pausa` con la nota de retomada (TASK-172a).
 pub const OPCION_NOTA: &str = "--nota";
 
diff --git a/crates/tc2/src/i18n/catalogo/ciclo.rs b/crates/tc2/src/i18n/catalogo/ciclo.rs
index dbd42b4e..46c79add 100644
--- a/crates/tc2/src/i18n/catalogo/ciclo.rs
+++ b/crates/tc2/src/i18n/catalogo/ciclo.rs
@@ -51,6 +51,18 @@ crate::i18n::textos! {
         es: "el resultado lleva otra seccion (una linea que empieza por ## ): quitala, partiria el tarea.md",
         en: "the result contains another section (a line starting with ## ): remove it, it would split tarea.md",
     }
+    USO_AUTORREVISION {
+        es: "uso: autorrevision [--json] TASK-NNN <linea 4D>",
+        en: "usage: autorrevision [--json] TASK-NNN <4D line>",
+    }
+    QUE_AUTORREVISION {
+        es: "Anota una linea de la autorrevision 4D en ## Autorrevision de una tarea en curso o en revision.",
+        en: "Adds a 4D self-review line to ## Autorrevision of a task in progress or under review.",
+    }
+    LINEA_4D_INVALIDA {
+        es: "la linea no tiene la forma de la autorrevision 4D: `- 4D — <sha>: ... N tests mutados` (o `- 4D ronda K — ...`, `- 4D menores — ...`)",
+        en: "the line does not have the 4D self-review form: `- 4D — <sha>: ... N tests mutados` (or `- 4D ronda K — ...`, `- 4D menores — ...`)",
+    }
     USO_DESCARTAR {
         es: "uso: descartar [--json] TASK-NNN \"<motivo>\"",
         en: "usage: descartar [--json] TASK-NNN \"<reason>\"",
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index ab624659..1e2195f6 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -187,6 +187,11 @@ where
         ciclo::resultado::NOMBRE => de_una_tarea(ciclo::resultado::NOMBRE, (json, idioma), |e| {
             ciclo::orden_resultado(&resto, e)
         }),
+        ciclo::autorrevision::NOMBRE => {
+            de_una_tarea(ciclo::autorrevision::NOMBRE, (json, idioma), |e| {
+                ciclo::orden_autorrevision(&resto, e)
+            })
+        }
         ciclo::DESCARTAR => de_una_tarea(ciclo::DESCARTAR, (json, idioma), |e| {
             ciclo::orden_descartar(&resto, e)
         }),
diff --git a/crates/tc2/src/revision/operacion.rs b/crates/tc2/src/revision/operacion.rs
index 0e2ddaab..b2f1248c 100644
--- a/crates/tc2/src/revision/operacion.rs
+++ b/crates/tc2/src/revision/operacion.rs
@@ -382,6 +382,35 @@ mod tests {
         assert!(r.as_ref().is_ok_and(|c| c.len() == 1), "{r:?}");
     }
 
+    /// C2 de TASK-175: aprobada con 2.0.0 y sin linea 4D, `review` rechaza
+    /// `sin-autorrevision-4d`; tras `tc2 autorrevision` sobre el mismo
+    /// estado, el mismo `review` pasa a revision.
+    #[test]
+    fn tras_tc2_autorrevision_review_no_rechaza() {
+        let op = Revisar::nueva("TASK-001", &ana(), AHORA);
+        let sin = aprobada(Some("2.0.0"), None);
+        let r = op.aplicar(&estado(&[("TASK-001", sin.clone())]));
+        assert_eq!(motivo(&r), Some("sin-autorrevision-4d"));
+        let anotar = crate::ciclo::autorrevision::AnotarAutorrevision::nueva(
+            "TASK-001",
+            &ana(),
+            "- 4D — e4dd026f: helper buscado, 1 test mutado",
+            AHORA,
+        );
+        let con = anotar
+            .aplicar(&estado(&[("TASK-001", sin)]))
+            .ok()
+            .and_then(|c| c.first().map(|c| c.contenido.clone()))
+            .unwrap_or_default();
+        let r = op.aplicar(&estado(&[("TASK-001", con)]));
+        let nuevo = r
+            .as_ref()
+            .ok()
+            .and_then(|c| c.first().map(|c| c.contenido.clone()))
+            .unwrap_or_default();
+        assert!(nuevo.contains("estado: \"en-revision\""), "{r:?}");
+    }
+
     /// TASK-170b (C2): aprobada con 0.20.0 (taskctl), 0.0.0, una prerelease
     /// de la 2.0.0, una version que no es semver o sin fila `approve`, no se
     /// exige la linea 4D.
diff --git a/crates/tc2/src/tarea/cuerpo.rs b/crates/tc2/src/tarea/cuerpo.rs
index 4f1e1fab..30b48b71 100644
--- a/crates/tc2/src/tarea/cuerpo.rs
+++ b/crates/tc2/src/tarea/cuerpo.rs
@@ -448,7 +448,9 @@ impl Retomada {
 }
 
 /// Titulo de la seccion de la autorrevision (TASK-170b).
-const AUTORREVISION: &str = "Autorrevision";
+/// Titulo de la seccion de la autorrevision (TASK-170b; la escribe
+/// `tc2 autorrevision`, TASK-175).
+pub const AUTORREVISION: &str = "Autorrevision";
 /// Titulo de la seccion con el dato de un cambio del metodo (TASK-060b).
 const DATO_QUE_LO_MOTIVA: &str = "Dato que lo motiva";
 
@@ -500,6 +502,15 @@ fn es_linea_4d(linea: &str) -> bool {
         .is_some_and(|r| r.is_empty() || r.starts_with(' '))
 }
 
+/// La linea 4D `linea` (con o sin espacios alrededor) leida con la regla
+/// que exige `review` (TASK-170b); `None` si no es una linea 4D o esta mal
+/// formada. La valida `tc2 autorrevision` antes de anotarla (TASK-175).
+/// Basta `leer_linea_4d`: entre `- 4D` y la raya solo admite nada,
+/// ` menores` o ` ronda K`, asi que ya descarta `- 4Dx`.
+pub fn linea_4d(linea: &str) -> Option<Autorrevision4d> {
+    leer_linea_4d(linea.trim())
+}
+
 /// Lee una linea 4D ya recortada; `None` si no tiene la forma de la adenda.
 fn leer_linea_4d(linea: &str) -> Option<Autorrevision4d> {
     let (cabecera, resto) = linea.strip_prefix(LINEA_4D)?.split_once(GUION_4D)?;
diff --git a/crates/tc2/src/tarea/mod.rs b/crates/tc2/src/tarea/mod.rs
index 19c38047..171445a9 100644
--- a/crates/tc2/src/tarea/mod.rs
+++ b/crates/tc2/src/tarea/mod.rs
@@ -20,7 +20,8 @@ use std::fmt;
 
 pub use coste::{Aplicado, Coste, FASE_PAUSA, FilaCoste, Uso, anotar_operaciones_git};
 pub use cuerpo::{
-    Autorrevision4d, Cuerpo, FilaTransicion, PAUSA, REANUDAR, Retomada, Seccion, Transicion,
+    AUTORREVISION, Autorrevision4d, Cuerpo, FilaTransicion, PAUSA, REANUDAR, Retomada, Seccion,
+    Transicion, linea_4d,
 };
 pub use modelo::{
     ABIERTOS, Asignado, CERRADOS, COMPLEJIDADES, DESCARTADA, EN_CURSO, EN_DISENO, EN_REVISION,
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-175/planificacion/brainstorm/peticion-unificador-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-175/planificacion/plan-final.md                       | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-175/tarea.md                                          | 6 +++++-
 3 files changed, 5 insertions(+), 1 deletion(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/terminar.rs"
````

````
crates/tc2/tests/terminar.rs | 40 ++++++++++++++++++++++++++++++++++++++++
 1 file changed, 40 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `nueva` (crates/tc2/src/ciclo/autorrevision.rs:36) ~ `nueva` (crates/tc2/src/alta.rs:54), `nueva` (crates/tc2/src/alta.rs:323), `nueva` (crates/tc2/src/ciclo/liberar.rs:83) y 66 mas
- `nombre` (crates/tc2/src/ciclo/autorrevision.rs:45) ~ `nombre` (crates/tc2/src/alta.rs:402), `nombre` (crates/tc2/src/auto/fase.rs:24), `nombre` (crates/tc2/src/carril.rs:39) y 56 mas
- `anotacion` (crates/tc2/src/ciclo/autorrevision.rs:49) ~ `anotacion` (crates/tc2/src/alta.rs:405), `anotacion` (crates/tc2/src/ciclo/liberar.rs:225), `anotacion` (crates/tc2/src/ciclo/liberar.rs:302) y 36 mas
- `exige_red` (crates/tc2/src/ciclo/autorrevision.rs:59) ~ `exige_red` (crates/tc2/src/alta.rs:408), `exige_red` (crates/tc2/src/ciclo/liberar.rs:229), `exige_red` (crates/tc2/src/ciclo/liberar.rs:312) y 34 mas
- `aplicar` (crates/tc2/src/ciclo/autorrevision.rs:65) ~ `aplica` (crates/tc2/src/inventario.rs:779), `aplicar` (crates/tc2/src/alta.rs:412), `aplicar` (crates/tc2/src/ciclo/liberar.rs:234) y 39 mas
- `anotar` (crates/tc2/src/ciclo/autorrevision.rs:134) ~ `anotar` (crates/tc2/src/estado/frescura.rs:323), `Anotar` (crates/tc2/src/lote/diario.rs:373), `anotar` (crates/tc2/src/lote/mod.rs:774) y 5 mas
- `motivo` (crates/tc2/src/ciclo/autorrevision.rs:138) ~ `motivo` (crates/tc2/src/ciclo/resultado.rs:132), `Motivo` (crates/tc2/src/config/mod.rs:360), `motivo` (crates/tc2/src/desinstalar/texto.rs:40) y 14 mas
- `una` (crates/tc2/src/ciclo/autorrevision.rs:145) ~ `una` (crates/tc2/src/config/mod.rs:414), `una` (crates/tc2/src/hallazgos/mod.rs:2099), `una` (crates/tc2/src/hallazgos/orden.rs:131)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `anotacion` (crates/tc2/src/ciclo/autorrevision.rs:49) ~ `anotacion` (crates/tc2/src/ciclo/resultado.rs:63): 100 %
- `anotar` (crates/tc2/src/ciclo/autorrevision.rs:134) ~ `poner` (crates/tc2/src/ciclo/resultado.rs:128): 100 %
- `motivo` (crates/tc2/src/ciclo/autorrevision.rs:138) ~ `motivo` (crates/tc2/src/ciclo/resultado.rs:132): 100 %
- `nueva` (crates/tc2/src/ciclo/autorrevision.rs:36) ~ `nueva` (crates/tc2/src/ciclo/operacion.rs:205): 93 %
- `anotacion` (crates/tc2/src/ciclo/autorrevision.rs:49) ~ `anotacion` (crates/tc2/src/plan/aprobar.rs:155): 93 %
- `anotacion` (crates/tc2/src/ciclo/autorrevision.rs:49) ~ `anotacion` (crates/tc2/src/plan/aprobar.rs:507): 93 %
- `anotacion` (crates/tc2/src/ciclo/autorrevision.rs:49) ~ `anotacion` (crates/tc2/src/toma/operacion.rs:140): 93 %
- `anotacion` (crates/tc2/src/ciclo/autorrevision.rs:49) ~ `anotacion` (crates/tc2/src/plan/aprobar.rs:361): 92 %

