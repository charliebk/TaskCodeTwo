# Peticion de revision — TASK-187a (ronda 1)

- Tarea: TASK-187a — puerto y lecturas (45 min; criterios 7, 8, 9 en su mitad de planificar, 11 y la mitad del hash del 1) (parte a de TASK-187)
- Rama revisada: feature/task-187-transaccion-vuelta-atras-y-reanudacion-d
- Rama base: develop
- Commit revisado (HEAD): 7a1504e8e19a991e509b57c9bfc65553e104b2d2
- Fecha: 2026-12-11
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-187a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-187a/tarea.md
- tareas/03-en-revision/TASK-187a/planificacion/
- crates/tc2/src/git/estado.rs
- crates/tc2/src/git/puerto.rs
- crates/tc2/src/i18n/catalogo/git.rs
- crates/tc2/src/migrar.rs
- crates/tc2/src/migrar/historia.rs

## Commits a revisar (git log develop..HEAD)

````
7a1504e8 chore(TASK-187a): autorrevision
0fb6a4da refactor(TASK-187a): una sola conversion a SalidaCruda
26036e7c feat(TASK-187a): puerto y lecturas para aplicar la migracion
aa60cdbc chore(TASK-187a): tarea en curso
````

## Diff de tu dominio (5 fichero(s) de 5; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/git/estado.rs b/crates/tc2/src/git/estado.rs
index 25dec534..f7ef3dc6 100644
--- a/crates/tc2/src/git/estado.rs
+++ b/crates/tc2/src/git/estado.rs
@@ -188,7 +188,8 @@ pub(crate) fn leer_blobs(
 }
 
 /// Parte la salida de `cat-file --batch` en `n` objetos: por cada uno,
