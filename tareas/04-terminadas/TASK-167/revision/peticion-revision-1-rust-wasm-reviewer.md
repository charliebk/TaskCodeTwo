# Peticion de revision — TASK-167 (ronda 1)

- Tarea: TASK-167 — Regla 4D: Scripts, workflows y xtask
- Rama revisada: fix/task-167-regla-4d-scripts-workflows-y-xtask
- Rama base: develop
- Commit revisado (HEAD): dac4dd3c9cca8b12225baa8732763b4631f32ff0
- Fecha: 2026-11-29
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-167 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-167/tarea.md
- tareas/03-en-revision/TASK-167/planificacion/
- crates/distribucion/src/lib.rs
- crates/tc2/src/grafo.rs
- crates/tc2/tests/comun/mod.rs
- crates/tc2/tests/comun/toolsaweb.rs
- crates/tc2/tests/plataforma_gitlab.rs
- crates/tc2/tests/roadmap.rs
- xtask/src/instaladores.rs
- xtask/src/workflows.rs

## Commits a revisar (git log develop..HEAD)

````
dac4dd3 chore(TASK-167): resultado y autorrevision
486cd6d fix(TASK-167): 4D-87 la ultima estable esperada sale de la API, no del algoritmo de install.sh
6120048 fix(TASK-167): 4D-88 un solo montaje de la release de ensayo en release-ensayo.sh
91cdb18 fix(TASK-167): 4D-86 con wget se rechaza lo bajado tras una redireccion que no es a https
5134372 fix(TASK-167): 4D-93 la clave de GitLab lleva las ordenes del perfil
96eaba6 fix(TASK-167): 4D-94 observado.json a la evidencia de TASK-021 y TASK-022 y origen con la ruta real
b8899c3 fix(TASK-167): 4D-91 un solo lector del TSV de toolsaweb en tests/comun
330fdec fix(TASK-167): 4D-89 un solo bucle de mutaciones del lint en xtask
d5e96c9 fix(TASK-167): 4D-90 un solo helper bash en xtask para lanzar run:
59bc090 fix(TASK-167): 4D-92 sufijo_valido unico y un solo mensaje en clase_de_tag
4aedf45 chore(TASK-167): tarea en curso
````

## Diff de tu dominio (8 fichero(s) de 29; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/distribucion/src/lib.rs b/crates/distribucion/src/lib.rs
index 9d82d66..45bee9d 100644
--- a/crates/distribucion/src/lib.rs
+++ b/crates/distribucion/src/lib.rs
@@ -169,11 +169,16 @@ pub fn version_valida(v: &str) -> bool {
         && partes
             .iter()
             .all(|p| !p.is_empty() && p.len() <= 9 && p.bytes().all(|b| b.is_ascii_digit()))
-        && sufijo.is_none_or(|s| {
-            !s.is_empty()
-                && s.bytes()
-                    .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
-        })
+        && sufijo.is_none_or(sufijo_valido)
+}
+
+/// El sufijo de una version o de un tag de prerelease: no vacio, con
+/// alfanumericos, `.` y `-`. La unica regla para [`version_valida`] y
+/// [`clase_de_tag`] (4D-92).
+fn sufijo_valido(s: &str) -> bool {
+    !s.is_empty()
+        && s.bytes()
+            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
 }
 
 /// Lee un `SHA256SUMS` con el formato de [`sumas`] (tambien el modo binario
