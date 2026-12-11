# Peticion de revision — TASK-186 (ronda 2)

- Tarea: TASK-186 — historia de la rama de estado de tc2 actualizar (parte b de TASK-064b)
- Rama revisada: feature/task-186-historia-de-la-rama-de-estado-de-tc2-act
- Rama base: develop
- Commit revisado (HEAD): 6b50f666c9e8771a68a3e503f2b4124eea6219e2
- Fecha: 2026-12-11
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-186 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 11563d768c3cac2c4ee294cf7cd761b83c152a8d (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (6 hallazgo(s)))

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

- tareas/03-en-revision/TASK-186/tarea.md
- tareas/03-en-revision/TASK-186/planificacion/
- crates/tc2/src/git/estado.rs
- crates/tc2/src/i18n/catalogo/git.rs
- crates/tc2/src/migrar/historia.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 3 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido (3a4e3dac) | crates/tc2/src/migrar/historia.rs:600 | informe-revision-1-rust-wasm-reviewer.md |
| IMP-2 | IMPORTANTE | corregido (3a4e3dac) | crates/tc2/src/git/estado.rs:146 | informe-revision-1-rust-wasm-reviewer.md |
| IMP-3 | IMPORTANTE | pasa a TASK-187 | crates/tc2/src/migrar.rs | informe-revision-1-rust-wasm-reviewer.md |

## Commits a revisar (git log 11563d768c3cac2c4ee294cf7cd761b83c152a8d..HEAD)

````
6b50f666 chore(TASK-186): autorrevision ronda 2 y hallazgos para TASK-187
3a4e3dac fix(TASK-186): ronda 1, historia encadenada, rutas no UTF-8 y ramas previas
90b2fd30 chore(TASK-186): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 11563d768c3cac2c4ee294cf7cd761b83c152a8d..HEAD)

````diff
diff --git a/crates/tc2/src/git/estado.rs b/crates/tc2/src/git/estado.rs
index ca9045bd..25dec534 100644
--- a/crates/tc2/src/git/estado.rs
+++ b/crates/tc2/src/git/estado.rs
@@ -362,6 +362,18 @@ pub(crate) fn entradas_de_arbol(
         Subcomando::LsTree,
         &["-r", "-z", "--end-of-options", commit],
     )?;