-/// `<sha> <tipo> <bytes>\n<contenido>\n`, o `<nombre> missing\n`. Solo los
+/// `<sha> <tipo> <bytes>\n<contenido>\n`, o `<nombre> missing\n` (o
+/// `ambiguous`, o `<sha> submodule` en un gitlink). Solo los
 /// `blob` dan contenido. `None` si la salida no tiene esa forma.
 fn partir_batch(salida: &[u8], n: usize) -> Option<Vec<Option<String>>> {
     let mut v = Vec::with_capacity(n);
@@ -199,7 +200,9 @@ fn partir_batch(salida: &[u8], n: usize) -> Option<Vec<Option<String>>> {
         resto = resto.get(fin + 1..)?;
         let mut campos = cabecera.rsplitn(3, ' ');
         let ultimo = campos.next()?;
-        if ultimo == "missing" || ultimo == "ambiguous" {
+        // Un submodulo (gitlink 160000) no tiene contenido aqui:
+        // `<sha> submodule` (IMP-3 de la ronda 1 de TASK-186).
+        if matches!(ultimo, "missing" | "ambiguous" | "submodule") {
             v.push(None);
             continue;
         }
@@ -355,39 +358,42 @@ pub(crate) fn entradas_de_arbol(
     op: &str,
     commit: &str,
 ) -> Paso<Vec<Entrada>> {
-    let s = exigir(
-        git,
-        dir,
-        op,
-        Subcomando::LsTree,
-        &["-r", "-z", "--end-of-options", commit],
-    )?;
-    // La salida llega como texto con perdida: una ruta que no es UTF-8
-    // saldria con U+FFFD y se escribiria con otro nombre (IMP-2 de la
-    // ronda 1 de TASK-186). Mejor no migrar que renombrar en silencio.
-    if let Some(ruta) = s
-        .split('\0')
-        .filter_map(|e| e.split_once('\t').map(|(_, r)| r))
-        .find(|r| r.contains('\u{FFFD}'))
-    {
-        return Err(Informe::nuevo(op, Resultado::Rechazada)
-            .con("motivo", "ruta-no-utf8")
-            .diagnostico(Mensaje::nuevo(&txt::RUTA_NO_UTF8).con("ruta", ruta)));
-    }
-    // Cada entrada: `<modo> <tipo> <objeto>\t<ruta>`.
-    Ok(s.split('\0')
-        .filter_map(|e| {
-            let (cabeza, ruta) = e.split_once('\t')?;
-            let mut c = cabeza.split(' ');
-            let modo = c.next()?.to_owned();
-            let sha = c.nth(1)?.to_owned();
-            Some(Entrada {
-                modo,
-                sha,
+    let sub = Subcomando::LsTree;
+    let args = ["-r", "-z", "--end-of-options", commit];
+    let s = exigida(op, sub, git.ejecutar_crudo(dir, sub, &args))?;
+    // Cada entrada: `<modo> <tipo> <objeto>\t<ruta>`. Se mira en bytes: una
+    // ruta que no es UTF-8 se escribiria con otro nombre (IMP-2 de la ronda
+    // 1 de TASK-186), y en el texto con perdida no se distingue de una con
+    // un U+FFFD de verdad (R2-1 de la ronda 2). Mejor no migrar que
+    // renombrar en silencio.
+    let mut v = Vec::new();
+    for e in s.stdout.split(|b| *b == 0).filter(|e| !e.is_empty()) {
+        let Ok(e) = std::str::from_utf8(e) else {
+            let ruta = e
+                .iter()
+                .position(|b| *b == b'\t')
+                .and_then(|i| e.get(i + 1..))
+                .unwrap_or(e);
+            return Err(Informe::nuevo(op, Resultado::Rechazada)
+                .con("motivo", "ruta-no-utf8")
+                .diagnostico(
+                    Mensaje::nuevo(&txt::RUTA_NO_UTF8)
+                        .con("ruta", String::from_utf8_lossy(ruta).into_owned()),
+                ));
+        };
+        let Some((cabeza, ruta)) = e.split_once('\t') else {
+            continue;
+        };
+        let mut c = cabeza.split(' ');
+        if let (Some(modo), Some(sha)) = (c.next(), c.nth(1)) {
+            v.push(Entrada {
+                modo: modo.to_owned(),
+                sha: sha.to_owned(),
                 ruta: ruta.to_owned(),
-            })
-        })
-        .collect())
+            });
+        }
+    }
+    Ok(v)
 }
 
 /// Solo para la migracion de `tc2 actualizar` (TASK-186): un commit con
@@ -594,6 +600,11 @@ mod tests {
                 Some(String::new())
             ])
         );
+        // Un gitlink: sin contenido y sin tamano (IMP-3 de TASK-186).
+        assert_eq!(
+            partir_batch(b"abc submodule\nghi blob 1\nx\n", 2),
+            Some(vec![None, Some("x".to_owned())])
+        );
         // Bytes que no casan con el tamano, de mas o de menos: no se entiende.
         assert_eq!(partir_batch(b"abc blob 9\nhola\n", 1), None);
         assert_eq!(partir_batch(b"abc blob 2\nhola\n", 1), None);
@@ -714,18 +725,30 @@ mod tests_stdin {
                 ruta: "a b ñ.txt".to_owned(),
             }]
         );
-        // Una ruta con un byte suelto de latin-1 (0xE9), por plumbing.
-        let mut linea = format!("100644 {blob}\tlatin").into_bytes();
-        linea.extend_from_slice(&[0xE9, b'\0']);
-        let mut hijo = std::process::Command::new("git")
-            .current_dir(&*d)
-            .args(["update-index", "--add", "-z", "--index-info"])
-            .envs(entorno(&d))
-            .stdin(std::process::Stdio::piped())
-            .spawn()
-            .unwrap();
-        hijo.stdin.take().unwrap().write_all(&linea).unwrap();
-        assert!(hijo.wait().unwrap().success());
+        // Rutas por plumbing: el sistema de ficheros no las admite todas.
+        let anadir = |ruta: &[u8]| {
+            let mut linea = format!("100644 {blob}\t").into_bytes();
+            linea.extend_from_slice(ruta);
+            linea.push(b'\0');
+            let mut hijo = std::process::Command::new("git")
+                .current_dir(&*d)
+                .args(["update-index", "--add", "-z", "--index-info"])
+                .envs(entorno(&d))
+                .stdin(std::process::Stdio::piped())
+                .spawn()
+                .unwrap();
+            hijo.stdin.take().unwrap().write_all(&linea).unwrap();
+            assert!(hijo.wait().unwrap().success());
+        };
+        // R2-1 de la ronda 2 de TASK-186: un U+FFFD literal es UTF-8 valido
+        // y no sale ruta-no-utf8.
+        anadir("con-\u{FFFD}.txt".as_bytes());
+        sh(&d, &d, &["commit", "-q", "-m", "fffd"]).unwrap();
+        let v = entradas_de_arbol(&git, &d, "prueba", "HEAD").unwrap();
+        let rutas: Vec<&str> = v.iter().map(|e| e.ruta.as_str()).collect();
+        assert_eq!(rutas, ["a b ñ.txt", "con-\u{FFFD}.txt"]);
+        // Una ruta con un byte suelto de latin-1 (0xE9).
+        anadir(b"latin\xE9");
         sh(&d, &d, &["commit", "-q", "-m", "latin"]).unwrap();
         let i = entradas_de_arbol(&git, &d, "prueba", "HEAD").unwrap_err();
         assert_eq!(i.resultado, Resultado::Rechazada);
