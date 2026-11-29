# Peticion de revision — TASK-114 (ronda 3)

- Tarea: TASK-114 — F2-12b Lanzador del plugin que fija la version del CLI
- Rama revisada: feature/task-114-f2-12b-lanzador-del-plugin-que-fija-la-v
- Rama base: develop
- Commit revisado (HEAD): 14225151b2b710c5c422a2e87a1767e98547a0bb
- Fecha: 2026-11-29
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-114 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde c5328541cf67a65f2acad7603b292f4571ab9962 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (3 hallazgo(s)))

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
informe de esta ronda (informe-revision-3-rust-wasm-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-114/tarea.md
- tareas/03-en-revision/TASK-114/planificacion/
- xtask/src/lanzadores.rs

## Hallazgos de la ronda 2 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | xtask/src/lanzadores.rs (fn `plugin` y `los_argumentos_llegan_intactos_por_los_lanzadores_de_windows`, mod `en_windows`) | informe-revision-2-rust-wasm-reviewer.md |

## Commits a revisar (git log c5328541cf67a65f2acad7603b292f4571ab9962..HEAD)

````
1422515 fix(TASK-114): estado de IMP-1, MEN-1 y MEN-2 de la ronda 2 y autorrevision
ad148d0 fix(TASK-114): el test de los lanzadores de Windows ejercita PSModulePath y las barras
b1d973e chore(TASK-114): estados de los menores de la ronda 1 y etiqueta de autorrevision
ec69acc chore(TASK-114): peticion de revision ronda 2
````

## Diff desde la ronda anterior (git diff c5328541cf67a65f2acad7603b292f4571ab9962..HEAD)

````diff
diff --git a/xtask/src/lanzadores.rs b/xtask/src/lanzadores.rs
index 50e2fb1..f195016 100644
--- a/xtask/src/lanzadores.rs
+++ b/xtask/src/lanzadores.rs
@@ -557,9 +557,10 @@ mod en_windows {
     use super::{CMD, PS1, ficheros, temporal};
     use crate::instaladores::leer_del_repo;
 
-    /// Imprime sus argumentos entre corchetes y lo que le llega por la
-    /// entrada, y sale con 7; a `compatible` responde 0 sin mas, como un
-    /// `tc2` aparte compatible.
+    /// Imprime sus argumentos entre corchetes, lo que le llega por la entrada
+    /// y si la primera carpeta de su PSModulePath es la `pwsh7` del plugin
+    /// de ensayo (la de quien lanza), y sale con 7; a `compatible` responde
+    /// 0 sin mas, como un `tc2` aparte compatible.
     const ECO_RS: &str = "use std::io::Read;\nfn main() {\n    \
         let a: Vec<String> = std::env::args().skip(1).collect();\n    \
         if a.first().is_some_and(|x| x == \"compatible\") {\n        \
@@ -568,12 +569,26 @@ mod en_windows {
         let _ = std::io::stdin().read_to_string(&mut e);\n    \
         let mut s = format!(\"n={}\", a.len());\n    \
         for x in &a {\n        s.push_str(&format!(\" [{x}]\"));\n    }\n    \
-        println!(\"{s} entrada=[{e}]\");\n    std::process::exit(7);\n}\n";
+        let p = std::env::var(\"PSModulePath\").unwrap_or_default();\n    \
+        let pwsh7 = p.split(';').next().is_some_and(|d| d.ends_with(\"pwsh7\"));\n    \
+        println!(\"{s} entrada=[{e}] pwsh7={pwsh7}\");\n    std::process::exit(7);\n}\n";
 
     /// Los argumentos que pierde Windows PowerShell 5.1 al llamar a un exe
-    /// con `&` (Q-MEN-1 de la ronda 1).
-    const RAROS: [&str; 5] = ["a b", "c\"d", "", "*", "x&y"];
-    const ESPERADO: &str = "n=5 [a b] [c\"d] [] [*] [x&y] entrada=[entrada]";
+    /// con `&` (Q-MEN-1 de la ronda 1) y las barras que `Invoke-Tc2` dobla
+    /// antes de una comilla o al final (MEN-1 de la ronda 2).
+    const RAROS: [&str; 10] = [
+        "a b",
+        "c\"d",
+        "",
+        "*",
+        "x&y",
+        r"a\",
+        r"p q\",
+        r#"z\"w"#,
+        r"a\\",
+        r#"m\\"n o"#,
+    ];
+    const ESPERADO: &str = r#"n=10 [a b] [c"d] [] [*] [x&y] [a\] [p q\] [z\"w] [a\\] [m\\"n o] entrada=[entrada] pwsh7=true"#;
 
     /// La carpeta de LOCALAPPDATA, con letras que no estan en las paginas de
     /// codigos de consola de Europa occidental (850, 437): la ruta de la cache
@@ -635,10 +650,8 @@ mod en_windows {
     /// `cli.lock` con `version` como linea de la version y el sha256 del eco
     /// en todos los targets, [`LOCAL`] y `tmp` vacias para LOCALAPPDATA y
     /// TEMP, y en `pwsh7` un `Microsoft.PowerShell.Utility` que no carga,
-    /// como el de pwsh 7 que la 5.1 hereda en PSModulePath: lo que se ejecute
-    /// con el PSModulePath de quien lanza no puede autocargar ese modulo. El
-    /// caso real (el modulo de la 7) lo prueba la CI de Windows, que corre
-    /// estas pruebas desde pwsh.
+    /// como el de pwsh 7 que la 5.1 hereda en PSModulePath (ver
+    /// [`utility_que_no_carga`]).
     fn plugin(version: &str) -> PathBuf {
         let raiz = temporal("plugin");
         let bin = raiz.join("bin");
@@ -646,16 +659,7 @@ mod en_windows {
         for d in [&bin, &raiz.join(LOCAL), &raiz.join("tmp"), &utility] {
             std::fs::create_dir_all(d).unwrap_or_else(|e| panic!("{e}"));
         }
-        for (nombre, texto) in [
-            (
-                "Microsoft.PowerShell.Utility.psd1",
-                "@{ ModuleVersion = '7.0.0.0'; RootModule = 'u.psm1'; \
-                 CmdletsToExport = @('Get-FileHash', 'Invoke-WebRequest', 'New-Object') }\n",
-            ),
-            ("u.psm1", "throw 'modulo de pwsh 7'\n"),
-        ] {
-            std::fs::write(utility.join(nombre), texto).unwrap_or_else(|e| panic!("{e}"));
-        }
+        utility_que_no_carga(&utility);
         for (ruta, nombre) in [(CMD, "tc2.cmd"), (PS1, "tc2.ps1")] {
             std::fs::write(bin.join(nombre), leer_del_repo(ruta)).unwrap_or_else(|e| panic!("{e}"));
         }
@@ -672,6 +676,52 @@ mod en_windows {
         raiz
     }
 
+    /// Deja en `dir` un `Microsoft.PowerShell.Utility` que exporta lo mismo
+    /// que el de serie de la 5.1 pero no carga, como el de pwsh 7: con el
+    /// PSModulePath de quien lanza, la 5.1 no encuentra ninguna orden de
+    /// Utility. Exportar solo unas pocas no vale: la primera que falta (el
+    /// `Start-Sleep` del reintento de `Get-Descarga`) carga la de serie, y
+    /// con ella las demas (IMP-1 de la ronda 2). El manifiesto es el de
+    /// serie, en Latin-1 como el original, con `NestedModules` cambiado por
+    /// un `u.psm1` que lanza un error.
+    fn utility_que_no_carga(dir: &Path) {
+        let windows = std::env::var_os("SystemRoot").unwrap_or_else(|| panic!("no hay SystemRoot"));
+        let de_serie = Path::new(&windows)
+            .join(r"System32\WindowsPowerShell\v1.0\Modules\Microsoft.PowerShell.Utility")
+            .join("Microsoft.PowerShell.Utility.psd1");
+        let bytes =
+            std::fs::read(&de_serie).unwrap_or_else(|e| panic!("{}: {e}", de_serie.display()));
+        let texto: String = bytes.iter().map(|&b| char::from(b)).collect();
+        let mut cambiadas = 0;
+        let manifiesto: String = texto
+            .split_inclusive('\n')
+            .map(|l| {
+                if l.starts_with("NestedModules") {
+                    cambiadas += 1;
+                    "NestedModules=\"u.psm1\"\r\n"
+                } else {
+                    l
+                }
+            })
+            .collect();
+        assert_eq!(
+            cambiadas,
+            1,
+            "{}: sin una linea NestedModules",
+            de_serie.display()
+        );
+        let latin1: Vec<u8> = manifiesto
+            .chars()
+            .map(|c| u8::try_from(c).unwrap_or_else(|e| panic!("{e}")))
+            .collect();
+        for (nombre, contenido) in [
+            ("Microsoft.PowerShell.Utility.psd1", latin1.as_slice()),
+            ("u.psm1", b"throw 'modulo de pwsh 7'\n".as_slice()),
+        ] {
+            std::fs::write(dir.join(nombre), contenido).unwrap_or_else(|e| panic!("{e}"));
+        }
+    }
+
     #[derive(Clone, Copy, Debug)]
     enum Via {
         Cmd,
@@ -742,10 +792,12 @@ mod en_windows {
         )
     }
 
-    /// Q-MEN-1 de la ronda 1: por `tc2.cmd` (camino frio y caliente) y por
-    /// `tc2.ps1` (frio y caliente), los cinco argumentos llegan intactos,
-    /// con la entrada y el codigo de salida del binario. El frio deja en la
-    /// cache solo el binario y en TEMP nada.
+    /// Q-MEN-1 de la ronda 1 y MEN-1 de la ronda 2: por `tc2.cmd` (camino
+    /// frio y caliente) y por `tc2.ps1` (frio y caliente), los argumentos
+    /// llegan intactos, con la entrada, el PSModulePath de quien lanza y el
+    /// codigo de salida del binario. El frio deja en la cache solo el
+    /// binario y en TEMP nada. IMP-1 de la ronda 2: el frio baja y comprueba
+    /// el sha256 con el `Utility` de [`utility_que_no_carga`] delante.
     #[test]
     fn los_argumentos_llegan_intactos_por_los_lanzadores_de_windows() {
         let base = servir(eco());
@@ -790,7 +842,10 @@ mod en_windows {
         );
         assert_eq!(
             (codigo, salida.as_str()),
-            (Some(7), "n=2 [estado] [--stdin] entrada=[entrada]"),
+            (
+                Some(7),
+                "n=2 [estado] [--stdin] entrada=[entrada] pwsh7=true"
+            ),
             "{error}"
         );
         assert!(ficheros(&raiz.join("tmp")).is_empty());
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff c5328541cf67a65f2acad7603b292f4571ab9962..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/03-en-revision/TASK-114/revision/informe-revision-1-code-quality-reviewer.md  |  26 ++--
 tareas/03-en-revision/TASK-114/revision/informe-revision-1-rust-wasm-reviewer.md     |  12 +-
 tareas/03-en-revision/TASK-114/revision/informe-revision-2-code-quality-reviewer.md  |  79 +++++++++++
 tareas/03-en-revision/TASK-114/revision/informe-revision-2-rust-wasm-reviewer.md     |  65 +++++++++
 tareas/03-en-revision/TASK-114/revision/peticion-revision-2-code-quality-reviewer.md | 817 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-114/revision/peticion-revision-2-rust-wasm-reviewer.md    | 818 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-114/tarea.md                                              |  30 ++--
 7 files changed, 1828 insertions(+), 19 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

