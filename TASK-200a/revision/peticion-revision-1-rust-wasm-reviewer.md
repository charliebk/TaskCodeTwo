# Peticion de revision — TASK-200a (ronda 1)

- Tarea: TASK-200a — opcion --deshacer, rechazos y extracciones (parte a de TASK-200)
- Rama revisada: feature/task-200-tc2-actualizar-deshacer-revert-por-pr-y
- Rama base: develop
- Commit revisado (HEAD): c889cd3ba8cbbb63f1f57eab622a6addc8920a26
- Fecha: 2026-12-16
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-200a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-200a/tarea.md
- tareas/03-en-revision/TASK-200a/planificacion/
- crates/tc2/src/i18n/catalogo/actualizar.rs
- crates/tc2/src/migrar.rs
- crates/tc2/src/migrar/aplicar.rs
- crates/tc2/src/migrar/deshacer.rs
- crates/tc2/tests/actualizar_proyecto.rs

## Commits a revisar (git log develop..HEAD)

````
c889cd3b chore(TASK-200a): resultado y autorrevision
9c75fdc5 test(TASK-200a): deshacer sin merge no toca nada y localiza el merge real
63ea95ea feat(TASK-200a): opcion --deshacer con la fase de lectura y sus rechazos
9ccd3b82 feat(TASK-200a): extrae desmontar de vuelta_atras y abrir_clon de preparar_aplicacion
9f3ed886 chore(TASK-200a): tarea en curso
````