diff --git a/crates/tc2/src/git/puerto.rs b/crates/tc2/src/git/puerto.rs
index 1180a3c9..a96b9272 100644
--- a/crates/tc2/src/git/puerto.rs
+++ b/crates/tc2/src/git/puerto.rs
@@ -73,7 +73,8 @@ pub enum Subcomando {
     /// mueve ninguna rama, y `-h`, la sonda; la historia de
     /// `tc2 actualizar`, ADR F1-12 punto 3)
     Subtree,
-    /// `git switch` (solo `switch -q <rama>`: ni crea ni descarta)
+    /// `git switch` (solo `switch -q --no-guess <rama>`: ni crea, ni
+    /// adivina una rama de `origin`, ni descarta)
     Switch,
     /// `git tag`
     Tag,
@@ -446,6 +447,25 @@ impl Git {
         self.lanzar_con_entrada(dir, sub, args, Some(indice), entrada)
     }
 
+    /// Como [`Git::ejecutar`], con stdout en bytes, sin convertir: solo
+    /// `ls-tree`, cuyas rutas pueden no ser UTF-8 y se miran tal cual
+    /// (R2-1 de la ronda 2 de TASK-186; el texto con perdida confunde una
+    /// ruta con un U+FFFD de verdad con una que no es UTF-8).
+    pub fn ejecutar_crudo(
+        &self,
+        dir: &Path,
+        sub: Subcomando,
+        args: &[&str],
+    ) -> Result<SalidaCruda, ErrorGit> {
+        if sub != Subcomando::LsTree {
+            return Err(ErrorGit::Prohibido(
+                Mensaje::nuevo(&txt::SIN_SALIDA_CRUDA).con("sub", sub.nombre()),
+            ));
+        }
+        comprobar_argumentos(sub, args)?;
+        salida_cruda(self.comando(dir, sub, args, None).output())
+    }
+
     /// `git commit-tree -S <args>` en `dir`: la unica forma firmada (F4-2,
     /// `approve`). `args` son los de un `commit-tree` normal (sin `-S`, que
     /// pone esta funcion): fuera de aqui la capa no pide ninguna firma
@@ -493,13 +513,8 @@ impl Git {
                 }
             });
             hijo.wait_with_output()
-        })
-        .map_err(|e| ErrorGit::Lanzar(e.to_string()))?;
-        Ok(SalidaCruda {
-            codigo: salida.status.code().unwrap_or(-1),
-            stderr: texto_de(&salida.stderr),
-            stdout: salida.stdout,
-        })
+        });
+        salida_cruda(salida)
     }
 
     /// Borra una rama propia de tc2 si sigue en `viejo`:
@@ -592,6 +607,16 @@ fn salida(r: std::io::Result<std::process::Output>) -> Result<SalidaGit, ErrorGi
     })
 }
 
