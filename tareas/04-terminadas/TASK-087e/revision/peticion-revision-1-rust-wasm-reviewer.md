# Peticion de revision — TASK-087e (ronda 1)

- Tarea: TASK-087e — Informe del lote (parte e de TASK-087)
- Rama revisada: feature/task-087-f4-8-fallos-presupuesto-reanudacion-e-in
- Rama base: develop
- Commit revisado (HEAD): 563cc189a663c61ca01849ffc122590cb0acf3d3
- Fecha: 2026-12-01
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-087e (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-087e/tarea.md
- tareas/03-en-revision/TASK-087e/planificacion/
- crates/tc2/src/i18n/catalogo/lote.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/lote/diario.rs
- crates/tc2/src/lote/informe.rs
- crates/tc2/src/lote/mod.rs
- crates/tc2/src/metricas/fila.rs
- crates/tc2/src/metricas/fuente.rs
- crates/tc2/tests/lote.rs

## Commits a revisar (git log develop..HEAD)

````
563cc189 docs(TASK-087e): autorrevision
38f1be67 feat(TASK-087e): informe del lote como cuerpo del PR final y tc2 lote --informe
a953e927 chore(TASK-087e): tarea en curso
04b6292d merge(TASK-087e): develop en feature/task-087-f4-8-fallos-presupuesto-reanudacion-e-in para seguir con la parte
````

## Diff de tu dominio (8 fichero(s) de 8; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/lote.rs b/crates/tc2/src/i18n/catalogo/lote.rs
index 98192346..05fd676e 100644
--- a/crates/tc2/src/i18n/catalogo/lote.rs
+++ b/crates/tc2/src/i18n/catalogo/lote.rs
@@ -2,8 +2,8 @@
 
 crate::i18n::textos! {
     USO_LOTE {
-        es: "uso: lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <nombre> [--reanudar] [--presupuesto-tokens <N>] [--presupuesto-tiempo <minutos>] (enteros mayores que 0)",
-        en: "usage: lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <name> [--reanudar] [--presupuesto-tokens <N>] [--presupuesto-tiempo <minutes>] (integers greater than 0)",
+        es: "uso: lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <nombre> [--reanudar] [--presupuesto-tokens <N>] [--presupuesto-tiempo <minutos>] [--informe] (enteros mayores que 0)",
+        en: "usage: lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <name> [--reanudar] [--presupuesto-tokens <N>] [--presupuesto-tiempo <minutes>] [--informe] (integers greater than 0)",
     }
     PRESUPUESTO {
         es: "la siguiente tarea (tarea=) pasaria del presupuesto del lote: lo gastado (gastado=) mas una tarea tipica (tipica=) supera el tope (presupuesto=) en excede=; no se reserva ni se aparta nada. Para seguir, amplialo: repite tc2 lote con --reanudar y la cifra nueva",
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index ef3dff32..be3ff8c3 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -198,6 +198,9 @@ where
             orden_review(&resto, e)
         }),
         auto::NOMBRE => de_una_tarea(auto::NOMBRE, (json, idioma), |e| orden_auto(&resto, e)),
+        lote::NOMBRE if resto.iter().any(|a| a == lote::INFORME) => {
+            orden_lote_informe(&resto, json, idioma)
+        }
         lote::NOMBRE => de_una_tarea(lote::NOMBRE, (json, idioma), |e| orden_lote(&resto, e)),
         seleccion::orden::NOMBRE => orden_revisoras(&resto).salida_en(json, idioma),
         seleccion::orden::SELECCION => orden_seleccion(&resto).salida_en(json, idioma),
@@ -621,6 +624,31 @@ fn orden_lote(args: &[String], e: &toma::Entorno<'_>) -> Informe {
     con_plataforma(e, |r| lote::orden(args, r))
 }
 
+/// `lote --informe ...` (TASK-087e) en la carpeta actual: solo lectura, sin
+/// la guarda de la credencial de la persona (D-e2) ni el progreso de las
+/// transiciones. Sin `--json` y con exito, el informe va detras de la linea
+/// de contrato (como `estimar`).
+fn orden_lote_informe(args: &[String], json: bool, idioma: Idioma) -> Salida {
+    let dir = match tablero::carpeta_actual(lote::NOMBRE) {
+        Ok(d) => d,
+        Err(i) => return i.salida_en(json, idioma),
+    };
+    let g = git::Git::nuevo();
+    let mut texto = None;
+    let i = transicion(&dir, &g, fecha::ahora(), |e| {
+        con_plataforma(e, |r| {
+            let (i, t) = lote::orden_informe(args, r);
+            texto = t;
+            i
+        })
+    });
+    let mut s = i.salida_en(json, idioma);
+    if let (false, true, Some(t)) = (json, i.resultado.es_exito(), texto) {
+        s.stdout.push_str(&t);
+    }
+    s
+}
+
 /// El entorno de `review` sobre el de `e`, con el adaptador de la
 /// plataforma de `origin`.
 fn con_plataforma(
diff --git a/crates/tc2/src/lote/diario.rs b/crates/tc2/src/lote/diario.rs
index e643f614..5a9967bf 100644
--- a/crates/tc2/src/lote/diario.rs
+++ b/crates/tc2/src/lote/diario.rs
@@ -261,6 +261,12 @@ pub const REANUDADO: &str = "reanudado";
 /// Evento de una tarea apartada del lote (con `motivo`; sus dependientes,
 /// con `depende-de-apartada`).
 pub const APARTADA: &str = "apartada";
+/// Motivo de las dependientes de una `apartada`, anotadas en la misma
+/// transaccion justo detras de ella.
+pub const DEPENDE_DE_APARTADA: &str = "depende-de-apartada";
+/// Motivo de una `integrada` que el diario no anoto y se reconcilio desde el
+/// primer padre de `lote/<nombre>` (TASK-087c).
+pub const RECONCILIADA: &str = "reconciliada";
 /// Evento del PR final contra `develop`.
 pub const PR_FINAL: &str = "pr-final";
 /// Evento de un presupuesto cambiado al reanudar (`--reanudar` con
diff --git a/crates/tc2/src/lote/informe.rs b/crates/tc2/src/lote/informe.rs
new file mode 100644
index 00000000..82a9737b
--- /dev/null
+++ b/crates/tc2/src/lote/informe.rs
@@ -0,0 +1,471 @@
+//! Informe del lote (TASK-087e; ADR F1-16, apartado I): el texto que va
+//! como cuerpo del PR final y que imprime `tc2 lote --informe`.
+//!
+//! Puro: sale del diario, de lo que no entro en el plan (`fuera`) y de las
+//! filas de metricas de las tareas (rondas y tokens), sin E/S y sin reloj:
+//! el mismo diario con las mismas filas da el mismo texto, en cualquier
+//! orden de las filas. En español fijo (D-e3), como el cuerpo del PR de
+//! antes.
+//!
+//! Secciones: cabecera con los recuentos; terminadas (las `integrada` con
+//! PR); apartadas, cada una con sus dependientes (las `apartada` con
+//! `depende-de-apartada` que la siguen: la cascada se anota en una sola
+//! transaccion, justo detras); las que no entraron; paradas; reanudaciones
+//! (`reanudado` y las ampliaciones de presupuesto); reconciliadas
+//! (`integrada` con `motivo: reconciliada`); totales (tokens de las tareas
+//! del manifiesto y tiempo de `lanzado` al ultimo evento); y lo que el
+//! diario aun no registra, como «no disponible» (D4 de TASK-087). La parada
+//! `presupuesto-de-lote` no sale: no se anota (D-d5 de TASK-087d).
+
+use std::collections::BTreeSet;
+
+use super::diario::{self, Diario, Evento};
+use crate::contrato::corto;
+use crate::metricas::Fila;
+use crate::tarea::PREFIJO_LOTE;
+
+/// Una seccion sin filas.
+const NINGUNA: &str = "ninguna\n";
+
+/// Una celda sin dato.
+const SIN_DATO: &str = "-";
+
+/// Lo que el diario aun no registra, con quien lo traera.
+const NO_DISPONIBLE: &str = "- Hallazgos sin corregir: no disponible (TASK-058b).\n\
+- Contra develop: no disponible (F2-6).\n\
+- Interferencias: no disponible.\n\
+- Commits ajenos aceptados (`ajeno-aceptado`): no disponible.\n";
+
+/// El informe del lote de `diario`, con lo que no entro en el plan
+/// (`fuera`, con su motivo) y las filas de metricas de sus tareas (`filas`;
+/// las de otras tareas no cuentan).
+pub fn informe(diario: &Diario, fuera: &[(String, &str)], filas: &[Fila]) -> String {
+    let fila_de = |id: &str| filas.iter().find(|f| f.id == id);
+    let rondas = |id: &str| cifra(fila_de(id).and_then(|f| f.rondas));
+    let tokens = |id: &str| cifra(fila_de(id).and_then(Fila::tokens_total));
+    let de = |clase: &'static str| diario.eventos.iter().filter(move |e| e.evento == clase);
+    let id = |e: &Evento| cifra(e.id.as_deref());
+    let sha = |e: &Evento| {
+        e.sha
+            .as_deref()
+            .map_or_else(|| SIN_DATO.to_owned(), |s| format!("`{}`", corto(s)))
+    };
+    let reconciliada = |e: &&Evento| e.motivo.as_deref() == Some(diario::RECONCILIADA);
+
+    let apartadas = cascadas(diario);
+    let integradas: BTreeSet<&str> = de(diario::INTEGRADA)
+        .filter_map(|e| e.id.as_deref())
+        .collect();
+    let ids_apartadas: BTreeSet<&str> = apartadas
+        .iter()
+        .flat_map(|(raiz, _, deps)| std::iter::once(*raiz).chain(deps.iter().copied()))
+        .collect();
+    let pendientes = diario
+        .tareas
+        .iter()
+        .filter(|t| !integradas.contains(t.as_str()) && !ids_apartadas.contains(t.as_str()))
+        .count();
+    let en_cascada: usize = apartadas.iter().map(|(_, _, deps)| deps.len()).sum();
+
+    let mut s = format!("# Informe del lote `{}`\n\n", diario.nombre);
+    s.push_str(&format!(
+        "- Rama `{PREFIJO_LOTE}{}`, desde `develop` en `{}`.\n",
+        diario.nombre,
+        corto(&diario.desde)
+    ));
+    s.push_str(&format!(
+        "- Tareas en el manifiesto: {}; integradas: {}; apartadas: {} ({en_cascada} en cascada); no entraron: {}; pendientes: {pendientes}.\n",
+        diario.tareas.len(),
+        integradas.len(),
+        ids_apartadas.len(),
+        fuera.len(),
+    ));
+
+    seccion(&mut s, "Terminadas");
+    tabla(
+        &mut s,
+        &["Tarea", "Rondas", "PR", "Head integrado", "Tokens"],
+        de(diario::INTEGRADA)
+            .filter(|e| !reconciliada(e))
+            .filter_map(|e| {
+                let pr = format!("#{}", e.pr?);
+                let t = id(e);
+                Some(vec![t.clone(), rondas(&t), pr, sha(e), tokens(&t)])
+            })
+            .collect(),
+    );
+
+    seccion(&mut s, "Apartadas");
+    tabla(
+        &mut s,
+        &["Tarea", "Motivo", "Dependientes apartados"],
+        apartadas
+            .iter()
+            .map(|(raiz, motivo, deps)| {
+                let deps = if deps.is_empty() {
+                    SIN_DATO.to_owned()
+                } else {
+                    deps.join(", ")
+                };
+                vec![(*raiz).to_owned(), (*motivo).to_owned(), deps]
+            })
+            .collect(),
+    );
+
+    seccion(&mut s, "No entraron");
+    tabla(
+        &mut s,
+        &["Tarea", "Motivo"],
+        fuera
+            .iter()
+            .map(|(t, m)| vec![t.clone(), (*m).to_owned()])
+            .collect(),
+    );
+
+    seccion(&mut s, "Paradas");
+    tabla(
+        &mut s,
+        &["Fecha", "Tarea", "Motivo"],
+        de(diario::PARADA)
+            .map(|e| vec![e.fecha.clone(), id(e), cifra(e.motivo.as_deref())])
+            .collect(),
+    );
+
+    seccion(&mut s, "Reanudaciones");
+    tabla(
+        &mut s,
+        &["Fecha", "Hecho"],
+        diario
+            .eventos
+            .iter()
+            .filter_map(|e| Some(vec![e.fecha.clone(), reanudacion(e)?]))
+            .collect(),
+    );
+
+    seccion(&mut s, "Reconciliadas");
+    tabla(
+        &mut s,
+        &["Tarea", "Rondas", "Head integrado", "Tokens"],
+        de(diario::INTEGRADA)
+            .filter(reconciliada)
+            .map(|e| {
+                let t = id(e);
+                vec![t.clone(), rondas(&t), sha(e), tokens(&t)]
+            })
+            .collect(),
+    );
+
+    seccion(&mut s, "Totales");
+    let registrados: Vec<u64> = diario
+        .tareas
+        .iter()
+        .filter_map(|t| fila_de(t)?.tokens_total())
+        .collect();
+    s.push_str(&format!(
+        "- Tokens: {} (las 3 fases del frontmatter; sin registrar en {} de {} tareas).\n",
+        registrados.iter().fold(0_u64, |a, n| a.saturating_add(*n)),
+        diario.tareas.len() - registrados.len(),
+        diario.tareas.len(),
+    ));
+    s.push_str(&match minutos(diario) {
+        Some(m) => format!(
+            "- Tiempo: {m} min, del lanzamiento al ultimo evento del diario, sin descontar paradas.\n"
+        ),
+        None => "- Tiempo: no disponible (sin un `lanzado` legible en el diario).\n".to_owned(),
+    });
+
+    seccion(&mut s, "No disponible");
+    s.push_str(NO_DISPONIBLE);
+    s
+}
+
+/// Las apartadas del diario sin repetir una tarea, en orden: `(tarea,
+/// motivo, dependientes)`. Una `depende-de-apartada` es dependiente de la
+/// apartada con otro motivo que la precede (la cascada se anota en una sola
+/// transaccion, justo detras de ella); sin ninguna delante, va sola.
+fn cascadas(diario: &Diario) -> Vec<(&str, &str, Vec<&str>)> {
+    let mut v: Vec<(&str, &str, Vec<&str>)> = Vec::new();
+    let mut vistas = BTreeSet::new();
+    for (id, motivo) in diario.apartadas() {
+        if !vistas.insert(id) {
+            continue;
+        }
+        let dependiente = motivo == diario::DEPENDE_DE_APARTADA;
+        match v.last_mut() {
+            Some((_, m, deps)) if dependiente && *m != diario::DEPENDE_DE_APARTADA => {
+                deps.push(id);
+            }
+            _ => v.push((id, motivo, Vec::new())),
+        }
+    }
+    v
+}
+
+/// Lo que dice la fila de reanudaciones de `e`: `reanudado` o una
+/// ampliacion de presupuesto con sus cifras; otro evento, ninguna.
+fn reanudacion(e: &Evento) -> Option<String> {
+    if e.evento == diario::REANUDADO {
+        return Some(diario::REANUDADO.to_owned());
+    }
+    if e.evento != diario::PRESUPUESTO {
+        return None;
+    }
+    let cifras: Vec<String> = [("tokens", e.tokens), ("minutos", e.minutos)]
+        .into_iter()
+        .filter_map(|(d, n)| Some(format!("{d} {}", n?)))
+        .collect();
+    Some(format!("presupuesto ampliado: {}", cifras.join(", ")))
+}
+
+/// Minutos de calendario del `lanzado` al ultimo evento del diario (no al
+/// reloj: el informe es puro).
+fn minutos(diario: &Diario) -> Option<i64> {
+    let desde = diario.lanzado_en()?;
+    let hasta = diario
+        .eventos
+        .iter()
+        .filter_map(|e| crate::fecha::segundos_de(&e.fecha))
+        .max()?;
+    Some((hasta - desde).max(0) / 60)
+}
+
+/// El dato de una celda, o [`SIN_DATO`].
+fn cifra<T: ToString>(n: Option<T>) -> String {
+    n.map_or_else(|| SIN_DATO.to_owned(), |n| n.to_string())
+}
+
+/// El titulo de una seccion.
+fn seccion(s: &mut String, titulo: &str) {
+    s.push_str(&format!("\n## {titulo}\n\n"));
+}
+
+/// Una tabla Markdown con `cabecera` y `filas`; sin filas, [`NINGUNA`].
+fn tabla(s: &mut String, cabecera: &[&str], filas: Vec<Vec<String>>) {
+    if filas.is_empty() {
+        s.push_str(NINGUNA);
+        return;
+    }
+    s.push_str(&format!("| {} |\n", cabecera.join(" | ")));
+    s.push_str(&format!("|{}\n", "---|".repeat(cabecera.len())));
+    for f in filas {
+        s.push_str(&format!("| {} |\n", f.join(" | ")));
+    }
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+    use crate::lote::diario::{Lanzar, Presupuesto};
+
+    const T0: u64 = 1_800_000_000;
+
+    fn fila(id: &str, rondas: Option<u32>, tokens: [Option<u64>; 3]) -> Fila {
+        Fila {
+            proyecto: String::new(),
+            id: id.to_owned(),
+            estado: "en-curso".to_owned(),
+            version_cierre: None,
+            dia_cierre: None,
+            total_min: None,
+            diseno_min: None,
+            curso_min: None,
+            revision_min: None,
+            rondas,
+            tokens,
+        }
+    }
+
+    fn evento(clase: &str, s: u64, id: Option<&str>, motivo: Option<&str>) -> Evento {
+        let mut e = Evento::nuevo(clase, T0 + s);
+        e.id = id.map(str::to_owned);
+        e.motivo = motivo.map(str::to_owned);
+        e
+    }
+
+    fn integrada(s: u64, id: &str, sha: char, pr: Option<u64>) -> Evento {
+        let mut e = evento(diario::INTEGRADA, s, Some(id), None);
+        e.sha = Some(sha.to_string().repeat(40));
+        e.pr = pr;
+        if pr.is_none() {
+            e.motivo = Some(diario::RECONCILIADA.to_owned());
+        }
+        e
+    }
+
+    /// Un lote de 6: 2 integradas, TASK-003 apartada con TASK-004 en
+    /// cascada, TASK-005 parada, reanudada con mas presupuesto y
+    /// reconciliada, y TASK-006 pendiente; TASK-009 no entro.
+    fn lote() -> (Diario, Vec<(String, &'static str)>, Vec<Fila>) {
+        let ids: Vec<String> = (1..=6).map(|n| format!("TASK-00{n}")).collect();
+        let mut d = Lanzar::nuevo("noche", &"a".repeat(40), &ids, T0).diario;
+        d.eventos.extend([
+            evento(diario::EMPEZADA, 60, Some("TASK-001"), None),
+            integrada(600, "TASK-001", 'b', Some(3)),
+            evento(diario::EMPEZADA, 660, Some("TASK-002"), None),
+            integrada(1200, "TASK-002", 'c', Some(5)),
+            evento(diario::EMPEZADA, 1260, Some("TASK-003"), None),
+            evento(
+                diario::APARTADA,
+                1800,
+                Some("TASK-003"),
+                Some("tope-con-bloqueantes"),
+            ),
+            evento(
+                diario::APARTADA,
+                1800,
+                Some("TASK-004"),
+                Some(diario::DEPENDE_DE_APARTADA),
+            ),
+            evento(diario::EMPEZADA, 1860, Some("TASK-005"), None),
+            evento(
+                diario::PARADA,
+                2400,
+                Some("TASK-005"),
+                Some("integrar-en-lote"),
+            ),
+            evento(diario::REANUDADO, 3000, None, None),
+            evento(diario::PRESUPUESTO, 3000, None, None).con_presupuesto(Presupuesto {
+                tokens: Some(3000),
+                minutos: None,
+            }),
+            integrada(3000, "TASK-005", 'd', None),
+        ]);
+        let fuera = vec![("TASK-009".to_owned(), "plan-sin-firmar")];
+        let filas = vec![
+            fila("TASK-001", Some(2), [Some(100), Some(1000), Some(200)]),
+            fila("TASK-002", Some(1), [None, Some(500), None]),
+            fila("TASK-003", Some(3), [None, None, None]),
+            fila("TASK-005", None, [None, Some(50), None]),
+            // No es del lote: no cuenta.
+            fila("TASK-009", Some(1), [Some(9999), None, None]),
+        ];
+        (d, fuera, filas)
+    }
+
+    /// El informe de [`lote`], linea a linea.
+    const ESPERADO: &str = "# Informe del lote `noche`
+
+- Rama `lote/noche`, desde `develop` en `aaaaaaaaaaaa`.
+- Tareas en el manifiesto: 6; integradas: 3; apartadas: 2 (1 en cascada); no entraron: 1; pendientes: 1.
+
+## Terminadas
+
+| Tarea | Rondas | PR | Head integrado | Tokens |
+|---|---|---|---|---|
+| TASK-001 | 2 | #3 | `bbbbbbbbbbbb` | 1300 |
+| TASK-002 | 1 | #5 | `cccccccccccc` | 500 |
+
+## Apartadas
+
+| Tarea | Motivo | Dependientes apartados |
+|---|---|---|
+| TASK-003 | tope-con-bloqueantes | TASK-004 |
+
+## No entraron
+
+| Tarea | Motivo |
+|---|---|
+| TASK-009 | plan-sin-firmar |
+
+## Paradas
+
+| Fecha | Tarea | Motivo |
+|---|---|---|
+| 2027-01-15T08:40:00Z | TASK-005 | integrar-en-lote |
+
+## Reanudaciones
+
+| Fecha | Hecho |
+|---|---|
+| 2027-01-15T08:50:00Z | reanudado |
+| 2027-01-15T08:50:00Z | presupuesto ampliado: tokens 3000 |
+
+## Reconciliadas
+
+| Tarea | Rondas | Head integrado | Tokens |
+|---|---|---|---|
+| TASK-005 | - | `dddddddddddd` | 50 |
+
+## Totales
+
+- Tokens: 1850 (las 3 fases del frontmatter; sin registrar en 3 de 6 tareas).
+- Tiempo: 50 min, del lanzamiento al ultimo evento del diario, sin descontar paradas.
+
+## No disponible
+
+- Hallazgos sin corregir: no disponible (TASK-058b).
+- Contra develop: no disponible (F2-6).
+- Interferencias: no disponible.
+- Commits ajenos aceptados (`ajeno-aceptado`): no disponible.
+";
+
+    /// C1: cabecera con recuentos, terminadas con rondas, PR, sha y tokens,
+    /// la apartada con su dependiente, lo que no entro, la parada, la
+    /// reanudacion, la reconciliada y los totales (los tokens suman las 3
+    /// fases de las tareas del lote; el tiempo va de `lanzado` al ultimo
+    /// evento).
+    #[test]
+    fn secciones_y_cifras() {
+        let (d, fuera, filas) = lote();
+        let texto = informe(&d, &fuera, &filas);
+        assert_eq!(texto, ESPERADO, "\n{texto}");
+    }
+
+    /// La seccion `titulo` de `texto`, sin su titulo.
+    fn seccion_de<'t>(texto: &'t str, titulo: &str) -> &'t str {
+        let inicio = format!("\n## {titulo}\n\n");
+        texto
+            .split_once(inicio.as_str())
+            .map_or("", |(_, r)| r.split("\n## ").next().unwrap_or_default())
+    }
+
+    /// C1: una reconciliada (sin PR) no es una terminada; sin ninguna
+    /// seccion con datos sale «ninguna», y lo que el diario aun no registra
+    /// sale como «no disponible» con quien lo traera.
+    #[test]
+    fn reconciliada_y_no_disponible() {
+        let ids = ["TASK-001".to_owned()];
+        let mut d = Lanzar::nuevo("noche", &"a".repeat(40), &ids, T0).diario;
+        d.eventos.push(integrada(120, "TASK-001", 'e', None));
+        let texto = informe(&d, &[], &[]);
+        assert_eq!(seccion_de(&texto, "Terminadas"), NINGUNA, "{texto}");
+        assert!(
+            seccion_de(&texto, "Reconciliadas").contains("| TASK-001 | - | `eeeeeeeeeeee` | - |"),
+            "{texto}"
+        );
+        for s in ["Apartadas", "No entraron", "Paradas", "Reanudaciones"] {
+            assert_eq!(seccion_de(&texto, s), NINGUNA, "{s}: {texto}");
+        }
+        assert!(
+            texto.contains(
+                "integradas: 1; apartadas: 0 (0 en cascada); no entraron: 0; pendientes: 0."
+            ),
+            "{texto}"
+        );
+        assert!(
+            texto.contains("- Tokens: 0 (las 3 fases del frontmatter; sin registrar en 1 de 1 tareas).\n- Tiempo: 2 min,"),
+            "{texto}"
+        );
+        assert_eq!(seccion_de(&texto, "No disponible"), NO_DISPONIBLE);
+        assert!(
+            texto.contains("- Hallazgos sin corregir: no disponible (TASK-058b).\n"),
+            "{texto}"
+        );
+    }
+
+    /// C3: dos llamadas con lo mismo dan el mismo texto; con las filas en
+    /// otro orden, tambien; y con el diario escrito y vuelto a leer. El
+    /// tiempo sale del diario, no del reloj.
+    #[test]
+    fn puro_e_idempotente() -> Result<(), String> {
+        let (d, fuera, mut filas) = lote();
+        let primero = informe(&d, &fuera, &filas);
+        assert_eq!(informe(&d, &fuera, &filas), primero);
+        filas.reverse();
+        assert_eq!(informe(&d, &fuera, &filas), primero);
+        let releido = Diario::de_texto(&d.texto()).ok_or("diario ilegible")?;
+        assert_eq!(informe(&releido, &fuera, &filas), primero);
+        assert!(primero.contains("\n- Tiempo: 50 min,"), "{primero}");
+        Ok(())
+    }
+}
diff --git a/crates/tc2/src/lote/mod.rs b/crates/tc2/src/lote/mod.rs
index fbb7152b..6d96a71d 100644
--- a/crates/tc2/src/lote/mod.rs
+++ b/crates/tc2/src/lote/mod.rs
@@ -1,5 +1,6 @@
 //! `tc2 lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <n>
-//! [--reanudar] [--presupuesto-tokens <N>] [--presupuesto-tiempo <MIN>]`
+//! [--reanudar] [--presupuesto-tokens <N>] [--presupuesto-tiempo <MIN>]
+//! [--informe]`
 //! (F4-7; RF-27, RR-18; ADR F1-16): una secuencia de tareas sin preguntas,
 //! cada una integrada en `lote/<nombre>` (la siguiente ve el codigo de la
 //! anterior) y un unico PR del lote contra `develop` que mergea la persona.
@@ -25,10 +26,10 @@
 //!   revisado, tras comprobar que la rama en `origin` sigue en el); una
 //!   parada de la tarea ([`paso::efecto`], D6 de TASK-087) la aparta con sus
 //!   dependientes (`apartar`, una transaccion) y el lote sigue; cualquier
-//!   otra **para el lote** y anota `parada` (el informe es de otra parte de
-//!   TASK-087);
+//!   otra **para el lote** y anota `parada`;
 //! - `final`: con todas integradas o apartadas (y alguna integrada), el PR
-//!   de `lote/<nombre>` contra `develop` (`pr-final`); sin ninguna
+//!   de `lote/<nombre>` contra `develop` (`pr-final`), con el informe del
+//!   lote ([`informe::informe`], TASK-087e) como cuerpo; sin ninguna
 //!   integrada, para con `nada-que-integrar`; `fin`: ya abierto, lo mergea
 //!   la persona.
 //!
@@ -71,12 +72,19 @@
 //! borra (tambien el huerfano de un lote parado). Si no se puede, la linea
 //! lleva `progreso=no-escrito` y el paso sigue.
 //!
+//! Informe (TASK-087e): `--informe` imprime el informe del lote tras la
+//! linea `lote ok nombre= etapa=informe accion=detener`, sin dar paso: solo
+//! lee los hechos (ni plataforma, ni diario, ni progreso; por eso no pasa la
+//! guarda de la credencial de la persona, D-e2); sin diario, `rechazada
+//! motivo=sin-diario`.
+//!
 //! Linea: `lote <resultado> nombre= etapa= accion= [tarea=] [motivo=] [pr=]
 //! [orden=] [fuera=] [apartadas=] [parada=] [excede= gastado= tipica=
 //! presupuesto=] [reanudado=si] [reconciliadas=] [progreso=]` y, en
 //! `etapa=tarea`, las claves de `auto`.
 
 pub mod diario;
+pub mod informe;
 pub mod paso;
 pub mod planificar;
 mod primer_padre;
@@ -90,6 +98,7 @@ use crate::git;
 use crate::grafo::Nodo;
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::lote as txt;
+use crate::metricas::Fila;
 use crate::plataforma::Rol;
 use crate::revision;
 use crate::tarea::{Cuerpo, Documento, PREFIJO_LOTE, Tarea};
@@ -100,6 +109,9 @@ use paso::{Efecto, Gasto, Hechos, Paso, TrasAuto};
 /// Nombre de la orden.
 pub const NOMBRE: &str = "lote";
 
+/// Flag del informe del lote (TASK-087e).
+pub const INFORME: &str = "--informe";
+
 /// Tareas de un lote como mucho.
 pub(crate) const MAX_TAREAS: usize = 100;
 
@@ -114,15 +126,18 @@ pub struct Pedido {
     pub reanudar: bool,
     /// `--presupuesto-tokens` y `--presupuesto-tiempo` (TASK-087d).
     pub presupuesto: Presupuesto,
+    /// `--informe`: imprimir el informe del lote sin dar paso (TASK-087e).
+    pub informe: bool,
 }
 
 /// Lee los argumentos (sin `--json`): `--nombre <n>`, `--reanudar`,
-/// `--presupuesto-tokens <N>` y `--presupuesto-tiempo <MIN>` (enteros
+/// `--informe`, `--presupuesto-tokens <N>` y `--presupuesto-tiempo <MIN>` (enteros
 /// mayores que 0) y un rango `TASK-a..TASK-b` (mismas cifras, sin sufijo) o
 /// una lista de IDs. El error es el `motivo=` del uso.
 pub fn pedido_de(args: &[String]) -> Result<Pedido, &'static str> {
     let mut nombre = None;
     let mut reanudar = false;
+    let mut informe = false;
     let mut presupuesto = Presupuesto::default();
     let mut resto = Vec::new();
     let mut it = args.iter();
@@ -138,6 +153,8 @@ pub fn pedido_de(args: &[String]) -> Result<Pedido, &'static str> {
             nombre = Some(it.next().ok_or("sin-nombre")?.clone());
         } else if a == "--reanudar" {
             reanudar = true;
+        } else if a == INFORME {
+            informe = true;
         } else if a == "--presupuesto-tokens" {
             presupuesto.tokens = cifra(&mut it)?;
         } else if a == "--presupuesto-tiempo" {
@@ -175,6 +192,7 @@ pub fn pedido_de(args: &[String]) -> Result<Pedido, &'static str> {
         ids,
         reanudar,
         presupuesto,
+        informe,
     })
 }
 
