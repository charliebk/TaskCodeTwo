# Peticion de revision — TASK-056a (ronda 2)

- Tarea: TASK-056a — primitivas Git de tag y notas (parte a de TASK-056)
- Rama revisada: feature/task-056-f7-3-release-y-hotfix-con-tag-y-notas-de
- Rama base: develop
- Commit revisado (HEAD): b05ca978b03457cd9ee86c5b3d4b67b1e4361abc
- Fecha: 2026-12-02
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-056a (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde ab75316fa133987c003e6d91124bf8b3219a1044 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (7 hallazgo(s)))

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

- tareas/03-en-revision/TASK-056a/tarea.md
- tareas/03-en-revision/TASK-056a/planificacion/
- crates/tc2/src/git/tag.rs
- docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 2 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/git/tag.rs:131 | informe-revision-1-rust-wasm-reviewer.md |

## Commits a revisar (git log ab75316fa133987c003e6d91124bf8b3219a1044..HEAD)

````
b05ca978 docs(TASK-056a): estados de la ronda 1 y autorrevision de la correccion
ea8e29de docs(TASK-056a): F1-4 marca las filas superadas por la adenda (MEN-1 de calidad)
3d0f6193 fix(TASK-056a): ultimo_tag solo cuenta tags de release vX.Y.Z y el tag anotado conserva lineas con almohadilla (IMP-1, MEN-2)
d5096d84 chore(TASK-056a): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff ab75316fa133987c003e6d91124bf8b3219a1044..HEAD)

````diff
diff --git a/crates/tc2/src/git/tag.rs b/crates/tc2/src/git/tag.rs
index b90e46df..c996dfe7 100644
--- a/crates/tc2/src/git/tag.rs
+++ b/crates/tc2/src/git/tag.rs
@@ -75,7 +75,17 @@ fn tag_paso(
             dir,
             OP,
             Subcomando::Tag,
-            &["-a", "-m", mensaje, "--", tag, &commit],
+            // `verbatim`: una linea de las notas que empiece por `#` (p. ej.
+            // `#12 arreglo`) no se toma por comentario.
+            &[
+                "-a",
+                "--cleanup=verbatim",
+                "-m",
+                mensaje,
+                "--",
+                tag,
+                &commit,
+            ],
         )?;
     }
     if remoto.is_none() {
@@ -116,9 +126,12 @@ fn commit_remoto(git: &Git, dir: &Path, op: &str, tag: &str) -> Paso<Option<Stri
     Ok(directo)
 }
 
-/// El ultimo tag (por version, `-v:refname`) de `refs/tags/` contenido en
-/// `referencia` (p. ej. `origin/main`), por su nombre corto, o `None` sin
-/// tags. `referencia` tiene que existir: quien llama lo comprueba antes.
+/// El ultimo tag de release (por version, `-v:refname`) de `refs/tags/`
+/// contenido en `referencia` (p. ej. `origin/main`), por su nombre corto, o
+/// `None` sin ninguno. Solo cuentan los `vX.Y.Z` sin sufijo
+/// ([`es_tag_de_release`]): una prerelease o un tag que no es version no
+/// es base de un parche ni de la release siguiente. `referencia` tiene que
+/// existir: quien llama lo comprueba antes.
 pub fn ultimo_tag(git: &Git, dir: &Path, op: &str, referencia: &str) -> Paso<Option<String>> {
     let tags = exigir(
         git,
@@ -129,7 +142,6 @@ pub fn ultimo_tag(git: &Git, dir: &Path, op: &str, referencia: &str) -> Paso<Opt
             "--merged",
             referencia,
             "--sort=-v:refname",
-            "--count=1",
             "--format=%(refname:strip=2)",
             "refs/tags/",
         ],
@@ -137,10 +149,17 @@ pub fn ultimo_tag(git: &Git, dir: &Path, op: &str, referencia: &str) -> Paso<Opt
     Ok(tags
         .lines()
         .map(str::trim)
-        .find(|t| !t.is_empty())
+        .find(|t| es_tag_de_release(t))
         .map(str::to_owned))
 }
 
