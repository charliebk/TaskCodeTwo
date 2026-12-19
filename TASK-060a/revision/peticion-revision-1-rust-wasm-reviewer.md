# Peticion de revision — TASK-060a (ronda 1)

- Tarea: TASK-060a — informe por versión frente a la anterior y auditorías (parte a de TASK-060)
- Rama revisada: feature/task-060-f8-3-ciclo-de-iteracion
- Rama base: develop
- Commit revisado (HEAD): 39144636f2dda25368789876373b04b9fa29d552
- Fecha: 2026-12-08
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-060a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-060a/tarea.md
- tareas/03-en-revision/TASK-060a/planificacion/
- crates/distribucion/src/lib.rs
- crates/tc2/src/i18n/catalogo/metricas.rs
- crates/tc2/src/lote/informe.rs
- crates/tc2/src/metricas/agregado.rs
- crates/tc2/src/metricas/fila.rs
- crates/tc2/src/metricas/informe.rs
- crates/tc2/src/metricas/mod.rs

## Commits a revisar (git log develop..HEAD)

````
39144636 docs(TASK-060a): constancia de autorrevision
032ea53d docs(TASK-060a): autorrevision 4D
42187fd6 test(TASK-060a): el carril del frontmatter llega a la fila
e7e7c5ce feat(TASK-060a): tc2 metricas --informe, version frente a la anterior y auditorias
7353fdff chore(TASK-060a): tarea en curso
````

## Diff de tu dominio (7 fichero(s) de 7; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/distribucion/src/lib.rs b/crates/distribucion/src/lib.rs
index 59e88256..35d7d4ed 100644
--- a/crates/distribucion/src/lib.rs
+++ b/crates/distribucion/src/lib.rs
@@ -201,6 +201,13 @@ pub fn siguiente_parche(v: &str) -> Option<String> {
     version_valida(&siguiente).then_some(siguiente)
 }
 
