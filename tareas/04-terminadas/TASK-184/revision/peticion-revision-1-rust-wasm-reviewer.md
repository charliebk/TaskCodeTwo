# Peticion de revision — TASK-184 (ronda 1)

- Tarea: TASK-184 — tc2 resultado: escribir el Resultado de una tarea en la rama de estado
- Rama revisada: feature/task-184-tc2-resultado-escribir-el-resultado-de-u
- Rama base: develop
- Commit revisado (HEAD): d6cc83534abb9ad26a672255d065bf69d00e07fc
- Fecha: 2026-12-09
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-184 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-184/tarea.md
- tareas/03-en-revision/TASK-184/planificacion/
- crates/tc2/src/ciclo/mod.rs
- crates/tc2/src/ciclo/operacion.rs
- crates/tc2/src/ciclo/resultado.rs
- crates/tc2/src/i18n/catalogo/ciclo.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/plan/mod.rs
- crates/tc2/tests/referencia.rs
- crates/tc2/tests/terminar.rs

## Commits a revisar (git log develop..HEAD)

````
d6cc8353 chore(TASK-184): autorrevision
739bec1a fix(TASK-184): tests sin unwrap
f1725eed feat(TASK-184): tc2 resultado escribe el Resultado en la rama de estado
7d34e8df chore(TASK-184): tarea en curso
````

## Diff de tu dominio (8 fichero(s) de 13; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/ciclo/mod.rs b/crates/tc2/src/ciclo/mod.rs
index 04d621b3..7ce69005 100644
--- a/crates/tc2/src/ciclo/mod.rs
+++ b/crates/tc2/src/ciclo/mod.rs
@@ -45,12 +45,18 @@
 //!   nada (D4). Publicada, el worktree se quita como en `descartar`. La rama
 //!   no se toca nunca: la siguiente persona la retoma con `start`.
 //!
+//! - `resultado [--json] TASK-NNN <fichero>` (TASK-184): los argumentos,
+//!   `fetch` (exige red), quien la lanza y el fichero (los textos y el tope
+//!   de `plan guardar`); despues [`resultado::PonerResultado`] por la
+//!   transaccion, que escribe el `## Resultado` que `finish` exige.
+//!
 //! Lanzadas desde un worktree de tarea escriben el estado en el principal
 //! (lo localiza la transaccion). El entorno es el de `start`
 //! ([`crate::toma::Entorno`]).
 
 pub mod liberar;
 pub mod operacion;
+pub mod resultado;
 
 use std::path::Path;
 
@@ -107,6 +113,44 @@ pub fn orden_descartar(args: &[String], e: &Entorno<'_>) -> Informe {
     }
 }
 
+/// `resultado TASK-NNN <fichero>` (TASK-184; sin `--json`, que quita
+/// `lib.rs`): los argumentos antes de nada; despues el remoto y quien la
+/// lanza, y solo entonces el fichero (UTF-8, no vacio y de
+/// [`crate::lectura::MAX_BYTES`] como mucho, con los textos de `plan
+/// guardar`), como `tc2 guardar`: el repo va antes que las rutas.
+pub fn orden_resultado(args: &[String], e: &Entorno<'_>) -> Informe {
+    let u = |motivo: &str| uso(resultado::NOMBRE, motivo, &txt::USO_RESULTADO);
+    let (id, fichero) = match args {
+        [] => return u("sin-id"),
+        [id, ..] if !crate::tarea::id_valido(id) => return u("id-invalido"),
+        [_] => return u("sin-fichero"),
+        [id, f] => (id, f),
+        _ => return u("argumentos-de-mas"),
+    };
+    let i = match paso_resultado(e, id, fichero) {
+        Ok(i) | Err(i) => i,
+    };
+    como_orden(i, resultado::NOMBRE, "id", id)
+}
+
+fn paso_resultado(e: &Entorno<'_>, id: &str, fichero: &str) -> Result<Informe, Informe> {
+    git::traer(e.git, e.dir, resultado::NOMBRE)?;
+    let quien = (e.quien)()?;
+    let texto = crate::lectura::fichero_o_uso(
+        resultado::NOMBRE,
+        &e.dir.join(fichero),
+        crate::lectura::MAX_BYTES,
+        &crate::plan::TEXTOS,
+        |r| crate::plan::grande_de(resultado::NOMBRE, r),
+    )?;
+    let op = resultado::PonerResultado::nueva(id, &quien, &texto, e.ahora);
+    let t = crate::roadmap::transaccion_con_roadmap(e.git, e.dir, e.catalogo, &op);
+    match t.resultado {
+        Resultado::Ok | Resultado::SinCambios => Ok(t),
+        _ => Err(con_dueno(t, op.base.dueno.login())),
+    }
+}
+
 /// Opcion de `pausa` con la nota de retomada (TASK-172a).
 pub const OPCION_NOTA: &str = "--nota";
 
