# Peticion de revision — TASK-162 (ronda 1)

- Tarea: TASK-162 — Regla 4D: Tablas Markdown, eventos y estados
- Rama revisada: fix/task-162-regla-4d-tablas-markdown-eventos-y-estad
- Rama base: develop
- Commit revisado (HEAD): a6b575ad32dc255d9de6938591edea310e0cc546
- Fecha: 2026-11-27
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-162 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-162/tarea.md
- tareas/03-en-revision/TASK-162/planificacion/
- crates/tc2/src/alta.rs
- crates/tc2/src/ciclo/liberar.rs
- crates/tc2/src/ciclo/operacion.rs
- crates/tc2/src/doctor/capacidades.rs
- crates/tc2/src/doctor/recursos.rs
- crates/tc2/src/estado/prueba.rs
- crates/tc2/src/estado/tareas.rs
- crates/tc2/src/estimacion/historico.rs
- crates/tc2/src/estimacion/mod.rs
- crates/tc2/src/estimacion/real.rs
- crates/tc2/src/fecha.rs
- crates/tc2/src/grafo.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/plan/aprobar.rs
- crates/tc2/src/plan/guardar.rs
- crates/tc2/src/plan/operacion.rs
- crates/tc2/src/progreso/calculo.rs
- crates/tc2/src/progreso/linea.rs
- crates/tc2/src/revision/guardar.rs
- crates/tc2/src/revision/mod.rs
- crates/tc2/src/revision/operacion.rs
- crates/tc2/src/roadmap/generar.rs
- crates/tc2/src/seleccion/tabla.rs
- crates/tc2/src/solape.rs
- crates/tc2/src/tabla_md.rs
- crates/tc2/src/tablero.rs
- crates/tc2/src/tarea/cuerpo.rs
- crates/tc2/src/tarea/mod.rs
- crates/tc2/src/tarea/modelo.rs
- crates/tc2/src/toma/operacion.rs
- crates/tc2/tests/comun/mod.rs
- crates/tc2/tests/estimacion.rs

## Commits a revisar (git log develop..HEAD)

````
a6b575a chore(TASK-162): autorrevision rust-wasm-reviewer
ca0b3c1 chore(TASK-162): resultado y autorrevision
abc9ede fix(TASK-162): 4D-63 los carriles salen de Carril
9d32658 fix(TASK-162): 4D-62 los estados salen de tarea::modelo
51e43ca fix(TASK-162): 4D-59 cabecera en la tabla de prueba de inactivas
75bb4d2 fix(TASK-162): 4D-61 una sola lista de eventos con Eventos::instantes
4dd712c fix(TASK-162): 4D-59 un solo lector de Transiciones por cabecera y fecha estricta
3e50978 fix(TASK-162): 4D-60 un solo lector de celdas de tabla Markdown
ea50bfe chore(TASK-162): tarea en curso
````

## Diff de tu dominio (32 fichero(s) de 32; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/alta.rs b/crates/tc2/src/alta.rs
index a8c58ed..d4181e0 100644
--- a/crates/tc2/src/alta.rs
+++ b/crates/tc2/src/alta.rs
@@ -518,9 +518,6 @@ pub(crate) fn reservar(
         .collect()
 }
 