+/// Si `b` sube el primer componente de `a` (`1.4.0` -> `2.0.0`, tambien a
+/// una prerelease `2.0.0-rc.1`): una version mayor. `None` si alguna no es
+/// una version ([`version_valida`]).
+pub fn sube_mayor(a: &str, b: &str) -> Option<bool> {
+    Some(partes_version(b)?.0[0] > partes_version(a)?.0[0])
+}
+
 fn partes_version(v: &str) -> Option<([u64; 3], Option<&str>)> {
     if !version_valida(v) {
         return None;
diff --git a/crates/tc2/src/i18n/catalogo/metricas.rs b/crates/tc2/src/i18n/catalogo/metricas.rs
index b8967cdc..9bf8d037 100644
--- a/crates/tc2/src/i18n/catalogo/metricas.rs
+++ b/crates/tc2/src/i18n/catalogo/metricas.rs
@@ -2,8 +2,8 @@
 
 crate::i18n::textos! {
     USO_METRICAS {
-        es: "uso: metricas [--json] [--por-version] [--hasta AAAA-MM-DD] [--repo DIR]...",
-        en: "usage: metricas [--json] [--por-version] [--hasta YYYY-MM-DD] [--repo DIR]...",
+        es: "uso: metricas [--json] [--por-version | --informe X.Y.Z] [--hasta AAAA-MM-DD] [--repo DIR]...",
+        en: "usage: metricas [--json] [--por-version | --informe X.Y.Z] [--hasta YYYY-MM-DD] [--repo DIR]...",
     }
     REPO_INEXISTENTE {
         es: "--repo {repo}: no es una carpeta; pasa la raiz de un repo git (no se ha leido nada)",
@@ -45,4 +45,16 @@ crate::i18n::textos! {
         es: "CI repetidos: pares (arbol, perfil) con mas de una linea «ejecutada» en check-run verdes verificacion (app Actions) leidos por la API. No son minutos de reloj. «—» = no se leyo (sin credencial, sin PR, GitLab o fallo).",
         en: "Repeated CI: (tree, profile) pairs with more than one «ejecutada» line in green verificacion check-runs (Actions app) read via the API. Not wall-clock minutes. «—» = not read (no credential, no PR, GitLab, or failure).",
     }
+    VERSION_SIN_TAREAS {
+        es: "ningun proyecto tiene tareas terminadas con la version de cierre {version}: mira las versiones con --por-version",
+        en: "no project has finished tasks with closing version {version}: see the versions with --por-version",
+    }
+    CABECERA_INFORME {
+        es: "| proyecto | cifra | anterior | actual | diferencia |",
+        en: "| project | figure | previous | current | difference |",
+    }
+    NOTA_INFORME {
+        es: "Version del metodo (la del ultimo finish) frente a la anterior en semver con tareas terminadas, prereleases incluidas; el grupo sin version nunca es la anterior. Cifras de --por-version; por carril, la mediana de plan a finish de las de ese carril (sin_carril: las que no lo tienen, como las de la 0.16); ci_repetidas, suma por PR distinto. «—» = sin dato (nunca 0). Auditorias en docs/auditoria/ (AUDITORIA-vX.Y.Z[-AAAA-MM-DD].md; la externa, AUDITORIA-EXTERNA-..., solo si sube el primer numero): pendiente es un aviso, no bloquea.",
+        en: "Method version (that of the last finish) against the previous semver version with finished tasks, prereleases included; the no-version group is never the previous one. Figures from --por-version; per lane, the plan-to-finish median of that lane (sin_carril: tasks without one, such as 0.16 ones); ci_repetidas, sum per distinct PR. «—» = no data (never 0). Audits in docs/auditoria/ (AUDITORIA-vX.Y.Z[-YYYY-MM-DD].md; the external one, AUDITORIA-EXTERNA-..., only when the first number goes up): pending is a warning, it does not block.",
+    }
 }
diff --git a/crates/tc2/src/lote/informe.rs b/crates/tc2/src/lote/informe.rs
index 0255c032..8f356596 100644
--- a/crates/tc2/src/lote/informe.rs
+++ b/crates/tc2/src/lote/informe.rs
@@ -275,6 +275,7 @@ mod tests {
             hallazgos: crate::metricas::hallazgos::ResumenHallazgos::default(),
             veredicto_ronda1: None,
             a_la_primera: false,
+            carril: None,
         }
     }
 
diff --git a/crates/tc2/src/metricas/agregado.rs b/crates/tc2/src/metricas/agregado.rs
index 33dc6fb9..dbb657cc 100644
--- a/crates/tc2/src/metricas/agregado.rs
+++ b/crates/tc2/src/metricas/agregado.rs
@@ -171,6 +171,7 @@ mod tests {
             hallazgos: ResumenHallazgos::default(),
             veredicto_ronda1: None,
             a_la_primera: false,
+            carril: None,
         }
     }
 
diff --git a/crates/tc2/src/metricas/fila.rs b/crates/tc2/src/metricas/fila.rs
index aa95e1ee..c9c1ce22 100644
--- a/crates/tc2/src/metricas/fila.rs
+++ b/crates/tc2/src/metricas/fila.rs
@@ -73,6 +73,8 @@ pub struct Fila {
     pub veredicto_ronda1: Option<VeredictoInforme>,
     /// Si cerro a la primera (una ronda y veredicto aprobada / verde).
     pub a_la_primera: bool,
+    /// Carril del frontmatter (2.0); las de la 0.16 no lo tienen.
+    pub carril: Option<String>,
 }
 
 impl Fila {
@@ -134,7 +136,7 @@ fn es_revision_ia(nombre: &str) -> bool {
 /// La fila de `doc` en `proyecto`, con los nombres de los ficheros de su
 /// carpeta `revision/` (`informes`).
 pub fn fila(proyecto: &str, doc: &Documento, informes: &[&str]) -> Fila {
-    let (id, estado, tokens, cuerpo) = match doc {
+    let (id, estado, tokens, cuerpo, carril) = match doc {
         // Formato 1 (0.16): solo tres fases; las dos de F8-2 quedan sin dato.
         Documento::Formato1(t, c) => (
             &t.id,
@@ -147,10 +149,12 @@ pub fn fila(proyecto: &str, doc: &Documento, informes: &[&str]) -> Fila {
                 None,
             ],
             c,
+            None,
         ),
-        Documento::Formato2(t, c) => (&t.id, &t.estado, t.tokens_por_fase(), c),
+        Documento::Formato2(t, c) => (&t.id, &t.estado, t.tokens_por_fase(), c, t.carril.clone()),
     };
     let mut f = fila_vacia(proyecto, id, estado, tokens);
+    f.carril = carril;
     let solo_nombres: Vec<&str> = informes
         .iter()
         .filter(|n| ronda_de_informe(n).is_some() || es_revision_ia(n))
@@ -177,6 +181,7 @@ fn fila_vacia(proyecto: &str, id: &str, estado: &str, tokens: [Option<u64>; 5])
         hallazgos: ResumenHallazgos::default(),
         veredicto_ronda1: None,
         a_la_primera: false,
+        carril: None,
     }
 }
 
@@ -377,7 +382,12 @@ pub(crate) mod tests {
         assert_eq!(f.tokens_total(), Some(150));
         // Mutacion: seguir en 3 fases dejaria total 60.
         assert_ne!(f.tokens_total(), Some(60));
-        let _ = &mut t;
+        assert_eq!(f.carril, None);
+        // TASK-060a: el carril del frontmatter llega a la fila (el informe
+        // da el tiempo por carril). Mutacion: no copiarlo deja `None`.
+        t = t.replace("carril: null", "carril: completo");
+        let f = fila("p", &crate::tarea::leer(&t)?, &[]);
+        assert_eq!(f.carril.as_deref(), Some("completo"));
         Ok(())
     }
 
diff --git a/crates/tc2/src/metricas/informe.rs b/crates/tc2/src/metricas/informe.rs
new file mode 100644
index 00000000..dc0f28bd
--- /dev/null
+++ b/crates/tc2/src/metricas/informe.rs
@@ -0,0 +1,468 @@
+//! El informe de una version del metodo frente a la anterior (F8-3, RR-05,
+//! P9 del plan): las cifras de [`por_version`] de las dos, lado a lado, y
+//! si la version tiene su auditoria interna y, cuando sube el primer
+//! componente semver, la externa sin contexto.
+//!
+//! - La version es la de cierre ([`Fila::version_cierre`]): la de la
+//!   herramienta que hizo el ultimo `finish`, la del metodo; no el tag del
+//!   proyecto (eso es `tc2 release`).
+//! - «La anterior» es la version justo antes en orden semver de las que
+//!   tienen tareas terminadas, prereleases incluidas; el grupo sin version
+//!   nunca lo es.
+//! - Una cifra sin dato en un lado es `None` (`—` al pintar), nunca 0.
+//! - Las cifras salen de [`CIFRAS`]: añadir una (F8-6, F8-7) es añadir una
+//!   fila a esa tabla.
+//! - Auditorias, por nombre en `docs/auditoria/`: `AUDITORIA-vX.Y.Z.md` o
+//!   `AUDITORIA-vX.Y.Z-AAAA-MM-DD.md` (y lo mismo con `AUDITORIA-EXTERNA-`).
+//!   Solo se avisan; no bloquean.
+//!
+//! Puro: los nombres de fichero y la CI ya leida vienen de fuera.
+
+use std::collections::BTreeSet;
+
+use super::agregado::{GrupoVersion, por_version};
+use super::fila::Fila;
+use crate::tarea::TERMINADA;
+
+/// Una cifra de las dos versiones.
+#[derive(Debug, Clone, PartialEq)]
+pub struct Cifra {
+    /// Nombre estable (sirve de clave en JSON y de fila en la tabla).
+    pub nombre: String,
+    /// En la version anterior; `None` sin dato o sin anterior.
+    pub anterior: Option<f64>,
+    /// En la version pedida; `None` sin dato.
+    pub actual: Option<f64>,
+}
+
+impl Cifra {
+    /// `actual - anterior` con dos decimales; `None` si falta un lado.
+    pub fn delta(&self) -> Option<f64> {
+        Some(((self.actual? - self.anterior?) * 100.0).round() / 100.0)
+    }
+}
+
+/// Si hay una auditoria para la version.
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub enum Auditoria {
+    /// El fichero que la contiene.
+    Presente(String),
+    /// Le toca y no esta.
+    Pendiente,
+    /// No le toca (la externa, si la version no es mayor).
+    NoAplica,
+}
+
+impl Auditoria {
+    /// El valor de la linea: `presente`, `pendiente` o `no-aplica`.
+    pub fn clave(&self) -> &'static str {
+        match self {
+            Self::Presente(_) => "presente",
+            Self::Pendiente => "pendiente",
+            Self::NoAplica => "no-aplica",
+        }
+    }
+}
+
+/// Las dos auditorias de una version (P9).
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub struct Auditorias {
+    /// Interna, una por version.
+    pub interna: Auditoria,
+    /// Externa sin contexto, solo por version mayor.
+    pub externa: Auditoria,
+}
+
+/// El informe de una version frente a la anterior en un proyecto.
+#[derive(Debug, Clone, PartialEq)]
+pub struct InformeVersion {
+    /// La version pedida.
+    pub version: String,
+    /// La anterior; `None` si es la primera con tareas.
+    pub anterior: Option<String>,
+    /// Las cifras, en el orden de [`CIFRAS`] y despues las de carril y CI.
+    pub cifras: Vec<Cifra>,
+    /// Sus auditorias.
+    pub auditorias: Auditorias,
+}
+
+/// Una cifra de un grupo.
+type Extractor = fn(&GrupoVersion) -> Option<f64>;
+
+fn severidad(g: &GrupoVersion, i: usize) -> Option<f64> {
+    (g.con_hallazgos > 0).then(|| f64::from(g.hallazgos_por_severidad[i]))
+}
+
+fn tokens(g: &GrupoVersion, i: usize) -> Option<f64> {
+    g.tokens[i].media
+}
+
+/// Las cifras de P9 que salen de un [`GrupoVersion`]. Los tokens van en el
+/// orden de `FASES_TOKENS` (lo comprueba un test).
+pub const CIFRAS: &[(&str, Extractor)] = &[
+    ("plan_a_finish_mediana_min", |g| g.mediana_total_min),
+    ("rondas_media", |g| g.rondas_media),
+    ("pct_a_la_primera", |g| g.pct_aprobada_primera),
+    ("hallazgos_critico", |g| severidad(g, 0)),
+    ("hallazgos_importante", |g| severidad(g, 1)),
+    ("hallazgos_menor", |g| severidad(g, 2)),
+    ("tokens_diseno_media", |g| tokens(g, 0)),
+    ("tokens_implementacion_media", |g| tokens(g, 1)),
+    ("tokens_revision_media", |g| tokens(g, 2)),
+    ("tokens_verificacion_media", |g| tokens(g, 3)),
+    ("tokens_operaciones_git_media", |g| tokens(g, 4)),
+];
+
+/// El grupo de `version` y el anterior en `grupos` (en el orden de
+/// [`por_version`]). `None` si no hay grupo de `version`.
+pub fn frente_a_anterior<'a>(
+    grupos: &'a [GrupoVersion],
+    version: &str,
+) -> Option<(&'a GrupoVersion, Option<&'a GrupoVersion>)> {
+    let i = grupos
+        .iter()
+        .position(|g| g.version.as_deref() == Some(version))?;
+    let anterior = i
+        .checked_sub(1)
+        .and_then(|j| grupos.get(j))
+        .filter(|g| g.version.is_some());
+    Some((&grupos[i], anterior))
+}
+
+/// `nombre` es `<prefijo><version>.md` o `<prefijo><version>-AAAA-MM-DD.md`.
+fn es_de_version(nombre: &str, prefijo: &str, version: &str) -> bool {
+    let Some(resto) = nombre
+        .strip_prefix(prefijo)
+        .and_then(|r| r.strip_prefix(version))
+        .and_then(|r| r.strip_suffix(".md"))
+    else {
+        return false;
+    };
+    resto.is_empty()
+        || resto.strip_prefix('-').is_some_and(|d| {
+            d.len() == 10 && crate::fecha::ms_de_iso(d).is_some() && !d.contains('T')
+        })
+}
+
+fn buscar(nombres: &[String], prefijo: &str, version: &str) -> Auditoria {
+    nombres
+        .iter()
+        .find(|n| es_de_version(n, prefijo, version))
+        .map_or(Auditoria::Pendiente, |n| Auditoria::Presente(n.clone()))
+}
+
+/// Las auditorias de `version` entre los `nombres` de `docs/auditoria/`.
+/// La externa solo aplica si `version` sube el primer componente de
+/// `anterior` (sin anterior, no aplica).
+pub fn auditorias(version: &str, anterior: Option<&str>, nombres: &[String]) -> Auditorias {
+    let v = format!("v{version}");
+    let mayor = anterior.and_then(|a| distribucion::sube_mayor(a, version)) == Some(true);
+    Auditorias {
+        interna: buscar(nombres, "AUDITORIA-", &v),
+        externa: if mayor {
+            buscar(nombres, "AUDITORIA-EXTERNA-", &v)
+        } else {
+            Auditoria::NoAplica
+        },
+    }
+}
+
+/// La CI de una tarea ya leida: su PR y sus repetidas.
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub struct CiDeTarea {
+    /// `TASK-NNN`.
+    pub id: String,
+    /// El PR de su rama; `None` sin PR o sin leer.
+    pub pr: Option<u64>,
+    /// Pares (arbol, perfil) repetidos en ese PR.
+    pub repetidas: Option<u64>,
+}
+
+/// Verificaciones repetidas de las terminadas de `version`: suma por PR
+/// distinto (las tareas de un lote comparten PR y cuentan una vez). `None`
+/// si la lectura del proyecto fue parcial o ninguna tarea tiene PR leido.
+fn ci_de_version(filas: &[Fila], version: &str, ci: &[CiDeTarea], parcial: bool) -> Option<f64> {
+    if parcial {
+        return None;
+    }
+    let ids: BTreeSet<&str> = filas
+        .iter()
+        .filter(|f| f.estado == TERMINADA && f.version_cierre.as_deref() == Some(version))
+        .map(|f| f.id.as_str())
+        .collect();
+    let mut prs: BTreeSet<u64> = BTreeSet::new();
+    let mut suma = 0u64;
+    for c in ci.iter().filter(|c| ids.contains(c.id.as_str())) {
+        if let (Some(pr), Some(n)) = (c.pr, c.repetidas)
+            && prs.insert(pr)
+        {
+            suma = suma.saturating_add(n);
+        }
+    }
+    (!prs.is_empty()).then_some(suma as f64)
+}
+
+/// La mediana de plan a finish de `version` y de `anterior` en las filas
+/// de cada carril (las sin carril, en `sin_carril`).
+fn por_carril(filas: &[Fila], version: &str, anterior: Option<&str>) -> Vec<Cifra> {
+    let en = |v: Option<&str>, f: &Fila| v.is_some() && f.version_cierre.as_deref() == v;
+    let etiqueta = |f: &Fila| f.carril.clone().unwrap_or_else(|| "sin_carril".to_owned());
+    let carriles: BTreeSet<String> = filas
+        .iter()
+        .filter(|f| f.estado == TERMINADA && (en(Some(version), f) || en(anterior, f)))
+        .map(etiqueta)
+        .collect();
+    carriles
+        .into_iter()
+        .map(|c| {
+            let de: Vec<Fila> = filas.iter().filter(|f| etiqueta(f) == c).cloned().collect();
+            let grupos = por_version(&de);
+            let mediana = |v: Option<&str>| {
+                grupos
+                    .iter()
+                    .find(|g| v.is_some() && g.version.as_deref() == v)
+                    .and_then(|g| g.mediana_total_min)
+            };
+            Cifra {
+                nombre: format!("plan_a_finish_mediana_min.carril={c}"),
+                anterior: mediana(anterior),
+                actual: mediana(Some(version)),
+            }
+        })
+        .collect()
+}
+
+/// El informe de `version` con las `filas` de un proyecto, su CI leida
+/// (`parcial` si alguna lectura fallo) y los `nombres` de
+/// `docs/auditoria/`. `None` si `version` no tiene tareas terminadas.
+pub fn informe(
+    filas: &[Fila],
+    version: &str,
+    ci: &[CiDeTarea],
+    parcial: bool,
+    nombres: &[String],
+) -> Option<InformeVersion> {
+    let grupos = por_version(filas);
+    let (actual, anterior) = frente_a_anterior(&grupos, version)?;
+    let v_ant = anterior.and_then(|g| g.version.clone());
+    let mut cifras: Vec<Cifra> = CIFRAS
+        .iter()
+        .map(|(nombre, f)| Cifra {
+            nombre: (*nombre).to_owned(),
+            anterior: anterior.and_then(f),
+            actual: f(actual),
+        })
+        .collect();
+    cifras.extend(por_carril(filas, version, v_ant.as_deref()));
+    cifras.push(Cifra {
+        nombre: "ci_repetidas".to_owned(),
+        anterior: v_ant
+            .as_deref()
+            .and_then(|a| ci_de_version(filas, a, ci, parcial)),
+        actual: ci_de_version(filas, version, ci, parcial),
+    });
+    Some(InformeVersion {
+        version: version.to_owned(),
+        auditorias: auditorias(version, v_ant.as_deref(), nombres),
+        anterior: v_ant,
+        cifras,
+    })
+}
+
+#[cfg(test)]
+mod tests {
+    use super::super::fila::FASES_TOKENS;
+    use super::super::hallazgos::ResumenHallazgos;
+    use super::*;
+
+    /// [`CIFRAS`] nombra los tokens en el orden de [`FASES_TOKENS`].
+    fn nombres_de_tokens() -> Vec<String> {
+        FASES_TOKENS
+            .iter()
+            .map(|f| format!("tokens_{f}_media"))
+            .collect()
+    }
+
+    fn f(id: &str, version: Option<&str>, total: Option<f64>, carril: Option<&str>) -> Fila {
+        Fila {
+            proyecto: "p".to_owned(),
+            id: id.to_owned(),
+            estado: TERMINADA.to_owned(),
+            version_cierre: version.map(str::to_owned),
+            dia_cierre: None,
+            total_min: total,
+            diseno_min: None,
+            curso_min: None,
+            revision_min: None,
+            rondas: None,
+            tokens: [None; 5],
+            hallazgos: ResumenHallazgos::default(),
+            veredicto_ronda1: None,
+            a_la_primera: false,
+            carril: carril.map(str::to_owned),
+        }
+    }
+
+    fn cifra<'a>(i: &'a InformeVersion, nombre: &str) -> Option<&'a Cifra> {
+        i.cifras.iter().find(|c| c.nombre == nombre)
+    }
+
+    /// Criterio 2 (test 1): la anterior es la de justo antes en semver,
+    /// prerelease incluida; la primera no tiene; el grupo sin version nunca
+    /// es la anterior; sin dato en un lado no hay delta (no 0).
+    /// Mutaciones: tomar `i + 1`, aceptar el grupo `None`, pintar 0.
+    #[test]
+    fn anterior_en_semver_y_sin_dato_no_es_cero() {
+        let filas = vec![
+            f("T-1", Some("0.9.0"), Some(30.0), None),
+            f("T-2", Some("0.10.0-dev"), None, None),
+            f("T-3", Some("0.10.0"), Some(10.0), None),
+            f("T-4", None, Some(5.0), None),
+        ];
+        let g = por_version(&filas);
+        let ant =
+            |v: &str| frente_a_anterior(&g, v).map(|(_, a)| a.and_then(|x| x.version.clone()));
+        assert_eq!(ant("0.10.0"), Some(Some("0.10.0-dev".to_owned())));
+        assert_eq!(ant("0.10.0-dev"), Some(Some("0.9.0".to_owned())));
+        assert_eq!(ant("0.9.0"), Some(None));
+        assert_eq!(ant("1.0.0"), None);
+        // El grupo sin version va al final: nada lo toma como anterior.
+        let solo = vec![
+            f("T-4", None, Some(5.0), None),
+            f("T-5", Some("1.0.0"), None, None),
+        ];
+        let g2 = por_version(&solo);
+        assert_eq!(
+            frente_a_anterior(&g2, "1.0.0").map(|(_, a)| a.is_none()),
+            Some(true)
+        );
+
+        let i = informe(&filas, "0.10.0", &[], false, &[]);
+        let m = i
+            .as_ref()
+            .and_then(|i| cifra(i, "plan_a_finish_mediana_min"));
+        assert_eq!(
+            m.map(|c| (c.anterior, c.actual, c.delta())),
+            Some((None, Some(10.0), None))
+        );
+        let i9 = informe(&filas, "0.9.0", &[], false, &[]);
+        assert_eq!(i9.as_ref().map(|i| i.anterior.clone()), Some(None));
+        let c = Cifra {
+            nombre: "x".into(),
+            anterior: Some(30.0),
+            actual: Some(10.5),
+        };
+        assert_eq!(c.delta(), Some(-19.5));
+        assert_eq!(
+            nombres_de_tokens(),
+            CIFRAS[6..]
+                .iter()
+                .map(|(n, _)| (*n).to_owned())
+                .collect::<Vec<_>>()
+        );
+    }
+
+    /// Criterio 2 (test 2): la mediana por carril es la de `por_version`
+    /// sobre las filas de ese carril; la CI suma una vez por PR y queda en
+    /// `None` con lectura parcial o sin PR. Mutaciones: sumar el lote dos
+    /// veces, tratar `None` como 0.
+    #[test]
+    fn carril_y_ci_por_version() {
+        let filas = vec![
+            f("T-1", Some("1.0.0"), Some(10.0), Some("rapido")),
+            f("T-2", Some("1.0.0"), Some(30.0), Some("rapido")),
+            f("T-3", Some("1.0.0"), Some(90.0), Some("completo")),
+            f("T-4", Some("1.1.0"), Some(20.0), Some("rapido")),
+            f("T-5", Some("1.1.0"), Some(40.0), None),
+            f("T-6", Some("1.1.0"), Some(50.0), None),
+        ];
+        let ci = vec![
+            CiDeTarea {
+                id: "T-4".into(),
+                pr: Some(7),
+                repetidas: Some(2),
+            },
+            CiDeTarea {
+                id: "T-5".into(),
+                pr: Some(7),
+                repetidas: Some(2),
+            },
+            CiDeTarea {
+                id: "T-6".into(),
+                pr: Some(8),
+                repetidas: Some(1),
+            },
+            CiDeTarea {
+                id: "T-1".into(),
+                pr: None,
+                repetidas: None,
+            },
+        ];
+        let i = informe(&filas, "1.1.0", &ci, false, &[]);
+        let par = |n: &str| {
+            i.as_ref()
+                .and_then(|i| cifra(i, n))
+                .map(|c| (c.anterior, c.actual))
+        };
+        assert_eq!(
+            par("plan_a_finish_mediana_min.carril=rapido"),
+            Some((Some(20.0), Some(20.0)))
+        );
+        assert_eq!(
+            par("plan_a_finish_mediana_min.carril=completo"),
+            Some((Some(90.0), None))
+        );
+        assert_eq!(
+            par("plan_a_finish_mediana_min.carril=sin_carril"),
+            Some((None, Some(45.0)))
+        );
+        assert_eq!(par("ci_repetidas"), Some((None, Some(3.0))));
+        let parcial = informe(&filas, "1.1.0", &ci, true, &[]);
+        let ci_p = parcial
+            .as_ref()
+            .and_then(|i| cifra(i, "ci_repetidas"))
+            .map(|c| c.actual);
+        assert_eq!(ci_p, Some(None));
+    }
+
+    /// Criterio 2 (test 3): la externa solo aplica si sube el primer
+    /// componente; sin fichero, pendiente; el nombre lleva la version entera
+    /// (`v2.0.0`, no `v2.0.00` ni `v2.0.0-rc.1`). Mutacion: mirar el segundo
+    /// componente.
+    #[test]
+    fn auditorias_por_nombre_y_version_mayor() {
+        let n = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
+        let hay = n(&[
+            "AUDITORIA-EXTERNA-v2.0.0.md",
+            "AUDITORIA-v2.0.0-2026-12-04.md",
+        ]);
+        let a = auditorias("2.0.0", Some("1.4.0"), &hay);
+        assert_eq!(
+            a.externa,
+            Auditoria::Presente("AUDITORIA-EXTERNA-v2.0.0.md".into())
+        );
+        assert_eq!(
+            a.interna,
+            Auditoria::Presente("AUDITORIA-v2.0.0-2026-12-04.md".into())
+        );
+        assert_eq!(
+            auditorias("2.1.0", Some("2.0.0"), &hay).externa,
+            Auditoria::NoAplica
+        );
+        assert_eq!(
+            auditorias("0.20.0", Some("0.19.0"), &hay).externa,
+            Auditoria::NoAplica
+        );
+        assert_eq!(auditorias("1.0.0", None, &hay).externa, Auditoria::NoAplica);
+        let otras = n(&[
+            "AUDITORIA-v2.0.00.md",
+            "AUDITORIA-EXTERNA-v2.0.0-rc.1.md",
+            "AUDITORIA-v2.0.0-x.md",
+        ]);
+        let b = auditorias("2.0.0", Some("1.9.9"), &otras);
+        assert_eq!(
+            (b.interna.clave(), b.externa.clave()),
+            ("pendiente", "pendiente")
+        );
+    }
+}
diff --git a/crates/tc2/src/metricas/mod.rs b/crates/tc2/src/metricas/mod.rs
index ff144710..41206102 100644
--- a/crates/tc2/src/metricas/mod.rs
+++ b/crates/tc2/src/metricas/mod.rs
@@ -15,12 +15,17 @@
 //!   `--hasta` deja las tareas cuyo ultimo `finish` es de ese dia o anterior
 //!   (una sin `finish` fechado no entra). Con `--json`, la linea en JSON con
 //!   `filas` o `por_version` y el hermano `ci`.
