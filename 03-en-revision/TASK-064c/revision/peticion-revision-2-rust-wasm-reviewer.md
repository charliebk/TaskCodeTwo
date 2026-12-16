# Peticion de revision — TASK-064c (ronda 2)

- Tarea: TASK-064c — tc2 actualizar: criterio de salida y vuelta atras en rojo (parte c de TASK-064)
- Rama revisada: feature/task-064-f9-2-taskctl-actualizar
- Rama base: develop
- Commit revisado (HEAD): 5927ea66ecfac99f47af493bd70dbe9efc79de97
- Fecha: 2026-12-16
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-064c (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 48d4df4c26955022f61ab7e158efb289f37c7a09 (el commit revisado en la ronda anterior)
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

- tareas/03-en-revision/TASK-064c/tarea.md
- tareas/03-en-revision/TASK-064c/planificacion/
- crates/tc2/src/migrar/criterio.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/migrar/criterio.rs | informe-revision-1-rust-wasm-reviewer.md |

## Commits a revisar (git log 48d4df4c26955022f61ab7e158efb289f37c7a09..HEAD)

````
5927ea66 test(TASK-064c): IMP-1 historia, follow y formato 2 del criterio en rojo
b6181582 chore(TASK-064c): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 48d4df4c26955022f61ab7e158efb289f37c7a09..HEAD)

````diff
diff --git a/crates/tc2/src/migrar/criterio.rs b/crates/tc2/src/migrar/criterio.rs
index 9cc1ff58..98501293 100644
--- a/crates/tc2/src/migrar/criterio.rs
+++ b/crates/tc2/src/migrar/criterio.rs
@@ -470,15 +470,111 @@ mod tests {
         );
     }
 
