# Peticion de revision — TASK-064a (ronda 2)

- Tarea: TASK-064a — conversion a formato 2 y plan con hash de contenido (parte a de TASK-064)
- Rama revisada: feature/task-064-f9-2-taskctl-actualizar
- Rama base: develop
- Commit revisado (HEAD): 7e7d830002d4016018855d1d316f7d3b1e865997
- Fecha: 2026-12-10
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-064a (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde afbe8be2c8c25b6382539569efe28fb5e2f39e43 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (9 hallazgo(s)))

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

- tareas/03-en-revision/TASK-064a/tarea.md
- tareas/03-en-revision/TASK-064a/planificacion/
- crates/tc2/src/importar/fichero.rs
- crates/tc2/src/migrar.rs
- crates/tc2/src/migrar/formato2.rs
- crates/tc2/tests/actualizar_proyecto.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 3 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/migrar/formato2.rs:49 | informe-revision-1-rust-wasm-reviewer.md |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/migrar/formato2.rs:67 | informe-revision-1-rust-wasm-reviewer.md |
| IMP-3 | IMPORTANTE | corregido | crates/tc2/src/migrar/formato2.rs:240 | informe-revision-1-rust-wasm-reviewer.md |

## Commits a revisar (git log afbe8be2c8c25b6382539569efe28fb5e2f39e43..HEAD)

````
7e7d8300 chore(TASK-064a): estado de los hallazgos de la ronda 1 y autorrevision
0fabe9a9 fix(TASK-064a): archivada sin motivo bloquea, sin_comillas compartida y correcciones de la ronda 1
536d5c31 chore(TASK-064a): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff afbe8be2c8c25b6382539569efe28fb5e2f39e43..HEAD)

````diff
diff --git a/crates/tc2/src/importar/fichero.rs b/crates/tc2/src/importar/fichero.rs
index 6e4e6458..38b72b8b 100644
--- a/crates/tc2/src/importar/fichero.rs
+++ b/crates/tc2/src/importar/fichero.rs
@@ -247,8 +247,8 @@ fn cabecera(lineas: &[&str]) -> Result<(Option<String>, Option<u32>, usize), Err
     Ok((nombre, sprint, fin + 1))
 }
 
