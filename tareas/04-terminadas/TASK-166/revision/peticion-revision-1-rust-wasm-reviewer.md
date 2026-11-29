# Peticion de revision — TASK-166 (ronda 1)

- Tarea: TASK-166 — Regla 4D: Tests que no prueban
- Rama revisada: fix/task-166-regla-4d-tests-que-no-prueban
- Rama base: develop
- Commit revisado (HEAD): a06883c178883f686d5f510eebcaae7ae4528f43
- Fecha: 2026-11-29
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-166 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-166/tarea.md
- tareas/03-en-revision/TASK-166/planificacion/
- crates/tc2/examples/tc2_falso.rs
- crates/tc2/src/i18n/guarda.rs
- crates/tc2/src/plan/operacion.rs
- crates/tc2/src/seleccion/tabla.rs
- crates/tc2/tests/actualizar_cli.rs
- crates/tc2/tests/inyeccion.rs
- crates/tc2/tests/tablero.rs

## Commits a revisar (git log develop..HEAD)

````
a06883c chore(TASK-166): resultado y autorrevision
89601fd fix(TASK-166): arrastre MEN-1 de TASK-162 sin expect_err por clippy
6ad0d40 fix(TASK-166): formato de 4D-81 y 4D-82 (cargo fmt)
ea4a848 fix(TASK-166): arrastre MEN-1 de TASK-162 tests de tablero, tabla de modelo y modo congelado
986090a fix(TASK-166): 4D-85 adenda al ADR F1-4 sobre lista prohibida de argumentos
9191280 fix(TASK-166): 4D-84 la lista hostil de INY-13 cubre HTML, emoji y tabla
bc0ae81 fix(TASK-166): 4D-83 cada ruta hostil llega al diff con su contenido
b5170c9 fix(TASK-166): 4D-82 la guarda de i18n ve Err(format!), .con con literal y externo
c8ee1d5 fix(TASK-166): 4D-81 casos de target y protocolo en el binario nuevo
c6f985d chore(TASK-166): tarea en curso
````

## Diff de tu dominio (7 fichero(s) de 8; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/examples/tc2_falso.rs b/crates/tc2/examples/tc2_falso.rs
index f1f479d..f34d0cd 100644
--- a/crates/tc2/examples/tc2_falso.rs
+++ b/crates/tc2/examples/tc2_falso.rs
@@ -5,8 +5,9 @@
 //!
 //! - `--version` → `tc2 9.9.9`;
 //! - `version --json` → `{version, protocolo, target, sha256}`, con el
-//!   sha256 de su propio fichero, o el de `TC2_FALSO_SHA256` si existe
-//!   (TASK-146: un binario nuevo que da otro sha256; solo la pone el test).
+//!   sha256 de su propio fichero, o el JSON tal cual de `TC2_FALSO_JSON` si
+//!   existe (TASK-146 y TASK-166: un binario nuevo que da otro sha256, otro
+//!   target o ningun protocolo; solo la pone el test).
 //!
 //! Solo usa `std` y la caja `distribucion`, no la biblioteca `tc2`, para que
 //! el binario sea pequeno: en Windows se ha visto (TASK-027) que la pila de
