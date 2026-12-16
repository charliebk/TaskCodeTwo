# Peticion de revision — TASK-200b (ronda 2)

- Tarea: TASK-200b — revert, congelacion y publicacion (parte b de TASK-200)
- Rama revisada: feature/task-200-tc2-actualizar-deshacer-revert-por-pr-y
- Rama base: develop
- Commit revisado (HEAD): 4181107af720c77424a5b63ed63b0d32e93c3b85
- Fecha: 2026-12-16
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-200b (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde ccb9bb0265e5846ea8b2f6ea46977d39832ffa91 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (11 hallazgo(s)))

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
informe de esta ronda (informe-revision-2-code-quality-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-200b/tarea.md
- tareas/03-en-revision/TASK-200b/planificacion/
- crates/tc2/src/i18n/catalogo/actualizar.rs
- crates/tc2/src/migrar/aplicar.rs
- crates/tc2/src/migrar/deshacer.rs
- crates/tc2/tests/actualizar_proyecto.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 1 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/i18n/catalogo/actualizar.rs | informe-revision-1-code-quality-reviewer.md |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/migrar/aplicar.rs | informe-revision-1-code-quality-reviewer.md |

## Commits a revisar (git log ccb9bb0265e5846ea8b2f6ea46977d39832ffa91..HEAD)

````
4181107a test(TASK-200b): estado remoto por delante, divergente y --plan tras --deshacer
a066f551 fix(TASK-200b): congelar sobre el estado remoto y no proponer borrarlo
1b61b0ee chore(TASK-200b): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff ccb9bb0265e5846ea8b2f6ea46977d39832ffa91..HEAD)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/actualizar.rs b/crates/tc2/src/i18n/catalogo/actualizar.rs
index deeebbb2..ec9ccf3e 100644
--- a/crates/tc2/src/i18n/catalogo/actualizar.rs
+++ b/crates/tc2/src/i18n/catalogo/actualizar.rs
@@ -172,6 +172,14 @@ crate::i18n::textos! {
         es: "revertir el merge {merge} sobre {punta} da conflictos (algo posterior toca lo mismo): no se ha tocado nada. Haz el revert a mano (git revert -m 1 {merge}) en una rama nueva y abre su PR",
         en: "reverting the merge {merge} on top of {punta} conflicts (something later touches the same): nothing was touched. Revert it by hand (git revert -m 1 {merge}) on a new branch and open its PR",
     }