@@ -219,14 +237,46 @@ pub fn con_credencial_de_persona(leer: impl Fn(&str) -> Option<String>) -> bool
 /// `lote ...` (sin `--json`, que quita `lib.rs`). El entorno es el de
 /// `review`, como `auto`.
 pub fn orden(args: &[String], e: &revision::Entorno<'_>) -> Informe {
+    orden_informe(args, e).0
+}
+
+/// `lote ...` con el texto del informe si es `--informe` y sale bien: un
+/// paso del lote ([`lote_en`]) o su informe ([`informe_en`]).
+pub fn orden_informe(args: &[String], e: &revision::Entorno<'_>) -> (Informe, Option<String>) {
     match pedido_de(args) {
-        Ok(p) => lote_en(e, &p),
-        Err(motivo) => Informe::nuevo(NOMBRE, Resultado::Uso)
-            .con("motivo", motivo)
-            .diagnostico(&txt::USO_LOTE),
+        Ok(p) if p.informe => informe_en(e, &p),
+        Ok(p) => (lote_en(e, &p), None),
+        Err(motivo) => (
+            Informe::nuevo(NOMBRE, Resultado::Uso)
+                .con("motivo", motivo)
+                .diagnostico(&txt::USO_LOTE),
+            None,
+        ),
     }
 }
 
