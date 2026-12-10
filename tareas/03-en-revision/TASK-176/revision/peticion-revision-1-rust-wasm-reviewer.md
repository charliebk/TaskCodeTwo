# Peticion de revision — TASK-176 (ronda 1)

- Tarea: TASK-176 — avisos de desviacion y diluvio de la Regla 4D
- Rama revisada: feature/task-176-avisos-de-desviacion-y-diluvio-de-la-reg
- Rama base: develop
- Commit revisado (HEAD): 0cb3f67854fc1053c8ba55b3a5b205788afd7540
- Fecha: 2026-12-09
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-176 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-176/tarea.md
- tareas/03-en-revision/TASK-176/planificacion/
- crates/tc2/src/git/diff.rs
- crates/tc2/src/git/mod.rs
- crates/tc2/src/regla4d/alcance.rs
- crates/tc2/src/regla4d/mod.rs
- crates/tc2/src/revision/mod.rs
- crates/tc2/tests/revision.rs

## Commits a revisar (git log develop..HEAD)

````
0cb3f678 chore(TASK-176): autorrevision
a171b939 fix(TASK-176): umbral de diluvio sin desbordar con una duracion enorme
66139703 feat(TASK-176): review avisa de desviacion del plan aprobado y de diluvio sin bloquear
c14bec26 chore(TASK-176): tarea en curso
````

## Diff de tu dominio (6 fichero(s) de 6; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/git/diff.rs b/crates/tc2/src/git/diff.rs
index 690ce875..7393de21 100644
--- a/crates/tc2/src/git/diff.rs
+++ b/crates/tc2/src/git/diff.rs
@@ -1,7 +1,8 @@
 //! `diff-tarea`: resumen en una linea de lo que cambia la tarea frente a su
 //! base (ADR F1-4). El diff completo, a peticion, es de `review` (F6-2).
 //! [`ficheros_de_rama`]: los ficheros que toca una rama, para el aviso de
-//! solape de `start` (F3-11).
+//! solape de `start` (F3-11). [`numstat`]: lineas por fichero, para
+//! `diff-tarea` y el diluvio de `review` (TASK-176).
 
 use std::collections::BTreeSet;
 use std::path::Path;
@@ -44,6 +45,36 @@ pub fn ficheros_de_rama(
         .collect())
 }
 
+/// `git diff --numstat -z <desde...>`: `(ruta, anadidas, borradas)` por
+/// fichero. Un binario cuenta 0 y 0; en un renombrado (sin `--no-renames`),
+/// la ruta nueva. Lo usan `diff-tarea` y el diluvio de `review` (TASK-176).
+pub fn numstat(git: &Git, dir: &Path, op: &str, desde: &[&str]) -> Paso<Vec<(String, u64, u64)>> {
+    let mut args = vec!["--numstat", "-z"];
+    args.extend_from_slice(desde);
+    let s = exigir(git, dir, op, Subcomando::Diff, &args)?;
+    let mut v = Vec::new();
+    // Con -z: `<mas>\t<menos>\t<ruta>\0`; en binarios, `-\t-\t`; en un
+    // renombrado la ruta va vacia y siguen dos campos con las rutas.
+    let mut campos = s.split('\0');
+    while let Some(c) = campos.next() {
+        if c.is_empty() {
+            continue;
+        }
+        let mut partes = c.splitn(3, '\t');
+        let (a, b, ruta) = (partes.next(), partes.next(), partes.next());
+        let ruta = match ruta {
+            Some("") => {
+                campos.next();
+                campos.next().unwrap_or_default()
+            }
+            r => r.unwrap_or_default(),
+        };
+        let n = |x: Option<&str>| x.and_then(|x| x.parse().ok()).unwrap_or(0);
+        v.push((ruta.to_owned(), n(a), n(b)));
+    }
+    Ok(v)
+}
+
 /// El `merge-base` de `HEAD` con `base` y el diff sin contexto desde el
 /// hasta el worktree (`-U0`, sin renombrados: un fichero movido sale entero
 /// nuevo), para los candidatos 4D de `tc2 hallazgos candidatos` (TASK-170c).
@@ -125,25 +156,10 @@ fn diff_paso(git: &Git, dir: &Path, base: &str) -> Paso<Informe> {
     }
     let desde = exigir(git, dir, OP, Subcomando::MergeBase, &["HEAD", base])?;
     let desde = desde.trim();