@@ -270,25 +275,17 @@ pub enum Clase {
 /// (prerelease), con `<version>` la del workspace: asi el `tc2 --version` del
 /// binario publicado coincide con el tag.
 pub fn clase_de_tag(tag: &str, version: &str) -> Result<Clase, String> {
+    let error = || format!("el tag «{tag}» no es v{version} ni v{version}-<sufijo>");
     let resto = tag
         .strip_prefix('v')
         .and_then(|r| r.strip_prefix(version))
-        .ok_or_else(|| format!("el tag «{tag}» no es v{version} ni v{version}-<sufijo>"))?;
+        .ok_or_else(error)?;
     if resto.is_empty() {
         return Ok(Clase::Estable);
     }
     match resto.strip_prefix('-') {
-        Some(sufijo)
-            if !sufijo.is_empty()
-                && sufijo
-                    .bytes()
-                    .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-') =>
-        {
-            Ok(Clase::Prerelease)
-        }
-        _ => Err(format!(
-            "el tag «{tag}» no es v{version} ni v{version}-<sufijo>"
-        )),
+        Some(sufijo) if sufijo_valido(sufijo) => Ok(Clase::Prerelease),
+        _ => Err(error()),
     }
 }
 
@@ -525,4 +522,17 @@ mod tests {
             assert!(clase_de_tag(malo, "0.0.0").is_err(), "{malo}");
         }
     }
+
+    #[test]
+    fn los_dos_caminos_de_error_del_tag_dan_el_mismo_mensaje() {
+        let esperado = "el tag «X» no es v0.0.0 ni v0.0.0-<sufijo>";
+        // Sin el prefijo `v<version>` y con un sufijo que no vale.
+        for (malo, prueba) in [("v0.0.1", "prefijo"), ("v0.0.0-a b", "sufijo")] {
+            assert_eq!(
+                clase_de_tag(malo, "0.0.0"),
+                Err(esperado.replace('X', malo)),
+                "{prueba}"
+            );
+        }
+    }
 }
diff --git a/crates/tc2/src/grafo.rs b/crates/tc2/src/grafo.rs
index a56d4e2..51fd30d 100644
--- a/crates/tc2/src/grafo.rs
+++ b/crates/tc2/src/grafo.rs
@@ -599,41 +599,38 @@ mod tests {
         assert_eq!(Nodo::de(&d2).estado(), Some("en-curso"));
     }
 
