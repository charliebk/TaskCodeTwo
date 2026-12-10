# Peticion de revision — TASK-177 (ronda 1)

- Tarea: TASK-177 — medicion de la Regla 4D entre auditorias
- Rama revisada: feature/task-177-medicion-de-la-regla-4d-entre-auditorias
- Rama base: develop
- Commit revisado (HEAD): 57021fdaf24ad7362655526b944d564df34d0b69
- Fecha: 2026-12-10
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-177 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-177/tarea.md
- tareas/03-en-revision/TASK-177/planificacion/
- crates/tc2/src/hallazgos/orden.rs
- crates/tc2/src/i18n/catalogo/hallazgos.rs
- crates/tc2/src/regla4d/auditoria.rs
- crates/tc2/src/regla4d/mod.rs
- crates/tc2/tests/hallazgos.rs

## Commits a revisar (git log develop..HEAD)

````
57021fda chore(TASK-177): autorrevision del arreglo
f055ffa6 fix(TASK-177): motivo de uso propio de auditorias en el test de despacho
bdf0677d chore(TASK-177): autorrevision de calidad
ba866515 chore(TASK-177): autorrevision
59cb2ac6 feat(TASK-177): tc2 hallazgos auditorias compara dos auditorias 4D por D
f610e3ea chore(TASK-177): tarea en curso
````

## Diff de tu dominio (5 fichero(s) de 7; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/hallazgos/orden.rs b/crates/tc2/src/hallazgos/orden.rs
index fa83c8af..20400354 100644
--- a/crates/tc2/src/hallazgos/orden.rs
+++ b/crates/tc2/src/hallazgos/orden.rs
@@ -270,7 +270,7 @@ type Suborden = fn(&[String]) -> Result<Informe, Informe>;
 
 /// Las subordenes que leen sus opciones y devuelven un [`Informe`] (todas
 /// menos `instrucciones`, que escribe texto plano sin `--json`).