+    // La salida llega como texto con perdida: una ruta que no es UTF-8
+    // saldria con U+FFFD y se escribiria con otro nombre (IMP-2 de la
+    // ronda 1 de TASK-186). Mejor no migrar que renombrar en silencio.
+    if let Some(ruta) = s
+        .split('\0')
+        .filter_map(|e| e.split_once('\t').map(|(_, r)| r))
+        .find(|r| r.contains('\u{FFFD}'))
+    {
+        return Err(Informe::nuevo(op, Resultado::Rechazada)
+            .con("motivo", "ruta-no-utf8")
+            .diagnostico(Mensaje::nuevo(&txt::RUTA_NO_UTF8).con("ruta", ruta)));
+    }
     // Cada entrada: `<modo> <tipo> <objeto>\t<ruta>`.
     Ok(s.split('\0')
         .filter_map(|e| {
@@ -681,6 +693,45 @@ mod tests_stdin {
         }
     }
 
+    /// IMP-2 de la ronda 1 de TASK-186: `entradas_de_arbol` da modo,
+    /// objeto y ruta (con espacios y no ASCII) y rechaza una ruta que no es
+    /// UTF-8 en vez de devolverla con otro nombre.
+    #[test]
+    fn entradas_de_arbol_y_ruta_no_utf8() {
+        use std::io::Write;
+        let d = repo("entradas");
+        let git = Git::nuevo().con_entorno(entorno(&d));
+        std::fs::write(d.join("a b ñ.txt"), "x").unwrap();
+        sh(&d, &d, &["add", "a b ñ.txt"]).unwrap();
+        sh(&d, &d, &["commit", "-q", "-m", "uno"]).unwrap();
+        let v = entradas_de_arbol(&git, &d, "prueba", "HEAD").unwrap();
+        let blob = sh(&d, &d, &["rev-parse", "HEAD:a b ñ.txt"]).unwrap();
+        assert_eq!(
+            v,
+            [Entrada {
+                modo: "100644".to_owned(),
+                sha: blob.clone(),
+                ruta: "a b ñ.txt".to_owned(),
+            }]
+        );
+        // Una ruta con un byte suelto de latin-1 (0xE9), por plumbing.
+        let mut linea = format!("100644 {blob}\tlatin").into_bytes();
+        linea.extend_from_slice(&[0xE9, b'\0']);
+        let mut hijo = std::process::Command::new("git")
+            .current_dir(&*d)
+            .args(["update-index", "--add", "-z", "--index-info"])
+            .envs(entorno(&d))
+            .stdin(std::process::Stdio::piped())
+            .spawn()
+            .unwrap();
+        hijo.stdin.take().unwrap().write_all(&linea).unwrap();
+        assert!(hijo.wait().unwrap().success());
+        sh(&d, &d, &["commit", "-q", "-m", "latin"]).unwrap();
+        let i = entradas_de_arbol(&git, &d, "prueba", "HEAD").unwrap_err();
+        assert_eq!(i.resultado, Resultado::Rechazada);
+        assert_eq!(i.valor("motivo"), Some("ruta-no-utf8"));
+    }
+
     /// IMP-1 de TASK-170c: `listar_arbol_hasta` deja fuera, por el tamano
     /// del arbol, el fichero que pasa del tope (incluido el de justo un byte
     /// mas) y conserva el del tope exacto, tambien en subcarpetas.
diff --git a/crates/tc2/src/i18n/catalogo/git.rs b/crates/tc2/src/i18n/catalogo/git.rs
index 7b1fe200..3823c214 100644
--- a/crates/tc2/src/i18n/catalogo/git.rs
+++ b/crates/tc2/src/i18n/catalogo/git.rs
@@ -46,6 +46,10 @@ crate::i18n::textos! {
         es: "ruta invalida en la rama de estado: {ruta}",
         en: "invalid path in the state branch: {ruta}",
     }
+    RUTA_NO_UTF8 {
+        es: "una ruta del arbol no es UTF-8 ({ruta}); renombrala antes de seguir, porque copiarla le cambiaria el nombre",
+        en: "a path in the tree is not UTF-8 ({ruta}); rename it before going on, because copying it would change its name",
+    }
     HASH_OBJECT_INCOMPLETO {
         es: "git hash-object no devolvio un hash por fichero",
         en: "git hash-object did not return one hash per file",
diff --git a/crates/tc2/src/migrar/historia.rs b/crates/tc2/src/migrar/historia.rs
index ce35a444..af8a9de1 100644
--- a/crates/tc2/src/migrar/historia.rs
+++ b/crates/tc2/src/migrar/historia.rs
@@ -398,6 +398,10 @@ mod tests {
         )
         .unwrap();
         sh(&d, &r, &["commit", "-q", "-m", "0.16"]).unwrap();
+        // Un segundo commit sobre `tareas/`: la historia tiene que llegar
+        // entera a la rama de estado (IMP-1 de la ronda 1).
+        escribir("tareas/ROADMAP.md", b"# Roadmap\n\n- TASK-001\n");
+        sh(&d, &r, &["commit", "-q", "-am", "roadmap"]).unwrap();
         let g = Git::nuevo().con_entorno(entorno(&d));
         (d, g)
     }
@@ -452,6 +456,12 @@ mod tests {
             );
         }
         assert_eq!(cambios.lines().count(), 5, "{cambios}");
+        // La historia, encadenada: los dos commits de `tareas/` en el split,
+        // el aplanado sobre el split y el formato 2 sobre el aplanado.
+        let padre = |c: &str| sh(&d, &r, &["rev-parse", &format!("{c}^")]).unwrap();
+        assert_eq!(sh(&d, &r, &["rev-list", "--count", &h.split]).unwrap(), "2");
+        assert_eq!(padre(&h.aplanado), h.split);
+        assert_eq!(padre(&h.formato2), h.aplanado);
         assert!(
             sh(&d, &r, &["log", "-1", "--format=%B", &h.aplanado])
                 .unwrap()
@@ -568,6 +578,36 @@ mod tests {
         assert_eq!(refs(&r), antes);
     }
 
+    /// Con `actualizar/formato-2` ya creada tambien se niega antes de
+    /// escribir (MEN-1 de la ronda 1).
+    #[test]
+    fn rama_de_formato_2_previa() {
+        let (d, g) = repo_016("previa");
+        let (r, base, plan, config_2) = preparar(&d, &g);
+        sh(&d, &r, &["branch", "actualizar/formato-2", &base]).unwrap();
+        let e = construir(&g, &r, &base, &plan, &config_2).unwrap_err();
+        assert_eq!(e.valor("motivo"), Some("rama-formato-2-previa"), "{e:?}");
+        assert!(
+            sh(
+                &d,
+                &r,
+                &["rev-parse", "--verify", "-q", "taskcodetwo/tareas"]
+            )
+            .is_err()
+        );
+    }
+
+    /// `/tareas/` se anade una vez: no se repite si ya estaba (con o sin
+    /// barras) y no pega la linea a la anterior.
+    #[test]
+    fn gitignore_con_tareas() {
+        assert_eq!(con_tareas_ignoradas(""), "/tareas/\n");
+        assert_eq!(con_tareas_ignoradas("target/"), "target/\n/tareas/\n");
+        for ya in ["tareas\n", "x\n tareas/ \n", "/tareas", "/tareas/\n"] {
+            assert_eq!(con_tareas_ignoradas(ya), ya);
+        }
+    }
+
     /// Un plan cuyo `hash` ya no es el del `tarea.md` sale `rechazada
     /// motivo=plan-distinto`; y si la rama de estado aparece entre
     /// `construir` y `fijar` sin ser antepasada (`adelantar` da `diverge`),
````

## Excluido del diff (6 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 11563d768c3cac2c4ee294cf7cd761b83c152a8d..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/00-planificadas/TASK-187/tarea.md                                                    |    2 +
 tareas/{02-en-curso => 03-en-revision}/TASK-186/planificacion/brainstorm/peticion-plan-1.md |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-186/planificacion/plan-final.md                 |    0
 tareas/03-en-revision/TASK-186/revision/informe-revision-1-rust-wasm-reviewer.md            |   28 +++
 tareas/03-en-revision/TASK-186/revision/peticion-revision-1-rust-wasm-reviewer.md           | 1098 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-186/tarea.md                                    |   11 +-
 6 files changed, 1136 insertions(+), 3 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