-    /// Instantanea de ToolsaWeb (SHA en la cabecera de cada fichero; D1):
-    /// `tareas.tsv` y `hitos.txt` salen de `cargar` y `titulos_de_hitos` de
-    /// `scripts/grafo-tareas.py`, y `esperado.txt` son las lineas «En
-    /// marcha» y «Listas para empezar» del `ROADMAP.md` de ese commit, en el
-    /// que `grafo-tareas.py --comprobar` sale 0.
-    const TW_TAREAS: &str = include_str!("../tests/fixtures/toolsaweb-1fc94425/tareas.tsv");
-    const TW_HITOS: &str = include_str!("../tests/fixtures/toolsaweb-1fc94425/hitos.txt");
-    const TW_ESPERADO: &str = include_str!("../tests/fixtures/toolsaweb-1fc94425/esperado.txt");
-
-    /// `id\tsprint\testado\tdescartada(si|no)\tdependencias(,)`.
+    /// Instantanea de ToolsaWeb (D1): el lector de `tareas.tsv` de los tests
+    /// de integracion, el mismo fichero (4D-91). En ese commit
+    /// `grafo-tareas.py --comprobar` sale 0.
+    #[path = "../../../tests/comun/toolsaweb.rs"]
+    #[allow(dead_code, clippy::panic)]
+    mod toolsaweb;
+    use toolsaweb::{TW_ESPERADO, TW_HITOS, TW_TAREAS};
+
+    /// Los nodos de las filas de `tareas.tsv`.
     fn nodos_tsv(tsv: &str) -> Vec<Nodo> {
-        tsv.lines()
-            .map(|l| l.trim_end_matches('\r'))
-            .filter(|l| !l.is_empty() && !l.starts_with('#'))
-            .map(|l| {
-                let c: Vec<&str> = l.split('\t').collect();
-                let campo = |i: usize| c.get(i).copied().unwrap_or_default();
-                Nodo {
-                    id: campo(0).to_owned(),
-                    sprint: campo(1).parse().unwrap_or(u32::MAX),
-                    fase: if campo(3) == "si" {
-                        Fase::Descartada
-                    } else {
-                        Fase::Viva(campo(2).to_owned())
-                    },
-                    dependencias: campo(4)
-                        .split(',')
-                        .filter(|d| !d.is_empty())
-                        .map(str::to_owned)
-                        .collect(),
-                }
+        toolsaweb::leer(tsv)
+            .into_iter()
+            .map(|f| Nodo {
+                id: f.id,
+                sprint: f.sprint,
+                fase: if f.descartada {
+                    Fase::Descartada
+                } else {
+                    Fase::Viva(f.estado)
+                },
+                dependencias: f.dependencias,
             })
             .collect()
     }
 
+    /// Un sprint que no es un numero es un fixture roto, no un nodo al final.
+    #[test]
+    #[should_panic(expected = "sprint no numerico")]
+    fn tsv_con_sprint_no_numerico_es_fixture_roto() {
+        nodos_tsv("TASK-001\tx\ten-curso\tno\t\n");
+    }
+
     /// IDs de la linea `- **<titulo>:** TASK-1 (x), TASK-2` del ROADMAP.
     fn linea_esperada(titulo: &str) -> Vec<String> {
         crate::roadmap::generar::ids_de_la_linea(TW_ESPERADO, titulo).unwrap_or_default()
diff --git a/xtask/src/instaladores.rs b/xtask/src/instaladores.rs
index c3e0bdd..2e25074 100644
--- a/xtask/src/instaladores.rs
+++ b/xtask/src/instaladores.rs
@@ -176,3 +176,91 @@ fn install_sh_usa_las_marcas_que_quita_desinstalar() {
     assert!(ps1.contains("function Add-PathUsuario"));
     assert!(ps1.contains(r"taskcodetwo\bin"));
 }
+
+/// La definicion de la funcion `nombre` de un script sh: de `nombre() {` a la
+/// primera `}` en la columna 0.
+fn funcion_sh(texto: &str, nombre: &str) -> String {
+    let inicio = format!("{nombre}() {{\n");
+    let desde = texto
+        .find(&inicio)
+        .unwrap_or_else(|| panic!("sin funcion {nombre}"));
+    let resto = &texto[desde..];
+    let fin = resto
+        .find("\n}\n")
+        .unwrap_or_else(|| panic!("{nombre} sin cerrar"));
+    resto[..fin + 3].to_owned()
+}
+
+/// 4D-86 (A10-05): con wget, `redirecciones_https` (de `install.sh`, tal
+/// cual) acepta las cabeceras de `wget -S` de busybox y de GNU con todas las
+/// redirecciones a https, y rechaza una a http, una relativa o la de GNU con
+/// `[following]`, tambien con finales CRLF.
+#[test]
+fn redirecciones_https_solo_acepta_https() {
+    let sh = leer("install.sh");
+    let funciones = format!(
+        "{}{}",
+        funcion_sh(&sh, "destinos"),
+        funcion_sh(&sh, "redirecciones_https")
+    );
+    let busybox_https = "Connecting to github.com (140.82.121.4:443)\n  HTTP/1.1 302 Found\n  Location: https://objects.githubusercontent.com/x\n  HTTP/1.1 200 OK\n";
+    let gnu_https = "  HTTP/1.1 302 Found\n  location: https://objects.githubusercontent.com/x\nLocation: https://objects.githubusercontent.com/x [following]\n  HTTP/1.1 200 OK\n";
+    let casos = [
+        ("sin redireccion", "  HTTP/1.1 200 OK\n".to_owned(), true),
+        ("busybox a https", busybox_https.to_owned(), true),
+        ("gnu a https", gnu_https.to_owned(), true),
+        ("crlf a https", busybox_https.replace('\n', "\r\n"), true),
+        (
+            "busybox a http",
+            busybox_https.replace("Location: https://", "Location: http://"),
+            false,
+        ),
+        (
+            "gnu a http con [following]",
+            "  HTTP/1.1 302 Found\n  Location: https://a/x\nLocation: http://b/x [following]\n"
+                .to_owned(),
+            false,
+        ),
+        (
+            "crlf a http",
+            busybox_https
+                .replace("Location: https://", "Location: http://")
+                .replace('\n', "\r\n"),
+            false,
+        ),
+        (
+            "relativa",
+            "  HTTP/1.1 302 Found\n  Location: /releases/x\n".to_owned(),
+            false,
+        ),
+    ];
+    for (caso, cabeceras, acepta) in casos {
+        let script = format!("{funciones}redirecciones_https \"$CABECERAS\"");
+        let r = crate::workflows::bash(&script, &[("CABECERAS", &cabeceras)]);
+        assert_eq!(r.is_ok(), acepta, "{caso}: {r:?}");
+    }
+}
+
+/// 4D-86: las dos ramas de wget (`descargar` y `ultima_version`) pasan por
+/// `redirecciones_https`, y el Location de la version sale de `destinos`.
+#[test]
+fn las_dos_ramas_de_wget_miran_las_redirecciones() {
+    let sh = leer("install.sh");
+    for nombre in ["descargar", "ultima_version"] {
+        let f = funcion_sh(&sh, nombre);
+        let rama = f
+            .split_once("elif hay wget; then")
+            .and_then(|(_, r)| r.split_once("  else\n"))
+            .map(|(r, _)| r)
+            .unwrap_or_else(|| panic!("{nombre} sin rama wget"));
+        assert!(
+            rama.contains("redirecciones_https \"$cabeceras\""),
+            "{nombre}: la rama wget no mira las redirecciones"
+        );
+    }
+    assert_eq!(
+        sh.matches("sed -n 's/^ *[Ll]ocation: *//p'").count(),
+        1,
+        "un solo lector de Location"
+    );
+}
diff --git a/xtask/src/workflows.rs b/xtask/src/workflows.rs
index 4d33084..a298bf0 100644
--- a/xtask/src/workflows.rs
+++ b/xtask/src/workflows.rs
@@ -973,6 +973,28 @@ fn ruta_bash() -> PathBuf {
     ruta
 }
 
+/// Ejecuta `script` con el `bash` de [`ruta_bash`] (`bash -c`) y el `entorno`
+/// dado: `Ok` con lo que imprime, recortado, o `Err` con el codigo de salida y
+/// el error. La unica forma de lanzar un `run:` o un trozo de script desde
+/// las pruebas de `xtask` (4D-90).
+pub(crate) fn bash(script: &str, entorno: &[(&str, &str)]) -> Result<String, String> {
+    let proceso = std::process::Command::new(ruta_bash())
+        .arg("-c")
+        .arg(script)
+        .envs(entorno.iter().copied())
+        .output()
+        .unwrap_or_else(|e| panic!("bash no arranca (hace falta bash en el PATH): {e}"));
+    if proceso.status.success() {
+        Ok(String::from_utf8_lossy(&proceso.stdout).trim().to_owned())
+    } else {
+        Err(format!(
+            "{:?}: {}",
+            proceso.status.code(),
+            String::from_utf8_lossy(&proceso.stderr).trim()
+        ))
+    }
+}
+
 /// Ejecuta con `bash` el `run:` de «Perfiles del evento» extraido de `texto`,
 /// con el entorno del paso simulado, y devuelve lo que escribe en
 /// `GITHUB_OUTPUT` (o el error y el codigo de salida).
@@ -992,28 +1014,20 @@ fn perfiles_del_evento(
         N.fetch_add(1, Ordering::Relaxed)
     ));
     std::fs::write(&salida, "").unwrap_or_else(|e| panic!("{}: {e}", salida.display()));
-    let proceso = std::process::Command::new(ruta_bash())
-        .arg("-c")
-        .arg(&script)
-        .env("EVENTO", evento)
-        .env("BASE", base)
-        .env("ORIGEN", origen)
-        .env("FORZADOS", "")
-        .env("COLA", cola)
-        .env("GITHUB_OUTPUT", &salida)
-        .output()
-        .unwrap_or_else(|e| panic!("bash no arranca (hace falta bash en el PATH): {e}"));
+    let resultado = bash(
+        &script,
+        &[
+            ("EVENTO", evento),
+            ("BASE", base),
+            ("ORIGEN", origen),
+            ("FORZADOS", ""),
+            ("COLA", cola),
+            ("GITHUB_OUTPUT", &salida.to_string_lossy()),
+        ],
+    );
     let escrito = std::fs::read_to_string(&salida).unwrap_or_default();
     let _ = std::fs::remove_file(&salida);
-    if proceso.status.success() {
-        Ok(escrito.trim().to_owned())
-    } else {
-        Err(format!(
-            "{:?}: {}",
-            proceso.status.code(),
-            String::from_utf8_lossy(&proceso.stderr).trim()
-        ))
-    }
+    resultado.map(|_| escrito.trim().to_owned())
 }
 
 /// Adenda F5-3 de F1-7 (D1): con `cola-de-merge` el PR corre la impacto y el
@@ -1085,22 +1099,7 @@ fn la_cola_de_merge_elige_los_perfiles_del_evento() {
 /// entorno del paso simulado; devuelve lo que imprime o el codigo de salida y
 /// el error.
 fn runner_propio(texto: &str, entorno: &[(&str, &str)]) -> Result<String, String> {
-    let script = run_del_paso(texto, "buscar", "Runner propio");
-    let proceso = std::process::Command::new(ruta_bash())
-        .arg("-c")
-        .arg(&script)
-        .envs(entorno.iter().copied())
-        .output()
-        .unwrap_or_else(|e| panic!("bash no arranca (hace falta bash en el PATH): {e}"));
-    if proceso.status.success() {
-        Ok(String::from_utf8_lossy(&proceso.stdout).trim().to_owned())
-    } else {
-        Err(format!(
-            "{:?}: {}",
-            proceso.status.code(),
-            String::from_utf8_lossy(&proceso.stderr).trim()
-        ))
-    }
+    bash(&run_del_paso(texto, "buscar", "Runner propio"), entorno)
 }
 
 /// Entradas del workflow con el runner de la pesada dado (JSON de runs-on) y
@@ -1644,6 +1643,46 @@ jobs:
           gh api repos/x/check-runs
 ";
 
+/// Aplica cada caso `(original, mutado, esperado)` sobre `base` (la primera
+/// aparicion de `original`) y exige que `errores` del texto mutado traiga uno
+/// que contenga `esperado`. El unico bucle de mutaciones del lint (4D-89):
+/// los validadores que devuelven `Result<(), String>` entran con
+/// `|t| f(t).err().into_iter().collect()`.
+fn mutaciones_dan_su_error(
+    base: &str,
+    casos: &[(&str, &str, &str)],
+    errores: impl Fn(&str) -> Vec<String>,
+) {
+    for (original, mutado, esperado) in casos {
+        assert!(base.contains(original), "el caso no casa: {original}");
+        let errores = errores(&base.replacen(original, mutado, 1));
+        assert!(
+            errores.iter().any(|e| e.contains(esperado)),
+            "«{esperado}» no salio; errores: {errores:?}"
+        );
+    }
+}
+
+/// Un validador sin errores no cumple ninguna mutacion.
+#[test]
+#[should_panic(expected = "no salio")]
+fn una_mutacion_sin_su_error_da_rojo() {
+    mutaciones_dan_su_error(
+        BUENO,
+        &[("permissions: {}", "permissions: {}", "x")],
+        |_| Vec::new(),
+    );
+}
+
+/// Un caso cuyo `original` no esta en la base es un caso roto.
+#[test]
+#[should_panic(expected = "el caso no casa")]
+fn un_caso_que_no_casa_da_rojo() {
+    mutaciones_dan_su_error(BUENO, &[("no esta en BUENO", "x", "x")], |_| {
+        vec!["x".to_owned()]
+    });
+}
+
 #[test]
 fn el_caso_positivo_pasa() {
     assert_eq!(lint_github(BUENO), Vec::<String>::new());
@@ -1714,15 +1753,7 @@ fn cada_mutacion_prohibida_da_su_error() {
             "accion no admitida: actions/github-script",
         ),
     ];
-    for (original, mutado, esperado) in casos {
-        assert!(BUENO.contains(original), "el caso no casa: {original}");
-        let texto = BUENO.replacen(original, mutado, 1);
-        let errores = lint_github(&texto);
-        assert!(
-            errores.iter().any(|e| e.contains(esperado)),
-            "«{esperado}» no salio; errores: {errores:?}"
-        );
-    }
+    mutaciones_dan_su_error(BUENO, &casos, lint_github);
     let llamador = "on:\n  push:\npermissions: {}\njobs:\n  v:\n    permissions:\n      contents: read\n    uses: o/r/.github/workflows/x.yml@0000000000000000000000000000000000000000\n    secrets: inherit\n";
     assert!(
         lint_github(llamador)
@@ -1831,14 +1862,7 @@ fn el_lint_ve_la_raiz_y_las_formas_alternativas() {
             "tojson(github en run",
         ),
     ];
-    for (original, mutado, esperado) in casos {
-        assert!(BUENO.contains(original), "el caso no casa: {original}");
-        let errores = lint_github(&BUENO.replacen(original, mutado, 1));
-        assert!(
-            errores.iter().any(|e| e.contains(esperado)),
-            "«{esperado}» no salio; errores: {errores:?}"
-        );
-    }
+    mutaciones_dan_su_error(BUENO, &casos, lint_github);
 }
 
 /// Un job que llama a otro workflow reutilizable lo fija por SHA.
@@ -2095,6 +2119,80 @@ fn las_reglas_de_gitlab_no_leen_variables_de_job() {
     );
 }
 