+/// Si `tag` es el de una release: `v` y una version `X.Y.Z` valida
+/// ([`distribucion::version_valida`]) sin sufijo de prerelease.
+pub fn es_tag_de_release(tag: &str) -> bool {
+    tag.strip_prefix('v')
+        .is_some_and(|v| !v.contains('-') && distribucion::version_valida(v))
+}
+
 #[cfg(test)]
 mod tests {
     use super::*;
@@ -173,6 +192,21 @@ mod tests {
             ultimo_tag(&git, &r, "start", "main").map_err(|i| i.linea())?,
             Some("v0.10.0".to_owned())
         );
+        // IMP-1 de la ronda 1: una prerelease o un tag que no es version, en
+        // `main` y por delante en el orden de version, no cuentan.
+        sh(&["checkout", "-q", "main"])?;
+        for t in ["v0.10.1-rc1", "zeta"] {
+            sh(&["commit", "-q", "--allow-empty", "-m", t])?;
+            sh(&["tag", "-a", "-m", t, t])?;
+        }
+        assert_eq!(
+            ultimo_tag(&git, &r, "start", "main").map_err(|i| i.linea())?,
+            Some("v0.10.0".to_owned())
+        );
+        assert!(es_tag_de_release("v1.2.3"));
+        for t in ["1.2.3", "v1.2", "v1.2.3-rc1", "zeta", "v"] {
+            assert!(!es_tag_de_release(t), "{t}");
+        }
         Ok(())
     }
 
