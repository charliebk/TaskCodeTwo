# Peticion de revision — TASK-088 (ronda 1)

- Tarea: TASK-088 — F4-9 Progreso del lote en el terminal
- Rama revisada: feature/task-088-f4-9-progreso-del-lote-en-el-terminal
- Rama base: develop
- Commit revisado (HEAD): 84e93d490ef3a6f0cf99f447ffbeb890ac9d22e0
- Fecha: 2026-12-01
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-088 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-088/tarea.md
- tareas/03-en-revision/TASK-088/planificacion/
- crates/tc2/src/estimacion/estimar.rs
- crates/tc2/src/estimacion/mod.rs
- crates/tc2/src/lote/mod.rs
- crates/tc2/src/progreso/fichero.rs
- crates/tc2/src/progreso/linea.rs
- crates/tc2/src/progreso/lote.rs
- crates/tc2/src/progreso/mod.rs
- crates/tc2/tests/lote.rs

## Commits a revisar (git log develop..HEAD)

````
84e93d49 docs(TASK-088): autorrevision
f6e153ce feat(TASK-088): progreso del lote en la status line y en status --seguir
43ad1398 chore(TASK-088): tarea en curso
````

## Diff de tu dominio (8 fichero(s) de 9; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/estimacion/estimar.rs b/crates/tc2/src/estimacion/estimar.rs
index 8d6aa16d..e0b7defd 100644
--- a/crates/tc2/src/estimacion/estimar.rs
+++ b/crates/tc2/src/estimacion/estimar.rs
@@ -47,7 +47,7 @@ pub struct Objetivo {
 }
 
 /// Mediana y p80, en minutos.
-#[derive(Debug, Clone, Copy, PartialEq)]
+#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
 pub struct Rango {
     /// Mediana.
     pub mediana: f64,
@@ -298,6 +298,45 @@ pub fn restante(parecidas: &[&Muestra], fase: Fase, transcurrido: f64) -> Option
     })
 }
 
+/// Vueltas de [`suma_remuestreada`] (las `REMUESTREOS` de `poc-f1-17.py`).
+pub const VUELTAS: usize = 4000;
+
+/// Aviso de la hora de fin de un lote: el p80 de la suma remuestreada no
+/// cubre el 80 % (46,2 % en ToolsaWeb, PoC F de F1-17).
+pub const P80_CORTO: &str = "p80 corto";
+
+/// Semilla fija de [`suma_remuestreada`]: la misma entrada da siempre la
+/// misma salida.
+const SEMILLA: u64 = 0x9e37_79b9_7f4a_7c15;
+
+/// `suma_remuestreada(listas, vueltas)`: mediana y p80 de la suma de un
+/// valor tomado al azar de cada lista, repetida `vueltas` veces (punto 8 de
+/// F1-17: la hora de fin de un lote, nunca la suma de medianas). Las listas
+/// vacias no cuentan. Pura y determinista: xorshift64 con semilla fija, sin
+/// dependencias. Sin ninguna lista con valores o sin vueltas, `None`.
+pub fn suma_remuestreada(listas: &[Vec<f64>], vueltas: usize) -> Option<Rango> {
+    let llenas: Vec<&Vec<f64>> = listas.iter().filter(|l| !l.is_empty()).collect();
+    if llenas.is_empty() || vueltas == 0 {
+        return None;
+    }
+    let mut x = SEMILLA;
+    let mut azar = |n: usize| {
+        x ^= x << 13;
+        x ^= x >> 7;
+        x ^= x << 17;
+        (x % n as u64) as usize
+    };
+    let sumas: Vec<f64> = (0..vueltas)
+        .map(|_| {
+            llenas
+                .iter()
+                .map(|l| l.get(azar(l.len())).copied().unwrap_or_default())
+                .sum()
+        })
+        .collect();
+    rango(&sumas)
+}
+
 /// Error de una fase (o del total): estimado (la mediana guardada) frente a
 /// real.
 #[derive(Debug, Clone, Copy, PartialEq)]
@@ -508,6 +547,35 @@ mod tests {
         assert_eq!(restante(&[], Fase::Rondas, 0.0), None);
     }
 