+/// Las lineas `ordenes=` y `clave=` del `after_script` de la plantilla, tal
+/// cual, para ejecutarlas con `bash`.
+fn clave_de_gitlab(texto: &str) -> String {
+    let (_, cuerpo) = plantilla(texto);
+    let mut despues = Vec::new();
+    if let Some(s) = cuerpo
+        .get(".tc2-verificacion")
+        .and_then(|b| b.get("after_script"))
+    {
+        s.escalares("after_script", &mut despues);
+    }
+    let lineas: Vec<&str> = despues
+        .iter()
+        .flat_map(|(_, bloque)| bloque.lines())
+        .map(str::trim)
+        .filter(|l| l.starts_with("ordenes=") || l.starts_with("clave="))
+        .collect();
+    assert_eq!(lineas.len(), 2, "{despues:?}");
+    lineas.join("\n")
+}
+
+/// 4D-93 (A10-03): en GitLab la clave de la cache lleva las ordenes
+/// (comando, argumentos del perfil y huella local), como la del workflow
+/// (`verificacion.yml`, `ordenes`): otro comando, otros argumentos u otra
+/// huella local dan otra clave. Se ejecutan las lineas reales del
+/// `after_script`. Y cada job enlaza `TC2_ARGUMENTOS` con los argumentos de
+/// su perfil.
+#[test]
+fn la_clave_de_gitlab_lleva_las_ordenes() {
+    let texto = leer(PLANTILLA);
+    let script = format!(
+        "runner=r; huella=h\n{}\nprintf '%s' \"$clave\"",
+        clave_de_gitlab(&texto)
+    );
+    let base = [
+        ("TC2_PERFIL", "completa"),
+        ("TC2_COMANDO", "scripts/verificar.sh"),
+        ("TC2_ARGUMENTOS", "--perfil completa"),
+        ("TC2_HUELLA_LOCAL", "rustc -V"),
+    ];
+    let clave = |cambio: Option<(&str, &str)>| {
+        let entorno: Vec<(&str, &str)> = base
+            .iter()
+            .map(|&(k, v)| match cambio {
+                Some((c, nuevo)) if c == k => (k, nuevo),
+                _ => (k, v),
+            })
+            .collect();
+        bash(&script, &entorno).unwrap_or_else(|e| panic!("{e}"))
+    };
+    let original = clave(None);
+    assert!(es_sha(&original), "{original}");
+    for (variable, otro) in [
+        ("TC2_COMANDO", "scripts/otro.sh"),
+        ("TC2_ARGUMENTOS", "--perfil pesada"),
+        ("TC2_HUELLA_LOCAL", "cargo -V"),
+    ] {
+        assert_ne!(clave(Some((variable, otro))), original, "{variable}");
+    }
+    let (_, cuerpo) = plantilla(&texto);
+    for perfil in ["rapida", "impacto", "completa", "pesada"] {
+        let variables = cuerpo
+            .get(&format!("verificacion-{perfil}"))
+            .and_then(|j| j.get("variables"));
+        assert_eq!(
+            variables
+                .and_then(|v| v.get("TC2_ARGUMENTOS"))
+                .and_then(Nodo::texto),
+            Some(format!("$[[ inputs.argumentos-{perfil} ]]").as_str()),
+            "{perfil}"
+        );
+    }
+}
+
 // --- Revisor IA (F6-3) -----------------------------------------------------------
 
 const REVISION_IA: &str = ".github/workflows/revision-ia.yml";