## Diff de tu dominio (5 fichero(s) de 7; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/actualizar.rs b/crates/tc2/src/i18n/catalogo/actualizar.rs
index eb19d944..86426ffd 100644
--- a/crates/tc2/src/i18n/catalogo/actualizar.rs
+++ b/crates/tc2/src/i18n/catalogo/actualizar.rs
@@ -39,8 +39,8 @@ crate::i18n::textos! {
         en: "this tc2 speaks protocol {protocolo} and {rango} is required; it was installed by {gestor}: motivo=protocolo-incompatible arreglo=\"update tc2 with {gestor}\"",
     }
     USO_ACTUALIZAR {
-        es: "uso: actualizar --simular [--inventario <fichero>] [--config <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; --config da los valores de la config de la 2.0 que la 0.16 no tiene) | actualizar --plan <hash> [--inventario <fichero>] [--config <fichero>] [--json] (aplica el plan si sigue siendo el de --simular y nada lo bloquea, y publica sus ramas para abrir el PR) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
-        en: "usage: actualizar --simular [--inventario <file>] [--config <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; --config gives the 2.0 config values that 0.16 lacks) | actualizar --plan <hash> [--inventario <file>] [--config <file>] [--json] (applies the plan if it is still the one from --simular and nothing blocks it, and publishes its branches to open the PR) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
+        es: "uso: actualizar --simular [--inventario <fichero>] [--config <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; --config da los valores de la config de la 2.0 que la 0.16 no tiene) | actualizar --plan <hash> [--inventario <fichero>] [--config <fichero>] [--json] (aplica el plan si sigue siendo el de --simular y nada lo bloquea, y publica sus ramas para abrir el PR) | actualizar --deshacer [--json] (tras el merge del PR de la migracion, prepara su revert por otro PR; de momento solo comprueba que hay una migracion terminada y su merge, sin tocar nada) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
+        en: "usage: actualizar --simular [--inventario <file>] [--config <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; --config gives the 2.0 config values that 0.16 lacks) | actualizar --plan <hash> [--inventario <file>] [--config <file>] [--json] (applies the plan if it is still the one from --simular and nothing blocks it, and publishes its branches to open the PR) | actualizar --deshacer [--json] (after the merge of the migration PR, prepares its revert through another PR; for now it only checks that there is a finished migration and its merge, without touching anything) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
     }
     INVENTARIO_INVALIDO {
         es: "el inventario de lo hecho a mano no vale: {error}",
@@ -150,6 +150,18 @@ crate::i18n::textos! {
         es: "la migracion no pasa el criterio de salida (ADR F1-12 punto 4): {problemas}. Se ha deshecho entera y no se ha publicado nada",
         en: "the migration does not pass the exit criterion (ADR F1-12 point 4): {problemas}. It has been fully undone and nothing was published",
     }
+    SIN_MIGRACION {
+        es: "no hay una migracion terminada en este clon (el marcador {ruta} no existe o no dice completa): no hay nada que deshacer y no se ha tocado nada. --deshacer se lanza en el clon donde --plan publico la migracion, despues del merge de su PR",
+        en: "there is no finished migration in this clone (the marker {ruta} does not exist or does not say complete): there is nothing to undo and nothing was touched. --deshacer is run in the clone where --plan published the migration, after its PR was merged",
+    }
+    SIN_MERGE {
+        es: "ni origin/{rama} ni {rama} tienen un merge cuyo segundo padre sea {formato2}, la punta de actualizar/formato-2 que publico la migracion: no se ha tocado nada. Si el PR ya se mergeo, haz git fetch y repite --deshacer (tc2 no hace fetch); si se mergeo con squash o rebase no hay merge que deshacer por PR: revierte a mano esos commits con git revert en una rama nueva y abre su PR",
+        en: "neither origin/{rama} nor {rama} has a merge whose second parent is {formato2}, the tip of actualizar/formato-2 that the migration published: nothing was touched. If the PR was already merged, run git fetch and repeat --deshacer (tc2 does not fetch); if it was merged with squash or rebase there is no merge to undo through a PR: revert those commits by hand with git revert on a new branch and open its PR",
+    }
+    DESHACER_SIN_IMPLEMENTAR {
+        es: "el merge {merge} de la migracion esta en {rama}, pero esta version de tc2 aun no sabe deshacerlo: no se ha tocado nada",
+        en: "the migration merge {merge} is in {rama}, but this tc2 version cannot undo it yet: nothing was touched",
+    }
     WORKTREE_ENLAZADO {
         es: "la migracion se aplica desde la carpeta principal del repo, no desde un worktree enlazado",
         en: "the migration is applied from the main folder of the repo, not from a linked worktree",
diff --git a/crates/tc2/src/migrar.rs b/crates/tc2/src/migrar.rs
index 10f0df7f..49c80cc9 100644
--- a/crates/tc2/src/migrar.rs
+++ b/crates/tc2/src/migrar.rs
@@ -27,6 +27,7 @@
 pub mod adopcion;
 mod aplicar;
 mod criterio;
+mod deshacer;
 pub mod formato2;
 pub mod historia;
 mod marcador;
@@ -655,10 +656,12 @@ fn precondiciones_del_arbol(
     Ok(())
 }
 
-/// Lo que pide la orden: simular, o validar el plan de un hash.
+/// Lo que pide la orden: simular, validar el plan de un hash o deshacer
+/// la migracion ya mergeada (TASK-200).
 enum Modo {
     Simular,
     Plan(String),
+    Deshacer,
 }
 
 /// El modo y las rutas de `--inventario` y `--config`.
@@ -674,9 +677,10 @@ fn es_hash(h: &str) -> bool {
     h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit())
 }
 
-/// Lee `--simular` o `--plan <hash>` (uno de los dos), y `--inventario
-/// <ruta>` y `--config <ruta>`, en cualquier orden y cada una una vez (sin
-/// `--json`).
+/// Lee `--simular`, `--plan <hash>` o `--deshacer` (uno de los tres), y
+/// `--inventario <ruta>` y `--config <ruta>`, en cualquier orden y cada una
+/// una vez (sin `--json`). `--deshacer` va solo: no planifica, asi que
+/// `--inventario` y `--config` no le dicen nada (TASK-200).
 fn leer_opciones(args: &[String]) -> Result<Opciones, Informe> {
     let uso = || {
         Informe::nuevo(NOMBRE, Resultado::Uso)
@@ -698,6 +702,10 @@ fn leer_opciones(args: &[String]) -> Result<Opciones, Informe> {
                 o.modo = Some(Modo::Simular);
                 continue;
             }
+            "--deshacer" if o.modo.is_none() => {
+                o.modo = Some(Modo::Deshacer);
+                continue;
+            }
             "--plan" if o.modo.is_none() => match resto.next() {
                 Some(h) if es_hash(h) => {
                     o.modo = Some(Modo::Plan(h.to_ascii_lowercase()));
@@ -714,7 +722,11 @@ fn leer_opciones(args: &[String]) -> Result<Opciones, Informe> {
             _ => return Err(uso()),
         }
     }
-    if o.modo.is_some() { Ok(o) } else { Err(uso()) }
+    match o.modo {
+        None => Err(uso()),
+        Some(Modo::Deshacer) if o.inventario.is_some() || o.config.is_some() => Err(uso()),
+        Some(_) => Ok(o),
+    }
 }
 
 /// El texto del fichero `r` (relativo a `dir`) o el error con `ilegible`.
@@ -726,58 +738,80 @@ fn leer_fichero(dir: &Path, r: &Path) -> Result<String, crate::i18n::Mensaje> {
     })
 }
 
-/// La orden `actualizar --simular` o `actualizar --plan <hash>` en `dir`.
+/// La orden `actualizar --simular`, `actualizar --plan <hash>` o
+/// `actualizar --deshacer` en `dir`. `--deshacer` no pasa por
+/// [`preparar_aplicacion`] ni por [`planificar`]: lo lleva entero
+/// [`deshacer::orden`].
 pub fn orden(args: &[String], g: &Git, dir: &Path, json: bool, idioma: Idioma) -> Salida {
-    let (modo, plan, aplicacion) = match leer_opciones(args).and_then(|o| {
-        let aplicacion = match o.modo {
-            Some(Modo::Plan(_)) => Some(preparar_aplicacion(g, dir)?),
-            _ => None,
-        };
-        let inventario = match &o.inventario {
-            Some(r) => Some(
-                leer_fichero(dir, r)
-                    .and_then(|t| adopcion::leer_inventario(&t))
-                    .map_err(inventario_invalido)?,
-            ),
-            None => None,
-        };
-        let declarada = match &o.config {
-            Some(r) => Some(leer_fichero(dir, r).map_err(config_invalida)?),
-            None => None,
-        };
-        let (inventario, declarada) = (inventario.as_deref(), declarada.as_deref());
-        // Al reanudar, el plan se recalcula sobre el SHA del marcador, no
-        // sobre HEAD (TASK-187e).
-        let reanudable = aplicacion
-            .as_ref()
-            .and_then(|a| a.reanudable.as_ref().map(|(m, _)| (a, m)));
-        let plan = match reanudable {
-            Some((a, m)) => {
-                // Con HEAD aun fuera de `actualizar/formato-2` el arbol es el
-                // de la base: sus precondiciones cuentan (MEN-1 de rust-wasm
-                // en la ronda 1).
-                let formato2 = crate::git::RamaPropia::Formato2.nombre();
-                let cambiada =
-                    git::rama_actual(g, &a.principal, NOMBRE)?.as_deref() == Some(formato2);
-                planificar_sobre(
-                    g,
-                    &a.principal,
-                    m.sha.clone(),
-                    !cambiada,
-                    inventario,
-                    declarada,
-                )?
-            }
-            None => planificar(g, dir, inventario, declarada)?,
-        };
-        Ok((o.modo, plan, aplicacion))
-    }) {
+    let o = match leer_opciones(args) {
+        Ok(o) => o,
+        Err(i) => return i.salida_en(json, idioma),
+    };
+    if matches!(o.modo, Some(Modo::Deshacer)) {
+        return deshacer::orden(g, dir).salida_en(json, idioma);
+    }
+    let (modo, plan, aplicacion) = match planificar_orden(g, dir, o) {
         Ok(r) => r,
         Err(i) => return i.salida_en(json, idioma),
     };
     if let (Some(Modo::Plan(esperado)), Some(a)) = (modo, &aplicacion) {
         return orden_plan(g, a, &plan, &esperado, json, idioma);
     }
+    simulado(&plan, json, idioma)
+}
+
+/// El modo, el plan y, con `--plan`, la [`Aplicacion`] preparada, de las
+/// opciones `o` de `--simular` o `--plan`.
+fn planificar_orden(
+    g: &Git,
+    dir: &Path,
+    o: Opciones,
+) -> Result<(Option<Modo>, Plan, Option<Aplicacion>), Informe> {
+    let aplicacion = match o.modo {
+        Some(Modo::Plan(_)) => Some(preparar_aplicacion(g, dir)?),
+        _ => None,
+    };
+    let inventario = match &o.inventario {
+        Some(r) => Some(
+            leer_fichero(dir, r)
+                .and_then(|t| adopcion::leer_inventario(&t))
+                .map_err(inventario_invalido)?,
+        ),
+        None => None,
+    };
+    let declarada = match &o.config {
+        Some(r) => Some(leer_fichero(dir, r).map_err(config_invalida)?),
+        None => None,
+    };
+    let (inventario, declarada) = (inventario.as_deref(), declarada.as_deref());
+    // Al reanudar, el plan se recalcula sobre el SHA del marcador, no
+    // sobre HEAD (TASK-187e).
+    let reanudable = aplicacion
+        .as_ref()
+        .and_then(|a| a.reanudable.as_ref().map(|(m, _)| (a, m)));
+    let plan = match reanudable {
+        Some((a, m)) => {
+            // Con HEAD aun fuera de `actualizar/formato-2` el arbol es el
+            // de la base: sus precondiciones cuentan (MEN-1 de rust-wasm
+            // en la ronda 1).
+            let formato2 = crate::git::RamaPropia::Formato2.nombre();
+            let cambiada = git::rama_actual(g, &a.principal, NOMBRE)?.as_deref() == Some(formato2);
+            planificar_sobre(
+                g,
+                &a.principal,
+                m.sha.clone(),
+                !cambiada,
+                inventario,
+                declarada,
+            )?
+        }
+        None => planificar(g, dir, inventario, declarada)?,
+    };
+    Ok((o.modo, plan, aplicacion))
+}
+
+/// La salida de `--simular`: las acciones de `plan` y la linea final.
+fn simulado(plan: &Plan, json: bool, idioma: Idioma) -> Salida {
     let hash = plan.hash();
     let fin = if plan.ya_migrado {
         Informe::nuevo(NOMBRE, Resultado::SinCambios)
@@ -842,6 +876,33 @@ struct Aplicacion {
 /// publicar; otro se deshace y sale `rechazada motivo=no-reanudable` (el `Err` es la
 /// salida de la orden).
 fn preparar_aplicacion(g: &Git, dir: &Path) -> Result<Aplicacion, Informe> {
+    let (principal, comun, cerrojo) = abrir_clon(g, dir)?;
+    let reanudable = match marcador::leer(&comun)? {
+        None => None,
+        Some(m) => match aplicar::clasificar(g, &principal, m)? {
+            aplicar::Previo::Reanudable(m, h) => Some((m, h)),
+            aplicar::Previo::Terminada(m) => {
+                return Err(aplicar::reintentar(g, &principal, &comun, &m));
+            }
+            aplicar::Previo::NoReanudable(m) => {
+                return Err(aplicar::deshacer_no_reanudable(g, &principal, &comun, &m));
+            }
+        },
+    };
+    Ok(Aplicacion {
+        principal,
+        comun,
+        cerrojo,
+        reanudable,
+    })
+}
+
+/// La primera mitad de [`preparar_aplicacion`], que tambien abre
+/// `--deshacer` (TASK-200): el principal (fuera de un repo, el mismo
+/// rechazo que `--simular`), `rechazada motivo=worktree-enlazado` desde un
+/// worktree enlazado, la carpeta comun y el cerrojo del clon, sin esperar
+/// (`rechazada motivo=cerrojo`). No lee el marcador.
+fn abrir_clon(g: &Git, dir: &Path) -> Result<(PathBuf, PathBuf, crate::estado::Cerrojo), Informe> {
     let principal = git::localizar_principal(g, dir).map_err(|i| i.renombrado(NOMBRE))?;
     if git::estado::es_worktree_enlazado(g, dir, NOMBRE)? {
         return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
@@ -862,24 +923,7 @@ fn preparar_aplicacion(g: &Git, dir: &Path) -> Result<Aplicacion, Informe> {
             ));
         }
     };
-    let reanudable = match marcador::leer(&comun)? {
-        None => None,
-        Some(m) => match aplicar::clasificar(g, &principal, m)? {
-            aplicar::Previo::Reanudable(m, h) => Some((m, h)),
-            aplicar::Previo::Terminada(m) => {
-                return Err(aplicar::reintentar(g, &principal, &comun, &m));
-            }
-            aplicar::Previo::NoReanudable(m) => {
-                return Err(aplicar::deshacer_no_reanudable(g, &principal, &comun, &m));
-            }
-        },
-    };
-    Ok(Aplicacion {
-        principal,
-        comun,
-        cerrojo,
-        reanudable,
-    })
+    Ok((principal, comun, cerrojo))
 }
 
 /// `--plan <hash>` con el plan ya calculado y el cerrojo tomado. Un rechazo
@@ -973,6 +1017,35 @@ mod tests {
         }
     }
 
+    /// C1 de TASK-200a: `--deshacer` va solo; con `--plan`, `--simular`,
+    /// `--config`, `--inventario` o repetido, `uso`.
+    #[test]
+    fn deshacer_excluyente() {
+        let args = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
+        let hash = "ab".repeat(32);
+        assert!(matches!(
+            leer_opciones(&args(&["--deshacer"])).map(|o| o.modo),
+            Ok(Some(Modo::Deshacer))
+        ));
+        for malas in [
+            vec!["--deshacer", "--plan", hash.as_str()],
+            vec!["--plan", hash.as_str(), "--deshacer"],
+            vec!["--deshacer", "--simular"],
+            vec!["--simular", "--deshacer"],
+            vec!["--deshacer", "--config", "c.yml"],
+            vec!["--config", "c.yml", "--deshacer"],
+            vec!["--deshacer", "--inventario", "i.yml"],
+            vec!["--deshacer", "--deshacer"],
+        ] {
+            let i = leer_opciones(&args(&malas)).err();
+            assert_eq!(
+                i.as_ref().map(|i| (i.resultado, i.valor("motivo"))),
+                Some((Resultado::Uso, Some("argumentos"))),
+                "{malas:?}"
+            );
+        }
+    }
+
     /// MEN-1 de la ronda 1 de TASK-187b: ya en formato 2 no hay nada que
     /// aplicar, sea cual sea el hash (la migracion es idempotente, ADR
     /// F1-12 punto 1): `sin-cambios` con el hash del plan vacio y sin
diff --git a/crates/tc2/src/migrar/aplicar.rs b/crates/tc2/src/migrar/aplicar.rs
index 74416706..d45af2c9 100644
--- a/crates/tc2/src/migrar/aplicar.rs
+++ b/crates/tc2/src/migrar/aplicar.rs
@@ -489,18 +489,15 @@ fn borrar_cache_subtree(comun: &Path) -> Result<(), Informe> {
     crate::escritura::borrar_carpeta(&c).map_err(|e| git::rama::informe_de_fichero(NOMBRE, &c, &e))
 }
 
-/// Deshace lo que dice `m`, en orden: el worktree de la rama de estado (sin
-/// forzar) y la vuelta a la rama previa si HEAD esta en
-/// `actualizar/formato-2` (los dos se deducen del repo, no del marcador:
-/// TASK-187d), las ramas (solo por CAS con los SHA
-/// del marcador: una punta que ya no coincide es `rechazada
-/// motivo=rama-movida` sin borrar), la linea de `info/exclude` si la anadio,
-/// la cache de `git subtree` y la carpeta del marcador, la ultima. Para en el
-/// primer paso que falla, con su nombre, y el marcador se queda.
-pub(super) fn vuelta_atras(
+/// Los dos primeros pasos de [`vuelta_atras`], que tambien da `--deshacer`
+/// (TASK-200): quita el worktree de la rama de estado (sin forzar) si `m`
+/// la creo, y vuelve a la rama previa de `m` si HEAD esta en
+/// `actualizar/formato-2`. Los dos se deducen del repo, no del marcador
+/// (TASK-187d). El error lleva el nombre del paso: `worktree` o
+/// `rama-previa`.
+pub(super) fn desmontar(
     g: &Git,
     principal: &Path,
-    comun: &Path,
     m: &Marcador,
 ) -> Result<(), (&'static str, Informe)> {
     // La rama de estado la acaba de crear `fijar`: un worktree suyo es el
@@ -520,6 +517,24 @@ pub(super) fn vuelta_atras(
     {
         cambiar(g, principal, &m.rama).map_err(|i| ("rama-previa", i))?;
     }
+    Ok(())
+}
+
+/// Deshace lo que dice `m`, en orden: el worktree de la rama de estado (sin
+/// forzar) y la vuelta a la rama previa si HEAD esta en
+/// `actualizar/formato-2` (los dos se deducen del repo, no del marcador:
+/// TASK-187d), las ramas (solo por CAS con los SHA
+/// del marcador: una punta que ya no coincide es `rechazada
+/// motivo=rama-movida` sin borrar), la linea de `info/exclude` si la anadio,
+/// la cache de `git subtree` y la carpeta del marcador, la ultima. Para en el
+/// primer paso que falla, con su nombre, y el marcador se queda.
+pub(super) fn vuelta_atras(
+    g: &Git,
+    principal: &Path,
+    comun: &Path,
+    m: &Marcador,
+) -> Result<(), (&'static str, Informe)> {
+    desmontar(g, principal, m)?;
     let ramas = [
         (RamaPropia::Estado, m.estado.as_deref()),
         (RamaPropia::Formato2, m.formato2.as_deref()),
diff --git a/crates/tc2/src/migrar/deshacer.rs b/crates/tc2/src/migrar/deshacer.rs
new file mode 100644
index 00000000..f8faf7a2
--- /dev/null
+++ b/crates/tc2/src/migrar/deshacer.rs
@@ -0,0 +1,181 @@
+//! `tc2 actualizar --deshacer` (TASK-200, parte c de TASK-064c): tras el
+//! merge del PR de la migracion, su revert por otro PR y la rama de estado
+//! congelada, sin forzar ni borrar nada (F1-5).
+//!
+//! La orden va en dos fases y ninguna ref se escribe antes de acabar la
+//! primera. Esta parte (TASK-200a) solo tiene la primera, la de lectura:
+//! abre el clon con el cerrojo ([`super::abrir_clon`]), exige un marcador
+//! con `completa: true` (si no, `rechazada motivo=sin-migracion`) y
+//! localiza el merge de `actualizar/formato-2` en la rama base
+//! ([`localizar_merge`]; si no esta, `rechazada motivo=sin-merge`). No pasa
+//! por `preparar_aplicacion`: con una migracion terminada reintentaria el
+//! push y con una a medias la desharia. Nada escribe refs ni toca el arbol.
+//!
+//! Con todo valido sale, de momento, `rechazada motivo=sin-implementar`
+//! con el merge localizado: es transitorio y lo quita TASK-200b, que anade
+//! la segunda fase (revert, congelacion, publicacion y desmontaje).
+
+use std::path::Path;
+
+use super::marcador::{self, Marcador};
+use super::{NOMBRE, abrir_clon};
+use crate::contrato::{Informe, Resultado};
+use crate::git::{self, Git, Subcomando};
+use crate::i18n::Mensaje;
+use crate::i18n::catalogo::actualizar as txt;
+
+/// La orden `actualizar --deshacer` en `dir`: el informe que sale.
+pub(super) fn orden(g: &Git, dir: &Path) -> Informe {
+    match leer(g, dir) {
+        // Transitorio (TASK-200a): TASK-200b sigue aqui con la fase de refs.
+        Ok((m, merge)) => Informe::nuevo(NOMBRE, Resultado::Rechazada)
+            .con("motivo", "sin-implementar")
+            .con("merge", merge.as_str())
+            .diagnostico(
+                Mensaje::nuevo(&txt::DESHACER_SIN_IMPLEMENTAR)
+                    .con("merge", merge)
+                    .con("rama", m.rama),
+            ),
+        Err(i) => i,
+    }
+}
+
+/// La fase de lectura: el marcador de una migracion terminada y el merge
+/// de su `actualizar/formato-2` en la rama base. El cerrojo del clon se
+/// tiene hasta el final.
+fn leer(g: &Git, dir: &Path) -> Result<(Marcador, String), Informe> {
+    let (principal, comun, _cerrojo) = abrir_clon(g, dir)?;
+    let sin_migracion = || {
+        Informe::nuevo(NOMBRE, Resultado::Rechazada)
+            .con("motivo", "sin-migracion")
+            .diagnostico(
+                Mensaje::nuevo(&txt::SIN_MIGRACION)
+                    .con("ruta", marcador::ruta(&comun).display().to_string()),
+            )
+    };
+    // Sin la punta de `actualizar/formato-2` no hay merge que buscar: un
+    // marcador `completa` siempre la tiene (TASK-199).
+    let m = match marcador::leer(&comun)? {
+        Some(m) if m.completa && m.formato2.is_some() => m,
+        _ => return Err(sin_migracion()),
+    };
+    let merge = localizar_merge(g, &principal, &m)?;
+    Ok((m, merge))
+}
+
+/// El merge de la migracion de `m`: en `git log --first-parent --merges`
+/// de `origin/<m.rama>` y despues de la `<m.rama>` local, acotado con
+/// `^<m.sha>`, el primero cuyo segundo padre es `m.formato2`. `tc2` no hace
+/// `fetch` (decision 2 de TASK-200). Sin el (aun sin merge, `origin`
+/// desactualizado, squash o rebase): `rechazada motivo=sin-merge`.
+fn localizar_merge(g: &Git, principal: &Path, m: &Marcador) -> Result<String, Informe> {
+    let formato2 = m.formato2.as_deref().unwrap_or_default();
+    let acotado = format!("^{}", m.sha);
+    for punta in [
+        format!("refs/remotes/origin/{}", m.rama),
+        format!("refs/heads/{}", m.rama),
+    ] {
+        if git::commit_de(g, principal, NOMBRE, &punta)?.is_none() {
+            continue;
+        }
+        let log = git::exigir(
+            g,
+            principal,
+            NOMBRE,
+            Subcomando::Log,
+            &[
+                "--first-parent",
+                "--merges",
+                "--format=%H %P",
+                &punta,
+                &acotado,
+                "--",
+            ],
+        )?;
+        let merge = log.lines().find_map(|l| {
+            let mut campos = l.split_whitespace();
+            let sha = campos.next()?;
+            let _primero = campos.next()?;
+            (campos.next()? == formato2).then(|| sha.to_owned())
+        });
+        if let Some(merge) = merge {
+            return Ok(merge);
+        }
+    }
+    Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
+        .con("motivo", "sin-merge")
+        .con("rama", m.rama.as_str())
+        .diagnostico(
+            Mensaje::nuevo(&txt::SIN_MERGE)
+                .con("rama", m.rama.as_str())
+                .con("formato2", formato2),
+        ))
+}
+
+#[cfg(test)]
+#[allow(clippy::unwrap_used)]
+mod tests {
+    use super::*;
+    use crate::git::prueba::sh;
+    use crate::migrar::historia::tests::repo_016;
+
+    /// C2 de TASK-200a: sin marcador, o con uno que no dice `completa`,
+    /// `rechazada motivo=sin-migracion`, y refs, `status`, worktrees y
+    /// marcador quedan como estaban (un marcador a medias no se deshace,
+    /// como haria `--plan`).
+    #[test]
+    fn sin_marcador_completo_no_toca_nada() {
+        let (d, g) = repo_016("deshacer-sin-marcador");
+        let r = d.join("repo");
+        let comun = r.join(".git");
+        let base = sh(&d, &r, &["rev-parse", "HEAD"]).unwrap();
+        let foto = || {
+            [
+                sh(&d, &r, &["for-each-ref"]).unwrap(),
+                sh(&d, &r, &["status", "--porcelain"]).unwrap(),
+                sh(&d, &r, &["worktree", "list", "--porcelain"]).unwrap(),
+            ]
+        };
+        let antes = foto();
+        let motivo = |i: &Informe| {
+            assert_eq!(i.resultado, Resultado::Rechazada, "{i:?}");
+            i.valor("motivo").map(str::to_owned)
+        };
+        assert_eq!(motivo(&orden(&g, &r)).as_deref(), Some("sin-migracion"));
+        assert_eq!(foto(), antes);
+        assert_eq!(marcador::leer(&comun).unwrap(), None);
+
+        // Una migracion a medias (sin `completa` y sin SHA): `--plan` la
+        // desharia; `--deshacer` no la toca.
+        let mut m = Marcador {
+            version: marcador::VERSION,
+            plan: "a".repeat(64),
+            rama: "develop".into(),
+            sha: base,
+            exclude_tareas: true,
+            formato2: None,
+            estado: None,
+            completa: false,
+        };
+        m.escribir(&comun).unwrap();
+        let texto = std::fs::read_to_string(marcador::ruta(&comun)).unwrap();
+        assert_eq!(motivo(&orden(&g, &r)).as_deref(), Some("sin-migracion"));
+        assert_eq!(foto(), antes);
+        assert_eq!(
+            std::fs::read_to_string(marcador::ruta(&comun)).unwrap(),
+            texto
+        );
+
+        // Con los SHA pero sin `completa`, igual.
+        m.formato2 = Some(m.sha.clone());
+        m.estado = Some(m.sha.clone());
+        m.escribir(&comun).unwrap();
+        let texto = std::fs::read_to_string(marcador::ruta(&comun)).unwrap();
+        assert_eq!(motivo(&orden(&g, &r)).as_deref(), Some("sin-migracion"));
+        assert_eq!(foto(), antes);
+        assert_eq!(
+            std::fs::read_to_string(marcador::ruta(&comun)).unwrap(),
+            texto
+        );
+    }
+}
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-200a/tarea.md                                                     | 53 -----------------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-200a/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-200a/planificacion/plan-final.md                 |  0
 tareas/02-en-curso/TASK-200a/tarea.md                                                      | 76 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 76 insertions(+), 53 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/actualizar_proyecto.rs"
````

````
crates/tc2/tests/actualizar_proyecto.rs | 105 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 1 file changed, 105 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `simulado` (crates/tc2/src/migrar.rs:814) ~ `Simulada` (crates/tc2/tests/comun/http_mock.rs:14)
- `orden` (crates/tc2/src/migrar/deshacer.rs:28) ~ `orden` (crates/tc2/src/actualizar_cli.rs:85), `orden` (crates/tc2/src/auto/mod.rs:73), `orden` (crates/tc2/src/confianza/mod.rs:338) y 26 mas
- `leer` (crates/tc2/src/migrar/deshacer.rs:46) ~ `leer` (crates/tc2/src/config/mod.rs:476), `leer` (crates/tc2/src/estado/dueno.rs:100), `leer` (crates/tc2/src/estado/frescura.rs:211) y 32 mas

