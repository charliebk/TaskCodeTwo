# Peticion de revision — TASK-163 (ronda 1)

- Tarea: TASK-163 — Regla 4D: Listas repetidas en verificacion, revision e i18n
- Rama revisada: fix/task-163-regla-4d-listas-repetidas-en-verificacio
- Rama base: develop
- Commit revisado (HEAD): 781a577710f11198874b3eda21f4228c5fc322c2
- Fecha: 2026-11-27
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-163 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-163/tarea.md
- tareas/03-en-revision/TASK-163/planificacion/
- crates/tc2/src/alta.rs
- crates/tc2/src/confianza/mod.rs
- crates/tc2/src/config/claves.rs
- crates/tc2/src/config/mod.rs
- crates/tc2/src/hallazgos/ronda.rs
- crates/tc2/src/i18n/catalogo/cli.rs
- crates/tc2/src/i18n/catalogo/mod.rs
- crates/tc2/src/i18n/catalogo/verificacion.rs
- crates/tc2/src/i18n/mod.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/plan/aprobar.rs
- crates/tc2/src/plan/guardar.rs
- crates/tc2/src/plan/operacion.rs
- crates/tc2/src/plan/plantillas.rs
- crates/tc2/src/verificacion/ejecutar.rs
- crates/tc2/src/verificacion/informe.rs

## Commits a revisar (git log develop..HEAD)

````
781a577 chore(TASK-163): autorrevision rust-wasm-reviewer
93f5c39 chore(TASK-163): resultado y autorrevision
f3f624b style(TASK-163): cargo fmt de 4D-66 y 4D-67
8c0bd94 fix(TASK-163): 4D-66 un solo lector de nombres de peticion en plantillas
2d28b19 fix(TASK-163): 4D-65 una sola regla del check revision-ia en CheckRun
ff4281d fix(TASK-163): 4D-64 perfiles de F1-7 en una sola fuente (config::Perfiles)
93663b4 fix(TASK-163): 4D-67 uso global generado de los USO de cada orden
c899587 fix(TASK-163): 4D-68 todos() generado de los modulos del catalogo
0cd2918 fix(TASK-163): 4D-69 un solo recorrido de huecos en i18n
a8a6206 chore(TASK-163): tarea en curso
````

## Diff de tu dominio (16 fichero(s) de 16; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/alta.rs b/crates/tc2/src/alta.rs
index d4181e0..f1e6714 100644
--- a/crates/tc2/src/alta.rs
+++ b/crates/tc2/src/alta.rs
@@ -217,7 +217,7 @@ pub fn entrada_de_args(args: &[String]) -> Result<Entrada, crate::contrato::Info
     let titulo = match titulos.as_slice() {
         [t] if titulo_valido(t) => (*t).clone(),
         [_] => return Err(uso("titulo-invalido", &tc::TITULO_INVALIDO)),
-        [] => return Err(uso("sin-titulo", &tc::USO_NEW)),
+        [] => return Err(uso("sin-titulo", &ti::USO_NEW_CAMPOS)),
         _ => return Err(uso("argumentos-de-mas", &tc::TITULO_ENTRE_COMILLAS)),
     };
     e.titulo = titulo;
