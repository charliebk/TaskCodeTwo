# Peticion de revision — TASK-187b (ronda 1)

- Tarea: TASK-187b — `--plan` y rechazos sin escribir (55 min; criterios 1, 6 y 12) (parte b de TASK-187)
- Rama revisada: feature/task-187-transaccion-vuelta-atras-y-reanudacion-d
- Rama base: develop
- Commit revisado (HEAD): 505cdc017203e5d78118c6b213527a1ec6d16695
- Fecha: 2026-12-11
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-187b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-187b/tarea.md
- tareas/03-en-revision/TASK-187b/planificacion/
- crates/tc2/src/git/estado.rs
- crates/tc2/src/i18n/catalogo/actualizar.rs
- crates/tc2/src/i18n/catalogo/git.rs
- crates/tc2/src/migrar.rs
- crates/tc2/src/migrar/aplicar.rs
- crates/tc2/tests/actualizar_proyecto.rs

## Commits a revisar (git log develop..HEAD)

````
505cdc01 chore(TASK-187b): autorrevision
62418349 feat(TASK-187b): tc2 actualizar --plan y rechazos sin escribir
b26f786b chore(TASK-187b): tarea en curso
ed7dff35 merge(TASK-187b): develop en feature/task-187-transaccion-vuelta-atras-y-reanudacion-d para seguir con la parte
````

## Diff de tu dominio (6 fichero(s) de 9; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/git/estado.rs b/crates/tc2/src/git/estado.rs
index f7ef3dc6..7fcc264e 100644
--- a/crates/tc2/src/git/estado.rs
+++ b/crates/tc2/src/git/estado.rs
@@ -86,6 +86,25 @@ pub(crate) fn dir_comun(git: &Git, dir: &Path, op: &str) -> Paso<PathBuf> {
     Ok(PathBuf::from(s.trim()))
 }
 