-    let numstat = exigir(git, dir, OP, Subcomando::Diff, &["--numstat", "-z", desde])?;
-    let (mut ficheros, mut mas, mut menos) = (0usize, 0u64, 0u64);
-    // Con -z: `<mas>\t<menos>\t<ruta>\0`; en binarios, `-\t-\t`; en un
-    // renombrado la ruta va vacia y siguen dos campos con las rutas.
-    let mut campos = numstat.split('\0');
-    while let Some(c) = campos.next() {
-        if c.is_empty() {
-            continue;
-        }
-        let mut partes = c.splitn(3, '\t');
-        let (a, b, ruta) = (partes.next(), partes.next(), partes.next());
-        if ruta == Some("") {
-            campos.next();
-            campos.next();
-        }
-        ficheros += 1;
-        mas += a.and_then(|x| x.parse().ok()).unwrap_or(0);
-        menos += b.and_then(|x| x.parse().ok()).unwrap_or(0);
-    }
+    let filas = numstat(git, dir, OP, &[desde])?;
+    let ficheros = filas.len();
+    let mas: u64 = filas.iter().map(|f| f.1).sum();
+    let menos: u64 = filas.iter().map(|f| f.2).sum();
     Ok(Informe::nuevo(OP, Resultado::Ok)
         .con("base", base)
         .con("desde", corto(desde))
diff --git a/crates/tc2/src/git/mod.rs b/crates/tc2/src/git/mod.rs
index 8778e729..5f892a6f 100644
--- a/crates/tc2/src/git/mod.rs
+++ b/crates/tc2/src/git/mod.rs
@@ -22,7 +22,7 @@ pub(crate) mod remoto;
 mod tag;
 mod worktree;
 
-pub use diff::{diff_tarea, ficheros_de_rama};
+pub use diff::{diff_tarea, ficheros_de_rama, numstat};
 pub(crate) use diff::{renombres, texto_de_rama};
 pub use estado::{Cambio, Sello};
 pub use guardar::{
diff --git a/crates/tc2/src/regla4d/alcance.rs b/crates/tc2/src/regla4d/alcance.rs
new file mode 100644
index 00000000..7b93d8e8
--- /dev/null
+++ b/crates/tc2/src/regla4d/alcance.rs
@@ -0,0 +1,257 @@
+//! Desviacion y diluvio (TASK-176, parte 4 de TASK-170): avisos de `review`
+//! que nunca rechazan.
+//!
+//! - Desviacion: los ficheros del diff que el `plan-final.md` aprobado no
+//!   cita ([`rutas_del_plan`], [`desviadas`]).
+//! - Diluvio: las lineas cambiadas por encima de 10 por minuto de la
+//!   `Duracion estimada` del plan, o de 600 si no la trae ([`diluvio`];
+//!   umbral de Carlos, 2026-12-09, medido en las 9 tareas anteriores).
+
+/// Lineas por minuto estimado a partir de las que hay diluvio.
+pub const LINEAS_POR_MINUTO: u64 = 10;
+/// El umbral de un plan sin `Duracion estimada`.
+pub const UMBRAL_SIN_DURACION: u64 = 600;
+
+/// Lo que nunca cuenta como desviacion: estado de tareas, tests y ficheros
+/// que se generan o que toca el cierre.
+fn fuera_de_alcance(ruta: &str) -> bool {
+    ruta.starts_with("tareas/")
+        || ruta.starts_with("tests/")
+        || ruta.contains("/tests/")
+        || matches!(
+            ruta,
+            "CHANGELOG.md" | "Cargo.lock" | "docs/referencia.md" | "docs/referencia.en.md"
+        )
+}
+
+/// Lo que no cuenta para el diluvio: lo de [`fuera_de_alcance`] y toda la
+/// documentacion.
+fn fuera_del_diluvio(ruta: &str) -> bool {
+    fuera_de_alcance(ruta) || ruta.starts_with("docs/")
+}
+
+/// Los textos entre comillas invertidas de `plan` que parecen una ruta
+/// (llevan `/` o una extension, sin espacios), sin el `:linea` del final.
+pub fn rutas_del_plan(plan: &str) -> Vec<String> {
+    let mut v: Vec<String> = Vec::new();
+    for (i, trozo) in plan.split('`').enumerate() {
+        if i % 2 == 0 || trozo.is_empty() || trozo.contains(char::is_whitespace) {
+            continue;
+        }
+        let ruta = trozo
+            .split_once(':')
+            .map_or(trozo, |(r, _)| r)
+            .trim_start_matches("./");
+        let nombre = ruta.rsplit('/').next().unwrap_or(ruta);
+        let extension = nombre.rsplit_once('.').is_some_and(|(a, e)| {
+            !a.is_empty() && !e.is_empty() && e.chars().all(|c| c.is_ascii_alphanumeric())
+        });
+        if (ruta.contains('/') || extension) && !v.iter().any(|r| r == ruta) {
+            v.push(ruta.to_owned());
+        }
+    }
+    v
+}
+
+/// Si `ruta` (del diff, desde la raiz) es la `citada` o esta dentro: igual,
+/// acabada en `/<citada>`, o dentro de la carpeta `citada/`.
+fn casa(ruta: &str, citada: &str) -> bool {
+    match citada.strip_suffix('/') {
+        Some(carpeta) => ruta.starts_with(citada) || ruta.contains(&format!("/{carpeta}/")),
+        None => ruta == citada || ruta.ends_with(&format!("/{citada}")),
+    }
+}
+
+/// Las rutas de `diff` que no casan con ninguna de `citadas`, sin las que
+/// nunca cuentan (tareas, tests, generados).
+pub fn desviadas(diff: &[String], citadas: &[String]) -> Vec<String> {
+    diff.iter()
+        .filter(|r| !fuera_de_alcance(r) && !citadas.iter().any(|c| casa(r, c)))
+        .cloned()
+        .collect()
+}
+
+/// Los minutos de la linea `Duracion estimada: N min` de `plan`.
+pub fn duracion_estimada(plan: &str) -> Option<u64> {
+    plan.lines().find_map(|l| {
+        let resto = l.trim().strip_prefix("Duracion estimada:")?;
+        resto
+            .split_whitespace()
+            .next()?
+            .parse()
+            .ok()
+            .filter(|m| *m > 0)
+    })
+}
+
+/// `(lineas, umbral)` si las lineas cambiadas de `numstat` (`(ruta,
+/// anadidas, borradas)`), sin las que no cuentan, pasan del umbral de
+/// `minutos` (o de [`UMBRAL_SIN_DURACION`] sin duracion).
+pub fn diluvio(numstat: &[(String, u64, u64)], minutos: Option<u64>) -> Option<(u64, u64)> {
+    let lineas: u64 = numstat
+        .iter()
+        .filter(|(r, _, _)| !fuera_del_diluvio(r))
+        .map(|(_, mas, menos)| mas + menos)
+        .sum();
+    let umbral = minutos.map_or(UMBRAL_SIN_DURACION, |m| m.saturating_mul(LINEAS_POR_MINUTO));
+    (lineas > umbral).then_some((lineas, umbral))
+}
+
+/// Como mucho tantas rutas desviadas salen una a una en los avisos.
+pub const DESVIADAS_EN_AVISO: usize = 5;
+
+/// Los avisos de `review` para el `plan` aprobado, las rutas del diff y su
+/// numstat (`None` si no se leyo): `desviacion:<ruta>` (como mucho
+/// [`DESVIADAS_EN_AVISO`], y `desviacion-mas:<n>` con el resto) o
+/// `plan-sin-rutas`, y `diluvio:<lineas>/<umbral>` o `numstat-no-leido`.
+pub fn avisos(plan: &str, diff: &[String], numstat: Option<&[(String, u64, u64)]>) -> Vec<String> {
+    let mut v = Vec::new();
+    let citadas = rutas_del_plan(plan);
+    if citadas.is_empty() {
+        v.push("plan-sin-rutas".to_owned());
+    } else {
+        let fuera = desviadas(diff, &citadas);
+        v.extend(
+            fuera
+                .iter()
+                .take(DESVIADAS_EN_AVISO)
+                .map(|r| format!("desviacion:{r}")),
+        );
+        if fuera.len() > DESVIADAS_EN_AVISO {
+            v.push(format!(
+                "desviacion-mas:{}",
+                fuera.len() - DESVIADAS_EN_AVISO
+            ));
+        }
+    }
+    match numstat {
+        Some(n) => {
+            if let Some((lineas, umbral)) = diluvio(n, duracion_estimada(plan)) {
+                v.push(format!("diluvio:{lineas}/{umbral}"));
+            }
+        }
+        None => v.push("numstat-no-leido".to_owned()),
+    }
+    v
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    fn s(v: &[&str]) -> Vec<String> {
+        v.iter().map(|x| (*x).to_owned()).collect()
+    }
+
+    #[test]
+    fn rutas_del_plan_quita_linea_y_descarta_lo_que_no_es_ruta() {
+        let plan = "Toca `crates/tc2/src/git/diff.rs:128-146`, `revision/mod.rs` y \
+                    `lib.rs`; la carpeta `crates/tc2/src/regla4d/`. No son rutas: \
+                    `tc2 review`, `plan_aprobado`, `1.5`? y `.gitignore`. Repetida: `lib.rs`.";
+        assert_eq!(
+            rutas_del_plan(plan),
+            s(&[
+                "crates/tc2/src/git/diff.rs",
+                "revision/mod.rs",
+                "lib.rs",
+                "crates/tc2/src/regla4d/",
+                "1.5",
+            ])
+        );
+    }
+
+    #[test]
+    fn desviadas_por_sufijo_carpeta_y_excluidas() {
+        let citadas = s(&["revision/mod.rs", "crates/tc2/src/regla4d/", "lib.rs"]);
+        let diff = s(&[
+            "crates/tc2/src/revision/mod.rs",
+            "crates/tc2/src/regla4d/alcance.rs",
+            "crates/tc2/src/lib.rs",
+            "crates/tc2/src/otro/mod.rs",
+            "crates/tc2/src/mirevision/mod.rs.bak",
+            "xtask/src/regla4d/x.rs",
+            "tareas/02-en-curso/TASK-176/tarea.md",
+            "crates/tc2/tests/revision.rs",
+            "tests/raiz.rs",
+            "CHANGELOG.md",
+            "Cargo.lock",
+            "docs/referencia.md",
+            "docs/referencia.en.md",
+            "docs/guia.md",
+        ]);
+        assert_eq!(
+            desviadas(&diff, &citadas),
+            s(&[
+                "crates/tc2/src/otro/mod.rs",
+                "crates/tc2/src/mirevision/mod.rs.bak",
+                // La carpeta citada con su ruta entera no casa en otro sitio.
+                "xtask/src/regla4d/x.rs",
+                "docs/guia.md",
+            ])
+        );
+        // Una carpeta citada sin prefijo casa donde este.
+        assert!(desviadas(&s(&["xtask/src/regla4d/x.rs"]), &s(&["regla4d/"])).is_empty());
+        // Sin casar por prefijo suelto: `mod.rs` no casa con `xmod.rs`.
+        assert_eq!(
+            desviadas(&s(&["a/xmod.rs"]), &s(&["mod.rs"])),
+            s(&["a/xmod.rs"])
+        );
+    }
+
+    #[test]
+    fn diluvio_por_duracion_y_por_defecto() {
+        let n = |v: &[(&str, u64, u64)]| -> Vec<(String, u64, u64)> {
+            v.iter()
+                .map(|(r, a, b)| ((*r).to_owned(), *a, *b))
+                .collect()
+        };
+        let codigo = n(&[
+            ("src/a.rs", 300, 1),
+            ("tareas/x.md", 900, 0),
+            ("src/tests/t.rs", 900, 0),
+            ("docs/g.md", 900, 0),
+            ("Cargo.lock", 900, 0),
+        ]);
+        // 30 min: umbral 300; 301 lineas de codigo lo pasan, el resto no cuenta.
+        assert_eq!(diluvio(&codigo, Some(30)), Some((301, 300)));
+        // Justo en el umbral no avisa.
+        assert_eq!(diluvio(&n(&[("src/a.rs", 300, 0)]), Some(30)), None);
+        // Sin duracion, 600.
+        assert_eq!(diluvio(&codigo, None), None);
+        assert_eq!(diluvio(&n(&[("src/a.rs", 601, 0)]), None), Some((601, 600)));
+        assert_eq!(
+            duracion_estimada("x\nDuracion estimada: 75 min (de la rama...)\n"),
+            Some(75)
+        );
+        assert_eq!(duracion_estimada("Duracion estimada:  min (senales)"), None);
+        assert_eq!(duracion_estimada("Duracion estimada: 0 min"), None);
+        // Una duracion enorme no desborda el umbral.
+        assert_eq!(diluvio(&n(&[("src/a.rs", 1, 0)]), Some(u64::MAX)), None);
+    }
+
+    #[test]
+    fn avisos_de_review() {
+        let plan = "Duracion estimada: 10 min\n\nToca `src/a.rs`.\n";
+        let diff = s(&[
+            "src/a.rs", "b1.rs", "b2.rs", "b3.rs", "b4.rs", "b5.rs", "b6.rs", "b7.rs",
+        ]);
+        let n = vec![("src/a.rs".to_owned(), 150, 0)];
+        assert_eq!(
+            avisos(plan, &diff, Some(&n)),
+            s(&[
+                "desviacion:b1.rs",
+                "desviacion:b2.rs",
+                "desviacion:b3.rs",
+                "desviacion:b4.rs",
+                "desviacion:b5.rs",
+                "desviacion-mas:2",
+                "diluvio:150/100",
+            ])
+        );
+        assert_eq!(
+            avisos("sin rutas", &s(&["src/a.rs"]), None),
+            s(&["plan-sin-rutas", "numstat-no-leido"])
+        );
+        assert!(avisos(plan, &s(&["src/a.rs"]), Some(&[])).is_empty());
+    }
+}
diff --git a/crates/tc2/src/regla4d/mod.rs b/crates/tc2/src/regla4d/mod.rs
index 2530764a..9ac43ffb 100644
--- a/crates/tc2/src/regla4d/mod.rs
+++ b/crates/tc2/src/regla4d/mod.rs
@@ -2,5 +2,8 @@
 //!
 //! [`duplicacion`]: bloques nuevos del diff que ya estaban en la rama base
 //! (TASK-170c), que `tc2 hallazgos candidatos` saca como Candidatos 4D.
+//! [`alcance`]: desviacion del plan aprobado y diluvio, avisos de `review`
+//! que nunca rechazan (TASK-176).
 
+pub mod alcance;
 pub mod duplicacion;
diff --git a/crates/tc2/src/revision/mod.rs b/crates/tc2/src/revision/mod.rs
index 16ecd3ea..ac40c541 100644
--- a/crates/tc2/src/revision/mod.rs
+++ b/crates/tc2/src/revision/mod.rs
@@ -320,6 +320,18 @@ fn paso(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
         (&cfg, avisos_cfg),
         e.claude,
     );
+    // TASK-176: desviacion del plan aprobado y diluvio, solo avisos (en la
+    // linea y en `roles.revision`); nunca rechazan.
+    let mut sel = sel;
+    if t.plan_aprobado {
+        sel.avisos.extend(avisos_4d(
+            g,
+            &principal,
+            (&vista, id),
+            rutas.as_deref(),
+            (&base, &rama),
+        ));
+    }
     // 5. Push y PR con el agente. F6-6: antes de empujar, si el PR de la rama
     // ya existe y su check `revision-ia` termino, el informe de ese head (la
     // ronda anterior): despues del push el PR apunta al commit nuevo y ese
@@ -497,6 +509,30 @@ fn guardar_informe(
     }))
 }
 
