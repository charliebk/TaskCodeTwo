# Peticion de revision — TASK-058c (ronda 2)

- Tarea: TASK-058c — minutos de CI repetidos por la API (parte c de TASK-058)
- Rama revisada: feature/task-058-f8-1-metricas-tiempo-por-fase-rondas-hal
- Rama base: develop
- Commit revisado (HEAD): 45f8c75eb986adb08d0f974db475128bd7f5abe9
- Fecha: 2026-12-07
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-058c (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde f4b2224be3c9fd1918da3531e17a2fceb3873e0b (el commit revisado en la ronda anterior)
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
informe de esta ronda (informe-revision-2-rust-wasm-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-058c/tarea.md
- tareas/03-en-revision/TASK-058c/planificacion/
- crates/tc2/src/metricas/mod.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 2 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/metricas/mod.rs:529-556 (`ci_de_filas`) | informe-revision-1-rust-wasm-reviewer.md |

## Commits a revisar (git log f4b2224be3c9fd1918da3531e17a2fceb3873e0b..HEAD)

````
45f8c75e docs(TASK-058c): veredicto de la ronda 1 a cambios-solicitados por el IMPORTANTE
3c3ee7b5 docs(TASK-058c): estado corregido en el informe de la ronda 1
3d3b11f0 docs(TASK-058c): correcciones de la ronda 1 y autorrevision
68c4e97f fix(TASK-058c): CI por repo lee cada rama una vez y no da 0 sin dato
20eb7069 chore(TASK-058c): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff f4b2224be3c9fd1918da3531e17a2fceb3873e0b..HEAD)

````diff
diff --git a/crates/tc2/src/metricas/mod.rs b/crates/tc2/src/metricas/mod.rs
index 08b24699..ff144710 100644
--- a/crates/tc2/src/metricas/mod.rs
+++ b/crates/tc2/src/metricas/mod.rs
@@ -23,6 +23,7 @@ pub mod fuente;
 pub mod hallazgos;
 pub mod presupuesto;
 
+use std::collections::BTreeMap;
 use std::path::{Path, PathBuf};
 
 use serde_json::{Value, json};
@@ -32,7 +33,7 @@ use crate::contrato::{Informe, Resultado, valor_de};
 use crate::git::Git;
 use crate::i18n::catalogo::metricas as txt;
 use crate::i18n::{Idioma, Mensaje};
-use crate::plataforma::{Paso, Personas, Plataforma, Rol};
+use crate::plataforma::{Paso, Personas};
 
 pub use agregado::{CifraTokens, GrupoVersion, por_version};
 pub use ci::{Linea, NOTA_TASK_403, lineas_de_resumen, parsear_linea, repetidas};
@@ -303,81 +304,75 @@ fn ci_de_filas(
             }
         };
 
-        let mut lineas_repo: Vec<ci::Linea> = Vec::new();
-        let mut intentos = 0usize;
-        let mut fallos = 0usize;
-
-        for &i in &indices {
-            let rama = ramas[i].as_deref();
-            let (pr, repetidas_t, lineas) =
-                match leer_ci_tarea(conectada.plataforma.as_ref(), conectada.rol, rama) {
-                    Ok(v) => {
-                        if rama.is_some() {
-                            intentos += 1;
-                        }
-                        v
-                    }
-                    Err(_) => {
-                        fallos += 1;
-                        intentos += 1;
-                        (None, None, Vec::new())
-                    }
-                };
-            lineas_repo.extend(lineas);
-            ci_tareas.push(CiTarea {
-                proyecto: proyecto.clone(),
-                id: filas[i].id.clone(),
-                pr,
-                repetidas: repetidas_t,
-            });
-        }
-
-        if intentos > 0 && fallos == intentos {
+        let tareas: Vec<(&str, Option<&str>)> = indices
+            .iter()
+            .map(|&i| (filas[i].id.as_str(), ramas[i].as_deref()))
+            .collect();
+        let (p, rol) = (conectada.plataforma.as_ref(), conectada.rol);
+        let (tareas_ci, repo, fallo) =
+            ci_de_proyecto(proyecto, &tareas, |r| p.verificacion_de_rama(rol, r));
+        if fallo {
             sin_leer.push(proyecto.clone());
-            for t in ci_tareas.iter_mut().filter(|t| &t.proyecto == proyecto) {
-                t.repetidas = None;
-                t.pr = None;
-            }
-            ci_repos.push(CiRepo {
-                proyecto: proyecto.clone(),
-                repetidas: None,
-            });
-        } else if intentos > fallos {
-            ci_repos.push(CiRepo {
-                proyecto: proyecto.clone(),
-                repetidas: Some(repetidas(&lineas_repo)),
-            });
-        } else {
-            ci_repos.push(CiRepo {
-                proyecto: proyecto.clone(),
-                repetidas: None,
-            });
         }
+        ci_tareas.extend(tareas_ci);
+        ci_repos.push(repo);
     }
 
     (ci_tareas, ci_repos, sin_leer)
 }
 