+/// Como [`salida`], con stdout en bytes: la [`SalidaCruda`].
+fn salida_cruda(r: std::io::Result<std::process::Output>) -> Result<SalidaCruda, ErrorGit> {
+    let s = r.map_err(|e| ErrorGit::Lanzar(e.to_string()))?;
+    Ok(SalidaCruda {
+        codigo: s.status.code().unwrap_or(-1),
+        stderr: texto_de(&s.stderr),
+        stdout: s.stdout,
+    })
+}
+
 /// Bytes de una tuberia de git como texto UTF-8 con perdida.
 fn texto_de(bytes: &[u8]) -> String {
     String::from_utf8_lossy(bytes).into_owned()
@@ -655,8 +680,10 @@ fn comprobar_argumentos(sub: Subcomando, args: &[&str]) -> Result<(), ErrorGit>
     {
         return prohibido(&args.join(" "));
     }
+    // `--no-guess`: sin la rama local, `switch` no la crea desde
+    // `origin/<rama>` (MEN-2 de la ronda 1 de TASK-064b).
     if sub == Subcomando::Switch
-        && !matches!(args, ["-q", rama] if !rama.is_empty() && !rama.starts_with('-'))
+        && !matches!(args, ["-q", "--no-guess", rama] if !rama.is_empty() && !rama.starts_with('-'))
     {
         return prohibido(&args.join(" "));
     }
@@ -1137,12 +1164,13 @@ mod tests {
     }
 
     /// TASK-064b: `subtree` solo como `split -P tareas <sha>` y `switch`
-    /// solo como `switch -q <rama>`; cualquier otra forma no lanza git.
+    /// solo como `switch -q --no-guess <rama>`; cualquier otra forma no
+    /// lanza git.
     #[test]
     fn subtree_y_switch_solo_en_su_forma() {
         let git = git_sin_binario();
         let sha = "a".repeat(40);
-        let malos: [(Subcomando, Vec<&str>); 14] = [
+        let malos: [(Subcomando, Vec<&str>); 17] = [
             (Subcomando::Subtree, vec!["split", "-P", "tareas"]),
             (Subcomando::Subtree, vec!["split", "-P", "otra", &sha]),
             (Subcomando::Subtree, vec!["split", "-P", "tareas", "HEAD"]),
@@ -1163,6 +1191,9 @@ mod tests {
             (Subcomando::Switch, vec!["-f", "x"]),
             (Subcomando::Switch, vec!["x"]),
             (Subcomando::Switch, vec!["-q", ""]),
+            (Subcomando::Switch, vec!["-q", "develop"]),
+            (Subcomando::Switch, vec!["-q", "--no-guess", "-c"]),
+            (Subcomando::Switch, vec!["-q", "--guess", "develop"]),
         ];
         for (sub, args) in malos {
             let r = git.ejecutar(Path::new("."), sub, &args);
@@ -1171,10 +1202,57 @@ mod tests {
         for (sub, args) in [
             (Subcomando::Subtree, vec!["split", "-P", "tareas", &sha]),
             (Subcomando::Subtree, vec!["-h"]),
-            (Subcomando::Switch, vec!["-q", "develop"]),
+            (Subcomando::Switch, vec!["-q", "--no-guess", "develop"]),
         ] {
             let r = git.ejecutar(Path::new("."), sub, &args);
             assert!(matches!(r, Err(ErrorGit::Lanzar(_))), "{args:?}: {r:?}");
         }
     }
 }
+
+#[cfg(test)]
+#[allow(clippy::unwrap_used, clippy::expect_used)]
+mod tests_repo {
+    use super::*;
+    use crate::git::prueba::{aislar, carpeta, entorno, sh};
+
+    /// MEN-2 de la ronda 1 de TASK-064b: con `origin/actualizar/formato-2`
+    /// y sin la rama local, `switch` falla y no la crea desde `origin`.
+    #[test]
+    fn switch_sin_rama_local_no_la_adivina() {
+        let d = carpeta("puerto-no-guess").unwrap();
+        aislar(&d).unwrap();
+        let origen = d.join("origen");
+        sh(&d, &d, &["init", "-q", "-b", "develop", "origen"]).unwrap();
+        sh(&d, &origen, &["commit", "-q", "--allow-empty", "-m", "uno"]).unwrap();
+        sh(&d, &origen, &["branch", "actualizar/formato-2"]).unwrap();
+        sh(&d, &d, &["clone", "-q", "origen", "clon"]).unwrap();
+        let clon = d.join("clon");
+        let g = Git::nuevo().con_entorno(entorno(&d));
+        let s = g
+            .ejecutar(
+                &clon,
+                Subcomando::Switch,
+                &["-q", "--no-guess", RamaPropia::Formato2.nombre()],
+            )
+            .unwrap();
+        assert!(!s.exito(), "{s:?}");
+        assert!(
+            sh(
+                &d,
+                &clon,
+                &[
+                    "rev-parse",
+                    "--verify",
+                    "-q",
+                    "refs/heads/actualizar/formato-2"
+                ]
+            )
+            .is_err()
+        );
+        assert_eq!(
+            sh(&d, &clon, &["branch", "--show-current"]).unwrap(),
+            "develop"
+        );
+    }
+}
diff --git a/crates/tc2/src/i18n/catalogo/git.rs b/crates/tc2/src/i18n/catalogo/git.rs
index 3823c214..c8398418 100644
--- a/crates/tc2/src/i18n/catalogo/git.rs
+++ b/crates/tc2/src/i18n/catalogo/git.rs
@@ -10,6 +10,10 @@ crate::i18n::textos! {
         es: "argumento prohibido para la capa: {sub} con entrada por stdin (solo cat-file, hash-object -w --no-filters --stdin-paths y update-index --add -z --index-info con indice temporal)",
         en: "argument not allowed for the layer: {sub} with stdin input (only cat-file, hash-object -w --no-filters --stdin-paths and update-index --add -z --index-info with a temporary index)",
     }
+    SIN_SALIDA_CRUDA {
+        es: "argumento prohibido para la capa: {sub} con salida en bytes (solo ls-tree)",
+        en: "argument not allowed for the layer: {sub} with byte output (only ls-tree)",
+    }
     CAT_FILE_INCOMPLETO {
         es: "git cat-file --batch devolvio una salida que no se entiende",
         en: "git cat-file --batch returned output that cannot be parsed",
diff --git a/crates/tc2/src/migrar.rs b/crates/tc2/src/migrar.rs
index ae95c879..b5229dee 100644
--- a/crates/tc2/src/migrar.rs
+++ b/crates/tc2/src/migrar.rs
@@ -65,6 +65,9 @@ const CONFIG: &str = crate::config::RUTA;
 /// El marcador de una migracion a medias, bajo la carpeta comun de git.
 const MARCADOR: &str = "actualizar/previo.json";
 
+/// Clases de [`estado_real`]: fuera del hash del plan ([`Plan::hash`]).
+const ESTADO_REAL: [&str; 2] = ["rama-de-estado", "marcador"];
+
 /// Dueno de lo que se migra.
 const DUENO: &str = "taskcode-0.16";
 
@@ -133,9 +136,18 @@ pub struct Plan {
 }
 
 impl Plan {
-    /// sha256 de las lineas JSON de las acciones: el plan canonico.
+    /// sha256 de las lineas JSON de las acciones: el plan canonico. Sin
+    /// las del estado real ([`ESTADO_REAL`]): la migracion escribe el
+    /// marcador y la rama de estado, y el plan que se reanuda tiene que dar
+    /// el mismo hash (decision de Carlos en TASK-064b). `--simular` las
+    /// sigue listando.
     pub fn hash(&self) -> String {
-        let lineas: Vec<String> = self.acciones.iter().map(|a| a.escribir(true)).collect();
+        let lineas: Vec<String> = self
+            .acciones
+            .iter()
+            .filter(|a| !ESTADO_REAL.contains(&a.clase))
+            .map(|a| a.escribir(true))
+            .collect();
         distribucion::sha256::hex(lineas.join("\n").as_bytes())
     }
 }
@@ -350,12 +362,12 @@ fn estado_real(g: &Git, dir: &Path) -> Result<Vec<Accion>, Informe> {
     Ok(vec![
         Accion::nueva(
             rama,
-            "rama-de-estado",
+            ESTADO_REAL[0],
             if existe { "reutilizar" } else { "crear" },
         ),
         Accion::nueva(
             format!(".git/{}/{MARCADOR}", crate::huella::CARPETA_COMUN),
-            "marcador",
+            ESTADO_REAL[1],
             if marcador.exists() {
                 "presente"
             } else {
diff --git a/crates/tc2/src/migrar/historia.rs b/crates/tc2/src/migrar/historia.rs
index af8a9de1..6e39cf53 100644
--- a/crates/tc2/src/migrar/historia.rs
+++ b/crates/tc2/src/migrar/historia.rs
@@ -597,6 +597,87 @@ mod tests {
         );
     }
 
+    /// MEN-3 de la ronda 1 de TASK-064b: `borrar_rama(Formato2, ..)` borra
+    /// `actualizar/formato-2` y deja `taskcodetwo/tareas` donde estaba.
+    #[test]
+    fn borrar_formato_2_deja_la_rama_de_estado() {
+        let (d, g) = repo_016("borrar-formato-2");
+        let (r, base, plan, config_2) = preparar(&d, &g);
+        let h = construir(&g, &r, &base, &plan, &config_2).unwrap();
+        fijar(&g, &r, &h).unwrap();
+        let s = g
+            .borrar_rama(&r, git::RamaPropia::Formato2, &h.rama_formato2)
+            .unwrap();
+        assert!(s.exito(), "{s:?}");
+        assert!(
+            sh(
+                &d,
+                &r,
+                &[
+                    "rev-parse",
+                    "--verify",
+                    "-q",
+                    "refs/heads/actualizar/formato-2"
+                ]
+            )
+            .is_err()
+        );
+        assert_eq!(
+            sh(&d, &r, &["rev-parse", "refs/heads/taskcodetwo/tareas"]).unwrap(),
+            h.formato2
+        );
+    }
+
+    /// IMP-3 de la ronda 1 de TASK-186: una base con un submodulo (gitlink
+    /// 160000, cuyo commit no esta en el repo) planifica: `cat-file` lo da
+    /// como `submodule` y no se lee como blob.
+    #[test]
+    fn base_con_submodulo_planifica() {
+        let (d, g) = repo_016("submodulo");
+        let r = d.join("repo");
+        let sha = "1234567890123456789012345678901234567890";
+        sh(
+            &d,
+            &r,
+            &[
+                "update-index",
+                "--add",
+                "--cacheinfo",
+                &format!("160000,{sha},vendor/sub"),
+            ],
+        )
+        .unwrap();
+        sh(&d, &r, &["commit", "-q", "-m", "submodulo"]).unwrap();
+        let plan = super::super::planificar(&g, &r, None, Some(DECLARADA)).unwrap();
+        assert_eq!(plan.tareas, 2, "{plan:?}");
+        assert!(!plan.ya_migrado);
+    }
+
+    /// El hash del plan no cuenta las acciones del estado real (marcador y
+    /// rama de estado): dos planes que solo difieren en ellas dan el mismo
+    /// hash, y uno que difiere en otra accion no; `--simular` las lista.
+    #[test]
+    fn hash_sin_estado_real() {
+        let (d, g) = repo_016("hash");
+        let (_, _, plan, _) = preparar(&d, &g);
+        let mut otro = plan.clone();
+        let mut cambiadas = 0;
+        for a in &mut otro.acciones {
+            match a.clase {
+                "rama-de-estado" => a.decision = "reutilizar",
+                "marcador" => a.decision = "presente",
+                _ => continue,
+            }
+            cambiadas += 1;
+        }
+        assert_eq!(cambiadas, 2, "{:?}", plan.acciones);
+        assert_ne!(otro.acciones, plan.acciones);
+        assert_eq!(otro.hash(), plan.hash());
+        let mut distinto = plan.clone();
+        distinto.acciones.retain(|a| a.clase != "config");
+        assert_ne!(distinto.hash(), plan.hash());
+    }
+
     /// `/tareas/` se anade una vez: no se repite si ya estaba (con o sin
     /// barras) y no pega la linea a la anterior.
     #[test]
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-187a/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-187a/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-187a/planificacion/brainstorm/peticion-unificador-1.md              | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-187a/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-187a/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-187a/planificacion/plan-final.md                                    | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-187a/tarea.md                                                       | 8 +++++++-
 7 files changed, 7 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `salida_cruda` (crates/tc2/src/git/puerto.rs:611) ~ `SalidaCruda` (crates/tc2/src/git/puerto.rs:225)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `salida_cruda` (crates/tc2/src/git/puerto.rs:611) ~ `salida` (crates/tc2/src/git/puerto.rs:586): 93 %

