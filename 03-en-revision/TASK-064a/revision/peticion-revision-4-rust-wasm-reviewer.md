# Peticion de revision — TASK-064a (ronda 4)

- Tarea: TASK-064a — conversion a formato 2 y plan con hash de contenido (parte a de TASK-064)
- Rama revisada: feature/task-064-f9-2-taskctl-actualizar
- Rama base: develop
- Commit revisado (HEAD): 298db1a3d6ad83b34d79d21571a0f58f83492a80
- Fecha: 2026-12-11
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-064a (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 1fd984ebf0e165f0abeaf417f3b916c60f12877d (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (2 hallazgo(s)))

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
informe de esta ronda (informe-revision-4-rust-wasm-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-064a/tarea.md
- tareas/03-en-revision/TASK-064a/planificacion/
- crates/tc2/src/migrar/formato2.rs

## Hallazgos de la ronda 3 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| NUEVO-1 | IMPORTANTE | corregido | crates/tc2/src/migrar/formato2.rs:70 | informe-revision-3-rust-wasm-reviewer.md |
| NUEVO-2 | IMPORTANTE | corregido | crates/tc2/src/migrar/formato2.rs:69 | informe-revision-3-rust-wasm-reviewer.md |

## Commits a revisar (git log 1fd984ebf0e165f0abeaf417f3b916c60f12877d..HEAD)

````
298db1a3 chore(TASK-064a): estado de NUEVO-2, autorrevision y ronda extra 4 decidida por Carlos
677b3dd0 fix(TASK-064a): la config plana se lee con las reglas del lector de la 0.16 (NUEVO-2 de la ronda 3)
84794831 chore(TASK-064a): peticion de revision ronda 3
````

## Diff desde la ronda anterior (git diff 1fd984ebf0e165f0abeaf417f3b916c60f12877d..HEAD)

````diff
diff --git a/crates/tc2/src/migrar/formato2.rs b/crates/tc2/src/migrar/formato2.rs
index 916c0803..acfbd31f 100644
--- a/crates/tc2/src/migrar/formato2.rs
+++ b/crates/tc2/src/migrar/formato2.rs
@@ -51,11 +51,7 @@ pub fn tarea(v1: &TareaV1, cuerpo: &str, estado: &str, motivo: Option<String>) -
 }
 
 /// Las claves de primer nivel de la config plana de la 0.16 con su valor
-/// como lo lee la 0.16, ya con su tipo ([`escalar`]). Un valor entre
-/// comillas es siempre texto, sin las comillas y sin escapes (un `\v` de una
-/// ruta de Windows sigue siendo dos caracteres, ADR F1-11 PoC B); en uno sin
-/// comillas, un ` #` empieza un comentario (MEN-1 de rust-wasm, ronda 1).
-/// `formato` lo pone la conversion.
+/// como lo lee la 0.16 ([`valor_016`]). `formato` lo pone la conversion.
 pub fn plana_016(texto: &str) -> Vec<(String, Value)> {
     texto
         .lines()
@@ -66,34 +62,94 @@ pub fn plana_016(texto: &str) -> Vec<(String, Value)> {
         .collect()
 }
 
+/// Un valor de la config plana con las reglas del lector de la 0.16, el
+/// unico que comparten su `config.js` y su frontmatter
+/// (`parseBloqueClaveValor` de `core/frontmatter.js`): NUEVO-2 de la
+/// ronda 3 pide copiarlas en vez de inventar otras.
+/// - Un valor que empieza por `"` llega hasta la `"` de cierre que no va
+///   tras `\` y lo de detras se descarta; sin comillas, ` #` empieza un
+///   comentario (`stripInlineComment`).
+/// - Vacio, `null` o `~` es nada; `true` y `false`, booleano; `-?\d+`,
+///   entero (`0123` es 123); `[a, b]`, lista; lo demas, texto, sin las
+///   comillas dobles de los extremos y con `\"` como `"`
+///   (`parseScalarOrArray`, `unquote`). Las simples se quedan en el valor
+///   (ADR F1-12 decision 2) y no hay mas escapes: un `\v` de una ruta de
+///   Windows son dos caracteres (ADR F1-11 PoC B).
 fn valor_016(v: &str) -> Value {
-    // Entre comillas, hasta la que cierra (sin escapes); detras solo puede
-    // haber un comentario (NUEVO-1 de la ronda 2).
-    if let Some(q) = v.chars().next().filter(|c| *c == '"' || *c == '\'')
-        && let Some(fin) = v[1..].find(q)
-    {
-        let resto = v[1 + fin + 1..].trim_start();
-        if resto.is_empty() || resto.starts_with('#') {
-            return Value::String(v[1..1 + fin].to_owned());
-        }
-    }
-    escalar(v.split_once(" #").map_or(v, |(x, _)| x).trim_end())
-}
-
-/// Un valor sin comillas de la 0.16 con su tipo: entero (sin ceros a la
-/// izquierda), booleano, nada o texto.
-fn escalar(v: &str) -> Value {
+    let v = sin_comentario(v);
     match v {
-        "" | "null" => Value::Null,
+        "" | "null" | "~" => Value::Null,
         "true" => Value::Bool(true),
         "false" => Value::Bool(false),
-        _ => match v.parse::<u64>() {
-            Ok(n) if n.to_string() == v => Value::from(n),
-            _ => Value::String(v.to_owned()),
+        _ if v.starts_with('[') && v.ends_with(']') && v.len() >= 2 => {
+            let dentro = v[1..v.len() - 1].trim();
+            if dentro.is_empty() {
+                return Value::Array(Vec::new());
+            }
+            Value::Array(
+                por_comas(dentro)
+                    .into_iter()
+                    .map(|x| Value::String(sin_dobles(x.trim())))
+                    .collect(),
+            )
+        }
+        _ => match entero(v) {
+            Some(n) => Value::from(n),
+            None => Value::String(sin_dobles(v)),
         },
     }
 }
 
+/// `stripInlineComment` de la 0.16.
+fn sin_comentario(v: &str) -> &str {
+    if v.starts_with('"') {
+        return match cierre(v) {
+            Some(i) => &v[..=i],
+            None => v,
+        };
+    }
+    v.split_once(" #").map_or(v, |(x, _)| x.trim())
+}
+
+/// La `"` de cierre de `v` (que empieza por `"`) que no va tras `\`.
+fn cierre(v: &str) -> Option<usize> {
+    let b = v.as_bytes();
+    (1..b.len()).find(|&j| b[j] == b'"' && b[j - 1] != b'\\')
+}
+
+/// `-?\d+` como entero.
+fn entero(v: &str) -> Option<i64> {
+    let digitos = v.strip_prefix('-').unwrap_or(v);
+    if digitos.is_empty() || !digitos.bytes().all(|c| c.is_ascii_digit()) {
+        return None;
+    }
+    v.parse().ok()
+}
+
+/// `unquote` de la 0.16: sin las `"` de los extremos y `\"` como `"`.
+fn sin_dobles(v: &str) -> String {
+    match v.strip_prefix('"').and_then(|x| x.strip_suffix('"')) {
+        Some(x) if v.len() >= 2 => x.replace("\\\"", "\""),
+        _ => v.to_owned(),
+    }
+}
+
+/// `splitTopLevelCommas` de la 0.16: comas fuera de `"`.
+fn por_comas(v: &str) -> Vec<&str> {
+    let b = v.as_bytes();
+    let (mut partes, mut desde, mut dentro) = (Vec::new(), 0, false);
+    for (i, &c) in b.iter().enumerate() {
+        if c == b'"' && (i == 0 || b[i - 1] != b'\\') {
+            dentro = !dentro;
+        } else if c == b',' && !dentro {
+            partes.push(&v[desde..i]);
+            desde = i + 1;
+        }
+    }
+    partes.push(&v[desde..]);
+    partes
+}
+
 /// La config de la 2.0: `declarada` (lo que el proyecto declara, un mapa
 /// YAML) con los valores de la 0.16 (`texto_016`) que no declara: las
 /// renombradas en su ruta y las conservadas tal cual; las retiradas no
@@ -236,44 +292,60 @@ mod tests {
     }
 
     #[test]
-    fn plana_016_quita_comillas_sin_escapes() {
-        let t = "# c\ncomando_verificacion: \"scripts\\verificar.bat\"\n  sangrada: x\nmodo_flujo: 'manual'\nformato: 1\ntope_rondas: 3\n";
+    fn plana_016_lee_como_la_016() {
+        let s = |x: &str| Value::from(x);
+        let t = "# c\ncomando_verificacion: \"scripts\\verificar.bat\"\n  sangrada: x\nmodo_flujo: manual\nformato: 1\ntope_rondas: 3\n";
         assert_eq!(
             plana_016(t),
             vec![
                 (
                     "comando_verificacion".to_owned(),
-                    Value::from("scripts\\verificar.bat")
+                    s("scripts\\verificar.bat")
                 ),
-                ("modo_flujo".to_owned(), Value::from("manual")),
-                ("tope_rondas".to_owned(), Value::from(3u64)),
+                ("modo_flujo".to_owned(), s("manual")),
+                ("tope_rondas".to_owned(), Value::from(3)),
             ]
         );
-        assert_eq!(escalar("3"), Value::from(3u64));
-        assert_eq!(escalar("true"), Value::Bool(true));
-        assert_eq!(escalar("null"), Value::Null);
-        // MEN-1 de rust-wasm, ronda 1: entre comillas es texto; ` #` sin
-        // comillas es un comentario; un cero a la izquierda no es numero.
+        let valores =
+            |t: &str| -> Vec<Value> { plana_016(t).into_iter().map(|(_, v)| v).collect() };
+        // Tipos (MEN-1 de la ronda 1): entre comillas es texto.
         assert_eq!(
-            plana_016("a: \"true\"\nb: '123'\nc: manual # nota\nd: 0123\ne: x#y\n"),
+            valores("a: \"true\"\nb: \"123\"\nc: 0123\nd: -4\ne: ~\nf: null\ng:\nh: false\n"),
             vec![
-                ("a".to_owned(), Value::from("true")),
-                ("b".to_owned(), Value::from("123")),
-                ("c".to_owned(), Value::from("manual")),
-                ("d".to_owned(), Value::from("0123")),
-                ("e".to_owned(), Value::from("x#y")),
+                s("true"),
+                s("123"),
+                Value::from(123),
+                Value::from(-4),
+                Value::Null,
+                Value::Null,
+                Value::Null,
+                Value::Bool(false)
             ]
         );
-        // NUEVO-1 de la ronda 2: comillas con un comentario detras.
+        // Comentarios: tras la comilla de cierre o tras ` #` sin comillas
+        // (NUEVO-1 de la ronda 2); `x#y` no lo es.
+        assert_eq!(
+            valores("a: \"x\" # nota\nb: \"3\"#d\nc: manual # nota\nd: x#y\ne: \"a # b\" # c\n"),
+            vec![s("x"), s("3"), s("manual"), s("x#y"), s("a # b")]
+        );
+        // Comillas dobles dentro (NUEVO-2 de la ronda 3): `\"` cierra solo
+        // si no va escapada y luego es `"`; las simples se quedan.
         assert_eq!(
-            plana_016("a: \"x\" # nota\nb: 'y' #c\nc: \"3\"#d\nd: \"a\" b\n"),
+            valores(
+                "a: \"cmd /c \\\"scripts\\verificar.bat\\\"\"\nb: \"cargo test -- \\\"a b\\\"\" # n\nc: 'y'\nd: \"sin cierre\n"
+            ),
             vec![
-                ("a".to_owned(), Value::from("x")),
-                ("b".to_owned(), Value::from("y")),
-                ("c".to_owned(), Value::from("3")),
-                ("d".to_owned(), Value::from("\"a\" b")),
+                s("cmd /c \"scripts\\verificar.bat\""),
+                s("cargo test -- \"a b\""),
+                s("'y'"),
+                s("\"sin cierre")
             ]
         );
+        // Listas en flujo, con comas dentro de comillas.
+        assert_eq!(
+            valores("a: [x, \"y, z\"]\nb: []\n"),
+            vec![Value::from(vec!["x", "y, z"]), Value::Array(Vec::new())]
+        );
     }
 
     /// C1 y C2 de TASK-064a: la tarea convertida se lee como formato 2 con
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 1fd984ebf0e165f0abeaf417f3b916c60f12877d..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/03-en-revision/TASK-064a/revision/informe-revision-3-rust-wasm-reviewer.md  |  56 ++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-064a/revision/peticion-revision-3-rust-wasm-reviewer.md | 172 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-064a/tarea.md                                           |  13 ++++++---
 3 files changed, 237 insertions(+), 4 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `cierre` (crates/tc2/src/migrar/formato2.rs:115) ~ `Cierre` (crates/tc2/src/confianza/cierre.rs:219), `Cierre` (crates/tc2/src/hallazgos/mod.rs:417), `cierra` (crates/tc2/src/tarea/cuerpo.rs:93)
- `entero` (crates/tc2/src/migrar/formato2.rs:121) ~ `entero` (crates/tc2/src/config/claves.rs:203)

