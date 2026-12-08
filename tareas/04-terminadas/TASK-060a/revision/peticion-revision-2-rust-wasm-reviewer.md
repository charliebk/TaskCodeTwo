# Peticion de revision — TASK-060a (ronda 2)

- Tarea: TASK-060a — informe por versión frente a la anterior y auditorías (parte a de TASK-060)
- Rama revisada: feature/task-060-f8-3-ciclo-de-iteracion
- Rama base: develop
- Commit revisado (HEAD): c188f2c4698019e03dd66d0b08709edd2b07ac6d
- Fecha: 2026-12-08
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-060a (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 39144636f2dda25368789876373b04b9fa29d552 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (7 hallazgo(s)))

## Instrucciones para el agente revisor (verificacion acotada)

Eres un revisor INDEPENDIENTE del agente que implemento. La rama ya paso una
revision completa: esta ronda verifica las correcciones de la ronda anterior,
no vuelve a revisar la rama entera ni los MENORES de la ronda anterior (tu
tabla solo trae CRITICOS e IMPORTANTES). Haz esto, y nada mas:

1. Comprueba, uno por uno, que cada hallazgo pendiente de tu tabla de abajo
   queda resuelto por el diff de esta ronda (los marcados `corregido` tambien:
   verificalo, no lo des por bueno). Para un CRITICO o IMPORTANTE, reproduce el
   fallo original y comprueba que ya no ocurre; puedes leer el repo entero si la
   causa no esta en el diff.
2. Ejecuta la suite (o el comando de verificacion del proyecto) sobre el commit
   revisado y di el resultado: verificar sin ejecutar no vale. Si esta peticion
   ya trae la verificacion de la ronda en verde para ese mismo commit, no la
   repitas: cita ese resultado y corre solo los tests de lo que verificas.
3. Busca en el diff de esta ronda el fallo que la correccion abre: es justo
   donde se cuelan los fallos nuevos. Si encuentras uno, construye el caso que
   lo rompe antes de reportarlo.

Solo abre un hallazgo NUEVO si es CRITICO o si lo introduce la propia correccion
(algo que el diff de esta ronda rompe). Lo demas que veas fuera de eso va como
nota al final del informe, no en la tabla: no abre otra ronda.

Clasifica cada hallazgo como
CRITICO (perdida de datos, corrupcion de estado, el comando hace lo
contrario de lo que dice), IMPORTANTE (comportamiento incorrecto en un
caso real, no de borde) o MENOR (todo lo demas). Un "sin hallazgos"
explicito tambien vale; inventar hallazgos, no. En la tabla, cada hallazgo pendiente que ya este
resuelto va como `corregido`; el que no, `abierto`. Vuelca tu salida en el
informe de esta ronda (informe-revision-2-rust-wasm-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-060a/tarea.md
- tareas/03-en-revision/TASK-060a/planificacion/
- crates/tc2/src/metricas/agregado.rs
- crates/tc2/src/metricas/informe.rs
- crates/tc2/src/metricas/mod.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 3 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/metricas/informe.rs (ci_de_version) | informe-revision-1-rust-wasm-reviewer.md |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/metricas/informe.rs (CIFRAS, hallazgos_*) | informe-revision-1-rust-wasm-reviewer.md |
| IMP-3 | IMPORTANTE | corregido | crates/tc2/src/metricas/mod.rs (informes_de, salida_informe, tabla_informe, informe_json) | informe-revision-1-rust-wasm-reviewer.md |

## Commits a revisar (git log 39144636f2dda25368789876373b04b9fa29d552..HEAD)

````
c188f2c4 docs(TASK-060a): estados de la ronda 1 y autorrevision de la ronda 2
7edc2d4c fix(TASK-060a): correcciones de la ronda 1 (CI parcial, hallazgos por tarea, tests de salida)
0effb6b7 docs(TASK-060a): informe y veredicto de la ronda 1 (cambios-solicitados por los IMPORTANTES)
903e5c15 chore(TASK-060a): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 39144636f2dda25368789876373b04b9fa29d552..HEAD)

