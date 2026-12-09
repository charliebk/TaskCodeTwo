# Peticion de revision — TASK-090b (ronda 1)

- Tarea: TASK-090b — calibracion en el informe por version (parte b de TASK-090)
- Rama revisada: feature/task-090-f8-7-metricas-finales-de-cada-tarea-y-de
- Rama base: develop
- Commit revisado (HEAD): 5c833833e86c8d598b58b7725fc33b5f3b89dc24
- Fecha: 2026-12-09
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-090b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-090b/tarea.md
- tareas/03-en-revision/TASK-090b/planificacion/
- crates/tc2/src/lote/informe.rs
- crates/tc2/src/metricas/agregado.rs
- crates/tc2/src/metricas/fila.rs
- crates/tc2/src/metricas/informe.rs
- crates/tc2/src/metricas/mod.rs
- crates/tc2/src/metricas/resumen.rs
- crates/tc2/src/terminar/mod.rs

## Commits a revisar (git log develop..HEAD)

````
5c833833 chore(TASK-090b): autorrevision
f977277f feat(TASK-090b): calibracion de la estimacion en el informe por version
13535d9b chore(TASK-090b): tarea en curso
a1c1cc67 merge(TASK-090b): develop en feature/task-090-f8-7-metricas-finales-de-cada-tarea-y-de para seguir con la parte
````

