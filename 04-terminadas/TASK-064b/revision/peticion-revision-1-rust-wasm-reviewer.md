# Peticion de revision — TASK-064b (ronda 1)

- Tarea: TASK-064b — historia, transaccion y vuelta atras (parte b de TASK-064)
- Rama revisada: feature/task-064-f9-2-taskctl-actualizar
- Rama base: develop
- Commit revisado (HEAD): 6fa97dca13ef0325c2f414957c7ff84b5b9e94db
- Fecha: 2026-12-11
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-064b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-064b/tarea.md
- tareas/03-en-revision/TASK-064b/planificacion/
- crates/tc2/src/desinstalar/proyecto.rs
- crates/tc2/src/git/mod.rs
- crates/tc2/src/git/puerto.rs
- crates/tc2/src/huella.rs
- crates/tc2/src/i18n/catalogo/actualizar.rs
- crates/tc2/src/migrar.rs
- crates/tc2/src/migrar/formato2.rs
- crates/tc2/tests/actualizar_proyecto.rs

## Commits a revisar (git log develop..HEAD)

````
6fa97dca chore(TASK-064b): autorrevision
76cc96bb feat(TASK-064b): puerto estrecho (subtree, switch, borrar_rama) y config plana de la 0.16 linea a linea
0e0f933a chore(TASK-064b): tarea en curso
d60e32d7 merge(TASK-064b): develop en feature/task-064-f9-2-taskctl-actualizar para seguir con la parte
````