````diff
diff --git a/crates/tc2/src/metricas/agregado.rs b/crates/tc2/src/metricas/agregado.rs
index dbb657cc..180485a1 100644
--- a/crates/tc2/src/metricas/agregado.rs
+++ b/crates/tc2/src/metricas/agregado.rs
@@ -59,7 +59,7 @@ pub struct GrupoVersion {
 
 /// `x` redondeado a `decimales` como `Math.round` de taskctl (a la mitad,
 /// hacia arriba: las cifras son positivas).
-fn redondeo(x: f64, decimales: i32) -> f64 {
+pub(super) fn redondeo(x: f64, decimales: i32) -> f64 {
     let f = 10f64.powi(decimales);
     (x * f).round() / f
 }
diff --git a/crates/tc2/src/metricas/informe.rs b/crates/tc2/src/metricas/informe.rs
index dc0f28bd..e573eae9 100644
--- a/crates/tc2/src/metricas/informe.rs
+++ b/crates/tc2/src/metricas/informe.rs
@@ -20,7 +20,7 @@
 
 use std::collections::BTreeSet;
 
-use super::agregado::{GrupoVersion, por_version};
+use super::agregado::{GrupoVersion, por_version, redondeo};
 use super::fila::Fila;
 use crate::tarea::TERMINADA;
 
@@ -38,7 +38,7 @@ pub struct Cifra {
 impl Cifra {
     /// `actual - anterior` con dos decimales; `None` si falta un lado.
     pub fn delta(&self) -> Option<f64> {
-        Some(((self.actual? - self.anterior?) * 100.0).round() / 100.0)
+        Some(redondeo(self.actual? - self.anterior?, 2))
     }
 }
 
@@ -89,23 +89,35 @@ pub struct InformeVersion {
 /// Una cifra de un grupo.
 type Extractor = fn(&GrupoVersion) -> Option<f64>;
 
+/// Hallazgos de la severidad `i` por tarea con tabla (dos decimales): las
+/// versiones tienen tamanos distintos y un total no se compara.
 fn severidad(g: &GrupoVersion, i: usize) -> Option<f64> {
-    (g.con_hallazgos > 0).then(|| f64::from(g.hallazgos_por_severidad[i]))
+    (g.con_hallazgos > 0).then(|| {
+        redondeo(
+            f64::from(g.hallazgos_por_severidad[i]) / g.con_hallazgos as f64,
+            2,
+        )
+    })
 }
 
 fn tokens(g: &GrupoVersion, i: usize) -> Option<f64> {
     g.tokens[i].media
 }
 
-/// Las cifras de P9 que salen de un [`GrupoVersion`]. Los tokens van en el
-/// orden de `FASES_TOKENS` (lo comprueba un test).
+/// Las cifras de P9 que salen de un [`GrupoVersion`]. Las primeras dicen
+/// sobre cuantas tareas se calcula el resto; los hallazgos van por tarea con
+/// tabla; los tokens, en el orden de `FASES_TOKENS` (lo comprueba un test).
 pub const CIFRAS: &[(&str, Extractor)] = &[
+    ("tareas", |g| Some(g.n as f64)),
+    ("tareas_con_tabla_hallazgos", |g| {
+        Some(g.con_hallazgos as f64)
+    }),
     ("plan_a_finish_mediana_min", |g| g.mediana_total_min),
     ("rondas_media", |g| g.rondas_media),
     ("pct_a_la_primera", |g| g.pct_aprobada_primera),
-    ("hallazgos_critico", |g| severidad(g, 0)),
-    ("hallazgos_importante", |g| severidad(g, 1)),
-    ("hallazgos_menor", |g| severidad(g, 2)),
+    ("hallazgos_critico_por_tarea", |g| severidad(g, 0)),
+    ("hallazgos_importante_por_tarea", |g| severidad(g, 1)),
+    ("hallazgos_menor_por_tarea", |g| severidad(g, 2)),
     ("tokens_diseno_media", |g| tokens(g, 0)),
     ("tokens_implementacion_media", |g| tokens(g, 1)),
     ("tokens_revision_media", |g| tokens(g, 2)),
@@ -114,7 +126,8 @@ pub const CIFRAS: &[(&str, Extractor)] = &[
 ];
 
 /// El grupo de `version` y el anterior en `grupos` (en el orden de
-/// [`por_version`]). `None` si no hay grupo de `version`.
+/// [`por_version`], que deja el grupo sin version al final: nunca queda
+/// justo antes de uno con version). `None` si no hay grupo de `version`.
 pub fn frente_a_anterior<'a>(
     grupos: &'a [GrupoVersion],
     version: &str,
@@ -122,10 +135,7 @@ pub fn frente_a_anterior<'a>(
     let i = grupos
         .iter()
         .position(|g| g.version.as_deref() == Some(version))?;
-    let anterior = i
-        .checked_sub(1)
-        .and_then(|j| grupos.get(j))
-        .filter(|g| g.version.is_some());
+    let anterior = i.checked_sub(1).and_then(|j| grupos.get(j));
     Some((&grupos[i], anterior))
 }
 
@@ -180,7 +190,9 @@ pub struct CiDeTarea {
 
 /// Verificaciones repetidas de las terminadas de `version`: suma por PR
 /// distinto (las tareas de un lote comparten PR y cuentan una vez). `None`
-/// si la lectura del proyecto fue parcial o ninguna tarea tiene PR leido.
+/// si la lectura del proyecto fue parcial o si alguna terminada de la
+/// version no tiene su PR leido (sin PR o sin leer): una suma que deja
+/// tareas fuera no se da como cifra.
 fn ci_de_version(filas: &[Fila], version: &str, ci: &[CiDeTarea], parcial: bool) -> Option<f64> {
     if parcial {
         return None;
@@ -192,14 +204,14 @@ fn ci_de_version(filas: &[Fila], version: &str, ci: &[CiDeTarea], parcial: bool)
         .collect();
     let mut prs: BTreeSet<u64> = BTreeSet::new();
     let mut suma = 0u64;
-    for c in ci.iter().filter(|c| ids.contains(c.id.as_str())) {
-        if let (Some(pr), Some(n)) = (c.pr, c.repetidas)
-            && prs.insert(pr)
-        {
+    for id in &ids {
+        let c = ci.iter().find(|c| c.id == *id)?;
+        let (pr, n) = (c.pr?, c.repetidas?);
+        if prs.insert(pr) {
             suma = suma.saturating_add(n);
         }
     }
-    (!prs.is_empty()).then_some(suma as f64)
+    (!ids.is_empty()).then_some(suma as f64)
 }
 
 /// La mediana de plan a finish de `version` y de `anterior` en las filas
@@ -326,16 +338,8 @@ mod tests {
         assert_eq!(ant("0.10.0-dev"), Some(Some("0.9.0".to_owned())));
         assert_eq!(ant("0.9.0"), Some(None));
         assert_eq!(ant("1.0.0"), None);
-        // El grupo sin version va al final: nada lo toma como anterior.
-        let solo = vec![
-            f("T-4", None, Some(5.0), None),
-            f("T-5", Some("1.0.0"), None, None),
-        ];
-        let g2 = por_version(&solo);
-        assert_eq!(
-            frente_a_anterior(&g2, "1.0.0").map(|(_, a)| a.is_none()),
-            Some(true)
-        );
+        // El grupo sin version nunca es la anterior porque `por_version` lo
+        // deja al final (su test lo comprueba); aqui no hay nada que filtrar.
 
         let i = informe(&filas, "0.10.0", &[], false, &[]);
         let m = i
@@ -353,10 +357,18 @@ mod tests {
             actual: Some(10.5),
         };
         assert_eq!(c.delta(), Some(-19.5));
+        // El delta se redondea, no se trunca (MEN-4 de la ronda 1).
+        let c = Cifra {
+            nombre: "x".into(),
+            anterior: Some(0.0),
+            actual: Some(1.006),
+        };
+        assert_eq!(c.delta(), Some(1.01));
         assert_eq!(
             nombres_de_tokens(),
-            CIFRAS[6..]
+            CIFRAS
                 .iter()
+                .filter(|(n, _)| n.starts_with("tokens_"))
                 .map(|(n, _)| (*n).to_owned())
                 .collect::<Vec<_>>()
         );
@@ -423,6 +435,68 @@ mod tests {
             .and_then(|i| cifra(i, "ci_repetidas"))
             .map(|c| c.actual);
         assert_eq!(ci_p, Some(None));
+        // IMP-1 de la ronda 1: una terminada sin PR leido deja la cifra de
+        // su version en `None`, no una suma parcial. Mutacion: saltarla.
+        let mut ci_mixta = ci.clone();
+        ci_mixta[2].pr = None;
+        let mixta = informe(&filas, "1.1.0", &ci_mixta, false, &[]);
+        let ci_m = mixta
+            .as_ref()
+            .and_then(|i| cifra(i, "ci_repetidas"))
+            .map(|c| c.actual);
+        assert_eq!(ci_m, Some(None));
+        ci_mixta.pop();
+        ci_mixta[2].pr = Some(8);
+        let falta = informe(&filas, "1.1.0", &ci_mixta, false, &[]);
+        assert_eq!(
+            falta
+                .as_ref()
+                .and_then(|i| cifra(i, "ci_repetidas"))
+                .map(|c| c.actual),
+            Some(Some(3.0))
+        );
+    }
+
+    /// IMP-2 de la ronda 1: los hallazgos se comparan por tarea con tabla,
+    /// no en total (versiones de tamano distinto), y el informe dice sobre
+    /// cuantas tareas. Mutacion: volver a la suma.
+    #[test]
+    fn hallazgos_por_tarea_con_tabla() {
+        let con = |id: &str, v: &str, imp: u32| {
+            let mut x = f(id, Some(v), None, None);
+            x.rondas = Some(1);
+            x.hallazgos = ResumenHallazgos {
+                por_severidad: Some([0, imp, 0, 0]),
+                sin_tabla: false,
+            };
+            x
+        };
+        let filas = vec![
+            con("T-1", "1.0.0", 1),
+            con("T-2", "1.0.0", 2),
+            con("T-3", "1.0.0", 0),
+            con("T-4", "1.1.0", 1),
+            f("T-5", Some("1.1.0"), None, None),
+        ];
+        let i = informe(&filas, "1.1.0", &[], false, &[]);
+        let par = |n: &str| {
+            i.as_ref()
+                .and_then(|i| cifra(i, n))
+                .map(|c| (c.anterior, c.actual))
+        };
+        assert_eq!(
+            par("hallazgos_importante_por_tarea"),
+            Some((Some(1.0), Some(1.0)))
+        );
+        assert_eq!(par("tareas"), Some((Some(3.0), Some(2.0))));
+        assert_eq!(
+            par("tareas_con_tabla_hallazgos"),
+            Some((Some(3.0), Some(1.0)))
+        );
+        assert_eq!(
+            par("hallazgos_critico_por_tarea"),
+            Some((Some(0.0), Some(0.0)))
+        );
     }
 
     /// Criterio 2 (test 3): la externa solo aplica si sube el primer
diff --git a/crates/tc2/src/metricas/mod.rs b/crates/tc2/src/metricas/mod.rs
index 41206102..1095cd40 100644
--- a/crates/tc2/src/metricas/mod.rs
+++ b/crates/tc2/src/metricas/mod.rs
@@ -368,11 +368,13 @@ fn informe_json((proyecto, x): &(String, informe::InformeVersion)) -> Value {
 }
 
 fn tabla_informe(informes: &[(String, informe::InformeVersion)], idioma: Idioma) -> String {
-    let num = |x: f64| decimal((x * 100.0).round() / 100.0);
+    let num = |x: f64| decimal(agregado::redondeo(x, 2));
     let mut t = String::new();
     for (p, x) in informes {
+        // Una linea en blanco separa cada tabla de lo anterior: GFM pegaria
+        // dos tablas seguidas, o la nota a la ultima fila.
         t.push_str(&format!(
-            "{}\n|{}\n",
+            "\n{}\n|{}\n",
             Mensaje::nuevo(&txt::CABECERA_INFORME).texto(idioma),
             "---|".repeat(5)
         ));
@@ -391,6 +393,7 @@ fn tabla_informe(informes: &[(String, informe::InformeVersion)], idioma: Idioma)
             ));
         }
     }
+    t.push('\n');
     t.push_str(&Mensaje::nuevo(&txt::NOTA_INFORME).texto(idioma));
     t.push('\n');
     t
@@ -862,6 +865,79 @@ mod tests {
         assert_eq!(etiquetas(&[r("C:/a/app")]), vec!["app"]);
     }
 
+    /// IMP-3 de la ronda 1: `--informe` de punta a punta sin red. Lee
+    /// `docs/auditoria/` de la raiz (M9: otra carpeta deja todo pendiente),
+    /// pinta anterior y actual en su columna (M8), separa la nota de la
+    /// tabla, da el hermano `informe` en JSON y rechaza una version sin
+    /// tareas.
+    #[test]
+    fn informe_de_punta_a_punta() -> crate::git::prueba::R<()> {
+        let raiz = crate::git::prueba::carpeta("metricas-informe")?;
+        let aud = raiz.join("docs").join("auditoria");
+        std::fs::create_dir_all(&aud)?;
+        std::fs::write(aud.join("AUDITORIA-v1.1.0-2026-12-07.md"), "x")?;
+        let fila_de = |id: &str, v: &str, total: f64| -> crate::git::prueba::R<Fila> {
+            let d = fila::tests::doc_016(&[
+                ("2026-11-01T10:00:00Z", "plan", v),
+                ("2026-11-01T11:00:00Z", "finish", v),
+            ])?;
+            let mut f = fila("p", &d, &[]);
+            f.id = id.to_owned();
+            f.total_min = Some(total);
+            Ok(f)
+        };
+        let filas = vec![
+            fila_de("T-1", "1.0.0", 10.0)?,
+            fila_de("T-2", "1.1.0", 25.0)?,
+        ];
+        let proyectos = vec!["p".to_owned()];
+        let raices = vec![raiz.to_path_buf()];
+        let informes = informes_de(&filas, &proyectos, &raices, "1.1.0", &[], &[]);
+        assert_eq!(informes.len(), 1);
+        assert_eq!(
+            informes[0].1.auditorias.interna,
+            informe::Auditoria::Presente("AUDITORIA-v1.1.0-2026-12-07.md".to_owned())
+        );
+        let base = || Informe::nuevo(NOMBRE, Resultado::Ok);
+        let texto = salida_informe(base(), "1.1.0", &informes, false, Idioma::Es).stdout;
+        for esperado in [
+            "anterior=1.0.0",
+            "auditoria-interna=presente",
+            "auditoria-externa=no-aplica",
+            "| p | plan_a_finish_mediana_min | 10 | 25 | +15 |\n",
+            "| p | ci_repetidas | — | — | — |\n\n",
+        ] {
+            assert!(texto.contains(esperado), "{esperado:?} en {texto}");
+        }
+        let json = salida_informe(base(), "1.1.0", &informes, true, Idioma::Es).stdout;
+        let v: Value = serde_json::from_str(&json)?;
+        let plan = v["informe"][0]["cifras"]
+            .as_array()
+            .and_then(|a| {
+                a.iter()
+                    .find(|x| x["nombre"] == "plan_a_finish_mediana_min")
+            })
+            .map(|x| {
+                (
+                    x["anterior"].clone(),
+                    x["actual"].clone(),
+                    x["delta"].clone(),
+                )
+            });
+        assert_eq!(plan, Some((json!(10.0), json!(25.0), json!(15.0))));
+        assert_eq!(
+            v["informe"][0]["auditorias"]["interna"]["estado"],
+            "presente"
+        );
+        let ninguno = salida_informe(base(), "9.9.9", &[], false, Idioma::Es);
+        assert!(
+            ninguno.stdout.contains("motivo=version-sin-tareas"),
+            "{}",
+            ninguno.stdout
+        );
+        Ok(())
+    }
+
     #[test]
     fn formatos_de_celda() {
         assert_eq!(decimal(2.62), "2,62");
````

## Excluido del diff (5 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 39144636f2dda25368789876373b04b9fa29d552..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-060a/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-060a/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-060a/revision/informe-revision-1-rust-wasm-reviewer.md            |  60 +++++++
 tareas/03-en-revision/TASK-060a/revision/peticion-revision-1-rust-wasm-reviewer.md           | 955 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-060a/tarea.md                                    |  11 +-
 5 files changed, 1023 insertions(+), 3 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