+/// Los avisos de desviacion y diluvio (TASK-176) de la tarea `id` con el
+/// `plan-final.md` de la vista, las `rutas` del diff y el numstat del mismo
+/// rango (`origin/<base>...<rama>`): [`crate::regla4d::alcance::avisos`], o
+/// `plan-no-leido` si no hay plan que leer.
+fn avisos_4d(
+    g: &Git,
+    principal: &Path,
+    (vista, id): (&estado::Vista<'_>, &str),
+    rutas: Option<&[String]>,
+    (base, rama): (&str, &str),
+) -> Vec<String> {
+    use estado::Estado as _;
+    let Some(plan) = vista
+        .leer(&crate::plan::plantillas::ruta_plan_final(id))
+        .ok()
+        .flatten()
+    else {
+        return vec!["plan-no-leido".to_owned()];
+    };
+    let rango = format!("{}...{rama}", git::en_origin(base));
+    let numstat = git::numstat(g, principal, NOMBRE, &["--no-renames", &rango, "--"]).ok();
+    crate::regla4d::alcance::avisos(&plan, rutas.unwrap_or_default(), numstat.as_deref())
+}
+
 /// La seleccion de revision de la tarea `t` (F6-3) con `rutas`, las de
 /// `git diff --no-renames origin/<base>...<rama>` (`None` si no se pudo
 /// leer: aviso `sin-diff`), inventario y catalogo de
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-176/planificacion/brainstorm/peticion-unificador-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-176/planificacion/plan-final.md                       | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-176/tarea.md                                          | 8 +++++++-
 3 files changed, 7 insertions(+), 1 deletion(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/revision.rs"
````

````
crates/tc2/tests/revision.rs | 38 ++++++++++++++++++++++++++++++++++++++
 1 file changed, 38 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `casa` (crates/tc2/src/regla4d/alcance.rs:58) ~ `casa` (crates/tc2/src/git/guardar.rs:90)
- `avisos` (crates/tc2/src/regla4d/alcance.rs:107) ~ `aviso` (crates/tc2/src/desinstalar/mod.rs:225), `aviso` (crates/tc2/src/estado/frescura.rs:343), `Avisos` (crates/tc2/src/grafo.rs:178) y 1 mas