## Diff de tu dominio (8 fichero(s) de 8; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/desinstalar/proyecto.rs b/crates/tc2/src/desinstalar/proyecto.rs
index d5c3e492..04f96f32 100644
--- a/crates/tc2/src/desinstalar/proyecto.rs
+++ b/crates/tc2/src/desinstalar/proyecto.rs
@@ -401,7 +401,7 @@ pub(super) fn borrar_ref(git: &Git, principal: &Path, r: &str, sha: &str) -> Res
 
 pub(super) fn borrar_rama(git: &Git, principal: &Path, sha: &str) -> Result<(), Mensaje> {
     let s = git
-        .borrar_rama_de_estado(principal, sha)
+        .borrar_rama(principal, crate::git::RamaPropia::Estado, sha)
         .map_err(|e| e.mensaje())?;
     if s.exito() {
         Ok(())
diff --git a/crates/tc2/src/git/mod.rs b/crates/tc2/src/git/mod.rs
index 2718690e..2bdbcaec 100644
--- a/crates/tc2/src/git/mod.rs
+++ b/crates/tc2/src/git/mod.rs
@@ -30,7 +30,9 @@ pub use guardar::{
     TAMANO_MAX, guardar, guardar_todo,
 };
 pub use notas::{es_merge_del_primer_padre, merge_con_segundo_padre, notas_release};
-pub use puerto::{ErrorGit, Git, PREFIJO_REFS_PROPIAS, SalidaCruda, SalidaGit, Subcomando};
+pub use puerto::{
+    ErrorGit, Git, PREFIJO_REFS_PROPIAS, RamaPropia, SalidaCruda, SalidaGit, Subcomando,
+};
 pub use rama::{
     comprobar_id, comprobar_id_salvo, crear_rama_y_worktree, fechas_de_ramas, ids_con_rama,
     localizar_principal, partes_de_rama, reanudar, validar_base,
diff --git a/crates/tc2/src/git/puerto.rs b/crates/tc2/src/git/puerto.rs
index 37fd4f8e..74b41331 100644
--- a/crates/tc2/src/git/puerto.rs
+++ b/crates/tc2/src/git/puerto.rs
@@ -69,6 +69,11 @@ pub enum Subcomando {
     ShowRef,
     /// `git status`
     Status,
+    /// `git subtree` (solo `split -P tareas <sha>`: crea commits, no mueve
+    /// ninguna rama; la historia de `tc2 actualizar`, ADR F1-12 punto 3)
+    Subtree,
+    /// `git switch` (solo `switch -q <rama>`: ni crea ni descarta)
+    Switch,
     /// `git tag`
     Tag,
     /// `git update-index` (solo con indice temporal)
@@ -110,6 +115,8 @@ impl Subcomando {
             Self::Show => "show",
             Self::ShowRef => "show-ref",
             Self::Status => "status",
+            Self::Subtree => "subtree",
+            Self::Switch => "switch",
             Self::Tag => "tag",
             Self::UpdateIndex => "update-index",
             Self::UpdateRef => "update-ref",
@@ -126,6 +133,25 @@ impl Subcomando {
     }
 }
 
+/// Las ramas de tc2 que [`Git::borrar_rama`] puede borrar.
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+pub enum RamaPropia {
+    /// La rama de estado ([`crate::huella::RAMA_ESTADO`]).
+    Estado,
+    /// La rama de `tc2 actualizar` ([`crate::huella::RAMA_FORMATO_2`]).
+    Formato2,
+}
+
+impl RamaPropia {
+    /// Nombre de la rama, sin `refs/heads/`.
+    pub fn nombre(self) -> &'static str {
+        match self {
+            Self::Estado => crate::huella::RAMA_ESTADO,
+            Self::Formato2 => crate::huella::RAMA_FORMATO_2,
+        }
+    }
+}
+
 /// Prefijo de las unicas refs que puede escribir `update-ref` (pendientes y
 /// rechazadas de la rama de estado, F2-3). Nunca `refs/heads/*` (F1-4 D3).
 pub const PREFIJO_REFS_PROPIAS: &str = crate::huella::PREFIJO_REFS;
@@ -475,20 +501,25 @@ impl Git {
         })
     }
 
-    /// Borra la rama local de estado (`refs/heads/taskcodetwo/tareas`) si
-    /// sigue en `viejo`: `git update-ref -d <ref> <viejo>`. Es la unica
-    /// excepcion a «nunca `refs/heads/*`» (F1-4 D3) y solo la usa
-    /// `tc2 desinstalar --borrar-tareas` con el nombre exacto (F2-14, C7): la
-    /// ref la fija esta funcion, no quien llama, y con el valor viejo no se
-    /// borra un commit que no se ha visto.
-    pub fn borrar_rama_de_estado(&self, dir: &Path, viejo: &str) -> Result<SalidaGit, ErrorGit> {
+    /// Borra una rama propia de tc2 si sigue en `viejo`:
+    /// `git update-ref -d refs/heads/<rama> <viejo>`. Es la unica excepcion a
+    /// «nunca `refs/heads/*`» (F1-4 D3): la rama la fija [`RamaPropia`], no
+    /// quien llama, y con el valor viejo no se borra un commit que no se ha
+    /// visto. La usan `tc2 desinstalar --borrar-tareas` (F2-14, C7) y la
+    /// vuelta atras de `tc2 actualizar` (ADR F1-12 punto 4).
+    pub fn borrar_rama(
+        &self,
+        dir: &Path,
+        rama: RamaPropia,
+        viejo: &str,
+    ) -> Result<SalidaGit, ErrorGit> {
         if !super::es_sha(viejo) {
             return Err(ErrorGit::Prohibido(
                 Mensaje::nuevo(&txt::ARGUMENTO_PROHIBIDO)
                     .con("argumento", format!("update-ref -d {viejo}")),
             ));
         }
-        let r = format!("refs/heads/{}", crate::huella::RAMA_ESTADO);
+        let r = format!("refs/heads/{}", rama.nombre());
         salida(
             self.comando(dir, Subcomando::UpdateRef, &["-d", &r, viejo], None)
                 .output(),
@@ -616,6 +647,16 @@ fn comprobar_argumentos(sub: Subcomando, args: &[&str]) -> Result<(), ErrorGit>
     if sub == Subcomando::UpdateRef && !forma_de_update_ref(args) {
         return prohibido(&args.join(" "));
     }
+    if sub == Subcomando::Subtree
+        && !matches!(args, ["split", "-P", "tareas", sha] if super::es_sha(sha))
+    {
+        return prohibido(&args.join(" "));
+    }
+    if sub == Subcomando::Switch
+        && !matches!(args, ["-q", rama] if !rama.is_empty() && !rama.starts_with('-'))
+    {
+        return prohibido(&args.join(" "));
+    }
     Ok(())
 }
 
@@ -1075,16 +1116,59 @@ mod tests {
         assert!(matches!(r, Err(ErrorGit::Lanzar(_))), "{r:?}");
     }
 
-    /// TASK-153 (MEN-3 de la revision 1): el borrado de la rama de estado
+    /// TASK-153 (MEN-3 de la revision 1): el borrado de una rama propia
     /// solo sale con un SHA completo; con otro valor ni se lanza git.
     #[test]
-    fn borrar_rama_de_estado_exige_un_sha() {
+    fn borrar_rama_exige_un_sha() {
         let git = git_sin_binario();
-        for malo in ["", "abc", "HEAD", &"A".repeat(40), &"a".repeat(41)] {
-            let r = git.borrar_rama_de_estado(Path::new("."), malo);
-            assert!(matches!(r, Err(ErrorGit::Prohibido(_))), "{malo}: {r:?}");
+        for rama in [RamaPropia::Estado, RamaPropia::Formato2] {
+            for malo in ["", "abc", "HEAD", &"A".repeat(40), &"a".repeat(41)] {
+                let r = git.borrar_rama(Path::new("."), rama, malo);
+                assert!(matches!(r, Err(ErrorGit::Prohibido(_))), "{malo}: {r:?}");
+            }
+            let r = git.borrar_rama(Path::new("."), rama, &"a".repeat(40));
+            assert!(matches!(r, Err(ErrorGit::Lanzar(_))), "{r:?}");
+        }
+        assert_eq!(RamaPropia::Estado.nombre(), "taskcodetwo/tareas");
+        assert_eq!(RamaPropia::Formato2.nombre(), "actualizar/formato-2");
+    }
+
+    /// TASK-064b: `subtree` solo como `split -P tareas <sha>` y `switch`
+    /// solo como `switch -q <rama>`; cualquier otra forma no lanza git.
+    #[test]
+    fn subtree_y_switch_solo_en_su_forma() {
+        let git = git_sin_binario();
+        let sha = "a".repeat(40);
+        let malos: [(Subcomando, Vec<&str>); 12] = [
+            (Subcomando::Subtree, vec!["split", "-P", "tareas"]),
+            (Subcomando::Subtree, vec!["split", "-P", "otra", &sha]),
+            (Subcomando::Subtree, vec!["split", "-P", "tareas", "HEAD"]),
+            (
+                Subcomando::Subtree,
+                vec!["split", "-P", "tareas", &sha, "--rejoin"],
+            ),
+            (Subcomando::Subtree, vec!["add", "-P", "tareas", &sha]),
+            (
+                Subcomando::Subtree,
+                vec!["push", "-P", "tareas", "origin", "x"],
+            ),
+            (Subcomando::Switch, vec!["-c", "x"]),
+            (Subcomando::Switch, vec!["-q", "-C"]),
+            (Subcomando::Switch, vec!["-q", "x", "--discard-changes"]),
+            (Subcomando::Switch, vec!["-f", "x"]),
+            (Subcomando::Switch, vec!["x"]),
+            (Subcomando::Switch, vec!["-q", ""]),
+        ];
+        for (sub, args) in malos {
+            let r = git.ejecutar(Path::new("."), sub, &args);
+            assert!(matches!(r, Err(ErrorGit::Prohibido(_))), "{args:?}: {r:?}");
+        }
+        for (sub, args) in [
+            (Subcomando::Subtree, vec!["split", "-P", "tareas", &sha]),
+            (Subcomando::Switch, vec!["-q", "develop"]),
+        ] {
+            let r = git.ejecutar(Path::new("."), sub, &args);
+            assert!(matches!(r, Err(ErrorGit::Lanzar(_))), "{args:?}: {r:?}");
         }
-        let r = git.borrar_rama_de_estado(Path::new("."), &"a".repeat(40));
-        assert!(matches!(r, Err(ErrorGit::Lanzar(_))), "{r:?}");
     }
 }
diff --git a/crates/tc2/src/huella.rs b/crates/tc2/src/huella.rs
index 36cb1e8d..3b785056 100644
--- a/crates/tc2/src/huella.rs
+++ b/crates/tc2/src/huella.rs
@@ -34,6 +34,10 @@ pub const NOMBRE: &str = nombre!();
 /// Rama huerfana del estado (ADR F1-1 con el nombre de F1-12 D1a).
 pub const RAMA_ESTADO: &str = concat!(nombre!(), "/tareas");
 
+/// Rama que deja `tc2 actualizar` con el proyecto en formato 2 (ADR F1-12
+/// punto 4): la persona la integra cuando quiere.
+pub const RAMA_FORMATO_2: &str = "actualizar/formato-2";
+
 /// Prefijo de las unicas refs que escribe la 2.0 (y `update-ref` acepta).
 pub const PREFIJO_REFS: &str = concat!("refs/", nombre!(), "/");
 
diff --git a/crates/tc2/src/i18n/catalogo/actualizar.rs b/crates/tc2/src/i18n/catalogo/actualizar.rs
index 3dd7f717..f82e0e80 100644
--- a/crates/tc2/src/i18n/catalogo/actualizar.rs
+++ b/crates/tc2/src/i18n/catalogo/actualizar.rs
@@ -86,6 +86,22 @@ crate::i18n::textos! {
         es: "tiene que ser un mapa YAML con las claves de la config de la 2.0 (verificacion, derivados...)",
         en: "it has to be a YAML map with the keys of the 2.0 config (verificacion, derivados...)",
     }
+    CONFIG_016 {
+        es: "la config de la 0.16 no vale, y la 0.16 tampoco arranca con ella: {error}",
+        en: "the 0.16 config is not valid, and 0.16 does not start with it either: {error}",
+    }
+    CONFIG_016_SIN_DOS_PUNTOS {
+        es: "linea {linea}: falta \":\" en \"{texto}\"",
+        en: "line {linea}: missing \":\" in \"{texto}\"",
+    }
+    CONFIG_016_CLAVE_VACIA {
+        es: "linea {linea}: la clave esta vacia",
+        en: "line {linea}: the key is empty",
+    }
+    CONFIG_016_REPETIDA {
+        es: "linea {linea}: la clave \"{clave}\" esta repetida",
+        en: "line {linea}: the key \"{clave}\" is repeated",
+    }
     CONFIG_CLAVE {
         es: "con la traduccion de la 0.16, {clave}: {error}",
         en: "with the 0.16 translation, {clave}: {error}",
diff --git a/crates/tc2/src/migrar.rs b/crates/tc2/src/migrar.rs
index aae96631..7f165532 100644
--- a/crates/tc2/src/migrar.rs
+++ b/crates/tc2/src/migrar.rs
@@ -282,12 +282,12 @@ fn movimientos(vista: &Vista<'_>, plan: &mut Plan) -> Result<Vec<Accion>, Inform
 /// retirar o conservar, [`formato2::destino`]) y la de `formato: 2`, con el
 /// hash de la config que se escribira (`convertida`) o `a-declarar` si el
 /// proyecto no ha dado la suya (`--config`, TASK-064a).
-fn config(texto: Option<&str>, convertida: Option<&str>) -> Vec<Accion> {
-    let mut v: Vec<Accion> = formato2::plana_016(texto.unwrap_or_default())
-        .into_iter()
+fn config(plana: &[(String, serde_json::Value)], convertida: Option<&str>) -> Vec<Accion> {
+    let mut v: Vec<Accion> = plana
+        .iter()
         .map(|(k, _)| {
             let ruta = format!("{CONFIG}#{k}");
-            match formato2::destino(&k) {
+            match formato2::destino(k) {
                 formato2::Destino::Renombrar(a) => {
                     Accion::nueva(ruta, "config", "renombrar").con("a", a.join("."))
                 }
@@ -438,12 +438,19 @@ pub fn planificar(
         }
         _ => {}
     }
+    // La 0.16 rechaza su config si una linea no vale (TASK-064b): migrarla
+    // tal cual inventaria claves que la 0.16 nunca leyo.
+    let plana = formato2::plana_016(texto_config.as_deref().unwrap_or_default()).map_err(|e| {
+        Informe::nuevo(NOMBRE, Resultado::Rechazada)
+            .con("motivo", "config-016")
+            .diagnostico(crate::i18n::Mensaje::nuevo(&txt::CONFIG_016).con_mensaje("error", e))
+    })?;
     let convertida = declarada
         .map(|d| formato2::config(texto_config.as_deref().unwrap_or_default(), d))
         .transpose()
         .map_err(config_invalida)?;
     let mut acciones = movimientos(&vista, &mut plan)?;
-    acciones.extend(config(texto_config.as_deref(), convertida.as_deref()));
+    acciones.extend(config(&plana, convertida.as_deref()));
     let sucio = arbol_sucio(g, &principal)?;
     if sucio > 0 {
         plan.precondiciones += 1;
diff --git a/crates/tc2/src/migrar/formato2.rs b/crates/tc2/src/migrar/formato2.rs
index acfbd31f..6bc47c57 100644
--- a/crates/tc2/src/migrar/formato2.rs
+++ b/crates/tc2/src/migrar/formato2.rs
@@ -50,16 +50,42 @@ pub fn tarea(v1: &TareaV1, cuerpo: &str, estado: &str, motivo: Option<String>) -
     Tarea::desde_v1(v1, estado, motivo).escribir(&Cuerpo::leer(cuerpo))
 }
 
-/// Las claves de primer nivel de la config plana de la 0.16 con su valor
-/// como lo lee la 0.16 ([`valor_016`]). `formato` lo pone la conversion.
-pub fn plana_016(texto: &str) -> Vec<(String, Value)> {
-    texto
-        .lines()
-        .filter(|l| !l.starts_with([' ', '\t', '#', '-']))
-        .filter_map(|l| l.split_once(':'))
-        .map(|(k, v)| (k.trim().to_owned(), valor_016(v.trim())))
-        .filter(|(k, _)| !k.is_empty() && k != "formato")
-        .collect()
+/// Las claves de la config plana de la 0.16 con su valor, linea a linea
+/// como `parseBloqueClaveValor` y `parsearConfig` de la 0.16 (notas N-1 a
+/// N-4 de la ronda 4 de TASK-064a): una linea vacia o que empieza por `#`
+/// (tras quitar los blancos y el BOM) no cuenta; cualquier otra, sangrada o
+/// no, es `clave: valor` y la clave va hasta el primer `:`. Una linea sin
+/// `:`, con la clave vacia o con una clave repetida es un error, porque la
+/// 0.16 tampoco arranca con ella (la 0.16 solo rechaza repetidas las claves
+/// que conoce; aqui todas, porque la conversion no sabria cual vale).
+/// `formato` lo pone la conversion.
+pub fn plana_016(texto: &str) -> Result<Vec<(String, Value)>, Mensaje> {
+    let blanco = |c: char| c.is_whitespace() || c == '\u{feff}';
+    let mut claves: Vec<(String, Value)> = Vec::new();
+    for (n, linea) in texto.lines().enumerate() {
+        let recortada = linea.trim_matches(blanco);
+        if recortada.is_empty() || recortada.starts_with('#') {
+            continue;
+        }
+        let numero = (n + 1).to_string();
+        let Some((k, v)) = linea.split_once(':') else {
+            return Err(Mensaje::nuevo(&txt::CONFIG_016_SIN_DOS_PUNTOS)
+                .con("linea", numero)
+                .con("texto", recortada));
+        };
+        let k = k.trim_matches(blanco);
+        if k.is_empty() {
+            return Err(Mensaje::nuevo(&txt::CONFIG_016_CLAVE_VACIA).con("linea", numero));
+        }
+        if claves.iter().any(|(c, _)| c == k) {
+            return Err(Mensaje::nuevo(&txt::CONFIG_016_REPETIDA)
+                .con("linea", numero)
+                .con("clave", k));
+        }
+        claves.push((k.to_owned(), valor_016(v.trim_matches(blanco))));
+    }
+    claves.retain(|(k, _)| k != "formato");
+    Ok(claves)
 }
 
 /// Un valor de la config plana con las reglas del lector de la 0.16, el
@@ -165,7 +191,7 @@ pub fn config(texto_016: &str, declarada: &str) -> Result<String, Mensaje> {
         _ => return Err(Mensaje::nuevo(&txt::CONFIG_NO_MAPA)),
     };
     m.remove("formato");
-    for (k, valor) in plana_016(texto_016) {
+    for (k, valor) in plana_016(texto_016)? {
         match destino(&k) {
             Destino::Renombrar(ruta) => poner_si_falta(&mut m, ruta, valor),
             Destino::Retirar => {}
@@ -294,20 +320,32 @@ mod tests {
     #[test]
     fn plana_016_lee_como_la_016() {
         let s = |x: &str| Value::from(x);
-        let t = "# c\ncomando_verificacion: \"scripts\\verificar.bat\"\n  sangrada: x\nmodo_flujo: manual\nformato: 1\ntope_rondas: 3\n";
+        // N-1 y N-3 de la ronda 4 de TASK-064a: el BOM se quita, una linea
+        // sangrada es una clave y los comentarios sangrados no cuentan.
+        let t = "\u{feff}# c\ncomando_verificacion: \"scripts\\verificar.bat\"\n  sangrada: x\n\t# otro\n\nmodo_flujo: manual\nformato: 1\ntope_rondas: 3\n";
         assert_eq!(
-            plana_016(t),
+            plana_016(t).unwrap_or_default(),
             vec![
                 (
                     "comando_verificacion".to_owned(),
                     s("scripts\\verificar.bat")
                 ),
+                ("sangrada".to_owned(), s("x")),
                 ("modo_flujo".to_owned(), s("manual")),
                 ("tope_rondas".to_owned(), Value::from(3)),
             ]
         );
-        let valores =
-            |t: &str| -> Vec<Value> { plana_016(t).into_iter().map(|(_, v)| v).collect() };
+        assert_eq!(
+            plana_016("\u{feff}modo_flujo: manual\n").unwrap_or_default(),
+            vec![("modo_flujo".to_owned(), s("manual"))]
+        );
+        let valores = |t: &str| -> Vec<Value> {
+            plana_016(t)
+                .unwrap_or_default()
+                .into_iter()
+                .map(|(_, v)| v)
+                .collect()
+        };
         // Tipos (MEN-1 de la ronda 1): entre comillas es texto.
         assert_eq!(
             valores("a: \"true\"\nb: \"123\"\nc: 0123\nd: -4\ne: ~\nf: null\ng:\nh: false\n"),
@@ -325,8 +363,18 @@ mod tests {
         // Comentarios: tras la comilla de cierre o tras ` #` sin comillas
         // (NUEVO-1 de la ronda 2); `x#y` no lo es.
         assert_eq!(
-            valores("a: \"x\" # nota\nb: \"3\"#d\nc: manual # nota\nd: x#y\ne: \"a # b\" # c\n"),
-            vec![s("x"), s("3"), s("manual"), s("x#y"), s("a # b")]
+            valores(
+                "a: \"x\" # nota\nb: \"3\"#d\nc: manual # nota\nd: x#y\ne: \"a # b\" # c\nf: x  #  c\ng: +5\n"
+            ),
+            vec![
+                s("x"),
+                s("3"),
+                s("manual"),
+                s("x#y"),
+                s("a # b"),
+                s("x"),
+                s("+5")
+            ]
         );
         // Comillas dobles dentro (NUEVO-2 de la ronda 3): `\"` cierra solo
         // si no va escapada y luego es `"`; las simples se quedan.
@@ -343,9 +391,31 @@ mod tests {
         );
         // Listas en flujo, con comas dentro de comillas.
         assert_eq!(
-            valores("a: [x, \"y, z\"]\nb: []\n"),
-            vec![Value::from(vec!["x", "y, z"]), Value::Array(Vec::new())]
+            valores("a: [x, \"y, z\"]\nb: []\nc: [\"a\\\"b\", c]\n"),
+            vec![
+                Value::from(vec!["x", "y, z"]),
+                Value::Array(Vec::new()),
+                Value::from(vec!["a\"b", "c"])
+            ]
         );
+        // N-2 y N-4: lo que la 0.16 rechaza es un error con su linea.
+        for (texto, clave, linea) in [
+            (
+                "a: 1\nmodo_flujo manual\n",
+                &txt::CONFIG_016_SIN_DOS_PUNTOS,
+                "2",
+            ),
+            ("a: 1\n- x\n", &txt::CONFIG_016_SIN_DOS_PUNTOS, "2"),
+            ("  : x\n", &txt::CONFIG_016_CLAVE_VACIA, "1"),
+            ("m: a\nb: c\n  m: d\n", &txt::CONFIG_016_REPETIDA, "3"),
+        ] {
+            let r = plana_016(texto);
+            assert!(r.is_err(), "{texto:?}: {r:?}");
+            let Err(e) = r else { return };
+            assert_eq!(e.clave(), clave.clave, "{texto:?}");
+            let dice = e.texto(crate::i18n::Idioma::Es);
+            assert!(dice.starts_with(&format!("linea {linea}:")), "{dice}");
+        }
     }
 
     /// C1 y C2 de TASK-064a: la tarea convertida se lee como formato 2 con
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-064b/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-064b/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-064b/planificacion/brainstorm/peticion-unificador-1.md              | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-064b/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-064b/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-064b/planificacion/plan-final.md                                    | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-064b/tarea.md                                                       | 8 +++++++-
 7 files changed, 7 insertions(+), 1 deletion(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/actualizar_proyecto.rs"
````

````
crates/tc2/tests/actualizar_proyecto.rs | 29 +++++++++++++++++++++++++++++
 1 file changed, 29 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `nombre` (crates/tc2/src/git/puerto.rs:147) ~ `nombre` (crates/tc2/src/alta.rs:402), `nombre` (crates/tc2/src/auto/fase.rs:24), `nombre` (crates/tc2/src/carril.rs:39) y 58 mas
- `borrar_rama` (crates/tc2/src/git/puerto.rs:510) ~ `borrar_rama` (crates/tc2/src/desinstalar/proyecto.rs:402), `borrar_rama` (crates/tc2/tests/plataforma_e2e.rs:119), `borrar_rama` (crates/tc2/tests/plataforma_gitlab_e2e.rs:171)
- `config` (crates/tc2/src/migrar.rs:285) ~ `Config` (crates/tc2/src/config/mod.rs:47), `Config` (crates/tc2/src/doctor/capacidades.rs:260), `config` (crates/tc2/src/doctor/capacidades.rs:271) y 4 mas