@@ -31,17 +32,23 @@ fn main() -> ExitCode {
     let texto = match args.as_slice() {
         ["--version"] => format!("tc2 {VERSION}\n"),
         ["version", "--json"] => {
-            let sha256 = std::env::var("TC2_FALSO_SHA256").unwrap_or_else(|_| {
-                std::env::current_exe()
+            if let Ok(json) = std::env::var("TC2_FALSO_JSON") {
+                format!(
+                    "{json}
+"
+                )
+            } else {
+                let sha256 = std::env::current_exe()
                     .and_then(std::fs::read)
                     .map(|b| distribucion::sha256::hex(&b))
-                    .unwrap_or_default()
-            });
-            let target = Target::actual().map_or("desconocido", |t| t.alias);
-            // Los valores no llevan comillas ni barras: alias, version y hex.
-            format!(
-                "{{\"version\":\"{VERSION}\",\"protocolo\":{PROTOCOLO},\"target\":\"{target}\",\"sha256\":\"{sha256}\"}}\n"
-            )
+                    .unwrap_or_default();
+                let target = Target::actual().map_or("desconocido", |t| t.alias);
+                // Los valores no llevan comillas ni barras: alias, version y hex.
+                format!(
+                    "{{\"version\":\"{VERSION}\",\"protocolo\":{PROTOCOLO},\"target\":\"{target}\",\"sha256\":\"{sha256}\"}}
+"
+                )
+            }
         }
         _ => return ExitCode::from(2),
     };
diff --git a/crates/tc2/src/i18n/guarda.rs b/crates/tc2/src/i18n/guarda.rs
index 373ea45..3b7290e 100644
--- a/crates/tc2/src/i18n/guarda.rs
+++ b/crates/tc2/src/i18n/guarda.rs
@@ -5,10 +5,13 @@
 use std::collections::BTreeMap;
 use std::path::{Path, PathBuf};
 
-/// Usos permitidos por fichero de `Mensaje::externo(` y de la entrada
-/// `EXTERNO` del catalogo (la que hay debajo, A7-10): texto que viene de
-/// fuera (git, el sistema, HTTP) sin nada que traducir alrededor. Lista
-/// cerrada: un uso nuevo tiene que anadirse aqui a proposito.
+/// Usos permitidos por fichero de `Mensaje::externo(`, de la entrada
+/// `EXTERNO` del catalogo (la que hay debajo, A7-10) y de `plan_dato::externo`
+/// (llamada o `map_err(externo)`, TASK-166): texto que viene de fuera (git,
+/// el sistema, HTTP) sin nada que traducir alrededor. Lista cerrada: un uso
+/// nuevo tiene que anadirse aqui a proposito. Limite: la guarda es textual y
+/// no ve un `const FIJO` pasado por `externo(FIJO)`; lo contiene en parte la
+/// cuenta cerrada por fichero.
 const EXTERNOS: &[(&str, usize)] = &[
     // `Informe::mensaje`: un informe sin diagnostico deja la linea de
     // contrato, que no se traduce (ADR F1-4).
@@ -16,6 +19,23 @@ const EXTERNOS: &[(&str, usize)] = &[
     // `plan_dato::externo`: el error del sistema o de git en el hueco
     // `{error}` de `FALLO_AL_APLICAR` (A7-07).
     ("plan_dato.rs", 1),
+    // `plan_dato::externo` sobre errores del sistema o de git (A7-07).
+    ("desinstalar/mod.rs", 5),
+    ("desinstalar/proyecto.rs", 2),
+    ("init/aplicar.rs", 6),
+];
+
+/// `.con("hueco", "literal con espacios")` permitidos por fichero (TASK-166,
+/// 4D-82): valores de contrato (no prosa que se traduzca) que van como
+/// valor de un hueco. Un texto fijo nuevo en un hueco tiene que anadirse
+/// aqui a proposito. Lista cerrada.
+const CON_LITERALES: &[(&str, usize)] = &[
+    // El hueco `arreglo` lleva el comando que la persona copia
+    // (`tc2 actualizar`, `tc2 reanudar`, `tc2 actualizar --cli`): no se
+    // traduce.
+    ("estado/dueno.rs", 1),
+    ("toma/mod.rs", 1),
+    ("version.rs", 1),
 ];
 
 /// Formas de meter un literal en un diagnostico sin pasar por el catalogo.
@@ -26,27 +46,52 @@ const PROHIBIDOS: &[&str] = &[
     "Mensaje::externo(format!",
 ];
 
-/// `Err("...")` con prosa (un literal con espacios) permitidos por fichero:
-/// errores internos que no llegan a la persona como diagnostico propio.
+/// `Err("...")` y `Err(format!("..."))` con prosa (un literal con espacios)
+/// permitidos por fichero: errores internos que no llegan a la persona como
+/// diagnostico propio. Limite: un `format!` fuera de `Err(`
+/// (`ok_or_else(|| format!(..))`) no se cuenta.
 /// Un `Err` con prosa acaba en el hueco `{error}` de otro mensaje y sale en
 /// espanol con cualquier idioma (A7-07). Lista cerrada.
 const LITERALES_ERR: &[(&str, usize)] = &[
     // Comprobacion del binario descargado: el texto va a la linea de fallo
     // de `actualizar --cli` (fuera de A7, decision 2 de TASK-145).
-    ("actualizar_cli.rs", 1),
+    // Son `Err(format!(..))` los cuatro de `comprobar_nuevo` y el de la
+    // espera de `gh attestation verify`; el sexto es un `Err("..")`.
+    ("actualizar_cli.rs", 6),
     // Validacion del informe de verificacion (fuera de A7, decision 2 de
-    // TASK-145).
-    ("verificacion/informe.rs", 1),
+    // TASK-145): 1 `Err("..")` y 6 `Err(format!(..))`.
+    ("verificacion/informe.rs", 7),
+    // Validacion de la evidencia de un hallazgo: error de lectura del JSON
+    // del revisor (fuera de A7, decision 2 de TASK-145).
+    ("hallazgos/mod.rs", 3),
+    // Errores de lectura del ADR F1-15 embebido: solo salen si el ADR esta
+    // mal, y `las_tablas_del_adr_se_leen` lo comprueba al compilar los tests.
+    ("seleccion/tabla.rs", 17),
+    // Soporte de los tests unitarios que lanzan git: no llega a la persona.
+    ("git/prueba.rs", 1),
 ];
 
-/// Cuantas llamadas `{llamada}"..."` de `codigo` llevan como primer
-/// argumento un literal con espacios (prosa), aunque el literal empiece en
-/// la linea siguiente.
-fn con_prosa(codigo: &str, llamada: &str) -> usize {
+/// Cuantas llamadas `{llamada}"..."` de `codigo` llevan como argumento
+/// `argumento` (0 o 1) un literal con espacios (prosa), aunque el literal
+/// empiece en la linea siguiente. Con `argumento` 1 el primero tiene que ser
+/// otro literal (el nombre del hueco de `.con`).
+fn con_prosa(codigo: &str, llamada: &str, argumento: usize) -> usize {
     codigo
         .match_indices(llamada)
         .filter(|(i, m)| {
-            let resto = codigo[i + m.len()..].trim_start();
+            let mut resto = codigo[i + m.len()..].trim_start();
+            if argumento == 1 {
+                let Some(r) = resto.strip_prefix('"') else {
+                    return false;
+                };
+                let Some((_, r)) = r.split_once('"') else {
+                    return false;
+                };
+                let Some(r) = r.trim_start().strip_prefix(',') else {
+                    return false;
+                };
+                resto = r.trim_start();
+            }
             resto
                 .strip_prefix('"')
                 .and_then(|r| r.split('"').next())
@@ -55,9 +100,27 @@ fn con_prosa(codigo: &str, llamada: &str) -> usize {
         .count()
 }
 
-/// Cuantos `Err("...")` de `codigo` llevan un literal con espacios.
+/// Cuantos `Err("...")` y `Err(format!("..."))` de `codigo` llevan prosa.
 fn literales_err(codigo: &str) -> usize {
-    con_prosa(codigo, "Err(")
+    con_prosa(codigo, "Err(", 0) + con_prosa(codigo, "Err(format!(", 0)
+}
+
+/// Cuantas veces `codigo` usa `plan_dato::externo` sin el prefijo `Mensaje::`:
+/// la llamada `externo(..)` o `map_err(externo)`. No cuenta la definicion
+/// (`fn externo`) ni las lineas `use` (el identificador no va seguido de `(`
+/// ni de `)`).
+fn usos_de_externo(codigo: &str) -> usize {
+    codigo
+        .match_indices("externo")
+        .filter(|(i, m)| {
+            let antes = &codigo[..*i];
+            let despues = &codigo[i + m.len()..];
+            let suelto = !antes.ends_with("::")
+                && !antes.ends_with("fn ")
+                && !antes.ends_with(|c: char| c.is_alphanumeric() || c == '_');
+            suelto && (despues.starts_with('(') || despues.starts_with(')'))
+        })
+        .count()
 }
 
 fn fuentes(dir: &Path, base: &Path, v: &mut Vec<(String, String)>) {
@@ -101,13 +164,16 @@ fn ningun_literal_fuera_del_catalogo() {
     let mut fallos = Vec::new();
     let mut externos: BTreeMap<&str, usize> = BTreeMap::new();
     let mut literales: BTreeMap<&str, usize> = BTreeMap::new();
+    let mut con_literales: BTreeMap<&str, usize> = BTreeMap::new();
     for (rel, codigo) in &v {
         for p in PROHIBIDOS {
             if codigo.contains(p) {
                 fallos.push(format!("{rel}: usa `{p}`: pasa el texto al catalogo"));
             }
         }
-        let n = codigo.matches("Mensaje::externo(").count() + codigo.matches("EXTERNO").count();
+        let n = codigo.matches("Mensaje::externo(").count()
+            + codigo.matches("EXTERNO").count()
+            + usos_de_externo(codigo);
         if n > 0 {
             externos.insert(rel.as_str(), n);
         }
@@ -115,10 +181,14 @@ fn ningun_literal_fuera_del_catalogo() {
         if n > 0 {
             literales.insert(rel.as_str(), n);
         }
+        let n = con_prosa(codigo, ".con(", 1);
+        if n > 0 {
+            con_literales.insert(rel.as_str(), n);
+        }
         // `externo("...")` (el de `Mensaje` o el de `plan_dato`) con prosa:
         // un texto de `tc2` sin catalogo que sale tal cual en cualquier
         // idioma. Sin excepciones.
-        if con_prosa(codigo, "externo(") > 0 {
+        if con_prosa(codigo, "externo(", 0) > 0 {
             fallos.push(format!(
                 "{rel}: externo(\"...\") con prosa: pasa el texto al catalogo"
             ));
@@ -127,14 +197,47 @@ fn ningun_literal_fuera_del_catalogo() {
     let permitidos: BTreeMap<&str, usize> = EXTERNOS.iter().copied().collect();
     if externos != permitidos {
         fallos.push(format!(
-            "usos de Mensaje::externo o EXTERNO distintos de EXTERNOS: hay {externos:?}, se permiten {permitidos:?}"
+            "usos de externo o EXTERNO distintos de EXTERNOS: hay {externos:?}, se permiten {permitidos:?}"
         ));
     }
     let permitidos: BTreeMap<&str, usize> = LITERALES_ERR.iter().copied().collect();
     if literales != permitidos {
         fallos.push(format!(
-            "Err(\"...\") con prosa distintos de LITERALES_ERR: hay {literales:?}, se permiten {permitidos:?}: pasa el texto al catalogo"
+            "Err con prosa (literal o format!) distintos de LITERALES_ERR: hay {literales:?}, se permiten {permitidos:?}: pasa el texto al catalogo"
+        ));
+    }
+    let permitidos: BTreeMap<&str, usize> = CON_LITERALES.iter().copied().collect();
+    if con_literales != permitidos {
+        fallos.push(format!(
+            ".con(\"hueco\", \"texto con prosa\") distintos de CON_LITERALES: hay {con_literales:?}, se permiten {permitidos:?}: pasa el texto al catalogo"
         ));
     }
     assert!(fallos.is_empty(), "{}", fallos.join("\n"));
 }
+
+/// Las formas de prosa que cuenta la guarda, con fragmentos fijos (TASK-166,
+/// 4D-82): si una deja de contarse, la guarda del codigo real no se entera.
+#[test]
+fn las_formas_de_prosa_se_cuentan() {
+    // Cuentan 1.
+    assert_eq!(literales_err("Err(format!(\"a b {x}\"))"), 1);
+    assert_eq!(literales_err("Err(format!(\n    \"a b\"))"), 1);
+    assert_eq!(literales_err("Err(\"a b\")"), 1);
+    assert_eq!(con_prosa("x.con(\"error\", \"texto fijo\")", ".con(", 1), 1);
+    assert_eq!(usos_de_externo("x.map_err(externo)"), 1);
+    assert_eq!(usos_de_externo("externo(e)"), 1);
+    // Cuentan 0.
+    assert_eq!(literales_err("Err(format!(\"sin-espacios\"))"), 0);
+    assert_eq!(
+        con_prosa("x.con(\"motivo\", \"sin-espacios\")", ".con(", 1),
+        0
+    );
+    assert_eq!(con_prosa("x.con(\"error\", e.to_string())", ".con(", 1), 0);
+    assert_eq!(usos_de_externo("use crate::plan_dato::externo;"), 0);
+    assert_eq!(
+        usos_de_externo("use crate::plan_dato::{self, externo, t};"),
+        0
+    );
+    assert_eq!(usos_de_externo("pub(crate) fn externo(e: u8) {}"), 0);
+    assert_eq!(usos_de_externo("Mensaje::externo(e)"), 0);
+}
diff --git a/crates/tc2/src/plan/operacion.rs b/crates/tc2/src/plan/operacion.rs
index 4e57610..093747e 100644
--- a/crates/tc2/src/plan/operacion.rs
+++ b/crates/tc2/src/plan/operacion.rs
@@ -753,9 +753,12 @@ mod tests {
     fn modo_de_la_ultima_fila_plan() {
         let mut c = Cuerpo::plantilla();
         assert_eq!(modo_congelado(&c), None);
+        // La ultima fila `plan` con un modo valido gana (MEN-1 de TASK-162,
+        // TASK-166): la primera es otra, y la ultima de todas no es valida.
         for (fase, modo) in [
-            ("plan", "automatico"),
+            ("plan", "manual"),
             ("start", "manual"),
+            ("plan", "automatico"),
             ("plan", "raro"),
         ] {
             c.anadir_transicion(&Transicion {
diff --git a/crates/tc2/src/seleccion/tabla.rs b/crates/tc2/src/seleccion/tabla.rs
index 7b1381c..220e8b5 100644
--- a/crates/tc2/src/seleccion/tabla.rs
+++ b/crates/tc2/src/seleccion/tabla.rs
@@ -432,5 +432,11 @@ mod tests {
         assert!(con("`siempre`", "`revisora-del-dominio`").is_err());
         assert!(con("`dominio-con-revisora`", "`revisora-del-dominio`").is_ok());
         assert!(con("`siempre`", "`revisoras-de-rutas+generica-si-sueltas`").is_err());
+        // MEN-1 de TASK-162 (TASK-166): un carril fuera de `Carril::TODOS` en
+        // `tabla-modelo` es error de lectura.
+        let e = modelo(&ADR.replace("| M01 | `errata` |", "| M01 | `otro` |"))
+            .err()
+            .unwrap_or_default();
+        assert!(e.contains("carril desconocido"), "{e}");
     }
 }
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-166/tarea.md                                                     |  47 ------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-166/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-166/planificacion/plan-final.md                 |   0
 tareas/02-en-curso/TASK-166/tarea.md                                                      | 159 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 159 insertions(+), 47 deletions(-)
````

## Tests del diff (3 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/actualizar_cli.rs" ":(literal)crates/tc2/tests/inyeccion.rs" ":(literal)crates/tc2/tests/tablero.rs"
````

````
crates/tc2/tests/actualizar_cli.rs | 60 ++++++++++++++++++++++++++++++++++++++++++++++--------------
 crates/tc2/tests/inyeccion.rs      | 12 ++++++++++--
 crates/tc2/tests/tablero.rs        | 22 ++++++++++++++++++++++
 3 files changed, 78 insertions(+), 16 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

