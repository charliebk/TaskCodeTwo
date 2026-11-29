# Peticion de revision — TASK-119 (ronda 1)

- Tarea: TASK-119 — Seguimiento de F3-1: menores aceptados de tc2 init
- Rama revisada: fix/task-119-seguimiento-de-f3-1-menores-aceptados-de
- Rama base: develop
- Commit revisado (HEAD): 67752b811de5542bfcfc5cfc8864cebbafc9ea17
- Fecha: 2026-11-29
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-119 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-119/tarea.md
- tareas/03-en-revision/TASK-119/planificacion/
- crates/tc2/src/desinstalar/mod.rs
- crates/tc2/src/doctor/estado.rs
- crates/tc2/src/init/aplicar.rs
- crates/tc2/src/init/inventario.rs
- crates/tc2/src/init/mod.rs
- crates/tc2/src/instalacion.rs
- crates/tc2/tests/init.rs

## Commits a revisar (git log develop..HEAD)

````
67752b8 fix(TASK-119): resultado y autorrevision
7c4adaf fix(TASK-119): comillas y encadenado por shell, merge-base con error y separadores
be6d086 chore(TASK-119): tarea en curso
````

## Diff de tu dominio (7 fichero(s) de 7; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/desinstalar/mod.rs b/crates/tc2/src/desinstalar/mod.rs
index 7d39d31..5da0d50 100644
--- a/crates/tc2/src/desinstalar/mod.rs
+++ b/crates/tc2/src/desinstalar/mod.rs
@@ -30,7 +30,7 @@ use crate::git::Git;
 use crate::i18n::catalogo::comun::CAMBIO_DESDE_EL_PLAN;
 use crate::i18n::catalogo::desinstalar as txt;
 use crate::i18n::{Idioma, Mensaje};
-use crate::instalacion::{Entorno, Sistema};
+use crate::instalacion::{Entorno, Shell, Sistema};
 use crate::plan_dato::{self, externo, t};
 pub use puertos::{Maquina, MaquinaEnMemoria, MaquinaReal};
 
@@ -289,15 +289,17 @@ impl Hecho {
 }
 
 /// Orden `rm` para la persona, segun el sistema (tambien el separador de la
-/// ruta).
+/// ruta). La shell sale del sistema, no del entorno (TASK-119, D3): la orden
+/// es `Remove-Item` o `rm` segun el sistema y las comillas van con ella.
 pub(crate) fn orden_borrar(sistema: Sistema, ruta: &Path) -> String {
     let r = sistema.ruta(ruta);
+    let shell = Shell::de_sistema(sistema);
     match sistema {
         Sistema::Windows => format!(
             "Remove-Item -LiteralPath {} -Recurse -Force",
-            sistema.comillas(&r)
+            shell.comillas(&r)
         ),
-        Sistema::Mac | Sistema::Linux => format!("rm -rf {}", sistema.comillas(&r)),
+        Sistema::Mac | Sistema::Linux => format!("rm -rf {}", shell.comillas(&r)),
     }
 }
 
diff --git a/crates/tc2/src/doctor/estado.rs b/crates/tc2/src/doctor/estado.rs
index 0bc17e0..88cb0a0 100644
--- a/crates/tc2/src/doctor/estado.rs
+++ b/crates/tc2/src/doctor/estado.rs
@@ -19,6 +19,7 @@ use crate::contrato::corto;
 use crate::estado;
 use crate::git::{Git, Subcomando, correr};
 use crate::init::{self, Accion, Decision};
+use crate::instalacion::Shell;
 use crate::plataforma::{Credenciales, CredencialesFijas};
 
 /// La ref de la rama de estado que lee `board` (la misma que
