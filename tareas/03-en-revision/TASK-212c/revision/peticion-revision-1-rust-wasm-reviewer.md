# Peticion de revision — TASK-212c (ronda 1)

- Tarea: TASK-212c — informe (120 min) (parte c de TASK-212)
- Rama revisada: feature/task-212-actualizar-conserva-todo-y-demuestra-que
- Rama base: develop
- Commit revisado (HEAD): 833379de5911dbcbf16d530e1bb4a3e20af79ef9
- Fecha: 2026-12-18
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-212c (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-212c/tarea.md
- tareas/03-en-revision/TASK-212c/planificacion/
- crates/tc2/src/git/estado.rs
- crates/tc2/src/i18n/catalogo/actualizar.rs
- crates/tc2/src/migrar.rs
- crates/tc2/src/migrar/historia.rs
- crates/tc2/src/migrar/informe.rs
- crates/tc2/src/migrar/legado.rs
- crates/tc2/src/tarea/mod.rs
- crates/tc2/src/tarea/modelo.rs
- crates/tc2/tests/actualizar_proyecto.rs

## Commits a revisar (git log develop..HEAD)

````
833379de docs(TASK-212c): resultado y autorrevision
22e306fd refactor(TASK-212c): el informe nombra el destino de tareas/ con historia::aplanar
d82ad6e3 test(TASK-212c): informe en verde, perdidas retocando la rama de estado y parada
1f8e725a feat(TASK-212c): actualizar --informe --desde compara origen y rama de estado
c3216b4e feat(TASK-212c): en_tarea_2 da el destino de cada clave de la 0.16
7f9654c1 feat(TASK-212c): leer_objetos lee blobs en bytes con un solo cat-file
5de52042 chore(TASK-212c): tarea en curso
114a1ec6 merge(TASK-212c): develop en feature/task-212-actualizar-conserva-todo-y-demuestra-que para seguir con la parte
````

## Diff de tu dominio (9 fichero(s) de 11; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/git/estado.rs b/crates/tc2/src/git/estado.rs
index 0bef35fd..5ccc64a3 100644
--- a/crates/tc2/src/git/estado.rs
+++ b/crates/tc2/src/git/estado.rs
@@ -184,19 +184,15 @@ pub(crate) fn leer_blobs(
         rutas.iter().partition(|r| !r.contains(['\n', '\r']));
     let mut leidos: std::collections::HashMap<&str, Option<String>> =
         std::collections::HashMap::new();
-    if !en_lote.is_empty() {
-        let entrada: String = en_lote.iter().map(|r| format!("{commit}:{r}\n")).collect();
-        let sub = Subcomando::CatFile;
-        let s = exigida(
-            op,
-            sub,
-            git.ejecutar_con_entrada(dir, sub, &["--batch"], entrada.as_bytes()),
-        )?;
-        let contenidos = partir_batch(&s.stdout, en_lote.len()).ok_or_else(|| {
-            Informe::nuevo(op, Resultado::Error).diagnostico(&txt::CAT_FILE_INCOMPLETO)
-        })?;
-        leidos.extend(en_lote.iter().copied().zip(contenidos));
-    }
+    let nombres: Vec<String> = en_lote.iter().map(|r| format!("{commit}:{r}")).collect();
+    let contenidos = leer_objetos(git, dir, op, &nombres)?;
+    leidos.extend(
+        en_lote.iter().copied().zip(
+            contenidos
+                .into_iter()
+                .map(|c| c.map(|b| String::from_utf8_lossy(&b).into_owned())),
+        ),
+    );
     for r in sueltas {
         leidos.insert(r, Some(leer_blob(git, dir, op, commit, r)?));
     }
@@ -206,11 +202,54 @@ pub(crate) fn leer_blobs(
         .collect())
 }
 
+/// Los bytes de los blobs que nombran `nombres` (`<commit>:<ruta>` o un
+/// objeto), tal cual y en el mismo orden, con un solo `git cat-file
+/// --batch`; `None` si no existe o no es un blob. La lectura que comparten
+/// [`leer_blobs`] (texto) y el informe de `tc2 actualizar`, que compara
+/// bytes que pueden no ser UTF-8 (TASK-212c). Un nombre con salto de linea
+/// no cabe en la lista de stdin: da `None`. Sin nombres no lanza nada.
+pub(crate) fn leer_objetos(
+    git: &Git,
+    dir: &Path,
+    op: &str,
+    nombres: &[String],
+) -> Paso<Vec<Option<Vec<u8>>>> {
+    let cabe = |r: &String| !r.contains(['\n', '\r']);
+    let entrada: String = nombres
+        .iter()
+        .filter(|r| cabe(r))
+        .map(|r| format!("{r}\n"))
+        .collect();
+    if entrada.is_empty() {
+        return Ok(vec![None; nombres.len()]);
+    }
+    let sub = Subcomando::CatFile;
+    let s = exigida(
+        op,
+        sub,
+        git.ejecutar_con_entrada(dir, sub, &["--batch"], entrada.as_bytes()),
+    )?;
+    let n = nombres.iter().filter(|r| cabe(r)).count();
+    let mut leidos = partir_batch(&s.stdout, n)
+        .ok_or_else(|| Informe::nuevo(op, Resultado::Error).diagnostico(&txt::CAT_FILE_INCOMPLETO))?
+        .into_iter();
+    Ok(nombres
+        .iter()
+        .map(|r| {
+            if cabe(r) {
+                leidos.next().flatten()
+            } else {
+                None
+            }
+        })
+        .collect())
+}
+
 /// Parte la salida de `cat-file --batch` en `n` objetos: por cada uno,
 /// `<sha> <tipo> <bytes>\n<contenido>\n`, o `<nombre> missing\n` (o
 /// `ambiguous`, o `<sha> submodule` en un gitlink). Solo los
-/// `blob` dan contenido. `None` si la salida no tiene esa forma.
-fn partir_batch(salida: &[u8], n: usize) -> Option<Vec<Option<String>>> {
+/// `blob` dan contenido, en bytes. `None` si la salida no tiene esa forma.
+fn partir_batch(salida: &[u8], n: usize) -> Option<Vec<Option<Vec<u8>>>> {
     let mut v = Vec::with_capacity(n);
     let mut resto = salida;
     for _ in 0..n {
@@ -232,7 +271,7 @@ fn partir_batch(salida: &[u8], n: usize) -> Option<Vec<Option<String>>> {
             return None;
         }
         resto = resto.get(bytes + 1..)?;
-        v.push((tipo == "blob").then(|| String::from_utf8_lossy(contenido).into_owned()));
+        v.push((tipo == "blob").then(|| contenido.to_vec()));
     }
     resto.is_empty().then_some(v)
 }
@@ -655,17 +694,17 @@ mod tests {
         let s = b"abc blob 5\nhola\n\nx:no missing\ndef tree 3\nabc\nghi blob 0\n\n";
         assert_eq!(
             partir_batch(s, 4),
-            Some(vec![
-                Some("hola\n".to_owned()),
-                None,
-                None,
-                Some(String::new())
-            ])
+            Some(vec![Some(b"hola\n".to_vec()), None, None, Some(Vec::new())])
         );
         // Un gitlink: sin contenido y sin tamano (IMP-3 de TASK-186).
         assert_eq!(
             partir_batch(b"abc submodule\nghi blob 1\nx\n", 2),
-            Some(vec![None, Some("x".to_owned())])
+            Some(vec![None, Some(b"x".to_vec())])
+        );
+        // TASK-212c: los bytes tal cual, tambien los que no son UTF-8.
+        assert_eq!(
+            partir_batch(b"abc blob 2\n\xF1\n\n", 1),
+            Some(vec![Some(vec![0xF1, b'\n'])])
         );
         // Bytes que no casan con el tamano, de mas o de menos: no se entiende.
         assert_eq!(partir_batch(b"abc blob 9\nhola\n", 1), None);
@@ -678,7 +717,7 @@ mod tests {
         let mut m = format!("abc blob {}\n", t.len()).into_bytes();
         m.extend_from_slice(t);
         m.push(b'\n');
-        assert_eq!(partir_batch(&m, 1), Some(vec![Some("a ñ".to_owned())]));
+        assert_eq!(partir_batch(&m, 1), Some(vec![Some(t.to_vec())]));
     }
 
     #[test]
diff --git a/crates/tc2/src/i18n/catalogo/actualizar.rs b/crates/tc2/src/i18n/catalogo/actualizar.rs
index afb6709a..142a2211 100644
--- a/crates/tc2/src/i18n/catalogo/actualizar.rs
+++ b/crates/tc2/src/i18n/catalogo/actualizar.rs
@@ -39,11 +39,26 @@ crate::i18n::textos! {
         en: "this tc2 speaks protocol {protocolo} and {rango} is required; it was installed by {gestor}: motivo=protocolo-incompatible arreglo=\"update tc2 with {gestor}\"",
     }
     USO_ACTUALIZAR {
-        es: "uso: actualizar --simular [--inventario <fichero>] [--config <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; --config da los valores de la config de la 2.0 que la 0.16 no tiene) | actualizar --plan <hash> [--inventario <fichero>] [--config <fichero>] [--json] (aplica el plan si sigue siendo el de --simular y nada lo bloquea, y publica sus ramas para abrir el PR) | actualizar --deshacer [--json] (tras el merge del PR de la migracion, deja su revert en actualizar/deshacer y la rama de estado congelada, las publica sin forzar ni borrar nada y pide el PR del revert) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
-        en: "usage: actualizar --simular [--inventario <file>] [--config <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; --config gives the 2.0 config values that 0.16 lacks) | actualizar --plan <hash> [--inventario <file>] [--config <file>] [--json] (applies the plan if it is still the one from --simular and nothing blocks it, and publishes its branches to open the PR) | actualizar --deshacer [--json] (after the merge of the migration PR, leaves its revert on actualizar/deshacer and the state branch frozen, publishes both without forcing or deleting anything and asks for the revert PR) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
+        es: "uso: actualizar --simular [--inventario <fichero>] [--config <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; --config da los valores de la config de la 2.0 que la 0.16 no tiene) | actualizar --plan <hash> [--inventario <fichero>] [--config <fichero>] [--json] (aplica el plan si sigue siendo el de --simular y nada lo bloquea, y publica sus ramas para abrir el PR) | actualizar --deshacer [--json] (tras el merge del PR de la migracion, deja su revert en actualizar/deshacer y la rama de estado congelada, las publica sin forzar ni borrar nada y pide el PR del revert) | actualizar --informe --desde <sha> [--json] (sin escribir nada, compara por tarea, campo y fichero el commit <sha> de la 0.16 con lo que su migracion escribio en la rama de estado; sale con perdidos=0 o con cada perdido) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
+        en: "usage: actualizar --simular [--inventario <file>] [--config <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; --config gives the 2.0 config values that 0.16 lacks) | actualizar --plan <hash> [--inventario <file>] [--config <file>] [--json] (applies the plan if it is still the one from --simular and nothing blocks it, and publishes its branches to open the PR) | actualizar --deshacer [--json] (after the merge of the migration PR, leaves its revert on actualizar/deshacer and the state branch frozen, publishes both without forcing or deleting anything and asks for the revert PR) | actualizar --informe --desde <sha> [--json] (without writing anything, compares task by task, field by field and file by file the 0.16 commit <sha> with what its migration wrote on the state branch; ends with perdidos=0 or with each lost item) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
     }
-    INVENTARIO_INVALIDO {
-        es: "el inventario de lo hecho a mano no vale: {error}",
+    DESDE_NO_ES_COMMIT {
+        es: "--desde {desde} no es un commit de este repo: da el de la 0.16 del que salio la migracion",
+        en: "--desde {desde} is not a commit of this repo: give the 0.16 one the migration came from",
+    }
+    INFORME_SIN_ORIGEN {
+        es: "{desde} no tiene tareas de la 0.16 ni .taskcode/config.yml: no hay nada que comparar; da el commit de la 0.16 del que salio la migracion",
+        en: "{desde} has neither 0.16 tasks nor .taskcode/config.yml: there is nothing to compare; give the 0.16 commit the migration came from",
+    }
+    INFORME_SIN_MIGRACION {
+        es: "{rama} no tiene la migracion de {desde} (ningun commit con su trailer Migrado-desde): migra con actualizar --plan o da el commit del que salio",
+        en: "{rama} does not have the migration of {desde} (no commit with its Migrado-desde trailer): migrate with actualizar --plan or give the commit it came from",
+    }
+    INFORME_PERDIDOS {
+        es: "la migracion no conserva {perdidos} datos del origen: los nombra perdido=",
+        en: "the migration does not keep {perdidos} items of the source: perdido= names them",
+    }
+    INVENTARIO_INVALIDO {        es: "el inventario de lo hecho a mano no vale: {error}",
         en: "the inventory of hand-made practices is not valid: {error}",
     }
     FICHERO_ILEGIBLE {
diff --git a/crates/tc2/src/migrar.rs b/crates/tc2/src/migrar.rs
index 03952cdf..d383ffbd 100644
--- a/crates/tc2/src/migrar.rs
+++ b/crates/tc2/src/migrar.rs
@@ -20,7 +20,9 @@
 //! se escribira y `formato`, el de la config de la 2.0 que sale de la de la
 //! 0.16 y de la que declara el proyecto con `--config` (`a-declarar` sin
 //! ella). El legado de ficheros (TASK-212b) da una accion por fichero que
-//! va a `legado/` de la rama de estado, con su `blob=` o su `hash=`.
+//! va a `legado/` de la rama de estado, con su `blob=` o su `hash=`. El
+//! informe de `--informe --desde <sha>` (TASK-212c), que compara el origen
+//! con lo escrito sin escribir nada, esta en [`informe`].
 //!
 //! La orden la despacha `actualizar` sin `--cli` (`--cli` es la
 //! autoactualizacion de F2-12, [`crate::actualizar_cli`]).
@@ -31,6 +33,7 @@ mod criterio;
 mod deshacer;
 pub mod formato2;
 pub mod historia;
+mod informe;
 pub mod legado;
 mod marcador;
 
@@ -641,6 +644,14 @@ fn config_invalida(error: crate::i18n::Mensaje) -> Informe {
     declarado_invalido("config", &txt::CONFIG_INVALIDA, error)
 }
 
+/// La config de la 0.16 que la 0.16 rechaza: `rechazada motivo=config-016`
+/// (la del plan y la del origen de `--informe`, TASK-212c).
+fn config_016(error: crate::i18n::Mensaje) -> Informe {
+    Informe::nuevo(NOMBRE, Resultado::Rechazada)
+        .con("motivo", "config-016")
+        .diagnostico(crate::i18n::Mensaje::nuevo(&txt::CONFIG_016).con_mensaje("error", error))
+}
+
 /// Un inventario que no vale: `error motivo=inventario`.
 fn inventario_invalido(error: crate::i18n::Mensaje) -> Informe {
     declarado_invalido("inventario", &txt::INVENTARIO_INVALIDO, error)
@@ -694,6 +705,17 @@ fn adopcion(
     Ok(acciones)
 }
 
+/// El texto de la config de `vista`, si la tiene: la que lee el plan y el
+/// origen de `--informe` (TASK-212c).
+fn texto_config(vista: &Vista<'_>) -> Result<Option<String>, Informe> {
+    Ok(vista
+        .leer_varios(&[CONFIG.to_owned()])
+        .map_err(error_de)?
+        .into_iter()
+        .next()
+        .flatten())
+}
+
 /// El plan de migracion del repo de `dir`, sin escribir nada. Con
 /// `inventario`, el bloque «hecho a mano» (F1-11).
 pub fn planificar(
@@ -724,12 +746,7 @@ fn planificar_sobre(
     declarada: Option<&str>,
 ) -> Result<Plan, Informe> {
     let vista = Vista::nueva(g, principal, Some(c.clone())).map_err(|i| i.renombrado(NOMBRE))?;
-    let texto_config = vista
-        .leer_varios(&[CONFIG.to_owned()])
-        .map_err(error_de)?
-        .into_iter()
-        .next()
-        .flatten();
+    let texto_config = texto_config(&vista)?;
     let mut plan = Plan {
         base: Some(c.clone()),
         ..Plan::default()
@@ -756,11 +773,8 @@ fn planificar_sobre(
     }
     // La 0.16 rechaza su config si una linea no vale (TASK-064b): migrarla
     // tal cual inventaria claves que la 0.16 nunca leyo.
-    let plana = formato2::plana_016(texto_config.as_deref().unwrap_or_default()).map_err(|e| {
-        Informe::nuevo(NOMBRE, Resultado::Rechazada)
-            .con("motivo", "config-016")
-            .diagnostico(crate::i18n::Mensaje::nuevo(&txt::CONFIG_016).con_mensaje("error", e))
-    })?;
+    let plana =
+        formato2::plana_016(texto_config.as_deref().unwrap_or_default()).map_err(config_016)?;
     let convertida = declarada
         .map(|d| formato2::config(texto_config.as_deref().unwrap_or_default(), d))
         .transpose()
@@ -811,20 +825,26 @@ fn precondiciones_del_arbol(
     Ok(())
 }
 
-/// Lo que pide la orden: simular, validar el plan de un hash o deshacer
-/// la migracion ya mergeada (TASK-200).
+/// Lo que pide la orden: simular, validar el plan de un hash, deshacer
+/// la migracion ya mergeada (TASK-200) o el informe de lo que conserva
+/// (TASK-212c).
 enum Modo {
     Simular,
     Plan(String),
     Deshacer,
+    Informe,
 }
 
-/// El modo y las rutas de `--inventario` y `--config`.
+/// El modo, las rutas de `--inventario` y `--config` y el commit de
+/// `--desde` (el de la 0.16 de la migracion; decision de Carlos en
+/// TASK-212c: en `Opciones` y no en el modo, porque TASK-212d lo usa tambien
+/// con `--plan`).
 #[derive(Default)]
 struct Opciones {
     modo: Option<Modo>,
     inventario: Option<PathBuf>,
     config: Option<PathBuf>,
+    desde: Option<String>,
 }
 
 /// Si `h` tiene la forma de un hash de plan: sha256 en hexadecimal.
@@ -832,10 +852,12 @@ fn es_hash(h: &str) -> bool {
     h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit())
 }
 
-/// Lee `--simular`, `--plan <hash>` o `--deshacer` (uno de los tres), y
-/// `--inventario <ruta>` y `--config <ruta>`, en cualquier orden y cada una
-/// una vez (sin `--json`). `--deshacer` va solo: no planifica, asi que
-/// `--inventario` y `--config` no le dicen nada (TASK-200).
+/// Lee `--simular`, `--plan <hash>`, `--deshacer` o `--informe` (uno de los
+/// cuatro), y `--inventario <ruta>`, `--config <ruta>` y `--desde <sha>`, en
+/// cualquier orden y cada una una vez (sin `--json`). `--deshacer` va solo:
+/// no planifica, asi que `--inventario` y `--config` no le dicen nada
+/// (TASK-200). `--informe` exige `--desde` y tampoco planifica; `--desde`
+/// solo va con `--informe` (TASK-212c).
 fn leer_opciones(args: &[String]) -> Result<Opciones, Informe> {
     let uso = || {
         Informe::nuevo(NOMBRE, Resultado::Uso)
@@ -861,6 +883,17 @@ fn leer_opciones(args: &[String]) -> Result<Opciones, Informe> {
                 o.modo = Some(Modo::Deshacer);
                 continue;
             }
+            "--informe" if o.modo.is_none() => {
+                o.modo = Some(Modo::Informe);
+                continue;
+            }
+            "--desde" if o.desde.is_none() => match resto.next() {
+                Some(d) if !d.is_empty() && !d.starts_with('-') => {
+                    o.desde = Some(d.clone());
+                    continue;
+                }
+                _ => return Err(uso()),
+            },
             "--plan" if o.modo.is_none() => match resto.next() {
                 Some(h) if es_hash(h) => {
                     o.modo = Some(Modo::Plan(h.to_ascii_lowercase()));
@@ -877,9 +910,13 @@ fn leer_opciones(args: &[String]) -> Result<Opciones, Informe> {
             _ => return Err(uso()),
         }
     }
+    let planifica = o.inventario.is_some() || o.config.is_some();
     match o.modo {
         None => Err(uso()),
-        Some(Modo::Deshacer) if o.inventario.is_some() || o.config.is_some() => Err(uso()),
+        Some(Modo::Deshacer) if planifica => Err(uso()),
+        Some(Modo::Informe) if planifica || o.desde.is_none() => Err(uso()),
+        Some(Modo::Informe) => Ok(o),
+        Some(_) if o.desde.is_some() => Err(uso()),
         Some(_) => Ok(o),
     }
 }
@@ -905,6 +942,10 @@ pub fn orden(args: &[String], g: &Git, dir: &Path, json: bool, idioma: Idioma) -
     if matches!(o.modo, Some(Modo::Deshacer)) {
         return deshacer::orden(g, dir).salida_en(json, idioma);
     }
+    // Solo lee: ni `preparar_aplicacion` (cerrojo, marcador) ni `planificar`.
+    if let (Some(Modo::Informe), Some(desde)) = (&o.modo, &o.desde) {
+        return informe::orden(g, dir, desde).salida_en(json, idioma);
+    }
     let (modo, plan, aplicacion) = match planificar_orden(g, dir, o) {
         Ok(r) => r,
         Err(i) => return i.salida_en(json, idioma),
@@ -1192,7 +1233,9 @@ mod tests {
     }
 
     /// C1 de TASK-200a: `--deshacer` va solo; con `--plan`, `--simular`,
-    /// `--config`, `--inventario` o repetido, `uso`.
+    /// `--config`, `--inventario` o repetido, `uso`. C1 de TASK-212c:
+    /// `--informe` va con `--desde <sha>` y nada mas que planifique o sea
+    /// otro modo; `--desde` sin `--informe`, sin valor o repetido, `uso`.
     #[test]
     fn deshacer_excluyente() {
         let args = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
@@ -1201,6 +1244,42 @@ mod tests {
             leer_opciones(&args(&["--deshacer"])).map(|o| o.modo),
             Ok(Some(Modo::Deshacer))
         ));
+        for buenas in [
+            ["--informe", "--desde", "abc1234"],
+            ["--desde", "abc1234", "--informe"],
+        ] {
+            assert!(
+                matches!(
+                    leer_opciones(&args(&buenas)).map(|o| (o.modo, o.desde)),
+                    Ok((Some(Modo::Informe), Some(d))) if d == "abc1234"
+                ),
+                "{buenas:?}"
+            );
+        }
+        for malas in [
+            vec!["--informe"],
+            vec!["--informe", "--desde"],
+            vec!["--informe", "--desde", "--simular"],
+            vec!["--informe", "--desde", "a", "--desde", "b"],
+            vec!["--informe", "--desde", "a", "--plan", hash.as_str()],
+            vec!["--plan", hash.as_str(), "--informe", "--desde", "a"],
+            vec!["--informe", "--desde", "a", "--simular"],
+            vec!["--informe", "--desde", "a", "--deshacer"],
+            vec!["--deshacer", "--informe", "--desde", "a"],
+            vec!["--informe", "--desde", "a", "--config", "c.yml"],
+            vec!["--informe", "--desde", "a", "--inventario", "i.yml"],
+            vec!["--informe", "--informe", "--desde", "a"],
+            vec!["--simular", "--desde", "a"],
+            vec!["--plan", hash.as_str(), "--desde", "a"],
+            vec!["--deshacer", "--desde", "a"],
+        ] {
+            let i = leer_opciones(&args(&malas)).err();
+            assert_eq!(
+                i.as_ref().map(|i| (i.resultado, i.valor("motivo"))),
+                Some((Resultado::Uso, Some("argumentos"))),
+                "{malas:?}"
+            );
+        }
         for malas in [
             vec!["--deshacer", "--plan", hash.as_str()],
             vec!["--plan", hash.as_str(), "--deshacer"],
diff --git a/crates/tc2/src/migrar/historia.rs b/crates/tc2/src/migrar/historia.rs
index ad2464eb..fd6cf28b 100644
--- a/crates/tc2/src/migrar/historia.rs
+++ b/crates/tc2/src/migrar/historia.rs
@@ -44,11 +44,11 @@ pub struct Historia {
 
 /// Una tarea del plan: su carpeta bajo `tareas/`, su destino, su estado y
 /// el hash del `tarea.md` de formato 2.
-struct Movimiento<'a> {
-    origen: &'a str,
-    destino: &'a str,
-    estado: &'a str,
-    hash: Option<&'a str>,
+pub(super) struct Movimiento<'a> {
+    pub origen: &'a str,
+    pub destino: &'a str,
+    pub estado: &'a str,
+    pub hash: Option<&'a str>,
 }
 
 fn rechazada(motivo: &'static str, m: Mensaje) -> Informe {
@@ -154,8 +154,12 @@ fn de_legado(
 /// Las entradas del split en su sitio de la 2.0: lo de una carpeta de tarea
 /// del plan pasa a `<destino>/...`; el `.gitkeep` de una carpeta de estado
 /// se va (ADR F1-12); lo demas (`ROADMAP.md`, ficheros sueltos) se queda
-/// donde esta. Dos entradas en la misma ruta son un error.
-fn aplanar(entradas: &[Entrada], movs: &[Movimiento<'_>]) -> Result<Vec<Entrada>, Informe> {
+/// donde esta. Dos entradas en la misma ruta son un error. El informe de
+/// `--informe` nombra con ella donde busca cada fichero (TASK-212c).
+pub(super) fn aplanar(
+    entradas: &[Entrada],
+    movs: &[Movimiento<'_>],
+) -> Result<Vec<Entrada>, Informe> {
     let por_origen: BTreeMap<&str, &str> = movs.iter().map(|m| (m.origen, m.destino)).collect();
     let mut vistas = BTreeSet::new();
     let mut v = Vec::with_capacity(entradas.len());
@@ -288,7 +292,7 @@ pub fn construir(
             Some(&aplanado),
             &entradas,
             &cambios,
-            "taskcodetwo: tareas en formato 2\n",
+            &format!("{ASUNTO_FORMATO_2}\n"),
         )?
     };
 
@@ -320,8 +324,12 @@ pub fn construir(
     })
 }
 
+/// El asunto del commit de formato 2: por el lo localiza el informe de
+/// `--informe` detras del aplanado (TASK-212c).
+pub(super) const ASUNTO_FORMATO_2: &str = "taskcodetwo: tareas en formato 2";
+
 /// El trailer del aplanado, que dice de que commit sale la migracion.
-fn trailer(base: &str) -> String {
+pub(super) fn trailer(base: &str) -> String {
     format!("Migrado-desde: {base}")
 }
 
diff --git a/crates/tc2/src/migrar/informe.rs b/crates/tc2/src/migrar/informe.rs
new file mode 100644
index 00000000..8d08cbdb
--- /dev/null
+++ b/crates/tc2/src/migrar/informe.rs
@@ -0,0 +1,518 @@
+//! `tc2 actualizar --informe --desde <sha>` (TASK-212c; ADR F1-12, adenda
+//! TASK-211): demuestra por tarea, campo y fichero que la migracion de
+//! `<sha>` no perdio nada. Solo lee: ni cerrojo, ni marcador, ni `fetch`, ni
+//! `push`.
+//!
+//! El origen sale de los bytes de `<sha>` ([`super::tareas_016`],
+//! [`crate::tarea::yaml::partir`], [`super::formato2::plana_016`] y su
+//! arbol), nunca de [`legado::FILAS`]. El destino es lo escrito en el commit
+//! de formato 2 de esa migracion en la rama de estado (no su punta: lo que
+//! se hizo despues no es una perdida), leido con git: nada se recalcula con
+//! la conversion. El catalogo solo da el nombre de destino de cada clave o
+//! fichero ([`legado::en_tarea_2`], [`legado::al_legado`]); el valor se
+//! compara de lo leido, por su valor YAML (comillas, `null`/`~` y `\r\n` no
+//! son perdidas; un `"10"` que pasa a `10`, si).
+//!
+//! Capas puras: [`campos`] (cada clave del frontmatter y el cuerpo de una
+//! tarea, `TASK-NNN#clave`), [`config`] (cada clave de la config plana,
+//! `config#clave`, contra su copia en el legado) y [`ficheros`] (cada fichero
+//! versionado que va a la rama de estado, por objeto y modo, con su ruta de
+//! origen). `.git/taskcode/` lo sigue escribiendo el clon tras migrar: lo que
+//! ya no es lo del legado sale aparte (`cambiado`) y no cuenta como perdido.
+
+use std::collections::BTreeMap;
+use std::path::Path;
+
+use serde_json::Value;
+
+use super::{CONFIG, NOMBRE, formato2, historia, legado};
+use crate::contrato::{Informe, Resultado};
+use crate::estado::Vista;
+use crate::git::estado::{self as ge, Entrada};
+use crate::git::{self, Git, Subcomando};
+use crate::i18n::Mensaje;
+use crate::i18n::catalogo::actualizar as txt;
+
+/// Lo que se nombra de una tarea cuyo `tarea.md` de origen no se lee: se
+/// compara entero.
+const TAREA_MD: &str = "tarea.md";
+
+/// Lo que se nombra del cuerpo de una tarea (fila 2 del ADR).
+const CUERPO: &str = "cuerpo";
+
+/// Prefijo de las perdidas de la config (decision de Carlos).
+const PREFIJO_CONFIG: &str = "config";
+
+fn rechazada(motivo: &'static str, m: Mensaje) -> Informe {
+    Informe::nuevo(NOMBRE, Resultado::Rechazada)
+        .con("motivo", motivo)
+        .diagnostico(m)
+}
+
+/// Un `tarea.md` partido: sus claves en orden, su frontmatter como valor
+/// YAML y su cuerpo.
+fn frontmatter(texto: &str) -> Option<(Vec<String>, Value, &str)> {
+    let p = crate::tarea::yaml::partir(texto).ok()?;
+    let v: Value = crate::tarea::yaml::decodificar(&p.yaml()).ok()?;
+    let claves = p.entradas.iter().map(|e| e.clave.clone()).collect();
+    Some((claves, v, p.cuerpo))
+}
+
+/// El valor de `ruta` (claves anidadas) en `v`.
+fn en<'a>(v: &'a Value, ruta: &[&str]) -> Option<&'a Value> {
+    ruta.iter().try_fold(v, |v, k| v.get(k))
+}
+
+/// Las claves del frontmatter de la tarea `id` de la 0.16 (`origen`) y su
+/// cuerpo, comparadas con su `tarea.md` de la rama de estado (`destino`):
+/// cuantas claves se compararon y las perdidas (`id#clave`, `id#cuerpo`).
+/// Cada clave vale si su valor esta, igual, donde la deja el catalogo
+/// ([`legado::en_tarea_2`]) o bajo `legado:` (el `estado` que no casa con
+/// la carpeta, fila 18). Un origen que no se lee se compara entero
+/// (`id#tarea.md`); un destino que no se lee lo pierde todo.
+pub(super) fn campos(
+    id: &str,
+    origen: Option<&str>,
+    destino: Option<&str>,
+) -> (usize, Vec<String>) {
+    let perdido = |c: &str| format!("{id}#{c}");
+    let Some((claves, vo, cuerpo)) = origen.and_then(frontmatter) else {
+        let igual = origen.is_some() && origen == destino;
+        return (
+            0,
+            if igual {
+                Vec::new()
+            } else {
+                vec![perdido(TAREA_MD)]
+            },
+        );
+    };
+    let d = destino.and_then(frontmatter);
+    let mut perdidos = Vec::new();
+    for k in &claves {
+        let esta = match (vo.get(k), &d) {
+            (Some(valor), Some((_, vd, _))) => [
+                legado::en_tarea_2(k),
+                vec![crate::tarea::LEGADO, k.as_str()],
+            ]
+            .iter()
+            .any(|r| en(vd, r) == Some(valor)),
+            _ => false,
+        };
+        if !esta {
+            perdidos.push(perdido(k));
+        }
+    }
+    if d.as_ref().map(|(_, _, c)| *c) != Some(cuerpo) {
+        perdidos.push(perdido(CUERPO));
+    }
+    (claves.len(), perdidos)
+}
+
+/// Las claves de la config plana de la 0.16 (`origen`, de
+/// [`formato2::plana_016`]) comparadas con su copia en el legado de la rama
+/// de estado (`destino`, el texto de `legado/.taskcode/config.yml`): las que
+/// no estan con el mismo valor, como `config#clave`. Sin copia o con una que
+/// la 0.16 no lee, todas.
+pub(super) fn config(origen: &[(String, Value)], destino: Option<&str>) -> Vec<String> {
+    let copia = destino
+        .and_then(|t| formato2::plana_016(t).ok())
+        .unwrap_or_default();
+    origen
+        .iter()
+        .filter(|par| !copia.contains(par))
+        .map(|(k, _)| format!("{PREFIJO_CONFIG}#{k}"))
+        .collect()
+}
+
+/// Donde deja la migracion el fichero versionado `e` de la 0.16 en la rama
+/// de estado: lo de `tareas/` donde lo pone [`historia::aplanar`] con los
+/// movimientos `movs` (el `.gitkeep` de una carpeta de estado desaparece, y
+/// el `tarea.md` de una tarea lo compara [`campos`]); lo que va al legado,
+/// en su destino ([`legado::al_legado`]). `None` si no va a la rama de
+/// estado.
+fn en_la_rama_de_estado(e: &Entrada, movs: &[historia::Movimiento<'_>]) -> Option<String> {
+    let Some(dentro) = e.ruta.strip_prefix("tareas/") else {
+        return legado::al_legado(&e.ruta).map(|a| a.destino);
+    };
+    if super::ruta_016(&e.ruta).is_some_and(|r| r.resto == TAREA_MD) {
+        return None;
+    }
+    let suelta = Entrada {
+        ruta: dentro.to_owned(),
+        ..e.clone()
+    };
+    historia::aplanar(std::slice::from_ref(&suelta), movs)
+        .ok()?
+        .pop()
+        .map(|x| x.ruta)
+}
+
+/// Los ficheros versionados de la 0.16 (`origen`, el arbol de la base) que
+/// van a la rama de estado, comparados por objeto y modo con lo escrito
+/// (`destino`, el arbol del commit de formato 2): cuantos se compararon y
+/// los perdidos, por su ruta de origen.
+pub(super) fn ficheros(origen: &[Entrada], destino: &[Entrada]) -> (usize, Vec<String>) {
+    let por_ruta: BTreeMap<&str, &Entrada> = destino.iter().map(|e| (e.ruta.as_str(), e)).collect();
+    // Las tareas que mueve la migracion: las carpetas con `tarea.md`.
+    let tareas: Vec<(String, String, &str)> = origen
+        .iter()
+        .filter_map(|e| super::ruta_016(&e.ruta).filter(|r| r.resto == TAREA_MD))
+        .map(|r| (format!("{}/{}", r.carpeta, r.tarea), r.id, r.estado))
+        .collect();
+    let movs: Vec<historia::Movimiento<'_>> = tareas
+        .iter()
+        .map(|(origen, destino, estado)| historia::Movimiento {
+            origen,
+            destino,
+            estado,
+            hash: None,
+        })
+        .collect();
+    let mut n = 0;
+    let mut perdidos = Vec::new();
+    for e in origen {
+        let Some(a) = en_la_rama_de_estado(e, &movs) else {
+            continue;
+        };
+        n += 1;
+        match por_ruta.get(a.as_str()) {
+            Some(d) if d.sha == e.sha && d.modo == e.modo => {}
+            _ => perdidos.push(e.ruta.clone()),
+        }
+    }
+    (n, perdidos)
+}
+
+/// El commit de formato 2 de la migracion de `base` en la rama de estado
+/// (la local o, sin ella, la de `origin`): el hijo del aplanado que lleva el
+/// trailer de `base` ([`historia::trailer`]) con el asunto de
+/// [`historia::ASUNTO_FORMATO_2`], o el propio aplanado si la migracion no
+/// escribio ese commit. No mira la punta: lo de despues no es la migracion.
+fn migracion(g: &Git, principal: &Path, base: &str) -> Result<String, Informe> {
+    let rama = crate::huella::RAMA_ESTADO;
+    let trailer = historia::trailer(base);
+    for r in [
+        format!("refs/heads/{rama}"),
+        format!("refs/remotes/{}/{rama}", git::REMOTO),
+    ] {
+        if git::commit_de(g, principal, NOMBRE, &r)?.is_none() {
+            continue;
+        }
+        let con_trailer = git::exigir(
+            g,
+            principal,
+            NOMBRE,
+            Subcomando::Log,
+            &[
+                "--format=%H",
+                "--fixed-strings",
+                &format!("--grep={trailer}"),
+                "--end-of-options",
+                &r,
+            ],
+        )?;
+        for aplanado in con_trailer.lines().map(str::trim).filter(|l| !l.is_empty()) {
+            if !historia::lleva_trailer(g, principal, aplanado, &trailer)? {
+                continue;
+            }
+            let hijos = git::exigir(
+                g,
+                principal,
+                NOMBRE,
+                Subcomando::Log,
+                &[
+                    "--ancestry-path",
+                    "--format=%H%x09%P%x09%s",
+                    "--end-of-options",
+                    &format!("{aplanado}..{r}"),
+                ],
+            )?;
+            let formato2 = hijos
+                .lines()
+                .filter_map(|l| {
+                    let mut c = l.splitn(3, '\t');
+                    Some((c.next()?, c.next()?, c.next()?))
+                })
+                .find(|(_, padres, asunto)| {
+                    *padres == aplanado && *asunto == historia::ASUNTO_FORMATO_2
+                })
+                .map_or(aplanado, |(h, _, _)| h);
+            return Ok(formato2.to_owned());
+        }
+    }
+    Err(rechazada(
+        "sin-migracion",
+        Mensaje::nuevo(&txt::INFORME_SIN_MIGRACION)
+            .con("desde", base)
+            .con("rama", rama),
+    ))
+}
+
+/// Lo que cuenta el informe: los recuentos del origen y lo perdido.
+#[derive(Default)]
+struct Recuento {
+    tareas: usize,
+    campos: usize,
+    config: usize,
+    ficheros: usize,
+    locales: usize,
+    cambiados: Vec<String>,
+    perdidos: Vec<String>,
+}
+
+/// La orden `actualizar --informe --desde <desde>` en `dir`: `ok ...
+/// perdidos=0` con los recuentos del origen, o `rechazada motivo=perdidos`
+/// (3) con la lista entera de lo perdido (`perdido=`). Sin tareas de la 0.16
+/// ni config en `desde`, `rechazada motivo=sin-origen`; sin migracion de
+/// `desde` en la rama de estado, `rechazada motivo=sin-migracion`.
+pub(super) fn orden(g: &Git, dir: &Path, desde: &str) -> Informe {
+    evaluar(g, dir, desde).unwrap_or_else(|i| i)
+}
+
+fn evaluar(g: &Git, dir: &Path, desde: &str) -> Result<Informe, Informe> {
+    let principal = git::localizar_principal(g, dir).map_err(|i| i.renombrado(NOMBRE))?;
+    let Some(base) = git::commit_de(g, &principal, NOMBRE, desde)? else {
+        return Err(rechazada(
+            "desde",
+            Mensaje::nuevo(&txt::DESDE_NO_ES_COMMIT).con("desde", desde),
+        ));
+    };
+    let vista =
+        Vista::nueva(g, &principal, Some(base.clone())).map_err(|i| i.renombrado(NOMBRE))?;
+    let tareas = super::tareas_016(&vista)?;
+    let texto_config = super::texto_config(&vista)?;
+    if tareas.is_empty() && texto_config.is_none() {
+        return Err(rechazada(
+            "sin-origen",
+            Mensaje::nuevo(&txt::INFORME_SIN_ORIGEN).con("desde", base.as_str()),
+        ));
+    }
+    let plana = formato2::plana_016(texto_config.as_deref().unwrap_or_default())
+        .map_err(super::config_016)?;
+    let m = migracion(g, &principal, &base)?;
+    let mut r = Recuento {
+        tareas: tareas.len(),
+        config: plana.len(),
+        ..Recuento::default()
+    };
+
+    let rutas: Vec<String> = tareas
+        .iter()
+        .map(|t| format!("{}/{TAREA_MD}", t.id))
+        .collect();
+    let refs: Vec<&str> = rutas.iter().map(String::as_str).collect();
+    let escritas = ge::leer_blobs(g, &principal, NOMBRE, &m, &refs)?;
+    for (t, escrita) in tareas.iter().zip(escritas) {
+        let (n, perdidos) = campos(&t.id, t.texto.as_deref(), escrita.as_deref());
+        r.campos += n;
+        r.perdidos.extend(perdidos);
+    }
+
+    let copia = legado::al_legado(CONFIG).map(|a| a.destino);
+    let copia = match copia {
+        Some(c) => ge::leer_blobs(g, &principal, NOMBRE, &m, &[c.as_str()])?
+            .pop()
+            .flatten(),
+        None => None,
+    };
+    r.perdidos.extend(config(&plana, copia.as_deref()));
+
+    let origen = ge::entradas_de_arbol(g, &principal, NOMBRE, &base)?;
+    let destino = ge::entradas_de_arbol(g, &principal, NOMBRE, &m)?;
+    let (n, perdidos) = ficheros(&origen, &destino);
+    r.ficheros = n;
+    r.perdidos.extend(perdidos);
+
+    let comun = ge::dir_comun(g, &principal, NOMBRE)?;
+    let locales: Vec<(String, Vec<u8>, String)> = super::leer_git_taskcode(&comun)?
+        .unwrap_or_default()
+        .into_iter()
+        .filter_map(|l| {
+            let a = legado::al_legado(&l.ruta)?;
+            Some((l.ruta, l.bytes, format!("{m}:{}", a.destino)))
+        })
+        .collect();
+    let nombres: Vec<String> = locales.iter().map(|(_, _, n)| n.clone()).collect();
+    let escritos = ge::leer_objetos(g, &principal, NOMBRE, &nombres)?;
+    r.locales = locales.len();
+    for ((ruta, bytes, _), escrito) in locales.into_iter().zip(escritos) {
+        if escrito.as_deref() != Some(bytes.as_slice()) {
+            r.cambiados.push(ruta);
+        }
+    }
+    Ok(informe(&r, &base, &m))
+}
+
+/// La linea final del informe.
+fn informe(r: &Recuento, base: &str, m: &str) -> Informe {
+    let mut i = if r.perdidos.is_empty() {
+        Informe::nuevo(NOMBRE, Resultado::Ok)
+    } else {
+        Informe::nuevo(NOMBRE, Resultado::Rechazada).con("motivo", "perdidos")
+    }
+    .con("informe", "si")
+    .con("desde", base)
+    .con("migracion", m)
+    .con("tareas", r.tareas.to_string())
+    .con("campos", r.campos.to_string())
+    .con("config", r.config.to_string())
+    .con("ficheros", r.ficheros.to_string())
+    .con("locales", r.locales.to_string())
+    .con("cambiados", r.cambiados.len().to_string());
+    if !r.cambiados.is_empty() {
+        i = i.con_lista("cambiado", r.cambiados.clone());
+    }
+    i = i.con("perdidos", r.perdidos.len().to_string());
+    if r.perdidos.is_empty() {
+        return i;
+    }
+    // La lista entera, tambien en JSON (no la recorta como el criterio).
+    i.con_lista("perdido", r.perdidos.clone()).diagnostico(
+        Mensaje::nuevo(&txt::INFORME_PERDIDOS).con("perdidos", r.perdidos.len().to_string()),
+    )
+}
+
+#[cfg(test)]
+#[allow(clippy::unwrap_used, clippy::panic)]
+mod tests {
+    use super::*;
+
+    /// Una tarea de la 0.16 con claves renombradas, de legado, una
+    /// desconocida y el `estado` que no casa con la carpeta.
+    const ORIGEN: &str = "---\r\nid: TASK-010\r\ntitulo: Diez\r\nsprint: 4\r\nestado: planificada\r\nmodelo_sugerido: opus\r\nregla_seleccion_skill: ~\r\nrevision_codex: true\r\nzonas: \"1\"\r\n---\r\n## Objetivo\r\n\r\nDiez.\r\n";
+
+    /// Lo escrito en la rama de estado para [`ORIGEN`], a mano: comillas,
+    /// `null` y `\n` donde el origen no las tiene.
+    const DESTINO: &str = "---\nformato: 2\nid: \"TASK-010\"\ntitulo: \"Diez\"\nsprint: 4\nestado: \"terminada\"\nroles:\n  diseno: {modelo: null, skills: [], regla: null}\n  implementacion: {modelo: \"opus\", skills: [], regla: null}\n  revision: {agente: null, modelo: null, skills: [], regla: null}\nlegado:\n  estado: planificada\n  revision_codex: true\n  zonas: \"1\"\n---\n## Objetivo\r\n\r\nDiez.\r\n";
+
+    /// C1 y C2 de TASK-212c, capa `campos`: comillas, `~`/`null` y `\r\n`
+    /// del frontmatter no son perdidas; una clave quitada, un valor
+    /// cambiado (tambien de texto a numero), una del legado quitada o el
+    /// cuerpo cambiado si, cada una con su nombre; sin destino, todo.
+    #[test]
+    fn campos_por_valor() {
+        assert_eq!(campos("TASK-010", Some(ORIGEN), Some(DESTINO)), (8, vec![]));
+        for (de, a, perdido) in [
+            ("sprint: 4\n", "", "sprint"),
+            ("titulo: \"Diez\"", "titulo: \"Once\"", "titulo"),
+            ("  revision_codex: true\n", "", "revision_codex"),
+            ("  estado: planificada\n", "", "estado"),
+            ("modelo: \"opus\"", "modelo: \"sonnet\"", "modelo_sugerido"),
+            ("zonas: \"1\"", "zonas: 1", "zonas"),
+            ("Diez.\r\n", "Diez.\n", "cuerpo"),
+        ] {
+            let d = DESTINO.replacen(de, a, 1);
+            assert_ne!(d, DESTINO, "{de}");
+            assert_eq!(
+                campos("TASK-010", Some(ORIGEN), Some(&d)),
+                (8, vec![format!("TASK-010#{perdido}")]),
+                "{de}"
+            );
+        }
+        let (n, todo) = campos("TASK-010", Some(ORIGEN), None);
+        assert_eq!((n, todo.len()), (8, 9), "{todo:?}");
+        // Un origen que no se lee se compara entero.
+        assert_eq!(campos("TASK-011", Some("x\n"), Some("x\n")), (0, vec![]));
+        assert_eq!(
+            campos("TASK-011", Some("x\n"), Some("y\n")),
+            (0, vec!["TASK-011#tarea.md".to_owned()])
+        );
+        assert_eq!(
+            campos("TASK-011", None, None),
+            (0, vec!["TASK-011#tarea.md".to_owned()])
+        );
+    }
+
+    /// C2 de TASK-212c, capa `config`: cada clave contra la copia del
+    /// legado, con su valor; las perdidas como `config#clave` (decision de
+    /// Carlos), todas si no hay copia o la 0.16 no la leeria.
+    #[test]
+    fn config_por_clave() {
+        let texto =
+            "# nota\r\nrama_base: develop\nmodo_flujo: automatico # c\ntimeout_verificacion: 60\n";
+        let plana = formato2::plana_016(texto).unwrap();
+        assert!(config(&plana, Some(texto)).is_empty());
+        assert!(
+            config(
+                &plana,
+                Some("modo_flujo: \"automatico\"\nrama_base: develop\ntimeout_verificacion: 60\n")
+            )
+            .is_empty()
+        );
+        assert_eq!(
+            config(&plana, Some(&texto.replace("develop", "main"))),
+            ["config#rama_base"]
+        );
+        assert_eq!(
+            config(&plana, Some(&texto.replace("60", "\"60\""))),
+            ["config#timeout_verificacion"]
+        );
+        let todas = [
+            "config#rama_base",
+            "config#modo_flujo",
+            "config#timeout_verificacion",
+        ];
+        assert_eq!(config(&plana, None), todas);
+        assert_eq!(config(&plana, Some("sin dos puntos\n")), todas);
+    }
+
+    fn e(modo: &str, sha: &str, ruta: &str) -> Entrada {
+        Entrada {
+            modo: modo.to_owned(),
+            sha: sha.to_owned(),
+            ruta: ruta.to_owned(),
+        }
+    }
+
+    /// C2 de TASK-212c, capa `ficheros`: cada fichero que va a la rama de
+    /// estado, en su sitio (aplanado o legado), con el mismo objeto y modo;
+    /// el `tarea.md` (lo mira `campos`), el `.gitkeep` de las carpetas de
+    /// estado y lo que no va a la rama de estado no cuentan.
+    #[test]
+    fn ficheros_por_objeto_y_modo() {
+        let origen = [
+            e("100644", "a1", "tareas/04-terminadas/TASK-002/tarea.md"),
+            e(
+                "100755",
+                "a2",
+                "tareas/04-terminadas/TASK-002/planificacion/x.sh",
+            ),
+            e("100644", "a3", "tareas/00-planificadas/.gitkeep"),
+            e("100644", "a4", "tareas/ROADMAP.md"),
+            e("100644", "a5", "tareas/00-planificadas/TASK-009/suelto.md"),
+            e("100644", "a6", "docs/BOARD.md"),
+            e("100644", "a7", ".taskcode/config.yml"),
+            e("100644", "a8", "src/main.rs"),
+            e("100644", "a9", "CHANGELOG.md"),
+        ];
+        let destino = vec![
+            e("100644", "b1", "TASK-002/tarea.md"),
+            e("100755", "a2", "TASK-002/planificacion/x.sh"),
+            e("100644", "a4", "ROADMAP.md"),
+            e("100644", "a5", "00-planificadas/TASK-009/suelto.md"),
+            e("100644", "a6", "legado/docs/BOARD.md"),
+            e("100644", "a7", "legado/.taskcode/config.yml"),
+        ];
+        assert_eq!(ficheros(&origen, &destino), (5, vec![]));
+        let cambiar = |ruta: &str, f: &dyn Fn(&mut Entrada)| {
+            let mut d = destino.clone();
+            d.iter_mut().filter(|x| x.ruta == ruta).for_each(f);
+            ficheros(&origen, &d).1
+        };
+        assert_eq!(
+            cambiar("TASK-002/planificacion/x.sh", &|x| x.modo =
+                "100644".to_owned()),
+            ["tareas/04-terminadas/TASK-002/planificacion/x.sh"]
+        );
+        assert_eq!(
+            cambiar("legado/docs/BOARD.md", &|x| x.sha = "c6".to_owned()),
+            ["docs/BOARD.md"]
+        );
+        assert_eq!(
+            cambiar("ROADMAP.md", &|x| x.ruta = "otro.md".to_owned()),
+            ["tareas/ROADMAP.md"]
+        );
+        assert_eq!(ficheros(&origen, &[]).1.len(), 5);
+    }
+}
diff --git a/crates/tc2/src/migrar/legado.rs b/crates/tc2/src/migrar/legado.rs
index f16a4571..c55f7122 100644
--- a/crates/tc2/src/migrar/legado.rs
+++ b/crates/tc2/src/migrar/legado.rs
@@ -69,6 +69,12 @@ const fn cfg(n: u8, patron: &'static str, ruta: &'static [&'static str]) -> Fila
     }
 }
 
+/// Una clave `fm:` traducida a otra `ruta` del frontmatter de formato 2
+/// (TASK-212c: el informe de `--informe` busca ahi su valor).
+const fn fm(n: u8, patron: &'static str, ruta: &'static [&'static str]) -> Fila {
+    cfg(n, patron, ruta)
+}
+
 use Tipo::{DelProyecto as P, Legado as L, Regenerado as R, Traducido as T};
 
 /// La tabla de inventario de la adenda TASK-211 de F1-12, fila a fila (el
@@ -94,14 +100,26 @@ pub const FILAS: [Fila; 85] = [
     f(14, "fm:sprint", T),
     f(15, "fm:etiquetas", T),
     f(16, "fm:complejidad", T),
-    f(17, "fm:modelo_sugerido", T),
+    fm(
+        17,
+        "fm:modelo_sugerido",
+        &["roles", "implementacion", "modelo"],
+    ),
     f(18, "fm:estado", T),
     f(19, "fm:plan_aprobado", T),
     f(20, "fm:rama", T),
     f(21, "fm:asignado_a", T),
-    f(22, "fm:agente_revisor", T),
-    f(23, "fm:skills_recomendados", T),
-    f(24, "fm:regla_seleccion_skill", T),
+    fm(22, "fm:agente_revisor", &["roles", "revision", "agente"]),
+    fm(
+        23,
+        "fm:skills_recomendados",
+        &["roles", "implementacion", "skills"],
+    ),
+    fm(
+        24,
+        "fm:regla_seleccion_skill",
+        &["roles", "implementacion", "regla"],
+    ),
     f(25, "fm:ultimo_commit_revisado", L),
     f(26, "fm:revision_codex", L),
     f(27, "fm:tokens_diseno", T),
@@ -353,6 +371,21 @@ pub fn destino(clave: &str) -> Destino {
     }
 }
 
+/// Donde deja la tarea de formato 2 la clave `clave` del frontmatter de la
+/// 0.16: la ruta de su fila si es otra (filas 17 y 22-24), `legado.<clave>`
+/// si es de tipo legado (filas 25, 26 y 33) y, si no, la misma clave. Solo
+/// el nombre: el valor lo lee quien compara, de lo escrito (el informe de
+/// `--informe`, TASK-212c). El `estado` que no casa con la carpeta (fila 18)
+/// tambien va a `legado.estado`: lo decide [`de_v1`].
+pub fn en_tarea_2(clave: &str) -> Vec<&str> {
+    let x = fila_tarea(clave);
+    match x.tipo {
+        Tipo::Legado => vec![crate::tarea::LEGADO, clave],
+        _ if !x.ruta.is_empty() => x.ruta.to_vec(),
+        _ => vec![clave],
+    }
+}
+
 /// Las entradas del frontmatter de `v1` que van al legado de su tarea de
 /// formato 2 en `estado` (el de su carpeta), con su texto crudo y en su
 /// orden: las de tipo legado (filas 25, 26 y 33) y `estado` si no casa con
@@ -378,12 +411,14 @@ mod tests {
     const ADR: &str = include_str!("../../../../docs/adr/F1-12-actualizacion-entre-versiones.md");
 
     /// Las filas de la tabla de inventario del ADR: numero, patron (lo que va
-    /// entre las primeras comillas invertidas de la segunda columna) y tipo.
-    fn del_adr() -> Vec<(u8, String, String)> {
+    /// entre las primeras comillas invertidas de la segunda columna), tipo y
+    /// destino (lo de las primeras comillas invertidas de la quinta).
+    fn del_adr() -> Vec<(u8, String, String, String)> {
         let tabla = ADR
             .split_once("### Tabla de inventario")
             .map(|x| x.1)
             .unwrap_or_default();
+        let entre_comillas = |c: &str| c.split('`').nth(1).unwrap_or_default().to_owned();
         tabla
             .lines()
             .take_while(|l| !l.starts_with("##"))
@@ -391,13 +426,16 @@ mod tests {
                 let c: Vec<&str> = l.split('|').map(str::trim).collect();
                 let n = c.get(1)?.parse().ok()?;
                 let patron = c.get(2)?.split('`').nth(1)?.to_owned();
-                Some((n, patron, (*c.get(6)?).to_owned()))
+                let destino = entre_comillas(c.get(5)?);
+                Some((n, patron, (*c.get(6)?).to_owned(), destino))
             })
             .collect()
     }
 
     /// El catalogo es la tabla del ADR: mismas filas, en orden, con el mismo
-    /// patron y tipo; cambiar una sin la otra pone esto en rojo.
+    /// patron y tipo; cambiar una sin la otra pone esto en rojo. TASK-212c:
+    /// la clave traducida de una tarea o de la config va donde dice la
+    /// columna de destino del ADR (lo que busca `--informe`).
     #[test]
     fn es_la_tabla_del_adr() {
         let adr = del_adr();
@@ -405,14 +443,34 @@ mod tests {
             .iter()
             .map(|x| (x.n, x.patron.to_owned(), x.tipo.nombre().to_owned()))
             .collect();
-        assert_eq!(catalogo, adr);
+        let sin_destino: Vec<(u8, String, String)> = adr
+            .iter()
+            .map(|(n, p, t, _)| (*n, p.clone(), t.clone()))
+            .collect();
+        assert_eq!(catalogo, sin_destino);
         let numeros: Vec<u8> = FILAS.iter().map(|x| x.n).collect();
         assert_eq!(numeros, (1..=85).collect::<Vec<u8>>());
-        // Solo las `cfg:` traducidas llevan ruta.
-        for x in FILAS {
-            let con_ruta = x.patron.starts_with("cfg:") && x.tipo == Tipo::Traducido;
-            assert_eq!(!x.ruta.is_empty(), con_ruta, "{}", x.n);
+        // Solo las `cfg:` y `fm:` traducidas llevan ruta, y es la del ADR.
+        let mut renombradas = Vec::new();
+        for (x, (_, _, _, destino)) in FILAS.iter().zip(&adr) {
+            let traducida = x.tipo == Tipo::Traducido;
+            if x.patron.starts_with("cfg:") {
+                assert_eq!(!x.ruta.is_empty(), traducida, "{}", x.n);
+            } else if !x.patron.starts_with("fm:") {
+                assert!(x.ruta.is_empty(), "{}", x.n);
+            }
+            if let Some(clave) = x.patron.strip_prefix("fm:").filter(|_| traducida) {
+                assert_eq!(en_tarea_2(clave).join("."), *destino, "{}", x.n);
+                if !x.ruta.is_empty() {
+                    renombradas.push(x.n);
+                }
+            } else if !x.ruta.is_empty() {
+                assert_eq!(x.ruta.join("."), *destino, "{}", x.n);
+            }
         }
+        assert_eq!(renombradas, [17, 22, 23, 24]);
+        assert_eq!(en_tarea_2("revision_codex"), ["legado", "revision_codex"]);
+        assert_eq!(en_tarea_2("zonas"), ["legado", "zonas"]);
     }
 
     /// C1 de TASK-212a: toda clave de `CLAVES_V1` y de `CLAVES_016` tiene su
diff --git a/crates/tc2/src/tarea/mod.rs b/crates/tc2/src/tarea/mod.rs
index 1e863912..105813ba 100644
--- a/crates/tc2/src/tarea/mod.rs
+++ b/crates/tc2/src/tarea/mod.rs
@@ -24,13 +24,13 @@ pub use cuerpo::{
     AUTORREVISION, Autorrevision4d, Cuerpo, FilaTransicion, PAUSA, REANUDAR, Retomada, Seccion,
     Transicion, linea_4d,
 };
-pub(crate) use modelo::CLAVES_V1;
 pub use modelo::{
     ABIERTOS, Asignado, CERRADOS, COMPLEJIDADES, DESCARTADA, EN_CURSO, EN_DISENO, EN_REVISION,
     ESTADOS, Heredado, LOGIN_MAX, PLANIFICADA, PREFIJO_HOTFIX, PREFIJO_LOTE, REGLAS, Rol, Roles,
     TERMINADA, TIPOS, Tarea, TareaV1, base_de, id_de_carpeta, id_primero, id_unico, id_valido,
     login_valido, rama_de_lote_valida, titulo_valido,
 };
+pub(crate) use modelo::{CLAVES_V1, LEGADO};
 pub use modelos::{MIXTO, MODELOS, PREFIJO_AGENTE, PREFIJO_SESION, modelo_valido};
 
 /// Un `tarea.md` leido.
diff --git a/crates/tc2/src/tarea/modelo.rs b/crates/tc2/src/tarea/modelo.rs
index 6a796403..dcfd17dc 100644
--- a/crates/tc2/src/tarea/modelo.rs
+++ b/crates/tc2/src/tarea/modelo.rs
@@ -83,7 +83,7 @@ pub(crate) const OPCIONALES: [&str; 5] = [
 
 /// Clave del mapa con lo que la 2.0 no usa de una tarea de la 0.16 (ADR
 /// F1-12, adenda TASK-211): cada clave con su texto crudo.
-const LEGADO: &str = "legado";
+pub(crate) const LEGADO: &str = "legado";
 
 /// Prefijo de la rama de un lote (ADR F1-3, prefijo reservado; F1-16).
 pub const PREFIJO_LOTE: &str = "lote/";
````

## Excluido del diff (10 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-212c/tarea.md                                                                        | 46 ----------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-212c/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212c/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212c/planificacion/brainstorm/peticion-brainstorm-testing-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212c/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212c/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212c/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212c/planificacion/brainstorm/salida-brainstorm-testing-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212c/planificacion/plan-final.md                                    |  0
 tareas/02-en-curso/TASK-212c/tarea.md                                                                         | 66 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 10 files changed, 66 insertions(+), 46 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/actualizar_proyecto.rs"
````

````
crates/tc2/tests/actualizar_proyecto.rs | 199 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 1 file changed, 199 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Movimiento` (crates/tc2/src/migrar/historia.rs:47) ~ `movimientos` (crates/tc2/src/migrar.rs:316), `movimientos` (crates/tc2/src/migrar/historia.rs:90)
- `aplanar` (crates/tc2/src/migrar/historia.rs:159) ~ `aplazar` (crates/tc2/src/plan_dato.rs:19), `aplazar` (crates/tc2/src/plan_dato.rs:127)
- `trailer` (crates/tc2/src/migrar/historia.rs:332) ~ `trailers` (crates/tc2/tests/lote.rs:458)
- `rechazada` (crates/tc2/src/migrar/informe.rs:46) ~ `rechazada` (crates/tc2/src/estado/transaccion.rs:49), `rechazada` (crates/tc2/src/migrar/historia.rs:54)
- `campos` (crates/tc2/src/migrar/informe.rs:73) ~ `campo` (crates/tc2/src/ciclo/operacion.rs:660), `Campo` (crates/tc2/src/config/claves.rs:145), `campo` (crates/tc2/src/transcripcion.rs:138) y 2 mas
- `config` (crates/tc2/src/migrar/informe.rs:117) ~ `Config` (crates/tc2/src/config/mod.rs:47), `Config` (crates/tc2/src/doctor/capacidades.rs:260), `config` (crates/tc2/src/doctor/capacidades.rs:271) y 5 mas
- `en_la_rama_de_estado` (crates/tc2/src/migrar/informe.rs:134) ~ `id_en_la_rama_de_estado` (crates/tc2/src/migrar/criterio.rs:335)
- `ficheros` (crates/tc2/src/migrar/informe.rs:155) ~ `fichero` (crates/distribucion/src/lib.rs:144), `Fichero` (crates/tc2/src/confianza/cierre.rs:36), `fichero` (crates/tc2/src/lectura.rs:149) y 4 mas
- `Recuento` (crates/tc2/src/migrar/informe.rs:254) ~ `recuento` (crates/tc2/src/hallazgos/mod.rs:1504)
- `orden` (crates/tc2/src/migrar/informe.rs:269) ~ `orden` (crates/tc2/src/actualizar_cli.rs:85), `orden` (crates/tc2/src/auto/mod.rs:77), `orden` (crates/tc2/src/confianza/mod.rs:338) y 28 mas
- `evaluar` (crates/tc2/src/migrar/informe.rs:273) ~ `evaluar` (crates/tc2/src/migrar/criterio.rs:248), `evaluar` (crates/tc2/src/plataforma/puertas.rs:71)
- `informe` (crates/tc2/src/migrar/informe.rs:348) ~ `informe` (crates/tc2/src/config/mod.rs:439), `Informe` (crates/tc2/src/contrato.rs:90), `informe` (crates/tc2/src/descarga.rs:157) y 11 mas

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `rechazada` (crates/tc2/src/migrar/informe.rs:46) ~ `rechazada` (crates/tc2/src/migrar/historia.rs:54): 100 %
- `Recuento` (crates/tc2/src/migrar/informe.rs:254) ~ `EnCurso` (crates/tc2/src/importar/fichero.rs:261): 100 %
- `Recuento` (crates/tc2/src/migrar/informe.rs:254) ~ `TareaMuestra` (crates/tc2/src/seleccion/mod.rs:1033): 100 %
- `Recuento` (crates/tc2/src/migrar/informe.rs:254) ~ `Cabecera` (crates/tc2/src/hallazgos/mod.rs:386): 86 %
- `orden` (crates/tc2/src/migrar/informe.rs:269) ~ `diff_tarea` (crates/tc2/src/git/diff.rs:17): 86 %
- `orden` (crates/tc2/src/migrar/informe.rs:269) ~ `actualizar_principal` (crates/tc2/src/git/remoto.rs:582): 86 %
- `orden` (crates/tc2/src/migrar/informe.rs:269) ~ `quitar_worktree` (crates/tc2/src/git/worktree.rs:78): 86 %