-/// Una tarea: sin rama → no leido; sin PR → no leido; con PR → conteo.
-fn leer_ci_tarea(
-    p: &dyn Plataforma,
-    rol: Rol,
-    rama: Option<&str>,
-) -> Paso<(Option<u64>, Option<u64>, Vec<ci::Linea>)> {
-    let Some(rama) = rama else {
-        return Ok((None, None, Vec::new()));
-    };
-    match p.verificacion_de_rama(rol, rama)? {
-        None => Ok((None, None, Vec::new())),
-        Some((pr, resumenes)) => {
-            let mut lineas = Vec::new();
-            for s in &resumenes {
-                lineas.extend(lineas_de_resumen(s));
-            }
-            let n = repetidas(&lineas);
-            Ok((Some(pr), Some(n), lineas))
-        }
+/// Lo leido de una rama: `None` = fallo de la API; `Some(None)` = sin PR;
+/// `Some(Some((pr, repetidas)))` = PR con su conteo.
+type LecturaRama = Option<Option<(u64, u64)>>;
+
+/// CI de un proyecto. Cada rama se lee una sola vez: las tareas de un lote
+/// comparten rama y PR, y sus lineas entran una vez en el agregado del repo.
+/// El repo queda en `None` si alguna lectura fallo (dato parcial) o si
+/// ninguna tarea tiene PR; el `bool` dice si hubo fallo.
+fn ci_de_proyecto(
+    proyecto: &str,
+    tareas: &[(&str, Option<&str>)],
+    mut leer: impl FnMut(&str) -> Paso<Option<(u64, Vec<String>)>>,
+) -> (Vec<CiTarea>, CiRepo, bool) {
+    let mut leidas: BTreeMap<&str, LecturaRama> = BTreeMap::new();
+    let mut lineas_repo: Vec<ci::Linea> = Vec::new();
+    let mut ci_tareas = Vec::new();
+    for &(id, rama) in tareas {
+        let lectura = match rama {
+            None => Some(None),
+            Some(r) => *leidas.entry(r).or_insert_with(|| match leer(r) {
+                Err(_) => None,
+                Ok(None) => Some(None),
+                Ok(Some((pr, resumenes))) => {
+                    let lineas: Vec<ci::Linea> = resumenes
+                        .iter()
+                        .flat_map(|s| lineas_de_resumen(s))
+                        .collect();
+                    let n = repetidas(&lineas);
+                    lineas_repo.extend(lineas);
+                    Some(Some((pr, n)))
+                }
+            }),
+        };
+        let (pr, n) = lectura.flatten().unzip();
+        ci_tareas.push(CiTarea {
+            proyecto: proyecto.to_owned(),
+            id: id.to_owned(),
+            pr,
+            repetidas: n,
+        });
     }
+    let fallo = leidas.values().any(Option::is_none);
+    let con_pr = leidas.values().any(|l| matches!(l, Some(Some(_))));
+    let repetidas_repo = (!fallo && con_pr).then(|| repetidas(&lineas_repo));
+    (
+        ci_tareas,
+        CiRepo {
+            proyecto: proyecto.to_owned(),
+            repetidas: repetidas_repo,
+        },
+        fallo,
+    )
 }
 
 fn ci_json(tareas: &[CiTarea], repos: &[CiRepo]) -> Value {
@@ -704,4 +699,54 @@ mod tests {
         assert_eq!(millones(10_004_888.0), "10,0 M");
         assert_eq!(minutos(171.5), "172");
     }
+
+    const EJECUTADA: &str =
+        "arbol=aaa perfil=rapida runner=r clave=k local=h origen=deadbeef ejecutada";
+
+    /// IMP-1 (ronda 1): tres tareas de un lote comparten rama y PR; la rama
+    /// se lee una vez y su unica `ejecutada` no cuenta como repetida en el repo.
+    #[test]
+    fn rama_compartida_se_lee_una_vez() {
+        let mut llamadas = 0;
+        let tareas = [
+            ("T-1", Some("lote")),
+            ("T-2", Some("lote")),
+            ("T-3", Some("lote")),
+        ];
+        let (t, repo, fallo) = ci_de_proyecto("p", &tareas, |_| {
+            llamadas += 1;
+            Ok(Some((7, vec![EJECUTADA.to_owned()])))
+        });
+        assert_eq!(llamadas, 1);
+        assert!(!fallo);
+        assert_eq!(repo.repetidas, Some(0));
+        assert!(t.iter().all(|x| x.pr == Some(7) && x.repetidas == Some(0)));
+    }
+
+    /// MEN-1 (ronda 1): sin ningun PR el repo es `—`, no 0; con una lectura
+    /// fallida el repo es `—` (dato parcial) y se avisa, y la tarea leida conserva su cifra.
+    #[test]
+    fn repo_sin_dato_si_no_hay_pr_o_falla_una_rama() {
+        let (_, repo, fallo) =
+            ci_de_proyecto("p", &[("T-1", Some("a")), ("T-2", None)], |_| Ok(None));
+        assert_eq!((repo.repetidas, fallo), (None, false));
+
+        let tareas = [("T-1", Some("a")), ("T-2", Some("b"))];
+        let (t, repo, fallo) = ci_de_proyecto("p", &tareas, |r| {
+            if r == "a" {
+                Ok(Some((
+                    1,
+                    vec![format!(
+                        "{EJECUTADA}
+{EJECUTADA}"
+                    )],
+                )))
+            } else {
+                Err(Informe::nuevo(NOMBRE, Resultado::Error))
+            }
+        });
+        assert_eq!((repo.repetidas, fallo), (None, true));
+        assert_eq!((t[0].pr, t[0].repetidas), (Some(1), Some(1)));
+        assert_eq!((t[1].pr, t[1].repetidas), (None, None));
+    }
 }
````

## Excluido del diff (5 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff f4b2224be3c9fd1918da3531e17a2fceb3873e0b..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-058c/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-058c/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-058c/revision/informe-revision-1-rust-wasm-reviewer.md            |  68 ++++++++
 tareas/03-en-revision/TASK-058c/revision/peticion-revision-1-rust-wasm-reviewer.md           | 896 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-058c/tarea.md                                    |  11 +-
 5 files changed, 972 insertions(+), 3 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