## Diff de tu dominio (7 fichero(s) de 7; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/lote/informe.rs b/crates/tc2/src/lote/informe.rs
index 80c61cb5..70243f21 100644
--- a/crates/tc2/src/lote/informe.rs
+++ b/crates/tc2/src/lote/informe.rs
@@ -260,24 +260,9 @@ mod tests {
     const T0: u64 = 1_800_000_000;
 
     fn fila(id: &str, rondas: Option<u32>, tokens: [Option<u64>; 5]) -> Fila {
-        Fila {
-            proyecto: String::new(),
-            id: id.to_owned(),
-            estado: "en-curso".to_owned(),
-            version_cierre: None,
-            dia_cierre: None,
-            total_min: None,
-            diseno_min: None,
-            curso_min: None,
-            revision_min: None,
-            rondas,
-            tokens,
-            hallazgos: crate::metricas::hallazgos::ResumenHallazgos::default(),
-            veredicto_ronda1: None,
-            a_la_primera: false,
-            carril: None,
-            acierto: Default::default(),
-        }
+        let mut x = crate::metricas::fila::fila_vacia("", id, "en-curso", tokens);
+        x.rondas = rondas;
+        x
     }
 
     fn evento(clase: &str, s: u64, id: Option<&str>, motivo: Option<&str>) -> Evento {
diff --git a/crates/tc2/src/metricas/agregado.rs b/crates/tc2/src/metricas/agregado.rs
index 925b28fc..09885f43 100644
--- a/crates/tc2/src/metricas/agregado.rs
+++ b/crates/tc2/src/metricas/agregado.rs
@@ -8,11 +8,15 @@
 //! - tokens por fase: suma, cuantas tienen dato y media redondeada a la
 //!   unidad (`None` sin ninguna: sin dato no es 0);
 //! - y ademas (la tabla de EFECTO): la mediana de plan a finish de las que
-//!   tienen ese dato.
+//!   tienen ese dato;
+//! - y la calibracion de la estimacion (F8-7; ADR F1-17, punto 4) con el
+//!   error relativo de la `## Duracion` de cada tarea: la del modelo (fila
+//!   `total`) y la del agente (fila `agente`).
 //!
 //! Puro.
 
 use super::fila::Fila;
+use crate::estimacion::estimar::{P80, cuantil};
 use crate::estimacion::mediana;
 use crate::tarea::TERMINADA;
 
@@ -27,6 +31,56 @@ pub struct CifraTokens {
     pub media: Option<f64>,
 }
 
+/// Cuantil del p90 de la calibracion (ADR F1-17, punto 4).
+const P90: f64 = 0.9;
+
+/// Error relativo hasta el que una estimacion cuenta «dentro de ±50 %»
+/// (inclusivo, E3 de TASK-090b).
+const DENTRO: f64 = 0.5;
+
+/// La calibracion de unos errores relativos (|estimado - real| / real):
+/// sin ninguno, n 0 y el resto `None` (sin dato no es 0).
+#[derive(Debug, Clone, Copy, PartialEq, Default)]
+pub struct Calibracion {
+    /// Cuantos errores.
+    pub n: usize,
+    /// Media, mediana, p80 y p90, con dos decimales (fraccion, E2).
+    pub media: Option<f64>,
+    pub mediana: Option<f64>,
+    pub p80: Option<f64>,
+    pub p90: Option<f64>,
+    /// Porcentaje (un decimal) con error de [`DENTRO`] o menos.
+    pub pct_dentro_50: Option<f64>,
+}
+
+/// La [`Calibracion`] de `relativos` (F8-7; la reutiliza el lote).
+pub(crate) fn calibracion(relativos: &[f64]) -> Calibracion {
+    let n = relativos.len();
+    if n == 0 {
+        return Calibracion::default();
+    }
+    let dos = |x: Option<f64>| x.map(|v| redondeo(v, 2));
+    let dentro = relativos.iter().filter(|r| **r <= DENTRO).count();
+    Calibracion {
+        n,
+        media: dos(Some(relativos.iter().sum::<f64>() / n as f64)),
+        mediana: dos(mediana(relativos)),
+        p80: dos(cuantil(relativos, P80)),
+        p90: dos(cuantil(relativos, P90)),
+        pct_dentro_50: Some(redondeo(dentro as f64 / n as f64 * 100.0, 1)),
+    }
+}
+
+/// La calibracion de la fila `fase` de la `## Duracion` de `filas`; las que
+/// no la tienen (sin seccion, o solo con `motivo`) no cuentan.
+fn calibracion_de(filas: &[&Fila], fase: &str) -> Calibracion {
+    let relativos: Vec<f64> = filas
+        .iter()
+        .filter_map(|f| f.duracion.as_ref()?.fila(fase).map(|x| x.relativo))
+        .collect();
+    calibracion(&relativos)
+}
+
 /// Un grupo de tareas terminadas con la misma version de cierre.
 #[derive(Debug, Clone, PartialEq)]
 pub struct GrupoVersion {
@@ -55,6 +109,10 @@ pub struct GrupoVersion {
     pub sin_tabla_hallazgos: usize,
     /// Suma de hallazgos por severidad de las tareas con tabla.
     pub hallazgos_por_severidad: [u32; 4],
+    /// Calibracion de la estimacion del modelo (fila `total`, F8-7).
+    pub calibracion_modelo: Calibracion,
+    /// Calibracion de la del agente (fila `agente`, F8-7).
+    pub calibracion_agente: Calibracion,
 }
 
 /// `x` redondeado a `decimales` como `Math.round` de taskctl (a la mitad,
@@ -119,6 +177,8 @@ fn resumen(version: Option<String>, filas: &[&Fila]) -> GrupoVersion {
         con_hallazgos: con_tabla.len(),
         sin_tabla_hallazgos: revisadas.len().saturating_sub(con_tabla.len()),
         hallazgos_por_severidad,
+        calibracion_modelo: calibracion_de(filas, "total"),
+        calibracion_agente: calibracion_de(filas, "agente"),
     }
 }
 
@@ -152,28 +212,15 @@ pub fn por_version(filas: &[Fila]) -> Vec<GrupoVersion> {
 
 #[cfg(test)]
 mod tests {
-    use super::super::hallazgos::ResumenHallazgos;
+    use super::super::fila::fila_vacia;
     use super::*;
 
     fn f(version: Option<&str>, estado: &str, total: Option<f64>, rondas: Option<u32>) -> Fila {
-        Fila {
-            proyecto: "p".to_owned(),
-            id: "TASK-001".to_owned(),
-            estado: estado.to_owned(),
-            version_cierre: version.map(str::to_owned),
-            dia_cierre: None,
-            total_min: total,
-            diseno_min: None,
-            curso_min: None,
-            revision_min: None,
-            rondas,
-            tokens: [None, Some(3), None, None, None],
-            hallazgos: ResumenHallazgos::default(),
-            veredicto_ronda1: None,
-            a_la_primera: false,
-            carril: None,
-            acierto: Default::default(),
-        }
+        let mut x = fila_vacia("p", "TASK-001", estado, [None, Some(3), None, None, None]);
+        x.version_cierre = version.map(str::to_owned);
+        x.total_min = total;
+        x.rondas = rondas;
+        x
     }
 
     /// Orden semver (0.9 antes que 0.10, la prerelease antes), solo las
diff --git a/crates/tc2/src/metricas/fila.rs b/crates/tc2/src/metricas/fila.rs
index 3ceade02..978ad575 100644
--- a/crates/tc2/src/metricas/fila.rs
+++ b/crates/tc2/src/metricas/fila.rs
@@ -22,6 +22,7 @@
 //!
 //! Puro: no lee git ni ficheros.
 
+use crate::estimacion::duracion::{self, Duracion};
 use crate::estimacion::real::{Paso, sin_pausas, ventanas_pausa};
 use crate::hallazgos::InformeTarea;
 use crate::tarea::{Cuerpo, Documento, FilaTransicion};
@@ -79,6 +80,9 @@ pub struct Fila {
     pub carril: Option<String>,
     /// Lo que se cruza para medir el acierto de la eleccion (F8-6).
     pub acierto: DatosAcierto,
+    /// `## Duracion` de la tarea (F8-7): la estimacion guardada frente al
+    /// real al cerrar; `None` en formato 1 o sin la seccion.
+    pub duracion: Option<Duracion>,
 }
 
 impl Fila {
@@ -158,6 +162,11 @@ pub fn fila(proyecto: &str, doc: &Documento, informes: &[&str]) -> Fila {
         Documento::Formato2(t, c) => (&t.id, &t.estado, t.tokens_por_fase(), c, t.carril.clone()),
     };
     let mut f = fila_vacia(proyecto, id, estado, tokens);
+    // `## Duracion` la escribe `finish` de la 2.0 (F8-7): en formato 1 no
+    // hay, aunque un texto lo imite.
+    if let Documento::Formato2(..) = doc {
+        f.duracion = duracion::leer(cuerpo);
+    }
     f.carril = carril;
     f.acierto.eleccion = eleccion(doc);
     f.acierto.tokens_revisora = tokens_por_revisora(cuerpo);
@@ -189,6 +198,7 @@ pub(crate) fn fila_vacia(proyecto: &str, id: &str, estado: &str, tokens: [Option
         a_la_primera: false,
         carril: None,
         acierto: DatosAcierto::default(),
+        duracion: None,
     }
 }
 
@@ -317,6 +327,33 @@ pub(crate) mod tests {
         crate::tarea::leer(&md_016(filas))
     }
 
+    /// TASK-090b, criterio 1: la fila lleva la `## Duracion` de una tarea
+    /// 2.0; sin la seccion, `None`; en formato 1, `None` aunque la traiga.
+    #[test]
+    fn fila_lee_duracion_solo_en_formato_2() -> Result<(), Box<dyn std::error::Error>> {
+        let seccion = "\n## Duracion\n\n| fase | estimado_min | real_min | error_min | relativo | razon |\n|---|---|---|---|---|---|\n| total | 96 | 70 | 26 | 0.37 | 1.37 |\n| agente | 60 | 70 | 10 | 0.14 | 0.86 |\n";
+        let sin = crate::estado::prueba::md(
+            "TASK-001",
+            "terminada",
+            None,
+            crate::estado::prueba::Extra::default(),
+        );
+        let con = sin.replace("## Transiciones", &format!("{seccion}\n## Transiciones"));
+        let f = fila("p", &crate::tarea::leer(&con)?, &[]);
+        let d = f.duracion.ok_or("sin duracion")?;
+        let fases: Vec<(&str, f64)> = d
+            .filas
+            .iter()
+            .map(|x| (x.fase.as_str(), x.relativo))
+            .collect();
+        assert_eq!(fases, [("total", 0.37), ("agente", 0.14)]);
+        assert_eq!(fila("p", &crate::tarea::leer(&sin)?, &[]).duracion, None);
+        let v1 = md_016(&[]).replace("## Transiciones", &format!("{seccion}\n## Transiciones"));
+        assert!(v1.contains("## Duracion"), "{v1}");
+        assert_eq!(fila("p", &crate::tarea::leer(&v1)?, &[]).duracion, None);
+        Ok(())
+    }
+
     /// Criterio 1: un hueco de 3 h sin eventos con una pausa de 1 h dentro
     /// cuenta 120 min (calendario, sin el tope de 45 de la estimacion), mas
     /// el resto de tramos.
diff --git a/crates/tc2/src/metricas/informe.rs b/crates/tc2/src/metricas/informe.rs
index a870aa98..1821252b 100644
--- a/crates/tc2/src/metricas/informe.rs
+++ b/crates/tc2/src/metricas/informe.rs
@@ -123,6 +123,42 @@ pub const CIFRAS: &[(&str, Extractor)] = &[
     ("tokens_revision_media", |g| tokens(g, 2)),
     ("tokens_verificacion_media", |g| tokens(g, 3)),
     ("tokens_operaciones_git_media", |g| tokens(g, 4)),
+    // Calibracion de la estimacion (F8-7; ADR F1-17, punto 4): del modelo
+    // y del agente, cada una con su n delante.
+    ("estimacion_n", |g| Some(g.calibracion_modelo.n as f64)),
+    ("estimacion_error_medio_relativo", |g| {
+        g.calibracion_modelo.media
+    }),
+    ("estimacion_error_mediana_relativo", |g| {
+        g.calibracion_modelo.mediana
+    }),
+    ("estimacion_error_p80_relativo", |g| {
+        g.calibracion_modelo.p80
+    }),
+    ("estimacion_error_p90_relativo", |g| {
+        g.calibracion_modelo.p90
+    }),
+    ("estimacion_pct_dentro_50", |g| {
+        g.calibracion_modelo.pct_dentro_50
+    }),
+    ("estimacion_agente_n", |g| {
+        Some(g.calibracion_agente.n as f64)
+    }),
+    ("estimacion_agente_error_medio_relativo", |g| {
+        g.calibracion_agente.media
+    }),
+    ("estimacion_agente_error_mediana_relativo", |g| {
+        g.calibracion_agente.mediana
+    }),
+    ("estimacion_agente_error_p80_relativo", |g| {
+        g.calibracion_agente.p80
+    }),
+    ("estimacion_agente_error_p90_relativo", |g| {
+        g.calibracion_agente.p90
+    }),
+    ("estimacion_agente_pct_dentro_50", |g| {
+        g.calibracion_agente.pct_dentro_50
+    }),
 ];
 
 /// El grupo de `version` y el anterior en `grupos` (en el orden de
@@ -284,6 +320,7 @@ pub fn informe(
 #[cfg(test)]
 mod tests {
     use super::super::fila::FASES_TOKENS;
+    use super::super::fila::fila_vacia;
     use super::super::hallazgos::ResumenHallazgos;
     use super::*;
 
@@ -296,24 +333,11 @@ mod tests {
     }
 
     fn f(id: &str, version: Option<&str>, total: Option<f64>, carril: Option<&str>) -> Fila {
-        Fila {
-            proyecto: "p".to_owned(),
-            id: id.to_owned(),
-            estado: TERMINADA.to_owned(),
-            version_cierre: version.map(str::to_owned),
-            dia_cierre: None,
-            total_min: total,
-            diseno_min: None,
-            curso_min: None,
-            revision_min: None,
-            rondas: None,
-            tokens: [None; 5],
-            hallazgos: ResumenHallazgos::default(),
-            veredicto_ronda1: None,
-            a_la_primera: false,
-            carril: carril.map(str::to_owned),
-            acierto: Default::default(),
-        }
+        let mut x = fila_vacia("p", id, TERMINADA, [None; 5]);
+        x.version_cierre = version.map(str::to_owned);
+        x.total_min = total;
+        x.carril = carril.map(str::to_owned);
+        x
     }
 
     fn cifra<'a>(i: &'a InformeVersion, nombre: &str) -> Option<&'a Cifra> {
@@ -540,4 +564,89 @@ mod tests {
             ("pendiente", "pendiente")
         );
     }
+
+    /// La fila `id` de `version` con una `## Duracion` de filas `total` y
+    /// `agente` con esos relativos (las que vienen), o solo con motivo.
+    fn con_duracion(id: &str, version: &str, total: Option<f64>, agente: Option<f64>) -> Fila {
+        use crate::estimacion::duracion::{Duracion, FilaDuracion};
+        let fila_de = |fase: &str, relativo: f64| FilaDuracion {
+            fase: fase.to_owned(),
+            estimado: 0,
+            real: 0,
+            error: 0,
+            relativo,
+            razon: 0.0,
+        };
+        let mut x = f(id, Some(version), None, None);
+        let filas: Vec<FilaDuracion> = [("total", total), ("agente", agente)]
+            .into_iter()
+            .filter_map(|(fase, r)| r.map(|r| fila_de(fase, r)))
+            .collect();
+        let motivo = filas.is_empty().then(|| "sin-real:sin-review".to_owned());
+        x.duracion = Some(Duracion {
+            filas,
+            motivo,
+            sin_log: false,
+        });
+        x
+    }
+
+    /// TASK-090b, criterio 2: la calibracion de la version, del modelo
+    /// (fila `total`) y del agente; los relativos dan cifras distintas para
+    /// media (0,6), mediana (0,5), p80 (0,7) y p90 (1,5); 0,5 cuenta dentro
+    /// de ±50 % (E3, inclusivo); una `## Duracion` con solo motivo no entra
+    /// en n; el delta frente a la anterior.
+    #[test]
+    fn informe_calibracion_del_modelo_y_del_agente() {
+        let filas = vec![
+            con_duracion("TASK-001", "1.1.0", Some(0.1), Some(0.1)),
+            con_duracion("TASK-002", "1.1.0", Some(0.2), None),
+            con_duracion("TASK-003", "1.1.0", Some(0.5), Some(0.3)),
+            con_duracion("TASK-004", "1.1.0", Some(0.7), None),
+            con_duracion("TASK-005", "1.1.0", Some(1.5), None),
+            con_duracion("TASK-006", "1.1.0", None, None),
+            con_duracion("TASK-007", "1.0.0", Some(3.0), None),
+        ];
+        let i = informe(&filas, "1.1.0", &[], false, &[]);
+        let i = i.as_ref();
+        let v = |n: &str| i.and_then(|i| cifra(i, n)).and_then(|c| c.actual);
+        assert_eq!(v("estimacion_n"), Some(5.0));
+        assert_eq!(v("estimacion_error_medio_relativo"), Some(0.6));
+        assert_eq!(v("estimacion_error_mediana_relativo"), Some(0.5));
+        assert_eq!(v("estimacion_error_p80_relativo"), Some(0.7));
+        assert_eq!(v("estimacion_error_p90_relativo"), Some(1.5));
+        assert_eq!(v("estimacion_pct_dentro_50"), Some(60.0));
+        assert_eq!(v("estimacion_agente_n"), Some(2.0));
+        assert_eq!(v("estimacion_agente_error_medio_relativo"), Some(0.2));
+        assert_eq!(v("estimacion_agente_error_p90_relativo"), Some(0.3));
+        assert_eq!(v("estimacion_agente_pct_dentro_50"), Some(100.0));
+        let delta = i
+            .and_then(|i| cifra(i, "estimacion_error_medio_relativo"))
+            .and_then(Cifra::delta);
+        assert_eq!(delta, Some(-2.4));
+    }
+
+    /// TASK-090b, criterio 2: sin ninguna `## Duracion` con filas (una sin
+    /// la seccion y otra con solo motivo), n 0 y las diez cifras `None`
+    /// (`—` al pintar), nunca 0.
+    #[test]
+    fn informe_sin_duracion_es_guion() {
+        let filas = vec![
+            f("TASK-001", Some("1.1.0"), None, None),
+            con_duracion("TASK-002", "1.1.0", None, None),
+        ];
+        let i = informe(&filas, "1.1.0", &[], false, &[]);
+        let cifras: Vec<(String, Option<f64>)> = i
+            .map(|i| i.cifras)
+            .unwrap_or_default()
+            .into_iter()
+            .filter(|c| c.nombre.starts_with("estimacion_"))
+            .map(|c| (c.nombre, c.actual))
+            .collect();
+        assert_eq!(cifras.len(), 12, "{cifras:?}");
+        for (nombre, actual) in &cifras {
+            let esperado = nombre.ends_with("_n").then_some(0.0);
+            assert_eq!(*actual, esperado, "{nombre}");
+        }
+    }
 }
diff --git a/crates/tc2/src/metricas/mod.rs b/crates/tc2/src/metricas/mod.rs
index b9392f54..0d3f24a4 100644
--- a/crates/tc2/src/metricas/mod.rs
+++ b/crates/tc2/src/metricas/mod.rs
@@ -1124,6 +1124,73 @@ mod tests {
         Ok(())
     }
 
+    /// TASK-090b, criterio 3: el JSON de `--informe` lleva las cifras de
+    /// calibracion en `cifras` (`null` sin dato, como el agente aqui), y la
+    /// tabla pinta `—` donde no hay dato.
+    #[test]
+    fn informe_json_lleva_la_calibracion() -> Result<(), serde_json::Error> {
+        use crate::estimacion::duracion::{Duracion, FilaDuracion};
+        let tarea = |id: &str, relativo: Option<f64>| {
+            let mut f = fila::fila_vacia("p", id, "terminada", [None; 5]);
+            f.version_cierre = Some("1.1.0".to_owned());
+            f.duracion = relativo.map(|relativo| Duracion {
+                filas: vec![FilaDuracion {
+                    fase: "total".to_owned(),
+                    estimado: 0,
+                    real: 0,
+                    error: 0,
+                    relativo,
+                    razon: 0.0,
+                }],
+                ..Duracion::default()
+            });
+            f
+        };
+        let filas = vec![
+            tarea("A", Some(0.2)),
+            tarea("B", Some(0.4)),
+            tarea("C", None),
+        ];
+        let informes = informes_de(
+            &filas,
+            &["p".to_owned()],
+            &[PathBuf::from("no-existe")],
+            "1.1.0",
+            &[],
+            &[],
+        );
+        let base = || Informe::nuevo(NOMBRE, Resultado::Ok);
+        let json = salida_informe(base(), "1.1.0", &informes, &filas, true, Idioma::Es).stdout;
+        let v: Value = serde_json::from_str(&json)?;
+        let actual = |nombre: &str| {
+            v["informe"][0]["cifras"]
+                .as_array()
+                .and_then(|c| c.iter().find(|x| x["nombre"] == nombre))
+                .map(|x| x["actual"].clone())
+        };
+        assert_eq!(actual("estimacion_n"), Some(json!(2.0)), "{v}");
+        assert_eq!(
+            actual("estimacion_error_medio_relativo"),
+            Some(json!(0.3)),
+            "{v}"
+        );
+        assert_eq!(
+            actual("estimacion_agente_error_p90_relativo"),
+            Some(Value::Null),
+            "{v}"
+        );
+        let texto = salida_informe(base(), "1.1.0", &informes, &filas, false, Idioma::Es).stdout;
+        assert!(
+            texto.contains("| p | estimacion_agente_error_medio_relativo | — | — | — |\n"),
+            "{texto}"
+        );
+        assert!(
+            texto.contains("| p | estimacion_error_medio_relativo | — | 0,3 | — |\n"),
+            "{texto}"
+        );
+        Ok(())
+    }
+
     /// TASK-089c, criterio 1 (IMP-1 y MEN-1 de la ronda 1): `salida_informe`
     /// recibe las tareas de todas las versiones y su bloque de acierto solo
     /// ve las de la del informe. En 1.1.0 sonnet rinde peor con diferencia
diff --git a/crates/tc2/src/metricas/resumen.rs b/crates/tc2/src/metricas/resumen.rs
index b18a66f5..7b525c08 100644
--- a/crates/tc2/src/metricas/resumen.rs
+++ b/crates/tc2/src/metricas/resumen.rs
@@ -26,11 +26,11 @@ pub struct Resumen {
 }
 
 impl Resumen {
-    /// El de la tarea de `fila` con su `## Duracion` ([`crate::estimacion::duracion::leer`]).
-    pub fn de(fila: &Fila, duracion: Option<Duracion>) -> Self {
+    /// El de la tarea de `fila`, con su `## Duracion` ([`Fila::duracion`]).
+    pub fn de(fila: &Fila) -> Self {
         Self {
             id: fila.id.clone(),
-            duracion,
+            duracion: fila.duracion.clone(),
             tokens: fila.tokens_total(),
             rondas: fila.rondas,
             hallazgos: fila.hallazgos.por_severidad.map(|[c, i, m, _]| [c, i, m]),
@@ -148,7 +148,8 @@ mod tests {
         );
         f.rondas = Some(2);
         f.hallazgos.por_severidad = Some([0, 1, 3, 0]);
-        Resumen::de(&f, duracion)
+        f.duracion = duracion;
+        Resumen::de(&f)
     }
 
     /// TASK-090a, criterio 4: en texto, el resumen va detras de la linea de
diff --git a/crates/tc2/src/terminar/mod.rs b/crates/tc2/src/terminar/mod.rs
index cac79e9b..fcc834b7 100644
--- a/crates/tc2/src/terminar/mod.rs
+++ b/crates/tc2/src/terminar/mod.rs
@@ -97,10 +97,9 @@ fn resumen_de(vista: &dyn estado::Estado, op: &Terminar, id: &str) -> Option<Res
         Some(x) => x,
         None => estado::tarea_de(vista, id).ok()?,
     };
-    let duracion = estimacion::duracion::leer(&c);
     let doc = crate::tarea::Documento::Formato2(t, c);
     let fila = fila_de_tarea(vista, &vista.rutas(), "", id, &doc).ok()?;
-    Some(Resumen::de(&fila, duracion))
+    Some(Resumen::de(&fila))
 }
 
 fn paso(e: &revision::Entorno<'_>, id: &str) -> Result<(Informe, Option<Resumen>), Informe> {
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-090b/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-090b/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-090b/tarea.md                                    | 8 +++++++-
 3 files changed, 7 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `Calibracion` (crates/tc2/src/metricas/agregado.rs:44) ~ `calibracion` (crates/tc2/src/metricas/agregado.rs:57)
- `Calibracion` (crates/tc2/src/metricas/agregado.rs:44) ~ `calibracion_de` (crates/tc2/src/metricas/agregado.rs:76)
- `calibracion` (crates/tc2/src/metricas/agregado.rs:57) ~ `calibracion_de` (crates/tc2/src/metricas/agregado.rs:76)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `Calibracion` (crates/tc2/src/metricas/agregado.rs:44) ~ `Verificacion` (crates/tc2/src/config/mod.rs:103): 100 %
- `Calibracion` (crates/tc2/src/metricas/agregado.rs:44) ~ `Estimacion` (crates/tc2/src/estimacion/estimar.rs:83): 100 %
- `Calibracion` (crates/tc2/src/metricas/agregado.rs:44) ~ `Decision` (crates/tc2/src/hallazgos/ronda.rs:46): 100 %
- `Calibracion` (crates/tc2/src/metricas/agregado.rs:44) ~ `Respuesta` (crates/tc2/src/plataforma/http.rs:133): 100 %
- `Calibracion` (crates/tc2/src/metricas/agregado.rs:44) ~ `AnotacionRevision` (crates/tc2/src/revision/operacion.rs:41): 100 %
- `Calibracion` (crates/tc2/src/metricas/agregado.rs:44) ~ `Muestra` (crates/tc2/src/estimacion/historico.rs:263): 88 %