diff --git a/crates/tc2/src/ciclo/operacion.rs b/crates/tc2/src/ciclo/operacion.rs
index 80371b8e..c284a685 100644
--- a/crates/tc2/src/ciclo/operacion.rs
+++ b/crates/tc2/src/ciclo/operacion.rs
@@ -120,7 +120,7 @@ impl Lanzada {
 
     /// La tarea de `estado`, si quien lanza `orden` puede cambiarla (D2): la
     /// lleva el o nadie.
-    fn tarea(&self, estado: &dyn Estado, orden: &str) -> Result<(Tarea, Cuerpo), Fallo> {
+    pub(super) fn tarea(&self, estado: &dyn Estado, orden: &str) -> Result<(Tarea, Cuerpo), Fallo> {
         tarea_propia(
             estado,
             &self.id,
diff --git a/crates/tc2/src/ciclo/resultado.rs b/crates/tc2/src/ciclo/resultado.rs
new file mode 100644
index 00000000..c9029d36
--- /dev/null
+++ b/crates/tc2/src/ciclo/resultado.rs
@@ -0,0 +1,227 @@
+//! `tc2 resultado TASK-NNN <fichero>` como operacion de la rama de estado
+//! (TASK-184): escribe la seccion `## Resultado` del `tarea.md`, la que
+//! `finish` exige rellena, sin tocar `tareas/` a mano.
+//!
+//! - Solo con la tarea `en-revision` y de quien la lanza (la de otra persona
+//!   se rechaza como en `pausa`).
+//! - El texto: finales CRLF a LF y, si empieza por la linea `## Resultado`
+//!   (quien copia la seccion entera), sin ella. Vacio despues, `rechazada
+//!   motivo=resultado-vacio`; con otra linea `## ` (otra seccion, que
+//!   partiria el `tarea.md`), `rechazada motivo=seccion-dentro`.
+//! - El mismo texto ya publicado: `sin-cambios`. No es una fase: no anade
+//!   fila de transicion. Exige red: el texto no cabe en la anotacion.
+
+use super::operacion::Lanzada;
+use crate::estado::{AnotacionConDueno, Cambio, Estado, Fallo, Operacion, por_estado};
+use crate::i18n::Mensaje;
+use crate::i18n::catalogo::ciclo as txt;
+use crate::identidad::Quien;
+use crate::tarea::EN_REVISION;
+
+/// Nombre de la orden y de la operacion.
+pub const NOMBRE: &str = "resultado";
+
+/// Titulo de la seccion.
+const SECCION: &str = "Resultado";
+
+/// Escribir `texto` como `## Resultado` de la tarea.
+#[derive(Debug)]
+pub struct PonerResultado {
+    pub(super) base: Lanzada,
+    texto: String,
+}
+
+impl PonerResultado {
+    /// `resultado` de la tarea `id` por `quien`, con el texto del fichero
+    /// tal como se leyo.
+    pub fn nueva(id: &str, quien: &Quien, texto: &str, ahora: u64) -> Self {
+        Self {
+            base: Lanzada::nueva(id, quien.asignado(), quien.decidido_por(), ahora),
+            texto: normalizar(texto),
+        }
+    }
+}
+
+/// CRLF a LF, sin la cabecera `## Resultado` si el texto empieza por ella y
+/// sin lineas en blanco al principio ni al final.
+fn normalizar(texto: &str) -> String {
+    let t = texto.replace("\r\n", "\n");
+    let t = t.trim_start_matches('\n');
+    let sin_cabecera = match t.split_once('\n') {
+        Some((primera, resto)) if primera.trim_end() == format!("## {SECCION}") => resto,
+        None if t.trim_end() == format!("## {SECCION}") => "",
+        _ => t,
+    };
+    sin_cabecera.trim_matches('\n').to_owned()
+}
+
+impl Operacion for PonerResultado {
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
+        // El texto no cabe en la anotacion: sin red falla, nunca queda
+        // pendiente (como `plan guardar`).
+        true
+    }
+
+    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
+        let id = &self.base.id;
+        let (t, mut c) = self.base.tarea(estado, NOMBRE)?;
+        if t.estado != EN_REVISION {
+            return Err(por_estado(id, &t.estado, NOMBRE, &[EN_REVISION]));
+        }
+        if self.texto.trim().is_empty() {
+            return Err(Fallo::de_tarea(
+                "resultado-vacio",
+                Mensaje::nuevo(&txt::RESULTADO_VACIO),
+                id,
+            ));
+        }
+        if self.texto.lines().any(|l| l.starts_with("## ")) {
+            return Err(Fallo::de_tarea(
+                "seccion-dentro",
+                Mensaje::nuevo(&txt::SECCION_DENTRO),
+                id,
+            ));
+        }
+        let antes = t.escribir(&c);
+        c.poner_seccion(SECCION, format!("## {SECCION}\n\n{}\n\n", self.texto));
+        let despues = t.escribir(&c);
+        if despues == antes {
+            return Ok(Vec::new());
+        }
+        Ok(vec![Cambio::nuevo(format!("{id}/tarea.md"), despues)])
+    }
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+    use crate::estado::prueba::{EnMemoria, ana};
+    use crate::tarea::{Cuerpo, Tarea};
+    use std::collections::BTreeMap;
+
+    const T0: u64 = 1_800_000_000;
+
+    /// Una tarea `id` en `estado` de ana, con el cuerpo de la plantilla.
+    fn md(id: &str, estado: &str, asignada: bool) -> String {
+        let mut t = Tarea::nueva(id, "Uno", "2026-11-01");
+        t.estado = estado.to_owned();
+        if asignada {
+            t.asignado_a = Some(ana().asignado());
+        }
+        t.escribir(&Cuerpo::plantilla())
+    }
+
+    fn poner(e: &EnMemoria, id: &str, texto: &str) -> Result<Vec<Cambio>, Fallo> {
+        PonerResultado::nueva(id, &ana(), texto, T0).aplicar(e)
+    }
+
+    fn motivo(r: Result<Vec<Cambio>, Fallo>) -> String {
+        match r {
+            Err(Fallo::Rechazada { motivo, .. }) => motivo,
+            otro => format!("{otro:?}"),
+        }
+    }
+
+    /// C1 de TASK-184: en `en-revision`, el `## Resultado` queda relleno con
+    /// el texto (la regla de `finish`), una sola vez aunque el fichero traiga
+    /// su cabecera y con CRLF; el resto del cuerpo, igual. Otro estado da
+    /// `estado-no-valido`; el mismo texto, ningun cambio.
+    #[test]
+    fn pone_resultado_solo_en_revision() -> Result<(), String> {
+        let e = EnMemoria(BTreeMap::from([
+            (
+                "TASK-001/tarea.md".to_owned(),
+                md("TASK-001", "en-revision", true),
+            ),
+            (
+                "TASK-002/tarea.md".to_owned(),
+                md("TASK-002", "en-curso", true),
+            ),
+        ]));
+        let cambios = poner(
+            &e,
+            "TASK-001",
+            "## Resultado\r\n\r\nHecho: a.\r\nNo: b.\r\n",
+        )
+        .map_err(|f| format!("{f:?}"))?;
+        assert_eq!(cambios.len(), 1);
+        let texto = &cambios[0].contenido;
+        let Ok(crate::tarea::Documento::Formato2(_, c)) = crate::tarea::leer(texto) else {
+            return Err(format!("no es formato 2: {texto}"));
+        };
+        assert!(c.resultado_relleno(), "{texto}");
+        assert!(
+            texto.contains("\n## Resultado\n\nHecho: a.\nNo: b.\n\n"),
+            "{texto}"
+        );
+        assert_eq!(texto.matches("## Resultado").count(), 1, "{texto}");
+        assert!(!texto.contains('\r'), "{texto}");
+        let original = md("TASK-001", "en-revision", true);
+        let sin = |s: &str| {
+            s.split("## Resultado")
+                .next()
+                .unwrap_or_default()
+                .to_owned()
+        };
+        assert_eq!(sin(texto), sin(&original));
+        assert!(texto.contains("\n## Transiciones"), "{texto}");
+        assert_eq!(motivo(poner(&e, "TASK-002", "Hecho.")), "estado-no-valido");
+
+        let ya = EnMemoria(BTreeMap::from([(
+            "TASK-001/tarea.md".to_owned(),
+            texto.clone(),
+        )]));
+        assert_eq!(
+            poner(&ya, "TASK-001", "Hecho: a.\nNo: b.\n"),
+            Ok(Vec::new())
+        );
+        Ok(())
+    }
+
+    /// C1 de TASK-184: vacio (o solo la cabecera) da `resultado-vacio`; con
+    /// otra seccion dentro, `seccion-dentro`; la tarea de otra persona,
+    /// `de-otra-persona`.
+    #[test]
+    fn texto_vacio_o_con_otra_seccion_se_rechaza() {
+        let mut otra = Tarea::nueva("TASK-003", "Tres", "2026-11-01");
+        otra.estado = "en-revision".to_owned();
+        otra.asignado_a = Some(crate::tarea::Asignado::Persona {
+            id: 99,
+            login: "otra".to_owned(),
+        });
+        let e = EnMemoria(BTreeMap::from([
+            (
+                "TASK-001/tarea.md".to_owned(),
+                md("TASK-001", "en-revision", true),
+            ),
+            (
+                "TASK-003/tarea.md".to_owned(),
+                otra.escribir(&Cuerpo::plantilla()),
+            ),
+        ]));
+        assert_eq!(
+            motivo(poner(&e, "TASK-001", "## Resultado\n\n")),
+            "resultado-vacio"
+        );
+        assert_eq!(motivo(poner(&e, "TASK-001", " \n")), "resultado-vacio");
+        assert_eq!(
+            motivo(poner(&e, "TASK-001", "Hecho.\n\n## Otra\n\nx\n")),
+            "seccion-dentro"
+        );
+        assert_eq!(motivo(poner(&e, "TASK-003", "Hecho.")), "de-otra-persona");
+    }
+}
diff --git a/crates/tc2/src/i18n/catalogo/ciclo.rs b/crates/tc2/src/i18n/catalogo/ciclo.rs
index aea7ebad..dbd42b4e 100644
--- a/crates/tc2/src/i18n/catalogo/ciclo.rs
+++ b/crates/tc2/src/i18n/catalogo/ciclo.rs
@@ -35,6 +35,22 @@ crate::i18n::textos! {
         es: "el worktree de {id} tiene trabajo que se perderia ({que}): guardalo y publica la rama (tc2 guardar y tc2 actualizar-rama) antes de dejar la tarea",
         en: "the worktree of {id} has work that would be lost ({que}): save it and publish the branch (tc2 guardar and tc2 actualizar-rama) before leaving the task",
     }
+    USO_RESULTADO {
+        es: "uso: resultado [--json] TASK-NNN <fichero>",
+        en: "usage: resultado [--json] TASK-NNN <file>",
+    }
+    QUE_RESULTADO {
+        es: "Escribe el ## Resultado de una tarea en revision con el texto de un fichero.",
+        en: "Writes the ## Resultado of a task under review with the text of a file.",
+    }
+    RESULTADO_VACIO {
+        es: "el resultado esta vacio: escribe que se hizo y que no antes de publicarlo",
+        en: "the result is empty: write what was done and what was not before publishing it",
+    }
+    SECCION_DENTRO {
+        es: "el resultado lleva otra seccion (una linea que empieza por ## ): quitala, partiria el tarea.md",
+        en: "the result contains another section (a line starting with ## ): remove it, it would split tarea.md",
+    }
     USO_DESCARTAR {
         es: "uso: descartar [--json] TASK-NNN \"<motivo>\"",
         en: "usage: descartar [--json] TASK-NNN \"<reason>\"",
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index c078c720..ab624659 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -184,6 +184,9 @@ where
             });
             con_aviso_de_solape(s, solape.as_ref(), idioma)
         }