-const SUBORDENES: [(&str, Suborden); 7] = [
+const SUBORDENES: [(&str, Suborden); 8] = [
     ("validar", validar),
     ("veredicto", veredicto),
     ("anterior", anterior),
@@ -278,6 +278,7 @@ const SUBORDENES: [(&str, Suborden); 7] = [
     ("abiertos", abiertos),
     ("desde", desde),
     ("prompt", prompt),
+    ("auditorias", auditorias),
 ];
 
 fn validar(a: &[String]) -> Result<Informe, Informe> {
@@ -712,6 +713,47 @@ fn desde(a: &[String]) -> Result<Informe, Informe> {
         .con("motivo", motivo))
 }
 
+// --- Evolucion entre auditorias 4D (TASK-177) ----------------------------------
+
+/// `auditorias --anterior <md> --nueva <md>`: por D, los hallazgos nuevos,
+/// cerrados y abiertos ([`crate::regla4d::auditoria::comparar`]). Linea:
+/// `hallazgos ok anterior=<n> nueva=<n> nuevos= cerrados= abiertos=` y, por
+/// cada D, `<d>-nuevos= <d>-cerrados= <d>-abiertos=`. Un fichero sin tabla
+/// de hallazgos: `rechazada motivo=sin-tabla fichero=anterior|nueva`.
+fn auditorias(a: &[String]) -> Result<Informe, Informe> {
+    use crate::regla4d::auditoria::{DS, comparar, leer};
+    let o = opciones(a, &["--anterior", "--nueva"], &[])?;
+    let (Some(pa), Some(pn)) = (o.ruta("--anterior"), o.ruta("--nueva")) else {
+        return Err(uso("sin-auditorias"));
+    };
+    let mut tablas = Vec::new();
+    for (nombre, p) in [("anterior", &pa), ("nueva", &pn)] {
+        let h = leer(&leer_entrada(p, TOPE_VALIDADOS)?);
+        if h.is_empty() {
+            return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
+                .con("motivo", "sin-tabla")
+                .con("fichero", nombre)
+                .diagnostico(&txt::AUDITORIA_SIN_TABLA));
+        }
+        tablas.push(h);
+    }
+    let c = comparar(&tablas[0], &tablas[1]);
+    let total = |v: &[usize; 4]| v.iter().sum::<usize>().to_string();
+    let mut i = Informe::nuevo(NOMBRE, Resultado::Ok)
+        .con("anterior", tablas[0].len().to_string())
+        .con("nueva", tablas[1].len().to_string())
+        .con("nuevos", total(&c.nuevos))
+        .con("cerrados", total(&c.cerrados))
+        .con("abiertos", total(&c.abiertos));
+    for (k, d) in DS.iter().enumerate() {
+        i = i
+            .con(&format!("{d}-nuevos"), c.nuevos[k].to_string())
+            .con(&format!("{d}-cerrados"), c.cerrados[k].to_string())
+            .con(&format!("{d}-abiertos"), c.abiertos[k].to_string());
+    }
+    Ok(i)
+}
+
 // --- Candidatos 4D (TASK-170c) -------------------------------------------------
 
 /// `candidatos --base <ref>`: los candidatos de duplicacion de la rama
@@ -937,7 +979,7 @@ mod tests {
     /// y nunca `suborden-desconocida`.
     #[test]
     fn cada_suborden_despacha_a_la_suya() {
-        let casos: [(&str, &[&str], &str); 7] = [
+        let casos: [(&str, &[&str], &str); 8] = [
             ("validar", &[], "sin-respuesta"),
             ("veredicto", &[], "sin-salida"),
             ("anterior", &["--origen", "x"], "origen-invalido"),
@@ -949,6 +991,7 @@ mod tests {
                 "sha-invalido",
             ),
             ("prompt", &["--bytes", "x"], "numero-invalido"),
+            ("auditorias", &[], "sin-auditorias"),
         ];
         assert_eq!(casos.len(), super::SUBORDENES.len());
         for (s, resto, motivo) in casos {
diff --git a/crates/tc2/src/i18n/catalogo/hallazgos.rs b/crates/tc2/src/i18n/catalogo/hallazgos.rs
index 95df7cd9..bd0668a7 100644
--- a/crates/tc2/src/i18n/catalogo/hallazgos.rs
+++ b/crates/tc2/src/i18n/catalogo/hallazgos.rs
@@ -2,13 +2,17 @@
 
 crate::i18n::textos! {
     USO_HALLAZGOS {
-        es: "uso: hallazgos [--json] validar --respuesta <fichero> --diff <fichero> --revisora <id> [--informe <informe.json>] [--abiertos <abiertos.json>] [--salida <salida.json>] [--resumen <salida.md>] [--prosa <salida.md>] | hallazgos [--json] veredicto --salida <carpeta> [--hallazgos <salida-de-validar.json>]... [--extra <lineas.txt>] [--ronda <ronda.json>] | hallazgos [--json] anterior --check-runs <json>... [--origen <app-id>] | hallazgos [--json] ronda --check-runs <json>... [--anotaciones <json>]... --rutas <fichero-nul> [--tarea TASK-NNN] [--origen <app-id>] --salida <carpeta> | hallazgos [--json] abiertos --ronda <ronda.json> --detalle <detalle.json> --salida <carpeta> | hallazgos [--json] desde --anterior <sha> --head <sha> --base <ref> | hallazgos [--json] prompt --revisora <id> --contexto <fichero> [--skill <SKILL.md>] [--seccion <seccion.md>] [--abiertos <abiertos.md>] --diff <fichero> --bytes <n> --tope <n> --salida <prompt.md> | hallazgos [--json] candidatos --base <ref> | hallazgos [--json] instrucciones",
-        en: "usage: hallazgos [--json] validar --respuesta <file> --diff <file> --revisora <id> [--informe <report.json>] [--abiertos <open.json>] [--salida <output.json>] [--resumen <output.md>] [--prosa <output.md>] | hallazgos [--json] veredicto --salida <folder> [--hallazgos <validar-output.json>]... [--extra <lines.txt>] [--ronda <ronda.json>] | hallazgos [--json] anterior --check-runs <json>... [--origen <app-id>] | hallazgos [--json] ronda --check-runs <json>... [--anotaciones <json>]... --rutas <nul-file> [--tarea TASK-NNN] [--origen <app-id>] --salida <folder> | hallazgos [--json] abiertos --ronda <ronda.json> --detalle <detail.json> --salida <folder> | hallazgos [--json] desde --anterior <sha> --head <sha> --base <ref> | hallazgos [--json] prompt --revisora <id> --contexto <file> [--skill <SKILL.md>] [--seccion <section.md>] [--abiertos <open.md>] --diff <file> --bytes <n> --tope <n> --salida <prompt.md> | hallazgos [--json] candidatos --base <ref> | hallazgos [--json] instrucciones",
+        es: "uso: hallazgos [--json] validar --respuesta <fichero> --diff <fichero> --revisora <id> [--informe <informe.json>] [--abiertos <abiertos.json>] [--salida <salida.json>] [--resumen <salida.md>] [--prosa <salida.md>] | hallazgos [--json] veredicto --salida <carpeta> [--hallazgos <salida-de-validar.json>]... [--extra <lineas.txt>] [--ronda <ronda.json>] | hallazgos [--json] anterior --check-runs <json>... [--origen <app-id>] | hallazgos [--json] ronda --check-runs <json>... [--anotaciones <json>]... --rutas <fichero-nul> [--tarea TASK-NNN] [--origen <app-id>] --salida <carpeta> | hallazgos [--json] abiertos --ronda <ronda.json> --detalle <detalle.json> --salida <carpeta> | hallazgos [--json] desde --anterior <sha> --head <sha> --base <ref> | hallazgos [--json] prompt --revisora <id> --contexto <fichero> [--skill <SKILL.md>] [--seccion <seccion.md>] [--abiertos <abiertos.md>] --diff <fichero> --bytes <n> --tope <n> --salida <prompt.md> | hallazgos [--json] candidatos --base <ref> | hallazgos [--json] auditorias --anterior <auditoria.md> --nueva <auditoria.md> | hallazgos [--json] instrucciones",
+        en: "usage: hallazgos [--json] validar --respuesta <file> --diff <file> --revisora <id> [--informe <report.json>] [--abiertos <open.json>] [--salida <output.json>] [--resumen <output.md>] [--prosa <output.md>] | hallazgos [--json] veredicto --salida <folder> [--hallazgos <validar-output.json>]... [--extra <lines.txt>] [--ronda <ronda.json>] | hallazgos [--json] anterior --check-runs <json>... [--origen <app-id>] | hallazgos [--json] ronda --check-runs <json>... [--anotaciones <json>]... --rutas <nul-file> [--tarea TASK-NNN] [--origen <app-id>] --salida <folder> | hallazgos [--json] abiertos --ronda <ronda.json> --detalle <detail.json> --salida <folder> | hallazgos [--json] desde --anterior <sha> --head <sha> --base <ref> | hallazgos [--json] prompt --revisora <id> --contexto <file> [--skill <SKILL.md>] [--seccion <section.md>] [--abiertos <open.md>] --diff <file> --bytes <n> --tope <n> --salida <prompt.md> | hallazgos [--json] candidatos --base <ref> | hallazgos [--json] auditorias --anterior <audit.md> --nueva <audit.md> | hallazgos [--json] instrucciones",
     }
     QUE_HALLAZGOS {
         es: "Herramientas de la revision por pares: valida, agrupa y resume hallazgos.",
         en: "Peer review tools: validates, groups and summarizes findings.",
     }
+    AUDITORIA_SIN_TABLA {
+        es: "el fichero no trae una tabla de hallazgos 4D con columnas ID, D (o Regla) y Fichero (o fichero:línea): pasa el Markdown de una auditoria de la Regla 4D",
+        en: "the file has no 4D findings table with ID, D (or Regla) and Fichero (or fichero:línea) columns: pass the Markdown of a 4D rule audit",
+    }
     NO_SE_LEE {
         es: "no se puede leer ni escribir {ruta}: {error}; comprueba la ruta y los permisos y vuelve a lanzar la orden",
         en: "cannot read or write {ruta}: {error}; check the path and permissions and run the command again",
diff --git a/crates/tc2/src/regla4d/auditoria.rs b/crates/tc2/src/regla4d/auditoria.rs
new file mode 100644
index 00000000..6e78a67f
--- /dev/null
+++ b/crates/tc2/src/regla4d/auditoria.rs
@@ -0,0 +1,225 @@
+//! Evolucion de la Regla 4D entre dos auditorias (TASK-177, criterio 8 de
+//! TASK-170): por D, los hallazgos nuevos, cerrados y abiertos.
+//!
+//! Lee la tabla de hallazgos de los dos formatos que existen
+//! (`docs/auditoria-4d.md`, con `[A1-01](#a1-01)`, `D1`..`D4` y el fichero
+//! entre comillas invertidas, y `docs/auditoria-4d-2026-11-25.md`, con
+//! `4D-01` y la D por su nombre). Empareja (decision de Carlos, 2026-12-09)
+//! por el ID anterior que cite la fila nueva y, si no lo cita, por la misma
+//! D y el mismo fichero sin linea, uno a uno.
+
+/// Las cuatro D, en el orden de la salida.
+pub const DS: [&str; 4] = ["duplicacion", "desviacion", "diluvio", "disfraz"];
+
+/// Una fila de la tabla de hallazgos.
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub struct Hallazgo {
+    /// El ID, sin enlace (`A1-01`, `4D-01`).
+    pub id: String,
+    /// Indice en [`DS`].
+    pub d: usize,
+    /// La ruta sin `:linea` ni comillas invertidas.
+    pub fichero: String,
+    /// La fila entera, donde se buscan los IDs citados.
+    pub texto: String,
+}
+
+/// Por D (indices de [`DS`]): nuevos, cerrados y abiertos.
+#[derive(Debug, Default, Clone, PartialEq, Eq)]
+pub struct Comparacion {
+    pub nuevos: [usize; 4],
+    pub cerrados: [usize; 4],
+    pub abiertos: [usize; 4],
+}
+
+/// La D de una celda: `D1`..`D4` o el nombre, con o sin tilde.
+fn d_de(celda: &str) -> Option<usize> {
+    let c = celda
+        .trim()
+        .to_lowercase()
+        .replace('ó', "o")
+        .replace('í', "i");
+    match c.as_str() {
+        "d1" => Some(0),
+        "d2" => Some(1),
+        "d3" => Some(2),
+        "d4" => Some(3),
+        _ => DS.iter().position(|d| *d == c),
+    }
+}
+
+/// Las celdas de una fila `| a | b |`, recortadas.
+fn celdas(linea: &str) -> Vec<&str> {
+    let l = linea.trim();
+    let l = l.strip_prefix('|').unwrap_or(l);
+    let l = l.strip_suffix('|').unwrap_or(l);
+    l.split('|').map(str::trim).collect()
+}
+
+/// Las columnas de ID, D y fichero de una cabecera, si las tiene.
+fn columnas(cabecera: &[&str]) -> Option<(usize, usize, usize)> {
+    let pos = |f: &dyn Fn(&str) -> bool| cabecera.iter().position(|c| f(&c.to_lowercase()));
+    let id = pos(&|c| c == "id")?;
+    let d = pos(&|c| c == "d" || c == "regla")?;
+    let fichero = pos(&|c| c == "fichero" || c.starts_with("fichero:"))?;
+    Some((id, d, fichero))
+}
+
+/// Los hallazgos de la primera tabla de `md` con columnas de ID, D y
+/// fichero; vacio si no hay ninguna. Las filas sin D reconocible no cuentan.
+pub fn leer(md: &str) -> Vec<Hallazgo> {
+    let mut lineas = md.lines();
+    let cols = loop {
+        let Some(l) = lineas.next() else {
+            return Vec::new();
+        };
+        if l.trim_start().starts_with('|')
+            && let Some(c) = columnas(&celdas(l))
+        {
+            break c;
+        }
+    };
+    let (ci, cd, cf) = cols;
+    let mut v = Vec::new();
+    for l in lineas.skip(1) {
+        if !l.trim_start().starts_with('|') {
+            break;
+        }
+        let c = celdas(l);
+        let (Some(id), Some(d), Some(f)) = (c.get(ci), c.get(cd), c.get(cf)) else {
+            continue;
+        };
+        let Some(d) = d_de(d) else {
+            continue;
+        };
+        let id = id
+            .strip_prefix('[')
+            .and_then(|r| r.split_once(']'))
+            .map_or(*id, |(i, _)| i);
+        let fichero = f.trim_matches('`');
+        let fichero = fichero.split_once(':').map_or(fichero, |(r, _)| r);
+        v.push(Hallazgo {
+            id: id.to_owned(),
+            d,
+            fichero: fichero.to_owned(),
+            texto: l.to_owned(),
+        });
+    }
+    v
+}
+
+/// Si `texto` cita `id` como palabra entera (sin letra, cifra ni `-`
+/// pegadas: `A4-1` no es `A4-12`).
+fn cita(texto: &str, id: &str) -> bool {
+    let pegado = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '-');
+    texto.match_indices(id).any(|(i, _)| {
+        !pegado(texto[..i].chars().next_back()) && !pegado(texto[i + id.len()..].chars().next())
+    })
+}
+
+/// La comparacion de `anterior` con `nueva`: primero las citas de ID, despues
+/// D y fichero, cada anterior con una sola nueva.
+pub fn comparar(anterior: &[Hallazgo], nueva: &[Hallazgo]) -> Comparacion {
+    let mut usado = vec![false; anterior.len()];
+    let mut pareja = vec![false; nueva.len()];
+    for (j, n) in nueva.iter().enumerate() {
+        if let Some(i) = (0..anterior.len()).find(|&i| !usado[i] && cita(&n.texto, &anterior[i].id))
+        {
+            usado[i] = true;
+            pareja[j] = true;
+        }
+    }
+    for (j, n) in nueva.iter().enumerate() {
+        if pareja[j] {
+            continue;
+        }
+        if let Some(i) = (0..anterior.len())
+            .find(|&i| !usado[i] && anterior[i].d == n.d && anterior[i].fichero == n.fichero)
+        {
+            usado[i] = true;
+            pareja[j] = true;
+        }
+    }
+    let mut c = Comparacion::default();
+    for (n, p) in nueva.iter().zip(&pareja) {
+        if *p {
+            c.abiertos[n.d] += 1;
+        } else {
+            c.nuevos[n.d] += 1;
+        }
+    }
+    for (a, u) in anterior.iter().zip(&usado) {
+        if !u {
+            c.cerrados[a.d] += 1;
+        }
+    }
+    c
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    /// Recorte del formato de `docs/auditoria-4d.md` (TASK-138).
+    const PRIMERA: &str = "# Auditoria\n\n| D | n |\n|---|---|\n| D1 | 3 |\n\n\
+        | ID | Severidad | Regla | fichero:línea | Resumen | Evidencia | Verificado | Tarea |\n\
+        |---|---|---|---|---|---|---|---|\n\
+        | [A1-01](#a1-01) | IMPORTANTE | D1 | `crates/a.rs:742` | x | y | z | t |\n\
+        | [A1-02](#a1-02) | MENOR | D3 | `crates/b.rs:10` | x | y | z | t |\n\
+        | [A4-1](#a4-1) | MENOR | D2 | `crates/c.rs:1` | x | y | z | t |\n\
+        | [A4-12](#a4-12) | MENOR | D3 | `crates/d.rs:5` | x | y | z | t |\n\
+        | [A5-01](#a5-01) | IMPORTANTE | D4 | `crates/e.rs:9` | x | y | z | t |\n\
+        \nTexto despues.\n";
+
+    /// Recorte del formato de `docs/auditoria-4d-2026-11-25.md`.
+    const SEGUNDA: &str = "# Auditoria 2\n\n## Hallazgos\n\n\
+        | ID | D | Severidad | Fichero | Hallazgo | Ola |\n\
+        |---|---|---|---|---|---|\n\
+        | 4D-01 | Duplicacion | IMPORTANTE | crates/a.rs:800 | sigue | 1 |\n\
+        | 4D-02 | Diluvio | MENOR | crates/z.rs:3 | Caso A4-12, sigue abierto | 1 |\n\
+        | 4D-03 | Duplicación | IMPORTANTE | crates/n.rs:1 | nuevo | 2 |\n\
+        | 4D-04 | Disfraz | IMPORTANTE | crates/e.rs:9 | sigue | 2 |\n\
+        | 4D-05 | Disfraz | IMPORTANTE | crates/e.rs:20 | otro del mismo fichero | 2 |\n";
+
+    #[test]
+    fn leer_los_dos_formatos() {
+        let a = leer(PRIMERA);
+        assert_eq!(a.len(), 5);
+        assert_eq!(
+            (a[0].id.as_str(), a[0].d, a[0].fichero.as_str()),
+            ("A1-01", 0, "crates/a.rs")
+        );
+        assert_eq!((a[2].id.as_str(), a[2].d), ("A4-1", 1));
+        let b = leer(SEGUNDA);
+        assert_eq!(b.len(), 5);
+        assert_eq!(
+            (b[2].id.as_str(), b[2].d, b[2].fichero.as_str()),
+            ("4D-03", 0, "crates/n.rs")
+        );
+        assert_eq!(b[1].d, 2);
+        assert!(leer("| a | b |\n|---|---|\n| 1 | 2 |\n").is_empty());
+    }
+
+    #[test]
+    fn comparar_por_id_citado_y_por_fichero() {
+        let c = comparar(&leer(PRIMERA), &leer(SEGUNDA));
+        // A1-01 sigue por fichero; A4-12 sigue por la cita aunque cambie de
+        // fichero (no A4-1, que es otro ID); A5-01 sigue una sola vez: el
+        // segundo de e.rs es nuevo. Cerrados: A1-02 y A4-1.
+        assert_eq!(c.abiertos, [1, 0, 1, 1]);
+        assert_eq!(c.nuevos, [1, 0, 0, 1]);
+        assert_eq!(c.cerrados, [0, 1, 1, 0]);
+        // Sin la cita, A4-12 se cerraria y 4D-02 seria nuevo.
+        let mut sin = leer(SEGUNDA);
+        sin[1].texto = "| 4D-02 | Diluvio | MENOR | crates/z.rs:3 | sigue | 1 |".to_owned();
+        let c = comparar(&leer(PRIMERA), &sin);
+        assert_eq!((c.abiertos[2], c.nuevos[2], c.cerrados[2]), (0, 1, 2));
+    }
+
+    #[test]
+    fn la_cita_es_palabra_entera() {
+        assert!(cita("Caso A4-12, sigue", "A4-12"));
+        assert!(!cita("Caso A4-12, sigue", "A4-1"));
+        assert!(!cita("XA4-12", "A4-12"));
+    }
+}
diff --git a/crates/tc2/src/regla4d/mod.rs b/crates/tc2/src/regla4d/mod.rs
index 9ac43ffb..98a61ea5 100644
--- a/crates/tc2/src/regla4d/mod.rs
+++ b/crates/tc2/src/regla4d/mod.rs
@@ -3,7 +3,9 @@
 //! [`duplicacion`]: bloques nuevos del diff que ya estaban en la rama base
 //! (TASK-170c), que `tc2 hallazgos candidatos` saca como Candidatos 4D.
 //! [`alcance`]: desviacion del plan aprobado y diluvio, avisos de `review`
-//! que nunca rechazan (TASK-176).
+//! que nunca rechazan (TASK-176). [`auditoria`]: nuevos, cerrados y abiertos
+//! por D entre dos auditorias (TASK-177).
 
 pub mod alcance;
+pub mod auditoria;
 pub mod duplicacion;
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-177/planificacion/brainstorm/peticion-unificador-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-177/planificacion/plan-final.md                       |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-177/tarea.md                                          | 10 +++++++++-
 3 files changed, 9 insertions(+), 1 deletion(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/hallazgos.rs"
````

````
crates/tc2/tests/hallazgos.rs | 66 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 1 file changed, 66 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `auditorias` (crates/tc2/src/hallazgos/orden.rs:723) ~ `Auditoria` (crates/tc2/src/metricas/informe.rs:47), `Auditorias` (crates/tc2/src/metricas/informe.rs:69), `auditorias` (crates/tc2/src/metricas/informe.rs:203)
- `Hallazgo` (crates/tc2/src/regla4d/auditoria.rs:16) ~ `hallazgo` (crates/tc2/src/doctor/capacidades.rs:407), `Hallazgo` (crates/tc2/src/doctor/mod.rs:56), `hallazgo` (crates/tc2/src/doctor/recursos.rs:39) y 4 mas
- `celdas` (crates/tc2/src/regla4d/auditoria.rs:52) ~ `celda` (crates/tc2/src/metricas/mod.rs:817), `celda` (crates/tc2/src/roadmap/generar.rs:163), `celda` (crates/tc2/src/tabla_md.rs:31) y 3 mas
- `leer` (crates/tc2/src/regla4d/auditoria.rs:70) ~ `leer` (crates/tc2/src/config/mod.rs:476), `leer` (crates/tc2/src/estado/dueno.rs:100), `leer` (crates/tc2/src/estado/frescura.rs:211) y 30 mas
- `cita` (crates/tc2/src/regla4d/auditoria.rs:113) ~ `cita` (crates/tc2/src/plataforma/personas.rs:112)
- `comparar` (crates/tc2/src/regla4d/auditoria.rs:122) ~ `comparar` (crates/distribucion/src/lib.rs:182), `comparar` (crates/tc2/src/roadmap/mod.rs:423)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `la_cita_es_palabra_entera` (crates/tc2/src/regla4d/auditoria.rs:220) ~ `misma_regla_con_o_sin_barra_final` (crates/tc2/src/init/inventario.rs:890): 100 %

