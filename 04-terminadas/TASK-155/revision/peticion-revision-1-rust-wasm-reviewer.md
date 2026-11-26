# Peticion de revision — TASK-155 (ronda 1)

- Tarea: TASK-155 — Regla 4D: Preambulo de ordenes con dueno
- Rama revisada: fix/task-155-regla-4d-preambulo-de-ordenes-con-dueno
- Rama base: develop
- Commit revisado (HEAD): 0848468e918d8ec7a96150b9c159d4a27301c623
- Fecha: 2026-11-26
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-155 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-155/tarea.md
- tareas/03-en-revision/TASK-155/planificacion/
- crates/tc2/src/ciclo/liberar.rs
- crates/tc2/src/ciclo/mod.rs
- crates/tc2/src/ciclo/operacion.rs
- crates/tc2/src/estado/dueno.rs
- crates/tc2/src/estado/mod.rs
- crates/tc2/src/estado/tareas.rs
- crates/tc2/src/estado/transaccion.rs
- crates/tc2/src/git/mod.rs
- crates/tc2/src/plan/aprobar.rs
- crates/tc2/src/plan/guardar.rs
- crates/tc2/src/plan/mod.rs
- crates/tc2/src/plan/operacion.rs
- crates/tc2/src/revision/guardar.rs
- crates/tc2/src/revision/mod.rs
- crates/tc2/src/revision/operacion.rs
- crates/tc2/src/toma/mod.rs
- crates/tc2/src/toma/operacion.rs

## Commits a revisar (git log develop..HEAD)

````
0848468 chore(TASK-155): autorrevision rust-wasm-reviewer
1ed20c3 chore(TASK-155): resultado y autorrevision
4af6cd6 fix(TASK-155): 4D-17 una sola escritura de la fase
7887b98 fix(TASK-155): 4D-16 un solo traer
0eb27be fix(TASK-155): 4D-15 un solo preambulo con dueno
cb4a632 chore(TASK-155): tarea en curso
````

## Diff de tu dominio (17 fichero(s) de 17; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/ciclo/liberar.rs b/crates/tc2/src/ciclo/liberar.rs
index 45e6352..2c33c52 100644
--- a/crates/tc2/src/ciclo/liberar.rs
+++ b/crates/tc2/src/ciclo/liberar.rs
@@ -75,7 +75,7 @@ pub const LIBERABLES: [&str; 3] = [PLANIFICADA, "en-diseno", EN_CURSO];
 /// su rama publicada y el umbral de dias; y lo que vio el ultimo intento.
 #[derive(Debug)]
 pub struct Dejar {
-    base: Lanzada,
+    pub(super) base: Lanzada,
     actividad_rama: Option<u64>,
     dias: u64,
     anterior: RefCell<Option<String>>,
@@ -100,12 +100,6 @@ impl Dejar {
         }
     }
 