+/// Si `dir` esta en un worktree enlazado: su carpeta de git no es la comun
+/// (en el principal, y en un submodulo, son la misma). Una sola llamada.
+pub(crate) fn es_worktree_enlazado(git: &Git, dir: &Path, op: &str) -> Paso<bool> {
+    let s = exigir(
+        git,
+        dir,
+        op,
+        Subcomando::RevParse,
+        &["--path-format=absolute", "--git-dir", "--git-common-dir"],
+    )?;
+    let mut l = s.lines().map(str::trim);
+    match (l.next(), l.next()) {
+        (Some(propia), Some(comun)) => Ok(!super::misma_ruta(Path::new(propia), Path::new(comun))),
+        _ => Err(Informe::nuevo(op, Resultado::Error)
+            .con("git", Subcomando::RevParse.nombre())
+            .diagnostico(Mensaje::nuevo(&txt::SALIDA_INESPERADA).con("salida", s.trim()))),
+    }
+}
+
 /// Rutas de todos los ficheros de `commit`, ordenadas.
 pub(crate) fn listar_arbol(git: &Git, dir: &Path, op: &str, commit: &str) -> Paso<Vec<String>> {
     let s = exigir(
diff --git a/crates/tc2/src/i18n/catalogo/actualizar.rs b/crates/tc2/src/i18n/catalogo/actualizar.rs
index 7b7109a1..759f2f08 100644
--- a/crates/tc2/src/i18n/catalogo/actualizar.rs
+++ b/crates/tc2/src/i18n/catalogo/actualizar.rs
@@ -39,8 +39,8 @@ crate::i18n::textos! {
         en: "this tc2 speaks protocol {protocolo} and {rango} is required; it was installed by {gestor}: motivo=protocolo-incompatible arreglo=\"update tc2 with {gestor}\"",
     }
     USO_ACTUALIZAR {
-        es: "uso: actualizar --simular [--inventario <fichero>] [--config <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; --config da los valores de la config de la 2.0 que la 0.16 no tiene; todavia no se puede aplicar) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
-        en: "usage: actualizar --simular [--inventario <file>] [--config <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; --config gives the 2.0 config values that 0.16 lacks; it cannot be applied yet) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
+        es: "uso: actualizar --simular [--inventario <fichero>] [--config <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; --config da los valores de la config de la 2.0 que la 0.16 no tiene) | actualizar --plan <hash> [--inventario <fichero>] [--config <fichero>] [--json] (comprueba que el plan sigue siendo el de --simular y que nada lo bloquea; todavia no lo aplica) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
+        en: "usage: actualizar --simular [--inventario <file>] [--config <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; --config gives the 2.0 config values that 0.16 lacks) | actualizar --plan <hash> [--inventario <file>] [--config <file>] [--json] (checks that the plan is still the one from --simular and that nothing blocks it; it does not apply it yet) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
     }
     INVENTARIO_INVALIDO {
         es: "el inventario de lo hecho a mano no vale: {error}",
@@ -114,6 +114,26 @@ crate::i18n::textos! {
         es: "{tarea} no tiene un tarea.md que la 2.0 lea; corrigelo en la 0.16 antes de migrar",
         en: "{tarea} has no tarea.md that 2.0 can read; fix it in 0.16 before migrating",
     }
+    PLAN_DISTINTO {
+        es: "el plan ya no es el de --simular ({esperado}); vuelve a simular y revisalo",
+        en: "the plan is no longer the one from --simular ({esperado}); simulate again and review it",
+    }
+    PRECONDICIONES {
+        es: "{n} precondiciones bloquean la migracion (las lineas de arriba); resuelvelas y vuelve a simular",
+        en: "{n} preconditions block the migration (the lines above); resolve them and simulate again",
+    }
+    HUECOS_BLOQUEANTES {
+        es: "{n} practicas hechas a mano no tienen sitio en la 2.0 (las lineas de arriba); resuelvelas y vuelve a simular",
+        en: "{n} hand-made practices have no place in 2.0 (the lines above); resolve them and simulate again",
+    }
+    SIN_APLICAR {
+        es: "el plan es valido, pero esta version todavia no aplica la migracion; no se ha cambiado nada",
+        en: "the plan is valid, but this version does not apply the migration yet; nothing was changed",
+    }
+    WORKTREE_ENLAZADO {
+        es: "la migracion se aplica desde la carpeta principal del repo, no desde un worktree enlazado",
+        en: "the migration is applied from the main folder of the repo, not from a linked worktree",
+    }
     HASH_DISTINTO {
         es: "{tarea} ya no es como en el plan; vuelve a simular",
         en: "{tarea} is no longer as in the plan; simulate again",
@@ -135,8 +155,8 @@ crate::i18n::textos! {
         en: "{fichero}:{desde}-{hasta} does not contain \"{texto}\"",
     }
     QUE_ACTUALIZAR {
-        es: "Con --simular, dice que cambiaria al pasar el proyecto de la 0.16 a la 2.0; con --cli, actualiza el propio tc2 a la ultima version o a la indicada.",
-        en: "With --simular, tells what would change when moving the project from 0.16 to 2.0; with --cli, updates tc2 itself to the latest or to the given version.",
+        es: "Con --simular, dice que cambiaria al pasar el proyecto de la 0.16 a la 2.0; con --plan, comprueba que ese plan se puede aplicar; con --cli, actualiza el propio tc2 a la ultima version o a la indicada.",
+        en: "With --simular, tells what would change when moving the project from 0.16 to 2.0; with --plan, checks that the plan can be applied; with --cli, updates tc2 itself to the latest or to the given version.",
     }
     GESTIONADO_POR_PLUGIN {
         es: "este tc2 es el del plugin ({ruta}) y lo actualiza el plugin: motivo=gestionado-por-plugin arreglo=\"actualiza el plugin taskcodetwo con /plugin en Claude Code\"",
diff --git a/crates/tc2/src/i18n/catalogo/git.rs b/crates/tc2/src/i18n/catalogo/git.rs
index c8398418..d9f16f7c 100644
--- a/crates/tc2/src/i18n/catalogo/git.rs
+++ b/crates/tc2/src/i18n/catalogo/git.rs
@@ -14,6 +14,10 @@ crate::i18n::textos! {
         es: "argumento prohibido para la capa: {sub} con salida en bytes (solo ls-tree)",
         en: "argument not allowed for the layer: {sub} with byte output (only ls-tree)",
     }
+    SALIDA_INESPERADA {
+        es: "git devolvio una salida que no se entiende: {salida}",
+        en: "git returned output that cannot be parsed: {salida}",
+    }
     CAT_FILE_INCOMPLETO {
         es: "git cat-file --batch devolvio una salida que no se entiende",
         en: "git cat-file --batch returned output that cannot be parsed",
diff --git a/crates/tc2/src/migrar.rs b/crates/tc2/src/migrar.rs
index b5229dee..1edc4b93 100644
--- a/crates/tc2/src/migrar.rs
+++ b/crates/tc2/src/migrar.rs
@@ -25,6 +25,7 @@
 //! autoactualizacion de F2-12, [`crate::actualizar_cli`]).
 
 pub mod adopcion;
+mod aplicar;
 pub mod formato2;
 pub mod historia;
 
@@ -310,6 +311,16 @@ fn movimientos(vista: &Vista<'_>, plan: &mut Plan) -> Result<Vec<Accion>, Inform
                 Accion::nueva(carpeta.clone(), "precondicion", "bloquea").con("motivo", motivo),
             );
         }
+        // Dos tareas con el mismo ID chocarian en el destino: bloquea
+        // (TASK-187b), ademas del aviso de la accion.
+        if repetido {
+            plan.precondiciones += 1;
+            acciones.push(
+                Accion::nueva(carpeta.clone(), "precondicion", "bloquea")
+                    .con("motivo", "id-repetido")
+                    .con("a", id.clone()),
+            );
+        }
         if A_MEDIAS.contains(&estado) {
             plan.precondiciones += 1;
             acciones.push(
@@ -384,6 +395,36 @@ fn arbol_sucio(g: &Git, dir: &Path) -> Result<usize, Informe> {
     Ok(s.lines().filter(|l| !l.trim().is_empty()).count())
 }
 
+/// Los ficheros ignorados o no versionados dentro de `tareas/`, con su
+/// motivo (`ignorado`, `no-versionado`): la migracion mueve solo lo
+/// versionado y los dejaria atras (TASK-187b, decision de Carlos). Con
+/// pathspec, para no listar los ignorados de todo el repo (`target/`).
+fn sueltos_en_tareas(g: &Git, dir: &Path) -> Result<Vec<(String, &'static str)>, Informe> {
+    let s = git::exigir(
+        g,
+        dir,
+        NOMBRE,
+        Subcomando::Status,
+        &[
+            "--porcelain",
+            "-z",
+            "--ignored=matching",
+            "--untracked-files=all",
+            "--",
+            "tareas",
+        ],
+    )?;
+    Ok(s.split('\0')
+        .filter_map(|e| {
+            if let Some(r) = e.strip_prefix("?? ") {
+                Some((r.to_owned(), "no-versionado"))
+            } else {
+                e.strip_prefix("!! ").map(|r| (r.to_owned(), "ignorado"))
+            }
+        })
+        .collect())
+}
+
 /// Un fichero declarado que no vale: `error motivo=<motivo>` con `texto`
 /// y el error (MEN-3 de rust-wasm y MEN-2 de code-quality, ronda 1).
 fn declarado_invalido(
@@ -504,21 +545,45 @@ pub fn planificar(
                 .con("ficheros", sucio.to_string()),
         );
     }
+    for (ruta, motivo) in sueltos_en_tareas(g, &principal)? {
+        plan.precondiciones += 1;
+        acciones.push(Accion::nueva(ruta, "precondicion", "bloquea").con("motivo", motivo));
+    }
+    // Sin rama no hay a donde volver si la migracion falla.
+    if git::rama_actual(g, &principal, NOMBRE)?.is_none() {
+        plan.precondiciones += 1;
+        acciones.push(
+            Accion::nueva("HEAD", "precondicion", "bloquea").con("motivo", "head-desacoplado"),
+        );
+    }
     acciones.extend(estado_real(g, &principal)?);
     acciones.extend(adopcion(&vista, inventario, &mut plan)?);
     plan.acciones = acciones;
     Ok(plan)
 }
 
-/// Las rutas de `--inventario` y `--config`.
+/// Lo que pide la orden: simular, o validar el plan de un hash.
+enum Modo {
+    Simular,
+    Plan(String),
+}
+
+/// El modo y las rutas de `--inventario` y `--config`.
 #[derive(Default)]
 struct Opciones {
+    modo: Option<Modo>,
     inventario: Option<PathBuf>,
     config: Option<PathBuf>,
 }
 
-/// Lee `--simular [--inventario <ruta>] [--config <ruta>]`, en cualquier
-/// orden y cada una una vez (sin `--json`): actualizar de verdad es de F9-2.
+/// Si `h` tiene la forma de un hash de plan: sha256 en hexadecimal.
+fn es_hash(h: &str) -> bool {
+    h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit())
+}
+
+/// Lee `--simular` o `--plan <hash>` (uno de los dos), y `--inventario
+/// <ruta>` y `--config <ruta>`, en cualquier orden y cada una una vez (sin
+/// `--json`).
 fn leer_opciones(args: &[String]) -> Result<Opciones, Informe> {
     let uso = || {
         Informe::nuevo(NOMBRE, Resultado::Uso)
@@ -533,14 +598,20 @@ fn leer_opciones(args: &[String]) -> Result<Opciones, Informe> {
             .diagnostico(&txt::USO_ACTUALIZAR)
     };
     let mut o = Opciones::default();
-    let mut simular = false;
     let mut resto = args.iter();
     while let Some(a) = resto.next() {
         let hueco = match a.as_str() {
-            "--simular" if !simular => {
-                simular = true;
+            "--simular" if o.modo.is_none() => {
+                o.modo = Some(Modo::Simular);
                 continue;
             }
+            "--plan" if o.modo.is_none() => match resto.next() {
+                Some(h) if es_hash(h) => {
+                    o.modo = Some(Modo::Plan(h.to_ascii_lowercase()));
+                    continue;
+                }
+                _ => return Err(uso()),
+            },
             "--inventario" => &mut o.inventario,
             "--config" => &mut o.config,
             _ => return Err(uso()),
@@ -550,7 +621,7 @@ fn leer_opciones(args: &[String]) -> Result<Opciones, Informe> {
             _ => return Err(uso()),
         }
     }
-    if simular { Ok(o) } else { Err(uso()) }
+    if o.modo.is_some() { Ok(o) } else { Err(uso()) }
 }
 
 /// El texto del fichero `r` (relativo a `dir`) o el error con `ilegible`.
@@ -562,9 +633,18 @@ fn leer_fichero(dir: &Path, r: &Path) -> Result<String, crate::i18n::Mensaje> {
     })
 }
 
-/// La orden `actualizar --simular` en `dir`.
+/// La orden `actualizar --simular` o `actualizar --plan <hash>` en `dir`.
 pub fn orden(args: &[String], g: &Git, dir: &Path, json: bool, idioma: Idioma) -> Salida {
-    let plan = match leer_opciones(args).and_then(|o| {
+    let (modo, plan) = match leer_opciones(args).and_then(|o| {
+        // Antes de planificar: `planificar` lee desde el principal y
+        // taparia el worktree (MEN-4 de F9-1). `--simular` si vale ahi.
+        if matches!(o.modo, Some(Modo::Plan(_)))
+            && git::estado::es_worktree_enlazado(g, dir, NOMBRE)?
+        {
+            return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
+                .con("motivo", "worktree-enlazado")
+                .diagnostico(&txt::WORKTREE_ENLAZADO));
+        }
         let inventario = match &o.inventario {
             Some(r) => Some(
                 leer_fichero(dir, r)
@@ -577,11 +657,15 @@ pub fn orden(args: &[String], g: &Git, dir: &Path, json: bool, idioma: Idioma) -
             Some(r) => Some(leer_fichero(dir, r).map_err(config_invalida)?),
             None => None,
         };
-        planificar(g, dir, inventario.as_deref(), declarada.as_deref())
+        let plan = planificar(g, dir, inventario.as_deref(), declarada.as_deref())?;
+        Ok((o.modo, plan))
     }) {
-        Ok(p) => p,
+        Ok(r) => r,
         Err(i) => return i.salida_en(json, idioma),
     };
+    if let Some(Modo::Plan(esperado)) = modo {
+        return orden_plan(&plan, &esperado, json, idioma);
+    }
     let hash = plan.hash();
     let fin = if plan.ya_migrado {
         Informe::nuevo(NOMBRE, Resultado::SinCambios)
@@ -608,8 +692,12 @@ pub fn orden(args: &[String], g: &Git, dir: &Path, json: bool, idioma: Idioma) -
             .con("plan", hash)
     }
     .salida_en(json, idioma);
-    let mut stdout: String = plan
-        .acciones
+    con_acciones(&plan.acciones.iter().collect::<Vec<_>>(), fin, json)
+}
+
+/// La salida `fin` con las lineas de `acciones` delante.
+fn con_acciones(acciones: &[&Accion], fin: Salida, json: bool) -> Salida {
+    let mut stdout: String = acciones
         .iter()
         .map(|a| format!("{}\n", a.escribir(json)))
         .collect();
@@ -621,6 +709,34 @@ pub fn orden(args: &[String], g: &Git, dir: &Path, json: bool, idioma: Idioma) -
     }
 }
 
+/// `--plan <hash>` con el plan ya calculado: sin escribir nada (TASK-187b).
+/// Un rechazo de [`aplicar::validar`] lleva delante las lineas de sus
+/// causas; si nada lo impide, `rechazada motivo=sin-aplicar` (3), porque
+/// esta version aun no aplica (decision de Carlos: que un script no lo
+/// tome por un exito). Ya en formato 2 no hay nada que aplicar.
+fn orden_plan(plan: &Plan, esperado: &str, json: bool, idioma: Idioma) -> Salida {
+    let (causas, fin) = if plan.ya_migrado {
+        (
+            Vec::new(),
+            Informe::nuevo(NOMBRE, Resultado::SinCambios)
+                .con("formato", "2")
+                .con("plan", plan.hash()),
+        )
+    } else {
+        match aplicar::validar(plan, esperado) {
+            Err(i) => (aplicar::causas(plan, &i), i),
+            Ok(()) => (
+                Vec::new(),
+                Informe::nuevo(NOMBRE, Resultado::Rechazada)
+                    .con("motivo", "sin-aplicar")
+                    .con("plan", plan.hash())
+                    .diagnostico(&txt::SIN_APLICAR),
+            ),
+        }
+    };
+    con_acciones(&causas, fin.salida_en(json, idioma), json)
+}
+
 /// Lo que `actualizar` sin `--cli` hace: este modulo; con `--cli`, la
 /// autoactualizacion.
 pub fn es_de_proyecto(args: &[String]) -> bool {
diff --git a/crates/tc2/src/migrar/aplicar.rs b/crates/tc2/src/migrar/aplicar.rs
new file mode 100644
index 00000000..6d28ec78
--- /dev/null
+++ b/crates/tc2/src/migrar/aplicar.rs
@@ -0,0 +1,109 @@
+//! `tc2 actualizar --plan <hash>` (F9-2, TASK-187b; ADR F1-12 punto 4):
+//! aplica solo el plan que la persona simulo. En esta parte solo valida, sin
+//! escribir nada; la escritura (marcador, historia, switch y montaje) llega
+//! en las partes c, d y e de TASK-187, que leeran el marcador antes de
+//! [`validar`] sin cambiar su firma.
+
+use super::{Accion, NOMBRE, Plan};
+use crate::contrato::{Informe, Resultado};
+use crate::i18n::Mensaje;
+use crate::i18n::catalogo::actualizar as txt;
+
+/// Por que no se aplica `plan` con el hash `esperado`, en este orden:
+/// `plan-distinto` (el plan recalculado ya no es el simulado: las
+/// precondiciones y los huecos estan dentro de el, asi que hay que volver a
+/// simular), `precondicion` y `hueco-bloqueante`. Todos `Rechazada` (3),
+/// con el hash recalculado en `plan` (ADR F1-12 punto 8, decision de
+/// Carlos en TASK-064b). `Ok` si nada lo impide.
+pub(super) fn validar(plan: &Plan, esperado: &str) -> Result<(), Informe> {
+    let hash = plan.hash();
+    let rechazo = |motivo: &str| {
+        Informe::nuevo(NOMBRE, Resultado::Rechazada)
+            .con("motivo", motivo)
+            .con("plan", hash.clone())
+    };
+    if hash != esperado {
+        return Err(rechazo("plan-distinto")
+            .con("esperado", esperado)
+            .diagnostico(Mensaje::nuevo(&txt::PLAN_DISTINTO).con("esperado", esperado)));
+    }
+    if plan.precondiciones > 0 {
+        let n = plan.precondiciones.to_string();
+        return Err(rechazo("precondicion")
+            .con("precondiciones", n.clone())
+            .diagnostico(Mensaje::nuevo(&txt::PRECONDICIONES).con("n", n)));
+    }
+    let huecos = plan
+        .hecho_a_mano
+        .as_ref()
+        .map_or(0, |t| t.huecos_bloqueantes);
+    if huecos > 0 {
+        let n = huecos.to_string();
+        return Err(rechazo("hueco-bloqueante")
+            .con("huecos-bloqueantes", n.clone())
+            .diagnostico(Mensaje::nuevo(&txt::HUECOS_BLOQUEANTES).con("n", n)));
+    }
+    Ok(())
+}
+
+/// Las acciones que explican un rechazo de [`validar`]: las precondiciones
+/// o los huecos que bloquean; ninguna con `plan-distinto`.
+pub(super) fn causas<'a>(plan: &'a Plan, rechazo: &Informe) -> Vec<&'a Accion> {
+    let es_causa = |a: &&Accion| match rechazo.valor("motivo") {
+        Some("precondicion") => a.clase == "precondicion",
+        Some("hueco-bloqueante") => a.decision == "hueco-bloqueante",
+        _ => false,
+    };
+    plan.acciones.iter().filter(es_causa).collect()
+}
+
+#[cfg(test)]
+#[allow(clippy::unwrap_used, clippy::expect_used)]
+mod tests {
+    use super::*;
+    use crate::migrar::adopcion::Totales;
+
+    fn plan(acciones: Vec<Accion>) -> Plan {
+        Plan {
+            acciones,
+            ..Plan::default()
+        }
+    }
+
+    /// El hash va antes que las precondiciones y estas antes que los
+    /// huecos; con todo en orden, `Ok`.
+    #[test]
+    fn orden_de_los_rechazos() {
+        let mut p = plan(vec![
+            Accion::nueva("tareas/02-en-curso/TASK-001", "precondicion", "bloquea")
+                .con("motivo", "tarea-a-medias"),
+            Accion::nueva("CLAUDE.md#x", "hecho-a-mano", "hueco-bloqueante"),
+        ]);
+        p.precondiciones = 1;
+        p.hecho_a_mano = Some(Totales {
+            huecos_bloqueantes: 1,
+            ..Totales::default()
+        });
+        let h = p.hash();
+        let e = validar(&p, &"0".repeat(64)).unwrap_err();
+        assert_eq!(e.resultado, Resultado::Rechazada);
+        assert_eq!(e.valor("motivo"), Some("plan-distinto"));
+        assert_eq!(e.valor("plan"), Some(h.as_str()));
+        assert!(causas(&p, &e).is_empty());
+
+        let e = validar(&p, &h).unwrap_err();
+        assert_eq!(e.valor("motivo"), Some("precondicion"));
+        assert_eq!(e.valor("precondiciones"), Some("1"));
+        let c = causas(&p, &e);
+        assert_eq!(c.len(), 1);
+        assert_eq!(c[0].clase, "precondicion");
+
+        p.precondiciones = 0;
+        let e = validar(&p, &h).unwrap_err();
+        assert_eq!(e.valor("motivo"), Some("hueco-bloqueante"));
+        assert_eq!(causas(&p, &e)[0].decision, "hueco-bloqueante");
+
+        p.hecho_a_mano = None;
+        assert!(validar(&p, &h).is_ok());
+    }
+}
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-187b/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-187b/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-187b/tarea.md                                    | 8 +++++++-
 3 files changed, 7 insertions(+), 1 deletion(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/actualizar_proyecto.rs"
````

````
crates/tc2/tests/actualizar_proyecto.rs | 206 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++-
 1 file changed, 205 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Modo` (crates/tc2/src/migrar.rs:566) ~ `Modo` (crates/tc2/src/hallazgos/ronda.rs:17), `Modo` (crates/tc2/src/instalacion.rs:13), `modo` (crates/tc2/src/instalacion.rs:289) y 2 mas
- `orden_plan` (crates/tc2/src/migrar.rs:717) ~ `orden_plan` (crates/tc2/src/plan/mod.rs:91)
- `validar` (crates/tc2/src/migrar/aplicar.rs:18) ~ `validar` (crates/tc2/src/config/validar.rs:14), `validar` (crates/tc2/src/hallazgos/mod.rs:952), `validar` (crates/tc2/src/hallazgos/orden.rs:284) y 1 mas
- `causas` (crates/tc2/src/migrar/aplicar.rs:51) ~ `causa` (crates/tc2/src/alta.rs:272), `causa` (crates/tc2/tests/identidades.rs:351)
- `plan` (crates/tc2/src/migrar/aplicar.rs:66) ~ `plan` (crates/tc2/src/desinstalar/maquina.rs:59), `plan` (crates/tc2/src/desinstalar/mod.rs:325), `plan` (crates/tc2/src/desinstalar/proyecto.rs:79) y 9 mas