-/// Estados en los que una tarea esta abierta: contra ellas se avisa.
-const ABIERTOS: [&str; 4] = ["planificada", "en-diseno", "en-curso", "en-revision"];
-
 /// Una tarea abierta con un titulo igual o casi igual al del alta (RR-12).
 #[derive(Debug, Clone, PartialEq, Eq)]
 pub struct Parecida {
@@ -558,7 +555,7 @@ pub(crate) fn de_formato2(leidas: &[Leida]) -> Vec<Tarea> {
 fn parecidas_a(tareas: &[Tarea], titulo: &str) -> Vec<Parecida> {
     tareas
         .iter()
-        .filter(|t| ABIERTOS.contains(&t.estado.as_str()))
+        .filter(|t| crate::tarea::ABIERTOS.contains(&t.estado.as_str()))
         .filter_map(|t| {
             parecido(titulo, &t.titulo).map(|p| Parecida {
                 id: t.id.clone(),
@@ -1047,21 +1044,6 @@ mod tests {
         );
     }
 
-    /// `ABIERTOS` es `tarea::ESTADOS` menos los dos de cierre: si el modelo
-    /// gana o renombra un estado, este test obliga a decidir si esta abierto.
-    #[test]
-    fn abiertos_son_los_estados_del_modelo_menos_los_de_cierre() {
-        for e in ABIERTOS {
-            assert!(crate::tarea::ESTADOS.contains(&e), "{e} no es un estado");
-        }
-        let cerrados: Vec<&str> = crate::tarea::ESTADOS
-            .iter()
-            .copied()
-            .filter(|e| !ABIERTOS.contains(e))
-            .collect();
-        assert_eq!(cerrados, ["terminada", "descartada"]);
-    }
-
     /// La regla de `plan` en el alta (A3-08): con objetivo, 12 criterios
     /// valen y 13 no; sin objetivo, tampoco.
     #[test]
diff --git a/crates/tc2/src/ciclo/liberar.rs b/crates/tc2/src/ciclo/liberar.rs
index a939eb0..ec0f7dc 100644
--- a/crates/tc2/src/ciclo/liberar.rs
+++ b/crates/tc2/src/ciclo/liberar.rs
@@ -28,14 +28,13 @@
 
 use std::cell::RefCell;
 
-use super::operacion::{ABIERTAS, Lanzada};
+use super::operacion::Lanzada;
 use crate::estado::{AnotacionConDueno, Cambio, Estado, Fallo, Operacion, por_estado, tarea_de};
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::ciclo as txt;
 use crate::identidad::Quien;
 use crate::situacion::dias_sin_actividad;
-use crate::tarea::{Asignado, Cuerpo, Tarea};
-use crate::toma::operacion::EN_CURSO;
+use crate::tarea::{ABIERTOS, Asignado, Cuerpo, EN_CURSO, EN_DISENO, PLANIFICADA, Tarea};
 
 /// Nombre de `liberar`, de su operacion y de su fila de transicion.
 pub const LIBERAR: &str = "liberar";
@@ -65,11 +64,9 @@ pub fn actividad_conocida(
     conocida(ultima_transicion).max(conocida(commit_rama))
 }
 
-/// Estado al que vuelve una tarea en curso liberada.
-const PLANIFICADA: &str = "planificada";
-
-/// Estados desde los que se libera (D6a).
-pub const LIBERABLES: [&str; 3] = [PLANIFICADA, "en-diseno", EN_CURSO];
+/// Estados desde los que se libera (D6a); una en curso vuelve a
+/// [`PLANIFICADA`].
+pub const LIBERABLES: [&str; 3] = [PLANIFICADA, EN_DISENO, EN_CURSO];
 
 /// Lo comun de las dos: la tarea, quien la lanza y cuando, la actividad de
 /// su rama publicada y el umbral de dias; y lo que vio el ultimo intento.
@@ -320,8 +317,8 @@ impl Operacion for Reasignar {
     fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
         *self.d.anterior.borrow_mut() = None;
         let (mut t, cuerpo) = tarea_de(estado, &self.d.base.id)?;
-        if !ABIERTAS.contains(&t.estado.as_str()) {
-            return Err(por_estado(&self.d.base.id, &t.estado, REASIGNAR, &ABIERTAS));
+        if !ABIERTOS.contains(&t.estado.as_str()) {
+            return Err(por_estado(&self.d.base.id, &t.estado, REASIGNAR, &ABIERTOS));
         }
         if t.asignado_a
             .as_ref()
@@ -385,7 +382,7 @@ mod tests {
     use crate::estado::prueba::{
         AHORA, EnMemoria, Extra, ana, cuenta, estado, fila, motivo, texto,
     };
-    use crate::grafo::DESCARTADA;
+    use crate::tarea::DESCARTADA;
 
     const DIA: u64 = 86_400;
 
@@ -437,7 +434,7 @@ mod tests {
     #[test]
     fn reasignar_escribe_solo_el_asignado() {
         let yo = ana().asignado();
-        for e in ABIERTAS {
+        for e in ABIERTOS {
             let antes = md("TASK-001", e, Some(yo.clone()), 0);
             let s = estado(&[("TASK-001", antes.clone())]);
             let op = Reasignar::nueva("TASK-001", &ana(), persona(9, "beto"), AHORA, None, 7);
diff --git a/crates/tc2/src/ciclo/operacion.rs b/crates/tc2/src/ciclo/operacion.rs
index a5f087d..c7b9bc0 100644
--- a/crates/tc2/src/ciclo/operacion.rs
+++ b/crates/tc2/src/ciclo/operacion.rs
@@ -22,19 +22,14 @@ use crate::estado::{
     tarea_propia,
 };
 use crate::fecha::instante;
-use crate::grafo::DESCARTADA;
 use crate::i18n::catalogo::ciclo as txt;
 use crate::identidad::Quien;
-use crate::tarea::{Asignado, Cuerpo, PAUSA, REANUDAR, Tarea};
+use crate::tarea::{ABIERTOS, Asignado, Cuerpo, DESCARTADA, PAUSA, REANUDAR, Tarea};
 use crate::toma::operacion::MODO;
 
 /// Nombre de `descartar`, de su operacion y de su fila de transicion.
 pub const DESCARTAR: &str = "descartar";
 
-/// Estados de una tarea abierta (ni terminada ni descartada): desde ellos se
-/// descarta, se pausa o se reanuda.
-pub const ABIERTAS: [&str; 4] = ["planificada", "en-diseno", "en-curso", "en-revision"];
-
 /// Largo maximo del motivo de un descarte, en caracteres: cabe en una
 /// linea del ROADMAP y en la anotacion del commit.
 pub const MOTIVO_MAX: usize = 500;
@@ -86,9 +81,9 @@ impl Lanzada {
         )
     }
 
-    /// `terminada`, `descartada` u otro estado que no es de [`ABIERTAS`].
+    /// `terminada`, `descartada` u otro estado que no es de [`ABIERTOS`].
     fn estado_no_valido(&self, estado: &str, orden: &str) -> Fallo {
-        por_estado(&self.id, estado, orden, &ABIERTAS)
+        por_estado(&self.id, estado, orden, &ABIERTOS)
     }
 
     /// El `tarea.md` con `actualizado` de hoy y la fila `fase`.
@@ -154,7 +149,7 @@ impl Operacion for Descartar {
         match t.estado.as_str() {
             // Ya descartada: nada que escribir; el motivo es el de entonces.
             DESCARTADA => return Ok(Vec::new()),
-            e if ABIERTAS.contains(&e) => {}
+            e if ABIERTOS.contains(&e) => {}
             otro => return Err(self.base.estado_no_valido(otro, DESCARTAR)),
         }
         DESCARTADA.clone_into(&mut t.estado);
@@ -204,7 +199,7 @@ impl Operacion for Pausar {
 
     fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
         let (t, cuerpo) = self.base.tarea(estado, self.fase())?;
-        if !ABIERTAS.contains(&t.estado.as_str()) {
+        if !ABIERTOS.contains(&t.estado.as_str()) {
             return Err(self.base.estado_no_valido(&t.estado, self.fase()));
         }
         if cuerpo.en_pausa() != self.reanudar {
diff --git a/crates/tc2/src/doctor/capacidades.rs b/crates/tc2/src/doctor/capacidades.rs
index 60a2668..bd187c0 100644
--- a/crates/tc2/src/doctor/capacidades.rs
+++ b/crates/tc2/src/doctor/capacidades.rs
@@ -665,14 +665,14 @@ mod tests {
             .map(str::trim)
             .filter(|l| l.starts_with("| G"))
             .map(|l| {
-                let c: Vec<&str> = l.split('|').map(str::trim).collect();
-                assert_eq!(c.len(), 11, "{l}");
-                let (gh, gl) = c[8].split_once(" / GitLab: ").unwrap_or(("", ""));
+                let c = crate::tabla_md::celdas(l).unwrap_or_default();
+                assert_eq!(c.len(), 9, "{l}");
+                let (gh, gl) = c[7].split_once(" / GitLab: ").unwrap_or(("", ""));
                 (
-                    c[1].to_owned(),
-                    tier_github(c[5]),
+                    c[0].to_owned(),
+                    tier_github(c[4]),
                     sustituto(gh.strip_prefix("GitHub: ").unwrap_or("?")),
-                    tier_gitlab(c[7]),
+                    tier_gitlab(c[6]),
                     sustituto(gl),
                 )
             })
diff --git a/crates/tc2/src/doctor/recursos.rs b/crates/tc2/src/doctor/recursos.rs
index fef78ed..ad1f0ce 100644
--- a/crates/tc2/src/doctor/recursos.rs
+++ b/crates/tc2/src/doctor/recursos.rs
@@ -20,12 +20,11 @@ use super::{Entorno, Estado, Hallazgo, NOMBRE, entorno};
 use crate::contrato::Informe;
 use crate::estado::Estado as _;
 use crate::git::{Subcomando, correr};
-use crate::grafo::{DESCARTADA, TERMINADA};
 use crate::inventario::{self, Inventario};
 use crate::recursos::{
     self, Fuente, Manifiesto, Momento, NO_INSTALADO, Nivel, Recomendado, Recurso, TipoRecurso,
 };
-use crate::tarea::Documento;
+use crate::tarea::{DESCARTADA, Documento, TERMINADA};
 
 /// Area de los hallazgos.
 pub const AREA: &str = "recursos";
diff --git a/crates/tc2/src/estado/prueba.rs b/crates/tc2/src/estado/prueba.rs
index 9eacca1..8dca733 100644
--- a/crates/tc2/src/estado/prueba.rs
+++ b/crates/tc2/src/estado/prueba.rs
@@ -8,10 +8,9 @@
 use std::collections::BTreeMap;
 
 use super::{Cambio, Estado, Fallo, Operacion};
-use crate::grafo::DESCARTADA;
 use crate::identidad::{Cuenta, Quien};
 use crate::plataforma::Proveedor;
-use crate::tarea::{Asignado, Cuerpo, Tarea};
+use crate::tarea::{Asignado, Cuerpo, DESCARTADA, Tarea};
 
 /// Catalogo de anotaciones que no reconoce ninguna.
 pub(crate) fn sin_catalogo(_: &str) -> Option<Box<dyn Operacion>> {
diff --git a/crates/tc2/src/estado/tareas.rs b/crates/tc2/src/estado/tareas.rs
index 330e313..36111e3 100644
--- a/crates/tc2/src/estado/tareas.rs
+++ b/crates/tc2/src/estado/tareas.rs
@@ -5,10 +5,11 @@
 use super::lectura::Estado;
 use super::transaccion::Fallo;
 use crate::git::Cambio;
-use crate::grafo::{DESCARTADA, TERMINADA};
 use crate::i18n::catalogo::comun as txt;
 use crate::i18n::{Mensaje, Texto};
-use crate::tarea::{Asignado, Cuerpo, Documento, ErrorTarea, Tarea, Transicion};
+use crate::tarea::{
+    Asignado, Cuerpo, DESCARTADA, Documento, ErrorTarea, TERMINADA, Tarea, Transicion,
+};
 
 /// `<carpeta de tarea>/tarea.md` en la raiz (la rama de estado es plana,
 /// ADR F1-1), con la carpeta segun [`crate::tarea::id_de_carpeta`].
diff --git a/crates/tc2/src/estimacion/historico.rs b/crates/tc2/src/estimacion/historico.rs
index b82ec37..cf885a1 100644
--- a/crates/tc2/src/estimacion/historico.rs
+++ b/crates/tc2/src/estimacion/historico.rs
@@ -17,10 +17,7 @@ use std::collections::{BTreeMap, BinaryHeap, HashMap, HashSet};
 use super::real::{self, Real};
 use crate::carril::Carril;
 use crate::estado::Leida;
-use crate::tarea::{Cuerpo, Documento};
-
-/// Estado de una tarea terminada.
-const TERMINADA: &str = "terminada";
+use crate::tarea::{Cuerpo, Documento, TERMINADA};
 
 /// Los commits de `develop` por tarea, de un solo `git log`.
 #[derive(Debug, Clone, Default)]
diff --git a/crates/tc2/src/estimacion/mod.rs b/crates/tc2/src/estimacion/mod.rs
index ed28ba4..01685ae 100644
--- a/crates/tc2/src/estimacion/mod.rs
+++ b/crates/tc2/src/estimacion/mod.rs
@@ -28,7 +28,7 @@ use crate::estado::{self, Cambio, Catalogo, Estado, Fallo, Operacion};
 use crate::git::{self, Git};
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::estimacion as txt;
-use crate::tarea::{Cuerpo, Documento, Tarea};
+use crate::tarea::{CERRADOS, Cuerpo, Documento, Tarea};
 
 pub use estimar::{
     ErrorFase, Estimacion, Fase, N_MIN, NIVELES, Objetivo, P80, PorFase, Rango, Restante,
@@ -41,9 +41,6 @@ pub use real::{Descarte, Eventos, FASES, Real, UMBRAL_MIN, eventos};
 /// Nombre de la orden y de la operacion de la rama de estado.
 pub const NOMBRE: &str = "estimar";
 
-/// Estados en los que una tarea ya no se estima.
-const CERRADOS: [&str; 2] = ["terminada", "descartada"];
-
 /// Los commits de `develop` de un solo `git log` ([`git::historia`]). Si no
 /// se pueden leer, ninguno: la estimacion sale igual, con los eventos de los
 /// `tarea.md` (la fila de transiciones y de coste), y queda constancia
diff --git a/crates/tc2/src/estimacion/real.rs b/crates/tc2/src/estimacion/real.rs
index 8dd5730..7f47be0 100644
--- a/crates/tc2/src/estimacion/real.rs
+++ b/crates/tc2/src/estimacion/real.rs
@@ -15,6 +15,8 @@
 //!
 //! Puro: no lee git ni ficheros.
 
+use crate::fecha::segundos_de;
+use crate::tabla_md::{celda, tabla};
 use crate::tarea::Cuerpo;
 
 /// Minutos a partir de los cuales un hueco sin eventos cuenta solo eso
@@ -49,6 +51,19 @@ pub struct Eventos {
     pub filas_malas: usize,
 }
 
+impl Eventos {
+    /// Los instantes de todos los eventos (commits, coste y transiciones),
+    /// ordenados y sin repetir (4D-61: la unica lista de eventos).
+    pub fn instantes(&self) -> Vec<i64> {
+        let mut todos: Vec<i64> = self.commits.clone();
+        todos.extend(&self.coste);
+        todos.extend(self.transiciones.iter().map(|p| p.ts));
+        todos.sort_unstable();
+        todos.dedup();
+        todos
+    }
+}
+
 /// Minutos reales por fase.
 #[derive(Debug, Clone, Copy, PartialEq)]
 pub struct Real {
@@ -107,79 +122,24 @@ impl Descarte {
     }
 }
 
-/// Segundos desde 1970 de `AAAA-MM-DDTHH:MM:SSZ` exacto (la fecha que
-/// escriben la 0.16 y la 2.0); cualquier otra forma, `None` (fila ilegible,
-/// como `fecha()` de la PoC).
-pub fn segundos_de(fecha: &str) -> Option<i64> {
-    let b = fecha.as_bytes();
-    let forma = b.len() == 20
-        && b.iter().enumerate().all(|(i, c)| match i {
-            4 | 7 => *c == b'-',
-            10 => *c == b'T',
-            13 | 16 => *c == b':',
-            19 => *c == b'Z',
-            _ => c.is_ascii_digit(),
-        });
-    if !forma {
-        return None;
-    }
-    crate::fecha::ms_de_iso(fecha).map(|ms| ms.div_euclid(1000))
-}
-
-/// Las filas de la primera tabla Markdown de `texto` como mapas cabecera →
-/// celda (como `tabla_md` de la PoC: la primera fila es la cabecera y la
-/// segunda, el separador). Sin cabecera y separador, ninguna.
-pub fn tabla(texto: &str) -> Vec<Vec<(String, String)>> {
-    let filas: Vec<Vec<String>> = texto
-        .lines()
-        .map(str::trim)
-        .filter(|l| l.starts_with('|'))
-        .map(|l| {
-            l.trim_matches('|')
-                .split('|')
-                .map(|c| c.trim().to_owned())
-                .collect()
-        })
-        .collect();
-    let Some(cabecera) = filas.first() else {
-        return Vec::new();
-    };
-    if filas.len() < 2 {
-        return Vec::new();
-    }
-    filas
-        .iter()
-        .skip(2)
-        .map(|f| cabecera.iter().cloned().zip(f.iter().cloned()).collect())
-        .collect()
-}
-
-/// Celda `clave` de una fila de [`tabla`].
-fn celda<'a>(fila: &'a [(String, String)], clave: &str) -> Option<&'a str> {
-    fila.iter()
-        .find(|(k, _)| k == clave)
-        .map(|(_, v)| v.as_str())
-}
-
 /// Los eventos de `cuerpo` mas los commits de la tarea.
 pub fn eventos(cuerpo: &Cuerpo, commits: Vec<i64>) -> Eventos {
     let mut ev = Eventos {
         commits,
         ..Eventos::default()
     };
-    let texto = |t: &str| cuerpo.seccion(t).map_or("", |s| s.texto.as_str());
-    let filas = tabla(texto("Transiciones"));
+    let filas = cuerpo.transiciones();
     ev.con_filas = !filas.is_empty();
     for f in &filas {
-        match segundos_de(celda(f, "fecha").unwrap_or_default()) {
+        match f.fecha {
             Some(ts) => ev.transiciones.push(Paso {
                 ts,
-                fase: celda(f, "fase").unwrap_or_default().to_owned(),
+                fase: f.fase.to_owned(),
             }),
             None => ev.filas_malas += 1,
         }
     }
-    for f in tabla(texto("Coste")) {
+    for f in tabla(cuerpo.seccion("Coste").map_or("", |s| s.texto.as_str())) {
         let total = celda(&f, "total").unwrap_or_default();
         let total_ok = total.is_empty() || total.parse::<i64>().is_ok();
         match celda(&f, "fecha").and_then(segundos_de) {
@@ -262,11 +222,7 @@ pub fn real(ev: &Eventos) -> Result<Real, Descarte> {
     if !(start <= r1 && rn <= finish) {
         return Err(Descarte::DuracionNegativa);
     }
-    let mut todos: Vec<i64> = ev.commits.clone();
-    todos.extend(&ev.coste);
-    todos.extend(ev.transiciones.iter().map(|p| p.ts));
-    todos.sort_unstable();
-    todos.dedup();
+    let todos = ev.instantes();
     let pausas = ventanas_pausa(&ev.transiciones);
     Ok(Real {
         implementacion: tramo(start, r1, &todos, &pausas),
@@ -314,31 +270,6 @@ mod tests {
         }
     }
 
-    #[test]
-    fn fechas_exactas_y_tablas() {
-        assert_eq!(segundos_de("2026-11-17T10:00:00Z"), Some(h(10, 0)));
-        for malo in [
-            "2026-11-17",
-            "2026-11-17T10:00:00",
-            "2026-11-17 10:00:00Z",
-            "2026-11-17T10:00:00+00:00",
-            "2026-13-17T10:00:00Z",
-            "x",
-        ] {
-            assert_eq!(segundos_de(malo), None, "{malo}");
-        }
-        let t = tabla("## X\n| a | b |\n|---|---|\n| 1 | 2 |\n|| 3 |\ntexto\n| 4 |\n");
-        assert_eq!(
-            t,
-            vec![
-                vec![("a".into(), "1".into()), ("b".into(), "2".into())],
-                vec![("a".into(), "3".into())],
-                vec![("a".into(), "4".into())],
-            ]
-        );
-        assert!(tabla("| solo cabecera |\n").is_empty());
-    }
-
     /// C1: el real por fase con la regla de F1-17 (paridad con la PoC en
     /// `tests/estimacion.rs`): con el commit de las 11:40, 85/30/10; sin el,
     /// 75/30/10 (el 75 del enunciado de C1 es el de este segundo caso).
@@ -403,6 +334,17 @@ mod tests {
         assert_eq!(real(&e).map(|r| r.cierre), Ok(10.0));
     }
 
+    #[test]
+    fn instantes_ordenados_sin_repetir() {
+        let e = Eventos {
+            transiciones: vec![paso(30, "start"), paso(10, "review")],
+            coste: vec![20, 10],
+            commits: vec![30, 5],
+            ..Eventos::default()
+        };
+        assert_eq!(e.instantes(), vec![5, 10, 20, 30]);
+    }
+
     /// Las filas de Coste y de Transiciones del cuerpo, con las ilegibles
     /// contadas.
     #[test]
diff --git a/crates/tc2/src/fecha.rs b/crates/tc2/src/fecha.rs
index 6480ecd..9d165a6 100644
--- a/crates/tc2/src/fecha.rs
+++ b/crates/tc2/src/fecha.rs
@@ -14,6 +14,25 @@ pub(crate) fn hoy() -> String {
     instante(ahora()).get(..10).unwrap_or_default().to_owned()
 }
 
+/// Segundos desde 1970 de `AAAA-MM-DDTHH:MM:SSZ` exacto (la fecha que
+/// escriben [`instante`] y la 0.16, de la que es la inversa); cualquier otra
+/// forma, `None` (fila ilegible, como `fecha()` de la PoC de F1-17).
+pub fn segundos_de(fecha: &str) -> Option<i64> {
+    let b = fecha.as_bytes();
+    let forma = b.len() == 20
+        && b.iter().enumerate().all(|(i, c)| match i {
+            4 | 7 => *c == b'-',
+            10 => *c == b'T',
+            13 | 16 => *c == b':',
+            19 => *c == b'Z',
+            _ => c.is_ascii_digit(),
+        });
+    if !forma {
+        return None;
+    }
+    ms_de_iso(fecha).map(|ms| ms.div_euclid(1000))
+}
+
 /// Milisegundos desde la epoca de un texto ISO 8601 / RFC 3339
 /// (`AAAA-MM-DD`, opcionalmente `THH:MM[:SS[.fff]]` y `Z` o `+HH:MM`);
 /// `None` si no tiene esa forma o algun campo esta fuera de rango.
@@ -84,6 +103,22 @@ pub(crate) fn ms_de_iso(s: &str) -> Option<i64> {
 mod tests {
     use super::*;
 
+    /// Venia de `estimacion::real` (`fechas_exactas`).
+    #[test]
+    fn segundos_de_solo_la_forma_exacta() {
+        assert_eq!(segundos_de("2026-11-17T10:00:00Z"), Some(1_794_909_600));
+        for malo in [
+            "2026-11-17",
+            "2026-11-17T10:00:00",
+            "2026-11-17 10:00:00Z",
+            "2026-11-17T10:00:00+00:00",
+            "2026-13-17T10:00:00Z",
+            "x",
+        ] {
+            assert_eq!(segundos_de(malo), None, "{malo}");
+        }
+    }
+
     /// Dias que no existen en su mes y segundo 60 (H2 de TASK-083, ronda
     /// 1): ninguna fecha, como `strptime`. Venian de `inventario` (4D-52).
     #[test]
diff --git a/crates/tc2/src/grafo.rs b/crates/tc2/src/grafo.rs
index 336feff..a56d4e2 100644
--- a/crates/tc2/src/grafo.rs
+++ b/crates/tc2/src/grafo.rs
@@ -21,16 +21,12 @@ use std::cmp::Reverse;
 use std::collections::{BTreeMap, BTreeSet, BinaryHeap};
 
 use crate::roadmap::zona;
-use crate::tarea::Documento;
-
-/// Estado de una tarea `planificada` (la unica que puede estar lista).
-pub const PLANIFICADA: &str = "planificada";
-/// Estado de una tarea terminada.
-pub const TERMINADA: &str = "terminada";
-/// Estado (formato 2) o etiqueta (formato 1) de una tarea descartada.
-pub const DESCARTADA: &str = "descartada";
+use crate::tarea::{
+    DESCARTADA, Documento, EN_CURSO, EN_DISENO, EN_REVISION, PLANIFICADA, TERMINADA,
+};
+
 /// Estados de las tareas que alguien lleva entre manos.
-pub const EN_MARCHA: [&str; 3] = ["en-diseno", "en-curso", "en-revision"];
+pub const EN_MARCHA: [&str; 3] = [EN_DISENO, EN_CURSO, EN_REVISION];
 
 /// Si una tarea cuenta para el orden, esta descartada o no se pudo leer.
 #[derive(Debug, Clone, PartialEq, Eq)]
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index 2e5412f..8960e5c 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -63,6 +63,7 @@ pub mod seleccion;
 pub mod siguiente;
 pub mod situacion;
 pub mod solape;
+mod tabla_md;
 pub mod tablero;
 pub mod tarea;
 pub mod toma;
diff --git a/crates/tc2/src/plan/aprobar.rs b/crates/tc2/src/plan/aprobar.rs
index 207541d..1b809a0 100644
--- a/crates/tc2/src/plan/aprobar.rs
+++ b/crates/tc2/src/plan/aprobar.rs
@@ -23,7 +23,7 @@
 
 use std::cell::RefCell;
 
-use super::operacion::{EN_DISENO, modo_congelado, ronda_mayor};
+use super::operacion::{modo_congelado, ronda_mayor};
 use super::plantillas as p;
 use super::roles::{self, Rol};
 use crate::config::Config;
@@ -32,11 +32,10 @@ use crate::estado::{
     de_otra_persona, por_estado, tarea_propia, tareas,
 };
 use crate::fecha::instante;
-use crate::grafo::{DESCARTADA, TERMINADA};
 use crate::i18n::catalogo::plan as txt;
 use crate::i18n::{Mensaje, Texto};
 use crate::identidad::Quien;
-use crate::tarea::{Asignado, Cuerpo, Documento, Tarea};
+use crate::tarea::{Asignado, Cuerpo, DESCARTADA, Documento, EN_DISENO, TERMINADA, Tarea};
 
 /// Nombre de la orden, de la operacion y de su fila.
 pub const NOMBRE: &str = "approve";
diff --git a/crates/tc2/src/plan/guardar.rs b/crates/tc2/src/plan/guardar.rs
index ac4f634..abbbb8c 100644
--- a/crates/tc2/src/plan/guardar.rs
+++ b/crates/tc2/src/plan/guardar.rs
@@ -23,9 +23,7 @@ use crate::estado::{
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::plan as txt;
 use crate::identidad::Quien;
-use crate::tarea::Asignado;
-
-use super::operacion::EN_DISENO;
+use crate::tarea::{Asignado, EN_DISENO};
 
 /// Nombre de la operacion (en el commit y en la anotacion).
 pub const NOMBRE_OP: &str = "plan-guardar";
diff --git a/crates/tc2/src/plan/operacion.rs b/crates/tc2/src/plan/operacion.rs
index 8ad359f..4dcc6d6 100644
--- a/crates/tc2/src/plan/operacion.rs
+++ b/crates/tc2/src/plan/operacion.rs
@@ -57,13 +57,10 @@ use crate::i18n::{Mensaje, Texto};
 use crate::identidad::Quien;
 use crate::inventario::Inventario;
 use crate::seleccion::{self, Catalogo};
-use crate::tarea::{Asignado, Cuerpo};
+use crate::tarea::{Asignado, Cuerpo, EN_DISENO, PLANIFICADA};
 
-/// Estados desde los que se planifica.
-pub const PLANIFICABLES: [&str; 2] = ["planificada", "en-diseno"];
-
-/// Estado en el que queda la tarea.
-pub const EN_DISENO: &str = "en-diseno";
+/// Estados desde los que se planifica; queda en [`EN_DISENO`].
+pub const PLANIFICABLES: [&str; 2] = [PLANIFICADA, EN_DISENO];
 
 /// Modos validos de la columna `modo` (los de `modo_flujo`).
 const MODOS: [&str; 3] = ["manual", "semiautomatico", "automatico"];
@@ -225,15 +222,12 @@ impl Planificar {
 
 /// El modo de la ultima fila `plan` de `## Transiciones`, si es uno valido.
 pub fn modo_congelado(cuerpo: &Cuerpo) -> Option<String> {
-    let s = cuerpo.seccion("Transiciones")?;
-    s.texto
-        .lines()
+    cuerpo
+        .transiciones()
+        .iter()
         .rev()
-        .filter_map(|l| {
-            let mut c = l.trim().strip_prefix('|')?.split('|').map(str::trim);
-            let (_fecha, fase, modo) = (c.next()?, c.next()?, c.next()?);
-            (fase == NOMBRE).then_some(modo)
-        })
+        .filter(|f| f.fase == NOMBRE)
+        .map(|f| f.modo)
         .find(|m| MODOS.contains(m))
         .map(str::to_owned)
 }
diff --git a/crates/tc2/src/progreso/calculo.rs b/crates/tc2/src/progreso/calculo.rs
index 1f76106..424e457 100644
--- a/crates/tc2/src/progreso/calculo.rs
+++ b/crates/tc2/src/progreso/calculo.rs
@@ -15,13 +15,7 @@
 use super::fichero::{MAX_AVISOS, PASO_MIN, PUNTOS, Progreso, Punto, VERSION};
 use crate::estimacion::real::{tramo, ventanas_pausa};
 use crate::estimacion::{self, Commits, Fase, Historico, eventos, parecidas, restante};
-use crate::tarea::{Cuerpo, Tarea};
-
-/// Estado de una tarea en la fase de implementacion.
-pub const EN_CURSO: &str = "en-curso";
-
-/// Estado de una tarea en la fase de rondas.
-pub const EN_REVISION: &str = "en-revision";
+use crate::tarea::{Cuerpo, EN_CURSO, EN_REVISION, Tarea};
 
 /// Longitud maxima de un aviso.
 pub const MAX_AVISO: usize = 120;
@@ -67,12 +61,8 @@ pub fn calcular(
         .map(|p| p.ts)
         .min()
         .unwrap_or(ahora_i);
-    let mut todos: Vec<i64> = ev.commits.clone();
-    todos.extend(&ev.coste);
-    todos.extend(ev.transiciones.iter().map(|p| p.ts));
+    let mut todos = ev.instantes();
     todos.retain(|x| *x <= ahora_i);
-    todos.sort_unstable();
-    todos.dedup();
     let ultimo = todos.last().copied().unwrap_or(inicio).max(inicio);
     let pausas = ventanas_pausa(&ev.transiciones);
     let transcurrido = tramo(inicio, ultimo, &todos, &pausas);
diff --git a/crates/tc2/src/progreso/linea.rs b/crates/tc2/src/progreso/linea.rs
index 8b77ca7..34768ba 100644
--- a/crates/tc2/src/progreso/linea.rs
+++ b/crates/tc2/src/progreso/linea.rs
@@ -145,11 +145,12 @@ pub fn con_mas(l: &str, otras: usize) -> String {
 
 #[cfg(test)]
 mod tests {
+    use super::super::calculo::calcular;
     use super::super::calculo::tests::{T0, historico, tarea};
-    use super::super::calculo::{EN_CURSO, calcular};
     use super::super::fichero::tests::ejemplo;
     use super::*;
     use crate::estimacion::{Commits, Historico};
+    use crate::tarea::EN_CURSO;
 
     /// C2: muestras conocidas y 20 min transcurridos dan exactamente la
     /// linea (fase, fases que faltan, ≈mediana, p80, n y nivel).
diff --git a/crates/tc2/src/revision/guardar.rs b/crates/tc2/src/revision/guardar.rs
index 6832246..9c11256 100644
--- a/crates/tc2/src/revision/guardar.rs
+++ b/crates/tc2/src/revision/guardar.rs
@@ -21,9 +21,9 @@ use crate::estado::{
 use crate::hallazgos::InformeTarea;
 use crate::i18n::catalogo::revision as txt;
 use crate::identidad::Quien;
-use crate::tarea::Asignado;
+use crate::tarea::{Asignado, EN_REVISION};
 
-use super::{EN_REVISION, NOMBRE};
+use super::NOMBRE;
 
 /// Nombre de la operacion (en el commit y en la anotacion).
 pub const NOMBRE_OP: &str = "revision-guardar";
diff --git a/crates/tc2/src/revision/mod.rs b/crates/tc2/src/revision/mod.rs
index 4dcb069..4924c3f 100644
--- a/crates/tc2/src/revision/mod.rs
+++ b/crates/tc2/src/revision/mod.rs
@@ -52,11 +52,11 @@ use crate::i18n::Mensaje;
 use crate::i18n::catalogo::revision as txt;
 use crate::plataforma::{ModeloPuertas, Paso, Plataforma, Rol};
 use crate::seleccion;
-use crate::tarea::Tarea;
+use crate::tarea::{EN_REVISION, Tarea};
 use crate::toma;
 
 pub use guardar::GuardarRevision;
-pub use operacion::{AnotacionRevision, EN_REVISION, Revisar, desde_anotacion};
+pub use operacion::{AnotacionRevision, Revisar, desde_anotacion};
 
 /// Nombre de la orden y de la operacion de la rama de estado.
 pub const NOMBRE: &str = "review";
diff --git a/crates/tc2/src/revision/operacion.rs b/crates/tc2/src/revision/operacion.rs
index d51eb0b..4ae6c2d 100644
--- a/crates/tc2/src/revision/operacion.rs
+++ b/crates/tc2/src/revision/operacion.rs
@@ -28,14 +28,11 @@ use crate::estado::{
 use crate::fecha::instante;
 use crate::i18n::catalogo::revision as txt;
 use crate::identidad::Quien;
-use crate::tarea::Asignado;
-use crate::toma::operacion::{EN_CURSO, MODO};
+use crate::tarea::{Asignado, EN_CURSO, EN_REVISION};
+use crate::toma::operacion::MODO;
 
 use super::NOMBRE;
 
-/// Estado en el que queda la tarea revisada.
-pub const EN_REVISION: &str = "en-revision";
-
 /// Lo que la seleccion de revision anota en `roles.revision`.
 #[derive(Debug, Clone, PartialEq, Eq)]
 pub struct AnotacionRevision {
diff --git a/crates/tc2/src/roadmap/generar.rs b/crates/tc2/src/roadmap/generar.rs
index 7c0dd24..92929b9 100644
--- a/crates/tc2/src/roadmap/generar.rs
+++ b/crates/tc2/src/roadmap/generar.rs
@@ -11,10 +11,11 @@ use std::collections::{BTreeMap, BTreeSet};
 use std::fmt::Write as _;
 
 use super::mermaid;
-use crate::grafo::{self, Fase, PLANIFICADA, TERMINADA};
+use crate::grafo::{self, Fase};
 use crate::plataforma::Personas;
 use crate::situacion::{self, Ficha, Quien, Situacion};
 use crate::tarea::Asignado;
+use crate::tarea::{EN_CURSO, EN_DISENO, EN_REVISION, PLANIFICADA, TERMINADA};
 
 /// Tercera linea del fichero: lo generado y su formato.
 pub const MARCA: &str = "<!-- generado por tc2; formato 2; no editar fuera de la zona manual -->";
@@ -99,9 +100,9 @@ impl<'a> Datos<'a> {
         let id = f.nodo.id.as_str();
         match e {
             TERMINADA => ("terminada".to_owned(), "terminada"),
-            "en-diseno" => ("en diseño".to_owned(), "marcha"),
-            "en-curso" => ("en curso".to_owned(), "marcha"),
-            "en-revision" => ("en revisión".to_owned(), "marcha"),
+            EN_DISENO => ("en diseño".to_owned(), "marcha"),
+            EN_CURSO => ("en curso".to_owned(), "marcha"),
+            EN_REVISION => ("en revisión".to_owned(), "marcha"),
             PLANIFICADA if self.listas.contains(id) => ("lista para empezar".to_owned(), "lista"),
             PLANIFICADA => {
                 let faltan: Vec<String> = deps(f)
@@ -187,8 +188,8 @@ pub fn generar(s: &Situacion, zona: &str, personas: &Personas) -> String {
         o.push('\n');
     }
     estado_del_trabajo(&d, &mut o);
-    en_marcha(&d, &mut o, "En curso", &["en-diseno", "en-curso"]);
-    en_marcha(&d, &mut o, "En revisión", &["en-revision"]);
+    en_marcha(&d, &mut o, "En curso", &[EN_DISENO, EN_CURSO]);
+    en_marcha(&d, &mut o, "En revisión", &[EN_REVISION]);
     hitos(&d, &mut o);
     plegadas(&d, &mut o, "Terminadas", false, |f| {
         f.nodo.estado() == Some(TERMINADA)
diff --git a/crates/tc2/src/seleccion/tabla.rs b/crates/tc2/src/seleccion/tabla.rs
index 20fc51e..7b1381c 100644
--- a/crates/tc2/src/seleccion/tabla.rs
+++ b/crates/tc2/src/seleccion/tabla.rs
@@ -6,6 +6,8 @@
 //! vocabulario cerrado de la decision 1 es un error de lectura (el test
 //! `las_tablas_del_adr_se_leen` lo comprueba en cada compilacion de tests).
 
+use crate::carril::Carril;
+
 /// El ADR F1-15 entero.
 pub const ADR: &str =
     include_str!("../../../../docs/adr/F1-15-seleccion-de-skills-agentes-y-modelo.md");
@@ -13,9 +15,6 @@ pub const ADR: &str =
 /// Escala de modelos, de menor a mayor (F1-15 decision 7).
 pub const ESCALA: [&str; 3] = ["haiku", "sonnet", "opus"];
 
-/// Carriles que puede nombrar un atomo `carril=`.
-const CARRILES: [&str; 4] = ["errata", "fix", "funcionalidad", "riesgo-alto"];
-
 /// Dominios cerrados (F1-15 decision 3).
 pub const DOMINIOS: [&str; 2] = ["puertas-seguridad", "rendimiento"];
 
@@ -136,17 +135,12 @@ pub(crate) fn filas(texto: &str, marca: &str) -> Result<Vec<Vec<String>>, String
         .ok_or_else(|| format!("falta la marca {fin}"))?;
     let cuerpo = resto.get(..hasta).unwrap_or_default();
     let mut salida = Vec::new();
-    for l in cuerpo.lines().map(str::trim).filter(|l| l.starts_with('|')) {
-        let celdas: Vec<String> = l
-            .trim_matches('|')
-            .split('|')
-            .map(|c| c.trim().to_owned())
-            .collect();
-        let primera = celdas.first().map(String::as_str).unwrap_or_default();
+    for celdas in cuerpo.lines().filter_map(crate::tabla_md::celdas) {
+        let primera = celdas.first().copied().unwrap_or_default();
         if primera == "Id" || primera.starts_with("---") {
             continue;
         }
-        salida.push(celdas);
+        salida.push(celdas.into_iter().map(str::to_owned).collect());
     }
     if salida.is_empty() {
         return Err(format!("{marca} sin filas"));
@@ -167,7 +161,7 @@ fn atomo_valido(a: &str) -> bool {
     ATOMOS_FIJOS.contains(&a)
         || a.strip_prefix("carril=")
             .or_else(|| a.strip_prefix("carril!="))
-            .is_some_and(|c| CARRILES.contains(&c))
+            .is_some_and(|c| Carril::desde(c).is_some())
         || a.strip_prefix("dominio=")
             .is_some_and(|d| DOMINIOS.contains(&d))
         || numero(a, "roles>=").is_some()
@@ -268,7 +262,7 @@ pub fn modelo(texto: &str) -> Result<Vec<FilaModelo>, String> {
             return Err(format!("fila de tabla-modelo incompleta: {c:?}"));
         };
         let carril = sin_comillas(carril);
-        if !CARRILES.contains(&carril.as_str()) {
+        if Carril::desde(&carril).is_none() {
             return Err(format!("{id}: carril desconocido {carril}"));
         }
         let cx = sin_comillas(cx);
@@ -306,7 +300,7 @@ pub fn modelo(texto: &str) -> Result<Vec<FilaModelo>, String> {
         });
     }
     // Cada combinacion de carril y complejidad, exactamente una fila.
-    for carril in CARRILES {
+    for carril in Carril::TODOS.map(Carril::nombre) {
         for cx in crate::tarea::COMPLEJIDADES {
             let n = v
                 .iter()
@@ -427,6 +421,13 @@ mod tests {
         assert!(con("`a-ojo`", "`lanzador`").is_err());
         assert!(con("`siempre`", "`preguntar-al-modelo`").is_err());
         assert!(con("`carril=otro`", "`lanzador`").is_err());
+        // 4D-63: todo carril de `Carril::TODOS` se acepta, con `=` y `!=`.
+        for c in Carril::TODOS {
+            for op in ["=", "!="] {
+                let atomo = format!("`carril{op}{}`", c.nombre());
+                assert!(con(&atomo, "`lanzador`").is_ok(), "{atomo}");
+            }
+        }
         // Una accion con candidatos exige su atomo.
         assert!(con("`siempre`", "`revisora-del-dominio`").is_err());
         assert!(con("`dominio-con-revisora`", "`revisora-del-dominio`").is_ok());
diff --git a/crates/tc2/src/solape.rs b/crates/tc2/src/solape.rs
index 602ec68..08cd0a1 100644
--- a/crates/tc2/src/solape.rs
+++ b/crates/tc2/src/solape.rs
@@ -26,11 +26,11 @@ use crate::i18n::Mensaje;
 use crate::i18n::catalogo::toma as txt;
 use crate::plataforma::Personas;
 use crate::situacion::{self, Ficha};
-use crate::tarea::{Asignado, Documento};
+use crate::tarea::{Asignado, Documento, EN_CURSO, EN_REVISION};
 
 /// Estados que cuentan para el solape (D2a de TASK-082): las tareas que
 /// alguien esta cambiando o que esperan revision con sus cambios en la rama.
-pub const ESTADOS: [&str; 2] = ["en-curso", "en-revision"];
+pub const ESTADOS: [&str; 2] = [EN_CURSO, EN_REVISION];
 
 /// Una tarea en curso o en revision, como la proyecta [`Ficha::de`] (la
 /// misma lectura de `board`, `status` y `roadmap`).
diff --git a/crates/tc2/src/tabla_md.rs b/crates/tc2/src/tabla_md.rs
new file mode 100644
index 0000000..6f0fd07
--- /dev/null
+++ b/crates/tc2/src/tabla_md.rs
@@ -0,0 +1,62 @@
+//! Tablas Markdown (4D-60): el unico partido de celdas de una fila
+//! `| a | b |` y la lectura de una tabla por su cabecera.
+
+/// Las celdas de `linea`, sin espacios, si empieza (tras los espacios) por
+/// `|`; si no, `None`.
+pub(crate) fn celdas(linea: &str) -> Option<Vec<&str>> {
+    let l = linea.trim();
+    l.starts_with('|')
+        .then(|| l.trim_matches('|').split('|').map(str::trim).collect())
+}
+
+/// Las filas de la primera tabla Markdown de `texto` como mapas cabecera →
+/// celda (como `tabla_md` de la PoC de F1-17: la primera fila es la
+/// cabecera y la segunda, el separador). Sin cabecera y separador, ninguna.
+pub(crate) fn tabla(texto: &str) -> Vec<Vec<(&str, &str)>> {
+    let filas: Vec<Vec<&str>> = texto.lines().filter_map(celdas).collect();
+    let Some(cabecera) = filas.first() else {
+        return Vec::new();
+    };
+    if filas.len() < 2 {
+        return Vec::new();
+    }
+    filas
+        .iter()
+        .skip(2)
+        .map(|f| cabecera.iter().copied().zip(f.iter().copied()).collect())
+        .collect()
+}
+
+/// Celda `clave` de una fila de [`tabla`].
+pub(crate) fn celda<'a>(fila: &[(&str, &'a str)], clave: &str) -> Option<&'a str> {
+    fila.iter().find(|(k, _)| *k == clave).map(|(_, v)| *v)
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    #[test]
+    fn celdas_de_una_fila() {
+        assert_eq!(celdas("texto | a |"), None);
+        assert_eq!(celdas("  |  a | b  |c|  "), Some(vec!["a", "b", "c"]));
+        assert_eq!(celdas("|| 3 |"), Some(vec!["3"]));
+    }
+
+    /// Venia de `estimacion::real` (`fechas_exactas_y_tablas`).
+    #[test]
+    fn tabla_por_cabecera() {
+        let t = tabla("## X\n| a | b |\n|---|---|\n| 1 | 2 |\n|| 3 |\ntexto\n| 4 |\n");
+        assert_eq!(
+            t,
+            vec![
+                vec![("a", "1"), ("b", "2")],
+                vec![("a", "3")],
+                vec![("a", "4")],
+            ]
+        );
+        assert!(tabla("| solo cabecera |\n").is_empty());
+        assert_eq!(celda(&t[0], "b"), Some("2"));
+        assert_eq!(celda(&t[1], "b"), None);
+    }
+}
diff --git a/crates/tc2/src/tablero.rs b/crates/tc2/src/tablero.rs
index 3da589d..94ebf8e 100644
--- a/crates/tc2/src/tablero.rs
+++ b/crates/tc2/src/tablero.rs
@@ -40,13 +40,14 @@ use crate::Salida;
 use crate::contrato::{Informe, Resultado, corto};
 use crate::estado::{self, Fallo, Frescura, Local};
 use crate::git::Git;
-use crate::grafo::{Fase, TERMINADA};
+use crate::grafo::Fase;
 use crate::i18n::catalogo::cli as txt_cli;
 use crate::i18n::catalogo::roadmap as txt_roadmap;
 use crate::i18n::catalogo::tablero as txt;
 use crate::i18n::{Idioma, Mensaje};
 use crate::plataforma::{Personas, PrAbierto};
 use crate::situacion::{self, Ficha, Quien, Situacion};
+use crate::tarea::{ABIERTOS, EN_CURSO, EN_DISENO, EN_REVISION, TERMINADA};
 
 /// Nombre de `board`.
 pub const BOARD: &str = "board";
@@ -107,9 +108,9 @@ impl Tablero {
     /// Los cuatro grupos con su clave de contrato y su titulo.
     pub fn grupos(&self) -> [(&'static str, &'static str, &[Fila]); 4] {
         [
-            ("en-diseno", "En diseño", &self.en_diseno),
-            ("en-curso", "En curso", &self.en_curso),
-            ("en-revision", "En revisión", &self.en_revision),
+            (EN_DISENO, "En diseño", &self.en_diseno),
+            (EN_CURSO, "En curso", &self.en_curso),
+            (EN_REVISION, "En revisión", &self.en_revision),
             ("listas", "Listas para empezar", &self.listas),
         ]
     }
@@ -149,9 +150,9 @@ pub fn tablero(s: &Situacion, personas: &Personas, commit: &str) -> Tablero {
     for id in &s.en_marcha {
         let estado = fichas.get(id.as_str()).and_then(|f| f.nodo.estado());
         let grupo = match estado {
-            Some("en-diseno") => &mut t.en_diseno,
-            Some("en-curso") => &mut t.en_curso,
-            Some("en-revision") => &mut t.en_revision,
+            Some(EN_DISENO) => &mut t.en_diseno,
+            Some(EN_CURSO) => &mut t.en_curso,
+            Some(EN_REVISION) => &mut t.en_revision,
             _ => continue,
         };
         grupo.extend(fila(id));
@@ -235,11 +236,7 @@ fn ya_no_tuyas(
         let Some(f) = s.fichas.iter().find(|f| f.nodo.id == id) else {
             continue;
         };
-        if !f
-            .nodo
-            .estado()
-            .is_some_and(|e| crate::ciclo::operacion::ABIERTAS.contains(&e))
-        {
+        if !f.nodo.estado().is_some_and(|e| ABIERTOS.contains(&e)) {
             continue;
         }
         let mia = f
@@ -1051,7 +1048,8 @@ mod tests {
             t.rama = Some(rama.to_owned());
             Ficha::de(&Documento::Formato2(t, Cuerpo::leer(cuerpo)))
         };
-        let vieja = "## Transiciones\n| 2026-11-01T10:20:30Z | start |\n";
+        let vieja =
+            "## Transiciones\n| fecha | fase |\n|---|---|\n| 2026-11-01T10:20:30Z | start |\n";
         let s = Situacion {
             fichas: vec![
                 ficha("TASK-002", "feature/b", vieja),
diff --git a/crates/tc2/src/tarea/cuerpo.rs b/crates/tc2/src/tarea/cuerpo.rs
index 38c93bc..89960df 100644
--- a/crates/tc2/src/tarea/cuerpo.rs
+++ b/crates/tc2/src/tarea/cuerpo.rs
@@ -1,6 +1,8 @@
 //! Cuerpo Markdown de `tarea.md` por secciones (ADR F1-9, punto 4): se
 //! reconocen por su titulo, no por su posicion, y se conservan byte a byte.
 
+use crate::tabla_md::{celda, tabla};
+
 /// Cuerpo de la plantilla de una tarea recien creada (F1-9, punto 6).
 const PLANTILLA: &str = "## Objetivo
 
@@ -218,19 +220,31 @@ impl Cuerpo {
 }
 
 impl Cuerpo {
+    /// Las filas de `## Transiciones` en el orden del fichero (4D-59: el
+    /// unico lector), por su cabecera y con la fecha estricta de
+    /// [`crate::fecha::segundos_de`]. Sin seccion o sin cabecera y
+    /// separador, ninguna.
+    pub fn transiciones(&self) -> Vec<FilaTransicion<'_>> {
+        let texto = self.seccion(TRANSICIONES).map_or("", |s| s.texto.as_str());
+        tabla(texto)
+            .iter()
+            .map(|f| FilaTransicion {
+                fecha: celda(f, "fecha").and_then(crate::fecha::segundos_de),
+                fase: celda(f, "fase").unwrap_or_default(),
+                modo: celda(f, "modo").unwrap_or_default(),
+            })
+            .collect()
+    }
+
     /// Si la tarea esta en pausa (D1 de TASK-034): de las filas de
     /// `## Transiciones` con fase [`PAUSA`] o [`REANUDAR`], la ultima es
     /// `pausa`. Sin ninguna de las dos, no. La pausa no es un estado (F1-9
     /// cierra la lista): son estas filas, las que F1-17 descuenta.
     pub fn en_pausa(&self) -> bool {
-        let Some(s) = self.seccion(TRANSICIONES) else {
-            return false;
-        };
-        s.texto
-            .lines()
+        self.transiciones()
+            .iter()
             .rev()
-            .filter_map(|l| l.trim().strip_prefix('|')?.split('|').nth(1))
-            .map(str::trim)
+            .map(|f| f.fase)
             .find(|fase| *fase == PAUSA || *fase == REANUDAR)
             == Some(PAUSA)
     }
@@ -238,19 +252,28 @@ impl Cuerpo {
     /// Instante, en segundos desde 1970 (UTC), de la ultima fila de
     /// `## Transiciones` cuya fecha se entiende (F3-10, D2a: la actividad de
     /// la tarea; cuentan tambien `pausa` y `reanudar`). Sin seccion o sin
-    /// ninguna fila fechada, `None`. La cabecera y el separador no son
-    /// fechas y se saltan.
+    /// ninguna fila fechada, `None`.
     pub fn ultima_fecha(&self) -> Option<u64> {
-        let s = self.seccion(TRANSICIONES)?;
-        s.texto
-            .lines()
+        self.transiciones()
+            .iter()
             .rev()
-            .filter_map(|l| l.trim().strip_prefix('|')?.split('|').next())
-            .find_map(|fecha| crate::fecha::ms_de_iso(fecha.trim()))
-            .and_then(|ms| u64::try_from(ms / 1000).ok())
+            .find_map(|f| f.fecha)
+            .and_then(|s| u64::try_from(s).ok())
     }
 }
 
+/// Una fila de `## Transiciones` leida ([`Cuerpo::transiciones`]).
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+pub struct FilaTransicion<'a> {
+    /// Instante en segundos desde 1970 (UTC); `None` si la fecha no tiene
+    /// la forma exacta `AAAA-MM-DDTHH:MM:SSZ`.
+    pub fecha: Option<i64>,
+    /// Fase (`start`, `review`, `pausa`...); vacia sin la columna.
+    pub fase: &'a str,
+    /// Modo (`manual`, `automatico`...); vacio sin la columna.
+    pub modo: &'a str,
+}
+
 /// Fase de la fila que pone una tarea en pausa (`tc2 pausa`).
 pub const PAUSA: &str = "pausa";
 
@@ -470,6 +493,38 @@ mod tests {
         assert_eq!(Cuerpo::leer("").ultima_fecha(), None);
     }
 
+    /// 4D-59: las cuatro lecturas de `## Transiciones` van por la cabecera
+    /// (columnas en otro orden) y con la fecha estricta (una fila
+    /// `2026-11-20` no tiene fecha: `ultima_fecha` la salta y `eventos` la
+    /// cuenta como mala, pero su fase cuenta para `en_pausa`).
+    #[test]
+    fn transiciones_por_cabecera_y_fecha_estricta() {
+        let c = Cuerpo::leer(
+            "## Transiciones\n\n| modo | fecha | fase |\n|---|---|---|\n| automatico | 2026-11-17T10:00:00Z | plan |\n| manual | 2026-11-17T10:00:01Z | start |\n| manual | 2026-11-20 | pausa |\n",
+        );
+        let filas = c.transiciones();
+        assert_eq!(
+            filas
+                .iter()
+                .map(|f| (f.fecha, f.fase, f.modo))
+                .collect::<Vec<_>>(),
+            [
+                (Some(1_794_909_600), "plan", "automatico"),
+                (Some(1_794_909_601), "start", "manual"),
+                (None, PAUSA, "manual"),
+            ]
+        );
+        assert_eq!(c.ultima_fecha(), Some(1_794_909_601));
+        assert!(c.en_pausa());
+        assert_eq!(
+            crate::plan::operacion::modo_congelado(&c).as_deref(),
+            Some("automatico")
+        );
+        let ev = crate::estimacion::eventos(&c, Vec::new());
+        assert_eq!(ev.filas_malas, 1);
+        assert_eq!(ev.transiciones.len(), 2);
+    }
+
     #[test]
     fn cercas_como_commonmark() {
         let titulos = |t: &str| -> Vec<String> {
diff --git a/crates/tc2/src/tarea/mod.rs b/crates/tc2/src/tarea/mod.rs
index ce6427b..2ec85d1 100644
--- a/crates/tc2/src/tarea/mod.rs
+++ b/crates/tc2/src/tarea/mod.rs
@@ -17,9 +17,10 @@ pub(crate) mod yaml;
 
 use std::fmt;
 
-pub use cuerpo::{Cuerpo, PAUSA, REANUDAR, Seccion, Transicion};
+pub use cuerpo::{Cuerpo, FilaTransicion, PAUSA, REANUDAR, Seccion, Transicion};
 pub use modelo::{
-    Asignado, COMPLEJIDADES, ESTADOS, Heredado, LOGIN_MAX, REGLAS, Rol, Roles, TIPOS, Tarea,
+    ABIERTOS, Asignado, CERRADOS, COMPLEJIDADES, DESCARTADA, EN_CURSO, EN_DISENO, EN_REVISION,
+    ESTADOS, Heredado, LOGIN_MAX, PLANIFICADA, REGLAS, Rol, Roles, TERMINADA, TIPOS, Tarea,
     TareaV1, id_de_carpeta, id_valido, login_valido, titulo_valido,
 };
 
diff --git a/crates/tc2/src/tarea/modelo.rs b/crates/tc2/src/tarea/modelo.rs
index ad6b377..e9e669e 100644
--- a/crates/tc2/src/tarea/modelo.rs
+++ b/crates/tc2/src/tarea/modelo.rs
@@ -13,23 +13,33 @@ use super::yaml::{self, Partes};
 pub const TIPOS: [&str; 4] = ["feature", "fix", "hotfix", "release"];
 /// Valores de `complejidad` (los de la 0.16).
 pub const COMPLEJIDADES: [&str; 5] = ["trivial", "simple", "media", "alta", "critica"];
+/// Estado de una tarea dada de alta y sin empezar.
+pub const PLANIFICADA: &str = "planificada";
+/// Estado de una tarea en la fase de diseno (`plan`).
+pub const EN_DISENO: &str = "en-diseno";
+/// Estado de una tarea en la fase de implementacion (`start`).
+pub const EN_CURSO: &str = "en-curso";
+/// Estado de una tarea en la fase de rondas (`review`).
+pub const EN_REVISION: &str = "en-revision";
+/// Estado de una tarea cerrada con su trabajo integrado (`finish`).
+pub const TERMINADA: &str = "terminada";
+/// Estado de una tarea cerrada sin integrar (`descartar`).
+pub const DESCARTADA: &str = "descartada";
 /// Valores de `estado` del formato 2 (F1-9: gana `descartada`).
 pub const ESTADOS: [&str; 6] = [
-    "planificada",
-    "en-diseno",
-    "en-curso",
-    "en-revision",
-    "terminada",
-    "descartada",
+    PLANIFICADA,
+    EN_DISENO,
+    EN_CURSO,
+    EN_REVISION,
+    TERMINADA,
+    DESCARTADA,
 ];
 /// Valores de `estado` del formato 1 (0.16).
-const ESTADOS_V1: [&str; 5] = [
-    "planificada",
-    "en-diseno",
-    "en-curso",
-    "en-revision",
-    "terminada",
-];
+const ESTADOS_V1: [&str; 5] = [PLANIFICADA, EN_DISENO, EN_CURSO, EN_REVISION, TERMINADA];
+/// Estados en los que una tarea esta abierta.
+pub const ABIERTOS: [&str; 4] = [PLANIFICADA, EN_DISENO, EN_CURSO, EN_REVISION];
+/// Estados en los que una tarea esta cerrada.
+pub const CERRADOS: [&str; 2] = [TERMINADA, DESCARTADA];
 /// Valores de la regla de seleccion de skill (0.16; el contenido es de F1-15).
 pub const REGLAS: [&str; 3] = ["solape", "prioridad", "llm"];
 
@@ -537,7 +547,7 @@ impl Tarea {
             etiquetas: Vec::new(),
             complejidad: None,
             carril: None,
-            estado: "planificada".to_owned(),
+            estado: PLANIFICADA.to_owned(),
             motivo: None,
             plan_aprobado: false,
             // La pone el alta (F2-4b) derivada del ID y del titulo.
@@ -616,7 +626,7 @@ impl Tarea {
         }
         let estado = uno_de("estado", exigir("estado", c.estado)?, &ESTADOS)?;
         let motivo = texto_opcional("motivo", c.motivo)?;
-        if estado == "descartada" && motivo.as_deref().is_none_or(|m| m.trim().is_empty()) {
+        if estado == DESCARTADA && motivo.as_deref().is_none_or(|m| m.trim().is_empty()) {
             return Err(ErrorTarea::en(
                 "motivo",
                 "obligatorio con `estado: descartada`",
@@ -954,7 +964,19 @@ impl TareaV1 {
 
 #[cfg(test)]
 mod tests {
-    use super::id_de_carpeta;
+    use super::{ABIERTOS, CERRADOS, ESTADOS, ESTADOS_V1, id_de_carpeta};
+
+    /// 4D-62 (venia de `alta`): `ABIERTOS` y `CERRADOS` parten `ESTADOS` en
+    /// dos, sin solaparse, y el formato 1 es el 2 sin `descartada`. Si el
+    /// modelo gana o renombra un estado, este test obliga a decidir si esta
+    /// abierto.
+    #[test]
+    fn estados_salen_de_sus_constantes() {
+        let unidos: Vec<&str> = ABIERTOS.iter().chain(&CERRADOS).copied().collect();
+        assert_eq!(unidos, ESTADOS);
+        assert_eq!(CERRADOS, ["terminada", "descartada"]);
+        assert_eq!(ESTADOS_V1, ESTADOS[..5]);
+    }
 
     /// TASK-151 (4D-01): la carpeta de una tarea sigue la regla del `id:`,
     /// con el prefijo sin mayusculas. Las de menos de tres cifras (`TASK-1`,
diff --git a/crates/tc2/src/toma/operacion.rs b/crates/tc2/src/toma/operacion.rs
index 591e25c..0399001 100644
--- a/crates/tc2/src/toma/operacion.rs
+++ b/crates/tc2/src/toma/operacion.rs
@@ -33,19 +33,17 @@ use crate::grafo::{Nodo, dependencia_cumplida};
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::toma as txt;
 use crate::identidad::Quien;
-use crate::tarea::Asignado;
+use crate::tarea::{Asignado, EN_CURSO, EN_DISENO, EN_REVISION, PLANIFICADA};
 
 use super::NOMBRE;
 
 /// Estados en los que la tarea de quien la toma ya esta empezada: `start`
 /// la reanuda sin escribir estado (F1-3, decision 2, caso c).
-pub const EMPEZADA: [&str; 2] = ["en-curso", "en-revision"];
+pub const EMPEZADA: [&str; 2] = [EN_CURSO, EN_REVISION];
 
-/// Estados desde los que `start` empieza una tarea (D1 de TASK-033).
-pub const EMPEZABLES: [&str; 2] = ["planificada", "en-diseno"];
-
-/// Estado en el que queda la tarea tomada.
-pub const EN_CURSO: &str = "en-curso";
+/// Estados desde los que `start` empieza una tarea (D1 de TASK-033); queda
+/// en [`EN_CURSO`].
+pub const EMPEZABLES: [&str; 2] = [PLANIFICADA, EN_DISENO];
 
 /// Modo de la fila de transicion: la 2.0 aun no congela el modo en la
 /// tarea (F1-10 lo hara en `plan`); hasta entonces, `manual`.
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-162/tarea.md                                                     |  47 ---------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-162/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-162/planificacion/plan-final.md                 |   0
 tareas/02-en-curso/TASK-162/tarea.md                                                      | 180 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 180 insertions(+), 47 deletions(-)
````

## Tests del diff (2 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/comun/mod.rs" ":(literal)crates/tc2/tests/estimacion.rs"
````

````
crates/tc2/tests/comun/mod.rs  | 2 +-
 crates/tc2/tests/estimacion.rs | 4 ++--
 2 files changed, 3 insertions(+), 3 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `instantes` (crates/tc2/src/estimacion/real.rs:57) ~ `instante` (crates/distribucion/src/fecha.rs:16)
- `segundos_de` (crates/tc2/src/fecha.rs:20) ~ `segundos_de` (crates/tc2/src/estimacion/real.rs:113)
- `celdas` (crates/tc2/src/tabla_md.rs:6) ~ `celda` (crates/tc2/src/estimacion/real.rs:158), `celda` (crates/tc2/src/roadmap/generar.rs:158), `celdas` (crates/tc2/src/hallazgos/mod.rs:1176) y 1 mas
- `tabla` (crates/tc2/src/tabla_md.rs:15) ~ `tabla` (crates/tc2/src/config/claves.rs:382), `tabla` (crates/tc2/src/estimacion/real.rs:132)
- `celda` (crates/tc2/src/tabla_md.rs:31) ~ `celda` (crates/tc2/src/estimacion/real.rs:158), `celda` (crates/tc2/src/roadmap/generar.rs:158), `celdas` (crates/tc2/src/hallazgos/mod.rs:1176) y 1 mas
- `transiciones` (crates/tc2/src/tarea/cuerpo.rs:227) ~ `transicion` (crates/tc2/src/lib.rs:515), `Transicion` (crates/tc2/src/tarea/cuerpo.rs:283)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `celda` (crates/tc2/src/tabla_md.rs:31) ~ `celdas` (crates/tc2/src/tabla_md.rs:6)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `segundos_de` (crates/tc2/src/fecha.rs:20) ~ `segundos_de` (crates/tc2/src/estimacion/real.rs:113): 91 %