+/// El informe del lote `p` en el repo de `e`, sin dar paso (TASK-087e):
+/// solo lee los hechos ([`Lote::nuevo`]); ni plataforma, ni diario, ni
+/// progreso. Sin diario, `rechazada motivo=sin-diario`.
+pub fn informe_en(e: &revision::Entorno<'_>, p: &Pedido) -> (Informe, Option<String>) {
+    let r = Lote::nuevo(e, p).and_then(|l| match &l.diario {
+        Some(d) => Ok(informe::informe(d, &l.plan.fuera, &l.filas_del_lote())),
+        None => Err(sin_diario(&p.nombre)),
+    });
+    let (i, texto) = match r {
+        Ok(t) => (linea(Resultado::Ok, "informe", Accion::Detener), Some(t)),
+        Err(i) => (i, None),
+    };
+    (como_orden(i, NOMBRE, "nombre", &p.nombre), texto)
+}
+
+/// El rechazo de un lote `nombre` sin diario.
+fn sin_diario(nombre: &str) -> Informe {
+    Informe::nuevo(NOMBRE, Resultado::Rechazada)
+        .con("motivo", "sin-diario")
+        .diagnostico(Mensaje::nuevo(&txt::SIN_DIARIO).con("nombre", nombre))
+}
+
 /// Un paso del lote `p` en el repo de `e`.
 pub fn lote_en(e: &revision::Entorno<'_>, p: &Pedido) -> Informe {
     let i = match Lote::nuevo(e, p) {
@@ -341,11 +391,7 @@ fn gasto_del_lote(
     let tokens_de = |id: &String| -> Option<u64> {
         let (t, c) = tareas.iter().find(|(t, _)| t.id == *id)?;
         let doc = Documento::Formato2(t.clone(), c.clone());
-        crate::metricas::fila("", &doc, &[])
-            .tokens
-            .into_iter()
-            .flatten()
-            .reduce(u64::saturating_add)
+        crate::metricas::fila("", &doc, &[]).tokens_total()
     };
     let tokens = diario
         .tareas
@@ -564,18 +610,17 @@ impl<'a> Lote<'a> {
             Some(d) if pr_final.is_none() => d.ids_apartadas(),
             _ => Vec::new(),
         };
-        if !reconciliadas.is_empty() {
-            self.anotar(
-                reconciliadas
-                    .iter()
-                    .map(|(id, sha)| {
-                        let mut e = Evento::nuevo(diario::INTEGRADA, self.e.base.ahora).de(id);
-                        e.sha = Some(sha.clone());
-                        e.motivo = Some("reconciliada".to_owned());
-                        e
-                    })
-                    .collect(),
-            )?;
+        let anotadas: Vec<Evento> = reconciliadas
+            .iter()
+            .map(|(id, sha)| {
+                let mut e = Evento::nuevo(diario::INTEGRADA, self.e.base.ahora).de(id);
+                e.sha = Some(sha.clone());
+                e.motivo = Some(diario::RECONCILIADA.to_owned());
+                e
+            })
+            .collect();
+        if !anotadas.is_empty() {
+            self.anotar(anotadas.clone())?;
         }
         let h = Hechos {
             rama_creada,
@@ -611,7 +656,7 @@ impl<'a> Lote<'a> {
                 }
             },
             Paso::Tarea(id) => self.tarea(&id).map(|i| self.apartar_o_parar(&id, i)),
-            Paso::Final => self.final_(&integradas),
+            Paso::Final => self.final_(&integradas, &anotadas),
             Paso::NadaQueIntegrar => {
                 Ok(self.con_plan(self.parar("nada-que-integrar", Mensaje::nuevo(&txt::NADA))))
             }
@@ -758,7 +803,11 @@ impl<'a> Lote<'a> {
                 let eventos = apartadas
                     .iter()
                     .map(|a| {
-                        let m = if a == id { m } else { "depende-de-apartada" };
+                        let m = if a == id {
+                            m
+                        } else {
+                            diario::DEPENDE_DE_APARTADA
+                        };
                         evento(diario::APARTADA, a, m)
                     })
                     .collect();
@@ -910,22 +959,38 @@ impl<'a> Lote<'a> {
         )
     }
 
+    /// Las filas de metricas de las tareas del diario (rondas y tokens del
+    /// informe, TASK-087e), con los informes de `revision/` de cada una; sin
+    /// diario, ninguna.
+    fn filas_del_lote(&self) -> Vec<Fila> {
+        let Some(d) = &self.diario else {
+            return Vec::new();
+        };
+        let rutas = self.vista.rutas();
+        self.tareas
+            .iter()
+            .filter(|(t, _)| d.tareas.contains(&t.id))
+            .map(|(t, c)| {
+                let doc = Documento::Formato2(t.clone(), c.clone());
+                let informes = crate::metricas::fuente::informes_de(&rutas, &t.id);
+                crate::metricas::fila("", &doc, &informes)
+            })
+            .collect()
+    }
+
     /// El PR de `lote/<nombre>` contra `develop` con el agente; lo mergea la
-    /// persona (`merge-pr`, F1-6 decision 4). El cuerpo enumera solo las
-    /// `integradas` (Dc3 de TASK-087b: las apartadas no van en el PR).
-    fn final_(&self, integradas: &[String]) -> Result<Informe, Informe> {
+    /// persona (`merge-pr`, F1-6 decision 4). El cuerpo es el informe del
+    /// lote (D-e1 de TASK-087e, que revoca la Dc3 de TASK-087b: tambien las
+    /// apartadas y las que no entraron), sobre el diario leido mas las
+    /// reconciliadas que esta llamada acaba de anotar (`anotadas`).
+    fn final_(&self, integradas: &[String], anotadas: &[Evento]) -> Result<Informe, Informe> {
+        let Some(mut diario) = self.diario.clone() else {
+            return Err(sin_diario(&self.p.nombre));
+        };
+        diario.eventos.extend_from_slice(anotadas);
+        let cuerpo = informe::informe(&diario, &self.plan.fuera, &self.filas_del_lote());
         let p = (self.e.conectar)()?;
         let titulo = format!("Lote {}: {} tareas", self.p.nombre, integradas.len());
-        let cuerpo = format!(
-            "Lote `{}` ({}), abierto por `tc2 lote` (F4-7).\n\n{}\n",
-            self.p.nombre,
-            self.rama,
-            integradas
-                .iter()
-                .map(|id| format!("- {id}"))
-                .collect::<Vec<_>>()
-                .join("\n")
-        );
         let r = p.abrir_pr(&self.rama, "develop", &titulo, &cuerpo);
         let Some(pr) = r.valor("pr").and_then(|n| n.parse::<u64>().ok()) else {
             return Err(r);
@@ -962,6 +1027,7 @@ mod tests {
                 ids: args(&["TASK-008", "TASK-009", "TASK-010"]),
                 reanudar: false,
                 presupuesto: Presupuesto::default(),
+                informe: false,
             })
         );
         // C1 de TASK-087d: cada flag en su dimension, en cualquier sitio.
@@ -1007,6 +1073,13 @@ mod tests {
             p.map(|p| (p.ids, p.reanudar)),
             Ok((args(&["TASK-001"]), true))
         );
+        // C2 de TASK-087e: `--informe` en cualquier sitio, sin tomarlo por
+        // una tarea.
+        let p = pedido_de(&args(&["TASK-001", "--informe", "--nombre", "n1"]));
+        assert_eq!(
+            p.map(|p| (p.ids, p.informe, p.reanudar)),
+            Ok((args(&["TASK-001"]), true, false))
+        );
         for (a, m) in [
             (args(&["TASK-001"]), "sin-nombre"),
             (args(&["TASK-001", "--nombre", "Mal"]), "nombre-invalido"),
diff --git a/crates/tc2/src/metricas/fila.rs b/crates/tc2/src/metricas/fila.rs
index fdcadcd2..a5167cb9 100644
--- a/crates/tc2/src/metricas/fila.rs
+++ b/crates/tc2/src/metricas/fila.rs
@@ -54,6 +54,17 @@ pub struct Fila {
     pub tokens: [Option<u64>; 3],
 }
 
+impl Fila {
+    /// Los tokens de las 3 fases sumados (las sin registrar no cuentan);
+    /// `None` si no hay ninguna registrada.
+    pub fn tokens_total(&self) -> Option<u64> {
+        self.tokens
+            .into_iter()
+            .flatten()
+            .reduce(u64::saturating_add)
+    }
+}
+
 /// Una fila de transicion legible: instante (a medianoche si es de dia) y
 /// si es de solo dia.
 fn marca(f: &FilaTransicion<'_>) -> Option<(i64, bool)> {
diff --git a/crates/tc2/src/metricas/fuente.rs b/crates/tc2/src/metricas/fuente.rs
index 4a7b5199..bc73c875 100644
--- a/crates/tc2/src/metricas/fuente.rs
+++ b/crates/tc2/src/metricas/fuente.rs
@@ -161,17 +161,23 @@ pub fn filas(estado: &dyn Estado, proyecto: &str) -> Result<(Vec<Fila>, usize),
             continue;
         };
         let carpeta = ruta.split_once('/').map_or("", |(c, _)| c);
-        let prefijo = format!("{carpeta}/revision/");
-        let informes: Vec<&str> = rutas
-            .iter()
-            .filter_map(|r| r.strip_prefix(&prefijo))
-            .filter(|n| !n.contains('/'))
-            .collect();
-        filas.push(fila(proyecto, doc, &informes));
+        filas.push(fila(proyecto, doc, &informes_de(&rutas, carpeta)));
     }
     Ok((filas, ilegibles))
 }
 
+/// Los nombres de los ficheros de `<carpeta>/revision/` mismo entre `rutas`
+/// (uno en una subcarpeta no es una ronda): lo que [`fila`] espera en
+/// `informes`. Lo comparten `filas` y el informe del lote (TASK-087e).
+pub(crate) fn informes_de<'r>(rutas: &'r [String], carpeta: &str) -> Vec<&'r str> {
+    let prefijo = format!("{carpeta}/revision/");
+    rutas
+        .iter()
+        .filter_map(|r| r.strip_prefix(prefijo.as_str()))
+        .filter(|n| !n.contains('/'))
+        .collect()
+}
+
 #[cfg(test)]
 mod tests {
     use super::*;
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-087e/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-087e/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-087e/tarea.md                                    | 11 +++++++++--
 3 files changed, 9 insertions(+), 2 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/lote.rs"
````

````
crates/tc2/tests/lote.rs | 136 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++----
 1 file changed, 132 insertions(+), 4 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `informe` (crates/tc2/src/lote/informe.rs:42) ~ `informe` (crates/tc2/src/config/mod.rs:417), `Informe` (crates/tc2/src/contrato.rs:90), `informe` (crates/tc2/src/descarga.rs:157) y 9 mas
- `minutos` (crates/tc2/src/lote/informe.rs:222) ~ `minutos` (crates/tc2/src/estimacion/forma.rs:25), `minutos` (crates/tc2/src/metricas/mod.rs:265), `minutos` (crates/tc2/tests/fixtures/metricas/generar-paridad.py:141) y 1 mas
- `cifra` (crates/tc2/src/lote/informe.rs:233) ~ `cifra` (crates/tc2/src/metricas/agregado.rs:56)
- `seccion` (crates/tc2/src/lote/informe.rs:238) ~ `Seccion` (crates/tc2/src/tarea/cuerpo.rs:48), `seccion` (crates/tc2/src/tarea/cuerpo.rs:179)
- `tabla` (crates/tc2/src/lote/informe.rs:243) ~ `tabla` (crates/tc2/src/config/claves.rs:383), `tabla` (crates/tc2/src/tabla_md.rs:15)
- `fila` (crates/tc2/src/lote/informe.rs:262) ~ `fila` (crates/tc2/src/auto/fase.rs:248), `fila` (crates/tc2/src/ciclo/operacion.rs:255), `Fila` (crates/tc2/src/doctor/capacidades.rs:49) y 9 mas
- `evento` (crates/tc2/src/lote/informe.rs:278) ~ `Evento` (crates/tc2/src/lote/diario.rs:31), `Eventos` (crates/tc2/src/estimacion/real.rs:41), `eventos` (crates/tc2/src/estimacion/real.rs:126) y 1 mas
- `integrada` (crates/tc2/src/lote/informe.rs:285) ~ `integradas` (crates/tc2/src/lote/diario.rs:181), `integradas` (crates/tc2/src/lote/primer_padre.rs:33)
- `lote` (crates/tc2/src/lote/informe.rs:298) ~ `Lote` (crates/tc2/src/config/mod.rs:317), `Lote` (crates/tc2/src/importar/fichero.rs:66), `Lote` (crates/tc2/src/lote/mod.rs:399) y 3 mas
- `informes_de` (crates/tc2/src/metricas/fuente.rs:172) ~ `informe_de` (crates/tc2/src/siguiente.rs:116)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `sin_diario` (crates/tc2/src/lote/mod.rs:274) ~ `sin_red` (crates/tc2/src/estado/montaje.rs:289): 100 %
- `sin_diario` (crates/tc2/src/lote/mod.rs:274) ~ `sinred` (crates/tc2/src/init/inventario.rs:47): 100 %