+    /// `repo_016` con `antes` hecho sobre su repo (commits de mas en la base)
+    /// y la historia construida sobre la base, sin escribir ninguna ref: el
+    /// montaje comun de los tests que evaluan sobre un repo real.
+    fn migrado(
+        nombre: &str,
+        antes: impl FnOnce(&crate::git::prueba::Carpeta, &Path),
+    ) -> (
+        crate::git::prueba::Carpeta,
+        Git,
+        std::path::PathBuf,
+        String,
+        historia::Historia,
+    ) {
+        let (d, g) = repo_016(nombre);
+        antes(&d, &d.join("repo"));
+        let (r, base, plan, config_2) = preparar(&d, &g);
+        let h = historia::construir(&g, &r, &base, &plan, &config_2).unwrap();
+        (d, g, r, base, h)
+    }
+
+    /// Un commit en `r` sobre `padre` con `ruta` = `texto` (por un worktree
+    /// suelto que se quita despues): su SHA, sin mover ninguna ref.
+    fn con_fichero(
+        d: &crate::git::prueba::Carpeta,
+        r: &Path,
+        padre: &str,
+        ruta: &str,
+        texto: &str,
+    ) -> String {
+        let wt = d.join("wt");
+        let wt_s = wt.to_str().unwrap();
+        sh(d, r, &["worktree", "add", "-q", "--detach", wt_s, padre]).unwrap();
+        std::fs::write(wt.join(ruta), texto).unwrap();
+        sh(d, &wt, &["commit", "-q", "-am", "a mano"]).unwrap();
+        let sha = sh(d, &wt, &["rev-parse", "HEAD"]).unwrap();
+        sh(d, r, &["worktree", "remove", "--force", wt_s]).unwrap();
+        sha
+    }
+
+    /// IMP-1 de la revision (C1 y C4): la base tiene un commit mas sobre el
+    /// `tarea.md` de TASK-001 y otro sobre un fichero de TASK-002 que no es
+    /// su `tarea.md`; una rama de estado huerfana con el arbol migrado (un
+    /// solo commit) pierde un commit por ruta y uno por `--follow` de
+    /// TASK-001, y nada de TASK-002 (lo que no es `tarea.md` no cuenta).
+    /// Mutaciones: `historia += 1`, `follow += 1`, contar cualquier fichero
+    /// de la carpeta en la base.
+    #[test]
+    fn historia_y_follow_cortos_en_rojo() {
+        let (d, g, r, base, h) = migrado("criterio-corta", |d, r| {
+            let md = r.join("tareas/00-planificadas/TASK-001/tarea.md");
+            let mut t = std::fs::read_to_string(&md).unwrap();
+            t.push_str("\nMas.\n");
+            std::fs::write(&md, t).unwrap();
+            sh(d, r, &["commit", "-q", "-am", "TASK-001"]).unwrap();
+            let x = r.join("tareas/04-terminadas/TASK-002/planificacion/x.sh");
+            std::fs::write(&x, "echo adios\n").unwrap();
+            sh(d, r, &["commit", "-q", "-am", "TASK-002 sin tarea.md"]).unwrap();
+        });
+        let arbol = format!("{}^{{tree}}", h.formato2);
+        let huerfana = sh(&d, &r, &["commit-tree", &arbol, "-m", "x"]).unwrap();
+        let c = evaluar(&g, &r, &base, &huerfana).unwrap();
+        assert!(c.diferencias.is_empty() && c.roadmap.is_empty(), "{c:?}");
+        assert_eq!((c.formato2, c.merge_base.as_deref()), (2, None), "{c:?}");
+        assert_eq!((c.historia, c.follow), (1, 1), "{c:?}");
+        assert_eq!(c.cortas, ["TASK-001: ruta 1/2 follow 1/2"], "{c:?}");
+        assert!(!c.verde());
+        let e = c.exigir().unwrap_err();
+        assert_eq!(e.valor("historia"), Some("1/2"));
+        assert_eq!(e.valor("follow"), Some("1/2"));
+        // Con toda la historia, la misma base da verde.
+        assert!(evaluar(&g, &r, &base, &h.formato2).unwrap().verde());
+    }
+
+    /// IMP-1 de la revision (C1): un `tarea.md` que sigue en formato 1 en la
+    /// rama de estado (misma foto, mismo ROADMAP y mas historia) pone el
+    /// criterio en rojo con `formato2=1/2`. Mutacion: quitar
+    /// `formato2 == antes` de `verde`.
+    #[test]
+    fn tarea_en_formato_1_en_rojo() {
+        let (d, g, r, base, h) = migrado("criterio-formato-1", |_, _| {});
+        let v1 = sh(
+            &d,
+            &r,
+            &[
+                "show",
+                &format!("{base}:tareas/00-planificadas/TASK-001/tarea.md"),
+            ],
+        )
+        .unwrap();
+        let rota = con_fichero(&d, &r, &h.formato2, "TASK-001/tarea.md", &format!("{v1}\n"));
+        let c = evaluar(&g, &r, &base, &rota).unwrap();
+        assert!(c.diferencias.is_empty() && c.roadmap.is_empty(), "{c:?}");
+        assert_eq!((c.historia, c.follow), (2, 2), "{c:?}");
+        assert_eq!(c.formato2, 1, "{c:?}");
+        assert!(!c.verde());
+        assert_eq!(c.exigir().unwrap_err().valor("formato2"), Some("1/2"));
+    }
+
     /// C1 y C4: sobre una migracion real (`repo_016`), el criterio esta en
     /// verde con todas sus claves; una rama de estado con el mismo arbol
     /// pero colgada de la base tiene `merge-base` y lo pone en rojo, sin
     /// mover ninguna ref. Mutacion: aceptar `merge-base` no vacio.
     #[test]
     fn evaluar_en_un_repo_real() {
-        let (d, g) = repo_016("criterio-real");
-        let (r, base, plan, config_2) = preparar(&d, &g);
-        let h = historia::construir(&g, &r, &base, &plan, &config_2).unwrap();
+        let (d, g, r, base, h) = migrado("criterio-real", |_, _| {});
         let refs = sh(&d, &r, &["for-each-ref"]).unwrap();
         let c = evaluar(&g, &r, &base, &h.formato2).unwrap();
         assert!(c.verde(), "{c:?}");
````

## Excluido del diff (5 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 48d4df4c26955022f61ab7e158efb289f37c7a09..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-064c/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-064c/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-064c/revision/informe-revision-1-rust-wasm-reviewer.md            |  28 ++++
 tareas/03-en-revision/TASK-064c/revision/peticion-revision-1-rust-wasm-reviewer.md           | 895 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-064c/tarea.md                                    |   7 +-
 5 files changed, 928 insertions(+), 2 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