+//! - `--informe X.Y.Z` (F8-3, [`informe`](mod@informe)): en vez de las tablas,
+//!   la version frente a la anterior, con `version=`, `anterior=` y las dos
+//!   auditorias en la linea y una tabla por proyecto; con `--json`, el
+//!   hermano `informe`. Incompatible con `--por-version`.
 
 pub mod agregado;
 pub mod ci;
 pub mod fila;
 pub mod fuente;
 pub mod hallazgos;
+pub mod informe;
 pub mod presupuesto;
 
 use std::collections::BTreeMap;
@@ -68,6 +73,7 @@ pub const NOMBRE: &str = "metricas";
 #[derive(Debug, Clone, PartialEq, Eq, Default)]
 struct Opciones {
     por_version: bool,
+    informe: Option<String>,
     hasta: Option<String>,
     repos: Vec<PathBuf>,
 }
@@ -96,10 +102,21 @@ fn opciones(args: &[String]) -> Result<Opciones, Informe> {
                 }
                 o.hasta = Some(v);
             }
+            "--informe" if o.informe.is_none() => {
+                let v = valor_de(&mut it, uso)?;
+                let v = v.strip_prefix('v').unwrap_or(&v).to_owned();
+                if !distribucion::version_valida(&v) {
+                    return Err(uso("informe-invalido"));
+                }
+                o.informe = Some(v);
+            }
             "--repo" => o.repos.push(PathBuf::from(valor_de(&mut it, uso)?)),
             _ => return Err(uso("argumento-desconocido")),
         }
     }