@@ -194,7 +228,9 @@ mod tests {
         prueba::sh(&raiz, &clon, &["push", "-q", "origin", "HEAD:develop"])?;
         let git = Git::nuevo().con_entorno(prueba::entorno(&raiz));
         let esperas = [Duration::ZERO; 2];
-        let notas = "TASK-010 informes (#4)\nTASK-011 export (#5)";
+        // La segunda linea empieza por `#` (MEN-2 de la ronda 1): sin
+        // `--cleanup=verbatim` git la tomaria por comentario y la quitaria.
+        let notas = "TASK-010 informes (#4)\n#5 export";
         let i = tag_anotado(&git, &clon, "v0.2.0", notas, "HEAD", &esperas);
         assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
         let contenido =
diff --git a/docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md b/docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md
index cfb95a86..e412bdc3 100644
--- a/docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md
+++ b/docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md
@@ -46,7 +46,7 @@ de tokens por tarea se fija, con qué línea base.
 
 | | Descripción | Veredicto |
 |---|---|---|
-| **D1a** | Las operaciones no son subcomandos públicos: el agente solo ve los comandos de fase (`start`, `review`, `finish`, `release`, `hotfix`, `init`, `doctor`) y dos comandos más, `guardar` y `actualizar-rama`, porque ninguna fase los cubre. | **Elegida**: superficie mínima (P8); el agente no puede encadenar operaciones sueltas en un orden no previsto. |
+| **D1a** | Las operaciones no son subcomandos públicos: el agente solo ve los comandos de fase (`start`, `review`, `finish`, `release`, `hotfix` (superado: adenda 2026-12-02, no hay comando `hotfix`), `init`, `doctor`) y dos comandos más, `guardar` y `actualizar-rama`, porque ninguna fase los cubre. | **Elegida**: superficie mínima (P8); el agente no puede encadenar operaciones sueltas en un orden no previsto. |
 | D1b | Cada operación como subcomando público (`taskctl git push`, …). | Descartada: es `git` con otro nombre; el agente vuelve a componer el flujo y la salida se multiplica. |
 | **D2a** | Commits de código del agente con `taskctl guardar "<mensaje>" <rutas…>`, rutas explícitas, sin `add -A`. | **Elegida** (RF-23; PoC B2). |
 | D2b | El agente commitea con `git commit` y la capa solo publica. | Descartada: vuelve a poner `git` en manos del agente (RR-01) y no protege del `add -A`. |
@@ -388,7 +388,7 @@ para esta PoC: **no verificado** en la plataforma.
      F1-13.
    - Los comandos de fase componen operaciones; **el agente solo ve la salida
      del comando**. Superficie pública (D1a): `start`, `review`, `finish`,
-     `release`, `hotfix`, `init`, `doctor`, más `guardar` y `actualizar-rama`.
+     `release`, `hotfix` (superado: adenda 2026-12-02), `init`, `doctor`, más `guardar` y `actualizar-rama`.
 2. **Lista cerrada de operaciones** (hereda la tabla de scripts de F1-3 y la
    lógica de `_gitflow-common.sh`). Una operación nueva entra por ADR o por
    extensión declarada (P8).
@@ -396,7 +396,7 @@ para esta PoC: **no verificado** en la plataforma.
    | Operación | Comando dueño | Idempotencia y resultados (PoC: segunda ejecución sin cambios en B1, B1b y B2 para los caminos `ok`, `sin-cambios`, `sinred`, `rechazada`, `uso` y `conflicto` que se citan; lo marcado «no verificado», sin ejercitar) |
    |---|---|---|
    | `fetch` | todo comando que lee el remoto | 2.ª vez `sin-cambios`; sin remoto → `sinred` (4) |
-   | `validar-base` | `start`, `hotfix` | lectura; base inexistente → `rechazada` (3, B1b) |
+   | `validar-base` | `start` (el `hotfix` pasa por `start`: adenda 2026-12-02) | lectura; base inexistente → `rechazada` (3, B1b) |
    | `comprobar-id` | `start` (F2-4b) | lectura; `ls-remote --heads` + `branch --list`, patrón `*/task-NNN-*`; ocupada → 3 |
    | `crear-rama-y-worktree` | `start` (caso b de F1-3) | ya creada → `sin-cambios`; rama local existente sin worktree → 3, lo cubre `reanudar` (B1b); rama solo en el remoto → 3 (no verificado) |
    | `reanudar` | `start` (caso c de F1-3) | crea solo lo que falte (rama local desde `origin`, worktree) |
@@ -408,7 +408,7 @@ para esta PoC: **no verificado** en la plataforma.
    | `actualizar-principal` | `finish`, `release` | `pull --ff-only` de `develop`; al día → `sin-cambios` |
    | `localizar-principal` | todo comando lanzado desde un worktree | lectura (primera entrada de `worktree list --porcelain`, F1-3) |
    | `tag-anotado` | `release`, `finish` de `hotfix` | compara el commit pedido con el del tag local (`refs/tags/<t>^{commit}`, aunque no esté publicado) y con el remoto (anotado o ligero); mismo commit → `sin-cambios`; en otro commit, local o remoto → 3 sin publicar nada (B1) |
-   | `notas-release` | `release` | reescribe el mismo fichero; filtro de F1-3 |
+   | `notas-release` | `release` | sin fichero: notas en la descripcion del PR y en el mensaje del tag (adenda 2026-12-02); filtro de F1-3; tambien en `finish` de un hotfix |
    | `diff-tarea` | `review`; lectura del agente | lectura; la base la calcula el CLI (`merge-base` con la base de la rama); en el caso normal, resumen de una línea; el diff completo solo a petición |
    | `abrir-pr` | `review` | plataforma; devuelve el PR que haya (no verificado) |
    | `estado-puertas` | `review`, `finish` | plataforma; lectura (no verificado) |
@@ -494,7 +494,7 @@ para esta PoC: **no verificado** en la plataforma.
 - **F2-6 / F2-9** implementan el puerto `Plataforma` en GitHub y GitLab por la
   API (con **F1-13** y **F1-5**); `abrir-pr` idempotente.
 - **F3-6, F6-2, F7-1, F7-3** componen `start`, `review`, `finish`, `release` y
-  `hotfix` con estas operaciones; **F3-8** `doctor`.
+  `hotfix` con estas operaciones (adenda 2026-12-02: `hotfix` no es comando, va por `start`/`review`/`finish`); **F3-8** `doctor`.
 - **F8-2** comprueba las tres cifras del objetivo con la misma medición que la
   PoC (A).
 - El hook de D4a (bloquear escritura y red de `git`/`gh` del agente en el
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff ab75316fa133987c003e6d91124bf8b3219a1044..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-056a/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-056a/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-056a/revision/informe-revision-1-code-quality-reviewer.md         |  57 +++++++++++
 tareas/03-en-revision/TASK-056a/revision/informe-revision-1-rust-wasm-reviewer.md            |  70 +++++++++++++
 tareas/03-en-revision/TASK-056a/revision/peticion-revision-1-code-quality-reviewer.md        |  87 ++++++++++++++++
 tareas/03-en-revision/TASK-056a/revision/peticion-revision-1-rust-wasm-reviewer.md           | 547 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-056a/tarea.md                                    |  15 ++-
 7 files changed, 773 insertions(+), 3 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