+    /// T2 de TASK-088: la suma remuestreada es determinista; con listas
+    /// constantes da la suma exacta; con cinco `[0, 0, 100]` su mediana pasa
+    /// de 0 aunque la suma de medianas sea 0 (no es la suma de medianas).
+    #[test]
+    fn t2_suma_remuestreada_determinista_y_no_suma_de_medianas() {
+        let listas = vec![vec![10.0, 20.0, 30.0], vec![5.0, 50.0]];
+        assert_eq!(
+            suma_remuestreada(&listas, VUELTAS),
+            suma_remuestreada(&listas, VUELTAS)
+        );
+        let constantes = vec![vec![10.0; 3], vec![20.0], Vec::new(), vec![5.0; 2]];
+        assert_eq!(
+            suma_remuestreada(&constantes, 50),
+            Some(Rango {
+                mediana: 35.0,
+                p80: 35.0
+            })
+        );
+        let cinco = vec![vec![0.0, 0.0, 100.0]; 5];
+        let medianas: f64 = cinco.iter().filter_map(|l| mediana(l)).sum();
+        assert_eq!(medianas, 0.0);
+        let r = suma_remuestreada(&cinco, VUELTAS).unwrap_or_else(|| unreachable!());
+        assert!(r.mediana > 0.0, "{r:?}");
+        assert!(r.p80 >= r.mediana && r.p80 <= 500.0, "{r:?}");
+        assert_eq!(suma_remuestreada(&[], VUELTAS), None);
+        assert_eq!(suma_remuestreada(&[Vec::new()], VUELTAS), None);
+        assert_eq!(suma_remuestreada(&cinco, 0), None);
+    }
+
     /// C6: [30, 52] guardado frente a 75 de real: 45 min, 0,60 y 0,40.
     #[test]
     fn c6_error_absoluto_relativo_y_razon() {
diff --git a/crates/tc2/src/estimacion/mod.rs b/crates/tc2/src/estimacion/mod.rs
index 01685aea..3354e177 100644
--- a/crates/tc2/src/estimacion/mod.rs
+++ b/crates/tc2/src/estimacion/mod.rs
@@ -31,8 +31,9 @@ use crate::i18n::catalogo::estimacion as txt;
 use crate::tarea::{CERRADOS, Cuerpo, Documento, Tarea};
 
 pub use estimar::{
-    ErrorFase, Estimacion, Fase, N_MIN, NIVELES, Objetivo, P80, PorFase, Rango, Restante,
-    SIN_DATOS, cuantil, error, estimar, mediana, parecidas, restante,
+    ErrorFase, Estimacion, Fase, N_MIN, NIVELES, Objetivo, P80, P80_CORTO, PorFase, Rango,
+    Restante, SIN_DATOS, VUELTAS, cuantil, error, estimar, mediana, parecidas, restante,
+    suma_remuestreada,
 };
 pub use forma::minutos;
 pub use historico::{Commits, Historico, Muestra, criterios, historico};
@@ -49,6 +50,19 @@ pub fn commits_de(g: &Git, dir: &Path) -> Commits {
     de_historia(git::historia(g, dir, NOMBRE))
 }
 
+/// El historico de las tareas de `estado` y los commits de `develop` del
+/// repo de `dir` (todos los `tarea.md` y un `git log`: O(N)). Si los
+/// `tarea.md` no se leen, no se lanza el `git log`.
+pub fn historico_de(
+    g: &Git,
+    dir: &Path,
+    estado: &dyn Estado,
+) -> Result<(Historico, Commits), Fallo> {
+    let leidas = estado::tareas(estado, &estado.rutas())?;
+    let commits = commits_de(g, dir);
+    Ok((historico(&leidas, &commits), commits))
+}
+
 /// Los commits de lo que dio [`git::historia`]: si fallo, [`Commits::sin_log`].
 fn de_historia(h: Result<String, Informe>) -> Commits {
     h.map_or_else(|_| Commits::sin_log(), |t| Commits::de_log(&t))
@@ -247,9 +261,7 @@ fn leer(e: &Entorno<'_>, id: &str) -> Result<(Tarea, Cuerpo, Historico, Commits)
     let vista = estado::leer(e.git, e.dir).map_err(|i| i.renombrado(NOMBRE))?;
     let rechazo = |f: Fallo| con_id_si_rechazada(f.informe(NOMBRE), id);
     let (t, c) = estado::tarea_de(&vista, id).map_err(rechazo)?;
-    let leidas = estado::tareas(&vista, &vista.rutas()).map_err(rechazo)?;
-    let commits = commits_de(e.git, e.dir);
-    let h = historico(&leidas, &commits);
+    let (h, commits) = historico_de(e.git, e.dir, &vista).map_err(rechazo)?;
     Ok((t, c, h, commits))
 }
 
diff --git a/crates/tc2/src/lote/mod.rs b/crates/tc2/src/lote/mod.rs
index 613c8dde..876d3545 100644
--- a/crates/tc2/src/lote/mod.rs
+++ b/crates/tc2/src/lote/mod.rs
@@ -26,8 +26,15 @@
 //! Antes de cualquier paso, [`primer_padre::integradas`] (D3a de F1-16): un
 //! commit ajeno en `lote/<nombre>` para el lote y el PR final no se abre.
 //!
+//! Progreso (F4-9): tras `crear-rama-lote`, `reservar` e `integrar`
+//! correctos (cuando cambian los recuentos) se escribe
+//! `progreso/lote-<nombre>.json` ([`crate::progreso::lote`]), que la status
+//! line y `status --seguir` pintan; en `final`, `fin` y cualquier `parar` se
+//! borra. Si no se puede, la linea lleva `progreso=no-escrito` y el paso
+//! sigue.
+//!
 //! Linea: `lote <resultado> nombre= etapa= accion= [tarea=] [motivo=] [pr=]
-//! [orden=] [fuera=]` y, en `etapa=tarea`, las claves de `auto`.
+//! [orden=] [fuera=] [progreso=]` y, en `etapa=tarea`, las claves de `auto`.
 
 pub mod diario;
 pub mod paso;
@@ -45,7 +52,7 @@ use crate::i18n::Mensaje;
 use crate::i18n::catalogo::lote as txt;
 use crate::plataforma::Rol;
 use crate::revision;
-use crate::tarea::{PREFIJO_LOTE, Tarea};
+use crate::tarea::{Cuerpo, PREFIJO_LOTE, Tarea};
 
 use diario::{Anotar, Diario, Evento, Lanzar};
 use paso::{Hechos, Paso, TrasAuto};
@@ -54,7 +61,7 @@ use paso::{Hechos, Paso, TrasAuto};
 pub const NOMBRE: &str = "lote";
 
 /// Tareas de un lote como mucho.
-const MAX_TAREAS: usize = 100;
+pub(crate) const MAX_TAREAS: usize = 100;
 
 /// Lo que pide la orden: el nombre del lote y sus tareas, en el orden dado.
 #[derive(Debug, Clone, PartialEq, Eq)]
@@ -157,8 +164,14 @@ pub fn orden(args: &[String], e: &revision::Entorno<'_>) -> Informe {
 
 /// Un paso del lote `p` en el repo de `e`.
 pub fn lote_en(e: &revision::Entorno<'_>, p: &Pedido) -> Informe {
-    let i = match Lote::nuevo(e, p).and_then(|l| l.paso()) {
-        Ok(i) | Err(i) => i,
+    let i = match Lote::nuevo(e, p) {
+        Ok(l) => {
+            let i = match l.paso() {
+                Ok(i) | Err(i) => i,
+            };
+            l.con_progreso(i)
+        }
+        Err(i) => i,
     };
     como_orden(i, NOMBRE, "nombre", &p.nombre)
 }
@@ -177,9 +190,12 @@ struct Lote<'a> {
     principal: std::path::PathBuf,
     /// `lote/<nombre>`.
     rama: String,
-    tareas: Vec<Tarea>,
+    /// Las tareas pedidas con su cuerpo (la estimacion del progreso).
+    tareas: Vec<(Tarea, Cuerpo)>,
     plan: planificar::Plan,
     diario: Option<Diario>,
+    /// El estado leido al empezar (el historico del progreso).
+    vista: estado::Vista<'a>,
 }
 
 impl<'a> Lote<'a> {
@@ -193,11 +209,11 @@ impl<'a> Lote<'a> {
         let tareas = p
             .ids
             .iter()
-            .map(|id| estado::tarea_de(&vista, id).map(|(t, _)| t))
+            .map(|id| estado::tarea_de(&vista, id))
             .collect::<Result<Vec<_>, Fallo>>()
             .map_err(|f| f.informe(NOMBRE))?;
         let mut externas: BTreeMap<String, Option<String>> = BTreeMap::new();
-        for d in tareas.iter().flat_map(|t| &t.dependencias) {
+        for d in tareas.iter().flat_map(|(t, _)| &t.dependencias) {
             if p.ids.contains(d) || externas.contains_key(d) {
                 continue;
             }
@@ -216,7 +232,7 @@ impl<'a> Lote<'a> {
             externas.insert(d.clone(), e);
         }
         let rama = format!("{PREFIJO_LOTE}{}", p.nombre);
-        let refs: Vec<&Tarea> = tareas.iter().collect();
+        let refs: Vec<&Tarea> = tareas.iter().map(|(t, _)| t).collect();
         let plan = planificar::planificar(&rama, &refs, &externas, &config);
         let diario = diario::leer(&vista, &p.nombre).map_err(|f| f.informe(NOMBRE))?;
         Ok(Self {
@@ -227,6 +243,7 @@ impl<'a> Lote<'a> {
             tareas,
             plan,
             diario,
+            vista,
         })
     }
 
@@ -290,8 +307,8 @@ impl<'a> Lote<'a> {
         let reservadas: Vec<String> = self
             .tareas
             .iter()
-            .filter(|t| t.base.as_deref() == Some(self.rama.as_str()))
-            .map(|t| t.id.clone())
+            .filter(|(t, _)| t.base.as_deref() == Some(self.rama.as_str()))
+            .map(|(t, _)| t.id.clone())
             .collect();
         let h = Hechos {
             rama_creada,
@@ -314,6 +331,70 @@ impl<'a> Lote<'a> {
         }
     }
 
+    /// El progreso del lote tras la linea `i` de este paso (F4-9): se
+    /// escribe si el paso cambio los recuentos (`crear-rama-lote`,
+    /// `reservar` o `integrar` correctos) y se borra en `final`, `fin` y
+    /// cualquier `parar`; si no se puede, `progreso=no-escrito`.
+    fn con_progreso(&self, i: Informe) -> Informe {
+        let b = self.e.base;
+        let etapa = i.valor("etapa").unwrap_or_default().to_owned();
+        let ok = i.resultado == Resultado::Ok;
+        let hecho = match etapa.as_str() {
+            "crear-rama-lote" | "reservar" | "integrar" if ok => {
+                let recien = (etapa == "integrar").then(|| i.valor("tarea")).flatten();
+                self.escribir_progreso(recien)
+            }
+            "parar" | "final" | "fin" => {
+                crate::progreso::quitar_lote(b.git, b.dir, &self.p.nombre).is_ok()
+            }
+            _ => true,
+        };
+        if hecho {
+            i
+        } else {
+            i.con(crate::progreso::CLAVE, crate::progreso::NO_ESCRITO)
+        }
+    }
+
+    /// Calcula y escribe el progreso del lote con las integradas del diario
+    /// y `recien` (la que se acaba de integrar). `false` si no se pudo.
+    fn escribir_progreso(&self, recien: Option<&str>) -> bool {
+        let b = self.e.base;
+        let mut integradas: Vec<String> = self
+            .diario
+            .as_ref()
+            .map(|d| {
+                d.integradas()
+                    .iter()
+                    .map(|(id, _)| (*id).to_owned())
+                    .collect()
+            })
+            .unwrap_or_default();
+        if let Some(id) = recien.filter(|id| !integradas.iter().any(|x| x == id)) {
+            integradas.push(id.to_owned());
+        }
+        let Ok((h, _)) = crate::estimacion::historico_de(b.git, &self.principal, &self.vista)
+        else {
+            return false;
+        };
+        let hechos = Hechos {
+            rama_creada: true,
+            orden: &self.plan.orden,
+            integradas: &integradas,
+            reservadas: &[],
+            pr_final: None,
+        };
+        let p = crate::progreso::lote::calcular(
+            &self.p.nombre,
+            &hechos,
+            &self.plan.fuera,
+            &self.tareas,
+            &h,
+            b.ahora,
+        );
+        crate::progreso::escribir_lote_en(b.git, b.dir, &p).is_ok()
+    }
+
     /// Escribe `op` por el punto unico de escritura; `ok` o `sin-cambios`.
     fn escribir(&self, op: &dyn estado::Operacion) -> Result<(), Informe> {
         let b = self.e.base;
@@ -417,8 +498,8 @@ impl<'a> Lote<'a> {
         let rama = self
             .tareas
             .iter()
-            .find(|t| t.id == id)
-            .and_then(|t| t.rama.clone())
+            .find(|(t, _)| t.id == id)
+            .and_then(|(t, _)| t.rama.clone())
             .unwrap_or_default();
         let remota = git::commit_de(b.git, &self.principal, NOMBRE, &git::en_origin(&rama))?;
         if remota.as_deref() != Some(sha) {
diff --git a/crates/tc2/src/progreso/fichero.rs b/crates/tc2/src/progreso/fichero.rs
index 9715857f..afa851da 100644
--- a/crates/tc2/src/progreso/fichero.rs
+++ b/crates/tc2/src/progreso/fichero.rs
@@ -7,7 +7,8 @@
 //! ultimo evento, el nivel, `n` y la tabla de lo que falta de 0 a
 //! [`TOPE_MIN`] minutos cada [`PASO_MIN`] (sacada de
 //! [`crate::estimacion::restante`]). Su tamano no depende del numero de
-//! tareas. Lleva `version` para poder anadir el lote (F4-9).
+//! tareas. Lleva `version`; el lote (F4-9) va en un fichero aparte
+//! ([`super::lote`]).
 //!
 //! Lo que se lee es texto no confiable (otro proceso o una persona puede
 //! tocarlo): se valida al leer y se sanea al pintar.
diff --git a/crates/tc2/src/progreso/linea.rs b/crates/tc2/src/progreso/linea.rs
index 34768ba1..6a7558ba 100644
--- a/crates/tc2/src/progreso/linea.rs
+++ b/crates/tc2/src/progreso/linea.rs
@@ -13,7 +13,7 @@
 //! worktree), cada hueco con el tope de 45 min de F1-17. Pausada, el reloj
 //! no corre. Todo lo que viene del fichero se sanea (F1-17, punto 8).
 
-use super::fichero::{PASO_MIN, Progreso, TOPE_MIN};
+use super::fichero::{PASO_MIN, Progreso, Punto, TOPE_MIN};
 use crate::estimacion::{UMBRAL_MIN, minutos};
 use crate::tablero::sanear;
 
@@ -21,7 +21,7 @@ use crate::tablero::sanear;
 pub const SIN_TAREA: &str = "tc2 · sin tarea en curso";
 
 /// Separador de las partes de la linea.
-const SEP: &str = " · ";
+pub(crate) const SEP: &str = " · ";
 
 /// Longitud maxima del nivel en la linea.
 const MAX_NIVEL: usize = 40;
@@ -63,15 +63,21 @@ pub const SATURADA: &str = "estimacion saturada: mas de 480 min en la fase";
 /// ([`TOPE_MIN`]), el dato es el de ese punto y la linea lo avisa: la tabla
 /// no se alarga porque una fase de mas de 8 h activas ya no se parece a sus
 /// parecidas y el fichero creceria sin aportar nada.
-fn lo_que_falta(p: &Progreso, t: f64) -> String {
+/// El punto de la tabla de `p` para `t` minutos transcurridos (el del
+/// tramo en que cae; pasado [`TOPE_MIN`], el ultimo); `None` sin tabla.
+pub fn punto(p: &Progreso, t: f64) -> Option<&Punto> {
     let i = ((t / PASO_MIN as f64).floor().max(0.0) as usize).min(p.tabla.len().saturating_sub(1));
+    p.tabla.get(i)
+}
+
+fn lo_que_falta(p: &Progreso, t: f64) -> String {
     let nivel = sanear(&p.nivel, MAX_NIVEL);
     let saturada = if t > TOPE_MIN as f64 {
         format!("{SEP}{SATURADA}")
     } else {
         String::new()
     };
-    let parte = match p.tabla.get(i) {
+    let parte = match punto(p, t) {
         None => return format!("faltan: sin estimacion (n={})", p.n),
         Some(x) if x.desbordada => format!(
             "faltan ≥{} min (fase en curso por encima de sus parecidas){SEP}n={} {nivel}",
@@ -122,9 +128,14 @@ pub fn linea(p: &Progreso, ahora: u64, actividad: Option<u64>) -> String {
 /// La linea de un dato que no es el ultimo (el `.anterior` de un fichero
 /// ilegible): con su antiguedad.
 pub fn con_antiguedad(l: &str, p: &Progreso, ahora: u64) -> String {
+    con_antiguedad_de(l, p.calculada, ahora)
+}
+
+/// `l` con la antiguedad de un dato calculado a las `calculada`.
+pub fn con_antiguedad_de(l: &str, calculada: u64, ahora: u64) -> String {
     format!(
         "{l}{SEP}(dato de hace {} min)",
-        min_entre(p.calculada, ahora).floor() as u64
+        min_entre(calculada, ahora).floor() as u64
     )
 }
 
diff --git a/crates/tc2/src/progreso/lote.rs b/crates/tc2/src/progreso/lote.rs
new file mode 100644
index 00000000..650bd75b
--- /dev/null
+++ b/crates/tc2/src/progreso/lote.rs
@@ -0,0 +1,478 @@
+//! El progreso de un lote (F4-9; ADR F1-17, punto 8, con la adenda de
+//! TASK-088): `progreso/lote-<nombre>.json` en la misma carpeta que el de
+//! las tareas, escrito por `tc2 lote` (que es quien conoce el orden, lo que
+//! no entra y lo integrado) solo cuando cambian los recuentos, y borrado al
+//! abrir el PR final o al parar.
+//!
+//! Es un fichero aparte y no un campo de [`super::Progreso`]: ese es por
+//! tarea y lo escriben `refrescar` y `start`; con el lote dentro habria dos
+//! escritores, y entre dos tareas no hay progreso de tarea.
+//!
+//! Lleva lo que la vista necesita sin recorrer el historico (L1): la tarea
+//! actual y su posicion, cuantas faltan (las no integradas, la actual
+//! incluida), las apartadas, el total estimado de la actual y la suma
+//! remuestreada de las siguientes ([`crate::estimacion::suma_remuestreada`]).
+//! La hora de fin la pone la vista: ahora + lo que falta de la actual (de su
+//! propio fichero, en vivo) + la suma de las siguientes, con el aviso de que
+//! ese p80 queda corto.
+//!
+//! Lo leido es texto no confiable: se valida al leer y se sanea al pintar.
+
+use std::path::{Path, PathBuf};
+
+use serde::{Deserialize, Serialize};
+
+use super::fichero::LIMITE;
+use super::linea::{SEP, con_antiguedad_de};
+use crate::estimacion::{
+    self, Historico, P80_CORTO, Rango, UMBRAL_MIN, VUELTAS, minutos, parecidas, suma_remuestreada,
+};
+use crate::lote::paso::Hechos;
+use crate::tablero::sanear;
+use crate::tarea::{Cuerpo, PREFIJO_LOTE, Tarea};
+
+/// Version del formato del fichero.
+pub const VERSION: u32 = 1;
+
+/// Prefijo del fichero de un lote en la carpeta de progreso (un ID de tarea
+/// nunca empieza asi: [`super::fichero::ids`] no lo confunde).
+const PREFIJO: &str = "lote-";
+
+/// Longitud maxima del nombre en la linea (la de `rama_de_lote_valida`).
+const MAX_NOMBRE: usize = 64;
+
+/// El progreso de un lote, tal como lo deja el ultimo paso que cambio sus
+/// recuentos.
+#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
+pub struct ProgresoLote {
+    /// [`VERSION`].
+    pub version: u32,
+    /// `<nombre>` de `lote/<nombre>`.
+    pub nombre: String,
+    /// La primera no integrada del orden; `None` con todas integradas.
+    pub actual: Option<String>,
+    /// Posicion de la actual en el orden, desde 1 (0 sin actual).
+    pub posicion: usize,
+    /// Tareas que entran en el lote.
+    pub total: usize,
+    /// Las no integradas, la actual incluida.
+    pub faltan: usize,
+    /// `(id, motivo)` de las que no entran.
+    pub apartadas: Vec<(String, String)>,
+    /// Mediana y p80 de la suma remuestreada de las siguientes a la actual
+    /// con estimacion; `None` si ninguna la tiene.
+    pub pendientes: Option<Rango>,
+    /// Total estimado de la actual (la cascada de `estimar`), para cuando no
+    /// hay fichero de progreso de la tarea.
+    pub actual_total: Option<Rango>,
+    /// Siguientes a la actual sin estimacion (`sin-datos`).
+    pub sin_estimar: usize,
+    /// Instante del calculo (segundos desde 1970).
+    pub calculada: u64,
+}
+
+/// Si `r` es un rango que se puede pintar.
+fn rango_valido(r: &Rango) -> bool {
+    [r.mediana, r.p80]
+        .iter()
+        .all(|x| x.is_finite() && *x >= 0.0)
+}
+
+/// Si `nombre` es el de una rama `lote/<nombre>` valida.
+fn nombre_valido(nombre: &str) -> bool {
+    crate::tarea::rama_de_lote_valida(&format!("{PREFIJO_LOTE}{nombre}"))
+}
+
+impl ProgresoLote {
+    /// Si lo leido tiene la forma que escribe este `tc2`.
+    pub fn valido(&self) -> bool {
+        let max = crate::lote::MAX_TAREAS;
+        self.version == VERSION
+            && nombre_valido(&self.nombre)
+            && self.actual.as_deref().is_none_or(crate::tarea::id_valido)
+            && self.total <= max
+            && self.posicion <= self.total
+            && self.faltan <= self.total
+            && self.sin_estimar <= self.total
+            && self.apartadas.len() <= max
+            && self
+                .apartadas
+                .iter()
+                .all(|(id, _)| crate::tarea::id_valido(id))
+            && self.pendientes.iter().all(rango_valido)
+            && self.actual_total.iter().all(rango_valido)
+    }
+
+    /// El JSON del fichero.
+    pub fn json(&self) -> Vec<u8> {
+        let mut v = serde_json::to_vec(self).unwrap_or_default();
+        v.push(b'\n');
+        v
+    }
+}
+
+/// `calcular(nombre, hechos, fuera, tareas, historico, ahora)` (puro): el
+/// progreso del lote `nombre` con el orden y las integradas de `hechos`, lo
+/// que no entra (`fuera`, el de `planificar`) y las tareas con su cuerpo.
+/// La distribucion de cada siguiente son los totales reales de sus
+/// parecidas (la misma cascada de `estimar`).
+pub fn calcular(
+    nombre: &str,
+    hechos: &Hechos<'_>,
+    fuera: &[(String, &str)],
+    tareas: &[(Tarea, Cuerpo)],
+    h: &Historico,
+    ahora: u64,
+) -> ProgresoLote {
+    let pendientes: Vec<&String> = hechos
+        .orden
+        .iter()
+        .filter(|id| !hechos.integradas.contains(id))
+        .collect();
+    let actual = pendientes.first().map(|id| (*id).clone());
+    let posicion = actual
+        .as_ref()
+        .and_then(|a| hechos.orden.iter().position(|x| x == a))
+        .map_or(0, |i| i + 1);
+    let objetivo = |id: &str| {
+        tareas
+            .iter()
+            .find(|(t, _)| t.id == id)
+            .map(|(t, c)| estimacion::objetivo(t, c))
+    };
+    let actual_total = actual
+        .as_deref()
+        .and_then(objetivo)
+        .and_then(|o| estimacion::estimar(&o, &h.muestras, "").total);
+    let mut listas: Vec<Vec<f64>> = Vec::new();
+    let mut sin_estimar = 0;
+    for id in pendientes.iter().skip(1) {
+        match objetivo(id).and_then(|o| parecidas(&o, &h.muestras).map(|(_, ms)| ms)) {
+            Some(ms) => listas.push(ms.iter().map(|m| m.real.total()).collect()),
+            None => sin_estimar += 1,
+        }
+    }
+    ProgresoLote {
+        version: VERSION,
+        nombre: nombre.to_owned(),
+        actual,
+        posicion,
+        total: hechos.orden.len(),
+        faltan: pendientes.len(),
+        apartadas: fuera
+            .iter()
+            .map(|(id, m)| (id.clone(), (*m).to_owned()))
+            .collect(),
+        pendientes: suma_remuestreada(&listas, VUELTAS),
+        actual_total,
+        sin_estimar,
+        calculada: ahora,
+    }
+}
+
+/// `HH:MM` de `t` (UTC); si no es el dia de `ahora`, `MM-DD HH:MM`.
+fn hora(ahora: u64, t: u64) -> String {
+    let a = crate::fecha::instante(ahora);
+    let b = crate::fecha::instante(t);
+    let hm = b.get(11..16).unwrap_or_default();
+    if a.get(..10) == b.get(..10) {
+        hm.to_owned()
+    } else {
+        format!("{} {hm}", b.get(5..10).unwrap_or_default())
+    }
+}
+
+/// Texto del motivo de una cota por la tarea en curso desbordada.
+const DESBORDADA: &str = "tarea en curso por encima de sus parecidas";
+
+/// La parte de la hora de fin. `actual` es lo que falta de la tarea en
+/// curso y si es solo una cota (desbordada); sin el, su total estimado.
+fn fin(p: &ProgresoLote, actual: Option<(Rango, bool)>, ahora: u64) -> String {
+    let actual = actual.or_else(|| p.actual_total.map(|r| (r, false)));
+    let sin = p.sin_estimar + usize::from(actual.is_none());
+    let sumandos: Vec<Rango> = [actual.map(|(r, _)| r), p.pendientes]
+        .into_iter()
+        .flatten()
+        .collect();
+    if sumandos.is_empty() {
+        return "fin: sin estimacion".to_owned();
+    }
+    let a = |m: f64| hora(ahora, ahora.saturating_add(minutos(m).saturating_mul(60)));
+    let p50: f64 = sumandos.iter().map(|r| r.mediana).sum();
+    let p80: f64 = sumandos.iter().map(|r| r.p80).sum();
+    let mut motivos = Vec::new();
+    if sin > 0 {
+        motivos.push(format!("{sin} sin estimacion"));
+    }
+    if actual.is_some_and(|(_, cota)| cota) {
+        motivos.push(DESBORDADA.to_owned());
+    }
+    if motivos.is_empty() {
+        format!("fin ≈{} UTC (p80 {}, {P80_CORTO})", a(p50), a(p80))
+    } else {
+        format!("fin ≥{} UTC ({})", a(p50), motivos.join(", "))
+    }
+}
+
+/// `tramo(progreso, restante_actual, ahora)` (puro): la parte del lote de
+/// la linea. `restante_actual` es lo que falta de la tarea en curso segun su
+/// fichero (y si es solo una cota); sin el se usa su total estimado. Pasados
+/// 45 min desde el calculo, con la antiguedad del dato.
+pub fn tramo(p: &ProgresoLote, restante_actual: Option<(Rango, bool)>, ahora: u64) -> String {
+    let nombre = sanear(&p.nombre, MAX_NOMBRE);
+    let mut partes = Vec::new();
+    if p.actual.is_some() {
+        partes.push(format!(
+            "lote {nombre}: tarea {} de {}",
+            p.posicion, p.total
+        ));
+        partes.push(format!("faltan {}", p.faltan));
+    } else {
+        partes.push(format!(
+            "lote {nombre}: {} de {} integradas",
+            p.total.saturating_sub(p.faltan),
+            p.total
+        ));
+    }
+    if !p.apartadas.is_empty() {
+        partes.push(format!("apartadas {}", p.apartadas.len()));
+    }
+    if p.actual.is_some() {
+        partes.push(fin(p, restante_actual, ahora));
+    }
+    let l = partes.join(SEP);
+    if ahora.saturating_sub(p.calculada) as f64 / 60.0 > UMBRAL_MIN {
+        con_antiguedad_de(&l, p.calculada, ahora)
+    } else {
+        l
+    }
+}
+
+/// `lote-<nombre>.json` en `carpeta`.
+pub fn ruta(carpeta: &Path, nombre: &str) -> PathBuf {
+    carpeta.join(format!("{PREFIJO}{nombre}.json"))
+}
+
+/// El progreso del lote `nombre` en `carpeta`, si hay uno valido (con tope
+/// de bytes; uno a medias, de otra version o de otro nombre no vale).
+pub fn leer(carpeta: &Path, nombre: &str) -> Option<ProgresoLote> {
+    if !nombre_valido(nombre) {
+        return None;
+    }
+    let b = crate::lectura::con_tope(&ruta(carpeta, nombre), LIMITE).ok()??;
+    let p: ProgresoLote = serde_json::from_slice(&b).ok()?;
+    (p.valido() && p.nombre == nombre).then_some(p)
+}
+
+/// Escribe `p` en `carpeta`, de una vez (`crate::escritura::atomica`). Uno
+/// que no es valido no se escribe.
+pub fn escribir(carpeta: &Path, p: &ProgresoLote) -> std::io::Result<()> {
+    if !p.valido() {
+        return Err(std::io::ErrorKind::InvalidInput.into());
+    }
+    crate::escritura::atomica(&ruta(carpeta, &p.nombre), &p.json())
+}
+
+/// Borra el progreso del lote `nombre`. Que no exista no es un fallo.
+pub fn borrar(carpeta: &Path, nombre: &str) -> std::io::Result<()> {
+    match std::fs::remove_file(ruta(carpeta, nombre)) {
+        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
+        _ => Ok(()),
+    }
+}
+
+/// El progreso de lote valido de calculo mas reciente en `carpeta` (en la
+/// practica, uno: los lotes en paralelo son de F9-4).
+pub fn mas_reciente(carpeta: &Path) -> Option<ProgresoLote> {
+    std::fs::read_dir(carpeta)
+        .into_iter()
+        .flatten()
+        .flatten()
+        .filter_map(|e| {
+            let n = e.file_name().into_string().ok()?;
+            let nombre = n.strip_prefix(PREFIJO)?.strip_suffix(".json")?;
+            leer(carpeta, nombre)
+        })
+        .max_by_key(|p| p.calculada)
+}
+
+#[cfg(test)]
+pub(crate) mod tests {
+    use super::super::calculo::tests::{T0, historico, tarea};
+    use super::*;
+    use crate::git::prueba::carpeta;
+    use crate::tarea::PLANIFICADA;
+
+    /// Un progreso de lote de ejemplo: `noche`, tarea 3 de 5, faltan 3, una
+    /// apartada, sin estimaciones.
+    pub(crate) fn ejemplo() -> ProgresoLote {
+        ProgresoLote {
+            version: VERSION,
+            nombre: "noche".to_owned(),
+            actual: Some("TASK-001".to_owned()),
+            posicion: 3,
+            total: 5,
+            faltan: 3,
+            apartadas: vec![("TASK-106".to_owned(), "plan-sin-firmar".to_owned())],
+            pendientes: None,
+            actual_total: None,
+            sin_estimar: 2,
+            calculada: 1_000,
+        }
+    }
+
+    fn ids(v: &[&str]) -> Vec<String> {
+        v.iter().map(|s| (*s).to_owned()).collect()
+    }
+
+    /// T1 de TASK-088: un lote de 5 con 2 integradas, la 3.ª en curso y 1
+    /// fuera, con un historico conocido (6 parecidas de 45 min en total) y
+    /// el reloj fijo, da la linea exacta: tarea 3 de 5, faltan 3 (las no
+    /// integradas, la actual incluida), apartadas 1 y la hora de fin con el
+    /// aviso de que el p80 queda corto. Sin datos, la hora es una cota o no
+    /// se da: nunca un numero inventado.
+    #[test]
+    fn t1_tarea_3_de_5_con_faltan_apartadas_y_fin() {
+        let mut h = historico();
+        for m in &mut h.muestras {
+            m.real.implementacion = 30.0;
+        }
+        let tareas: Vec<(Tarea, Cuerpo)> = (101..=106)
+            .map(|n| {
+                let (mut t, c) = tarea(PLANIFICADA, &[]);
+                t.id = format!("TASK-{n}");
+                (t, c)
+            })
+            .collect();
+        let orden = ids(&["TASK-101", "TASK-102", "TASK-103", "TASK-104", "TASK-105"]);
+        let integradas = ids(&["TASK-101", "TASK-102"]);
+        let hechos = Hechos {
+            rama_creada: true,
+            orden: &orden,
+            integradas: &integradas,
+            reservadas: &[],
+            pr_final: None,
+        };
+        let fuera = [("TASK-106".to_owned(), "plan-sin-firmar")];
+        let p = calcular("noche", &hechos, &fuera, &tareas, &h, T0);
+        assert!(p.valido(), "{p:?}");
+        assert_eq!(
+            (p.actual.as_deref(), p.posicion, p.total, p.faltan),
+            (Some("TASK-103"), 3, 5, 3)
+        );
+        let r45 = Rango {
+            mediana: 45.0,
+            p80: 45.0,
+        };
+        assert_eq!(p.actual_total, Some(r45));
+        assert_eq!(
+            p.pendientes,
+            Some(Rango {
+                mediana: 90.0,
+                p80: 90.0
+            })
+        );
+        // Sin fichero de la tarea en curso: su total (45) + 90 desde las
+        // 10:00.
+        assert_eq!(
+            tramo(&p, None, T0),
+            "lote noche: tarea 3 de 5 · faltan 3 · apartadas 1 · fin ≈12:15 UTC (p80 12:15, p80 corto)"
+        );
+        // Con lo que falta de la actual en vivo (20, p80 35).
+        let vivo = Rango {
+            mediana: 20.0,
+            p80: 35.0,
+        };
+        assert_eq!(
+            tramo(&p, Some((vivo, false)), T0),
+            "lote noche: tarea 3 de 5 · faltan 3 · apartadas 1 · fin ≈11:50 UTC (p80 12:05, p80 corto)"
+        );
+        // Sin parecidas: sin hora, o una cota con las que no tienen.
+        let s = calcular("noche", &hechos, &fuera, &tareas, &Historico::default(), T0);
+        assert_eq!(
+            (s.sin_estimar, s.pendientes, s.actual_total),
+            (2, None, None)
+        );
+        assert!(tramo(&s, None, T0).ends_with(" · fin: sin estimacion"));
+        assert!(
+            tramo(&s, Some((vivo, true)), T0).ends_with(
+                " · fin ≥10:20 UTC (2 sin estimacion, tarea en curso por encima de sus parecidas)"
+            ),
+            "{}",
+            tramo(&s, Some((vivo, true)), T0)
+        );
+        // Todas integradas: sin hora; pasados 45 min, con la antiguedad.
+        let todas = Hechos {
+            integradas: &orden,
+            ..hechos
+        };
+        let t = calcular("noche", &todas, &[], &tareas, &h, T0);
+        assert_eq!(tramo(&t, None, T0), "lote noche: 5 de 5 integradas");
+        assert_eq!(
+            tramo(&t, None, T0 + 46 * 60),
+            "lote noche: 5 de 5 integradas · (dato de hace 46 min)"
+        );
+        // Al dia siguiente, con la fecha.
+        let largo = ProgresoLote {
+            pendientes: Some(Rango {
+                mediana: 900.0,
+                p80: 1_000.0,
+            }),
+            ..p
+        };
+        assert!(
+            tramo(&largo, None, T0).ends_with("fin ≈11-18 01:45 UTC (p80 11-18 03:25, p80 corto)"),
+            "{}",
+            tramo(&largo, None, T0)
+        );
+    }
+
+    /// T6 de TASK-088: lo que no tiene la forma de este `tc2` no da tramo
+    /// (otra version, a medias, un nombre que no es el del fichero o con
+    /// control, enorme); el tramo sale saneado aunque el nombre traiga ANSI
+    /// o bidi.
+    #[test]
+    fn t6_leer_valida_y_tramo_sanea() -> std::io::Result<()> {
+        let d = carpeta("progreso-lote-leer")?;
+        assert_eq!(leer(&d, "noche"), None);
+        let p = ejemplo();
+        escribir(&d, &p)?;
+        assert_eq!(leer(&d, "noche"), Some(p.clone()));
+        assert_eq!(mas_reciente(&d), Some(p.clone()));
+        let r = ruta(&d, "noche");
+        let mut otra = p.clone();
+        otra.version = 2;
+        std::fs::write(&r, otra.json())?;
+        assert_eq!(leer(&d, "noche"), None);
+        let json = p.json();
+        std::fs::write(&r, &json[..json.len() / 2])?;
+        assert_eq!(leer(&d, "noche"), None);
+        let mut malo = p.clone();
+        malo.nombre = "noche\u{1b}[31m\u{202e}".to_owned();
+        std::fs::write(&r, malo.json())?;
+        assert_eq!(leer(&d, "noche"), None);
+        assert!(escribir(&d, &malo).is_err());
+        let mut otro = p.clone();
+        otro.nombre = "dia".to_owned();
+        std::fs::write(&r, otro.json())?;
+        assert_eq!(leer(&d, "noche"), None);
+        let mut cifras = p.clone();
+        cifras.faltan = 9;
+        std::fs::write(&r, cifras.json())?;
+        assert_eq!(leer(&d, "noche"), None);
+        std::fs::write(&r, vec![b' '; LIMITE as usize + 1])?;
+        assert_eq!(leer(&d, "noche"), None);
+        assert_eq!(mas_reciente(&d), None);
+        let l = tramo(&malo, None, malo.calculada);
+        assert!(
+            !l.chars()
+                .any(|c| c.is_control() || crate::dato::es_de_formato(c)),
+            "{l:?}"
+        );
+        assert!(l.starts_with("lote noche [31m: tarea 3 de 5"), "{l}");
+        borrar(&d, "noche")?;
+        borrar(&d, "noche")?;
+        assert!(!r.exists());
+        Ok(())
+    }
+}
diff --git a/crates/tc2/src/progreso/mod.rs b/crates/tc2/src/progreso/mod.rs
index ed1dd640..3a90cc17 100644
--- a/crates/tc2/src/progreso/mod.rs
+++ b/crates/tc2/src/progreso/mod.rs
@@ -5,17 +5,22 @@
 //!   anterior en `TASK-NNN.anterior.json`.
 //! - [`calculo`]: `calcular`, puro, sobre la estimacion de TASK-083.
 //! - [`linea`]: la linea de la status line y de `status --seguir`, pura.
+//! - [`lote`]: `progreso/lote-<nombre>.json`, el progreso de un lote (F4-9),
+//!   que escribe `tc2 lote`; la linea le anade su tramo.
 //! - [`orden_estado`]: `tc2 estado --stdin`, la status line de Claude Code.
 //!   No recibe [`crate::git::Git`]: sin red ni subprocesos por
 //!   construccion. Busca el repo subiendo desde `workspace.current_dir` del
 //!   JSON (o `cwd`, o la carpeta del proceso) hasta un `.git` (carpeta, o
 //!   fichero `gitdir:` con `commondir`), y lee uno o pocos ficheros. Dentro
 //!   de `.taskcodetwo/worktrees/<ID>` la tarea es esa; en el principal, la
-//!   de calculo mas reciente y `+N en curso`. Siempre una linea y codigo 0.
+//!   de calculo mas reciente y `+N en curso`. Con un lote en marcha, mas
+//!   ` · lote <nombre>: ...` (o solo eso, entre dos tareas). Siempre una
+//!   linea y codigo 0.
 
 pub mod calculo;
 pub mod fichero;
 pub mod linea;
+pub mod lote;
 
 use std::path::{Path, PathBuf};
 
@@ -151,29 +156,72 @@ fn gitdirs_de_tareas(comun: &Path) -> std::collections::HashMap<String, PathBuf>
         .collect()
 }
 
-/// La linea de progreso para la carpeta `dir` a las `ahora`.
-pub fn linea_en(dir: &Path, ahora: u64) -> String {
-    let Some(repo) = buscar(dir) else {
-        return linea::SIN_TAREA.to_owned();
-    };
-    let carpeta = fichero::carpeta(&repo.comun);
+/// La linea de la tarea para el repo `repo` (la suya en un worktree de
+/// tarea; en el principal, la de calculo mas reciente y `+N en curso`).
+fn linea_de_tarea(repo: &Repo, carpeta: &Path, ahora: u64) -> Option<String> {
     if let Some(id) = &repo.id {
-        return linea_de(&fichero::leer(&carpeta, id), id, Some(&repo.gitdir), ahora)
-            .map_or_else(|| linea::SIN_TAREA.to_owned(), |(_, l)| l);
+        return linea_de(&fichero::leer(carpeta, id), id, Some(&repo.gitdir), ahora)
+            .map(|(_, l)| l);
     }
-    // En el principal (o en `tareas/`): la de calculo mas reciente.
-    let ids = fichero::ids(&carpeta);
+    let ids = fichero::ids(carpeta);
     let gitdirs = gitdirs_de_tareas(&repo.comun);
-    let mejor = ids
-        .iter()
+    ids.iter()
         .filter_map(|id| {
             let gitdir = gitdirs.get(id).map(PathBuf::as_path);
-            linea_de(&fichero::leer(&carpeta, id), id, gitdir, ahora)
+            linea_de(&fichero::leer(carpeta, id), id, gitdir, ahora)
         })
-        .max_by_key(|(calculada, _)| *calculada);
-    match mejor {
-        Some((_, l)) => linea::con_mas(&l, ids.len().saturating_sub(1)),
-        None => linea::SIN_TAREA.to_owned(),
+        .max_by_key(|(calculada, _)| *calculada)
+        .map(|(_, l)| linea::con_mas(&l, ids.len().saturating_sub(1)))
+}
+
+/// Lo que falta de la tarea `id` segun su fichero a las `ahora` (con el
+/// reloj, como su linea) y si es solo una cota (desbordada).
+fn restante_de(
+    repo: &Repo,
+    carpeta: &Path,
+    id: &str,
+    ahora: u64,
+) -> Option<(crate::estimacion::Rango, bool)> {
+    let p = match fichero::leer(carpeta, id) {
+        Lectura::Bueno(p) | Lectura::Anterior(p) => p,
+        Lectura::Ninguno | Lectura::Ilegible => return None,
+    };
+    let gitdir = if repo.id.as_deref() == Some(id) {
+        Some(repo.gitdir.clone())
+    } else {
+        gitdirs_de_tareas(&repo.comun).remove(id)
+    };
+    let (t, _) = linea::transcurrido(&p, ahora, gitdir.as_deref().and_then(actividad));
+    linea::punto(&p, t).map(|x| {
+        (
+            crate::estimacion::Rango {
+                mediana: x.mediana,
+                p80: x.p80,
+            },
+            x.desbordada,
+        )
+    })
+}
+
+/// La linea de progreso para la carpeta `dir` a las `ahora`: la de la tarea
+/// y, con un lote en marcha, su tramo detras (o solo el tramo).
+pub fn linea_en(dir: &Path, ahora: u64) -> String {
+    let Some(repo) = buscar(dir) else {
+        return linea::SIN_TAREA.to_owned();
+    };
+    let carpeta = fichero::carpeta(&repo.comun);
+    let tarea = linea_de_tarea(&repo, &carpeta, ahora);
+    let lote = lote::mas_reciente(&carpeta).map(|p| {
+        let restante = p
+            .actual
+            .as_deref()
+            .and_then(|id| restante_de(&repo, &carpeta, id, ahora));
+        lote::tramo(&p, restante, ahora)
+    });
+    match (tarea, lote) {
+        (Some(t), Some(l)) => format!("{t}{}{l}", linea::SEP),
+        (Some(x), None) | (None, Some(x)) => x,
+        (None, None) => linea::SIN_TAREA.to_owned(),
     }
 }
 
@@ -248,10 +296,7 @@ pub fn refrescar(g: &Git, dir: &Path, id: &str, ahora: u64) -> Result<Refresco,
     if calculo::fase_de(&t.estado).is_none() {
         return quitar_en(&carpeta, id);
     }
-    let leidas =
-        crate::estado::tareas(&vista, &crate::estado::Estado::rutas(&vista)).map_err(texto)?;
-    let commits = crate::estimacion::commits_de(g, &principal);
-    let h = crate::estimacion::historico(&leidas, &commits);
+    let (h, commits) = crate::estimacion::historico_de(g, &principal, &vista).map_err(texto)?;
     match calcular(&t, &c, &h, &commits, ahora) {
         Some(p) => fichero::escribir(&carpeta, &p)
             .map(|a| match a {
@@ -287,6 +332,20 @@ pub fn escribir_en(g: &Git, dir: &Path, p: &Progreso) -> Result<fichero::Anterio
     fichero::escribir(&carpeta, p).map_err(|e| e.to_string())
 }
 
+/// Escribe el progreso del lote `p`, ya calculado, en el clon de `dir` (lo
+/// usa `tc2 lote` cuando cambian sus recuentos).
+pub fn escribir_lote_en(g: &Git, dir: &Path, p: &lote::ProgresoLote) -> Result<(), String> {
+    let (_, carpeta) = carpeta_de(g, dir)?;
+    lote::escribir(&carpeta, p).map_err(|e| e.to_string())
+}
+
+/// Borra el progreso del lote `nombre` en el clon de `dir` (al abrir el PR
+/// final o al parar el lote).
+pub fn quitar_lote(g: &Git, dir: &Path, nombre: &str) -> Result<(), String> {
+    let (_, carpeta) = carpeta_de(g, dir)?;
+    lote::borrar(&carpeta, nombre).map_err(|e| e.to_string())
+}
+
 /// Borra el progreso de `id` en el clon de `dir` (tras `descartar`,
 /// `liberar` o `reasignar`: la tarea deja de estar en curso aqui).
 pub fn quitar(g: &Git, dir: &Path, id: &str) -> Result<Refresco, String> {
@@ -671,4 +730,81 @@ mod tests {
         assert_eq!(linea_en(&wt3, 1_000), linea::SIN_TAREA);
         Ok(())
     }
+
+    /// T4 de TASK-088 (status line, sin `Git` en la firma): en el principal
+    /// con solo el fichero del lote sale su tramo solo; con el de la tarea en
+    /// curso, la linea de la tarea y ` · lote ...`, con lo que falta de la
+    /// tarea en vivo en la hora de fin.
+    #[test]
+    fn t4_status_line_con_el_tramo_del_lote() -> std::io::Result<()> {
+        let raiz = dir("progreso-busca-lote")?;
+        let principal = raiz.join("p");
+        let comun = principal.join(".git");
+        std::fs::create_dir_all(&comun)?;
+        let carpeta = fichero::carpeta(&comun);
+        let json = format!(
+            "{{\"cwd\":{}}}",
+            serde_json::Value::from(principal.display().to_string())
+        );
+        let l = lote::tests::ejemplo();
+        lote::escribir(&carpeta, &l)?;
+        assert_eq!(
+            orden_estado(&json, None, 1_000),
+            "lote noche: tarea 3 de 5 · faltan 3 · apartadas 1 · fin: sin estimacion"
+        );
+        // La tarea en curso del lote, con su fichero: ≈50 (p80 65) a las
+        // 1000 s de 1970 (00:16 UTC) -> fin ≥01:06, con las 2 sin datos.
+        fichero::escribir(&carpeta, &fichero::tests::ejemplo("TASK-001"))?;
+        assert_eq!(
+            orden_estado(&json, None, 1_000),
+            "TASK-001 · implementacion · fases que faltan: rondas, cierre · faltan ≈50 min (p80 65) · n=6 repo · lote noche: tarea 3 de 5 · faltan 3 · apartadas 1 · fin ≥01:06 UTC (2 sin estimacion)"
+        );
+        Ok(())
+    }
+
+    /// T5 de TASK-088: `seguir` emite una linea nueva cuando `tc2 lote`
+    /// reescribe su fichero (una integrada mas: `faltan` uno menos).
+    #[test]
+    fn t5_seguir_ve_el_lote_reescrito() -> std::io::Result<()> {
+        let raiz = dir("progreso-busca-lote-seguir")?;
+        let principal = raiz.join("p");
+        let comun = principal.join(".git");
+        std::fs::create_dir_all(&comun)?;
+        let carpeta = fichero::carpeta(&comun);
+        lote::escribir(&carpeta, &lote::tests::ejemplo())?;
+        let vueltas = std::cell::Cell::new(0);
+        let parar = || {
+            vueltas.set(vueltas.get() + 1);
+            if vueltas.get() == 1 {
+                let mut q = lote::tests::ejemplo();
+                q.actual = Some("TASK-002".to_owned());
+                q.posicion = 4;
+                q.faltan = 2;
+                q.sin_estimar = 1;
+                let _ = lote::escribir(&carpeta, &q);
+            }
+            vueltas.get() >= 3
+        };
+        let mut out = Vec::new();
+        seguir(
+            &principal,
+            &mut out,
+            &|| 1_000,
+            &parar,
+            std::time::Duration::ZERO,
+            None,
+        )?;
+        let texto = String::from_utf8_lossy(&out).into_owned();
+        let lineas: Vec<&str> = texto.lines().collect();
+        assert_eq!(lineas.len(), 2, "{texto}");
+        assert!(
+            lineas[0].starts_with("lote noche: tarea 3 de 5 · faltan 3 · "),
+            "{texto}"
+        );
+        assert!(
+            lineas[1].starts_with("lote noche: tarea 4 de 5 · faltan 2 · "),
+            "{texto}"
+        );
+        Ok(())
+    }
 }
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-088/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-088/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-088/tarea.md                                    | 12 ++++++++++--
 3 files changed, 10 insertions(+), 2 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/lote.rs"
````

````
crates/tc2/tests/lote.rs | 15 +++++++++++++++
 1 file changed, 15 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `con_progreso` (crates/tc2/src/lote/mod.rs:338) ~ `ConProgreso` (crates/tc2/src/lib.rs:470), `con_progreso` (crates/tc2/src/lib.rs:489)
- `punto` (crates/tc2/src/progreso/linea.rs:68) ~ `Punto` (crates/tc2/src/progreso/fichero.rs:39), `junto` (crates/tc2/src/progreso/mod.rs:53), `punta` (crates/tc2/tests/comun/remoto.rs:152)
- `con_antiguedad_de` (crates/tc2/src/progreso/linea.rs:135) ~ `con_antiguedad` (crates/tc2/src/progreso/linea.rs:124)
- `nombre_valido` (crates/tc2/src/progreso/lote.rs:82) ~ `nombre_valido` (crates/tc2/src/importar/fichero.rs:138)
- `valido` (crates/tc2/src/progreso/lote.rs:88) ~ `valido` (crates/tc2/src/progreso/fichero.rs:82), `valido` (crates/tc2/src/progreso/fichero.rs:139)
- `json` (crates/tc2/src/progreso/lote.rs:107) ~ `json` (crates/tc2/src/contrato.rs:172), `json` (crates/tc2/src/contrato.rs:300), `json` (crates/tc2/src/desinstalar/mod.rs:219) y 11 mas
- `calcular` (crates/tc2/src/progreso/lote.rs:119) ~ `calcular` (crates/tc2/src/confianza/cierre.rs:273), `calcular` (crates/tc2/src/progreso/calculo.rs:42), `calcular` (crates/tc2/src/siguiente.rs:121) y 2 mas
- `fin` (crates/tc2/src/progreso/lote.rs:190) ~ `Fin` (crates/tc2/src/verificacion/ejecutar.rs:295)
- `tramo` (crates/tc2/src/progreso/lote.rs:221) ~ `tramo` (crates/tc2/src/estimacion/real.rs:181)
- `ruta` (crates/tc2/src/progreso/lote.rs:252) ~ `ruta` (crates/tc2/src/estado/frescura.rs:205), `ruta` (crates/tc2/src/hallazgos/orden.rs:128), `ruta` (crates/tc2/src/identidad.rs:221) y 7 mas
- `leer` (crates/tc2/src/progreso/lote.rs:258) ~ `leer` (crates/tc2/src/config/mod.rs:470), `leer` (crates/tc2/src/estado/dueno.rs:100), `leer` (crates/tc2/src/estado/frescura.rs:211) y 27 mas
- `escribir` (crates/tc2/src/progreso/lote.rs:269) ~ `escribir` (crates/tc2/src/ciclo/operacion.rs:91), `escribir` (crates/tc2/src/estado/dueno.rs:81), `escribir` (crates/tc2/src/inventario.rs:961) y 6 mas
- `borrar` (crates/tc2/src/progreso/lote.rs:277) ~ `Borrar` (crates/tc2/src/actualizar_cli.rs:656), `borrar` (crates/tc2/src/progreso/fichero.rs:213), `borrar` (crates/tc2/tests/fixtures/estimacion/generar-paridad.py:45)
- `ejemplo` (crates/tc2/src/progreso/lote.rs:308) ~ `ejemplo` (crates/tc2/src/progreso/fichero.rs:245), `ejemplo` (crates/tc2/tests/actualizar_cli.rs:46), `ejemplo` (crates/tc2/tests/progreso.rs:325)
- `ids` (crates/tc2/src/progreso/lote.rs:324) ~ `ids` (crates/tc2/src/estimacion/mod.rs:129), `ids` (crates/tc2/src/grafo.rs:378), `ids` (crates/tc2/src/hallazgos/ronda.rs:415) y 4 mas

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `json` (crates/tc2/src/progreso/lote.rs:107) ~ `json` (crates/tc2/src/progreso/fichero.rs:101): 100 %
- `ids` (crates/tc2/src/progreso/lote.rs:324) ~ `rutas` (crates/tc2/src/alta.rs:757): 100 %
- `ids` (crates/tc2/src/progreso/lote.rs:324) ~ `args` (crates/tc2/src/alta.rs:932): 100 %
- `ids` (crates/tc2/src/progreso/lote.rs:324) ~ `ids` (crates/tc2/src/grafo.rs:378): 100 %
- `ids` (crates/tc2/src/progreso/lote.rs:324) ~ `args` (crates/tc2/src/importar/mod.rs:501): 100 %
- `ids` (crates/tc2/src/progreso/lote.rs:324) ~ `args` (crates/tc2/src/lote/mod.rs:493): 100 %
- `ids` (crates/tc2/src/progreso/lote.rs:324) ~ `conjunto` (crates/tc2/src/solape.rs:446): 100 %
- `escribir_lote_en` (crates/tc2/src/progreso/mod.rs:337) ~ `quitar_lote` (crates/tc2/src/progreso/mod.rs:344): 90 %