+    ESTADO_DIVERGE {
+        es: "la rama {rama} local y origin/{rama} han divergido (otro clon publico estado que la local no tiene, y la local tiene commits que origin no tiene): no se ha tocado nada y la rama de estado no se fuerza ni se borra. Integra origin/{rama} en la local (o hablalo con quien la publico) y repite --deshacer",
+        en: "the local branch {rama} and origin/{rama} have diverged (another clone published state the local one lacks, and the local one has commits origin lacks): nothing was touched and the state branch is neither forced nor deleted. Integrate origin/{rama} into the local one (or talk it over with whoever published it) and run --deshacer again",
+    }
+    ESTADO_REMOTO_DIVERGE {
+        es: "origin/{rama} ya apunta a otro commit que no contiene {sha}, el que se publica (otro clon publico estado entre medias): no se fuerza y la rama de estado nunca se borra. Haz git fetch origin; integra origin/{rama} en la local (o hablalo con quien la publico) y repite {orden}",
+        en: "origin/{rama} already points to another commit that does not contain {sha}, the one being published (another clone published state in the meantime): it is not forced and the state branch is never deleted. Run git fetch origin; integrate origin/{rama} into the local one (or talk it over with whoever published it) and run {orden} again",
+    }
     DESHACER_EXISTENTE {
         es: "ya hay una rama {rama} que no es el revert del merge {merge} (no lleva la linea Deshace: {merge}): no se ha tocado nada. Mirala; si sobra, borrala a mano y repite --deshacer",
         en: "there is already a branch {rama} that is not the revert of the merge {merge} (it lacks the line Deshace: {merge}): nothing was touched. Look at it; if it is not needed, delete it by hand and run --deshacer again",
diff --git a/crates/tc2/src/migrar/aplicar.rs b/crates/tc2/src/migrar/aplicar.rs
index ca70ef5f..d42ccd90 100644
--- a/crates/tc2/src/migrar/aplicar.rs
+++ b/crates/tc2/src/migrar/aplicar.rs
@@ -279,7 +279,8 @@ fn publicar_marcador(
 /// que fuera contencion en el remoto (`rechazada motivo=ref-ocupada`:
 /// repetir lo arregla); el resto, con [`informe_publicacion`]. Los
 /// diagnosticos nombran `orden`, la que hay que repetir (`--plan` o
-/// `--deshacer`, TASK-200). `true` si alguna se publico (`false`: todas
+/// `--deshacer`, TASK-200). Un `sha` rechazado que `origin/<rama>` ya
+/// contiene cuenta como al dia. `true` si alguna se publico (`false`: todas
 /// estaban ya al dia).
 pub(super) fn publicar_ramas(
     g: &Git,
@@ -294,6 +295,18 @@ pub(super) fn publicar_ramas(
         match p.resultado {
             Resultado::Ok => nuevo = true,
             Resultado::SinCambios => {}
+            // `origin/<rama>` ya contiene `sha` (p. ej. la rama de estado
+            // congelada por `--deshacer` sobre la punta del marcador): no
+            // hay nada que publicar (IMP-2 de la revision de TASK-200b).
+            Resultado::Rechazada
+                if !p.contencion
+                    && git::contiene(
+                        g,
+                        principal,
+                        NOMBRE,
+                        sha,
+                        &format!("refs/remotes/origin/{rama}"),
+                    )? => {}
             // Otro push tenia la ref del remoto: repetir lo arregla.
             Resultado::Rechazada if p.contencion => {
                 return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
@@ -306,13 +319,19 @@ pub(super) fn publicar_ramas(
                     ));
             }
             // La rama remota ya apunta a otro commit (otro clon, una
-            // migracion anterior): reintentar no lo arregla.
+            // migracion anterior): reintentar no lo arregla. La rama de
+            // estado nunca se borra: su texto no lo propone.
             Resultado::Rechazada => {
+                let texto = if *rama == RamaPropia::Estado.nombre() {
+                    &txt::ESTADO_REMOTO_DIVERGE
+                } else {
+                    &txt::RAMA_REMOTA_DIVERGE
+                };
                 return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
                     .con("motivo", "no-fast-forward")
                     .con("rama", *rama)
                     .diagnostico(
-                        Mensaje::nuevo(&txt::RAMA_REMOTA_DIVERGE)
+                        Mensaje::nuevo(texto)
                             .con("rama", *rama)
                             .con("sha", *sha)
                             .con("orden", orden),
diff --git a/crates/tc2/src/migrar/deshacer.rs b/crates/tc2/src/migrar/deshacer.rs
index f1f64a85..79abde15 100644
--- a/crates/tc2/src/migrar/deshacer.rs
+++ b/crates/tc2/src/migrar/deshacer.rs
@@ -53,10 +53,10 @@ struct Merge {
 /// Las dos fases con el cerrojo del clon tomado hasta el final.
 fn ejecutar(g: &Git, dir: &Path) -> Result<Informe, Informe> {
     let (principal, comun, _cerrojo) = abrir_clon(g, dir)?;
-    let (m, merge) = leer(g, &principal, &comun)?;
+    let (m, estado, merge) = leer(g, &principal, &comun)?;
     // Fase 1: solo objetos.
     let (revert, nuevo) = revertir(g, &principal, &merge)?;
-    let congelada = congelar(g, &principal, &m, &revert)?;
+    let congelada = congelar(g, &principal, &estado, &revert)?;
     // Fase 2: lo local y despues la red.
     if nuevo {
         git::exigir(
@@ -84,9 +84,9 @@ fn ejecutar(g: &Git, dir: &Path) -> Result<Informe, Informe> {
 }
 
 /// La fase de lectura: el marcador de una migracion terminada (con las
-/// puntas de sus dos ramas) y el merge de su `actualizar/formato-2` en la
-/// rama base.
-fn leer(g: &Git, principal: &Path, comun: &Path) -> Result<(Marcador, Merge), Informe> {
+/// puntas de sus dos ramas), la de la rama de estado y el merge de su
+/// `actualizar/formato-2` en la rama base.
+fn leer(g: &Git, principal: &Path, comun: &Path) -> Result<(Marcador, String, Merge), Informe> {
     let sin_migracion = || {
         Informe::nuevo(NOMBRE, Resultado::Rechazada)
             .con("motivo", "sin-migracion")
@@ -98,12 +98,15 @@ fn leer(g: &Git, principal: &Path, comun: &Path) -> Result<(Marcador, Merge), In
     // Sin la punta de `actualizar/formato-2` no hay merge que buscar, ni
     // rama de estado que congelar sin la suya: un marcador `completa`
     // siempre las tiene (TASK-199).
-    let m = match marcador::leer(comun)? {
-        Some(m) if m.completa && m.formato2.is_some() && m.estado.is_some() => m,
+    let (m, estado) = match marcador::leer(comun)? {
+        Some(m) if m.completa && m.formato2.is_some() => match m.estado.clone() {
+            Some(e) => (m, e),
+            None => return Err(sin_migracion()),
+        },
         _ => return Err(sin_migracion()),
     };
     let merge = localizar_merge(g, principal, &m)?;
-    Ok((m, merge))
+    Ok((m, estado, merge))
 }
 
 /// El merge de la migracion de `m`: en `git log --first-parent --merges`
@@ -217,35 +220,71 @@ fn revertir(g: &Git, principal: &Path, merge: &Merge) -> Result<(String, bool),
     Ok((revert.trim().to_owned(), true))
 }
 
-/// El commit que congela la rama de estado: sobre su punta local (o la del
-/// marcador si no esta), con el mismo arbol y `Congelada-por: <revert>`.
-/// Si la punta ya lleva esa linea (una vez anterior), es ella. Solo
+/// El commit que congela la rama de estado, con el arbol de la punta sobre
+/// la que va y `Congelada-por: <revert>`. Parte de la punta local de
+/// `taskcodetwo/tareas` (o de `estado`, la del marcador, si no esta) y de
+/// `origin/taskcodetwo/tareas` (IMP-1 de la revision de TASK-200b: `tc2`
+/// no hace `fetch`, asi que es la que trajo el ultimo):
+///
+/// - sin remota, o con la remota ya en la local: sobre la local;
+/// - con la remota por delante (otro clon publico estado): sobre la remota;
+/// - si divergen y la local es una congelada de una vez anterior sobre algo
+///   que la remota ya tiene: un commit con la remota de primer padre y esa
+///   congelada de segundo, para que las dos avancen por fast-forward;
+/// - si divergen de verdad: `rechazada motivo=estado-diverge`, sin tocar
+///   nada (nunca se fuerza ni se borra la rama de estado, F1-5).
+///
+/// Una punta que ya lleva el trailer (una vez anterior) se reutiliza. Solo
 /// escribe objetos; la rama la adelanta la fase 2.
-fn congelar(g: &Git, principal: &Path, m: &Marcador, revert: &str) -> Result<String, Informe> {
+fn congelar(g: &Git, principal: &Path, estado: &str, revert: &str) -> Result<String, Informe> {
     let trailer = congelada_por(revert);
-    let local = git::commit_de(g, principal, NOMBRE, &format!("refs/heads/{RAMA_ESTADO}"))?;
-    let punta = match local.or_else(|| m.estado.clone()) {
-        Some(p) => p,
-        None => {
-            return Err(
-                Informe::nuevo(NOMBRE, Resultado::Error).con("motivo", "sin-rama-de-estado")
-            );
+    let commit = |r: &str| git::commit_de(g, principal, NOMBRE, r);
+    let ancestro = |a: &str, b: &str| git::es_ancestro(g, principal, NOMBRE, a, b);
+    let congelada = |c: &str| lleva_trailer(g, principal, c, &trailer);
+    let nueva = |padres: &[&str]| -> Result<String, Informe> {
+        let arbol = format!("{}^{{tree}}", padres[0]);
+        let mensaje = format!("taskcodetwo: rama de estado congelada\n\n{trailer}\n");
+        let mut args = vec![arbol.as_str()];
+        for p in padres {
+            args.extend(["-p", p]);
         }
+        args.extend(["-m", &mensaje]);
+        Ok(
+            git::exigir(g, principal, NOMBRE, Subcomando::CommitTree, &args)?
+                .trim()
+                .to_owned(),
+        )
+    };
+    let local = commit(&format!("refs/heads/{RAMA_ESTADO}"))?.unwrap_or_else(|| estado.to_owned());
+    let remota = commit(&format!("refs/remotes/origin/{RAMA_ESTADO}"))?;
+    let Some(remota) = remota.filter(|r| r != &local) else {
+        return if congelada(&local)? {
+            Ok(local)
+        } else {
+            nueva(&[&local])
+        };
     };
-    if lleva_trailer(g, principal, &punta, &trailer)? {
-        return Ok(punta);
+    if ancestro(&remota, &local)? {
+        return if congelada(&local)? {
+            Ok(local)
+        } else {
+            nueva(&[&local])
+        };
     }
-    let arbol = format!("{punta}^{{tree}}");
-    let mensaje = format!("taskcodetwo: rama de estado congelada\n\n{trailer}\n");
-    Ok(git::exigir(
-        g,
-        principal,
-        NOMBRE,
-        Subcomando::CommitTree,
-        &[&arbol, "-p", &punta, "-m", &mensaje],
-    )?
-    .trim()
-    .to_owned())
+    if ancestro(&local, &remota)? {
+        return if congelada(&remota)? {
+            Ok(remota)
+        } else {
+            nueva(&[&remota])
+        };
+    }
+    if congelada(&local)? && ancestro(&format!("{local}^"), &remota)? {
+        return nueva(&[&remota, &local]);
+    }
+    Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
+        .con("motivo", "estado-diverge")
+        .con("rama", RAMA_ESTADO)
+        .diagnostico(Mensaje::nuevo(&txt::ESTADO_DIVERGE).con("rama", RAMA_ESTADO)))
 }
 
 #[cfg(test)]
@@ -471,4 +510,77 @@ mod tests {
         );
         assert_eq!(foto(), antes);
     }
+
+    /// IMP-1 de la revision de TASK-200b: la rama de estado remota recibe
+    /// un commit ajeno sin que el clon lo sepa (hecho en el bare, sin
+    /// `fetch`). El primer `--deshacer` congela sobre la local y el push
+    /// de estado sale `no-fast-forward` sin proponer borrarla. Tras `git
+    /// fetch`, el segundo congela uniendo la remota (primer padre, su
+    /// arbol) con la congelada vieja, publica por fast-forward y sale
+    /// `esperando`; un tercero no cambia nada.
+    #[test]
+    fn congelada_vieja_converge_sobre_la_remota() {
+        let (d, g, r, b, estado, _) = mergeado("deshacer-congelada-vieja");
+        sh(&d, &r, &["push", "-q", "origin", "taskcodetwo/tareas"]).unwrap();
+        // El commit ajeno se hace en el bare: el clon no lo ve.
+        let ajeno = sh(
+            &d,
+            &b,
+            &[
+                "commit-tree",
+                &format!("{estado}^{{tree}}"),
+                "-p",
+                &estado,
+                "-m",
+                "ajeno",
+            ],
+        )
+        .unwrap();
+        sh(
+            &d,
+            &b,
+            &["update-ref", "refs/heads/taskcodetwo/tareas", &ajeno],
+        )
+        .unwrap();
+        let i = orden(&g, &r);
+        assert_eq!(
+            i.linea(),
+            "actualizar rechazada motivo=no-fast-forward rama=taskcodetwo/tareas"
+        );
+        let diag = i
+            .diagnostico_en(crate::i18n::Idioma::Es)
+            .unwrap_or_default();
+        assert!(!diag.contains("borra esa rama"), "{diag}");
+        assert!(diag.contains("repite --deshacer"), "{diag}");
+        let vieja = sh(&d, &r, &["rev-parse", "refs/heads/taskcodetwo/tareas"]).unwrap();
+        assert_eq!(
+            sh(&d, &r, &["rev-parse", &format!("{vieja}^")]).unwrap(),
+            estado
+        );
+
+        sh(&d, &r, &["fetch", "-q", "origin"]).unwrap();
+        let i = orden(&g, &r);
+        assert_eq!(i.resultado, Resultado::Esperando, "{i:?}");
+        let punta =
+            |dir: &Path| sh(&d, dir, &["rev-parse", "refs/heads/taskcodetwo/tareas"]).unwrap();
+        let nueva = punta(&r);
+        assert_eq!(punta(&b), nueva);
+        assert_eq!(
+            sh(
+                &d,
+                &r,
+                &["rev-parse", &format!("{nueva}^1"), &format!("{nueva}^2")]
+            )
+            .unwrap(),
+            format!("{ajeno}\n{vieja}")
+        );
+        assert_eq!(
+            sh(&d, &r, &["rev-parse", &format!("{nueva}^{{tree}}")]).unwrap(),
+            sh(&d, &r, &["rev-parse", &format!("{ajeno}^{{tree}}")]).unwrap()
+        );
+        let refs = sh(&d, &b, &["for-each-ref"]).unwrap();
+        assert_eq!(orden(&g, &r).linea(), i.linea());
+        assert_eq!(sh(&d, &b, &["for-each-ref"]).unwrap(), refs);
+        assert_eq!(punta(&r), nueva);
+    }
 }
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff ccb9bb0265e5846ea8b2f6ea46977d39832ffa91..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-200b/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-200b/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-200b/revision/informe-revision-1-code-quality-reviewer.md         |  28 +++
 tareas/03-en-revision/TASK-200b/revision/informe-revision-1-rust-wasm-reviewer.md            |  28 +++
 tareas/03-en-revision/TASK-200b/revision/peticion-revision-1-code-quality-reviewer.md        | 111 ++++++++++++
 tareas/03-en-revision/TASK-200b/revision/peticion-revision-1-rust-wasm-reviewer.md           | 937 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-200b/tarea.md                                    |   7 +-
 7 files changed, 1109 insertions(+), 2 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff ccb9bb0265e5846ea8b2f6ea46977d39832ffa91..HEAD -- ":(literal)crates/tc2/tests/actualizar_proyecto.rs"
````

````
crates/tc2/tests/actualizar_proyecto.rs | 103 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++---------------------
 1 file changed, 82 insertions(+), 21 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `leer` (crates/tc2/src/migrar/deshacer.rs:89) ~ `leer` (crates/tc2/src/config/mod.rs:476), `leer` (crates/tc2/src/estado/dueno.rs:100), `leer` (crates/tc2/src/estado/frescura.rs:211) y 32 mas

