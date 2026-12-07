# Peticion de revision — TASK-058a (ronda 1)

- Tarea: TASK-058a — nucleo metricas, fuente de la 0.16 y orden (parte a de TASK-058)
- Rama revisada: feature/task-058-f8-1-metricas-tiempo-por-fase-rondas-hal
- Rama base: develop
- Commit revisado (HEAD): 688672ae0a33fa53f61465a6dd0740b3729a9d83
- Fecha: 2026-12-01
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-058a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-058a/tarea.md
- tareas/03-en-revision/TASK-058a/planificacion/
- crates/tc2/src/estimacion/real.rs
- crates/tc2/src/i18n/catalogo/metricas.rs
- crates/tc2/src/i18n/catalogo/mod.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/metricas/agregado.rs
- crates/tc2/src/metricas/fila.rs
- crates/tc2/src/metricas/fuente.rs
- crates/tc2/src/metricas/mod.rs
- crates/tc2/src/tarea/cuerpo.rs
- crates/tc2/tests/metricas.rs

## Commits a revisar (git log develop..HEAD)

````
688672ae docs(TASK-058a): autorrevision
51401e4f feat(TASK-058a): tc2 metricas por version con la fuente de la 0.16
e8f2499a chore(TASK-058a): tarea en curso
````

## Diff de tu dominio (10 fichero(s) de 12; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/estimacion/real.rs b/crates/tc2/src/estimacion/real.rs
index 7f47be09..689b62a5 100644
--- a/crates/tc2/src/estimacion/real.rs
+++ b/crates/tc2/src/estimacion/real.rs
@@ -175,6 +175,27 @@ pub fn ventanas_pausa(transiciones: &[Paso]) -> Vec<(i64, i64)> {
     v
 }
 
+/// Minutos de calendario de `ini` a `fin` sin la union de las `pausas` que
+/// caen dentro, y sin tope (la cifra de la 0.16 para F8-1, TASK-086 de
+/// taskctl: `duracionSinPausas`). `None` si `fin` es anterior a `ini`.
+pub fn sin_pausas(ini: i64, fin: i64, pausas: &[(i64, i64)]) -> Option<f64> {
+    if fin < ini {
+        return None;
+    }
+    let mut dentro: Vec<(i64, i64)> = pausas
+        .iter()
+        .map(|(a, b)| ((*a).max(ini), (*b).min(fin)))
+        .filter(|(a, b)| a < b)
+        .collect();
+    dentro.sort_unstable();
+    let (mut pausado, mut hasta) = (0, ini);
+    for (a, b) in dentro {
+        pausado += b - a.max(hasta).min(b);
+        hasta = hasta.max(b);
+    }
+    Some((fin - ini - pausado) as f64 / 60.0)
+}
+
 /// Minutos activos entre `ini` y `fin`: los huecos entre los eventos de
 /// dentro (y los bordes de las pausas), sin los que caen en una pausa, y
 /// con cada hueco de mas de [`UMBRAL_MIN`] contado como [`UMBRAL_MIN`].
@@ -334,6 +355,25 @@ mod tests {
         assert_eq!(real(&e).map(|r| r.cierre), Ok(10.0));
     }
 