+        ciclo::resultado::NOMBRE => de_una_tarea(ciclo::resultado::NOMBRE, (json, idioma), |e| {
+            ciclo::orden_resultado(&resto, e)
+        }),
         ciclo::DESCARTAR => de_una_tarea(ciclo::DESCARTAR, (json, idioma), |e| {
             ciclo::orden_descartar(&resto, e)
         }),
diff --git a/crates/tc2/src/plan/mod.rs b/crates/tc2/src/plan/mod.rs
index 7805a4bb..259c3268 100644
--- a/crates/tc2/src/plan/mod.rs
+++ b/crates/tc2/src/plan/mod.rs
@@ -139,7 +139,7 @@ fn orden_guardar(args: &[String], e: &Entorno<'_>) -> Informe {
 /// ([`crate::lectura::fichero_o_uso`]: UTF-8, no vacio y de
 /// [`crate::lectura::MAX_BYTES`] como mucho; un fallo es `uso`, como el
 /// fichero de `import`).
-const TEXTOS: TextosDeFichero = TextosDeFichero {
+pub(crate) const TEXTOS: TextosDeFichero = TextosDeFichero {
     no_se_lee: &txt::NO_SE_LEE,
     no_utf8: &txt::NO_UTF8,
     vacio: &txt::VACIO,
@@ -147,8 +147,13 @@ const TEXTOS: TextosDeFichero = TextosDeFichero {
 
 /// El fichero a publicar que pasa de [`crate::lectura::MAX_BYTES`]:
 /// `motivo=grande`, con el tope y la ruta saneada en el diagnostico.
-fn grande(ruta: String) -> Informe {
-    Informe::nuevo(NOMBRE, Resultado::Uso)
+pub(crate) fn grande(ruta: String) -> Informe {
+    grande_de(NOMBRE, ruta)
+}
+
+/// [`grande`] a nombre de la orden `op` (`tc2 resultado`, TASK-184).
+pub(crate) fn grande_de(op: &str, ruta: String) -> Informe {
+    Informe::nuevo(op, Resultado::Uso)
         .con("motivo", "grande")
         .diagnostico(
             Mensaje::nuevo(&txt::GRANDE)
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-184/planificacion/brainstorm/peticion-unificador-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-184/planificacion/plan-final.md                       | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-184/tarea.md                                          | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````

## Tests del diff (2 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/referencia.rs" ":(literal)crates/tc2/tests/terminar.rs"
````

````
crates/tc2/tests/referencia.rs | 10 ++++++++++
 crates/tc2/tests/terminar.rs   | 73 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 2 files changed, 83 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `tarea` (crates/tc2/src/ciclo/operacion.rs:123) ~ `tarea` (crates/tc2/src/lote/mod.rs:883), `tarea` (crates/tc2/src/lote/planificar.rs:143), `tarea` (crates/tc2/src/metricas/acierto.rs:389) y 9 mas
- `nueva` (crates/tc2/src/ciclo/resultado.rs:37) ~ `nueva` (crates/tc2/src/alta.rs:54), `nueva` (crates/tc2/src/alta.rs:323), `nueva` (crates/tc2/src/ciclo/liberar.rs:83) y 65 mas
- `normalizar` (crates/tc2/src/ciclo/resultado.rs:47) ~ `normalizar` (crates/tc2/src/confianza/cierre.rs:129), `normalizar` (crates/tc2/src/git/mod.rs:251), `normalizar` (crates/tc2/src/regla4d/duplicacion.rs:65) y 3 mas
- `nombre` (crates/tc2/src/ciclo/resultado.rs:59) ~ `nombre` (crates/tc2/src/alta.rs:402), `nombre` (crates/tc2/src/auto/fase.rs:24), `nombre` (crates/tc2/src/carril.rs:39) y 55 mas
- `anotacion` (crates/tc2/src/ciclo/resultado.rs:63) ~ `anotacion` (crates/tc2/src/alta.rs:405), `anotacion` (crates/tc2/src/ciclo/liberar.rs:225), `anotacion` (crates/tc2/src/ciclo/liberar.rs:302) y 35 mas
- `exige_red` (crates/tc2/src/ciclo/resultado.rs:73) ~ `exige_red` (crates/tc2/src/alta.rs:408), `exige_red` (crates/tc2/src/ciclo/liberar.rs:229), `exige_red` (crates/tc2/src/ciclo/liberar.rs:312) y 33 mas
- `aplicar` (crates/tc2/src/ciclo/resultado.rs:79) ~ `aplica` (crates/tc2/src/inventario.rs:779), `aplicar` (crates/tc2/src/alta.rs:412), `aplicar` (crates/tc2/src/ciclo/liberar.rs:234) y 38 mas
- `poner` (crates/tc2/src/ciclo/resultado.rs:128) ~ `Poner` (crates/tc2/tests/comun/ops.rs:169), `poner` (crates/tc2/tests/comun/remoto.rs:128)
- `motivo` (crates/tc2/src/ciclo/resultado.rs:132) ~ `Motivo` (crates/tc2/src/config/mod.rs:360), `motivo` (crates/tc2/src/desinstalar/texto.rs:40), `Motivo` (crates/tc2/src/doctor/capacidades.rs:129) y 13 mas
- `grande` (crates/tc2/src/plan/mod.rs:150) ~ `grande` (crates/tc2/src/importar/fichero.rs:179)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `anotacion` (crates/tc2/src/ciclo/resultado.rs:63) ~ `anotacion` (crates/tc2/src/plan/aprobar.rs:155): 93 %
- `anotacion` (crates/tc2/src/ciclo/resultado.rs:63) ~ `anotacion` (crates/tc2/src/plan/aprobar.rs:507): 93 %
- `anotacion` (crates/tc2/src/ciclo/resultado.rs:63) ~ `anotacion` (crates/tc2/src/toma/operacion.rs:140): 93 %
- `anotacion` (crates/tc2/src/ciclo/resultado.rs:63) ~ `anotacion` (crates/tc2/src/plan/aprobar.rs:361): 92 %

