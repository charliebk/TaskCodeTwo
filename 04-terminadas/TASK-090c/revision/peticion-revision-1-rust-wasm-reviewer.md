# Peticion de revision — TASK-090c (ronda 1)

- Tarea: TASK-090c — metricas finales del lote (parte c de TASK-090)
- Rama revisada: feature/task-090-f8-7-metricas-finales-de-cada-tarea-y-de
- Rama base: develop
- Commit revisado (HEAD): 1a09530c8e6f6edbb5159d5f8e1572e788514226
- Fecha: 2026-12-09
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-090c (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-090c/tarea.md
- tareas/03-en-revision/TASK-090c/planificacion/
- crates/tc2/src/lote/informe.rs
- crates/tc2/src/lote/mod.rs
- crates/tc2/src/metricas/agregado.rs
- crates/tc2/src/metricas/fuente.rs
- crates/tc2/tests/lote.rs

## Commits a revisar (git log develop..HEAD)

````
1a09530c chore(TASK-090c): autorrevision
9b14c24d test(TASK-090c): la rechazada primero en el orden
1beb4fdd feat(TASK-090c): metricas finales del lote y cierre en la etapa fin
ee5cf5ce chore(TASK-090c): tarea en curso
14a31af4 merge(TASK-090c): develop en feature/task-090-f8-7-metricas-finales-de-cada-tarea-y-de para seguir con la parte
````

## Diff de tu dominio (5 fichero(s) de 6; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/lote/informe.rs b/crates/tc2/src/lote/informe.rs
index 70243f21..e33957d8 100644
--- a/crates/tc2/src/lote/informe.rs
+++ b/crates/tc2/src/lote/informe.rs
@@ -2,7 +2,8 @@
 //! como cuerpo del PR final y que imprime `tc2 lote --informe`.
 //!
 //! Puro: sale del diario, de lo que no entro en el plan (`fuera`) y de las
-//! filas de metricas de las tareas (rondas y tokens), sin E/S y sin reloj:
+//! filas de metricas de las tareas (rondas, tokens, hallazgos por severidad
+//! y `## Duracion`), sin E/S y sin reloj:
 //! el mismo diario con las mismas filas da el mismo texto, en cualquier
 //! orden de las filas. En español fijo (D-e3), como el cuerpo del PR de
 //! antes.
@@ -13,7 +14,8 @@
 //! transaccion, justo detras); las que no entraron; paradas; reanudaciones
 //! (`reanudado` y las ampliaciones de presupuesto); reconciliadas
 //! (`integrada` con `motivo: reconciliada`); totales (tokens de las tareas
-//! del manifiesto y tiempo de `lanzado` al ultimo evento); y lo que el
+//! del manifiesto, tiempo de `lanzado` al ultimo evento y error medio de la
+//! estimacion de las integradas con `## Duracion`, F8-7); y lo que el
 //! diario aun no registra, como «no disponible» (D4 de TASK-087). La parada
 //! `presupuesto-de-lote` no sale: no se anota (D-d5 de TASK-087d).
 
@@ -22,6 +24,7 @@ use std::collections::BTreeSet;
 use super::diario::{self, Diario, Evento};
 use crate::contrato::corto;
 use crate::metricas::Fila;
+use crate::metricas::agregado::calibracion_de;
 use crate::tarea::PREFIJO_LOTE;
 
 /// Una seccion sin filas.
@@ -31,8 +34,7 @@ const NINGUNA: &str = "ninguna\n";
 const SIN_DATO: &str = "-";
 
 /// Lo que el diario aun no registra, con quien lo traera.
-const NO_DISPONIBLE: &str = "- Hallazgos sin corregir: no disponible (TASK-058b).\n\
-- Contra develop: no disponible (F2-6).\n\
+const NO_DISPONIBLE: &str = "- Contra develop: no disponible (F2-6).\n\
 - Interferencias: no disponible.\n\
 - Commits ajenos aceptados (`ajeno-aceptado`): no disponible.\n";
 
@@ -43,6 +45,23 @@ pub fn informe(diario: &Diario, fuera: &[(String, &str)], filas: &[Fila]) -> Str
     let fila_de = |id: &str| filas.iter().find(|f| f.id == id);
     let rondas = |id: &str| cifra(fila_de(id).and_then(|f| f.rondas));
     let tokens = |id: &str| cifra(fila_de(id).and_then(Fila::tokens_total));
+    // Estimado y real de la fila `total` de su `## Duracion` (F8-7).
+    let total = |id: &str| {
+        fila_de(id)
+            .and_then(|f| f.duracion.as_ref())
+            .and_then(|d| d.fila("total"))
+            .map(|x| (x.estimado, x.real))
+    };
+    let estimado = |id: &str| cifra(total(id).map(|(e, _)| e));
+    let real = |id: &str| cifra(total(id).map(|(_, r)| r));
+    // CRITICO/IMPORTANTE/MENOR de sus informes de revision.
+    let hallazgos = |id: &str| {
+        cifra(
+            fila_de(id)
+                .and_then(|f| f.hallazgos.por_severidad)
+                .map(|[c, i, m, _]| format!("{c}/{i}/{m}")),
+        )
+    };
     let de = |clase: &'static str| diario.eventos.iter().filter(move |e| e.evento == clase);
     let id = |e: &Evento| cifra(e.id.as_deref());
     let sha = |e: &Evento| {
@@ -66,6 +85,12 @@ pub fn informe(diario: &Diario, fuera: &[(String, &str)], filas: &[Fila]) -> Str
         .filter(|t| !integradas.contains(t.as_str()) && !ids_apartadas.contains(t.as_str()))
         .count();
     let en_cascada: usize = apartadas.iter().map(|(_, _, deps)| deps.len()).sum();
+    // Una integrada que el lote ya cerro (etapa `fin`, TASK-090c) el plan la
+    // deja fuera como `cerrada`: entro, y no sale en «No entraron».
+    let fuera: Vec<&(String, &str)> = fuera
+        .iter()
+        .filter(|(t, _)| !integradas.contains(t.as_str()))
+        .collect();
 
     let mut s = format!("# Informe del lote `{}`\n\n", diario.nombre);
     s.push_str(&format!(
@@ -84,13 +109,31 @@ pub fn informe(diario: &Diario, fuera: &[(String, &str)], filas: &[Fila]) -> Str
     seccion(&mut s, "Terminadas");
     tabla(
         &mut s,
-        &["Tarea", "Rondas", "PR", "Head integrado", "Tokens"],
+        &[
+            "Tarea",
+            "Rondas",
+            "PR",
+            "Head integrado",
+            "Tokens",
+            "Estimado (min)",
+            "Real (min)",
+            "Hallazgos (C/I/M)",
+        ],
         de(diario::INTEGRADA)
             .filter(|e| !reconciliada(e))
             .filter_map(|e| {
                 let pr = format!("#{}", e.pr?);
                 let t = id(e);
-                Some(vec![t.clone(), rondas(&t), pr, sha(e), tokens(&t)])
+                Some(vec![
+                    t.clone(),
+                    rondas(&t),
+                    pr,
+                    sha(e),
+                    tokens(&t),
+                    estimado(&t),
+                    real(&t),
+                    hallazgos(&t),
+                ])
             })
             .collect(),
     );
@@ -173,6 +216,19 @@ pub fn informe(diario: &Diario, fuera: &[(String, &str)], filas: &[Fila]) -> Str
         ),
         None => "- Tiempo: no disponible (sin un `lanzado` legible en el diario).\n".to_owned(),
     });
+    // Todas las integradas, reconciliadas incluidas (P5a de TASK-090c).
+    let de_integradas: Vec<&Fila> = integradas.iter().filter_map(|t| fila_de(t)).collect();
+    let error = calibracion_de(&de_integradas, "total");
+    s.push_str(&match error.media {
+        Some(m) => format!(
+            "- Error medio de la estimacion: {} (relativo, |estimado - real| / real; {} de {} integradas con `## Duracion`).\n",
+            format!("{m:.2}").replace('.', ","),
+            error.n,
+            integradas.len(),
+        ),
+        None => "- Error medio de la estimacion: no disponible (ninguna integrada con `## Duracion`).\n"
+            .to_owned(),
+    });
 
     seccion(&mut s, "No disponible");
     s.push_str(NO_DISPONIBLE);
@@ -255,6 +311,7 @@ fn tabla(s: &mut String, cabecera: &[&str], filas: Vec<Vec<String>>) {
 #[cfg(test)]
 mod tests {
     use super::*;
+    use crate::estimacion::duracion::{Duracion, FilaDuracion};
     use crate::lote::diario::{Lanzar, Presupuesto};
 
     const T0: u64 = 1_800_000_000;
@@ -344,10 +401,10 @@ mod tests {
 
 ## Terminadas
 
-| Tarea | Rondas | PR | Head integrado | Tokens |
-|---|---|---|---|---|
-| TASK-001 | 2 | #3 | `bbbbbbbbbbbb` | 1300 |
-| TASK-002 | 1 | #5 | `cccccccccccc` | 500 |
+| Tarea | Rondas | PR | Head integrado | Tokens | Estimado (min) | Real (min) | Hallazgos (C/I/M) |
+|---|---|---|---|---|---|---|---|
+| TASK-001 | 2 | #3 | `bbbbbbbbbbbb` | 1300 | - | - | - |
+| TASK-002 | 1 | #5 | `cccccccccccc` | 500 | - | - | - |
 
 ## Apartadas
 
@@ -384,10 +441,10 @@ mod tests {
 
 - Tokens: 1850 (las 3 fases del frontmatter; sin registrar en 3 de 6 tareas).
 - Tiempo: 50 min, del lanzamiento al ultimo evento del diario, sin descontar paradas.
+- Error medio de la estimacion: no disponible (ninguna integrada con `## Duracion`).
 
 ## No disponible
 
-- Hallazgos sin corregir: no disponible (TASK-058b).
 - Contra develop: no disponible (F2-6).
 - Interferencias: no disponible.
 - Commits ajenos aceptados (`ajeno-aceptado`): no disponible.
@@ -441,10 +498,135 @@ mod tests {
             "{texto}"
         );
         assert_eq!(seccion_de(&texto, "No disponible"), NO_DISPONIBLE);
+    }
+
+    /// Lo de una fila de `## Duracion` (solo cuentan `fase`, los minutos y
+    /// el relativo).
+    fn fase(fase: &str, estimado: u64, real: u64, relativo: f64) -> FilaDuracion {
+        FilaDuracion {
+            fase: fase.to_owned(),
+            estimado,
+            real,
+            error: estimado.abs_diff(real),
+            relativo,
+            razon: 0.0,
+        }
+    }
+
+    /// Un lote de 5 para F8-7: TASK-001, TASK-002 y TASK-004 integradas con
+    /// PR, TASK-005 reconciliada y TASK-003 pendiente. `## Duracion`:
+    /// TASK-001 100/80 (0,25); TASK-002 60/120 (0,5) con un `agente` de
+    /// 9,0; TASK-005 1,0; TASK-004 solo con `motivo`. Hallazgos: TASK-001
+    /// 1/2/3 (y 0 sin severidad), TASK-002 sin dato.
+    fn lote_medido() -> (Diario, Vec<Fila>) {
+        let ids: Vec<String> = (1..=5).map(|n| format!("TASK-00{n}")).collect();
+        let mut d = Lanzar::nuevo("noche", &"a".repeat(40), &ids, T0).diario;
+        d.eventos.extend([
+            integrada(600, "TASK-001", 'b', Some(3)),
+            integrada(1200, "TASK-002", 'c', Some(5)),
+            integrada(1800, "TASK-004", 'e', Some(7)),
+            integrada(2400, "TASK-005", 'd', None),
+        ]);
+        let con = |id: &str, filas: Vec<FilaDuracion>, motivo: Option<&str>| {
+            let mut f = fila(id, Some(1), [None; 5]);
+            f.duracion = Some(Duracion {
+                filas,
+                motivo: motivo.map(str::to_owned),
+                sin_log: false,
+            });
+            f
+        };
+        let mut uno = con("TASK-001", vec![fase("total", 100, 80, 0.25)], None);
+        uno.hallazgos.por_severidad = Some([1, 2, 3, 0]);
+        let filas = vec![
+            uno,
+            con(
+                "TASK-002",
+                vec![fase("total", 60, 120, 0.5), fase("agente", 10, 1, 9.0)],
+                None,
+            ),
+            con("TASK-004", Vec::new(), Some("sin-cifras")),
+            con("TASK-005", vec![fase("total", 40, 20, 1.0)], None),
+        ];
+        (d, filas)
+    }
+
+    /// C1 de TASK-090c: los hallazgos de cada terminada salen de sus
+    /// informes como C/I/M, en ese orden; sin dato, `-` (no `0/0/0`); y ya
+    /// no figuran como «no disponible». Una integrada ya cerrada (que el
+    /// plan deja fuera como `cerrada`) no sale en «No entraron»; las demas
+    /// de fuera, si.
+    #[test]
+    fn terminadas_con_hallazgos_por_tarea() {
+        let (d, filas) = lote_medido();
+        let fuera = vec![
+            ("TASK-001".to_owned(), "cerrada"),
+            ("TASK-009".to_owned(), "plan-sin-firmar"),
+        ];
+        let texto = informe(&d, &fuera, &filas);
+        assert_eq!(
+            seccion_de(&texto, "No entraron"),
+            "| Tarea | Motivo |
+|---|---|
+| TASK-009 | plan-sin-firmar |
+",
+            "{texto}"
+        );
+        assert!(
+            texto.contains("; no entraron: 1; pendientes: 1."),
+            "{texto}"
+        );
+        let terminadas = seccion_de(&texto, "Terminadas");
+        assert!(
+            terminadas.contains("| TASK-001 | 1 | #3 | `bbbbbbbbbbbb` | - | 100 | 80 | 1/2/3 |"),
+            "{texto}"
+        );
+        assert!(
+            terminadas.contains("| TASK-002 | 1 | #5 | `cccccccccccc` | - | 60 | 120 | - |"),
+            "{texto}"
+        );
+        assert!(!texto.contains("Hallazgos sin corregir"), "{texto}");
+    }
+
+    /// C2 de TASK-090c: estimado y real de la fila `total` de cada terminada
+    /// (`-` si su `## Duracion` no trae cifras), y el error medio del lote
+    /// con todas las integradas, la reconciliada incluida: (0,25 + 0,5 +
+    /// 1,0) / 3 = 0,58 en 3 de 4 (TASK-004 no tiene cifras); la fila
+    /// `agente` no entra.
+    #[test]
+    fn terminadas_con_estimado_real_y_error_medio() {
+        let (d, filas) = lote_medido();
+        let texto = informe(&d, &[], &filas);
+        assert!(
+            seccion_de(&texto, "Terminadas")
+                .contains("| TASK-004 | 1 | #7 | `eeeeeeeeeeee` | - | - | - | - |"),
+            "{texto}"
+        );
         assert!(
-            texto.contains("- Hallazgos sin corregir: no disponible (TASK-058b).\n"),
+            seccion_de(&texto, "Totales").contains(
+                "- Error medio de la estimacion: 0,58 (relativo, |estimado - real| / real; 3 de 4 integradas con `## Duracion`).\n"
+            ),
+            "{texto}"
+        );
+    }
+
+    /// C2 de TASK-090c: sin ninguna `## Duracion` con cifras, el error medio
+    /// es «no disponible», nunca 0.
+    #[test]
+    fn error_medio_sin_duracion_es_no_disponible() {
+        let (d, mut filas) = lote_medido();
+        for f in &mut filas {
+            f.duracion = None;
+        }
+        let texto = informe(&d, &[], &filas);
+        let totales = seccion_de(&texto, "Totales");
+        assert!(
+            totales.contains(
+                "- Error medio de la estimacion: no disponible (ninguna integrada con `## Duracion`).\n"
+            ),
             "{texto}"
         );
+        assert!(!totales.contains("estimacion: 0"), "{texto}");
     }
 
     /// C3: dos llamadas con lo mismo dan el mismo texto; con las filas en
diff --git a/crates/tc2/src/lote/mod.rs b/crates/tc2/src/lote/mod.rs
index 8c87b45f..6c97ebfc 100644
--- a/crates/tc2/src/lote/mod.rs
+++ b/crates/tc2/src/lote/mod.rs
@@ -30,8 +30,15 @@
 //! - `final`: con todas integradas o apartadas (y alguna integrada), el PR
 //!   de `lote/<nombre>` contra `develop` (`pr-final`), con el informe del
 //!   lote ([`informe::informe`], TASK-087e) como cuerpo; sin ninguna
-//!   integrada, para con `nada-que-integrar`; `fin`: ya abierto, lo mergea
-//!   la persona.
+//!   integrada, para con `nada-que-integrar`;
+//! - `fin`: con el PR final abierto, lo mergea la persona; mientras el
+//!   `sha` de alguna `integrada` del diario no este en `origin/develop`,
+//!   `esperando motivo=merge-pr`. Tras el merge, cierra cada integrada con
+//!   la operacion de `finish` ([`Terminar`], sus mismas guardas, una
+//!   transaccion por tarea), que deja su `## Duracion` (F8-7, D6 y P1a de
+//!   TASK-090c): `cerradas=` y las rechazadas en `sin-cerrar=<id>:<motivo>`;
+//!   repetir converge (`sin-cambios`). Un merge con squash no deja esos
+//!   `sha` en `develop`: el lote se queda esperando y no cierra nada.
 //!
 //! Antes de cualquier paso, con el diario: si las tareas no son las del
 //! manifiesto, para (`manifiesto-cambiado`); si tiene una `parada` sin
@@ -81,7 +88,8 @@
 //!
 //! Linea: `lote <resultado> nombre= etapa= accion= [tarea=] [motivo=] [pr=]
 //! [orden=] [fuera=] [apartadas=] [parada=] [excede= gastado= tipica=
-//! presupuesto=] [reanudado=si] [reconciliadas=] [progreso=]` y, en
+//! presupuesto=] [reanudado=si] [reconciliadas=] [cerradas=]
+//! [sin-cerrar=] [progreso=]` y, en
 //! `etapa=tarea`, las claves de `auto`.
 
 pub mod diario;
@@ -93,6 +101,7 @@ mod primer_padre;
 use std::collections::{BTreeMap, BTreeSet};
 
 use crate::carril::Accion;
+use crate::ciclo::Terminar;
 use crate::contrato::{Informe, Resultado};
 use crate::estado::{self, Estado, Fallo, como_orden};
 use crate::git;
@@ -261,7 +270,7 @@ pub fn orden_informe(args: &[String], e: &revision::Entorno<'_>) -> (Informe, Op
 /// progreso. Sin diario, `rechazada motivo=sin-diario`.
 pub fn informe_en(e: &revision::Entorno<'_>, p: &Pedido) -> (Informe, Option<String>) {
     let r = Lote::nuevo(e, p).and_then(|l| match &l.diario {
-        Some(d) => Ok(informe::informe(d, &l.plan.fuera, &l.filas_del_lote())),
+        Some(d) => Ok(informe::informe(d, &l.plan.fuera, &l.filas_del_lote()?)),
         None => Err(sin_diario(&p.nombre)),
     });
     let (i, texto) = match r {
@@ -661,9 +670,7 @@ impl<'a> Lote<'a> {
             Paso::NadaQueIntegrar => {
                 Ok(self.con_plan(self.parar("nada-que-integrar", Mensaje::nuevo(&txt::NADA))))
             }
-            Paso::Fin(pr) => Ok(linea(Resultado::Esperando, "fin", Accion::Detener)
-                .con("motivo", "merge-pr")
-                .con("pr", pr.to_string())),
+            Paso::Fin(pr) => self.fin(pr),
         };
         i.map(marcar).map_err(marcar)
     }
@@ -960,12 +967,13 @@ impl<'a> Lote<'a> {
         )
     }
 
-    /// Las filas de metricas de las tareas del diario (rondas y tokens del
-    /// informe, TASK-087e), con los informes de `revision/` de cada una; sin
-    /// diario, ninguna.
-    fn filas_del_lote(&self) -> Vec<Fila> {
+    /// Las filas de metricas de las tareas del diario (rondas, tokens,
+    /// hallazgos y `## Duracion` del informe, TASK-087e y F8-7), las de
+    /// `tc2 metricas` ([`crate::metricas::fuente::fila_de_tarea`]); sin
+    /// diario, ninguna. Un informe de `revision/` que no se lee es un error.
+    fn filas_del_lote(&self) -> Result<Vec<Fila>, Informe> {
         let Some(d) = &self.diario else {
-            return Vec::new();
+            return Ok(Vec::new());
         };
         let rutas = self.vista.rutas();
         self.tareas
@@ -973,12 +981,69 @@ impl<'a> Lote<'a> {
             .filter(|(t, _)| d.tareas.contains(&t.id))
             .map(|(t, c)| {
                 let doc = Documento::Formato2(t.clone(), c.clone());
-                let informes = crate::metricas::fuente::informes_de(&rutas, &t.id);
-                crate::metricas::fila("", &doc, &informes)
+                crate::metricas::fuente::fila_de_tarea(&self.vista, &rutas, "", &t.id, &doc)
+                    .map_err(|f| f.informe(NOMBRE))
             })
             .collect()
     }
 
+    /// La etapa `fin` con el PR final `pr` (ver el doc del modulo): espera
+    /// al merge o cierra las integradas del diario con [`Terminar`].
+    fn fin(&self, pr: u64) -> Result<Informe, Informe> {
+        let Some(d) = &self.diario else {
+            return Err(sin_diario(&self.p.nombre));
+        };
+        let b = self.e.base;
+        let con_pr = |i: Informe| i.con("pr", pr.to_string());
+        let develop = git::en_origin("develop");
+        let mut ids: Vec<&str> = Vec::new();
+        let mut mergeado = false;
+        for e in d.eventos.iter().filter(|e| e.evento == diario::INTEGRADA) {
+            let (Some(id), Some(sha)) = (e.id.as_deref(), e.sha.as_deref()) else {
+                continue;
+            };
+            if !git::contiene(b.git, &self.principal, NOMBRE, sha, &develop)? {
+                mergeado = false;
+                break;
+            }
+            mergeado = true;
+            if !ids.contains(&id) {
+                ids.push(id);
+            }
+        }
+        if !mergeado {
+            return Ok(con_pr(
+                linea(Resultado::Esperando, "fin", Accion::Detener).con("motivo", "merge-pr"),
+            ));
+        }
+        let quien = (b.quien)()?;
+        let commits = crate::estimacion::commits_de(b.git, b.dir);
+        let (mut cerradas, mut sin_cerrar) = (Vec::new(), Vec::new());
+        for id in ids {
+            let op = Terminar::nueva(id, &quien, b.ahora).con_commits(commits.clone());
+            match self.escribir(&op) {
+                Ok(()) if op.escrito().is_some() => cerradas.push(id.to_owned()),
+                Ok(()) => {}
+                Err(i) => sin_cerrar.push(format!("{id}:{}", i.valor("motivo").unwrap_or("error"))),
+            }
+        }
+        let resultado = match (cerradas.is_empty(), sin_cerrar.is_empty()) {
+            (true, true) => Resultado::SinCambios,
+            (true, false) => Resultado::Rechazada,
+            _ => Resultado::Ok,
+        };
+        let mut i = con_pr(linea(resultado, "fin", Accion::Detener));
+        if !cerradas.is_empty() {
+            i = i.con_lista("cerradas", cerradas);
+        }
+        if !sin_cerrar.is_empty() {
+            i = i
+                .con("motivo", "sin-cerrar")
+                .con_lista("sin-cerrar", sin_cerrar);
+        }
+        Ok(i)
+    }
+
     /// El PR de `lote/<nombre>` contra `develop` con el agente; lo mergea la
     /// persona (`merge-pr`, F1-6 decision 4). El cuerpo es el informe del
     /// lote (D-e1 de TASK-087e, que revoca la Dc3 de TASK-087b: tambien las
@@ -989,7 +1054,7 @@ impl<'a> Lote<'a> {
             return Err(sin_diario(&self.p.nombre));
         };
         diario.eventos.extend_from_slice(anotadas);
-        let cuerpo = informe::informe(&diario, &self.plan.fuera, &self.filas_del_lote());
+        let cuerpo = informe::informe(&diario, &self.plan.fuera, &self.filas_del_lote()?);
         let p = (self.e.conectar)()?;
         let titulo = format!("Lote {}: {} tareas", self.p.nombre, integradas.len());
         let r = p.abrir_pr(&self.rama, "develop", &titulo, &cuerpo);
diff --git a/crates/tc2/src/metricas/agregado.rs b/crates/tc2/src/metricas/agregado.rs
index 3f86ccef..a550a6bf 100644
--- a/crates/tc2/src/metricas/agregado.rs
+++ b/crates/tc2/src/metricas/agregado.rs
@@ -75,7 +75,7 @@ pub(crate) fn calibracion(relativos: &[f64]) -> Calibracion {
 
 /// La calibracion de la fila `fase` de la `## Duracion` de `filas`; las que
 /// no la tienen (sin seccion, o solo con `motivo`) no cuentan.
-fn calibracion_de(filas: &[&Fila], fase: &str) -> Calibracion {
+pub(crate) fn calibracion_de(filas: &[&Fila], fase: &str) -> Calibracion {
     let relativos: Vec<f64> = filas
         .iter()
         .filter_map(|f| f.duracion.as_ref()?.fila(fase).map(|x| x.relativo))
diff --git a/crates/tc2/src/metricas/fuente.rs b/crates/tc2/src/metricas/fuente.rs
index 49376d12..ae817d47 100644
--- a/crates/tc2/src/metricas/fuente.rs
+++ b/crates/tc2/src/metricas/fuente.rs
@@ -210,16 +210,6 @@ pub(crate) fn revision_de(rutas: &[String], carpeta: &str) -> Vec<String> {
         .collect()
 }
 
-/// Los nombres como referencias (informe del lote, TASK-087e).
-pub(crate) fn informes_de<'r>(rutas: &'r [String], carpeta: &str) -> Vec<&'r str> {
-    let prefijo = format!("{carpeta}/revision/");
-    rutas
-        .iter()
-        .filter_map(|r| r.strip_prefix(&prefijo))
-        .filter(|n| !n.contains('/'))
-        .collect()
-}
-
 #[cfg(test)]
 #[allow(clippy::unwrap_used)]
 mod tests {
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-090c/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-090c/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-090c/tarea.md                                    | 8 +++++++-
 3 files changed, 7 insertions(+), 1 deletion(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/lote.rs"
````

````
crates/tc2/tests/lote.rs | 213 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 1 file changed, 213 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `fase` (crates/tc2/src/lote/informe.rs:505) ~ `fase` (crates/tc2/src/auto/fase.rs:33), `fase` (crates/tc2/src/auto/mod.rs:330), `Fase` (crates/tc2/src/carril.rs:163) y 5 mas
- `fin` (crates/tc2/src/lote/mod.rs:992) ~ `fin` (crates/tc2/src/progreso/lote.rs:189), `Fin` (crates/tc2/src/verificacion/ejecutar.rs:295)
- `calibracion_de` (crates/tc2/src/metricas/agregado.rs:78) ~ `Calibracion` (crates/tc2/src/metricas/agregado.rs:46), `calibracion` (crates/tc2/src/metricas/agregado.rs:59)