+    if o.por_version && o.informe.is_some() {
+        return Err(uso("informe-y-por-version"));
+    }
     Ok(o)
 }
 
@@ -198,7 +215,11 @@ pub fn orden(args: &[String], json: bool, idioma: Idioma, dir: &Path, g: &Git) -
         .con("terminadas", terminadas.to_string())
         .con("ilegibles", ilegibles.to_string());
     if !sin_leer.is_empty() {
-        i = i.con_lista("ci-sin-leer", sin_leer);
+        i = i.con_lista("ci-sin-leer", sin_leer.clone());
+    }
+    if let Some(v) = o.informe.as_deref() {
+        let informes = informes_de(&filas, &proyectos, &raices, v, &ci_tareas, &sin_leer);
+        return salida_informe(i, v, &informes, json, idioma);
     }
     let grupos: Vec<(String, Vec<GrupoVersion>)> = if o.por_version {
         proyectos
@@ -234,6 +255,147 @@ pub fn orden(args: &[String], json: bool, idioma: Idioma, dir: &Path, g: &Git) -
     s
 }
 
+/// El informe de `version` de cada proyecto que la tiene, con su CI y los
+/// nombres de su `docs/auditoria/` (sin carpeta, ninguno).
+fn informes_de(
+    filas: &[Fila],
+    proyectos: &[String],
+    raices: &[PathBuf],
+    version: &str,
+    ci: &[CiTarea],
+    sin_leer: &[String],
+) -> Vec<(String, informe::InformeVersion)> {
+    proyectos
+        .iter()
+        .zip(raices)
+        .filter_map(|(p, raiz)| {
+            let de: Vec<Fila> = filas.iter().filter(|f| &f.proyecto == p).cloned().collect();
+            let ci_p: Vec<informe::CiDeTarea> = ci
+                .iter()
+                .filter(|c| &c.proyecto == p)
+                .map(|c| informe::CiDeTarea {
+                    id: c.id.clone(),
+                    pr: c.pr,
+                    repetidas: c.repetidas,
+                })
+                .collect();
+            let mut nombres: Vec<String> = std::fs::read_dir(raiz.join("docs").join("auditoria"))
+                .map(|d| {
+                    d.flatten()
+                        .map(|e| e.file_name().to_string_lossy().into_owned())
+                        .collect()
+                })
+                .unwrap_or_default();
+            nombres.sort();
+            informe::informe(&de, version, &ci_p, sin_leer.contains(p), &nombres)
+                .map(|i| (p.clone(), i))
+        })
+        .collect()
+}
+
+/// La salida de `--informe`: rechazada si ningun proyecto tiene la version.
+fn salida_informe(
+    i: Informe,
+    version: &str,
+    informes: &[(String, informe::InformeVersion)],
+    json: bool,
+    idioma: Idioma,
+) -> Salida {
+    if informes.is_empty() {
+        return Informe::nuevo(NOMBRE, Resultado::Rechazada)
+            .con("motivo", "version-sin-tareas")
+            .con("version", version)
+            .diagnostico(Mensaje::nuevo(&txt::VERSION_SIN_TAREAS).con("version", version))
+            .salida_en(json, idioma);
+    }
+    let lista = |f: &dyn Fn(&informe::InformeVersion) -> String| -> Vec<String> {
+        informes.iter().map(|(_, x)| f(x)).collect()
+    };
+    let ninguna = "ninguna".to_owned();
+    let i = i
+        .con("version", version)
+        .con_lista(
+            "anterior",
+            lista(&|x| x.anterior.clone().unwrap_or_else(|| ninguna.clone())),
+        )
+        .con_lista(
+            "auditoria-interna",
+            lista(&|x| x.auditorias.interna.clave().to_owned()),
+        )
+        .con_lista(
+            "auditoria-externa",
+            lista(&|x| x.auditorias.externa.clave().to_owned()),
+        );
+    if json {
+        let mut s = i.salida_en(true, idioma);
+        if let Ok(Value::Object(mut raiz)) = serde_json::from_str::<Value>(&i.json_en(idioma)) {
+            raiz.insert(
+                "informe".to_owned(),
+                Value::Array(informes.iter().map(informe_json).collect()),
+            );
+            s.stdout = format!("{}\n", Value::Object(raiz));
+        }
+        return s;
+    }
+    let mut s = i.salida_en(false, idioma);
+    s.stdout.push_str(&tabla_informe(informes, idioma));
+    s
+}
+
+fn auditoria_json(a: &informe::Auditoria) -> Value {
+    match a {
+        informe::Auditoria::Presente(f) => json!({"estado": a.clave(), "fichero": f}),
+        _ => json!({"estado": a.clave()}),
+    }
+}
+
+fn informe_json((proyecto, x): &(String, informe::InformeVersion)) -> Value {
+    json!({
+        "proyecto": proyecto,
+        "version": x.version,
+        "anterior": x.anterior,
+        "auditorias": {
+            "interna": auditoria_json(&x.auditorias.interna),
+            "externa": auditoria_json(&x.auditorias.externa),
+        },
+        "cifras": x.cifras.iter().map(|c| json!({
+            "nombre": c.nombre,
+            "anterior": c.anterior,
+            "actual": c.actual,
+            "delta": c.delta(),
+        })).collect::<Vec<_>>(),
+    })
+}
+
+fn tabla_informe(informes: &[(String, informe::InformeVersion)], idioma: Idioma) -> String {
+    let num = |x: f64| decimal((x * 100.0).round() / 100.0);
+    let mut t = String::new();
+    for (p, x) in informes {
+        t.push_str(&format!(
+            "{}\n|{}\n",
+            Mensaje::nuevo(&txt::CABECERA_INFORME).texto(idioma),
+            "---|".repeat(5)
+        ));
+        for c in &x.cifras {
+            t.push_str(&format!(
+                "| {} | {} | {} | {} | {} |\n",
+                p,
+                c.nombre,
+                celda(c.anterior, num),
+                celda(c.actual, num),
+                celda(c.delta(), |d| format!(
+                    "{}{}",
+                    if d > 0.0 { "+" } else { "" },
+                    num(d)
+                )),
+            ));
+        }
+    }
+    t.push_str(&Mensaje::nuevo(&txt::NOTA_INFORME).texto(idioma));
+    t.push('\n');
+    t
+}
+
 /// Filtra por `--hasta` manteniendo las ramas alineadas con las filas.
 fn hasta_con_ramas(
     filas: Vec<Fila>,
@@ -633,11 +795,20 @@ mod tests {
             (&["--hasta", "2026-13-01"][..], "hasta-invalida"),
             (&["--hasta", "2026-11-13T10:00"][..], "hasta-invalida"),
             (&["--repo"][..], "falta-valor"),
+            (&["--informe", "x.y"][..], "informe-invalido"),
+            (
+                &["--informe", "1.0.0", "--por-version"][..],
+                "informe-y-por-version",
+            ),
         ] {
             let r = opciones(&a(args));
             let e = r.as_ref().err().map(|i| (i.resultado, i.valor("motivo")));
             assert_eq!(e, Some((Resultado::Uso, Some(motivo))), "{args:?}");
         }
+        assert_eq!(
+            opciones(&a(&["--informe", "v2.0.0"]))?.informe.as_deref(),
+            Some("2.0.0")
+        );
         assert_eq!(
             opciones(&a(&["--hasta", "2026-11-13"]))?.hasta.as_deref(),
             Some("2026-11-13")
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-060a/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-060a/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-060a/tarea.md                                    | 11 ++++++++++-
 3 files changed, 10 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Cifra` (crates/tc2/src/metricas/informe.rs:29) ~ `cifra` (crates/tc2/src/lote/informe.rs:233), `cifra` (crates/tc2/src/metricas/agregado.rs:67)
- `clave` (crates/tc2/src/metricas/informe.rs:58) ~ `Clase` (crates/distribucion/src/lib.rs:337), `Clase` (crates/tc2/src/hallazgos/mod.rs:196), `clave` (crates/tc2/src/i18n/mod.rs:142) y 8 mas
- `severidad` (crates/tc2/src/metricas/informe.rs:92) ~ `Severidad` (crates/tc2/src/hallazgos/mod.rs:165)
- `tokens` (crates/tc2/src/metricas/informe.rs:96) ~ `token` (crates/tc2/src/plataforma/app_github.rs:282), `token` (crates/tc2/src/plataforma/conexion.rs:77), `token` (crates/tc2/src/plataforma/credenciales.rs:125) y 3 mas
- `buscar` (crates/tc2/src/metricas/informe.rs:147) ~ `buscar` (crates/tc2/src/progreso/mod.rs:82)
- `informe` (crates/tc2/src/metricas/informe.rs:238) ~ `informe` (crates/tc2/src/config/mod.rs:419), `Informe` (crates/tc2/src/contrato.rs:90), `informe` (crates/tc2/src/descarga.rs:157) y 11 mas
- `cifra` (crates/tc2/src/metricas/informe.rs:306) ~ `cifra` (crates/tc2/src/lote/informe.rs:233), `cifra` (crates/tc2/src/metricas/agregado.rs:67)
- `informes_de` (crates/tc2/src/metricas/mod.rs:260) ~ `informe_de` (crates/tc2/src/siguiente.rs:116), `informes_de` (crates/tc2/src/metricas/fuente.rs:201)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `Cifra` (crates/tc2/src/metricas/informe.rs:29) ~ `cifra` (crates/tc2/src/metricas/informe.rs:306)
- `Auditoria` (crates/tc2/src/metricas/informe.rs:47) ~ `Auditorias` (crates/tc2/src/metricas/informe.rs:69)
- `Auditoria` (crates/tc2/src/metricas/informe.rs:47) ~ `auditorias` (crates/tc2/src/metricas/informe.rs:157)
- `Auditorias` (crates/tc2/src/metricas/informe.rs:69) ~ `auditorias` (crates/tc2/src/metricas/informe.rs:157)
- `ci_de_version` (crates/tc2/src/metricas/informe.rs:184) ~ `es_de_version` (crates/tc2/src/metricas/informe.rs:133)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `InformeVersion` (crates/tc2/src/metricas/informe.rs:78) ~ `Objetivo` (crates/tc2/src/estimacion/estimar.rs:38): 100 %
- `clave` (crates/tc2/src/metricas/informe.rs:58) ~ `decidido_por` (crates/tc2/src/identidad.rs:80): 91 %
- `InformeVersion` (crates/tc2/src/metricas/informe.rs:78) ~ `Perfiles` (crates/tc2/src/config/mod.rs:118): 88 %
- `InformeVersion` (crates/tc2/src/metricas/informe.rs:78) ~ `Plugin` (crates/tc2/src/inventario.rs:136): 88 %
- `InformeVersion` (crates/tc2/src/metricas/informe.rs:78) ~ `Lectura` (crates/tc2/src/inventario.rs:254): 88 %
- `InformeVersion` (crates/tc2/src/metricas/informe.rs:78) ~ `Diario` (crates/tc2/src/lote/diario.rs:128): 88 %
- `InformeVersion` (crates/tc2/src/metricas/informe.rs:78) ~ `Persona` (crates/tc2/src/plataforma/personas.rs:38): 88 %
- `InformeVersion` (crates/tc2/src/metricas/informe.rs:78) ~ `FilaSeleccion` (crates/tc2/src/seleccion/tabla.rs:58): 88 %
- `InformeVersion` (crates/tc2/src/metricas/informe.rs:78) ~ `Cruce` (crates/tc2/src/solape.rs:104): 88 %