@@ -2797,14 +2895,7 @@ fn cada_mutacion_del_revisor_da_su_error() {
             "inputs. en run",
         ),
     ];
-    for (original, mutado, esperado) in casos {
-        assert!(texto.contains(original), "el caso no casa: {original}");
-        let errores = lint_revision(&texto.replacen(original, mutado, 1));
-        assert!(
-            errores.iter().any(|e| e.contains(esperado)),
-            "«{esperado}» no salio; errores: {errores:?}"
-        );
-    }
+    mutaciones_dan_su_error(&texto, &casos, lint_revision);
     // Un checkout en el publicador: privilegio por el entorno.
     let con_checkout = texto.replacen(
         "    steps:\n      - name: Publicar",
@@ -2847,14 +2938,12 @@ fn cada_mutacion_del_revisor_da_su_error() {
             "publicar no lee el artefacto revision-ia-hallazgos",
         ),
     ];
-    for (original, mutado, esperado) in artefactos {
-        assert!(texto.contains(original), "el caso no casa: {original}");
-        let r = validar_sube_lo_que_lee_publicar(&texto.replacen(original, mutado, 1));
-        assert!(
-            r.as_ref().is_err_and(|e| e.contains(esperado)),
-            "«{esperado}» no salio: {r:?}"
-        );
-    }
+    mutaciones_dan_su_error(&texto, &artefactos, |t| {
+        validar_sube_lo_que_lee_publicar(t)
+            .err()
+            .into_iter()
+            .collect()
+    });
     // F6-5: una mutacion por regla del veredicto da rojo.
     let veredicto: [(&str, &str, &str); 8] = [
         (
@@ -2902,14 +2991,12 @@ fn cada_mutacion_del_revisor_da_su_error() {
             "success como literal",
         ),
     ];
-    for (original, mutado, esperado) in veredicto {
-        assert!(texto.contains(original), "el caso no casa: {original}");
-        let r = publicar_transporta_el_veredicto(&texto.replacen(original, mutado, 1));
-        assert!(
-            r.as_ref().is_err_and(|e| e.contains(esperado)),
-            "«{esperado}» no salio: {r:?}"
-        );
-    }
+    mutaciones_dan_su_error(&texto, &veredicto, |t| {
+        publicar_transporta_el_veredicto(t)
+            .err()
+            .into_iter()
+            .collect()
+    });
     // F6-6: una mutacion por regla de las rondas da rojo.
     let rondas: [(&str, &str, &str); 9] = [
         (
@@ -2958,14 +3045,9 @@ fn cada_mutacion_del_revisor_da_su_error() {
             "validar sin --abiertos",
         ),
     ];
-    for (original, mutado, esperado) in rondas {
-        assert!(texto.contains(original), "el caso no casa: {original}");
-        let r = rondas_en_el_workflow(&texto.replacen(original, mutado, 1));
-        assert!(
-            r.as_ref().is_err_and(|e| e.contains(esperado)),
-            "«{esperado}» no salio: {r:?}"
-        );
-    }
+    mutaciones_dan_su_error(&texto, &rondas, |t| {
+        rondas_en_el_workflow(t).err().into_iter().collect()
+    });
     // F6-7: una mutacion por regla de los datos inertes da rojo.
     let inertes: [(&str, &str, &str); 7] = [
         (
@@ -3004,14 +3086,9 @@ fn cada_mutacion_del_revisor_da_su_error() {
             "job consultar: run envia a stdout datos del PR o del modelo",
         ),
     ];
-    for (original, mutado, esperado) in inertes {
-        assert!(texto.contains(original), "el caso no casa: {original}");
-        let r = datos_inertes_en_el_workflow(&texto.replacen(original, mutado, 1));
-        assert!(
-            r.as_ref().is_err_and(|e| e.contains(esperado)),
-            "«{esperado}» no salio: {r:?}"
-        );
-    }
+    mutaciones_dan_su_error(&texto, &inertes, |t| {
+        datos_inertes_en_el_workflow(t).err().into_iter().collect()
+    });
 }
 
 /// F6-7, menores de la ronda 1: el lint de datos a stdout ve las variantes
````

## Excluido del diff (6 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-167/tarea.md                                                     |  51 -----------
 tareas/{01-en-diseno => 02-en-curso}/TASK-167/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-167/planificacion/plan-final.md                 |   0
 tareas/02-en-curso/TASK-167/tarea.md                                                      | 233 +++++++++++++++++++++++++++++++++++++++++++++++
 tareas/04-terminadas/TASK-021/evidencia/observado.json                                    | 504 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/04-terminadas/TASK-022/evidencia/observado-e2e.json                                |  14 +++
 6 files changed, 751 insertions(+), 51 deletions(-)
````

## Tests del diff (4 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/comun/mod.rs" ":(literal)crates/tc2/tests/comun/toolsaweb.rs" ":(literal)crates/tc2/tests/plataforma_gitlab.rs" ":(literal)crates/tc2/tests/roadmap.rs"
````

````
crates/tc2/tests/comun/mod.rs         |  1 +
 crates/tc2/tests/comun/toolsaweb.rs   | 53 +++++++++++++++++++++++++++++++++++++++++++++++++++++
 crates/tc2/tests/plataforma_gitlab.rs | 45 +++++++++++++++++++++++++++++++++++++++++++++
 crates/tc2/tests/roadmap.rs           | 30 ++++++++----------------------
 4 files changed, 107 insertions(+), 22 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `destinos` (instalar/install.sh:49) ~ `destino` (crates/tc2/src/ciclo/liberar.rs:292), `Destino` (crates/tc2/src/estado/pendientes.rs:35), `Destino` (crates/tc2/src/plataforma/deteccion.rs:21) y 1 mas

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `redireccion_http` (.github/scripts/probar-instalador.sh:183) ~ `redirecciones_https` (instalar/install.sh:55)