-    /// Login de quien la llevaba si el ultimo intento la rechazo por
-    /// `activa` o `requiere-persona`.
-    pub fn dueno(&self) -> Option<String> {
-        self.base.dueno.borrow().clone()
-    }
-
     /// Quien la llevaba (login o texto heredado) si el ultimo intento la
     /// cambio.
     pub fn anterior(&self) -> Option<String> {
@@ -125,7 +119,7 @@ impl Dejar {
 
     /// Si quien la lanza puede dejar la tarea `t` (D3).
     fn permiso(&self, t: &Tarea, cuerpo: &Cuerpo, orden: &str) -> Result<(), Fallo> {
-        *self.base.dueno.borrow_mut() = None;
+        self.base.dueno.limpiar();
         *self.activa.borrow_mut() = None;
         let id = self.base.id.as_str();
         let Some(a) = t.asignado_a.as_ref() else {
@@ -134,7 +128,7 @@ impl Dejar {
         if a.misma_persona(&self.base.asignado) {
             return Ok(());
         }
-        *self.base.dueno.borrow_mut() = a.login().map(str::to_owned);
+        self.base.dueno.guardar(a.login().map(str::to_owned));
         if let Some(login) = a.login() {
             let ahora = self.base.ahora;
             let actividad = actividad_conocida(cuerpo.ultima_fecha(), self.actividad_rama, ahora);
@@ -474,10 +468,16 @@ mod tests {
         let probar = |s: &EnMemoria, reasignar: bool, rama: Option<u64>| {
             let (r, d) = if reasignar {
                 let op = Reasignar::nueva("TASK-001", &beto(), persona(9, "beto"), AHORA, rama, 7);
-                (op.aplicar(s), (op.dejar().activa(), op.dejar().dueno()))
+                (
+                    op.aplicar(s),
+                    (op.dejar().activa(), op.dejar().base.dueno.login()),
+                )
             } else {
                 let op = Liberar::nueva("TASK-001", &beto(), AHORA, rama, 7);
-                (op.aplicar(s), (op.dejar().activa(), op.dejar().dueno()))
+                (
+                    op.aplicar(s),
+                    (op.dejar().activa(), op.dejar().base.dueno.login()),
+                )
             };
             let m = match &r {
                 Ok(c) if c.len() == 1 => "ok".to_owned(),
@@ -551,7 +551,7 @@ mod tests {
         let s = estado(&[("TASK-001", vieja(Some(persona(9, "beto"))))]);
         let op = Liberar::nueva("TASK-001", &ana(), AHORA, None, 7);
         assert_eq!(motivo(&op.aplicar(&s)), Some("requiere-persona"));
-        assert_eq!(op.dejar().dueno().as_deref(), Some("beto"));
+        assert_eq!(op.dejar().base.dueno.login().as_deref(), Some("beto"));
         let op = Reasignar::nueva("TASK-001", &ana(), persona(7, "ana"), AHORA, None, 7);
         assert_eq!(motivo(&op.aplicar(&s)), Some("requiere-persona"));
         // Propia (de ana) o sin dueno: el agente si.
@@ -619,7 +619,7 @@ mod tests {
         assert_eq!(op.dejar().anterior().as_deref(), Some("ana@x.com"));
         let op = Reasignar::nueva("TASK-001", &ana(), persona(9, "beto"), AHORA, None, 7);
         assert_eq!(motivo(&op.aplicar(&s)), Some("requiere-persona"));
-        assert_eq!(op.dejar().dueno(), None);
+        assert_eq!(op.dejar().base.dueno.login(), None);
     }
 
     /// Las anotaciones se reconstruyen igual y las malas no.
diff --git a/crates/tc2/src/ciclo/mod.rs b/crates/tc2/src/ciclo/mod.rs
index 4290b4a..9b944b7 100644
--- a/crates/tc2/src/ciclo/mod.rs
+++ b/crates/tc2/src/ciclo/mod.rs
@@ -198,15 +198,9 @@ fn paso_dejar(e: &Entorno<'_>, id: &str, destino: Option<&str>) -> Result<Inform
     } else {
         LIBERAR
     };
-    let principal = git::localizar_principal(g, e.dir)?;
     // Exige red: lo de ahora del remoto, tambien las ramas (la actividad de
     // la de la tarea y si el worktree esta publicado).
-    if git::estado::hay_remoto(g, &principal, nombre)? {
-        let f = git::fetch(g, &principal);
-        if !f.resultado.es_exito() {
-            return Err(f);
-        }
-    }
+    let principal = git::traer(g, e.dir, nombre)?;
     let quien = (e.quien)()?;
     let a = destino.map(|l| destino_de(e, l)).transpose()?;
     let vista = estado::leer(g, e.dir)?;
@@ -297,7 +291,7 @@ fn con_rechazo(mut i: Informe, d: &Dejar) -> Informe {
         _ => i = con_arreglo(i),
     }
     if matches!(i.valor("motivo"), Some("activa" | "requiere-persona"))
-        && let Some(l) = d.dueno()
+        && let Some(l) = d.base.dueno.login()
     {
         i = i.con("asignado", l);
     }
@@ -320,28 +314,22 @@ pub fn pausa_en(e: &Entorno<'_>, id: &str, reanudar: bool) -> Informe {
         Err(i) => return como_orden(i, if reanudar { REANUDAR } else { PAUSA }, "id", id),
     };
     let t = e.escribir(&op);
-    let i = con_dueno(t, op.dueno());
+    let i = con_dueno(t, op.base.dueno.login());
     como_orden(i, op.nombre(), "id", id)
 }
 
 fn paso_descartar(e: &Entorno<'_>, id: &str, motivo: &str) -> Result<Informe, Informe> {
     let g = e.git;
-    let principal = git::localizar_principal(g, e.dir)?;
     // Exige red (D4): lo de ahora del remoto, tambien las ramas, para saber
     // si la de la tarea esta publicada antes de quitar su worktree.
-    if git::estado::hay_remoto(g, &principal, DESCARTAR)? {
-        let f = git::fetch(g, &principal);
-        if !f.resultado.es_exito() {
-            return Err(f);
-        }
-    }
+    let principal = git::traer(g, e.dir, DESCARTAR)?;
     let quien = (e.quien)()?;
     let op = Descartar::nueva(id, &quien, motivo, e.ahora);
     let t = e.escribir(&op);
     match t.resultado {
         // Publicado, o ya descartada (repetir termina de quitar el worktree).
         Resultado::Ok | Resultado::SinCambios => Ok(con_worktree(t, g, &principal, e.dir, id)),
-        _ => Err(con_dueno(t, op.dueno())),
+        _ => Err(con_dueno(t, op.base.dueno.login())),
     }
 }
 
diff --git a/crates/tc2/src/ciclo/operacion.rs b/crates/tc2/src/ciclo/operacion.rs
index e481d3e..c7491fa 100644
--- a/crates/tc2/src/ciclo/operacion.rs
+++ b/crates/tc2/src/ciclo/operacion.rs
@@ -17,16 +17,15 @@
 //!   ([`crate::tarea::Cuerpo::en_pausa`]). Repetirla, o reanudar una que no
 //!   esta en pausa, `sin-cambios`. Sin red queda pendiente (D4).
 
-use std::cell::RefCell;
-
 use crate::estado::{
-    AnotacionConDueno, Cambio, Estado, Fallo, Operacion, por_estado, tarea_propia,
+    AnotacionConDueno, Cambio, Dueno, Estado, Fallo, Operacion, cambio_de_fase, por_estado,
+    tarea_propia,
 };
 use crate::fecha::instante;
 use crate::grafo::DESCARTADA;
 use crate::i18n::catalogo::ciclo as txt;
 use crate::identidad::Quien;
-use crate::tarea::{Asignado, Cuerpo, PAUSA, REANUDAR, Tarea, Transicion};
+use crate::tarea::{Asignado, Cuerpo, PAUSA, REANUDAR, Tarea};
 use crate::toma::operacion::MODO;
 
 /// Nombre de `descartar`, de su operacion y de su fila de transicion.
@@ -55,7 +54,7 @@ pub(super) struct Lanzada {
     pub(super) asignado: Asignado,
     pub(super) decidido_por: &'static str,
     pub(super) ahora: u64,
-    pub(super) dueno: RefCell<Option<String>>,
+    pub(super) dueno: Dueno,
 }
 
 impl Lanzada {
@@ -70,7 +69,7 @@ impl Lanzada {
             asignado,
             decidido_por,
             ahora,
-            dueno: RefCell::new(None),
+            dueno: Dueno::default(),
         }
     }
 
@@ -94,18 +93,14 @@ impl Lanzada {
 
     /// El `tarea.md` con `actualizado` de hoy y la fila `fase`.
     pub(super) fn escribir(&self, mut t: Tarea, mut cuerpo: Cuerpo, fase: &str) -> Vec<Cambio> {
-        let instante = instante(self.ahora);
-        t.actualizado = instante.get(..10).unwrap_or_default().to_owned();
-        cuerpo.anadir_transicion(&Transicion {
-            fecha: &instante,
+        vec![cambio_de_fase(
+            &self.id,
+            &mut t,
+            &mut cuerpo,
+            &instante(self.ahora),
             fase,
-            modo: MODO,
-            decidido_por: self.decidido_por,
-            version: crate::VERSION,
-        });
-        vec![Cambio::nuevo(
-            format!("{}/tarea.md", self.id),
-            t.escribir(&cuerpo),
+            MODO,
+            self.decidido_por,
         )]
     }
 
@@ -124,7 +119,7 @@ impl Lanzada {
 /// Descartar la tarea `id` con un motivo (RF-07).
 #[derive(Debug)]
 pub struct Descartar {
-    base: Lanzada,
+    pub(super) base: Lanzada,
     motivo: String,
 }
 
@@ -138,12 +133,6 @@ impl Descartar {
             motivo: motivo.to_owned(),
         }
     }
-
-    /// Login de quien lleva la tarea si el ultimo intento la rechazo por
-    /// `de-otra-persona`.
-    pub fn dueno(&self) -> Option<String> {
-        self.base.dueno.borrow().clone()
-    }
 }
 
 impl Operacion for Descartar {
@@ -177,7 +166,7 @@ impl Operacion for Descartar {
 /// Pausar (o reanudar) la tarea `id` (RF-08).
 #[derive(Debug)]
 pub struct Pausar {
-    base: Lanzada,
+    pub(super) base: Lanzada,
     reanudar: bool,
 }
 
@@ -191,12 +180,6 @@ impl Pausar {
         }
     }
 
-    /// Login de quien lleva la tarea si el ultimo intento la rechazo por
-    /// `de-otra-persona`.
-    pub fn dueno(&self) -> Option<String> {
-        self.base.dueno.borrow().clone()
-    }
-
     fn fase(&self) -> &'static str {
         if self.reanudar { REANUDAR } else { PAUSA }
     }
@@ -301,7 +284,7 @@ mod tests {
                 + &fila("descartar");
             assert_eq!(texto(&r), esperado, "{e}");
             assert!(op.exige_red());
-            assert_eq!(op.dueno(), None);
+            assert_eq!(op.base.dueno.login(), None);
         }
     }
 
@@ -323,7 +306,7 @@ mod tests {
         ]);
         let op = Descartar::nueva("TASK-001", &ana(), "m", AHORA);
         assert_eq!(motivo(&op.aplicar(&s)), Some("de-otra-persona"));
-        assert_eq!(op.dueno().as_deref(), Some("beto"));
+        assert_eq!(op.base.dueno.login().as_deref(), Some("beto"));
         let op = Descartar::nueva("TASK-002", &ana(), "otro motivo", AHORA);
         assert_eq!(op.aplicar(&s), Ok(Vec::new()));
         for (id, esperado) in [
@@ -376,7 +359,7 @@ mod tests {
         for reanudar in [false, true] {
             let op = Pausar::nueva("TASK-001", &ana(), reanudar, AHORA);
             assert_eq!(motivo(&op.aplicar(&s)), Some("de-otra-persona"));
-            assert_eq!(op.dueno().as_deref(), Some("beto"));
+            assert_eq!(op.base.dueno.login().as_deref(), Some("beto"));
             for (id, esperado) in [("TASK-002", "terminada"), ("TASK-003", "descartada")] {
                 let r = Pausar::nueva(id, &ana(), reanudar, AHORA).aplicar(&s);
                 assert_eq!(motivo(&r), Some(esperado), "{id} {reanudar}");
diff --git a/crates/tc2/src/estado/dueno.rs b/crates/tc2/src/estado/dueno.rs
index 529a815..318768e 100644
--- a/crates/tc2/src/estado/dueno.rs
+++ b/crates/tc2/src/estado/dueno.rs
@@ -12,6 +12,29 @@ use crate::contrato::{Informe, Resultado};
 use crate::i18n::Texto;
 use crate::tarea::{Asignado, Cuerpo, Tarea};
 
+/// El login de quien lleva la tarea si el ultimo intento de una operacion
+/// con dueno la rechazo por ser de otra persona (4D-15): el unico estado
+/// que comparten esas operaciones entre intentos.
+#[derive(Debug, Default)]
+pub struct Dueno(RefCell<Option<String>>);
+
+impl Dueno {
+    /// Sin dueno: al empezar cada intento.
+    pub fn limpiar(&self) {
+        self.guardar(None);
+    }
+
+    /// Guarda `login` (o ninguno).
+    pub fn guardar(&self, login: Option<String>) {
+        *self.0.borrow_mut() = login;
+    }
+
+    /// El login guardado en el ultimo intento.
+    pub fn login(&self) -> Option<String> {
+        self.0.borrow().clone()
+    }
+}
+
 /// La tarea `id` de `estado`, si `quien` puede cambiarla con `orden` (A8-07,
 /// D2 de TASK-034): la lleva el o nadie. El preambulo comun de
 /// [`super::Operacion::aplicar`] en las operaciones con dueno: limpia
@@ -25,12 +48,12 @@ pub fn tarea_propia(
     quien: &Asignado,
     orden: &str,
     ajena: (&str, &'static Texto),
-    dueno: &RefCell<Option<String>>,
+    dueno: &Dueno,
 ) -> Result<(Tarea, Cuerpo), Fallo> {
-    *dueno.borrow_mut() = None;
+    dueno.limpiar();
     let (t, c) = tarea_de(estado, id)?;
     if let Some((fallo, login)) = de_otra_persona(id, t.asignado_a.as_ref(), quien, orden, ajena) {
-        *dueno.borrow_mut() = login;
+        dueno.guardar(login);
         return Err(fallo);
     }
     Ok((t, c))
@@ -183,7 +206,7 @@ mod tests {
             ),
         ]);
         let ajena = ("de-otra", &crate::i18n::catalogo::plan::DE_OTRA_PERSONA);
-        let dueno = RefCell::new(None);
+        let dueno = Dueno::default();
         let leer = |id: &str| tarea_propia(&s, id, &ana, "plan", ajena, &dueno);
         let motivo = |r: Result<(Tarea, Cuerpo), Fallo>| match r {
             Err(Fallo::Rechazada { motivo, .. }) => motivo,
@@ -193,17 +216,33 @@ mod tests {
             leer("TASK-001").map(|(t, _)| t.id).ok().as_deref(),
             Some("TASK-001")
         );
-        assert_eq!(*dueno.borrow(), None);
+        assert_eq!(dueno.login(), None);
         assert_eq!(motivo(leer("TASK-002")), "de-otra");
-        assert_eq!(dueno.borrow().as_deref(), Some("beto"));
+        assert_eq!(dueno.login().as_deref(), Some("beto"));
         assert_eq!(motivo(leer("TASK-003")), "asignado-heredado");
-        assert_eq!(*dueno.borrow(), None);
-        *dueno.borrow_mut() = Some("beto".to_owned());
+        assert_eq!(dueno.login(), None);
+        dueno.guardar(Some("beto".to_owned()));
         assert_eq!(motivo(leer("TASK-009")), "no-existe");
-        assert_eq!(*dueno.borrow(), None);
-        *dueno.borrow_mut() = Some("beto".to_owned());
+        assert_eq!(dueno.login(), None);
+        dueno.guardar(Some("beto".to_owned()));
         assert!(leer("TASK-004").is_ok());
-        assert_eq!(*dueno.borrow(), None);
+        assert_eq!(dueno.login(), None);
+    }
+
+    /// TASK-155 (4D-15): `Dueno` empieza sin login, guarda el que le dan
+    /// (tambien ninguno), lo devuelve las veces que se pida y se limpia.
+    #[test]
+    fn dueno_limpia_guarda_y_devuelve_el_login() {
+        let d = Dueno::default();
+        assert_eq!(d.login(), None);
+        d.guardar(Some("beto".to_owned()));
+        assert_eq!(d.login().as_deref(), Some("beto"));
+        assert_eq!(d.login().as_deref(), Some("beto"));
+        d.limpiar();
+        assert_eq!(d.login(), None);
+        d.guardar(Some("ana".to_owned()));
+        d.guardar(None);
+        assert_eq!(d.login(), None);
     }
 
     /// A8-09: `asignado=` solo en un rechazo `de-otra-persona` con dueno; el
diff --git a/crates/tc2/src/estado/mod.rs b/crates/tc2/src/estado/mod.rs
index be82a4f..48a43b1 100644
--- a/crates/tc2/src/estado/mod.rs
+++ b/crates/tc2/src/estado/mod.rs
@@ -37,12 +37,14 @@ mod transaccion;
 
 pub use crate::git::{Cambio, Sello};
 pub use cerrojo::Cerrojo;
-pub use dueno::{AnotacionConDueno, con_arreglo, con_dueno, tarea_propia};
+pub use dueno::{AnotacionConDueno, Dueno, con_arreglo, con_dueno, tarea_propia};
 pub use frescura::{Frescura, Marca, Remoto, hace, sincronizado_texto};
 pub(crate) use lectura::referencia_de_lectura;
 pub use lectura::{Estado, Local, Vista, leer, leer_fresco, local_de, sincronizado_en};
 pub use montaje::{Previsto, montar, montar_con, previsto};
-pub use tareas::{Leida, de_otra_persona, es_tarea_md, por_estado, tarea_de, tareas};
+pub use tareas::{
+    Leida, cambio_de_fase, de_otra_persona, es_tarea_md, por_estado, tarea_de, tareas,
+};
 pub use transaccion::{
     Catalogo, Contexto, Fallo, Operacion, Politica, Roadmap, como_orden, transaccion,
 };
diff --git a/crates/tc2/src/estado/tareas.rs b/crates/tc2/src/estado/tareas.rs
index 1e71911..f3b791b 100644
--- a/crates/tc2/src/estado/tareas.rs
+++ b/crates/tc2/src/estado/tareas.rs
@@ -4,10 +4,11 @@
 
 use super::lectura::Estado;
 use super::transaccion::Fallo;
+use crate::git::Cambio;
 use crate::grafo::{DESCARTADA, TERMINADA};
 use crate::i18n::catalogo::comun as txt;
 use crate::i18n::{Mensaje, Texto};
-use crate::tarea::{Asignado, Cuerpo, Documento, ErrorTarea, Tarea};
+use crate::tarea::{Asignado, Cuerpo, Documento, ErrorTarea, Tarea, Transicion};
 
 /// `<carpeta de tarea>/tarea.md` en la raiz (la rama de estado es plana,
 /// ADR F1-1), con la carpeta segun [`crate::tarea::id_de_carpeta`].
@@ -85,6 +86,34 @@ pub fn de_otra_persona(
     })
 }
 
+/// El `tarea.md` de `id` tras la fase `fase` (4D-17): `actualizado` con el
+/// dia de `instante` y la fila de `## Transiciones` con el instante, la
+/// fase, el modo, quien decidio y la version de tc2. El resto del
+/// frontmatter (el estado nuevo...) lo pone antes quien llama; `t` y
+/// `cuerpo` quedan como se escribieron.
+pub fn cambio_de_fase(
+    id: &str,
+    t: &mut Tarea,
+    cuerpo: &mut Cuerpo,
+    instante: &str,
+    fase: &str,
+    modo: &str,
+    decidido_por: &str,
+) -> Cambio {
+    instante
+        .get(..10)
+        .unwrap_or_default()
+        .clone_into(&mut t.actualizado);
+    cuerpo.anadir_transicion(&Transicion {
+        fecha: instante,
+        fase,
+        modo,
+        decidido_por,
+        version: crate::VERSION,
+    });
+    Cambio::nuevo(format!("{id}/tarea.md"), t.escribir(cuerpo))
+}
+
 /// El rechazo de la tarea `id` en un `estado` que no admite la `orden`
 /// (no es de `admitidos`): `terminada`, `descartada` o `estado-no-valido`.
 pub fn por_estado(id: &str, estado: &str, orden: &str, admitidos: &[&str]) -> Fallo {
@@ -197,4 +226,36 @@ mod tests {
             assert!(!es_tarea_md(r), "{r}");
         }
     }
+
+    /// TASK-155 (4D-17): la fase escrita en `tarea.md` lleva `actualizado`
+    /// con el dia del instante y la fila con fecha, fase, modo, quien y la
+    /// version de tc2, en `{id}/tarea.md`; `t` y `cuerpo` quedan como se
+    /// escribieron.
+    #[test]
+    fn cambio_de_fase_pone_la_fecha_y_la_fila() {
+        let mut t = Tarea::nueva("TASK-007", "Uno", "2026-11-01");
+        let mut c = Cuerpo::con_enunciado("Que haga algo", &["a".to_owned()]);
+        let cambio = cambio_de_fase(
+            "TASK-007",
+            &mut t,
+            &mut c,
+            "2026-11-19T10:20:30Z",
+            "review",
+            "manual",
+            "persona",
+        );
+        assert_eq!(cambio.ruta, "TASK-007/tarea.md");
+        assert_eq!(t.actualizado, "2026-11-19");
+        assert!(
+            cambio.contenido.contains("\nactualizado: \"2026-11-19\"\n"),
+            "{}",
+            cambio.contenido
+        );
+        let fila = format!(
+            "| 2026-11-19T10:20:30Z | review | manual | persona | {} |\n",
+            crate::VERSION
+        );
+        assert!(cambio.contenido.ends_with(&fila), "{}", cambio.contenido);
+        assert_eq!(cambio.contenido, t.escribir(&c));
+    }
 }
diff --git a/crates/tc2/src/estado/transaccion.rs b/crates/tc2/src/estado/transaccion.rs
index 56e9e28..7292a56 100644
--- a/crates/tc2/src/estado/transaccion.rs
+++ b/crates/tc2/src/estado/transaccion.rs
@@ -53,6 +53,12 @@ impl Fallo {
         }
     }
 
+    /// El rechazo `motivo` de la tarea `id`, con el ID en el diagnostico `m`
+    /// (4D-15): el de las operaciones de una tarea.
+    pub fn de_tarea(motivo: &str, m: Mensaje, id: &str) -> Self {
+        Self::rechazada(motivo, m.con("id", id))
+    }
+
     /// El informe de la orden `comando` (A8-06): `rechazada motivo=` con el
     /// diagnostico, o `error` con el diagnostico. Cada orden anade sus claves
     /// encima.
diff --git a/crates/tc2/src/git/mod.rs b/crates/tc2/src/git/mod.rs
index afa0dfa..0eae5aa 100644
--- a/crates/tc2/src/git/mod.rs
+++ b/crates/tc2/src/git/mod.rs
@@ -53,6 +53,21 @@ pub const CARPETA_WORKTREES: &str = crate::huella::CARPETA_WORKTREES;
 /// Resultado interno: el `Err` ya es el informe que se devuelve.
 pub(crate) type Paso<T> = Result<T, Informe>;
 
+/// El worktree principal de `dir` con lo de ahora del remoto (4D-16): si hay
+/// `origin`, `fetch`, y si falla, su informe. El preambulo de las ordenes
+/// que exigen red (`plan`, `start`, `review`, `descartar`, `liberar`...);
+/// `op` es la orden que pregunta por el remoto.
+pub fn traer(git: &Git, dir: &Path, op: &str) -> Result<PathBuf, Informe> {
+    let principal = localizar_principal(git, dir)?;
+    if estado::hay_remoto(git, &principal, op)? {
+        let f = fetch(git, &principal);
+        if !f.resultado.es_exito() {
+            return Err(f);
+        }
+    }
+    Ok(principal)
+}
+
 /// La salida de una llamada a `git` (cualquier forma del puerto), con el
 /// fallo al lanzar convertido en un informe `error` con `git=<sub>`.
 pub(crate) fn lanzado<S>(op: &str, sub: Subcomando, r: Result<S, ErrorGit>) -> Paso<S> {
@@ -276,6 +291,39 @@ mod tests {
     use super::*;
     use crate::tarea::id_valido;
 
+    /// TASK-155 (4D-16): sin `origin`, `traer` da el principal sin hacer
+    /// `fetch` (que fallaria); con un `origin` que no existe, el informe del
+    /// `fetch` que fallo.
+    #[test]
+    fn traer_solo_hace_fetch_con_remoto() -> prueba::R<()> {
+        let raiz = std::env::temp_dir()
+            .join("tc2-tests")
+            .join(format!("git-traer-{}", std::process::id()));
+        let _ = std::fs::remove_dir_all(&raiz);
+        std::fs::create_dir_all(&raiz)?;
+        prueba::aislar(&raiz)?;
+        let r = (|| -> prueba::R<(Result<PathBuf, Informe>, Result<PathBuf, Informe>)> {
+            prueba::sh(&raiz, &raiz, &["init", "-q", "-b", "develop", "clon"])?;
+            let clon = raiz.join("clon");
+            let git = Git::nuevo().con_entorno(prueba::entorno(&raiz));
+            let sin = traer(&git, &clon, "plan");
+            let falta = raiz.join("no-existe.git");
+            let url = falta.to_str().ok_or("ruta no UTF-8")?;
+            prueba::sh(&raiz, &clon, &["remote", "add", "origin", url])?;
+            Ok((sin, traer(&git, &clon, "plan")))
+        })();
+        let _ = std::fs::remove_dir_all(&raiz);
+        let (sin, con) = r?;
+        let principal = sin.map_err(|i| i.linea())?;
+        assert!(principal.ends_with("clon"), "{principal:?}");
+        let i = con
+            .err()
+            .ok_or("con un origin que no existe traer tenia que fallar")?;
+        assert_eq!(i.comando, "fetch", "{}", i.linea());
+        assert!(!i.resultado.es_exito(), "{}", i.linea());
+        Ok(())
+    }
+
     /// 4D-06: la unica regla de SHA de commit admite SHA-1 y SHA-256 en
     /// minusculas y nada mas.
     #[test]
diff --git a/crates/tc2/src/plan/aprobar.rs b/crates/tc2/src/plan/aprobar.rs
index 970ab47..28d3c25 100644
--- a/crates/tc2/src/plan/aprobar.rs
+++ b/crates/tc2/src/plan/aprobar.rs
@@ -28,15 +28,15 @@ use super::plantillas as p;
 use super::roles::{self, Rol};
 use crate::config::Config;
 use crate::estado::{
-    AnotacionConDueno, Cambio, Estado, Fallo, Operacion, Sello, de_otra_persona, por_estado,
-    tarea_de, tarea_propia, tareas,
+    AnotacionConDueno, Cambio, Dueno, Estado, Fallo, Operacion, Sello, cambio_de_fase,
+    de_otra_persona, por_estado, tarea_propia, tareas,
 };
 use crate::fecha::instante;
 use crate::grafo::{DESCARTADA, TERMINADA};
 use crate::i18n::catalogo::plan as txt;
 use crate::i18n::{Mensaje, Texto};
 use crate::identidad::Quien;
-use crate::tarea::{Asignado, Cuerpo, Documento, Tarea, Transicion};
+use crate::tarea::{Asignado, Cuerpo, Documento, Tarea};
 
 /// Nombre de la orden, de la operacion y de su fila.
 pub const NOMBRE: &str = "approve";
@@ -60,7 +60,7 @@ pub struct Aprobar {
     asignado: Asignado,
     ahora: u64,
     modo: &'static str,
-    dueno: RefCell<Option<String>>,
+    pub(crate) dueno: Dueno,
     roles: RefCell<Option<crate::tarea::Roles>>,
 }
 
@@ -78,7 +78,7 @@ impl Aprobar {
             asignado: quien.asignado(),
             ahora,
             modo: Config::suelo().modo_flujo.nombre(),
-            dueno: RefCell::new(None),
+            dueno: Dueno::default(),
             roles: RefCell::new(None),
         })
     }
@@ -96,12 +96,6 @@ impl Aprobar {
         self.modo = config.modo_flujo.nombre();
         self
     }
-
-    /// Login de quien lleva la tarea si el ultimo intento la rechazo por
-    /// `de-otra-persona`.
-    pub fn dueno(&self) -> Option<String> {
-        self.dueno.borrow().clone()
-    }
 }
 
 /// Si `plan` es el esqueleto de `plan-final.md` que dejo `plan`: se compara
@@ -176,47 +170,46 @@ impl Operacion for Aprobar {
     }
 
     fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
-        *self.dueno.borrow_mut() = None;
-        let (t, cuerpo) = tarea_de(estado, &self.id)?;
+        let (t, cuerpo) = tarea_propia(
+            estado,
+            &self.id,
+            &self.asignado,
+            NOMBRE,
+            ("de-otra-persona", &txt::APROBAR_DE_OTRA_PERSONA),
+            &self.dueno,
+        )?;
         *self.roles.borrow_mut() = Some(t.roles.clone());
         let plan = estado.leer(&p::ruta_plan_final(&self.id))?;
         let instante = instante(self.ahora);
         let quien = Aprobacion {
-            asignado: &self.asignado,
             instante: &instante,
             modo: self.modo,
         };
-        match aprobable(
+        let cambio = aprobable(
             &self.id,
             t,
             cuerpo,
             plan.as_deref(),
             &estado.rutas(),
             &quien,
-        ) {
-            Ok(cambio) => Ok(cambio.into_iter().collect()),
-            Err((fallo, dueno)) => {
-                *self.dueno.borrow_mut() = dueno;
-                Err(fallo)
-            }
-        }
+        )?;
+        Ok(cambio.into_iter().collect())
     }
 }
 
-/// Quien aprueba, cuando y con que modo por defecto: lo comun a todas las
-/// tareas de una aprobacion (una o un hito).
+/// Cuando y con que modo por defecto: lo comun a todas las tareas de una
+/// aprobacion (una o un hito).
 struct Aprobacion<'a> {
-    asignado: &'a Asignado,
     instante: &'a str,
     modo: &'a str,
 }
 
 /// La aprobacion de la tarea `id` ya leida (`t`, `cuerpo`) con su
 /// `plan-final.md` (`None` si no existe): `Ok(None)` si ya estaba aprobada
-/// (nada que escribir), `Ok(Some)` con el `tarea.md` aprobado, o el rechazo
-/// con el login de quien la lleva si es de otra persona. Las comprobaciones
-/// y su orden son las de F4-2: otra persona, ya aprobada, estado, pausa,
-/// sin plan y esqueleto.
+/// (nada que escribir), `Ok(Some)` con el `tarea.md` aprobado, o el rechazo.
+/// Las comprobaciones y su orden son las de F4-2: otra persona (la hace
+/// antes quien llama: [`tarea_propia`] en una tarea, [`de_otra_persona`] en
+/// cada una del hito), ya aprobada, estado, pausa, sin plan y esqueleto.
 fn aprobable(
     id: &str,
     mut t: Tarea,
@@ -224,52 +217,45 @@ fn aprobable(
     plan: Option<&str>,
     rutas: &[String],
     a: &Aprobacion<'_>,
-) -> Result<Option<Cambio>, (Fallo, Option<String>)> {
-    let rechazo = |motivo: &str, m: Mensaje| (Fallo::rechazada(motivo, m.con("id", id)), None);
-    if let Some(r) = de_otra_persona(
-        id,
-        t.asignado_a.as_ref(),
-        a.asignado,
-        NOMBRE,
-        ("de-otra-persona", &txt::APROBAR_DE_OTRA_PERSONA),
-    ) {
-        return Err(r);
-    }
+) -> Result<Option<Cambio>, Fallo> {
     // Ya aprobado: nada que escribir ni que firmar otra vez.
     if t.plan_aprobado {
         return Ok(None);
     }
     if t.estado != EN_DISENO {
-        return Err((por_estado(id, &t.estado, NOMBRE, &[EN_DISENO]), None));
+        return Err(por_estado(id, &t.estado, NOMBRE, &[EN_DISENO]));
     }
     if cuerpo.en_pausa() {
-        return Err(rechazo("pausada", Mensaje::nuevo(&txt::APROBAR_PAUSADA)));
+        return Err(Fallo::de_tarea(
+            "pausada",
+            Mensaje::nuevo(&txt::APROBAR_PAUSADA),
+            id,
+        ));
     }
     let Some(plan) = plan else {
-        return Err(rechazo("sin-plan", Mensaje::nuevo(&txt::SIN_PLAN)));
+        return Err(Fallo::de_tarea(
+            "sin-plan",
+            Mensaje::nuevo(&txt::SIN_PLAN),
+            id,
+        ));
     };
     if es_esqueleto(plan, &t, rutas) {
-        return Err(rechazo(
+        return Err(Fallo::de_tarea(
             "plan-esqueleto",
             Mensaje::nuevo(&txt::PLAN_ESQUELETO),
+            id,
         ));
     }
     let modo = modo_congelado(&cuerpo).unwrap_or_else(|| a.modo.to_owned());
     t.plan_aprobado = true;
-    a.instante
-        .get(..10)
-        .unwrap_or_default()
-        .clone_into(&mut t.actualizado);
-    cuerpo.anadir_transicion(&Transicion {
-        fecha: a.instante,
-        fase: FASE,
-        modo: &modo,
-        decidido_por: PERSONA,
-        version: crate::VERSION,
-    });
-    Ok(Some(Cambio::nuevo(
-        format!("{id}/tarea.md"),
-        t.escribir(&cuerpo),
+    Ok(Some(cambio_de_fase(
+        id,
+        &mut t,
+        &mut cuerpo,
+        a.instante,
+        FASE,
+        &modo,
+        PERSONA,
     )))
 }
 
@@ -425,7 +411,6 @@ impl Operacion for AprobarHito {
         let planes = estado.leer_varios(&planes)?;
         let instante = instante(self.ahora);
         let quien = Aprobacion {
-            asignado: &self.asignado,
             instante: &instante,
             modo: self.modo,
         };
@@ -438,14 +423,25 @@ impl Operacion for AprobarHito {
                 fallos.push((id, "formato-1".to_owned()));
                 continue;
             };
-            match aprobable(&id, t, c, plan.as_deref(), &rutas, &quien) {
+            let ajena = de_otra_persona(
+                &id,
+                t.asignado_a.as_ref(),
+                &self.asignado,
+                NOMBRE,
+                ("de-otra-persona", &txt::APROBAR_DE_OTRA_PERSONA),
+            );
+            let r = match ajena {
+                Some((f, _)) => Err(f),
+                None => aprobable(&id, t, c, plan.as_deref(), &rutas, &quien),
+            };
+            match r {
                 Ok(Some(c)) => {
                     cambios.push(c);
                     lote.push(id);
                 }
                 Ok(None) => {}
-                Err((Fallo::Rechazada { motivo, .. }, _)) => fallos.push((id, motivo)),
-                Err((e @ Fallo::Error(_), _)) => return Err(e),
+                Err(Fallo::Rechazada { motivo, .. }) => fallos.push((id, motivo)),
+                Err(e @ Fallo::Error(_)) => return Err(e),
             }
         }
         if !fallos.is_empty() {
@@ -468,7 +464,7 @@ pub struct PedirCambios {
     asignado: Asignado,
     contenido: String,
     ronda: RefCell<Option<u32>>,
-    dueno: RefCell<Option<String>>,
+    pub(crate) dueno: Dueno,
 }
 
 impl PedirCambios {
@@ -480,7 +476,7 @@ impl PedirCambios {
             asignado: quien.asignado(),
             contenido: contenido.replace("\r\n", "\n"),
             ronda: RefCell::new(None),
-            dueno: RefCell::new(None),
+            dueno: Dueno::default(),
         }
     }
 
@@ -489,16 +485,6 @@ impl PedirCambios {
     pub fn ronda(&self) -> Option<u32> {
         *self.ronda.borrow()
     }
-
-    /// Login de quien lleva la tarea si el ultimo intento la rechazo por
-    /// `de-otra-persona`.
-    pub fn dueno(&self) -> Option<String> {
-        self.dueno.borrow().clone()
-    }
-
-    fn rechazo(&self, motivo: &str, m: Mensaje) -> Fallo {
-        Fallo::rechazada(motivo, m.con("id", self.id.as_str()))
-    }
 }
 
 impl Operacion for PedirCambios {
@@ -535,11 +521,19 @@ impl Operacion for PedirCambios {
             return Err(por_estado(&self.id, &t.estado, NOMBRE, &[EN_DISENO]));
         }
         if t.plan_aprobado {
-            return Err(self.rechazo("plan-aprobado", Mensaje::nuevo(&txt::PLAN_APROBADO)));
+            return Err(Fallo::de_tarea(
+                "plan-aprobado",
+                Mensaje::nuevo(&txt::PLAN_APROBADO),
+                &self.id,
+            ));
         }
         let (ronda, _, cerrada) = ronda_mayor(&estado.rutas(), &self.id);
         if ronda == 0 {
-            return Err(self.rechazo("sin-ronda", Mensaje::nuevo(&txt::SIN_RONDA)));
+            return Err(Fallo::de_tarea(
+                "sin-ronda",
+                Mensaje::nuevo(&txt::SIN_RONDA),
+                &self.id,
+            ));
         }
         let ruta = p::ruta_brainstorm(&self.id, &p::nombre_cambios_pedidos(ronda));
         if cerrada {
@@ -549,9 +543,10 @@ impl Operacion for PedirCambios {
                 *self.ronda.borrow_mut() = Some(ronda);
                 return Ok(Vec::new());
             }
-            return Err(self.rechazo(
+            return Err(Fallo::de_tarea(
                 "ronda-cerrada",
                 Mensaje::nuevo(&txt::RONDA_CERRADA).con("ronda", ronda.to_string()),
+                &self.id,
             ));
         }
         *self.ronda.borrow_mut() = Some(ronda);
@@ -565,7 +560,7 @@ mod tests {
     use crate::estado::prueba::{EnMemoria, motivo};
     use crate::identidad::Cuenta;
     use crate::plataforma::Proveedor;
-    use crate::tarea::Cuerpo;
+    use crate::tarea::{Cuerpo, Transicion};
     use std::collections::BTreeMap;
 
     /// 2026-11-19T10:20:30Z.
@@ -642,7 +637,7 @@ mod tests {
             let op = Aprobar::nueva(id, &persona(), AHORA)
                 .unwrap_or_else(|| unreachable!())
                 .con_config(&Config::suelo());
-            (op.aplicar(&e), op.dueno())
+            (op.aplicar(&e), op.dueno.login())
         };
         let (r, _) = aplicar("TASK-001");
         let rutas: Vec<String> = r
@@ -1041,4 +1036,53 @@ mod tests {
         let op = hito(4);
         assert_eq!(op.aplicar(&EnMemoria(m)).map(|c| c.len()), Ok(MAX_HITO));
     }
+
+    /// TASK-155 (4D-15): `approve` de una tarea de otra persona pasa por el
+    /// preambulo comun (`tarea_propia`): rechazo `de-otra-persona` con
+    /// `asignado=` y el login, que el siguiente intento sobre una propia
+    /// limpia. En el hito, la de otra persona y la heredada se rechazan por
+    /// tarea antes de mirar su plan.
+    #[test]
+    fn approve_y_hito_de_otra_persona() {
+        let beto = |id: &str, sprint: u32| {
+            md_sprint(id, "en-diseno", sprint)
+                .replace("asignado_a: null", "asignado_a: {id: 9, login: \"beto\"}")
+        };
+        let e = EnMemoria(BTreeMap::from([
+            ("TASK-001/tarea.md".to_owned(), beto("TASK-001", 4)),
+            (
+                "TASK-002/tarea.md".to_owned(),
+                md_sprint("TASK-002", "en-diseno", 4)
+                    .replace("asignado_a: null", "asignado_a: \"ana@x.com\""),
+            ),
+            (
+                "TASK-003/tarea.md".to_owned(),
+                md_sprint("TASK-003", "en-diseno", 4),
+            ),
+            (plan_de(3), "# Plan\n".to_owned()),
+        ]));
+        let op = Aprobar::nueva("TASK-001", &persona(), AHORA).unwrap_or_else(|| unreachable!());
+        let i = match op.aplicar(&e) {
+            Err(f) => crate::estado::con_dueno(f.informe(NOMBRE), op.dueno.login()),
+            Ok(c) => unreachable!("{c:?}"),
+        };
+        assert!(
+            i.linea()
+                .starts_with("approve rechazada motivo=de-otra-persona asignado=beto"),
+            "{}",
+            i.linea()
+        );
+        let op = Aprobar::nueva("TASK-002", &persona(), AHORA).unwrap_or_else(|| unreachable!());
+        assert_eq!(motivo(&op.aplicar(&e)), Some("asignado-heredado"));
+        assert_eq!(op.dueno.login(), None);
+        let op = hito(4);
+        assert_eq!(motivo(&op.aplicar(&e)), Some("no-listas"));
+        assert_eq!(
+            op.fallos(),
+            vec![
+                ("TASK-001".to_owned(), "de-otra-persona".to_owned()),
+                ("TASK-002".to_owned(), "asignado-heredado".to_owned()),
+            ]
+        );
+    }
 }
diff --git a/crates/tc2/src/plan/guardar.rs b/crates/tc2/src/plan/guardar.rs
index 844b07c..be3d3ed 100644
--- a/crates/tc2/src/plan/guardar.rs
+++ b/crates/tc2/src/plan/guardar.rs
@@ -15,12 +15,10 @@
 //! - El mismo contenido que ya esta publicado: `sin-cambios`. No toca
 //!   `tarea.md` (no es una fase).
 
-use std::cell::RefCell;
-
 use super::plantillas::{self as p, BRAINSTORM, PLAN_FINAL};
 use super::roles;
 use crate::estado::{
-    AnotacionConDueno, Cambio, Estado, Fallo, Operacion, por_estado, tarea_propia,
+    AnotacionConDueno, Cambio, Dueno, Estado, Fallo, Operacion, por_estado, tarea_propia,
 };
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::plan as txt;
@@ -58,7 +56,7 @@ pub struct Guardar {
     destino: String,
     peticion: Option<String>,
     contenido: String,
-    dueno: RefCell<Option<String>>,
+    pub(crate) dueno: Dueno,
 }
 
 impl Guardar {
@@ -73,19 +71,9 @@ impl Guardar {
             destino: destino.to_owned(),
             peticion,
             contenido: contenido.replace("\r\n", "\n"),
-            dueno: RefCell::new(None),
+            dueno: Dueno::default(),
         })
     }
-
-    /// Login de quien lleva la tarea si el ultimo intento la rechazo por
-    /// `de-otra-persona`.
-    pub fn dueno(&self) -> Option<String> {
-        self.dueno.borrow().clone()
-    }
-
-    fn rechazo(&self, motivo: &str, m: Mensaje) -> Fallo {
-        Fallo::rechazada(motivo, m.con("id", self.id.as_str()))
-    }
 }
 
 impl Operacion for Guardar {
@@ -122,16 +110,21 @@ impl Operacion for Guardar {
             return Err(por_estado(&self.id, &t.estado, super::NOMBRE, &[EN_DISENO]));
         }
         if t.plan_aprobado {
-            return Err(self.rechazo("plan-aprobado", Mensaje::nuevo(&txt::PLAN_APROBADO)));
+            return Err(Fallo::de_tarea(
+                "plan-aprobado",
+                Mensaje::nuevo(&txt::PLAN_APROBADO),
+                &self.id,
+            ));
         }
         if let Some(pet) = &self.peticion {
             let ruta = p::ruta_brainstorm(&self.id, pet);
             if estado.leer(&ruta)?.is_none() {
-                return Err(self.rechazo(
+                return Err(Fallo::de_tarea(
                     "sin-peticion",
                     Mensaje::nuevo(&txt::SIN_PETICION)
                         .con("destino", self.destino.as_str())
                         .con("peticion", pet.as_str()),
+                    &self.id,
                 ));
             }
         }
diff --git a/crates/tc2/src/plan/mod.rs b/crates/tc2/src/plan/mod.rs
index cb8e3b2..dc8a9ed 100644
--- a/crates/tc2/src/plan/mod.rs
+++ b/crates/tc2/src/plan/mod.rs
@@ -331,7 +331,7 @@ fn persona_y_config<O>(
     let Some(op) = nueva(&quien) else {
         return Err(sin_persona(None));
     };
-    traer(e.git, e.dir)?;
+    git::traer(e.git, e.dir, NOMBRE)?;
     Ok((op, config_de_base(e.git, e.dir)?))
 }
 
@@ -341,7 +341,7 @@ fn paso_aprobar(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
     let t = e.escribir(&op);
     match t.resultado {
         Resultado::Ok | Resultado::SinCambios => Ok(con_seleccion(t, op.roles())),
-        _ => Err(con_dueno(t, op.dueno())),
+        _ => Err(con_dueno(t, op.dueno.login())),
     }
 }
 
@@ -371,7 +371,7 @@ fn con_seleccion(i: Informe, roles: Option<crate::tarea::Roles>) -> Informe {
 
 fn paso_pedir_cambios(e: &Entorno<'_>, id: &str, contenido: &str) -> Result<Informe, Informe> {
     let quien = (e.quien)()?;
-    traer(e.git, e.dir)?;
+    git::traer(e.git, e.dir, NOMBRE)?;
     let op = PedirCambios::nueva(id, &quien, contenido);
     let t = e.escribir(&op);
     match t.resultado {
@@ -382,7 +382,7 @@ fn paso_pedir_cambios(e: &Entorno<'_>, id: &str, contenido: &str) -> Result<Info
                     .con("ronda", n.to_string()),
             )
         }
-        _ => Err(con_dueno(t, op.dueno())),
+        _ => Err(con_dueno(t, op.dueno.login())),
     }
 }
 
@@ -398,18 +398,6 @@ pub fn guardar_en(e: &Entorno<'_>, id: &str, destino: &str, contenido: &str) ->
     i
 }
 
-/// `fetch` si hay remoto: `plan` y `plan guardar` exigen red.
-fn traer(g: &Git, dir: &Path) -> Result<(), Informe> {
-    let principal = git::localizar_principal(g, dir)?;
-    if git::estado::hay_remoto(g, &principal, NOMBRE)? {
-        let f = git::fetch(g, &principal);
-        if !f.resultado.es_exito() {
-            return Err(f);
-        }
-    }
-    Ok(())
-}
-
 /// La configuracion de la base (F1-10 decision 3), con la politica de
 /// [`crate::config::de_base_o_suelo`] a nombre de `plan`.
 pub fn config_de_base(g: &Git, dir: &Path) -> Result<Config, Informe> {
@@ -417,7 +405,7 @@ pub fn config_de_base(g: &Git, dir: &Path) -> Result<Config, Informe> {
 }
 
 fn paso_plan(e: &Entorno<'_>, id: &str, carril: Option<Carril>) -> Result<Informe, Informe> {
-    traer(e.git, e.dir)?;
+    git::traer(e.git, e.dir, NOMBRE)?;
     let quien = (e.quien)()?;
     let config = config_de_base(e.git, e.dir)?;
     // Inventario y catalogo para la seleccion (F4-6): se leen antes de la
@@ -429,7 +417,7 @@ fn paso_plan(e: &Entorno<'_>, id: &str, carril: Option<Carril>) -> Result<Inform
     let t = e.escribir(&op);
     match t.resultado {
         Resultado::Ok | Resultado::SinCambios => Ok(con_resumen(t, op.resumen())),
-        _ => Err(con_dueno(t, op.dueno())),
+        _ => Err(con_dueno(t, op.dueno.login())),
     }
 }
 
@@ -439,7 +427,7 @@ fn paso_guardar(
     destino: &str,
     contenido: &str,
 ) -> Result<Informe, Informe> {
-    traer(e.git, e.dir)?;
+    git::traer(e.git, e.dir, NOMBRE)?;
     let quien = (e.quien)()?;
     let Some(op) = Guardar::nueva(id, &quien, destino, contenido) else {
         return Err(uso("destino-invalido"));
@@ -447,7 +435,7 @@ fn paso_guardar(
     let t = e.escribir(&op);
     match t.resultado {
         Resultado::Ok | Resultado::SinCambios => Ok(t),
-        _ => Err(con_dueno(t, op.dueno())),
+        _ => Err(con_dueno(t, op.dueno.login())),
     }
 }
 
diff --git a/crates/tc2/src/plan/operacion.rs b/crates/tc2/src/plan/operacion.rs
index e41d11a..7187097 100644
--- a/crates/tc2/src/plan/operacion.rs
+++ b/crates/tc2/src/plan/operacion.rs
@@ -48,7 +48,8 @@ use super::roles::{self, Rol};
 use crate::carril::Carril;
 use crate::config::Config;
 use crate::estado::{
-    AnotacionConDueno, Cambio, Estado, Fallo, Operacion, por_estado, tarea_propia,
+    AnotacionConDueno, Cambio, Dueno, Estado, Fallo, Operacion, cambio_de_fase, por_estado,
+    tarea_propia,
 };
 use crate::fecha::instante;
 use crate::i18n::catalogo::plan as txt;
@@ -56,7 +57,7 @@ use crate::i18n::{Mensaje, Texto};
 use crate::identidad::Quien;
 use crate::inventario::Inventario;
 use crate::seleccion::{self, Catalogo};
-use crate::tarea::{Asignado, Cuerpo, Transicion};
+use crate::tarea::{Asignado, Cuerpo};
 
 /// Estados desde los que se planifica.
 pub const PLANIFICABLES: [&str; 2] = ["planificada", "en-diseno"];
@@ -122,7 +123,7 @@ pub struct Planificar {
     inventario: Inventario,
     catalogo: Catalogo,
     resumen: RefCell<Option<Resumen>>,
-    dueno: RefCell<Option<String>>,
+    pub(crate) dueno: Dueno,
 }
 
 impl Planificar {
@@ -146,7 +147,7 @@ impl Planificar {
             inventario: Inventario::default(),
             catalogo: Catalogo::default(),
             resumen: RefCell::new(None),
-            dueno: RefCell::new(None),
+            dueno: Dueno::default(),
         }
     }
 
@@ -207,16 +208,6 @@ impl Planificar {
         self.resumen.borrow().clone()
     }
 
-    /// Login de quien lleva la tarea si el ultimo intento la rechazo por
-    /// `de-otra-persona`.
-    pub fn dueno(&self) -> Option<String> {
-        self.dueno.borrow().clone()
-    }
-
-    fn rechazo(&self, motivo: &str, m: Mensaje) -> Fallo {
-        Fallo::rechazada(motivo, m.con("id", self.id.as_str()))
-    }
-
     /// El rechazo de un enunciado que no vale.
     fn enunciado_invalido(&self, motivo: &'static str, n: usize) -> Fallo {
         let t: &'static Texto = match motivo {
@@ -228,7 +219,7 @@ impl Planificar {
         let m = Mensaje::nuevo(t)
             .con("n", n.to_string())
             .con("max", MAX_CRITERIOS.to_string());
-        self.rechazo(motivo, m)
+        Fallo::de_tarea(motivo, m, &self.id)
     }
 }
 
@@ -380,10 +371,18 @@ impl Operacion for Planificar {
         }
         // Como `plan guardar`: un plan aprobado no se replanifica.
         if t.plan_aprobado {
-            return Err(self.rechazo("plan-aprobado", Mensaje::nuevo(&txt::PLAN_APROBADO)));
+            return Err(Fallo::de_tarea(
+                "plan-aprobado",
+                Mensaje::nuevo(&txt::PLAN_APROBADO),
+                &self.id,
+            ));
         }
         if cuerpo.en_pausa() {
-            return Err(self.rechazo("pausada", Mensaje::nuevo(&txt::PAUSADA)));
+            return Err(Fallo::de_tarea(
+                "pausada",
+                Mensaje::nuevo(&txt::PAUSADA),
+                &self.id,
+            ));
         }
         let enunciado = Enunciado::de(&cuerpo);
         if let Err((motivo, n)) = enunciado.validar() {
@@ -398,11 +397,12 @@ impl Operacion for Planificar {
             .map_or(declarado, |c| c.max(declarado));
         let carril = match self.carril {
             Some(c) if c < minimo => {
-                return Err(self.rechazo(
+                return Err(Fallo::de_tarea(
                     "carril-baja",
                     Mensaje::nuevo(&txt::CARRIL_BAJA)
                         .con("pedido", c.nombre())
                         .con("minimo", minimo.nombre()),
+                    &self.id,
                 ));
             }
             Some(c) => c,
@@ -493,17 +493,14 @@ impl Operacion for Planificar {
             EN_DISENO.clone_into(&mut t.estado);
             t.carril = Some(carril.nombre().to_owned());
             t.roles = nuevos;
-            fecha.clone_into(&mut t.actualizado);
-            cuerpo.anadir_transicion(&Transicion {
-                fecha: &instante,
-                fase: NOMBRE,
-                modo: &modo,
-                decidido_por: self.decidido_por,
-                version: crate::VERSION,
-            });
-            cambios.push(Cambio::nuevo(
-                format!("{}/tarea.md", self.id),
-                t.escribir(&cuerpo),
+            cambios.push(cambio_de_fase(
+                &self.id,
+                &mut t,
+                &mut cuerpo,
+                &instante,
+                NOMBRE,
+                &modo,
+                self.decidido_por,
             ));
         }
         Ok(cambios)
@@ -517,7 +514,7 @@ mod tests {
     use crate::estado::prueba::{EnMemoria, motivo};
     use crate::identidad::Cuenta;
     use crate::plataforma::Proveedor;
-    use crate::tarea::Tarea;
+    use crate::tarea::{Tarea, Transicion};
 
     /// 2026-11-17T10:20:30Z.
     const AHORA: u64 = 1_794_910_830;
diff --git a/crates/tc2/src/revision/guardar.rs b/crates/tc2/src/revision/guardar.rs
index c7bde4c..6832246 100644
--- a/crates/tc2/src/revision/guardar.rs
+++ b/crates/tc2/src/revision/guardar.rs
@@ -15,10 +15,8 @@
 //!   `tarea.md`.
 //! - Exige red: el contenido no cabe en la anotacion.
 
-use std::cell::RefCell;
-
 use crate::estado::{
-    AnotacionConDueno, Cambio, Estado, Fallo, Operacion, por_estado, tarea_propia,
+    AnotacionConDueno, Cambio, Dueno, Estado, Fallo, Operacion, por_estado, tarea_propia,
 };
 use crate::hallazgos::InformeTarea;
 use crate::i18n::catalogo::revision as txt;
@@ -41,7 +39,7 @@ pub struct GuardarRevision {
     sha12: String,
     json: String,
     md: String,
-    dueno: RefCell<Option<String>>,
+    pub(crate) dueno: Dueno,
 }
 
 impl GuardarRevision {
@@ -54,7 +52,7 @@ impl GuardarRevision {
             sha12: informe.sha.chars().take(12).collect(),
             json,
             md: informe.markdown(),
-            dueno: RefCell::new(None),
+            dueno: Dueno::default(),
         }
     }
 
@@ -66,12 +64,6 @@ impl GuardarRevision {
     fn ruta_md(&self) -> String {
         format!("{}/{CARPETA}/revision-ia-{}.md", self.id, self.sha12)
     }
-
-    /// Login de quien lleva la tarea si el ultimo intento la rechazo por
-    /// `de-otra-persona`.
-    pub fn dueno(&self) -> Option<String> {
-        self.dueno.borrow().clone()
-    }
 }
 
 impl Operacion for GuardarRevision {
diff --git a/crates/tc2/src/revision/mod.rs b/crates/tc2/src/revision/mod.rs
index 4893480..2daeaab 100644
--- a/crates/tc2/src/revision/mod.rs
+++ b/crates/tc2/src/revision/mod.rs
@@ -197,21 +197,15 @@ pub fn revision_ia(p: &dyn Plataforma, pr: u64, revisor_id: Option<u64>) -> &'st
 
 fn paso(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
     let (g, dir, ahora) = (e.base.git, e.base.dir, e.base.ahora);
-    let principal = git::localizar_principal(g, dir)?;
     // 1. Lo de ahora del remoto: el estado y la rama.
-    if git::estado::hay_remoto(g, &principal, NOMBRE)? {
-        let f = git::fetch(g, &principal);
-        if !f.resultado.es_exito() {
-            return Err(f);
-        }
-    }
+    let principal = git::traer(g, dir, NOMBRE)?;
     let vista = estado::leer(g, dir)?;
     let quien = (e.base.quien)()?;
     // 2. El paso a revision en seco: los rechazos, antes de empujar nada.
     let sondeo = Revisar::nueva(id, &quien, ahora);
     if let Err(f) = sondeo.aplicar(&vista) {
         let i = f.informe(NOMBRE);
-        return Err(match sondeo.dueno() {
+        return Err(match sondeo.dueno.login() {
             Some(l) if i.resultado == Resultado::Rechazada => i.con("asignado", l),
             _ => i,
         });
@@ -310,7 +304,7 @@ fn paso(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
         Resultado::Ok | Resultado::SinCambios => {}
         _ => {
             let mut tr = tr.con("rama", rama.as_str()).con("pr", pr);
-            if let Some(l) = op.dueno() {
+            if let Some(l) = op.dueno.login() {
                 tr = tr.con("asignado", l);
             }
             return Err(tr);
@@ -419,7 +413,7 @@ fn guardar_informe(
         Resultado::Ok => true,
         Resultado::SinCambios => false,
         _ => {
-            return Err(match op.dueno() {
+            return Err(match op.dueno.login() {
                 Some(l) => gr.con("asignado", l),
                 None => gr,
             });
diff --git a/crates/tc2/src/revision/operacion.rs b/crates/tc2/src/revision/operacion.rs
index 96511de..e38726e 100644
--- a/crates/tc2/src/revision/operacion.rs
+++ b/crates/tc2/src/revision/operacion.rs
@@ -21,15 +21,14 @@
 //! anotacion de la rama de estado no lleva la seleccion: `review` exige red
 //! y nunca queda pendiente.
 
-use std::cell::RefCell;
-
 use crate::estado::{
-    AnotacionConDueno, Cambio, Estado, Fallo, Operacion, por_estado, tarea_propia,
+    AnotacionConDueno, Cambio, Dueno, Estado, Fallo, Operacion, cambio_de_fase, por_estado,
+    tarea_propia,
 };
 use crate::fecha::instante;
 use crate::i18n::catalogo::revision as txt;
 use crate::identidad::Quien;
-use crate::tarea::{Asignado, Transicion};
+use crate::tarea::Asignado;
 use crate::toma::operacion::{EN_CURSO, MODO};
 
 use super::NOMBRE;
@@ -61,7 +60,7 @@ pub struct Revisar {
     asignado: Asignado,
     decidido_por: &'static str,
     ahora: u64,
-    dueno: RefCell<Option<String>>,
+    pub(crate) dueno: Dueno,
     seleccion: Option<AnotacionRevision>,
 }
 
@@ -78,7 +77,7 @@ impl Revisar {
             asignado,
             decidido_por,
             ahora,
-            dueno: RefCell::new(None),
+            dueno: Dueno::default(),
             seleccion: None,
         }
     }
@@ -102,12 +101,6 @@ impl Revisar {
         rv.avisos.clone_from(&s.avisos);
         Some(rv)
     }
-
-    /// Login de quien la lleva si el ultimo intento la rechazo por
-    /// `de-otra-persona`.
-    pub fn dueno(&self) -> Option<String> {
-        self.dueno.borrow().clone()
-    }
 }
 
 impl Operacion for Revisar {
@@ -159,19 +152,15 @@ impl Operacion for Revisar {
         if let Some(rv) = anotada {
             t.roles.revision = rv;
         }
-        let instante = instante(self.ahora);
         EN_REVISION.clone_into(&mut t.estado);
-        t.actualizado = instante.get(..10).unwrap_or_default().to_owned();
-        cuerpo.anadir_transicion(&Transicion {
-            fecha: &instante,
-            fase: NOMBRE,
-            modo: MODO,
-            decidido_por: self.decidido_por,
-            version: crate::VERSION,
-        });
-        Ok(vec![Cambio::nuevo(
-            format!("{}/tarea.md", self.id),
-            t.escribir(&cuerpo),
+        Ok(vec![cambio_de_fase(
+            &self.id,
+            &mut t,
+            &mut cuerpo,
+            &instante(self.ahora),
+            NOMBRE,
+            MODO,
+            self.decidido_por,
         )])
     }
 }
@@ -243,7 +232,7 @@ mod tests {
             md("en-curso", Asignado::persona(9, "beto")),
         )]));
         assert_eq!(motivo(&r), Some("de-otra-persona"));
-        assert_eq!(op.dueno().as_deref(), Some("beto"));
+        assert_eq!(op.dueno.login().as_deref(), Some("beto"));
         assert!(op.exige_red());
     }
 
diff --git a/crates/tc2/src/toma/mod.rs b/crates/tc2/src/toma/mod.rs
index 1d7d701..e0368ef 100644
--- a/crates/tc2/src/toma/mod.rs
+++ b/crates/tc2/src/toma/mod.rs
@@ -116,7 +116,7 @@ pub fn start_con_solape(e: &Entorno<'_>, id: &str) -> (Informe, Option<Solape>)
 fn rechazo_de_toma(mut i: Informe, op: &Tomar) -> Informe {
     match i.valor("motivo") {
         Some("tomada") => {
-            if let Some(l) = op.dueno() {
+            if let Some(l) = op.dueno.login() {
                 i = i.con("asignado", l);
             }
         }
@@ -129,14 +129,8 @@ fn rechazo_de_toma(mut i: Informe, op: &Tomar) -> Informe {
 
 fn paso(e: &Entorno<'_>, id: &str, s: &mut Option<Solape>) -> Result<Informe, Informe> {
     let g = e.git;
-    let principal = git::localizar_principal(g, e.dir)?;
     // 1. Lo de ahora del remoto: el estado, la base y las ramas.
-    if git::estado::hay_remoto(g, &principal, NOMBRE)? {
-        let f = git::fetch(g, &principal);
-        if !f.resultado.es_exito() {
-            return Err(f);
-        }
-    }
+    let principal = git::traer(g, e.dir, NOMBRE)?;
     let vista = estado::leer(g, e.dir)?;
     // 2. Quien la toma.
     let quien = (e.quien)()?;
diff --git a/crates/tc2/src/toma/operacion.rs b/crates/tc2/src/toma/operacion.rs
index 2aae64a..555e3ba 100644
--- a/crates/tc2/src/toma/operacion.rs
+++ b/crates/tc2/src/toma/operacion.rs
@@ -25,14 +25,15 @@
 use std::cell::RefCell;
 
 use crate::estado::{
-    AnotacionConDueno, Cambio, Estado, Fallo, Operacion, de_otra_persona, por_estado, tarea_de,
+    AnotacionConDueno, Cambio, Dueno, Estado, Fallo, Operacion, cambio_de_fase, por_estado,
+    tarea_propia,
 };
 use crate::estimacion::{Commits, Estimacion};
 use crate::grafo::{Nodo, dependencia_cumplida};
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::toma as txt;
 use crate::identidad::Quien;
-use crate::tarea::{Asignado, Transicion};
+use crate::tarea::Asignado;
 
 use super::NOMBRE;
 
@@ -58,7 +59,7 @@ pub struct Tomar {
     decidido_por: &'static str,
     ahora: u64,
     commits: Commits,
-    dueno: RefCell<Option<String>>,
+    pub(crate) dueno: Dueno,
     pendientes: RefCell<Vec<String>>,
     rama: RefCell<Option<String>>,
     estimacion: RefCell<Option<Estimacion>>,
@@ -80,7 +81,7 @@ impl Tomar {
             decidido_por,
             ahora,
             commits: Commits::vacios(),
-            dueno: RefCell::new(None),
+            dueno: Dueno::default(),
             pendientes: RefCell::new(Vec::new()),
             rama: RefCell::new(None),
             estimacion: RefCell::new(None),
@@ -117,12 +118,6 @@ impl Tomar {
         self.estimacion.borrow().clone()
     }
 
-    /// Login de quien la llevaba si el ultimo intento la rechazo por
-    /// `tomada`.
-    pub fn dueno(&self) -> Option<String> {
-        self.dueno.borrow().clone()
-    }
-
     /// Dependencias sin cumplir del ultimo intento.
     pub fn pendientes(&self) -> Vec<String> {
         self.pendientes.borrow().clone()
@@ -133,10 +128,6 @@ impl Tomar {
     pub fn rama(&self) -> Option<String> {
         self.rama.borrow().clone()
     }
-
-    fn rechazo(&self, motivo: &str, m: Mensaje) -> Fallo {
-        Fallo::rechazada(motivo, m.con("id", self.id.as_str()))
-    }
 }
 
 impl Operacion for Tomar {
@@ -160,14 +151,21 @@ impl Operacion for Tomar {
     }
 
     fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
-        *self.dueno.borrow_mut() = None;
         self.pendientes.borrow_mut().clear();
         *self.rama.borrow_mut() = None;
         *self.estimacion.borrow_mut() = None;
         *self.progreso.borrow_mut() = None;
         *self.en_curso.borrow_mut() = None;
-        let ruta = format!("{}/tarea.md", self.id);
-        let (mut t, mut cuerpo) = tarea_de(estado, &self.id)?;
+        // Con la tarea propia `de_otra_persona` no rechaza: mirar antes la
+        // otra persona y despues «mia y empezada» es el orden de siempre.
+        let (mut t, mut cuerpo) = tarea_propia(
+            estado,
+            &self.id,
+            &self.asignado,
+            NOMBRE,
+            ("tomada", &txt::TOMADA),
+            &self.dueno,
+        )?;
         let rama = t
             .rama
             .clone()
@@ -180,22 +178,16 @@ impl Operacion for Tomar {
         if mia && EMPEZADA.contains(&t.estado.as_str()) {
             return Ok(Vec::new());
         }
-        if let Some((fallo, dueno)) = de_otra_persona(
-            &self.id,
-            t.asignado_a.as_ref(),
-            &self.asignado,
-            NOMBRE,
-            ("tomada", &txt::TOMADA),
-        ) {
-            *self.dueno.borrow_mut() = dueno;
-            return Err(fallo);
-        }
         if !EMPEZABLES.contains(&t.estado.as_str()) {
             return Err(por_estado(&self.id, &t.estado, NOMBRE, &EMPEZABLES));
         }
         // En pausa (TASK-034): no se empieza hasta reanudarla.
         if cuerpo.en_pausa() {
-            return Err(self.rechazo("pausada", Mensaje::nuevo(&txt::PAUSADA)));
+            return Err(Fallo::de_tarea(
+                "pausada",
+                Mensaje::nuevo(&txt::PAUSADA),
+                &self.id,
+            ));
         }
         let rutas: Vec<String> = t
             .dependencias
@@ -219,7 +211,7 @@ impl Operacion for Tomar {
         if !pendientes.is_empty() {
             let m = Mensaje::nuevo(&txt::DEPENDENCIAS_PENDIENTES).con("ids", pendientes.join(", "));
             *self.pendientes.borrow_mut() = pendientes;
-            return Err(self.rechazo("dependencias-pendientes", m));
+            return Err(Fallo::de_tarea("dependencias-pendientes", m, &self.id));
         }
         // La estimacion, recalculada con las terminadas del estado fresco
         // (F3-13, D2a): `calculada` es la hora del `start`.
@@ -230,23 +222,23 @@ impl Operacion for Tomar {
         let h = crate::estimacion::historico(&leidas, &self.commits);
         let e = crate::estimacion::recalcular(&mut t, &cuerpo, &h, self.ahora);
         *self.estimacion.borrow_mut() = Some(e);
-        let instante = crate::fecha::instante(self.ahora);
         EN_CURSO.clone_into(&mut t.estado);
         t.asignado_a = Some(self.asignado.clone());
-        t.actualizado = instante.get(..10).unwrap_or_default().to_owned();
         if t.rama.is_none() {
             t.rama = Some(rama);
         }
-        cuerpo.anadir_transicion(&Transicion {
-            fecha: &instante,
-            fase: NOMBRE,
-            modo: MODO,
-            decidido_por: self.decidido_por,
-            version: crate::VERSION,
-        });
+        let cambio = cambio_de_fase(
+            &self.id,
+            &mut t,
+            &mut cuerpo,
+            &crate::fecha::instante(self.ahora),
+            NOMBRE,
+            MODO,
+            self.decidido_por,
+        );
         *self.progreso.borrow_mut() =
             crate::progreso::calcular(&t, &cuerpo, &h, &self.commits, self.ahora);
-        Ok(vec![Cambio::nuevo(ruta, t.escribir(&cuerpo))])
+        Ok(vec![cambio])
     }
 }
 
@@ -402,14 +394,14 @@ mod tests {
             let op = Tomar::nueva("TASK-004", &ana(), AHORA);
             let r = op.aplicar(&s);
             assert_eq!(motivo(&r), Some("tomada"));
-            assert_eq!(op.dueno().as_deref(), Some("beto"));
+            assert_eq!(op.dueno.login().as_deref(), Some("beto"));
         }
         let heredado = md("TASK-005", "planificada", &[], None)
             .replace("asignado_a: null", "asignado_a: \"ana@x.com\"");
         let s = estado(&[("TASK-005", heredado)]);
         let op = Tomar::nueva("TASK-005", &ana(), AHORA);
         assert_eq!(motivo(&op.aplicar(&s)), Some("asignado-heredado"));
-        assert_eq!(op.dueno(), None);
+        assert_eq!(op.dueno.login(), None);
     }
 
     /// C4 y C5 (unitarios): dependencias sin cumplir, estados que no se
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-155/tarea.md                                                           | 39 ---------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-155/planificacion/brainstorm/peticion-unificador-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-155/planificacion/plan-final.md                       |  0
 tareas/02-en-curso/TASK-155/tarea.md                                                            | 79 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 79 insertions(+), 39 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Dueno` (crates/tc2/src/estado/dueno.rs:19) ~ `dueno` (crates/tc2/src/ciclo/liberar.rs:105), `dueno` (crates/tc2/src/ciclo/operacion.rs:144), `dueno` (crates/tc2/src/ciclo/operacion.rs:196) y 8 mas
- `guardar` (crates/tc2/src/estado/dueno.rs:28) ~ `guardar` (crates/tc2/src/confianza/mod.rs:269), `guardar` (crates/tc2/src/estado/pendientes.rs:99), `guardar` (crates/tc2/src/git/guardar.rs:17) y 3 mas
- `login` (crates/tc2/src/estado/dueno.rs:33) ~ `login` (crates/tc2/src/tarea/modelo.rs:189)
- `de_tarea` (crates/tc2/src/estado/transaccion.rs:58) ~ `de_tarea` (crates/tc2/src/estimacion/historico.rs:210), `de_tarea` (crates/tc2/src/seleccion/orden.rs:170)
- `traer` (crates/tc2/src/git/mod.rs:60) ~ `traer` (crates/tc2/src/git/remoto.rs:235), `traer` (crates/tc2/src/plan/mod.rs:402)