+    /// F8-1: calendario sin tope menos la union de las pausas (dos `pausa`
+    /// seguidas dan ventanas solapadas que se cuentan una vez); la parte de
+    /// una pausa fuera del tramo no resta; fin antes que inicio, `None`.
+    #[test]
+    fn sin_pausas_union_y_sin_tope() {
+        let t = vec![
+            paso(h(10, 0), "plan"),
+            paso(h(10, 20), "pausa"),
+            paso(h(10, 25), "pausa"),
+            paso(h(11, 20), "start"),
+            paso(h(14, 0), "finish"),
+        ];
+        let v = ventanas_pausa(&t);
+        assert_eq!(sin_pausas(h(10, 0), h(14, 0), &v), Some(180.0));
+        assert_eq!(sin_pausas(h(10, 50), h(14, 0), &v), Some(160.0));
+        assert_eq!(sin_pausas(h(12, 0), h(14, 0), &[]), Some(120.0));
+        assert_eq!(sin_pausas(h(14, 0), h(12, 0), &v), None);
+    }
+
     #[test]
     fn instantes_ordenados_sin_repetir() {
         let e = Eventos {
diff --git a/crates/tc2/src/i18n/catalogo/metricas.rs b/crates/tc2/src/i18n/catalogo/metricas.rs
new file mode 100644
index 00000000..df45530e
--- /dev/null
+++ b/crates/tc2/src/i18n/catalogo/metricas.rs
@@ -0,0 +1,32 @@
+//! Mensajes de `tc2 metricas` (F8-1).
+
+crate::i18n::textos! {
+    USO_METRICAS {
+        es: "uso: metricas [--json] [--por-version] [--hasta AAAA-MM-DD] [--repo DIR]...",
+        en: "usage: metricas [--json] [--por-version] [--hasta YYYY-MM-DD] [--repo DIR]...",
+    }
+    REPO_INEXISTENTE {
+        es: "--repo {repo}: no es una carpeta; pasa la raiz de un repo git (no se ha leido nada)",
+        en: "--repo {repo}: not a folder; pass the root of a git repo (nothing was read)",
+    }
+    SIN_COMMIT {
+        es: "{repo} no tiene develop ni HEAD con commits: no hay tareas que medir",
+        en: "{repo} has neither develop nor HEAD with commits: there are no tasks to measure",
+    }
+    CABECERA_FILAS {
+        es: "| proyecto | tarea | estado | version | plan a finish (min) | diseno | curso | revision | rondas | tokens diseno | tokens impl. | tokens revision |",
+        en: "| project | task | state | version | plan to finish (min) | design | in progress | review | rounds | design tokens | impl. tokens | review tokens |",
+    }
+    CABECERA_VERSIONES {
+        es: "| proyecto | version | tareas | plan a finish (mediana, min) | con revision | rondas medias | tokens diseno | tokens impl. | tokens revision |",
+        en: "| project | version | tasks | plan to finish (median, min) | reviewed | mean rounds | design tokens | impl. tokens | review tokens |",
+    }
+    SIN_VERSION {
+        es: "sin version",
+        en: "no version",
+    }
+    NOTA_VERSIONES {
+        es: "Solo terminadas, por la version del ultimo finish de ## Transiciones (sin version: nunca se deduce por fecha). Plan a finish: calendario del primer plan al ultimo finish sin pausas ni tope, mediana de las tareas con dato (n). Rondas: mayor N de revision/informe-revision-N, media de las revisadas. Tokens: media en M de las que tienen dato (n). «—» = sin dato.",
+        en: "Finished tasks only, by the version of the last finish in ## Transiciones (no version: never inferred from the date). Plan to finish: calendar time from the first plan to the last finish without pauses or cap, median of the tasks with data (n). Rounds: highest N of revision/informe-revision-N, mean over reviewed tasks. Tokens: mean in M of those with data (n). «—» = no data.",
+    }
+}
diff --git a/crates/tc2/src/i18n/catalogo/mod.rs b/crates/tc2/src/i18n/catalogo/mod.rs
index 7ee32af5..a904ea3c 100644
--- a/crates/tc2/src/i18n/catalogo/mod.rs
+++ b/crates/tc2/src/i18n/catalogo/mod.rs
@@ -43,6 +43,7 @@ modulos!(
     importar,
     init,
     lote,
+    metricas,
     plan,
     plataforma,
     progreso,
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index 4613e23b..690e4de7 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -23,7 +23,8 @@
 //! `approve`, F4-2) y [`revision`] (`review`, F6-2) y [`seleccion`]
 //! (`revisoras`, revisoras y modelo de F1-15, F6-3) y [`hallazgos`]
 //! (`hallazgos`, hallazgos con evidencia, F6-4) y [`auto`] (el orquestador
-//! del modo automatico, F4-4) y [`lote`] (`lote`, F4-7). Las capas
+//! del modo automatico, F4-4) y [`lote`] (`lote`, F4-7) y [`metricas`]
+//! (`metricas`, F8-1). Las capas
 //! que vienen entran como modulos de esta biblioteca.
 
 pub mod actualizar_cli;
@@ -54,6 +55,7 @@ pub mod instalacion;
 pub mod inventario;
 mod lectura;
 pub mod lote;
+pub mod metricas;
 pub mod plan;
 mod plan_dato;
 pub mod plataforma;
@@ -201,6 +203,7 @@ where
         seleccion::orden::SELECCION => orden_seleccion(&resto).salida_en(json, idioma),
         hallazgos::orden::NOMBRE => hallazgos::orden::orden(&resto, json, idioma),
         estimacion::NOMBRE => orden_estimar(&resto, json, idioma),
+        metricas::NOMBRE => orden_metricas(&resto, json, idioma),
         verificacion::ejecutar::NOMBRE => verificacion::ejecutar::orden(&resto, json, idioma),
         confianza::NOMBRE => {
             let i = confianza::orden(&resto);
@@ -679,6 +682,16 @@ fn orden_estimar(args: &[String], json: bool, idioma: Idioma) -> Salida {
     s
 }
 
+/// `metricas [--json] [--por-version] [--hasta AAAA-MM-DD] [--repo DIR]...`
+/// (F8-1) en la carpeta actual (solo lectura).
+fn orden_metricas(args: &[String], json: bool, idioma: Idioma) -> Salida {
+    let dir = match tablero::carpeta_actual(metricas::NOMBRE) {
+        Ok(d) => d,
+        Err(i) => return i.salida_en(json, idioma),
+    };
+    metricas::orden(args, json, idioma, &dir, &git::Git::nuevo())
+}
+
 /// `status` o `board` (F3-5) en la carpeta actual.
 fn orden_tablero(orden: &str, args: &[String], json: bool, idioma: Idioma) -> Salida {
     let dir = match tablero::carpeta_actual(orden) {
diff --git a/crates/tc2/src/metricas/agregado.rs b/crates/tc2/src/metricas/agregado.rs
new file mode 100644
index 00000000..3d496f2d
--- /dev/null
+++ b/crates/tc2/src/metricas/agregado.rs
@@ -0,0 +1,172 @@
+//! Las filas agrupadas por la version de su cierre (F8-1), con las reglas
+//! de `calcularPorVersion` de taskctl 0.16 (`src/core/versiones-metricas.ts`):
+//!
+//! - solo las tareas `terminada`; las de cada version, en orden semver
+//!   ([`crate::actualizar_cli::comparar`]); las que no tienen version, en un
+//!   grupo aparte al final (nunca se reparten por fecha);
+//! - rondas medias con dos decimales, sobre las tareas con informes;
+//! - tokens por fase: suma, cuantas tienen dato y media redondeada a la
+//!   unidad (`None` sin ninguna: sin dato no es 0);
+//! - y ademas (la tabla de EFECTO): la mediana de plan a finish de las que
+//!   tienen ese dato.
+//!
+//! Puro.
+
+use super::fila::Fila;
+use crate::estimacion::mediana;
+use crate::tarea::TERMINADA;
+
+/// Tokens de una fase en un grupo.
+#[derive(Debug, Clone, Copy, PartialEq)]
+pub struct CifraTokens {
+    /// Suma de las tareas con dato.
+    pub suma: u64,
+    /// Cuantas tienen dato.
+    pub con_dato: usize,
+    /// `suma / con_dato` redondeada; `None` si ninguna tiene dato.
+    pub media: Option<f64>,
+}
+
+/// Un grupo de tareas terminadas con la misma version de cierre.
+#[derive(Debug, Clone, PartialEq)]
+pub struct GrupoVersion {
+    /// La version; `None` en el grupo de las que no la tienen.
+    pub version: Option<String>,
+    /// Tareas del grupo.
+    pub n: usize,
+    /// Las que tienen plan a finish.
+    pub con_total: usize,
+    /// Mediana de plan a finish (min) de esas.
+    pub mediana_total_min: Option<f64>,
+    /// Las que tienen informes de revision.
+    pub con_revision: usize,
+    /// Media de sus rondas, con dos decimales.
+    pub rondas_media: Option<f64>,
+    /// Tokens por fase ([`super::fila::FASES_TOKENS`]).
+    pub tokens: [CifraTokens; 3],
+}
+
+/// `x` redondeado a `decimales` como `Math.round` de taskctl (a la mitad,
+/// hacia arriba: las cifras son positivas).
+fn redondeo(x: f64, decimales: i32) -> f64 {
+    let f = 10f64.powi(decimales);
+    (x * f).round() / f
+}
+
+fn cifra(valores: impl Iterator<Item = Option<u64>>) -> CifraTokens {
+    let con: Vec<u64> = valores.flatten().collect();
+    let suma: u64 = con.iter().sum();
+    CifraTokens {
+        suma,
+        con_dato: con.len(),
+        media: (!con.is_empty()).then(|| redondeo(suma as f64 / con.len() as f64, 0)),
+    }
+}
+
+/// El resumen de `filas` (ya del grupo) con su `version`.
+fn resumen(version: Option<String>, filas: &[&Fila]) -> GrupoVersion {
+    let totales: Vec<f64> = filas.iter().filter_map(|f| f.total_min).collect();
+    let rondas: Vec<u32> = filas.iter().filter_map(|f| f.rondas).collect();
+    let rondas_media = (!rondas.is_empty()).then(|| {
+        redondeo(
+            f64::from(rondas.iter().sum::<u32>()) / rondas.len() as f64,
+            2,
+        )
+    });
+    let tok = |i: usize| cifra(filas.iter().map(|f| f.tokens.get(i).copied().flatten()));
+    GrupoVersion {
+        version,
+        n: filas.len(),
+        con_total: totales.len(),
+        mediana_total_min: mediana(&totales),
+        con_revision: rondas.len(),
+        rondas_media,
+        tokens: [tok(0), tok(1), tok(2)],
+    }
+}
+
+/// Las terminadas de `filas` por version de cierre, en orden semver, y al
+/// final el grupo sin version si tiene alguna.
+pub fn por_version(filas: &[Fila]) -> Vec<GrupoVersion> {
+    let terminadas: Vec<&Fila> = filas.iter().filter(|f| f.estado == TERMINADA).collect();
+    let mut versiones: Vec<&str> = terminadas
+        .iter()
+        .filter_map(|f| f.version_cierre.as_deref())
+        .collect();
+    versiones.sort_by(|a, b| crate::actualizar_cli::comparar(a, b).unwrap_or(a.cmp(b)));
+    versiones.dedup();
+    let de = |v: Option<&str>| -> Vec<&Fila> {
+        terminadas
+            .iter()
+            .filter(|f| f.version_cierre.as_deref() == v)
+            .copied()
+            .collect()
+    };
+    let mut grupos: Vec<GrupoVersion> = versiones
+        .iter()
+        .map(|v| resumen(Some((*v).to_owned()), &de(Some(v))))
+        .collect();
+    let sin = de(None);
+    if !sin.is_empty() {
+        grupos.push(resumen(None, &sin));
+    }
+    grupos
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    fn f(version: Option<&str>, estado: &str, total: Option<f64>, rondas: Option<u32>) -> Fila {
+        Fila {
+            proyecto: "p".to_owned(),
+            id: "TASK-001".to_owned(),
+            estado: estado.to_owned(),
+            version_cierre: version.map(str::to_owned),
+            dia_cierre: None,
+            total_min: total,
+            diseno_min: None,
+            curso_min: None,
+            revision_min: None,
+            rondas,
+            tokens: [None, Some(3), None],
+        }
+    }
+
+    /// Orden semver (0.9 antes que 0.10, la prerelease antes), solo las
+    /// terminadas, sin version al final, medias y mediana sobre las que
+    /// tienen dato.
+    #[test]
+    fn grupos_en_orden_semver_y_sin_version_aparte() {
+        let filas = vec![
+            f(Some("0.10.0"), TERMINADA, Some(10.0), Some(1)),
+            f(Some("0.9.0"), TERMINADA, Some(30.0), Some(2)),
+            f(Some("0.10.0"), TERMINADA, None, Some(2)),
+            f(Some("0.10.0"), TERMINADA, Some(20.0), None),
+            f(Some("0.10.0-dev"), TERMINADA, None, None),
+            f(Some("0.10.0"), "en-curso", Some(99.0), Some(9)),
+            f(None, TERMINADA, Some(5.0), None),
+        ];
+        let g = por_version(&filas);
+        let v: Vec<Option<&str>> = g.iter().map(|x| x.version.as_deref()).collect();
+        assert_eq!(
+            v,
+            vec![Some("0.9.0"), Some("0.10.0-dev"), Some("0.10.0"), None]
+        );
+        let diez = &g[2];
+        assert_eq!((diez.n, diez.con_total, diez.con_revision), (3, 2, 2));
+        assert_eq!(diez.mediana_total_min, Some(15.0));
+        assert_eq!(diez.rondas_media, Some(1.5));
+        assert_eq!(
+            diez.tokens[1],
+            CifraTokens {
+                suma: 9,
+                con_dato: 3,
+                media: Some(3.0)
+            }
+        );
+        assert_eq!(diez.tokens[0].media, None);
+        assert_eq!(g[1].rondas_media, None);
+        assert_eq!(redondeo(2.0 / 3.0, 2), 0.67);
+    }
+}
diff --git a/crates/tc2/src/metricas/fila.rs b/crates/tc2/src/metricas/fila.rs
new file mode 100644
index 00000000..79725cf2
--- /dev/null
+++ b/crates/tc2/src/metricas/fila.rs
@@ -0,0 +1,275 @@
+//! La fila de metricas de una tarea (F8-1), con las reglas de
+//! `calcularFila` de taskctl 0.16 (`src/core/metricas.ts`), que es lo que
+//! midio `docs/auditoria/EFECTO-016-2026-11-13.md`:
+//!
+//! - version de cierre: la columna `version` del ultimo `finish` de
+//!   `## Transiciones`, en el orden del fichero; si no es una version semver,
+//!   ninguna (nunca se deduce por la fecha);
+//! - duraciones de calendario, sin tope y sin las pausas
+//!   ([`sin_pausas`] sobre [`ventanas_pausa`], la misma regla que la
+//!   estimacion): diseno del primer `plan` al primer `start`, curso de ahi a
+//!   la primera `review`, revision de ahi al ultimo `finish`, y total del
+//!   primer `plan` al ultimo `finish`;
+//! - rondas: el mayor N de `revision/informe-revision-N[-revisor].md`;
+//!   ninguna sin informes (no es 0);
+//! - tokens: los del frontmatter (`None` = sin registrar, no 0).
+//!
+//! Una tarea con alguna fila de solo dia (`AAAA-MM-DD`, anteriores a
+//! TASK-052 de la 0.16) no tiene duraciones: taskctl las daba en dias
+//! enteros, una precision que no se suma a minutos. Las filas con una fecha
+//! que no es ni dia ni instante no cuentan, como en taskctl.
+//!
+//! Puro: no lee git ni ficheros.
+
+use crate::estimacion::real::{Paso, sin_pausas, ventanas_pausa};
+use crate::tarea::{Cuerpo, Documento, FilaTransicion};
+
+/// Las fases de los tokens, en el orden de [`Fila::tokens`].
+pub const FASES_TOKENS: [&str; 3] = ["diseno", "implementacion", "revision"];
+
+/// Lo que se mide de una tarea.
+#[derive(Debug, Clone, PartialEq)]
+pub struct Fila {
+    /// Proyecto (la carpeta del repo): `TASK-NNN` se repite entre repos.
+    pub proyecto: String,
+    /// `TASK-NNN`.
+    pub id: String,
+    /// Estado del frontmatter (`terminada`...).
+    pub estado: String,
+    /// Version del ultimo `finish`, si es semver.
+    pub version_cierre: Option<String>,
+    /// Dia (`AAAA-MM-DD`) del ultimo `finish` en el tiempo.
+    pub dia_cierre: Option<String>,
+    /// Minutos del primer `plan` al ultimo `finish`, sin pausas.
+    pub total_min: Option<f64>,
+    /// Minutos del primer `plan` al primer `start`, sin pausas.
+    pub diseno_min: Option<f64>,
+    /// Minutos del primer `start` a la primera `review`, sin pausas.
+    pub curso_min: Option<f64>,
+    /// Minutos de la primera `review` al ultimo `finish`, sin pausas.
+    pub revision_min: Option<f64>,
+    /// Mayor N de los informes de revision.
+    pub rondas: Option<u32>,
+    /// Tokens de diseno, implementacion y revision ([`FASES_TOKENS`]).
+    pub tokens: [Option<u64>; 3],
+}
+
+/// Una fila de transicion legible: instante (a medianoche si es de dia) y
+/// si es de solo dia.
+fn marca(f: &FilaTransicion<'_>) -> Option<(i64, bool)> {
+    if let Some(ts) = f.fecha {
+        return Some((ts, false));
+    }
+    let t = f.texto_fecha;
+    let es_dia = t.len() == 10 && t.bytes().filter(|b| *b == b'-').count() == 2;
+    es_dia
+        .then(|| crate::fecha::ms_de_iso(t))
+        .flatten()
+        .map(|ms| (ms.div_euclid(1000), true))
+}
+
+/// La ronda de un nombre `informe-revision-N[-revisor].md` (revisor en
+/// `[a-z0-9-]`, como `INFORME_REVISION_RE` de taskctl); otro nombre, `None`.
+pub fn ronda_de_informe(nombre: &str) -> Option<u32> {
+    let resto = nombre
+        .strip_prefix("informe-revision-")?
+        .strip_suffix(".md")?;
+    let (num, revisor) = match resto.split_once('-') {
+        Some((n, r)) => (n, Some(r)),
+        None => (resto, None),
+    };
+    let revisor_ok = revisor.is_none_or(|r| {
+        !r.is_empty()
+            && r.bytes()
+                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
+    });
+    (revisor_ok && !num.is_empty() && num.bytes().all(|b| b.is_ascii_digit()))
+        .then(|| num.parse().ok())
+        .flatten()
+}
+
+/// La fila de `doc` en `proyecto`, con los nombres de los ficheros de su
+/// carpeta `revision/` (`informes`).
+pub fn fila(proyecto: &str, doc: &Documento, informes: &[&str]) -> Fila {
+    let (id, estado, tokens, cuerpo) = match doc {
+        Documento::Formato1(t, c) => (
+            &t.id,
+            &t.estado,
+            [t.tokens_diseno, t.tokens_implementacion, t.tokens_revision],
+            c,
+        ),
+        Documento::Formato2(t, c) => (
+            &t.id,
+            &t.estado,
+            [t.tokens_diseno, t.tokens_implementacion, t.tokens_revision],
+            c,
+        ),
+    };
+    let rondas = informes
+        .iter()
+        .filter_map(|n| ronda_de_informe(n))
+        .max()
+        .filter(|n| *n > 0);
+    let mut f = Fila {
+        proyecto: proyecto.to_owned(),
+        id: id.clone(),
+        estado: estado.clone(),
+        version_cierre: None,
+        dia_cierre: None,
+        total_min: None,
+        diseno_min: None,
+        curso_min: None,
+        revision_min: None,
+        rondas,
+        tokens,
+    };
+    duraciones(cuerpo, &mut f);
+    f
+}
+
+/// Version y dia de cierre y duraciones de `cuerpo`, en `f`.
+fn duraciones(cuerpo: &Cuerpo, f: &mut Fila) {
+    let filas: Vec<(FilaTransicion<'_>, (i64, bool))> = cuerpo
+        .transiciones()
+        .into_iter()
+        .filter_map(|t| marca(&t).map(|m| (t, m)))
+        .collect();
+    let finishes = || filas.iter().filter(|(t, _)| t.fase == "finish");
+    f.version_cierre = finishes()
+        .next_back()
+        .map(|(t, _)| t.version)
+        .filter(|v| distribucion::version_valida(v))
+        .map(str::to_owned);
+    // El ultimo en el tiempo; a igual instante, el ultimo del fichero.
+    f.dia_cierre = finishes()
+        .fold(None::<&(FilaTransicion<'_>, (i64, bool))>, |a, x| match a {
+            Some(y) if y.1.0 > x.1.0 => Some(y),
+            _ => Some(x),
+        })
+        .and_then(|(t, _)| t.texto_fecha.get(..10))
+        .map(str::to_owned);
+    if filas.iter().any(|(_, (_, dia))| *dia) {
+        return;
+    }
+    let pasos: Vec<Paso> = filas
+        .iter()
+        .map(|(t, (ts, _))| Paso {
+            ts: *ts,
+            fase: t.fase.to_owned(),
+        })
+        .collect();
+    let de = |fase: &'static str| pasos.iter().filter(move |p| p.fase == fase).map(|p| p.ts);
+    let (plan, start, review) = (de("plan").min(), de("start").min(), de("review").min());
+    let finish = de("finish").max();
+    let pausas = ventanas_pausa(&pasos);
+    let entre = |a: Option<i64>, b: Option<i64>| sin_pausas(a?, b?, &pausas);
+    f.diseno_min = entre(plan, start);
+    f.curso_min = entre(start, review);
+    f.revision_min = entre(review, finish);
+    f.total_min = entre(plan, finish);
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+    use crate::tarea::ErrorTarea;
+
+    /// Un `tarea.md` de la 0.16 con `filas` de `## Transiciones`
+    /// (`fecha | fase | version`).
+    fn doc_016(filas: &[(&str, &str, &str)]) -> Result<Documento, ErrorTarea> {
+        let mut t = String::from(
+            "---\nid: TASK-001\ntitulo: \"Uno\"\ntipo: feature\nsprint: 1\netiquetas: []\ncomplejidad: media\nmodelo_sugerido: sonnet\nestado: terminada\nplan_aprobado: true\nrama: feature/task-001-uno\nasignado_a: ana\nagente_revisor: general-purpose\nskills_recomendados: []\nregla_seleccion_skill: null\nultimo_commit_revisado: null\nrevision_codex: false\ntokens_diseno: null\ntokens_implementacion: 1000\ntokens_revision: null\ncreado: 2026-11-01\nactualizado: 2026-11-01\ndependencias: []\n---\n## Objetivo\n\nUno.\n\n## Transiciones\n\n| fecha | fase | modo | decidido_por | version |\n|---|---|---|---|---|\n",
+        );
+        for (fecha, fase, version) in filas {
+            t.push_str(&format!(
+                "| {fecha} | {fase} | manual | persona | {version} |\n"
+            ));
+        }
+        crate::tarea::leer(&t)
+    }
+
+    /// Criterio 1: un hueco de 3 h sin eventos con una pausa de 1 h dentro
+    /// cuenta 120 min (calendario, sin el tope de 45 de la estimacion), mas
+    /// el resto de tramos.
+    #[test]
+    fn plan_a_finish_sin_pausas_sin_tope() -> Result<(), ErrorTarea> {
+        let d = doc_016(&[
+            ("2026-11-01T09:00:00Z", "plan", "0.16.1"),
+            ("2026-11-01T09:10:00Z", "start", "0.16.1"),
+            ("2026-11-01T10:00:00Z", "pausa", "0.16.1"),
+            ("2026-11-01T11:00:00Z", "review", "0.16.1"),
+            ("2026-11-01T12:10:00Z", "review", "0.16.1"),
+            ("2026-11-01T12:20:00Z", "finish", "0.16.1"),
+        ])?;
+        let f = fila("p", &d, &[]);
+        assert_eq!(f.diseno_min, Some(10.0));
+        assert_eq!(f.curso_min, Some(50.0));
+        assert_eq!(f.revision_min, Some(80.0));
+        assert_eq!(f.total_min, Some(140.0));
+        assert_eq!(f.tokens, [None, Some(1000), None]);
+        assert_eq!(f.rondas, None);
+        let d = doc_016(&[
+            ("2026-11-01T09:00:00Z", "plan", "0.16.1"),
+            ("2026-11-01T09:30:00Z", "pausa", "0.16.1"),
+            ("2026-11-01T10:30:00Z", "start", "0.16.1"),
+            ("2026-11-01T12:00:00Z", "finish", "0.16.1"),
+        ])?;
+        // De 09:00 a 12:00 (3 h) sin la pausa de 1 h: 120.
+        assert_eq!(fila("p", &d, &[]).total_min, Some(120.0));
+        Ok(())
+    }
+
+    /// La version es la del ultimo `finish` del fichero (una tarea
+    /// reabierta se cierra con la version nueva), y solo si es semver; el
+    /// dia de cierre, el del ultimo `finish` en el tiempo.
+    #[test]
+    fn version_del_ultimo_finish() -> Result<(), ErrorTarea> {
+        let d = doc_016(&[
+            ("2026-11-01T09:00:00Z", "plan", "0.14.0"),
+            ("2026-11-01T10:00:00Z", "finish", "0.14.0"),
+            ("2026-11-03T10:00:00Z", "finish", "0.16.1"),
+        ])?;
+        let f = fila("p", &d, &[]);
+        assert_eq!(f.version_cierre.as_deref(), Some("0.16.1"));
+        assert_eq!(f.dia_cierre.as_deref(), Some("2026-11-03"));
+        let d = doc_016(&[("2026-11-01T10:00:00Z", "finish", "abc1234")])?;
+        assert_eq!(fila("p", &d, &[]).version_cierre, None);
+        Ok(())
+    }
+
+    /// Con una fila de solo dia no hay duraciones (ni se inventan), pero si
+    /// version y dia de cierre.
+    #[test]
+    fn precision_de_dia_sin_duraciones() -> Result<(), ErrorTarea> {
+        let d = doc_016(&[
+            ("2026-10-01", "plan", ""),
+            ("2026-10-01T10:00:00Z", "start", "0.12.0"),
+            ("2026-10-02", "finish", "0.12.0"),
+        ])?;
+        let f = fila("p", &d, &[]);
+        assert_eq!((f.total_min, f.diseno_min), (None, None));
+        assert_eq!(f.version_cierre.as_deref(), Some("0.12.0"));
+        assert_eq!(f.dia_cierre.as_deref(), Some("2026-10-02"));
+        Ok(())
+    }
+
+    #[test]
+    fn rondas_por_el_mayor_informe() -> Result<(), ErrorTarea> {
+        let d = doc_016(&[("2026-11-01T10:00:00Z", "finish", "0.16.1")])?;
+        let f = fila(
+            "p",
+            &d,
+            &[
+                "informe-revision-1.md",
+                "informe-revision-3-rust-wasm-reviewer.md",
+                "peticion-revision-4.md",
+                "informe-revision-9-X.md",
+            ],
+        );
+        assert_eq!(f.rondas, Some(3));
+        assert_eq!(ronda_de_informe("informe-revision-2-.md"), None);
+        assert_eq!(ronda_de_informe("informe-revision-0.md"), Some(0));
+        assert_eq!(fila("p", &d, &["informe-revision-0.md"]).rondas, None);
+        Ok(())
+    }
+}
diff --git a/crates/tc2/src/metricas/fuente.rs b/crates/tc2/src/metricas/fuente.rs
new file mode 100644
index 00000000..21ab7f19
--- /dev/null
+++ b/crates/tc2/src/metricas/fuente.rs
@@ -0,0 +1,195 @@
+//! De donde lee `tc2 metricas` las tareas de un repo (F8-1):
+//!
+//! - en un repo de la 2.0, la rama de estado ([`estado::leer`]);
+//! - sin rama de estado, las carpetas de la 0.16 (`tareas/00-planificadas`
+//!   .. `tareas/04-terminadas`) del commit de `develop` (o de `HEAD` si no
+//!   hay `develop`), leidas en bloque como la rama de estado: [`Fuente016`]
+//!   es un [`Estado`] que llama `TASK-NNN/...` a
+//!   `tareas/0N-x/TASK-NNN/...`, asi que sirven [`estado::tareas`] y
+//!   [`estado::es_tarea_md`] tal cual. Como taskctl, si un ID esta en dos
+//!   carpetas gana la primera; `05-archivadas` no se lee.
+//!
+//! Solo lectura: ni `fetch`, ni worktree, ni ficheros.
+
+use std::collections::BTreeMap;
+use std::path::Path;
+
+use super::NOMBRE;
+use super::fila::{Fila, fila};
+use crate::contrato::{Informe, Resultado};
+use crate::estado::{self, Estado, Fallo, Vista};
+use crate::git::{self, Git};
+use crate::i18n::Mensaje;
+use crate::i18n::catalogo::metricas as txt;
+
+/// Las carpetas de estado de la 0.16 (`STATE_FOLDER` de taskctl), en el
+/// orden en que se buscan.
+pub const CARPETAS_016: [&str; 5] = [
+    "00-planificadas",
+    "01-en-diseno",
+    "02-en-curso",
+    "03-en-revision",
+    "04-terminadas",
+];
+
+/// `TASK-NNN/...` → `tareas/0N-x/TASK-NNN/...` de las `rutas` de un commit
+/// (ordenadas): solo las de [`CARPETAS_016`], y de cada ID solo la primera
+/// carpeta en que aparece.
+pub fn mapear(rutas: &[String]) -> BTreeMap<String, String> {
+    let mut carpeta_de: BTreeMap<String, &str> = BTreeMap::new();
+    let mut mapa = BTreeMap::new();
+    for ruta in rutas {
+        let Some((carpeta, resto)) = ruta.strip_prefix("tareas/").and_then(|r| r.split_once('/'))
+        else {
+            continue;
+        };
+        let Some(id) = resto.split_once('/').map(|(id, _)| id) else {
+            continue;
+        };
+        if !CARPETAS_016.contains(&carpeta) || crate::tarea::id_de_carpeta(id).is_none() {
+            continue;
+        }
+        let primera = *carpeta_de.entry(id.to_owned()).or_insert(carpeta);
+        if primera == carpeta {
+            mapa.insert(resto.to_owned(), ruta.clone());
+        }
+    }
+    mapa
+}
+
+/// Las tareas de la 0.16 de un commit como un [`Estado`] de la 2.0.
+#[derive(Debug)]
+pub struct Fuente016<'a> {
+    vista: Vista<'a>,
+    mapa: BTreeMap<String, String>,
+}
+
+impl<'a> Fuente016<'a> {
+    /// Sobre la vista de un commit.
+    pub fn nueva(vista: Vista<'a>) -> Self {
+        let mapa = mapear(&vista.rutas());
+        Self { vista, mapa }
+    }
+}
+
+impl Estado for Fuente016<'_> {
+    fn rutas(&self) -> Vec<String> {
+        self.mapa.keys().cloned().collect()
+    }
+
+    fn leer(&self, ruta: &str) -> Result<Option<String>, Fallo> {
+        match self.mapa.get(ruta) {
+            Some(real) => self.vista.leer(real),
+            None => Ok(None),
+        }
+    }
+
+    fn leer_varios(&self, rutas: &[String]) -> Result<Vec<Option<String>>, Fallo> {
+        // Una ruta que no es de la 0.16 no existe aqui: `None`, sin leerla.
+        let reales: Vec<String> = rutas
+            .iter()
+            .filter_map(|r| self.mapa.get(r).cloned())
+            .collect();
+        let mut leidos = self.vista.leer_varios(&reales)?.into_iter();
+        Ok(rutas
+            .iter()
+            .map(|r| {
+                if self.mapa.contains_key(r) {
+                    leidos.next().flatten()
+                } else {
+                    None
+                }
+            })
+            .collect())
+    }
+}
+
+/// El estado de las tareas del repo de `dir`: la rama de estado si la
+/// hay; si no, las carpetas de la 0.16 de `develop` (o `HEAD`).
+pub fn abrir<'a>(g: &'a Git, dir: &Path) -> Result<Box<dyn Estado + 'a>, Informe> {
+    match estado::leer(g, dir) {
+        Ok(v) => return Ok(Box::new(v)),
+        Err(i) if i.valor("motivo") == Some("sin-rama-de-estado") => {}
+        Err(i) => return Err(i.renombrado(NOMBRE)),
+    }
+    let principal = git::localizar_principal(g, dir).map_err(|i| i.renombrado(NOMBRE))?;
+    let mut commit = None;
+    for r in ["refs/heads/develop", "HEAD"] {
+        commit = git::commit_de(g, &principal, NOMBRE, r)?;
+        if commit.is_some() {
+            break;
+        }
+    }
+    let Some(c) = commit else {
+        return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
+            .con("motivo", "sin-commit")
+            .diagnostico(
+                Mensaje::nuevo(&txt::SIN_COMMIT).con("repo", principal.display().to_string()),
+            ));
+    };
+    let vista = Vista::nueva(g, &principal, Some(c)).map_err(|i| i.renombrado(NOMBRE))?;
+    Ok(Box::new(Fuente016::nueva(vista)))
+}
+
+/// Las filas de las tareas de `estado`, de `proyecto`, y cuantos
+/// `tarea.md` no se pudieron leer.
+pub fn filas(estado: &dyn Estado, proyecto: &str) -> Result<(Vec<Fila>, usize), Fallo> {
+    let rutas = estado.rutas();
+    let leidas = estado::tareas(estado, &rutas)?;
+    let mut filas = Vec::new();
+    let mut ilegibles = 0;
+    for (ruta, doc) in &leidas {
+        let Ok(doc) = doc else {
+            ilegibles += 1;
+            continue;
+        };
+        let carpeta = ruta.split_once('/').map_or("", |(c, _)| c);
+        let prefijo = format!("{carpeta}/revision/");
+        let informes: Vec<&str> = rutas
+            .iter()
+            .filter_map(|r| r.strip_prefix(&prefijo))
+            .filter(|n| !n.contains('/'))
+            .collect();
+        filas.push(fila(proyecto, doc, &informes));
+    }
+    Ok((filas, ilegibles))
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    /// Criterio 2: el prefijo `tareas/0N-x/` se quita (la ruta corta es la
+    /// de la rama de estado), solo de las carpetas de la 0.16, y un ID
+    /// repetido se queda con la primera carpeta.
+    #[test]
+    fn fuente_016_mapea_rutas() {
+        let rutas: Vec<String> = [
+            "README.md",
+            "tareas/00-planificadas/TASK-002/tarea.md",
+            "tareas/04-terminadas/TASK-001/revision/informe-revision-2-x.md",
+            "tareas/04-terminadas/TASK-001/tarea.md",
+            "tareas/04-terminadas/TASK-002/tarea.md",
+            "tareas/05-archivadas/TASK-003/tarea.md",
+            "tareas/ROADMAP.md",
+        ]
+        .iter()
+        .map(|s| (*s).to_owned())
+        .collect();
+        let m = mapear(&rutas);
+        let claves: Vec<&str> = m.keys().map(String::as_str).collect();
+        assert_eq!(
+            claves,
+            vec![
+                "TASK-001/revision/informe-revision-2-x.md",
+                "TASK-001/tarea.md",
+                "TASK-002/tarea.md"
+            ]
+        );
+        assert_eq!(
+            m.get("TASK-002/tarea.md").map(String::as_str),
+            Some("tareas/00-planificadas/TASK-002/tarea.md")
+        );
+        assert!(claves.iter().all(|r| !r.starts_with("tareas/")));
+    }
+}
diff --git a/crates/tc2/src/metricas/mod.rs b/crates/tc2/src/metricas/mod.rs
new file mode 100644
index 00000000..3e6bffdb
--- /dev/null
+++ b/crates/tc2/src/metricas/mod.rs
@@ -0,0 +1,340 @@
+//! Metricas de las tareas (F8-1, parte a: TASK-058a): tiempo por fase,
+//! rondas y tokens por tarea y por version de cierre, con las cifras de la
+//! medicion de la 0.16 (`docs/auditoria/EFECTO-016-2026-11-13.md`).
+//!
+//! - [`fila`](mod@fila): la fila de una tarea, pura.
+//! - [`agregado`]: [`por_version`], puro.
+//! - [`fuente`]: de donde se leen las tareas (la rama de estado o, sin ella,
+//!   las carpetas de la 0.16 de `develop`).
+//! - `tc2 metricas [--json] [--por-version] [--hasta AAAA-MM-DD] [--repo
+//!   DIR]...`: la linea `metricas ok proyectos=... tareas=N terminadas=M
+//!   ilegibles=K` y, detras, la tabla por tarea o, con `--por-version`, la
+//!   de cada proyecto y version. `--hasta` deja las tareas cuyo ultimo
+//!   `finish` es de ese dia o anterior (una sin `finish` fechado no entra).
+//!   Con `--json`, la linea en JSON con `filas` o `por_version` al lado.
+//!
+//! Hallazgos y «a la primera» (parte b) y los minutos de CI repetidos
+//! (parte c) no estan aqui todavia.
+
+pub mod agregado;
+pub mod fila;
+pub mod fuente;
+
+use std::path::{Path, PathBuf};
+
+use serde_json::{Value, json};
+
+use crate::Salida;
+use crate::contrato::{Informe, Resultado, valor_de};
+use crate::git::Git;
+use crate::i18n::catalogo::metricas as txt;
+use crate::i18n::{Idioma, Mensaje};
+
+pub use agregado::{CifraTokens, GrupoVersion, por_version};
+pub use fila::{FASES_TOKENS, Fila, fila};
+
+/// Nombre de la orden.
+pub const NOMBRE: &str = "metricas";
+
+/// Lo que pide la linea de ordenes.
+#[derive(Debug, Clone, PartialEq, Eq, Default)]
+struct Opciones {
+    por_version: bool,
+    hasta: Option<String>,
+    repos: Vec<PathBuf>,
+}
+
+fn uso(motivo: &str) -> Informe {
+    Informe::nuevo(NOMBRE, Resultado::Uso)
+        .con("motivo", motivo)
+        .diagnostico(&txt::USO_METRICAS)
+}
+
+/// `AAAA-MM-DD` que es un dia.
+fn es_dia(t: &str) -> bool {
+    t.len() == 10 && crate::fecha::ms_de_iso(t).is_some() && !t.contains(['T', 't', ' '])
+}
+
+fn opciones(args: &[String]) -> Result<Opciones, Informe> {
+    let mut o = Opciones::default();
+    let mut it = args.iter();
+    while let Some(a) = it.next() {
+        match a.as_str() {
+            "--por-version" if !o.por_version => o.por_version = true,
+            "--hasta" if o.hasta.is_none() => {
+                let v = valor_de(&mut it, uso)?;
+                if !es_dia(&v) {
+                    return Err(uso("hasta-invalida"));
+                }
+                o.hasta = Some(v);
+            }
+            "--repo" => o.repos.push(PathBuf::from(valor_de(&mut it, uso)?)),
+            _ => return Err(uso("argumento-desconocido")),
+        }
+    }
+    Ok(o)
+}
+
+/// El nombre del proyecto de `dir`: su carpeta.
+fn proyecto_de(dir: &Path) -> String {
+    let real = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
+    real.file_name().map_or_else(
+        || real.display().to_string(),
+        |n| n.to_string_lossy().into_owned(),
+    )
+}
+
+/// Las filas del repo de `dir`.
+fn filas_de(g: &Git, dir: &Path) -> Result<(String, Vec<Fila>, usize), Informe> {
+    let estado = fuente::abrir(g, dir)?;
+    let proyecto = proyecto_de(dir);
+    let (filas, ilegibles) =
+        fuente::filas(estado.as_ref(), &proyecto).map_err(|f| f.informe(NOMBRE))?;
+    Ok((proyecto, filas, ilegibles))
+}
+
+/// `tc2 metricas` (sin `--json`, que quita `lib.rs`) en `dir`.
+pub fn orden(args: &[String], json: bool, idioma: Idioma, dir: &Path, g: &Git) -> Salida {
+    let o = match opciones(args) {
+        Ok(o) => o,
+        Err(i) => return i.salida_en(json, idioma),
+    };
+    let repos = if o.repos.is_empty() {
+        vec![dir.to_path_buf()]
+    } else {
+        o.repos.clone()
+    };
+    let mut proyectos = Vec::new();
+    let mut filas = Vec::new();
+    let mut ilegibles = 0;
+    for r in &repos {
+        if !r.is_dir() {
+            return Informe::nuevo(NOMBRE, Resultado::Rechazada)
+                .con("motivo", "repo-inexistente")
+                .diagnostico(
+                    Mensaje::nuevo(&txt::REPO_INEXISTENTE).con("repo", r.display().to_string()),
+                )
+                .salida_en(json, idioma);
+        }
+        match filas_de(g, r) {
+            Ok((p, f, n)) => {
+                proyectos.push(p);
+                filas.extend(f);
+                ilegibles += n;
+            }
+            Err(i) => {
+                return i
+                    .con("repo", r.display().to_string())
+                    .salida_en(json, idioma);
+            }
+        }
+    }
+    if let Some(h) = &o.hasta {
+        filas.retain(|f| f.dia_cierre.as_deref().is_some_and(|d| d <= h.as_str()));
+    }
+    let terminadas = filas
+        .iter()
+        .filter(|f| f.estado == crate::tarea::TERMINADA)
+        .count();
+    let i = Informe::nuevo(NOMBRE, Resultado::Ok)
+        .con_lista("proyectos", proyectos.clone())
+        .con("tareas", filas.len().to_string())
+        .con("terminadas", terminadas.to_string())
+        .con("ilegibles", ilegibles.to_string());
+    let grupos: Vec<(String, Vec<GrupoVersion>)> = if o.por_version {
+        proyectos
+            .iter()
+            .map(|p| {
+                let de: Vec<Fila> = filas.iter().filter(|f| &f.proyecto == p).cloned().collect();
+                (p.clone(), por_version(&de))
+            })
+            .collect()
+    } else {
+        Vec::new()
+    };
+    if json {
+        let datos = if o.por_version {
+            (
+                "por_version",
+                Value::Array(grupos.iter().map(grupos_json).collect()),
+            )
+        } else {
+            ("filas", Value::Array(filas.iter().map(fila_json).collect()))
+        };
+        return con_datos(&i, idioma, datos);
+    }
+    let mut s = i.salida_en(false, idioma);
+    let tabla = if o.por_version {
+        tabla_versiones(&grupos, idioma)
+    } else {
+        tabla_filas(&filas, idioma)
+    };
+    s.stdout.push_str(&tabla);
+    s
+}
+
+/// La linea en JSON con `datos` como una clave mas de la raiz.
+fn con_datos(i: &Informe, idioma: Idioma, (clave, datos): (&str, Value)) -> Salida {
+    let mut s = i.salida_en(true, idioma);
+    if let Ok(Value::Object(mut raiz)) = serde_json::from_str::<Value>(&i.json_en(idioma)) {
+        raiz.insert(clave.to_owned(), datos);
+        s.stdout = format!("{}\n", Value::Object(raiz));
+    }
+    s
+}
+
+fn fila_json(f: &Fila) -> Value {
+    json!({
+        "proyecto": f.proyecto,
+        "id": f.id,
+        "estado": f.estado,
+        "version_cierre": f.version_cierre,
+        "dia_cierre": f.dia_cierre,
+        "total_min": f.total_min,
+        "diseno_min": f.diseno_min,
+        "curso_min": f.curso_min,
+        "revision_min": f.revision_min,
+        "rondas": f.rondas,
+        "tokens": tokens_json(FASES_TOKENS.iter().zip(f.tokens).map(|(k, v)| (*k, json!(v)))),
+    })
+}
+
+fn tokens_json<'a>(pares: impl Iterator<Item = (&'a str, Value)>) -> Value {
+    Value::Object(pares.map(|(k, v)| (k.to_owned(), v)).collect())
+}
+
+fn grupos_json((proyecto, grupos): &(String, Vec<GrupoVersion>)) -> Value {
+    let grupo = |g: &GrupoVersion| {
+        json!({
+            "version": g.version,
+            "n": g.n,
+            "con_total": g.con_total,
+            "mediana_total_min": g.mediana_total_min,
+            "con_revision": g.con_revision,
+            "rondas_media": g.rondas_media,
+            "tokens": tokens_json(FASES_TOKENS.iter().zip(g.tokens).map(|(k, c)| {
+                (*k, json!({"suma": c.suma, "con_dato": c.con_dato, "media": c.media}))
+            })),
+        })
+    };
+    json!({"proyecto": proyecto, "grupos": grupos.iter().map(grupo).collect::<Vec<_>>()})
+}
+
+/// Un numero con coma decimal y sin ceros de mas (`2,62`, `2`).
+fn decimal(x: f64) -> String {
+    format!("{x}").replace('.', ",")
+}
+
+fn celda<T>(v: Option<T>, f: impl Fn(T) -> String) -> String {
+    v.map_or_else(|| "—".to_owned(), f)
+}
+
+fn minutos(x: f64) -> String {
+    format!("{}", x.round())
+}
+
+/// Tokens en millones con un decimal (`47,6 M`), como la tabla de EFECTO.
+fn millones(x: f64) -> String {
+    format!("{:.1} M", (x / 1e5).round() / 10.0).replace('.', ",")
+}
+
+fn tabla_filas(filas: &[Fila], idioma: Idioma) -> String {
+    let mut t = format!(
+        "{}\n|{}\n",
+        Mensaje::nuevo(&txt::CABECERA_FILAS).texto(idioma),
+        "---|".repeat(12)
+    );
+    for f in filas {
+        let mut c = vec![
+            f.proyecto.clone(),
+            f.id.clone(),
+            f.estado.clone(),
+            celda(f.version_cierre.clone(), |v| v),
+        ];
+        for m in [f.total_min, f.diseno_min, f.curso_min, f.revision_min] {
+            c.push(celda(m, minutos));
+        }
+        c.push(celda(f.rondas, |r| r.to_string()));
+        c.extend(f.tokens.iter().map(|x| celda(*x, |v| v.to_string())));
+        t.push_str(&format!("| {} |\n", c.join(" | ")));
+    }
+    t
+}
+
+fn tabla_versiones(grupos: &[(String, Vec<GrupoVersion>)], idioma: Idioma) -> String {
+    let mut t = format!(
+        "{}\n|{}\n",
+        Mensaje::nuevo(&txt::CABECERA_VERSIONES).texto(idioma),
+        "---|".repeat(9)
+    );
+    let sin = Mensaje::nuevo(&txt::SIN_VERSION).texto(idioma);
+    for (p, gs) in grupos {
+        for g in gs {
+            let mut c = vec![
+                p.clone(),
+                g.version.clone().unwrap_or_else(|| sin.clone()),
+                g.n.to_string(),
+                celda(g.mediana_total_min, |m| {
+                    format!("{} (n={})", minutos(m), g.con_total)
+                }),
+                g.con_revision.to_string(),
+                celda(g.rondas_media, decimal),
+            ];
+            c.extend(
+                g.tokens
+                    .iter()
+                    .map(|x| celda(x.media, |m| format!("{} (n={})", millones(m), x.con_dato))),
+            );
+            t.push_str(&format!("| {} |\n", c.join(" | ")));
+        }
+    }
+    t.push_str(&Mensaje::nuevo(&txt::NOTA_VERSIONES).texto(idioma));
+    t.push('\n');
+    t
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    fn a(v: &[&str]) -> Vec<String> {
+        v.iter().map(|s| (*s).to_owned()).collect()
+    }
+
+    /// Criterio 2: argumentos de mas o mal formados son `uso` (2), con el
+    /// uso en los dos idiomas; `--repo` se repite y `--hasta` exige un dia.
+    #[test]
+    fn opciones_y_uso() -> Result<(), Informe> {
+        let o = opciones(&a(&["--repo", "x", "--por-version", "--repo", "y"]))?;
+        assert_eq!(o.repos, vec![PathBuf::from("x"), PathBuf::from("y")]);
+        assert!(o.por_version);
+        for (args, motivo) in [
+            (&["sobra"][..], "argumento-desconocido"),
+            (
+                &["--por-version", "--por-version"][..],
+                "argumento-desconocido",
+            ),
+            (&["--hasta", "2026-13-01"][..], "hasta-invalida"),
+            (&["--hasta", "2026-11-13T10:00"][..], "hasta-invalida"),
+            (&["--repo"][..], "falta-valor"),
+        ] {
+            let r = opciones(&a(args));
+            let e = r.as_ref().err().map(|i| (i.resultado, i.valor("motivo")));
+            assert_eq!(e, Some((Resultado::Uso, Some(motivo))), "{args:?}");
+        }
+        assert_eq!(
+            opciones(&a(&["--hasta", "2026-11-13"]))?.hasta.as_deref(),
+            Some("2026-11-13")
+        );
+        Ok(())
+    }
+
+    #[test]
+    fn formatos_de_celda() {
+        assert_eq!(decimal(2.62), "2,62");
+        assert_eq!(decimal(2.0), "2");
+        assert_eq!(millones(47_612_345.0), "47,6 M");
+        assert_eq!(millones(10_004_888.0), "10,0 M");
+        assert_eq!(minutos(171.5), "172");
+    }
+}
diff --git a/crates/tc2/src/tarea/cuerpo.rs b/crates/tc2/src/tarea/cuerpo.rs
index 89ff16da..bd34eb85 100644
--- a/crates/tc2/src/tarea/cuerpo.rs
+++ b/crates/tc2/src/tarea/cuerpo.rs
@@ -230,6 +230,7 @@ impl Cuerpo {
             .iter()
             .map(|f| FilaTransicion {
                 fecha: celda(f, "fecha").and_then(crate::fecha::segundos_de),
+                texto_fecha: celda(f, "fecha").unwrap_or_default(),
                 fase: celda(f, "fase").unwrap_or_default(),
                 modo: celda(f, "modo").unwrap_or_default(),
                 version: celda(f, "version").unwrap_or_default(),
@@ -269,6 +270,10 @@ pub struct FilaTransicion<'a> {
     /// Instante en segundos desde 1970 (UTC); `None` si la fecha no tiene
     /// la forma exacta `AAAA-MM-DDTHH:MM:SSZ`.
     pub fecha: Option<i64>,
+    /// La celda `fecha` tal cual (vacia sin la columna): las filas de solo
+    /// dia de la 0.16 (`AAAA-MM-DD`, anteriores a TASK-052) no tienen
+    /// instante, pero si dia (F8-1).
+    pub texto_fecha: &'a str,
     /// Fase (`start`, `review`, `pausa`...); vacia sin la columna.
     pub fase: &'a str,
     /// Modo (`manual`, `automatico`...); vacio sin la columna.
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/02-en-curso/TASK-058a/evidencia-efecto.md                                           | 42 ++++++++++++++++++++++++++++++++++++++++++
 tareas/{01-en-diseno => 02-en-curso}/TASK-058a/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-058a/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-058a/tarea.md                                    | 12 ++++++++++--
 4 files changed, 52 insertions(+), 2 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/metricas.rs"
````

````
crates/tc2/tests/metricas.rs | 226 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 1 file changed, 226 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `resumen` (crates/tc2/src/metricas/agregado.rs:67) ~ `Resumen` (crates/tc2/src/doctor/mod.rs:159), `resumen` (crates/tc2/src/doctor/mod.rs:439), `Resumen` (crates/tc2/src/plan/operacion.rs:86) y 2 mas
- `Fila` (crates/tc2/src/metricas/fila.rs:32) ~ `fila` (crates/tc2/src/auto/fase.rs:248), `fila` (crates/tc2/src/ciclo/operacion.rs:255), `Fila` (crates/tc2/src/doctor/capacidades.rs:49) y 7 mas
- `marca` (crates/tc2/src/metricas/fila.rs:59) ~ `Marca` (crates/tc2/src/estado/frescura.rs:192), `marcar` (crates/tc2/src/estimacion/historico.rs:237)
- `fila` (crates/tc2/src/metricas/fila.rs:93) ~ `fila` (crates/tc2/src/auto/fase.rs:248), `fila` (crates/tc2/src/ciclo/operacion.rs:255), `Fila` (crates/tc2/src/doctor/capacidades.rs:49) y 7 mas
- `nueva` (crates/tc2/src/metricas/fuente.rs:69) ~ `nueva` (crates/tc2/src/alta.rs:54), `nueva` (crates/tc2/src/alta.rs:323), `nueva` (crates/tc2/src/ciclo/liberar.rs:83) y 59 mas
- `rutas` (crates/tc2/src/metricas/fuente.rs:76) ~ `rutas` (crates/tc2/src/alta.rs:757), `rutas` (crates/tc2/src/estado/lectura.rs:19), `rutas` (crates/tc2/src/estado/lectura.rs:101) y 7 mas
- `leer` (crates/tc2/src/metricas/fuente.rs:80) ~ `leer` (crates/tc2/src/config/mod.rs:470), `leer` (crates/tc2/src/estado/dueno.rs:100), `leer` (crates/tc2/src/estado/frescura.rs:211) y 28 mas
- `leer_varios` (crates/tc2/src/metricas/fuente.rs:87) ~ `leer_varios` (crates/tc2/src/estado/lectura.rs:24), `leer_varios` (crates/tc2/src/estado/lectura.rs:121), `leer_varios` (crates/tc2/src/toma/mod.rs:230)
- `abrir` (crates/tc2/src/metricas/fuente.rs:109) ~ `abrir` (crates/tc2/src/confianza/mod.rs:96)
- `filas` (crates/tc2/src/metricas/fuente.rs:136) ~ `filas` (crates/tc2/src/seleccion/tabla.rs:126), `filas` (crates/tc2/src/tablero.rs:120), `filas` (crates/tc2/tests/comun/toolsaweb.rs:24)
- `Opciones` (crates/tc2/src/metricas/mod.rs:41) ~ `Opciones` (crates/tc2/src/actualizar_cli.rs:96), `Opciones` (crates/tc2/src/desinstalar/mod.rs:42), `opciones` (crates/tc2/src/desinstalar/mod.rs:530) y 7 mas
- `uso` (crates/tc2/src/metricas/mod.rs:47) ~ `uso` (crates/tc2/src/alta.rs:140), `uso` (crates/tc2/src/ciclo/mod.rs:63), `uso` (crates/tc2/src/git/guardar.rs:21) y 7 mas
- `opciones` (crates/tc2/src/metricas/mod.rs:58) ~ `Opciones` (crates/tc2/src/actualizar_cli.rs:96), `Opciones` (crates/tc2/src/desinstalar/mod.rs:42), `opciones` (crates/tc2/src/desinstalar/mod.rs:530) y 7 mas
- `orden` (crates/tc2/src/metricas/mod.rs:97) ~ `orden` (crates/tc2/src/actualizar_cli.rs:138), `orden` (crates/tc2/src/auto/mod.rs:73), `orden` (crates/tc2/src/confianza/mod.rs:294) y 19 mas
- `con_datos` (crates/tc2/src/metricas/mod.rs:177) ~ `con_datos` (crates/tc2/src/estimacion/forma.rs:148)
- ... y 2 mas (tope 15)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `Fila` (crates/tc2/src/metricas/fila.rs:32) ~ `fila` (crates/tc2/src/metricas/fila.rs:93)
- `Opciones` (crates/tc2/src/metricas/mod.rs:41) ~ `opciones` (crates/tc2/src/metricas/mod.rs:58)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `uso` (crates/tc2/src/metricas/mod.rs:47) ~ `uso` (crates/tc2/src/hallazgos/orden.rs:103): 100 %
- `uso` (crates/tc2/src/metricas/mod.rs:47) ~ `uso` (crates/tc2/src/importar/mod.rs:261): 100 %
- `uso` (crates/tc2/src/metricas/mod.rs:47) ~ `uso` (crates/tc2/src/plan/mod.rs:76): 100 %
- `uso` (crates/tc2/src/metricas/mod.rs:47) ~ `uso` (crates/tc2/src/seleccion/orden.rs:368): 100 %
- `uso` (crates/tc2/src/metricas/mod.rs:47) ~ `uso_seleccion` (crates/tc2/src/seleccion/orden.rs:526): 100 %
- `uso` (crates/tc2/src/metricas/mod.rs:47) ~ `uso_approve` (crates/tc2/src/plan/mod.rs:168): 86 %