diff --git a/crates/tc2/src/confianza/mod.rs b/crates/tc2/src/confianza/mod.rs
index 3f0ecba..7d0ade6 100644
--- a/crates/tc2/src/confianza/mod.rs
+++ b/crates/tc2/src/confianza/mod.rs
@@ -293,8 +293,11 @@ impl Calculo {
 /// tal como esta en el arbol de trabajo y en lo que ejecuta.
 pub fn orden(args: &[String]) -> Informe {
     let uso = || {
-        Informe::nuevo(NOMBRE, Resultado::Uso)
-            .diagnostico(Mensaje::nuevo(&t::USO_CONFIAR).con("claves", CLAVES.join(", ")))
+        Informe::nuevo(NOMBRE, Resultado::Uso).diagnostico(
+            Mensaje::nuevo(&t::CLAVES_CONFIABLES)
+                .con_mensaje("uso", &t::USO_CONFIAR)
+                .con("claves", CLAVES.join(", ")),
+        )
     };
     let [clave] = args else {
         return uso().con("motivo", "argumentos");
diff --git a/crates/tc2/src/config/claves.rs b/crates/tc2/src/config/claves.rs
index ec09a1a..a08b493 100644
--- a/crates/tc2/src/config/claves.rs
+++ b/crates/tc2/src/config/claves.rs
@@ -4,6 +4,7 @@
 
 use serde_json::{Map, Value, json};
 
+use super::Perfiles;
 use crate::carril::Carril;
 use crate::i18n::catalogo::config as t;
 use crate::i18n::{Idioma, Texto};
@@ -254,10 +255,10 @@ fn verificacion() -> Nodo {
         Campo::obligatorio(
             "perfiles",
             Nodo::Objeto(vec![
-                perfil("rapida", false, false),
-                perfil("impacto", false, false),
-                perfil("completa", true, true),
-                perfil("pesada", true, false),
+                perfil(Perfiles::RAPIDA, false, false),
+                perfil(Perfiles::IMPACTO, false, false),
+                perfil(Perfiles::COMPLETA, true, true),
+                perfil(Perfiles::PESADA, true, false),
             ]),
             "perfiles de F1-7; completa obligatoria",
         ),
diff --git a/crates/tc2/src/config/mod.rs b/crates/tc2/src/config/mod.rs
index a8edfbf..7ad96a6 100644
--- a/crates/tc2/src/config/mod.rs
+++ b/crates/tc2/src/config/mod.rs
@@ -124,6 +124,32 @@ pub struct Perfiles {
     pub pesada: Option<PerfilVerificacion>,
 }
 
+impl Perfiles {
+    /// Nombre del perfil `rapida`.
+    pub const RAPIDA: &'static str = "rapida";
+    /// Nombre del perfil `impacto`.
+    pub const IMPACTO: &'static str = "impacto";
+    /// Nombre del perfil `completa`.
+    pub const COMPLETA: &'static str = "completa";
+    /// Nombre del perfil `pesada`.
+    pub const PESADA: &'static str = "pesada";
+    /// Perfiles de F1-7 (decision 4): unica lista de sus nombres.
+    pub const NOMBRES: [&'static str; 4] =
+        [Self::RAPIDA, Self::IMPACTO, Self::COMPLETA, Self::PESADA];
+
+    /// El perfil de ese nombre, si esta declarado. `None` si no lo esta o
+    /// si el nombre no es de F1-7.
+    pub fn de(&self, nombre: &str) -> Option<&PerfilVerificacion> {
+        match nombre {
+            Self::RAPIDA => self.rapida.as_ref(),
+            Self::IMPACTO => self.impacto.as_ref(),
+            Self::COMPLETA => Some(&self.completa),
+            Self::PESADA => self.pesada.as_ref(),
+            _ => None,
+        }
+    }
+}
+
 /// Un perfil de `verificacion`.
 #[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
 #[serde(deny_unknown_fields)]
@@ -616,6 +642,34 @@ fn texto_de_base(git: &Git, dir: &Path) -> Paso<String> {
 mod tests {
     use super::*;
 
+    /// 4D-64: cada nombre de `NOMBRES` lleva a su campo, lo que no es de
+    /// F1-7 no da perfil y el uso de `verificar` lista los mismos nombres.
+    #[test]
+    fn perfiles_una_sola_fuente() {
+        let p = |timeout| PerfilVerificacion {
+            timeout,
+            runner: None,
+        };
+        let perfiles = Perfiles {
+            rapida: Some(p(1)),
+            impacto: Some(p(2)),
+            completa: p(3),
+            pesada: Some(p(4)),
+        };
+        for (i, nombre) in Perfiles::NOMBRES.into_iter().enumerate() {
+            assert_eq!(
+                perfiles.de(nombre).map(|p| p.timeout as usize),
+                Some(i + 1),
+                "{nombre}"
+            );
+        }
+        assert_eq!(perfiles.de("x"), None);
+        let lista = Perfiles::NOMBRES.join("|");
+        let uso = &crate::i18n::catalogo::verificacion::USO_VERIFICAR;
+        assert!(uso.es.contains(&lista), "{}", uso.es);
+        assert!(uso.en.contains(&lista), "{}", uso.en);
+    }
+
     #[test]
     fn config_minima_da_los_valores_por_defecto() {
         assert_eq!(leer("---\nformato: 2\n"), Ok(Config::suelo()));
diff --git a/crates/tc2/src/hallazgos/ronda.rs b/crates/tc2/src/hallazgos/ronda.rs
index fee0639..ee6af38 100644
--- a/crates/tc2/src/hallazgos/ronda.rs
+++ b/crates/tc2/src/hallazgos/ronda.rs
@@ -101,6 +101,17 @@ impl CheckRun {
             .and_then(|o| o.title.as_deref())
             .unwrap_or_default()
     }
+
+    /// Si es un check `revision-ia` publicado por la App `origen`.
+    pub fn es_revision_de(&self, origen: u64) -> bool {
+        self.name == crate::revision::REVISION_IA
+            && self.app.as_ref().is_some_and(|a| a.id == origen)
+    }
+
+    /// Si ya termino y tiene `id` (un `id` 0 es que la API no lo dio).
+    pub fn terminado(&self) -> bool {
+        self.status == "completed" && self.id != 0
+    }
 }
 
 /// El check `revision-ia` de un commit que cuenta: el mas nuevo de ese
@@ -109,10 +120,8 @@ impl CheckRun {
 /// ronda siguiente (F6-6) mira todos los del commit ([`elegir`]).
 pub fn revision_de_origen(runs: Vec<CheckRun>, origen: u64) -> Option<CheckRun> {
     runs.into_iter()
-        .find(|r| {
-            r.name == crate::revision::REVISION_IA && r.app.as_ref().is_some_and(|a| a.id == origen)
-        })
-        .filter(|r| r.status == "completed" && r.id != 0)
+        .find(|r| r.es_revision_de(origen))
+        .filter(CheckRun::terminado)
 }
 
 /// El modo de una ronda leido del resumen de su check: la linea `Ronda N
@@ -156,12 +165,7 @@ pub struct Eleccion {
 pub fn elegir(commits: Vec<Vec<CheckRun>>, origen: u64) -> Eleccion {
     let mut ligera_pendiente = false;
     for mut runs in commits {
-        runs.retain(|r| {
-            r.name == crate::revision::REVISION_IA
-                && r.app.as_ref().is_some_and(|a| a.id == origen)
-                && r.status == "completed"
-                && r.id != 0
-        });
+        runs.retain(|r| r.es_revision_de(origen) && r.terminado());
         runs.sort_by_key(|r| std::cmp::Reverse(r.id));
         for r in runs {
             if !matches!(
@@ -517,6 +521,30 @@ mod tests {
         assert_eq!(anterior(&c, vec![cerrado]), None);
     }
 
+    /// 4D-65: `revision_de_origen` y `elegir` comparten la regla del check
+    /// que cuenta. El mas nuevo en curso tapa al terminado anterior en
+    /// `revision_de_origen` (F6-5) y `elegir` lo salta; un `id` 0 no cuenta
+    /// en ninguna de las dos.
+    #[test]
+    fn una_sola_regla_del_check_revision_ia() {
+        let rojo = "revision-ia: rojo (ronda=1 criticos=0 importantes=1 menores=0)";
+        let en_curso = vec![
+            check(9, 7, rojo, "in_progress"),
+            check(8, 7, rojo, "completed"),
+        ];
+        assert_eq!(revision_de_origen(en_curso.clone(), 7), None);
+        assert_eq!(elegir(vec![en_curso], 7).check.map(|c| c.id), Some(8));
+        let sin_id = vec![check(0, 7, rojo, "completed")];
+        assert_eq!(revision_de_origen(sin_id.clone(), 7), None);
+        assert_eq!(elegir(vec![sin_id], 7).check, None);
+        let terminado = vec![check(8, 7, rojo, "completed")];
+        assert_eq!(
+            revision_de_origen(terminado.clone(), 7).map(|c| c.id),
+            Some(8)
+        );
+        assert_eq!(revision_de_origen(terminado, 99), None);
+    }
+
     /// 4D-06: `anterior` acepta el SHA de un repo SHA-256 (64), igual que
     /// `desde`, y rechaza el que viene en mayusculas.
     #[test]
diff --git a/crates/tc2/src/i18n/catalogo/cli.rs b/crates/tc2/src/i18n/catalogo/cli.rs
index c941eb5..4a28e69 100644
--- a/crates/tc2/src/i18n/catalogo/cli.rs
+++ b/crates/tc2/src/i18n/catalogo/cli.rs
@@ -10,8 +10,8 @@ crate::i18n::textos! {
         en: "tc2: could not write the output: {error}",
     }
     USO {
-        es: "Uso: tc2 --version | tc2 guardar [--json] \"<mensaje>\" <rutas...> | tc2 actualizar-rama [--json] | tc2 new [--json] \"<titulo>\" [campos] | tc2 import [--json] [--simular] [--sprint <N>] <fichero> | tc2 next [--json] | tc2 roadmap [--comparar | --escribir] [--json] | tc2 status [--json] | tc2 board [--sin-plataforma] [--json] | tc2 start [--json] TASK-NNN | tc2 descartar [--json] TASK-NNN \"<motivo>\" | tc2 pausa [--json] TASK-NNN | tc2 reanudar [--json] TASK-NNN | tc2 liberar [--json] TASK-NNN | tc2 reasignar [--json] TASK-NNN <login> | tc2 plan [--json] TASK-NNN [--carril <carril>] | tc2 plan guardar [--json] TASK-NNN <destino> <fichero> | tc2 approve [--json] TASK-NNN [--pedir-cambios <fichero>] | tc2 approve [--json] --hito <n> | tc2 review [--json] TASK-NNN | tc2 revisoras [--json] --rutas <fichero|-> [opciones] | tc2 hallazgos [--json] (validar --respuesta <fichero> --diff <fichero> --revisora <id> [opciones] | instrucciones) | tc2 estimar [--json] [TASK-NNN | --error TASK-NNN] | tc2 version [--json] | tc2 compatible [--json] --protocolo <A-B> | tc2 actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json] | tc2 identidad [--json] | tc2 confiar [--json] <clave> | tc2 verificar [--json] --perfil <perfil> [--hook] | tc2 init [--simular] [--json] | tc2 doctor [--json] | tc2 desinstalar (--maquina | --proyecto) [--simular] [--config] [--borrar-tareas <rama>] [--json]",
-        en: "Usage: tc2 --version | tc2 guardar [--json] \"<message>\" <paths...> | tc2 actualizar-rama [--json] | tc2 new [--json] \"<title>\" [fields] | tc2 import [--json] [--simular] [--sprint <N>] <file> | tc2 next [--json] | tc2 roadmap [--comparar | --escribir] [--json] | tc2 status [--json] | tc2 board [--sin-plataforma] [--json] | tc2 start [--json] TASK-NNN | tc2 descartar [--json] TASK-NNN \"<reason>\" | tc2 pausa [--json] TASK-NNN | tc2 reanudar [--json] TASK-NNN | tc2 liberar [--json] TASK-NNN | tc2 reasignar [--json] TASK-NNN <login> | tc2 plan [--json] TASK-NNN [--carril <lane>] | tc2 plan guardar [--json] TASK-NNN <destination> <file> | tc2 approve [--json] TASK-NNN [--pedir-cambios <file>] | tc2 approve [--json] --hito <n> | tc2 review [--json] TASK-NNN | tc2 revisoras [--json] --rutas <file|-> [options] | tc2 hallazgos [--json] (validar --respuesta <file> --diff <file> --revisora <id> [options] | instrucciones) | tc2 estimar [--json] [TASK-NNN | --error TASK-NNN] | tc2 version [--json] | tc2 compatible [--json] --protocolo <A-B> | tc2 actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json] | tc2 identidad [--json] | tc2 confiar [--json] <key> | tc2 verificar [--json] --perfil <profile> [--hook] | tc2 init [--simular] [--json] | tc2 doctor [--json] | tc2 desinstalar (--maquina | --proyecto) [--simular] [--config] [--borrar-tareas <branch>] [--json]",
+        es: "Uso: tc2 --version | tc2 {ordenes}",
+        en: "Usage: tc2 --version | tc2 {ordenes}",
     }
     FALTA_LA_ORDEN {
         es: "tc2: falta la orden. {uso}",
@@ -37,10 +37,6 @@ crate::i18n::textos! {
         es: "el titulo no puede estar vacio ni llevar saltos de linea, tabuladores ni otros caracteres de control",
         en: "the title cannot be empty or contain line breaks, tabs or other control characters",
     }
-    USO_NEW {
-        es: "uso: new [--json] \"<titulo>\"",
-        en: "usage: new [--json] \"<title>\"",
-    }
     TITULO_ENTRE_COMILLAS {
         es: "pon el titulo entre comillas: new [--json] \"<titulo>\"",
         en: "put the title in quotes: new [--json] \"<title>\"",
diff --git a/crates/tc2/src/i18n/catalogo/mod.rs b/crates/tc2/src/i18n/catalogo/mod.rs
index 17e6252..52668a1 100644
--- a/crates/tc2/src/i18n/catalogo/mod.rs
+++ b/crates/tc2/src/i18n/catalogo/mod.rs
@@ -1,62 +1,54 @@
 //! Catalogo de mensajes, un modulo por zona del codigo: cada carpeta de
 //! `src/` escribe sus entradas en el suyo y no se pisan.
 
-pub mod actualizar;
-pub mod ciclo;
-pub mod cli;
-pub mod comun;
-pub mod config;
-pub mod desinstalar;
-pub mod doctor;
-pub mod estado;
-pub mod estimacion;
-pub mod git;
-pub mod hallazgos;
-pub mod identidad;
-pub mod importar;
-pub mod init;
-pub mod plan;
-pub mod plataforma;
-pub mod progreso;
-pub mod revision;
-pub mod roadmap;
-pub mod seleccion;
-pub mod siguiente;
-pub mod tablero;
-pub mod toma;
-pub mod verificacion;
-
 use super::Texto;
 
-/// Todas las entradas del catalogo.
-pub fn todos() -> impl Iterator<Item = &'static Texto> {
-    [
-        actualizar::TODOS,
-        ciclo::TODOS,
-        cli::TODOS,
-        comun::TODOS,
-        config::TODOS,
-        desinstalar::TODOS,
-        doctor::TODOS,
-        estado::TODOS,
-        estimacion::TODOS,
-        git::TODOS,
-        hallazgos::TODOS,
-        identidad::TODOS,
-        importar::TODOS,
-        init::TODOS,
-        plan::TODOS,
-        plataforma::TODOS,
-        progreso::TODOS,
-        revision::TODOS,
-        roadmap::TODOS,
-        seleccion::TODOS,
-        siguiente::TODOS,
-        tablero::TODOS,
-        toma::TODOS,
-        verificacion::TODOS,
-    ]
-    .into_iter()
-    .flatten()
-    .copied()
+/// Declara los modulos del catalogo y genera `todos()` desde la misma lista:
+/// un modulo declarado entra solo en el recorrido de `catalogo_completo`.
+macro_rules! modulos {
+    ($($modulo:ident),* $(,)?) => {
+        $(pub mod $modulo;)*
+
+        /// Todas las entradas del catalogo.
+        pub fn todos() -> impl Iterator<Item = &'static Texto> {
+            [$($modulo::TODOS),*].into_iter().flatten().copied()
+        }
+    };
 }
+
+/// El uso de cada orden: las entradas cuyo nombre empieza por `USO_`, en el
+/// orden del catalogo. Es la fuente del uso global de `tc2`.
+pub fn usos() -> impl Iterator<Item = &'static Texto> {
+    todos().filter(|t| {
+        t.clave
+            .rsplit_once("::")
+            .is_some_and(|(_, nombre)| nombre.starts_with("USO_"))
+    })
+}
+
+modulos!(
+    actualizar,
+    ciclo,
+    cli,
+    comun,
+    config,
+    desinstalar,
+    doctor,
+    estado,
+    estimacion,
+    git,
+    hallazgos,
+    identidad,
+    importar,
+    init,
+    plan,
+    plataforma,
+    progreso,
+    revision,
+    roadmap,
+    seleccion,
+    siguiente,
+    tablero,
+    toma,
+    verificacion,
+);
diff --git a/crates/tc2/src/i18n/catalogo/verificacion.rs b/crates/tc2/src/i18n/catalogo/verificacion.rs
index f497314..f3535b8 100644
--- a/crates/tc2/src/i18n/catalogo/verificacion.rs
+++ b/crates/tc2/src/i18n/catalogo/verificacion.rs
@@ -3,8 +3,12 @@
 
 crate::i18n::textos! {
     USO_CONFIAR {
-        es: "uso: confiar [--json] <clave> (se pueden confiar: {claves})",
-        en: "usage: confiar [--json] <key> (keys that can be trusted: {claves})",
+        es: "uso: confiar [--json] <clave>",
+        en: "usage: confiar [--json] <key>",
+    }
+    CLAVES_CONFIABLES {
+        es: "{uso} (se pueden confiar: {claves})",
+        en: "{uso} (keys that can be trusted: {claves})",
     }
     CLAVE_DESCONOCIDA {
         es: "tc2 no sabe confiar la clave «{clave}»: las que se pueden confiar son {claves}",
diff --git a/crates/tc2/src/i18n/mod.rs b/crates/tc2/src/i18n/mod.rs
index acce58e..db7d94d 100644
--- a/crates/tc2/src/i18n/mod.rs
+++ b/crates/tc2/src/i18n/mod.rs
@@ -149,37 +149,24 @@ impl Mensaje {
     pub fn texto(&self, idioma: Idioma) -> String {
         let plantilla = self.texto.en_idioma(idioma);
         let mut s = String::with_capacity(plantilla.len() + 16);
-        let mut resto = plantilla;
-        while let Some(ini) = resto.find('{') {
-            s.push_str(&resto[..ini]);
-            let tras = &resto[ini + 1..];
-            match tras.find('}') {
-                Some(fin) if es_nombre(&tras[..fin]) => {
-                    let nombre = &tras[..fin];
-                    match self.args.iter().find(|(n, _)| *n == nombre) {
-                        Some((_, Arg::Texto(t))) => s.push_str(t),
-                        Some((_, Arg::Mensaje(m))) => s.push_str(&m.texto(idioma)),
-                        None => {
-                            // Un hueco sin valor es un fallo de quien arma el
-                            // mensaje: en los tests (debug) revienta; en
-                            // release se deja visible, sin perder el resto.
-                            debug_assert!(
-                                false,
-                                "{}: falta el valor del hueco {{{nombre}}}",
-                                self.texto.clave
-                            );
-                            let _ = write!(s, "{{{nombre}}}");
-                        }
-                    }
-                    resto = &tras[fin + 1..];
+        recorrer(plantilla, |trozo| match trozo {
+            Trozo::Literal(t) => s.push_str(t),
+            Trozo::Hueco(nombre) => match self.args.iter().find(|(n, _)| *n == nombre) {
+                Some((_, Arg::Texto(t))) => s.push_str(t),
+                Some((_, Arg::Mensaje(m))) => s.push_str(&m.texto(idioma)),
+                None => {
+                    // Un hueco sin valor es un fallo de quien arma el
+                    // mensaje: en los tests (debug) revienta; en
+                    // release se deja visible, sin perder el resto.
+                    debug_assert!(
+                        false,
+                        "{}: falta el valor del hueco {{{nombre}}}",
+                        self.texto.clave
+                    );
+                    let _ = write!(s, "{{{nombre}}}");
                 }
-                _ => {
-                    s.push('{');
-                    resto = tras;
-                }
-            }
-        }
-        s.push_str(resto);
+            },
+        });
         s
     }
 }
@@ -197,20 +184,41 @@ fn es_nombre(t: &str) -> bool {
             .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
 }
 
-/// Huecos `{nombre}` de una plantilla, ordenados y sin repetir.
-pub fn huecos(plantilla: &str) -> Vec<&str> {
-    let mut v = Vec::new();
+/// Trozo de una plantilla: texto tal cual o un hueco `{nombre}`.
+enum Trozo<'a> {
+    Literal(&'a str),
+    Hueco(&'a str),
+}
+
+/// Unico recorrido de la sintaxis de huecos: entrega la plantilla en trozos,
+/// en orden. Una `{` que no abre un hueco valido sale como literal.
+fn recorrer<'a>(plantilla: &'a str, mut cada: impl FnMut(Trozo<'a>)) {
     let mut resto = plantilla;
     while let Some(ini) = resto.find('{') {
+        cada(Trozo::Literal(&resto[..ini]));
         let tras = &resto[ini + 1..];
         match tras.find('}') {
             Some(fin) if es_nombre(&tras[..fin]) => {
-                v.push(&tras[..fin]);
+                cada(Trozo::Hueco(&tras[..fin]));
                 resto = &tras[fin + 1..];
             }
-            _ => resto = tras,
+            _ => {
+                cada(Trozo::Literal("{"));
+                resto = tras;
+            }
         }
     }
+    cada(Trozo::Literal(resto));
+}
+
+/// Huecos `{nombre}` de una plantilla, ordenados y sin repetir.
+pub fn huecos(plantilla: &str) -> Vec<&str> {
+    let mut v = Vec::new();
+    recorrer(plantilla, |trozo| {
+        if let Trozo::Hueco(nombre) = trozo {
+            v.push(nombre);
+        }
+    });
     v.sort_unstable();
     v.dedup();
     v
@@ -291,6 +299,33 @@ mod tests {
             anidado.texto(Idioma::En),
             "push: {op} does not exist {x-y} {"
         );
+        // Bordes de la sintaxis: huecos pegados, llaves vacias, mayusculas y
+        // `{` al final. `texto` y `huecos` deben verlos igual.
+        static B: Texto = Texto {
+            clave: "prueba::B",
+            es: "{a}{b} {} {A} {",
+            en: "{b}{a} {} {A} {",
+        };
+        let b = Mensaje::nuevo(&B).con("a", "1").con("b", "2");
+        assert_eq!(b.texto(Idioma::Es), "12 {} {A} {");
+        assert_eq!(b.texto(Idioma::En), "21 {} {A} {");
+        assert_eq!(huecos(B.es), vec!["a", "b"]);
+        assert_eq!(huecos("{}"), Vec::<&str>::new());
+        assert_eq!(huecos("{A}"), Vec::<&str>::new());
+    }
+
+    /// 4D-67: cada `USO_*` lleva el prefijo de uso y no tiene huecos, porque
+    /// el uso global le quita el prefijo y lo copia tal cual.
+    #[test]
+    fn usos_con_prefijo_y_sin_huecos() {
+        let mut total = 0;
+        for t in catalogo::usos() {
+            total += 1;
+            assert!(t.es.starts_with("uso: "), "{}: {}", t.clave, t.es);
+            assert!(t.en.starts_with("usage: "), "{}: {}", t.clave, t.en);
+            assert!(huecos(t.es).is_empty(), "{}: tiene huecos", t.clave);
+        }
+        assert!(total > 20, "solo {total} usos en el catalogo");
     }
 
     /// Criterio de F2-8: falla si falta una traduccion. Que falte una de las
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index 8960e5c..6318a10 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -279,7 +279,7 @@ where
                 "{}
 ",
                 Mensaje::nuevo(&txt::FALTA_LA_ORDEN)
-                    .con_mensaje("uso", &txt::USO)
+                    .con("uso", uso_global(idioma))
                     .texto(idioma)
             ),
         },
@@ -291,13 +291,29 @@ where
 ",
                 Mensaje::nuevo(&txt::ORDEN_DESCONOCIDA)
                     .con("orden", otro.as_str())
-                    .con_mensaje("uso", &txt::USO)
+                    .con("uso", uso_global(idioma))
                     .texto(idioma)
             ),
         },
     }
 }
 
+/// Uso global de `tc2`: une el uso de cada orden (los `USO_*` del catalogo,
+/// sin su prefijo «uso: »), sin reescribirlo.
+fn uso_global(idioma: Idioma) -> String {
+    let ordenes: Vec<&str> = i18n::catalogo::usos()
+        .map(|t| {
+            let plantilla = t.en_idioma(idioma);
+            plantilla
+                .split_once(": ")
+                .map_or(plantilla, |(_, cuerpo)| cuerpo)
+        })
+        .collect();
+    Mensaje::nuevo(&txt::USO)
+        .con("ordenes", ordenes.join(" | tc2 "))
+        .texto(idioma)
+}
+
 /// El aviso de titulos parecidos va a stderr con codigo 0: es la unica
 /// excepcion a «diagnostico solo si falla» (F2-4b, D1).
 fn con_aviso(mut s: Salida, parecidas: &[alta::Parecida], idioma: Idioma) -> Salida {
@@ -1228,9 +1244,49 @@ mod tests {
                 assert_eq!(es.stdout, en.stdout, "{args:?}");
             }
         }
+        // D1 de TASK-163: un solo uso de `new`, el que lleva los campos.
         assert_eq!(
             ejecutar_en(Idioma::En, ["new"]).stderr,
-            "usage: new [--json] \"<title>\"\n"
+            format!("{}\n", i18n::catalogo::importar::USO_NEW_CAMPOS.en)
         );
     }
+
+    /// 4D-67: el uso global sale de los `USO_*` de cada orden, en los dos
+    /// idiomas; las cuatro que faltaban en el texto escrito a mano aparecen.
+    #[test]
+    fn uso_global_sale_de_los_uso() {
+        for (idioma, prefijo, completos) in [
+            (
+                Idioma::Es,
+                "tc2: falta la orden. Uso: tc2 --version | tc2 ",
+                ["confiar [--json] <clave> |", "seleccion [--json] TASK-NNN"],
+            ),
+            (
+                Idioma::En,
+                "tc2: missing command. Usage: tc2 --version | tc2 ",
+                ["confiar [--json] <key> |", "seleccion [--json] TASK-NNN"],
+            ),
+        ] {
+            let sin_orden = ejecutar_en(idioma, Vec::<&str>::new()).stderr;
+            assert!(sin_orden.starts_with(prefijo), "{sin_orden}");
+            let desconocida = ejecutar_en(idioma, ["no-existe"]).stderr;
+            let global = uso_global(idioma);
+            assert!(sin_orden.ends_with(&format!("{global}\n")), "{sin_orden}");
+            assert!(
+                desconocida.ends_with(&format!("{global}\n")),
+                "{desconocida}"
+            );
+            for orden in [
+                "tc2 doctor [--recursos]",
+                "tc2 init [--simular] [--aplicar-puertas]",
+                "status --seguir",
+                "tc2 seleccion ",
+            ]
+            .into_iter()
+            .chain(completos)
+            {
+                assert!(global.contains(orden), "{idioma:?}: falta «{orden}»");
+            }
+        }
+    }
 }
diff --git a/crates/tc2/src/plan/aprobar.rs b/crates/tc2/src/plan/aprobar.rs
index 2b71d6d..a3bd7ac 100644
--- a/crates/tc2/src/plan/aprobar.rs
+++ b/crates/tc2/src/plan/aprobar.rs
@@ -118,24 +118,18 @@ fn es_esqueleto(plan: &str, t: &Tarea, rutas: &[String]) -> bool {
 /// (`peticion-brainstorm-<rol>-<n>.md`), en el orden de [`roles::todos`].
 fn juegos_de_rondas(rutas: &[String], id: &str) -> Vec<Vec<Rol>> {
     let prefijo = p::ruta_brainstorm(id, "");
-    let mut por_ronda: std::collections::BTreeMap<&str, Vec<&str>> =
+    let mut por_ronda: std::collections::BTreeMap<u32, Vec<&str>> =
         std::collections::BTreeMap::new();
     for nombre in rutas.iter().filter_map(|r| r.strip_prefix(&prefijo)) {
-        let Some(resto) = nombre
-            .strip_prefix("peticion-")
-            .and_then(|n| n.strip_suffix(".md"))
-        else {
-            continue;
-        };
-        if let Some((rol, n)) = resto.rsplit_once('-') {
-            por_ronda.entry(n).or_default().push(rol);
+        if let Some(n) = p::ronda_de_peticion(nombre) {
+            por_ronda.entry(n).or_default().push(nombre);
         }
     }
     por_ronda
-        .values()
-        .map(|ids| {
+        .iter()
+        .map(|(&n, nombres)| {
             roles::todos()
-                .filter(|r| ids.contains(&r.id))
+                .filter(|r| nombres.contains(&p::nombre_peticion_rol(r, n).as_str()))
                 .copied()
                 .collect()
         })
@@ -686,6 +680,38 @@ mod tests {
         assert_eq!(juegos_de_rondas(&rutas, "TASK-001"), vec![dos]);
     }
 
+    /// 4D-66: `ronda_mayor` y `juegos_de_rondas` leen los nombres con la
+    /// misma regla: una peticion con ceros delante no es de ninguna ronda.
+    #[test]
+    fn ronda_mayor_y_juegos_coinciden_con_ceros_delante() {
+        let b = "TASK-001/planificacion/brainstorm/";
+        let rutas = vec![
+            format!("{b}peticion-brainstorm-arquitectura-1.md"),
+            format!("{b}peticion-plan-1.md"),
+            format!("{b}peticion-brainstorm-riesgos-01.md"),
+            format!("{b}peticion-plan-01.md"),
+            format!("{b}peticion-unificador-02.md"),
+        ];
+        let (ronda, peticiones, cerrada) = ronda_mayor(&rutas, "TASK-001");
+        assert_eq!(
+            (ronda, cerrada),
+            (1, false),
+            "ronda_mayor cuenta peticion-plan-01.md"
+        );
+        assert_eq!(
+            peticiones,
+            [
+                "peticion-brainstorm-arquitectura-1.md",
+                "peticion-plan-1.md"
+            ]
+        );
+        let arquitectura: Vec<Rol> = roles::todos()
+            .filter(|r| r.id == "brainstorm-arquitectura")
+            .copied()
+            .collect();
+        assert_eq!(juegos_de_rondas(&rutas, "TASK-001"), vec![arquitectura]);
+    }
+
     /// Los roles elegidos por dominio (F4-6): carril `fix` con la etiqueta
     /// `wasm` deja el esqueleto de arquitectura y rendimiento, un juego que
     /// `roles::seleccionar` no da. Solo lo reconoce la ronda de sus
diff --git a/crates/tc2/src/plan/guardar.rs b/crates/tc2/src/plan/guardar.rs
index abbbb8c..476eb06 100644
--- a/crates/tc2/src/plan/guardar.rs
+++ b/crates/tc2/src/plan/guardar.rs
@@ -41,9 +41,10 @@ pub fn destino_valido(destino: &str) -> Option<Option<String>> {
         .strip_prefix("/salida-")?
         .strip_suffix(".md")?;
     let (rol, n) = resto.rsplit_once('-')?;
-    let numero = !n.is_empty() && !n.starts_with('0') && n.bytes().all(|b| b.is_ascii_digit());
-    let conocido = roles::todos().any(|r| r.id == rol);
-    (numero && conocido && n.parse::<u32>().is_ok()).then(|| Some(format!("peticion-{rol}-{n}.md")))
+    let n = p::numero_de_ronda(n)?;
+    roles::todos()
+        .find(|r| r.id == rol)
+        .map(|r| Some(p::nombre_peticion_rol(r, n)))
 }
 
 /// Publicar `contenido` en `TASK-NNN/planificacion/<destino>`.
diff --git a/crates/tc2/src/plan/operacion.rs b/crates/tc2/src/plan/operacion.rs
index 4dcc6d6..4e57610 100644
--- a/crates/tc2/src/plan/operacion.rs
+++ b/crates/tc2/src/plan/operacion.rs
@@ -242,20 +242,16 @@ pub(super) fn ronda_mayor(rutas: &[String], id: &str) -> (u32, Vec<String>, bool
         .filter_map(|r| r.strip_prefix(&prefijo))
         .filter(|n| !n.contains('/'))
         .collect();
-    let numero = |n: &str| -> Option<u32> {
-        let resto = n
-            .strip_prefix("peticion-unificador-")
-            .or_else(|| n.strip_prefix("peticion-plan-"))?
-            .strip_suffix(".md")?;
-        (!resto.is_empty() && resto.bytes().all(|b| b.is_ascii_digit()))
-            .then(|| resto.parse().ok())
-            .flatten()
+    // Testigo de una ronda: la peticion del unificador o la de redaccion.
+    let testigo = |n: &str| -> Option<u32> {
+        p::ronda_de_peticion(n).filter(|&r| {
+            n == p::nombre_peticion_unificador(r) || n == p::nombre_peticion_redaccion(r)
+        })
     };
-    let r = nombres.iter().filter_map(|n| numero(n)).max().unwrap_or(0);
-    let sufijo = format!("-{r}.md");
+    let r = nombres.iter().filter_map(|n| testigo(n)).max().unwrap_or(0);
     let mut de_r: Vec<String> = nombres
         .iter()
-        .filter(|n| n.starts_with("peticion-") && n.ends_with(&sufijo))
+        .filter(|n| p::ronda_de_peticion(n) == Some(r))
         .map(|n| (*n).to_owned())
         .collect();
     de_r.sort();
diff --git a/crates/tc2/src/plan/plantillas.rs b/crates/tc2/src/plan/plantillas.rs
index 36cf667..58d6376 100644
--- a/crates/tc2/src/plan/plantillas.rs
+++ b/crates/tc2/src/plan/plantillas.rs
@@ -92,6 +92,26 @@ pub fn nombre_peticion_redaccion(ronda: u32) -> String {
     format!("peticion-plan-{ronda}.md")
 }
 
+/// El numero de ronda de un nombre de fichero: un entero positivo, sin
+/// ceros delante y que quepa en `u32`, como lo escriben los escritores de
+/// nombres.
+pub fn numero_de_ronda(n: &str) -> Option<u32> {
+    let digitos = !n.is_empty() && !n.starts_with('0') && n.bytes().all(|b| b.is_ascii_digit());
+    digitos.then(|| n.parse().ok()).flatten()
+}
+
+/// La ronda de un nombre de peticion, solo si sale identico de uno de sus
+/// escritores ([`nombre_peticion_rol`] con un rol de [`super::roles::todos`],
+/// [`nombre_peticion_unificador`] o [`nombre_peticion_redaccion`]).
+pub fn ronda_de_peticion(nombre: &str) -> Option<u32> {
+    let (_, n) = nombre.strip_suffix(".md")?.rsplit_once('-')?;
+    let n = numero_de_ronda(n)?;
+    let escrito = nombre == nombre_peticion_unificador(n)
+        || nombre == nombre_peticion_redaccion(n)
+        || super::roles::todos().any(|r| nombre_peticion_rol(r, n) == nombre);
+    escrito.then_some(n)
+}
+
 /// `cambios-pedidos-<ronda>.md`: lo que la persona pide cambiar del plan
 /// de esa ronda (`tc2 approve --pedir-cambios`). Es el testigo de que la
 /// ronda esta cerrada: el siguiente `plan` abre la siguiente (D1a de
@@ -402,6 +422,29 @@ mod tests {
         );
         assert_eq!(nombre_peticion_unificador(3), "peticion-unificador-3.md");
         assert_eq!(nombre_peticion_redaccion(1), "peticion-plan-1.md");
+        // 4D-66: el lector da la ronda de lo que escriben los escritores, y
+        // nada mas.
+        for n in [1, 2, 10, u32::MAX] {
+            for rol in super::super::roles::todos() {
+                assert_eq!(ronda_de_peticion(&nombre_peticion_rol(rol, n)), Some(n));
+            }
+            assert_eq!(ronda_de_peticion(&nombre_peticion_unificador(n)), Some(n));
+            assert_eq!(ronda_de_peticion(&nombre_peticion_redaccion(n)), Some(n));
+        }
+        for malo in [
+            "peticion-plan-01.md",
+            "peticion-plan-.md",
+            "peticion-plan-99999999999.md",
+            "peticion-plan-abc.md",
+            "peticion-otro-1.md",
+            "salida-brainstorm-arquitectura-1.md",
+        ] {
+            assert_eq!(ronda_de_peticion(malo), None, "{malo}");
+        }
+        for malo in ["01", "", "0", "99999999999", "abc", "-1", "+1"] {
+            assert_eq!(numero_de_ronda(malo), None, "{malo}");
+        }
+        assert_eq!(numero_de_ronda("10"), Some(10));
         assert_eq!(
             ruta_plan_final("TASK-001"),
             "TASK-001/planificacion/plan-final.md"
diff --git a/crates/tc2/src/verificacion/ejecutar.rs b/crates/tc2/src/verificacion/ejecutar.rs
index 4d474fc..d351968 100644
--- a/crates/tc2/src/verificacion/ejecutar.rs
+++ b/crates/tc2/src/verificacion/ejecutar.rs
@@ -24,7 +24,7 @@ use std::time::{Duration, Instant};
 
 use crate::Salida;
 use crate::confianza::{self, Estado};
-use crate::config::{PerfilVerificacion, Verificacion};
+use crate::config::{Perfiles, Verificacion};
 use crate::contrato::{Informe, Resultado};
 use crate::git::Git;
 use crate::i18n::catalogo::verificacion as t;
@@ -36,9 +36,6 @@ pub const NOMBRE: &str = "verificar";
 /// Clave de la configuracion que se confia y se ejecuta.
 pub const CLAVE: &str = "verificacion.comando";
 
-/// Perfiles de F1-7 (decision 4).
-pub const PERFILES: [&str; 4] = ["rapida", "impacto", "completa", "pesada"];
-
 /// Lineas de la salida del comando que `--hook` pasa al agente en rojo.
 const LINEAS_RESUMEN: usize = 15;
 
@@ -113,7 +110,7 @@ fn leer_argumentos(args: &[String]) -> Result<String, Informe> {
         }
     }
     perfil
-        .filter(|p| PERFILES.contains(&p.as_str()))
+        .filter(|p| Perfiles::NOMBRES.contains(&p.as_str()))
         .ok_or_else(uso)
 }
 
@@ -216,7 +213,7 @@ fn decidir_y_lanzar(
             Mensaje::nuevo(&t::SIN_VERIFICACION).con("ruta", crate::config::RUTA),
         ));
     };
-    let Some(p) = perfil_de(v, perfil) else {
+    let Some(p) = v.perfiles.de(perfil) else {
         return Err(rechazo(
             "sin-perfil",
             Mensaje::nuevo(&t::SIN_PERFIL)
@@ -269,7 +266,7 @@ fn decidir_y_lanzar(
             .con("resultado", "verde")
             .con("segundos", segundos),
         // F1-11 decision 8: en la rapida, agotar el presupuesto no es rojo.
-        Fin::Timeout if perfil == "rapida" => base(Resultado::Ok)
+        Fin::Timeout if perfil == Perfiles::RAPIDA => base(Resultado::Ok)
             .con("resultado", "excedido")
             .con("segundos", segundos),
         Fin::Timeout => base(Resultado::Rechazada)
@@ -294,16 +291,6 @@ fn decidir_y_lanzar(
     })
 }
 
-fn perfil_de<'a>(v: &'a Verificacion, perfil: &str) -> Option<&'a PerfilVerificacion> {
-    match perfil {
-        "rapida" => v.perfiles.rapida.as_ref(),
-        "impacto" => v.perfiles.impacto.as_ref(),
-        "completa" => Some(&v.perfiles.completa),
-        "pesada" => v.perfiles.pesada.as_ref(),
-        _ => None,
-    }
-}
-
 /// Como termino el comando.
 enum Fin {
     /// Con este codigo (`-1` si murio por una senal).
diff --git a/crates/tc2/src/verificacion/informe.rs b/crates/tc2/src/verificacion/informe.rs
index 0c2de59..0cd29ca 100644
--- a/crates/tc2/src/verificacion/informe.rs
+++ b/crates/tc2/src/verificacion/informe.rs
@@ -14,12 +14,11 @@
 
 use serde::Deserialize;
 
+use crate::config::Perfiles;
+
 /// Unica version del contrato que se lee.
 pub const VERSION: u32 = 1;
 
-/// Perfiles de F1-7 (decision 4).
-const PERFILES: [&str; 4] = ["rapida", "impacto", "completa", "pesada"];
-
 #[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
 #[serde(rename_all = "lowercase")]
 pub enum Resultado {
@@ -81,7 +80,7 @@ pub fn leer(texto: &str) -> Result<Informe, String> {
             informe.version
         ));
     }
-    if !PERFILES.contains(&informe.perfil.as_str()) {
+    if !Perfiles::NOMBRES.contains(&informe.perfil.as_str()) {
         return Err(format!(
             "informe de verificacion: perfil desconocido «{}»",
             informe.perfil
@@ -256,6 +255,11 @@ mod tests {
             ]
         );
         assert_eq!(esquema["properties"]["version"]["const"], VERSION);
+        // 4D-64: el esquema admite los mismos perfiles que el lector.
+        assert_eq!(
+            esquema["properties"]["perfil"]["enum"],
+            serde_json::json!(Perfiles::NOMBRES)
+        );
     }
 
     #[test]
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-163/tarea.md                                                     |  48 ----------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-163/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-163/planificacion/plan-final.md                 |   0
 tareas/02-en-curso/TASK-163/tarea.md                                                      | 146 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 146 insertions(+), 48 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `terminado` (crates/tc2/src/hallazgos/ronda.rs:112) ~ `terminada` (crates/tc2/tests/comun/tareas.rs:26), `terminada` (crates/tc2/tests/estimacion.rs:197)
- `todos` (crates/tc2/src/i18n/catalogo/mod.rs:13) ~ `todos` (crates/tc2/src/plan/roles.rs:177), `todos` (crates/tc2/src/seleccion/mod.rs:704)
- `recorrer` (crates/tc2/src/i18n/mod.rs:195) ~ `recorrer` (crates/tc2/src/desinstalar/texto.rs:204), `recorrer` (crates/tc2/tests/comun/instantanea.rs:18), `recorrer` (crates/tc2/tests/config.rs:48)
- `huecos` (crates/tc2/src/i18n/mod.rs:215) ~ `hueco` (crates/tc2/src/plan/heuristica.rs:85)