-/// `"x"` o `'x'` → `x`.
-fn sin_comillas(v: &str) -> &str {
+/// `"x"` o `'x'` → `x` (tambien la config plana de la 0.16, [`crate::migrar::formato2`]).
+pub(crate) fn sin_comillas(v: &str) -> &str {
     for q in ['"', '\''] {
         if let Some(s) = v.strip_prefix(q).and_then(|s| s.strip_suffix(q)) {
             return s;
diff --git a/crates/tc2/src/migrar.rs b/crates/tc2/src/migrar.rs
index 12cd1f2f..aae96631 100644
--- a/crates/tc2/src/migrar.rs
+++ b/crates/tc2/src/migrar.rs
@@ -243,12 +243,29 @@ fn movimientos(vista: &Vista<'_>, plan: &mut Plan) -> Result<Vec<Accion>, Inform
             a = a.con("aviso", avisos.join(","));
         }
         // El hash del `tarea.md` que se escribira, al final (TASK-064a): el
-        // plan describe el contenido, no solo el movimiento.
+        // plan describe el contenido, no solo el movimiento. Solo si la 2.0
+        // lo lee; si no, bloquea (IMP-1 de la ronda 1): una archivada sin
+        // `## Descartada` no tiene motivo y el ADR dice «a pedir» (decision
+        // de Carlos: la persona lo escribe en la 0.16 antes de aplicar).
+        let mut bloquea = None;
         if let (Some(Ok(Documento::Formato1(v1, _))), Some(p)) = (&doc, &partes) {
+            let sin_motivo = estado == "descartada" && m.is_none();
             let nuevo = formato2::tarea(v1, p.cuerpo, estado, m);
-            a = a.con("hash", distribucion::sha256::hex(nuevo.as_bytes()));
+            if crate::tarea::leer(&nuevo).is_ok() {
+                a = a.con("hash", distribucion::sha256::hex(nuevo.as_bytes()));
+            } else if sin_motivo {
+                bloquea = Some("sin-motivo");
+            } else {
+                bloquea = Some("no-convertible");
+            }
         }
         acciones.push(a);
+        if let Some(motivo) = bloquea {
+            plan.precondiciones += 1;
+            acciones.push(
+                Accion::nueva(carpeta.clone(), "precondicion", "bloquea").con("motivo", motivo),
+            );
+        }
         if A_MEDIAS.contains(&estado) {
             plan.precondiciones += 1;
             acciones.push(
@@ -323,20 +340,26 @@ fn arbol_sucio(g: &Git, dir: &Path) -> Result<usize, Informe> {
     Ok(s.lines().filter(|l| !l.trim().is_empty()).count())
 }
 
+/// Un fichero declarado que no vale: `error motivo=<motivo>` con `texto`
+/// y el error (MEN-3 de rust-wasm y MEN-2 de code-quality, ronda 1).
+fn declarado_invalido(
+    motivo: &str,
+    texto: &'static crate::i18n::Texto,
+    error: crate::i18n::Mensaje,
+) -> Informe {
+    Informe::nuevo(NOMBRE, Resultado::Error)
+        .con("motivo", motivo)
+        .diagnostico(crate::i18n::Mensaje::nuevo(texto).con_mensaje("error", error))
+}
+
 /// La config declarada que no vale: `error motivo=config`.
 fn config_invalida(error: crate::i18n::Mensaje) -> Informe {
-    Informe::nuevo(NOMBRE, Resultado::Error)
-        .con("motivo", "config")
-        .diagnostico(crate::i18n::Mensaje::nuevo(&txt::CONFIG_INVALIDA).con_mensaje("error", error))
+    declarado_invalido("config", &txt::CONFIG_INVALIDA, error)
 }
 
 /// Un inventario que no vale: `error motivo=inventario`.
 fn inventario_invalido(error: crate::i18n::Mensaje) -> Informe {
-    Informe::nuevo(NOMBRE, Resultado::Error)
-        .con("motivo", "inventario")
-        .diagnostico(
-            crate::i18n::Mensaje::nuevo(&txt::INVENTARIO_INVALIDO).con_mensaje("error", error),
-        )
+    declarado_invalido("inventario", &txt::INVENTARIO_INVALIDO, error)
 }
 
 /// Los bloques de adopcion (TASK-063b): uso, hecho a mano y lo que nombra
diff --git a/crates/tc2/src/migrar/formato2.rs b/crates/tc2/src/migrar/formato2.rs
index 901e0b3b..ec611e5c 100644
--- a/crates/tc2/src/migrar/formato2.rs
+++ b/crates/tc2/src/migrar/formato2.rs
@@ -10,6 +10,7 @@ use serde_json::{Map, Value};
 use crate::config::CLAVES_016;
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::actualizar as txt;
+use crate::importar::fichero::sin_comillas;
 use crate::tarea::{Cuerpo, Tarea, TareaV1};
 
 /// Claves de la config de la 0.16 que cambian de nombre, con su ruta en la
@@ -51,37 +52,40 @@ pub fn tarea(v1: &TareaV1, cuerpo: &str, estado: &str, motivo: Option<String>) -
 }
 
 /// Las claves de primer nivel de la config plana de la 0.16 con su valor
-/// como lo lee la 0.16: sin espacios en los extremos y sin las comillas que
-/// lo rodean, sin escapes (un `\v` de una ruta de Windows sigue siendo dos
-/// caracteres, ADR F1-11 PoC B). `formato` lo pone la conversion.
-pub fn plana_016(texto: &str) -> Vec<(String, String)> {
+/// como lo lee la 0.16, ya con su tipo ([`escalar`]). Un valor entre
+/// comillas es siempre texto, sin las comillas y sin escapes (un `\v` de una
+/// ruta de Windows sigue siendo dos caracteres, ADR F1-11 PoC B); en uno sin
+/// comillas, un ` #` empieza un comentario (MEN-1 de rust-wasm, ronda 1).
+/// `formato` lo pone la conversion.
+pub fn plana_016(texto: &str) -> Vec<(String, Value)> {
     texto
         .lines()
         .filter(|l| !l.starts_with([' ', '\t', '#', '-']))
         .filter_map(|l| l.split_once(':'))
-        .map(|(k, v)| (k.trim().to_owned(), sin_comillas(v.trim()).to_owned()))
+        .map(|(k, v)| (k.trim().to_owned(), valor_016(v.trim())))
         .filter(|(k, _)| !k.is_empty() && k != "formato")
         .collect()
 }
 
-fn sin_comillas(v: &str) -> &str {
-    for c in ['"', '\''] {
-        if let Some(x) = v.strip_prefix(c).and_then(|x| x.strip_suffix(c)) {
-            return x;
-        }
+fn valor_016(v: &str) -> Value {
+    let sin = sin_comillas(v);
+    if sin.len() != v.len() {
+        return Value::String(sin.to_owned());
     }
-    v
+    escalar(v.split_once(" #").map_or(v, |(x, _)| x).trim_end())
 }
 
-/// Un valor de la 0.16 con su tipo: entero, booleano, nada o texto.
+/// Un valor sin comillas de la 0.16 con su tipo: entero (sin ceros a la
+/// izquierda), booleano, nada o texto.
 fn escalar(v: &str) -> Value {
     match v {
         "" | "null" => Value::Null,
         "true" => Value::Bool(true),
         "false" => Value::Bool(false),
-        _ => v
-            .parse::<u64>()
-            .map_or_else(|_| Value::String(v.to_owned()), Value::from),
+        _ => match v.parse::<u64>() {
+            Ok(n) if n.to_string() == v => Value::from(n),
+            _ => Value::String(v.to_owned()),
+        },
     }
 }
 
@@ -91,7 +95,8 @@ fn escalar(v: &str) -> Value {
 /// pasan. Empieza por `---` y `formato: 2` (D2a) y tiene que valer para
 /// [`crate::config::leer`]; si no, el error dice la clave.
 pub fn config(texto_016: &str, declarada: &str) -> Result<String, Mensaje> {
-    let leida: Value = serde_saphyr::from_str(declarada)
+    // La politica YAML comun (MEN-2 de rust-wasm, ronda 1).
+    let leida: Value = serde_saphyr::from_str_with_options(declarada, crate::yaml::opciones())
         .map_err(|e| Mensaje::nuevo(&txt::CONFIG_YAML).con("error", e.to_string()))?;
     let mut m = match leida {
         Value::Object(m) => m,
@@ -99,8 +104,7 @@ pub fn config(texto_016: &str, declarada: &str) -> Result<String, Mensaje> {
         _ => return Err(Mensaje::nuevo(&txt::CONFIG_NO_MAPA)),
     };
     m.remove("formato");
-    for (k, crudo) in plana_016(texto_016) {
-        let valor = escalar(&crudo);
+    for (k, valor) in plana_016(texto_016) {
         match destino(&k) {
             Destino::Renombrar(ruta) => poner_si_falta(&mut m, ruta, valor),
             Destino::Retirar => {}
@@ -234,15 +238,27 @@ mod tests {
             vec![
                 (
                     "comando_verificacion".to_owned(),
-                    "scripts\\verificar.bat".to_owned()
+                    Value::from("scripts\\verificar.bat")
                 ),
-                ("modo_flujo".to_owned(), "manual".to_owned()),
-                ("tope_rondas".to_owned(), "3".to_owned()),
+                ("modo_flujo".to_owned(), Value::from("manual")),
+                ("tope_rondas".to_owned(), Value::from(3u64)),
             ]
         );
         assert_eq!(escalar("3"), Value::from(3u64));
         assert_eq!(escalar("true"), Value::Bool(true));
         assert_eq!(escalar("null"), Value::Null);
+        // MEN-1 de rust-wasm, ronda 1: entre comillas es texto; ` #` sin
+        // comillas es un comentario; un cero a la izquierda no es numero.
+        assert_eq!(
+            plana_016("a: \"true\"\nb: '123'\nc: manual # nota\nd: 0123\ne: x#y\n"),
+            vec![
+                ("a".to_owned(), Value::from("true")),
+                ("b".to_owned(), Value::from("123")),
+                ("c".to_owned(), Value::from("manual")),
+                ("d".to_owned(), Value::from("0123")),
+                ("e".to_owned(), Value::from("x#y")),
+            ]
+        );
     }
 
     /// C1 y C2 de TASK-064a: la tarea convertida se lee como formato 2 con
@@ -251,7 +267,7 @@ mod tests {
     fn tarea_016_a_formato_2() {
         let cuerpo = "## Objetivo\r\n\r\nUno.\r\n\n## Descartada (2026-11-02)\n\n  espacios  \n";
         let texto = format!(
-            "---\nid: TASK-009\ntitulo: \"Nueve\"\ntipo: fix\nsprint: 3\netiquetas: [a, b]\ncomplejidad: alta\nmodelo_sugerido: opus\nestado: planificada\nplan_aprobado: true\nrama: fix/task-009-nueve\nasignado_a: ana\nagente_revisor: rust-wasm-reviewer\nskills_recomendados: [s1]\nregla_seleccion_skill: llm\nultimo_commit_revisado: abc1234\nrevision_codex: true\ntokens_diseno: 10\ntokens_implementacion: 20\ntokens_revision: null\ncreado: 2026-11-01\nactualizado: 2026-11-05\ndependencias: [TASK-001, TASK-002]\nextra: [1, 2]\n---\n{cuerpo}"
+            "---\nid: TASK-009\ntitulo: \"Nueve\"\ntipo: fix\nsprint: 3\netiquetas: [a, b]\ncomplejidad: alta\nmodelo_sugerido: opus\nestado: planificada\nplan_aprobado: true\nrama: fix/task-009-nueve\nasignado_a: ana\nagente_revisor: rust-wasm-reviewer\nskills_recomendados: [s1]\nregla_seleccion_skill: llm\nultimo_commit_revisado: abc1234\nrevision_codex: true\ntokens_diseno: 10\ntokens_implementacion: 20\ntokens_revision: 30\ncreado: 2026-11-01\nactualizado: 2026-11-05\ndependencias: [TASK-001, TASK-002]\nextra: [1, 2]\n---\n{cuerpo}"
         );
         let leida = crate::tarea::leer(&texto);
         assert!(
@@ -284,6 +300,8 @@ mod tests {
         );
         assert_eq!(t.complejidad.as_deref(), Some("alta"));
         assert!(t.plan_aprobado);
+        // IMP-3 de rust-wasm, ronda 1: `asignado_a` pasa tal cual.
+        assert!(t.asignado_a.is_some() && t.asignado_a == v1.asignado_a);
         assert_eq!(t.rama.as_deref(), Some("fix/task-009-nueve"));
         let i = &t.roles.implementacion;
         assert_eq!(
@@ -297,7 +315,7 @@ mod tests {
         assert_eq!((t.carril.as_deref(), t.estimacion()), (None, None));
         assert_eq!(
             (t.tokens_diseno, t.tokens_implementacion, t.tokens_revision),
-            (Some(10), Some(20), None)
+            (Some(10), Some(20), Some(30))
         );
         assert_eq!(
             (t.creado.as_str(), t.actualizado.as_str()),
@@ -305,9 +323,10 @@ mod tests {
         );
         assert_eq!(t.claves_desconocidas().len(), 1);
         assert_eq!(t.claves_desconocidas()[0].0, "extra");
-        // Una archivada sin `## Descartada`: `motivo: null`.
+        // Una archivada sin `## Descartada` da `motivo: null`, que la 2.0 no
+        // lee: por eso el plan la bloquea (IMP-1 de rust-wasm, ronda 1).
         let sin = tarea(&v1, cuerpo, "descartada", None);
-        assert!(sin.contains("\nmotivo: null\n"), "{sin}");
+        assert!(crate::tarea::leer(&sin).is_err(), "{sin}");
     }
 
     const DECLARADA: &str = "verificacion:\n  shell: 'bash'\n  perfiles:\n    completa:\n      runner: {github: 'linux'}\n";
@@ -346,6 +365,8 @@ mod tests {
         };
         assert!(error("", "a: [").starts_with("no es un mapa YAML"));
         assert!(error("", "- a\n").starts_with("tiene que ser un mapa YAML"));
+        // MEN-2 de rust-wasm, ronda 1: la politica YAML comun rechaza alias.
+        assert!(error("", "x: &a manual\nmodo_flujo: *a\n").starts_with("no es un mapa YAML"));
         // Sin `shell`: la clave que falta.
         let e = error(
             "comando_verificacion: x\ntimeout_verificacion: 5\n",
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff afbe8be2c8c25b6382539569efe28fb5e2f39e43..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-064a/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-064a/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-064a/revision/informe-revision-1-code-quality-reviewer.md         |  51 ++++++
 tareas/03-en-revision/TASK-064a/revision/informe-revision-1-rust-wasm-reviewer.md            |  76 +++++++++
 tareas/03-en-revision/TASK-064a/revision/peticion-revision-1-code-quality-reviewer.md        | 128 +++++++++++++++
 tareas/03-en-revision/TASK-064a/revision/peticion-revision-1-rust-wasm-reviewer.md           | 881 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-064a/tarea.md                                    |  13 +-
 7 files changed, 1146 insertions(+), 3 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff afbe8be2c8c25b6382539569efe28fb5e2f39e43..HEAD -- ":(literal)crates/tc2/tests/actualizar_proyecto.rs"
````

````
crates/tc2/tests/actualizar_proyecto.rs | 6 ++++--
 1 file changed, 4 insertions(+), 2 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `sin_comillas` (crates/tc2/src/importar/fichero.rs:251) ~ `sin_comillas` (crates/tc2/src/seleccion/tabla.rs:151), `sin_comillas` (xtask/src/workflows.rs:292)