@@ -92,6 +93,7 @@ pub(super) fn instalacion(g: &Git, dir: &Path) -> Vec<Hallazgo> {
         dir,
         git: g,
         credenciales: &sin_token,
+        shell: Shell::del_proceso(),
     };
     match init::plan(&c) {
         Ok(acciones) => acciones
diff --git a/crates/tc2/src/init/aplicar.rs b/crates/tc2/src/init/aplicar.rs
index b155a51..4c1bf67 100644
--- a/crates/tc2/src/init/aplicar.rs
+++ b/crates/tc2/src/init/aplicar.rs
@@ -219,6 +219,7 @@ mod tests {
             dir: &principal,
             git: &git,
             credenciales: &credenciales,
+            shell: crate::instalacion::Shell::Sh,
         };
         let r = aplicar(
             &Efecto::Excluir {
diff --git a/crates/tc2/src/init/inventario.rs b/crates/tc2/src/init/inventario.rs
index e248750..f86337b 100644
--- a/crates/tc2/src/init/inventario.rs
+++ b/crates/tc2/src/init/inventario.rs
@@ -15,7 +15,6 @@ use crate::git::{
 use crate::huella::{LINEAS_EXCLUDE, LINEAS_GITIGNORE, RUTA_WORKFLOW};
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::init as txt;
-use crate::instalacion::Sistema;
 use crate::lectura::opcional;
 use crate::plataforma::personas::{self, Personas};
 use crate::plataforma::puertas::{modelo, ruleset_github};
@@ -191,7 +190,7 @@ pub(super) fn plan(c: &Contexto<'_>, aplicar: bool) -> Result<(Vec<Accion>, Cone
         .motivo("montada-en-otra-ruta")
         .orden(format!(
             "git worktree move {} {}",
-            Sistema::actual().comillas(&t(&r)),
+            c.shell.comillas(&t(&r)),
             CARPETA
         )),
         Previsto::SinRed(_) | Previsto::Denegada(..) => {
@@ -488,6 +487,17 @@ enum Historia {
 }
 
 impl Historia {
+    /// Lo que dice `git merge-base A B` (TASK-119): 0 con un sha, que tienen
+    /// un ancestro comun; 1, que no lo tienen; cualquier otro codigo (un
+    /// objeto que falta, un repo roto), que no se pudo comprobar.
+    fn de_merge_base(codigo: i32, stdout: &str) -> Self {
+        match codigo {
+            0 if !stdout.trim().is_empty() => Self::Relacionada,
+            1 => Self::SinRelacion,
+            _ => Self::NoComprobable,
+        }
+    }
+
     /// Motivo de las lineas cuando no se propone publicar.
     fn motivo(self) -> Option<&'static str> {
         match self {
@@ -548,8 +558,10 @@ fn historia_relacionada(
                 Subcomando::MergeBase,
                 &[&local, &candidato],
             )?;
-            if s.exito() && !s.stdout.trim().is_empty() {
-                return Ok(Historia::Relacionada);
+            match Historia::de_merge_base(s.codigo, &s.stdout) {
+                Historia::Relacionada => return Ok(Historia::Relacionada),
+                Historia::NoComprobable => falta_alguna = true,
+                Historia::SinRelacion => {}
             }
         }
     }
@@ -632,7 +644,10 @@ fn ramas(
                 // suya: la orden trae el remoto y comprueba si tienen algo en
                 // comun (`merge-base` vacio: nada).
                 let comprobar = match otra_remota {
-                    Some(b) => format!("git fetch {REMOTO} && git merge-base {r} {REMOTO}/{b}"),
+                    Some(b) => c.shell.encadenar(&[
+                        format!("git fetch {REMOTO}"),
+                        format!("git merge-base {r} {REMOTO}/{b}"),
+                    ]),
                     None => format!("git fetch {REMOTO}"),
                 };
                 persona(a, m, comprobar)
@@ -645,19 +660,25 @@ fn ramas(
             persona(
                 a,
                 "en-el-remoto",
-                format!("git fetch {REMOTO} {r} && git branch {r} {REMOTO}/{r}"),
+                c.shell.encadenar(&[
+                    format!("git fetch {REMOTO} {r}"),
+                    format!("git branch {r} {REMOTO}/{r}"),
+                ]),
             )
         } else if !vacio {
             // Si `origin` tiene historia, desde ella; si no, desde la otra
             // rama local (HEAD puede estar sin nacer en esta, tras un `init`
             // cortado a medias) o desde HEAD.
-            let mut o = match (otra_remota, locales.first()) {
-                (Some(b), _) => format!("git fetch {REMOTO} {b} && git branch {r} {REMOTO}/{b}"),
-                (None, Some(l)) => format!("git branch {r} {l}"),
-                (None, None) => format!("git branch {r} HEAD"),
+            let mut pasos = match (otra_remota, locales.first()) {
+                (Some(b), _) => vec![
+                    format!("git fetch {REMOTO} {b}"),
+                    format!("git branch {r} {REMOTO}/{b}"),
+                ],
+                (None, Some(l)) => vec![format!("git branch {r} {l}")],
+                (None, None) => vec![format!("git branch {r} HEAD")],
             };
             if remoto && sin_publicar.is_none() {
-                o.push_str(&format!(" && git push {REMOTO} {r}"));
+                pasos.push(format!("git push {REMOTO} {r}"));
             }
             let motivo = if let Some(m) = sin_publicar {
                 m
@@ -666,7 +687,7 @@ fn ramas(
             } else {
                 "remoto-con-historia"
             };
-            persona(a, motivo, o)
+            persona(a, motivo, c.shell.encadenar(&pasos))
         } else {
             nuevas.push(r.to_owned());
             let mut a = a;
@@ -694,7 +715,10 @@ fn ramas(
         v.push(persona(
             Accion::nueva("HEAD", "head", "proyecto", Decision::Persona),
             &format!("head-en-{h}"),
-            "git symbolic-ref HEAD refs/heads/develop && git reset -q".to_owned(),
+            c.shell.encadenar(&[
+                "git symbolic-ref HEAD refs/heads/develop".to_owned(),
+                "git reset -q".to_owned(),
+            ]),
         ));
     }
     Ok(vacio)
@@ -722,10 +746,10 @@ fn versionar(c: &Contexto<'_>, principal: &Path, v: &[Accion]) -> Result<Option<
                 Decision::Persona,
             ),
             "sin-versionar",
-            format!(
-                "git add -- {} && git commit -m \"chore: configura TaskCodeTwo\"",
-                FICHEROS.join(" ")
-            ),
+            c.shell.encadenar(&[
+                format!("git add -- {}", FICHEROS.join(" ")),
+                "git commit -m \"chore: configura TaskCodeTwo\"".to_owned(),
+            ]),
         )
     }))
 }
@@ -868,4 +892,23 @@ mod tests {
         assert!(misma_linea("  /tareas/ ", "/tareas/"));
         assert!(!misma_linea("/tareas-viejas/", "/tareas/"));
     }
+
+    /// TASK-119, criterio 2: un `merge-base` que falla por otro motivo que
+    /// no sea «sin ancestro» (codigo 128: objeto que falta) es no
+    /// comprobado, no sin relacion.
+    #[test]
+    fn merge_base_con_error_no_es_sin_relacion() {
+        assert_eq!(
+            Historia::de_merge_base(
+                0,
+                "0123abcd
+"
+            ),
+            Historia::Relacionada
+        );
+        assert_eq!(Historia::de_merge_base(1, ""), Historia::SinRelacion);
+        assert_eq!(Historia::de_merge_base(128, ""), Historia::NoComprobable);
+        assert_eq!(Historia::de_merge_base(-1, ""), Historia::NoComprobable);
+        assert_eq!(Historia::de_merge_base(0, ""), Historia::NoComprobable);
+    }
 }
diff --git a/crates/tc2/src/init/mod.rs b/crates/tc2/src/init/mod.rs
index 007051a..1e1c8f9 100644
--- a/crates/tc2/src/init/mod.rs
+++ b/crates/tc2/src/init/mod.rs
@@ -40,6 +40,7 @@ use crate::contrato::{Informe, Resultado, Valor};
 use crate::git::Git;
 use crate::i18n::catalogo::init as txt;
 use crate::i18n::{Idioma, Mensaje};
+use crate::instalacion::Shell;
 use crate::plan_dato::{self, t};
 use crate::plataforma::Credenciales;
 use crate::plataforma::puertas::Origenes;
@@ -210,6 +211,9 @@ pub struct Contexto<'a> {
     pub git: &'a Git,
     /// Tokens por rol (se piden al construir el adaptador de la plataforma).
     pub credenciales: &'a dyn Fn() -> Box<dyn Credenciales>,
+    /// Shell de la persona: comillas y encadenado de las ordenes que se le
+    /// dan (TASK-119).
+    pub shell: Shell,
 }
 
 /// Resultado: las acciones (ya aplicadas, salvo con `--simular`) y la linea
@@ -440,6 +444,7 @@ pub fn orden(args: &[String], json: bool, idioma: Idioma) -> Salida {
         dir: &dir,
         git: &git,
         credenciales: &credenciales,
+        shell: Shell::del_proceso(),
     };
     init(op, &c).salida_en(json, idioma)
 }
diff --git a/crates/tc2/src/instalacion.rs b/crates/tc2/src/instalacion.rs
index 463cef6..a2b3bce 100644
--- a/crates/tc2/src/instalacion.rs
+++ b/crates/tc2/src/instalacion.rs
@@ -141,16 +141,85 @@ impl Sistema {
             Self::Mac | Self::Linux => s,
         }
     }
+}
+
+/// Shell en la que la persona pega las ordenes que se le dan (TASK-119):
+/// las comillas y el encadenado dependen de ella, no del sistema.
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+pub enum Shell {
+    /// PowerShell (5.1 o 7), la de Windows.
+    PowerShell,
+    /// `sh` y compatibles (bash, zsh; tambien Git Bash en Windows).
+    Sh,
+}
+
+/// Comillas simples tipograficas que PowerShell trata como `'`: U+2018,
+/// U+2019, U+201A y U+201B.
+const COMILLAS_TIPOGRAFICAS: [char; 4] = ['\u{2018}', '\u{2019}', '\u{201A}', '\u{201B}'];
+
+impl Shell {
+    /// La shell probable segun el entorno, leido con `leer`: en Windows,
+    /// `Sh` si hay `MSYSTEM` o `SHELL` (Git Bash, MSYS) y si no
+    /// `PowerShell`; en Unix, siempre `Sh`. Es una heuristica: cmd.exe y
+    /// pwsh 7 salen `PowerShell`.
+    pub fn de_entorno(sistema: Sistema, leer: impl Fn(&str) -> Option<String>) -> Self {
+        let hay = |k: &str| leer(k).is_some_and(|v| !v.is_empty());
+        match sistema {
+            Sistema::Windows if !hay("MSYSTEM") && !hay("SHELL") => Self::PowerShell,
+            Sistema::Windows | Sistema::Mac | Sistema::Linux => Self::Sh,
+        }
+    }
+
+    /// La shell del entorno de este proceso.
+    pub fn del_proceso() -> Self {
+        Self::de_entorno(Sistema::actual(), |k| std::env::var(k).ok())
+    }
 
-    /// Argumento entrecomillado para el shell de la persona: una ruta con
-    /// espacios, `;` o `'` no parte la orden ni ejecuta nada. Comillas
-    /// simples en los dos, que no expanden nada; dentro, la `'` se escribe
-    /// `''` en PowerShell (Windows) y `'\''` en `sh`, cuya forma PowerShell
-    /// trocearia.
+    /// La shell propia de cada sistema, sin mirar el entorno: PowerShell en
+    /// Windows, `sh` en el resto.
+    pub fn de_sistema(sistema: Sistema) -> Self {
+        match sistema {
+            Sistema::Windows => Self::PowerShell,
+            Sistema::Mac | Sistema::Linux => Self::Sh,
+        }
+    }
+
+    /// Argumento entrecomillado para esta shell: una ruta con espacios, `;`
+    /// o `'` no parte la orden ni ejecuta nada. Comillas simples en las dos,
+    /// que no expanden nada; dentro, en PowerShell la `'` (y las tipograficas,
+    /// que cierran igual) se dobla, y en `sh` se escribe `'\''`, cuya forma
+    /// PowerShell trocearia.
     pub fn comillas(self, s: &str) -> String {
         match self {
-            Self::Windows => format!("'{}'", s.replace('\'', "''")),
-            Self::Mac | Self::Linux => format!("'{}'", s.replace('\'', "'\\''")),
+            Self::PowerShell => {
+                let mut r = String::with_capacity(s.len() + 2);
+                r.push('\'');
+                for ch in s.chars() {
+                    if ch == '\'' || COMILLAS_TIPOGRAFICAS.contains(&ch) {
+                        r.push(ch);
+                    }
+                    r.push(ch);
+                }
+                r.push('\'');
+                r
+            }
+            Self::Sh => format!("'{}'", s.replace('\'', "'\\''")),
+        }
+    }
+
+    /// Una sola orden que ejecuta `pasos` en orden y para en el primero que
+    /// falla: `a && b` en `sh`; en PowerShell, que no tiene `&&` hasta la 7,
+    /// `a; if ($?) { b }`, anidado.
+    pub fn encadenar(self, pasos: &[String]) -> String {
+        match self {
+            Self::Sh => pasos.join(" && "),
+            Self::PowerShell => match pasos.split_first() {
+                None => String::new(),
+                Some((primero, [])) => primero.clone(),
+                Some((primero, resto)) => {
+                    format!("{primero}; if ($?) {{ {} }}", self.encadenar(resto))
+                }
+            },
         }
     }
 }
@@ -304,18 +373,76 @@ mod tests {
     /// dentro en los dos.
     #[test]
     fn comillas_para_sh_y_powershell() {
-        assert_eq!(Sistema::Linux.comillas("/r/a b"), "'/r/a b'");
+        assert_eq!(Shell::Sh.comillas("/r/a b"), "'/r/a b'");
         assert_eq!(
-            Sistema::Linux.comillas("/r/a'; echo X; 'b"),
+            Shell::Sh.comillas("/r/a'; echo X; 'b"),
             "'/r/a'\\''; echo X; '\\''b'"
         );
-        assert_eq!(Sistema::Mac.comillas("/a'b"), "'/a'\\''b'");
-        assert_eq!(Sistema::Windows.comillas("C:/r/a b"), "'C:/r/a b'");
+        assert_eq!(Shell::Sh.comillas("/a'b"), "'/a'\\''b'");
+        assert_eq!(Shell::PowerShell.comillas("C:/r/a b"), "'C:/r/a b'");
         assert_eq!(
-            Sistema::Windows.comillas("C:/r/a'; calc; 'b $x `y"),
+            Shell::PowerShell.comillas("C:/r/a'; calc; 'b $x `y"),
             "'C:/r/a''; calc; ''b $x `y'"
         );
-        assert_eq!(Sistema::Windows.comillas("C:/a'b"), "'C:/a''b'");
+        assert_eq!(Shell::PowerShell.comillas("C:/a'b"), "'C:/a''b'");
+    }
+
+    /// TASK-119, criterio 1: PowerShell cierra una cadena entre comillas
+    /// simples tambien con U+2018, U+2019, U+201A y U+201B; se doblan como
+    /// la `'`. En `sh` son letras y no se tocan.
+    #[test]
+    fn comillas_tipograficas_en_powershell() {
+        for c in ['\u{2018}', '\u{2019}', '\u{201A}', '\u{201B}'] {
+            assert_eq!(
+                Shell::PowerShell.comillas(&format!("C:/a{c}; calc; {c}b")),
+                format!("'C:/a{c}{c}; calc; {c}{c}b'")
+            );
+            assert_eq!(Shell::Sh.comillas(&format!("/a{c}b")), format!("'/a{c}b'"));
+        }
+        // Las dobles tipograficas no cierran una cadena de comillas simples.
+        assert_eq!(Shell::PowerShell.comillas("a\u{201C}b"), "'a\u{201C}b'");
+    }
+
+    /// TASK-119, criterio 1: la shell sale del entorno, no del sistema. En
+    /// Windows, Git Bash (`MSYSTEM` o `SHELL`) es `sh`; sin ellas,
+    /// PowerShell. En Unix, siempre `sh`.
+    #[test]
+    fn shell_segun_el_entorno() {
+        let con = |k: &'static str, v: &'static str| move |x: &str| (x == k).then(|| v.to_owned());
+        let nada = |_: &str| None;
+        assert_eq!(Shell::de_entorno(Sistema::Windows, nada), Shell::PowerShell);
+        assert_eq!(
+            Shell::de_entorno(Sistema::Windows, con("MSYSTEM", "MINGW64")),
+            Shell::Sh
+        );
+        assert_eq!(
+            Shell::de_entorno(Sistema::Windows, con("SHELL", "/usr/bin/bash")),
+            Shell::Sh
+        );
+        assert_eq!(
+            Shell::de_entorno(Sistema::Windows, con("MSYSTEM", "")),
+            Shell::PowerShell
+        );
+        for s in [Sistema::Linux, Sistema::Mac] {
+            assert_eq!(Shell::de_entorno(s, nada), Shell::Sh);
+        }
+        assert_eq!(Shell::de_sistema(Sistema::Windows), Shell::PowerShell);
+        assert_eq!(Shell::de_sistema(Sistema::Linux), Shell::Sh);
+    }
+
+    /// TASK-119, criterio 3: Windows PowerShell 5.1 no tiene `&&`; los pasos
+    /// se encadenan con `if ($?)`, que para en el primer fallo.
+    #[test]
+    fn encadenar_por_shell() {
+        let p = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
+        assert_eq!(Shell::Sh.encadenar(&p(&["a", "b", "c"])), "a && b && c");
+        assert_eq!(
+            Shell::PowerShell.encadenar(&p(&["a", "b", "c"])),
+            "a; if ($?) { b; if ($?) { c } }"
+        );
+        assert_eq!(Shell::PowerShell.encadenar(&p(&["a"])), "a");
+        assert_eq!(Shell::Sh.encadenar(&p(&["a"])), "a");
+        assert_eq!(Shell::PowerShell.encadenar(&[]), "");
     }
 
     /// TASK-027, criterio 6: la cache del plugin se reconoce en los tres
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-119/tarea.md                                                     |  46 --------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-119/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-119/planificacion/plan-final.md                 |   0
 tareas/02-en-curso/TASK-119/tarea.md                                                      | 124 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 124 insertions(+), 46 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/init.rs"
````

````
crates/tc2/tests/init.rs | 218 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++--
 1 file changed, 216 insertions(+), 2 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Shell` (crates/tc2/src/instalacion.rs:149) ~ `shell` (crates/tc2/src/proceso.rs:63)
- `de_entorno` (crates/tc2/src/instalacion.rs:165) ~ `de_entorno` (crates/tc2/src/i18n/mod.rs:44), `de_entorno` (crates/tc2/src/plataforma/credenciales.rs:179)
- `de_sistema` (crates/tc2/src/instalacion.rs:180) ~ `de_sistema` (crates/distribucion/src/lib.rs:113)

