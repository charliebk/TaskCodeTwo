# Peticion de revision — TASK-212d (ronda 1)

- Tarea: TASK-212d — recuperación (parte d de TASK-212)
- Rama revisada: feature/task-212-actualizar-conserva-todo-y-demuestra-que
- Rama base: develop
- Commit revisado (HEAD): 90cba37b452baef9ec9b396b6a5645ef62132e50
- Fecha: 2026-12-18
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-212d (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-212d/tarea.md
- tareas/03-en-revision/TASK-212d/planificacion/
- crates/tc2/src/estado/transaccion.rs
- crates/tc2/src/i18n/catalogo/actualizar.rs
- crates/tc2/src/i18n/catalogo/estado.rs
- crates/tc2/src/migrar.rs
- crates/tc2/src/migrar/aplicar.rs
- crates/tc2/src/migrar/historia.rs
- crates/tc2/src/migrar/informe.rs
- crates/tc2/src/migrar/recuperar.rs
- crates/tc2/src/tarea/modelo.rs
- crates/tc2/tests/actualizar_proyecto.rs

## Commits a revisar (git log develop..HEAD)

````
90cba37b docs(TASK-212d): resultado y autorrevision
8f0659c4 refactor(TASK-212d): un solo plan_distinto para --plan, la reanudacion y la recuperacion
789f56f3 test(TASK-212d): recuperacion con git real, guarda de bytes y referencia
7fd72be4 feat(TASK-212d): actualizar --simular/--plan --desde recupera el legado de las tareas
21c2758a feat(TASK-212d): aborto estricto en la transaccion de estado (exacta)
55c3f923 refactor(TASK-212d): origen de --desde fuera del informe para compartirlo
7565649c feat(TASK-212d): Tarea::anadir_legado solo con las claves que faltan
5509e7a4 chore(TASK-212d): tarea en curso
c09caea6 merge(TASK-212d): develop en feature/task-212-actualizar-conserva-todo-y-demuestra-que para seguir con la parte
````

## Diff de tu dominio (10 fichero(s) de 12; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/estado/transaccion.rs b/crates/tc2/src/estado/transaccion.rs
index e1c81199..fc2f3ad2 100644
--- a/crates/tc2/src/estado/transaccion.rs
+++ b/crates/tc2/src/estado/transaccion.rs
@@ -154,6 +154,13 @@ pub struct Contexto<'a> {
     pub catalogo: Catalogo<'a>,
     /// Generador de `ROADMAP.md`, si lo hay.
     pub roadmap: Option<Roadmap<'a>>,
+    /// Con `Some(sha)`, aborto estricto (TASK-212d, decision de Carlos): la
+    /// operacion solo se escribe sobre `sha`. Si la rama de estado de un
+    /// intento no es ese commit (de entrada, o en el primer reintento tras un
+    /// push rechazado) sale `rechazada motivo=ref-cambiada` sin reintentar
+    /// mas, y su commit no lleva las pendientes de otras ordenes (se quedan
+    /// para la siguiente transaccion).
+    pub exacta: Option<String>,
 }
 
 impl<'a> Contexto<'a> {
@@ -171,6 +178,7 @@ impl<'a> Contexto<'a> {
             politica: Politica::default(),
             catalogo,
             roadmap,
+            exacta: None,
         }
     }
 }
@@ -356,12 +364,31 @@ fn intento(
         commit_de(git, principal, OP, &rama_local())?
     };
 
+    // Aborto estricto (TASK-212d): solo sobre el commit esperado. En un
+    // reintento la base ya es otra, asi que se para ahi.
+    if let Some(esperada) = &c.exacta
+        && base.as_deref() != Some(esperada.as_str())
+    {
+        let leida = base.as_deref().map_or_else(|| "-".to_owned(), corto);
+        return Ok(Intento::Hecho(
+            informe(Resultado::Rechazada, op)
+                .con("motivo", "ref-cambiada")
+                .con("esperada", corto(esperada))
+                .con("leida", leida.clone())
+                .diagnostico(
+                    Mensaje::nuevo(&txt::REF_CAMBIADA)
+                        .con("esperada", corto(esperada))
+                        .con("leida", leida),
+                ),
+        ));
+    }
     let mut vista = Vista::nueva(git, principal, base.clone())?;
     let mut anotaciones = Vec::new();
     let mut destinos = Vec::new();
     let firmado = op.sello() != Sello::Normal;
-    // Un commit firmado lleva solo lo que firma la persona (D4a).
-    if remoto && !firmado {
+    // Un commit firmado lleva solo lo que firma la persona (D4a); con aborto
+    // estricto, solo lo de la operacion (TASK-212d).
+    if remoto && !firmado && c.exacta.is_none() {
         for p in pendientes::listar(git, principal)? {
             let reconstruida = p.anotacion.as_deref().and_then(|a| (c.catalogo)(a));
             let Some(o) = reconstruida else {
diff --git a/crates/tc2/src/i18n/catalogo/actualizar.rs b/crates/tc2/src/i18n/catalogo/actualizar.rs
index 2a43ab1a..edb39230 100644
--- a/crates/tc2/src/i18n/catalogo/actualizar.rs
+++ b/crates/tc2/src/i18n/catalogo/actualizar.rs
@@ -39,8 +39,8 @@ crate::i18n::textos! {
         en: "this tc2 speaks protocol {protocolo} and {rango} is required; it was installed by {gestor}: motivo=protocolo-incompatible arreglo=\"update tc2 with {gestor}\"",
     }
     USO_ACTUALIZAR {
-        es: "uso: actualizar --simular [--inventario <fichero>] [--config <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; --config da los valores de la config de la 2.0 que la 0.16 no tiene) | actualizar --plan <hash> [--inventario <fichero>] [--config <fichero>] [--json] (aplica el plan si sigue siendo el de --simular y nada lo bloquea, y publica sus ramas para abrir el PR) | actualizar --deshacer [--json] (tras el merge del PR de la migracion, deja su revert en actualizar/deshacer y la rama de estado congelada, las publica sin forzar ni borrar nada y pide el PR del revert) | actualizar --informe --desde <sha> [--json] (sin escribir nada, compara por tarea, campo y fichero el commit <sha> de la 0.16 con lo que su migracion escribio en la rama de estado; sale con perdidos=0 o con cada perdido) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
-        en: "usage: actualizar --simular [--inventario <file>] [--config <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; --config gives the 2.0 config values that 0.16 lacks) | actualizar --plan <hash> [--inventario <file>] [--config <file>] [--json] (applies the plan if it is still the one from --simular and nothing blocks it, and publishes its branches to open the PR) | actualizar --deshacer [--json] (after the merge of the migration PR, leaves its revert on actualizar/deshacer and the state branch frozen, publishes both without forcing or deleting anything and asks for the revert PR) | actualizar --informe --desde <sha> [--json] (without writing anything, compares task by task, field by field and file by file the 0.16 commit <sha> with what its migration wrote on the state branch; ends with perdidos=0 or with each lost item) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
+        es: "uso: actualizar --simular [--inventario <fichero>] [--config <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; --config da los valores de la config de la 2.0 que la 0.16 no tiene) | actualizar --plan <hash> [--inventario <fichero>] [--config <fichero>] [--json] (aplica el plan si sigue siendo el de --simular y nada lo bloquea, y publica sus ramas para abrir el PR) | actualizar --deshacer [--json] (tras el merge del PR de la migracion, deja su revert en actualizar/deshacer y la rama de estado congelada, las publica sin forzar ni borrar nada y pide el PR del revert) | actualizar --informe --desde <sha> [--json] (sin escribir nada, compara por tarea, campo y fichero el commit <sha> de la 0.16 con lo que su migracion escribio en la rama de estado; sale con perdidos=0 o con cada perdido) | actualizar --simular --desde <sha> [--json] y actualizar --plan <hash> --desde <sha> [--json] (en un proyecto ya migrado desde <sha>, anade bajo legado: de cada tarea de la rama de estado las claves de la 0.16 que le faltan, sin tocar nada mas, en un commit sin forzar; si la rama de estado ya no es la simulada, para) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
+        en: "usage: actualizar --simular [--inventario <file>] [--config <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; --config gives the 2.0 config values that 0.16 lacks) | actualizar --plan <hash> [--inventario <file>] [--config <file>] [--json] (applies the plan if it is still the one from --simular and nothing blocks it, and publishes its branches to open the PR) | actualizar --deshacer [--json] (after the merge of the migration PR, leaves its revert on actualizar/deshacer and the state branch frozen, publishes both without forcing or deleting anything and asks for the revert PR) | actualizar --informe --desde <sha> [--json] (without writing anything, compares task by task, field by field and file by file the 0.16 commit <sha> with what its migration wrote on the state branch; ends with perdidos=0 or with each lost item) | actualizar --simular --desde <sha> [--json] and actualizar --plan <hash> --desde <sha> [--json] (in a project already migrated from <sha>, adds under legado: of each task on the state branch the 0.16 keys it lacks, touching nothing else, in one commit without forcing; if the state branch is no longer the simulated one, it stops) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
     }
     DESDE_NO_ES_COMMIT {
         es: "--desde {desde} no es un commit de este repo: da el de la 0.16 del que salio la migracion",
@@ -54,6 +54,22 @@ crate::i18n::textos! {
         es: "{rama} no tiene la migracion de {desde} (ningun commit con su trailer Migrado-desde): migra con actualizar --plan o da el commit del que salio",
         en: "{rama} does not have the migration of {desde} (no commit with its Migrado-desde trailer): migrate with actualizar --plan or give the commit it came from",
     }
+    RECUPERAR_SIN_TAREAS {
+        es: "{desde} no tiene tareas de la 0.16: no hay legado que recuperar; da el commit de la 0.16 del que salio la migracion",
+        en: "{desde} has no 0.16 tasks: there is no legacy to recover; give the 0.16 commit the migration came from",
+    }
+    RECUPERAR_NO_UTF8 {
+        es: "{tarea} de la rama de estado no es UTF-8: no se recupera nada; corrigela antes",
+        en: "{tarea} on the state branch is not UTF-8: nothing is recovered; fix it first",
+    }
+    RECUPERAR_ILEGIBLE {
+        es: "{tarea} de la rama de estado no se lee como tarea de formato 2: no se recupera nada; corrigela antes",
+        en: "{tarea} on the state branch cannot be read as a format 2 task: nothing is recovered; fix it first",
+    }
+    RECUPERAR_REESCRITURA {
+        es: "anadir el legado a {tarea} cambiaria algo fuera de legado: (o no se volveria a leer igual): no se recupera nada",
+        en: "adding the legacy to {tarea} would change something outside legado: (or it would not read back the same): nothing is recovered",
+    }
     INFORME_PERDIDOS {
         es: "la migracion no conserva {perdidos} datos del origen: los nombra perdido=",
         en: "the migration does not keep {perdidos} items of the source: perdido= names them",
diff --git a/crates/tc2/src/i18n/catalogo/estado.rs b/crates/tc2/src/i18n/catalogo/estado.rs
index 52181afc..9ace90a4 100644
--- a/crates/tc2/src/i18n/catalogo/estado.rs
+++ b/crates/tc2/src/i18n/catalogo/estado.rs
@@ -19,6 +19,10 @@ crate::i18n::textos! {
         es: "cerrojo: {error}",
         en: "lock: {error}",
     }
+    REF_CAMBIADA {
+        es: "la rama de estado ya no esta en {esperada}, la que se simulo (esta en {leida}): no se ha escrito nada ni se reintenta; vuelve a simular",
+        en: "the state branch is no longer at {esperada}, the simulated one (it is at {leida}): nothing was written and it is not retried; simulate again",
+    }
 
     // Montaje (`montaje.rs`).
     MONTADA_EN_OTRA_RUTA {
diff --git a/crates/tc2/src/migrar.rs b/crates/tc2/src/migrar.rs
index d383ffbd..40dec975 100644
--- a/crates/tc2/src/migrar.rs
+++ b/crates/tc2/src/migrar.rs
@@ -22,7 +22,9 @@
 //! ella). El legado de ficheros (TASK-212b) da una accion por fichero que
 //! va a `legado/` de la rama de estado, con su `blob=` o su `hash=`. El
 //! informe de `--informe --desde <sha>` (TASK-212c), que compara el origen
-//! con lo escrito sin escribir nada, esta en [`informe`].
+//! con lo escrito sin escribir nada, esta en [`informe`]. La recuperacion del
+//! legado de las tareas de un proyecto ya migrado (`--simular --desde <sha>`
+//! y `--plan <hash> --desde <sha>`, TASK-212d) esta en [`recuperar`].
 //!
 //! La orden la despacha `actualizar` sin `--cli` (`--cli` es la
 //! autoactualizacion de F2-12, [`crate::actualizar_cli`]).
@@ -36,6 +38,7 @@ pub mod historia;
 mod informe;
 pub mod legado;
 mod marcador;
+mod recuperar;
 
 use std::collections::{BTreeMap, BTreeSet};
 use std::path::{Path, PathBuf};
@@ -313,6 +316,42 @@ pub(crate) fn tareas_016(vista: &Vista<'_>) -> Result<Vec<Tarea016>, Informe> {
     Ok(tareas)
 }
 
+/// El origen de `--desde <sha>`: el commit de la 0.16 del que salio una
+/// migracion, leido de sus bytes. Lo comparten el informe (TASK-212c) y la
+/// recuperacion del legado (TASK-212d).
+pub(crate) struct Origen {
+    pub principal: PathBuf,
+    /// `desde` resuelto a su SHA.
+    pub base: String,
+    /// Sus tareas de la 0.16 ([`tareas_016`]).
+    pub tareas: Vec<Tarea016>,
+    /// Su `.taskcode/config.yml`, si lo tiene.
+    pub texto_config: Option<String>,
+}
+
+/// [`Origen`] de `desde` en el repo de `dir`; si `desde` no es un commit,
+/// `rechazada motivo=desde`. Solo lee. Que el origen sirva (tareas, config,
+/// migracion) lo decide quien lo pide.
+pub(crate) fn origen(g: &Git, dir: &Path, desde: &str) -> Result<Origen, Informe> {
+    let principal = git::localizar_principal(g, dir).map_err(|i| i.renombrado(NOMBRE))?;
+    let Some(base) = git::commit_de(g, &principal, NOMBRE, desde)? else {
+        return Err(historia::rechazada(
+            "desde",
+            crate::i18n::Mensaje::nuevo(&txt::DESDE_NO_ES_COMMIT).con("desde", desde),
+        ));
+    };
+    let vista =
+        Vista::nueva(g, &principal, Some(base.clone())).map_err(|i| i.renombrado(NOMBRE))?;
+    let tareas = tareas_016(&vista)?;
+    let texto_config = texto_config(&vista)?;
+    Ok(Origen {
+        principal,
+        base,
+        tareas,
+        texto_config,
+    })
+}
+
 /// Los movimientos de las tareas de la vista: una accion por tarea, en
 /// orden de carpeta e ID. Devuelve tambien las precondiciones (tareas a
 /// medias) y los totales.
@@ -856,8 +895,9 @@ fn es_hash(h: &str) -> bool {
 /// cuatro), y `--inventario <ruta>`, `--config <ruta>` y `--desde <sha>`, en
 /// cualquier orden y cada una una vez (sin `--json`). `--deshacer` va solo:
 /// no planifica, asi que `--inventario` y `--config` no le dicen nada
-/// (TASK-200). `--informe` exige `--desde` y tampoco planifica; `--desde`
-/// solo va con `--informe` (TASK-212c).
+/// (TASK-200). `--informe` exige `--desde` y tampoco planifica (TASK-212c).
+/// `--desde` con `--simular` o `--plan` es la recuperacion del legado
+/// (TASK-212d), sin `--inventario` ni `--config`; con `--deshacer`, nunca.
 fn leer_opciones(args: &[String]) -> Result<Opciones, Informe> {
     let uso = || {
         Informe::nuevo(NOMBRE, Resultado::Uso)
@@ -913,10 +953,11 @@ fn leer_opciones(args: &[String]) -> Result<Opciones, Informe> {
     let planifica = o.inventario.is_some() || o.config.is_some();
     match o.modo {
         None => Err(uso()),
-        Some(Modo::Deshacer) if planifica => Err(uso()),
+        Some(Modo::Deshacer) if planifica || o.desde.is_some() => Err(uso()),
         Some(Modo::Informe) if planifica || o.desde.is_none() => Err(uso()),
-        Some(Modo::Informe) => Ok(o),
-        Some(_) if o.desde.is_some() => Err(uso()),
+        // `--simular`/`--plan` con `--desde` es la recuperacion del legado
+        // (TASK-212d): no planifica la migracion.
+        Some(_) if o.desde.is_some() && planifica => Err(uso()),
         Some(_) => Ok(o),
     }
 }
@@ -942,9 +983,20 @@ pub fn orden(args: &[String], g: &Git, dir: &Path, json: bool, idioma: Idioma) -
     if matches!(o.modo, Some(Modo::Deshacer)) {
         return deshacer::orden(g, dir).salida_en(json, idioma);
     }
-    // Solo lee: ni `preparar_aplicacion` (cerrojo, marcador) ni `planificar`.
-    if let (Some(Modo::Informe), Some(desde)) = (&o.modo, &o.desde) {
-        return informe::orden(g, dir, desde).salida_en(json, idioma);
+    // Ni `preparar_aplicacion` (cerrojo, marcador) ni `planificar`: el
+    // informe solo lee y la recuperacion escribe por la transaccion, que es
+    // la unica que toma el cerrojo (TASK-212d).
+    match (&o.modo, &o.desde) {
+        (Some(Modo::Informe), Some(desde)) => {
+            return informe::orden(g, dir, desde).salida_en(json, idioma);
+        }
+        (Some(Modo::Simular), Some(desde)) => {
+            return recuperar::orden(g, dir, desde, None, json, idioma);
+        }
+        (Some(Modo::Plan(h)), Some(desde)) => {
+            return recuperar::orden(g, dir, desde, Some(h), json, idioma);
+        }
+        _ => {}
     }
     let (modo, plan, aplicacion) = match planificar_orden(g, dir, o) {
         Ok(r) => r,
@@ -1151,16 +1203,7 @@ fn orden_plan(
             .and_then(|()| con_remoto(g, &a.principal))
             .and_then(|()| match &a.reanudable {
                 None => aplicar::ejecutar(g, &a.principal, &a.comun, &a.cerrojo, plan),
-                Some((m, _)) if m.plan != esperado => {
-                    Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
-                        .con("motivo", "plan-distinto")
-                        .con("plan", m.plan.as_str())
-                        .con("esperado", esperado)
-                        .diagnostico(
-                            crate::i18n::Mensaje::nuevo(&txt::PLAN_DISTINTO)
-                                .con("esperado", esperado),
-                        ))
-                }
+                Some((m, _)) if m.plan != esperado => Err(plan_distinto(&m.plan, esperado)),
                 Some((m, h)) => aplicar::reanudar(g, &a.principal, &a.comun, &a.cerrojo, m, h),
             });
         match aplicado {
@@ -1172,6 +1215,17 @@ fn orden_plan(
     con_acciones(&causas, fin.salida_en(json, idioma), json)
 }
 
+/// `rechazada motivo=plan-distinto plan=<plan> esperado=<esperado>`: el plan
+/// recalculado (`plan`) ya no es el de `--simular` (`esperado`). El de
+/// `--plan` (al validar y al reanudar) y el de la recuperacion (TASK-212d).
+fn plan_distinto(plan: &str, esperado: &str) -> Informe {
+    Informe::nuevo(NOMBRE, Resultado::Rechazada)
+        .con("motivo", "plan-distinto")
+        .con("plan", plan)
+        .con("esperado", esperado)
+        .diagnostico(crate::i18n::Mensaje::nuevo(&txt::PLAN_DISTINTO).con("esperado", esperado))
+}
+
 /// `rechazada motivo=sin-remoto` si el clon no tiene `origin` (sin hablar
 /// con el remoto): la migracion publica sus ramas.
 fn con_remoto(g: &Git, principal: &Path) -> Result<(), Informe> {
@@ -1235,7 +1289,9 @@ mod tests {
     /// C1 de TASK-200a: `--deshacer` va solo; con `--plan`, `--simular`,
     /// `--config`, `--inventario` o repetido, `uso`. C1 de TASK-212c:
     /// `--informe` va con `--desde <sha>` y nada mas que planifique o sea
-    /// otro modo; `--desde` sin `--informe`, sin valor o repetido, `uso`.
+    /// otro modo; `--desde` sin valor o repetido, `uso`. C1 de TASK-212d:
+    /// `--desde` va tambien con `--simular` y `--plan` (la recuperacion),
+    /// pero no con `--config`, `--inventario` ni `--deshacer`.
     #[test]
     fn deshacer_excluyente() {
         let args = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
@@ -1256,6 +1312,29 @@ mod tests {
                 "{buenas:?}"
             );
         }
+        // C1 de TASK-212d: `--desde` con `--simular` o `--plan` (en
+        // cualquier orden) es la recuperacion del legado.
+        let recuperacion = |a: &[&str]| match leer_opciones(&args(a)) {
+            Ok(Opciones {
+                modo: Some(Modo::Simular),
+                desde: Some(d),
+                ..
+            }) => Some(("simular".to_owned(), d)),
+            Ok(Opciones {
+                modo: Some(Modo::Plan(h)),
+                desde: Some(d),
+                ..
+            }) => Some((h, d)),
+            _ => None,
+        };
+        assert_eq!(
+            recuperacion(&["--simular", "--desde", "abc1234"]),
+            Some(("simular".to_owned(), "abc1234".to_owned()))
+        );
+        assert_eq!(
+            recuperacion(&["--desde", "abc1234", "--plan", hash.as_str()]),
+            Some((hash.clone(), "abc1234".to_owned()))
+        );
         for malas in [
             vec!["--informe"],
             vec!["--informe", "--desde"],
@@ -1269,9 +1348,19 @@ mod tests {
             vec!["--informe", "--desde", "a", "--config", "c.yml"],
             vec!["--informe", "--desde", "a", "--inventario", "i.yml"],
             vec!["--informe", "--informe", "--desde", "a"],
-            vec!["--simular", "--desde", "a"],
-            vec!["--plan", hash.as_str(), "--desde", "a"],
             vec!["--deshacer", "--desde", "a"],
+            vec!["--desde", "a", "--deshacer"],
+            // C1 de TASK-212d: la recuperacion no planifica la migracion.
+            vec!["--simular", "--desde", "a", "--config", "c.yml"],
+            vec![
+                "--plan",
+                hash.as_str(),
+                "--desde",
+                "a",
+                "--inventario",
+                "i.yml",
+            ],
+            vec!["--simular", "--desde", "a", "--desde", "b"],
         ] {
             let i = leer_opciones(&args(&malas)).err();
             assert_eq!(
diff --git a/crates/tc2/src/migrar/aplicar.rs b/crates/tc2/src/migrar/aplicar.rs
index 807727f6..00753083 100644
--- a/crates/tc2/src/migrar/aplicar.rs
+++ b/crates/tc2/src/migrar/aplicar.rs
@@ -40,9 +40,7 @@ pub(super) fn validar(plan: &Plan, esperado: &str) -> Result<(), Informe> {
             .con("plan", hash.clone())
     };
     if hash != esperado {
-        return Err(rechazo("plan-distinto")
-            .con("esperado", esperado)
-            .diagnostico(Mensaje::nuevo(&txt::PLAN_DISTINTO).con("esperado", esperado)));
+        return Err(super::plan_distinto(&hash, esperado));
     }
     if plan.precondiciones > 0 {
         let n = plan.precondiciones.to_string();
diff --git a/crates/tc2/src/migrar/historia.rs b/crates/tc2/src/migrar/historia.rs
index b3383b6d..d5c9ae4c 100644
--- a/crates/tc2/src/migrar/historia.rs
+++ b/crates/tc2/src/migrar/historia.rs
@@ -316,7 +316,7 @@ pub fn construir(
             Cambio::nuevo(".gitignore", con_tareas_ignoradas(&gitignore)),
             Cambio::nuevo(crate::config::RUTA, config_2),
         ],
-        "taskcodetwo: proyecto en formato 2\n",
+        &format!("{ASUNTO_RAMA_FORMATO_2}\n"),
     )?;
     Ok(Historia {
         split,
@@ -330,6 +330,10 @@ pub fn construir(
 /// `--informe` detras del aplanado (TASK-212c).
 pub(super) const ASUNTO_FORMATO_2: &str = "taskcodetwo: tareas en formato 2";
 
+/// El asunto del commit de la rama de formato 2, cuyo padre es la base de
+/// la migracion: por el valida la recuperacion su `--desde` (TASK-212d).
+pub(super) const ASUNTO_RAMA_FORMATO_2: &str = "taskcodetwo: proyecto en formato 2";
+
 /// El trailer del aplanado, que dice de que commit sale la migracion.
 pub(super) fn trailer(base: &str) -> String {
     format!("Migrado-desde: {base}")
diff --git a/crates/tc2/src/migrar/informe.rs b/crates/tc2/src/migrar/informe.rs
index be0d5620..8afd52ea 100644
--- a/crates/tc2/src/migrar/informe.rs
+++ b/crates/tc2/src/migrar/informe.rs
@@ -28,7 +28,6 @@ use serde_json::Value;
 use super::historia::rechazada;
 use super::{CONFIG, NOMBRE, formato2, historia, legado};
 use crate::contrato::{Informe, Resultado};
-use crate::estado::Vista;
 use crate::git::estado::{self as ge, Entrada};
 use crate::git::{self, Git, Subcomando};
 use crate::i18n::Mensaje;
@@ -184,7 +183,9 @@ pub(super) fn ficheros(origen: &[Entrada], destino: &[Entrada]) -> (usize, Vec<S
 /// trailer de `base` ([`historia::trailer`]) con el asunto de
 /// [`historia::ASUNTO_FORMATO_2`], o el propio aplanado si la migracion no
 /// escribio ese commit. No mira la punta: lo de despues no es la migracion.
-fn migracion(g: &Git, principal: &Path, base: &str) -> Result<String, Informe> {
+/// Sin el, `rechazada motivo=sin-migracion`: `base` no es la base de ninguna
+/// migracion (la recuperacion lo exige antes de escribir, TASK-212d).
+pub(super) fn migracion(g: &Git, principal: &Path, base: &str) -> Result<String, Informe> {
     let rama = crate::huella::RAMA_ESTADO;
     let trailer = historia::trailer(base);
     for r in [
@@ -266,17 +267,12 @@ pub(super) fn orden(g: &Git, dir: &Path, desde: &str) -> Informe {
 }
 
 fn evaluar(g: &Git, dir: &Path, desde: &str) -> Result<Informe, Informe> {
-    let principal = git::localizar_principal(g, dir).map_err(|i| i.renombrado(NOMBRE))?;
-    let Some(base) = git::commit_de(g, &principal, NOMBRE, desde)? else {
-        return Err(rechazada(
-            "desde",
-            Mensaje::nuevo(&txt::DESDE_NO_ES_COMMIT).con("desde", desde),
-        ));
-    };
-    let vista =
-        Vista::nueva(g, &principal, Some(base.clone())).map_err(|i| i.renombrado(NOMBRE))?;
-    let tareas = super::tareas_016(&vista)?;
-    let texto_config = super::texto_config(&vista)?;
+    let super::Origen {
+        principal,
+        base,
+        tareas,
+        texto_config,
+    } = super::origen(g, dir, desde)?;
     if tareas.is_empty() && texto_config.is_none() {
         return Err(rechazada(
             "sin-origen",
diff --git a/crates/tc2/src/migrar/recuperar.rs b/crates/tc2/src/migrar/recuperar.rs
new file mode 100644
index 00000000..a8de1e44
--- /dev/null
+++ b/crates/tc2/src/migrar/recuperar.rs
@@ -0,0 +1,503 @@
+//! `tc2 actualizar --simular --desde <sha>` y `--plan <hash> --desde <sha>`
+//! (TASK-212d; ADR F1-12, adenda TASK-211): en un proyecto ya migrado desde
+//! `<sha>`, anade bajo `legado:` de cada tarea de la rama de estado las
+//! claves de la 0.16 que le faltan.
+//!
+//! - El origen sale de los bytes de `<sha>` ([`super::origen`]) y lo que va
+//!   al legado, de [`legado::de_v1`], el mismo camino que la migracion. Antes
+//!   de leer la rama de estado se para con motivo si `<sha>` no tiene tareas
+//!   de la 0.16 (`sin-origen`) o no es la base de una migracion
+//!   (`sin-migracion`): ni su trailer `Migrado-desde` en la rama de estado ni
+//!   el commit de la rama de formato 2 con `<sha>` de padre.
+//! - Fusion ([`por_anadir`]): solo las claves que faltan
+//!   ([`crate::tarea::Tarea::anadir_legado`]); las que ya estan no se tocan.
+//!   Cada tarea reescrita se vuelve a leer y se compara con la leida: fuera
+//!   del bloque `legado:` tiene que ser igual byte a byte (frontmatter y
+//!   cuerpo) y su `legado:` el de antes con las anadidas detras; si no, o si
+//!   el blob no es UTF-8, para sin escribir nada.
+//! - El hash de la recuperacion lleva `<sha>`, la punta de la rama de estado
+//!   leida y cada tarea anadida con sus claves y el hash del texto nuevo.
+//!   `--simular` hace `fetch` de la rama de estado (la lectura fresca de
+//!   [`crate::estado::leer_fresco`]); `--plan` lee lo ultimo traido y exige
+//!   el mismo hash.
+//! - `--plan` escribe por [`crate::estado::transaccion`] con aborto estricto
+//!   (`exacta`, decision de Carlos): un commit en `taskcodetwo/tareas` sobre
+//!   la punta simulada, sin `--force`, sin pendientes de otras ordenes y sin
+//!   `ROADMAP.md`; si la rama ya no esta ahi, `rechazada motivo=ref-cambiada`
+//!   sin reintentar. El cerrojo lo toma solo la transaccion; el marcador de
+//!   la migracion no se lee ni se toca.
+
+use std::collections::BTreeMap;
+use std::path::Path;
+
+use super::{Accion, NOMBRE, Tarea016, con_acciones, historia, informe, legado};
+use crate::Salida;
+use crate::contrato::{Informe, Resultado};
+use crate::estado::{self, Cambio, Contexto, Estado, Fallo, Operacion};
+use crate::git::{self, Git, Subcomando};
+use crate::i18n::catalogo::actualizar as txt;
+use crate::i18n::{Idioma, Mensaje};
+use crate::tarea::{Documento, LEGADO};
+
+/// Nombre de la operacion en la rama de estado (commit y anotacion).
+const OPERACION: &str = "recuperar-legado";
+
+/// Clase de las lineas `accion` de la recuperacion.
+const CLASE: &str = "legado-tarea";
+
+/// Una tarea de la rama de estado a la que se le anade legado.
+#[derive(Debug, Clone, PartialEq, Eq)]
+struct Recuperada {
+    /// `TASK-NNN/tarea.md`.
+    ruta: String,
+    /// Las claves anadidas, en su orden.
+    claves: Vec<String>,
+    /// El `tarea.md` con ellas.
+    texto: String,
+}
+
+/// La recuperacion calculada sobre la punta `punta` de la rama de estado.
+#[derive(Debug, Clone, PartialEq, Eq)]
+struct Recuperacion {
+    base: String,
+    punta: String,
+    tareas: Vec<Recuperada>,
+    /// Las tareas del origen con legado que no estan en la rama de estado
+    /// (`ruta`, claves): se dicen, no se crean.
+    ausentes: Vec<(String, Vec<String>)>,
+}
+
+impl Recuperacion {
+    /// Una linea por tarea: `anadir` con sus claves y el hash del texto
+    /// nuevo, o `ausente`.
+    fn acciones(&self) -> Vec<Accion> {
+        let mut v: Vec<Accion> = self
+            .tareas
+            .iter()
+            .map(|r| {
+                Accion::nueva(r.ruta.clone(), CLASE, "anadir")
+                    .con("claves", r.claves.join(","))
+                    .con("hash", distribucion::sha256::hex(r.texto.as_bytes()))
+            })
+            .collect();
+        v.extend(self.ausentes.iter().map(|(ruta, claves)| {
+            Accion::nueva(ruta.clone(), CLASE, "ausente").con("claves", claves.join(","))
+        }));
+        v
+    }
+
+    fn claves(&self) -> usize {
+        self.tareas.iter().map(|r| r.claves.len()).sum()
+    }
+
+    /// sha256 de `<sha>`, la punta y las lineas JSON de las acciones: si la
+    /// rama de estado se mueve entre `--simular` y `--plan`, cambia.
+    fn hash(&self) -> String {
+        let mut lineas = vec![
+            format!("desde={}", self.base),
+            format!("estado={}", self.punta),
+        ];
+        lineas.extend(self.acciones().iter().map(|a| a.escribir(true)));
+        distribucion::sha256::hex(lineas.join("\n").as_bytes())
+    }
+
+    fn cambios(&self) -> Vec<Cambio> {
+        self.tareas
+            .iter()
+            .map(|r| Cambio::nuevo(r.ruta.clone(), r.texto.clone()))
+            .collect()
+    }
+}
+
+/// Lo que va al legado de cada tarea de la 0.16 de `tareas` que se lee, por
+/// su ID ([`legado::de_v1`], el estado de su carpeta). Las que no se leen no
+/// se migraron (la migracion las bloquea): no tienen legado.
+fn al_legado(tareas: &[Tarea016]) -> BTreeMap<String, Vec<(String, String)>> {
+    tareas
+        .iter()
+        .filter_map(|t| match crate::tarea::leer(t.texto.as_deref()?) {
+            Ok(Documento::Formato1(v1, _)) => Some((t.id.clone(), legado::de_v1(&v1, t.estado))),
+            _ => None,
+        })
+        .filter(|(_, e)| !e.is_empty())
+        .collect()
+}
+
+/// `texto` sin las lineas del bloque `legado:` de su frontmatter (la clave y
+/// sus lineas de continuacion, la misma regla que
+/// [`crate::tarea::yaml::partir`]); todo lo demas, byte a byte.
+fn sin_legado(texto: &str) -> String {
+    let mut s = String::with_capacity(texto.len());
+    let mut lineas = texto.split_inclusive('\n');
+    if let Some(primera) = lineas.next() {
+        s.push_str(primera);
+    }
+    let (mut dentro, mut saltando) = (true, false);
+    let cabecera = format!("{LEGADO}:");
+    for l in lineas {
+        let linea = l.trim_end_matches('\n').trim_end_matches('\r');
+        if dentro && linea.trim_end() == "---" {
+            dentro = false;
+        }
+        if dentro {
+            let sigue = linea.is_empty() || linea.starts_with([' ', '\t', '#']);
+            saltando = if linea.starts_with(&cabecera) {
+                true
+            } else {
+                saltando && sigue
+            };
+            if saltando {
+                continue;
+            }
+        }
+        s.push_str(l);
+    }
+    s
+}
+
+/// La relectura antes del commit: `nuevo` se lee como formato 2 con el
+/// `legado:` de `antes` (`previo`) y las entradas `anadidas` detras, y fuera
+/// de ese bloque es `antes` byte a byte.
+fn intacta(
+    antes: &str,
+    nuevo: &str,
+    previo: &[(String, String)],
+    anadidas: &[(String, String)],
+) -> bool {
+    let esperado: Vec<(String, String)> = previo.iter().chain(anadidas).cloned().collect();
+    let relectura = matches!(
+        crate::tarea::leer(nuevo),
+        Ok(Documento::Formato2(t, _)) if t.legado() == esperado.as_slice()
+    );
+    relectura && sin_legado(antes) == sin_legado(nuevo)
+}
+
+/// Rechazo de la tarea `ruta` con `motivo` y el diagnostico `texto`.
+fn de_tarea(motivo: &str, texto: &'static crate::i18n::Texto, ruta: &str) -> Fallo {
+    Fallo::rechazada(motivo, Mensaje::nuevo(texto).con("tarea", ruta))
+}
+
+/// La recuperacion de `origen` (las entradas de legado por ID) sobre
+/// `estado`, la rama de estado en `punta`. Para (sin escribir nada) ante una
+/// tarea que no es UTF-8 (`no-utf8`), que no se lee como formato 2
+/// (`ilegible`) o que cambiaria fuera de `legado:` (`reescritura`).
+fn por_anadir(
+    base: &str,
+    punta: &str,
+    origen: &BTreeMap<String, Vec<(String, String)>>,
+    estado: &dyn Estado,
+) -> Result<Recuperacion, Fallo> {
+    let rutas: Vec<String> = origen.keys().map(|id| format!("{id}/tarea.md")).collect();
+    let textos = estado.leer_varios(&rutas)?;
+    let mut r = Recuperacion {
+        base: base.to_owned(),
+        punta: punta.to_owned(),
+        tareas: Vec::new(),
+        ausentes: Vec::new(),
+    };
+    for ((ruta, entradas), texto) in rutas.into_iter().zip(origen.values()).zip(textos) {
+        let Some(texto) = texto else {
+            let claves = entradas.iter().map(|(k, _)| k.clone()).collect();
+            r.ausentes.push((ruta, claves));
+            continue;
+        };
+        // La lectura de git pasa los bytes que no son UTF-8 a U+FFFD.
+        if texto.contains('\u{FFFD}') {
+            return Err(de_tarea("no-utf8", &txt::RECUPERAR_NO_UTF8, &ruta));
+        }
+        let Ok(Documento::Formato2(mut t, cuerpo)) = crate::tarea::leer(&texto) else {
+            return Err(de_tarea("ilegible", &txt::RECUPERAR_ILEGIBLE, &ruta));
+        };
+        let previo = t.legado().to_vec();
+        let claves = t.anadir_legado(entradas);
+        if claves.is_empty() {
+            continue;
+        }
+        let anadidas: Vec<(String, String)> = t.legado()[previo.len()..].to_vec();
+        let nuevo = t.escribir(&cuerpo);
+        if !intacta(&texto, &nuevo, &previo, &anadidas) {
+            return Err(de_tarea("reescritura", &txt::RECUPERAR_REESCRITURA, &ruta));
+        }
+        r.tareas.push(Recuperada {
+            ruta,
+            claves,
+            texto: nuevo,
+        });
+    }
+    Ok(r)
+}
+
+/// La recuperacion como operacion de la rama de estado: se re-ejecuta sobre
+/// lo que recibe y solo procede si da el hash esperado (`plan-distinto` si
+/// no). La transaccion la escribe solo sobre `punta` (`exacta`).
+struct RecuperarLegado {
+    base: String,
+    punta: String,
+    origen: BTreeMap<String, Vec<(String, String)>>,
+    hash: String,
+}
+
+impl Operacion for RecuperarLegado {
+    fn nombre(&self) -> &str {
+        OPERACION
+    }
+
+    fn anotacion(&self) -> String {
+        format!("{OPERACION}|{}|{}", self.base, self.hash)
+    }
+
+    fn exige_red(&self) -> bool {
+        // Sin red no queda pendiente: se re-ejecutaria sobre otra punta.
+        true
+    }
+
+    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
+        let r = por_anadir(&self.base, &self.punta, &self.origen, estado)?;
+        if r.hash() != self.hash {
+            return Err(Fallo::rechazada(
+                "plan-distinto",
+                Mensaje::nuevo(&txt::PLAN_DISTINTO).con("esperado", self.hash.as_str()),
+            ));
+        }
+        Ok(r.cambios())
+    }
+}
+
+/// Si `base` es la base de una migracion: el trailer `Migrado-desde` de
+/// `base` en la rama de estado ([`informe::migracion`]) o, si no, un commit
+/// de la rama de formato 2 ([`historia::ASUNTO_RAMA_FORMATO_2`]) con `base`
+/// de primer padre. Si no, el `rechazada motivo=sin-migracion` del informe.
+fn es_base(g: &Git, principal: &Path, base: &str) -> Result<(), Informe> {
+    let Err(sin) = informe::migracion(g, principal, base) else {
+        return Ok(());
+    };
+    let commits = git::exigir(
+        g,
+        principal,
+        NOMBRE,
+        Subcomando::Log,
+        &[
+            "--all",
+            "--format=%P%x09%s",
+            "--fixed-strings",
+            &format!("--grep={}", historia::ASUNTO_RAMA_FORMATO_2),
+        ],
+    )?;
+    let hija = commits.lines().any(|l| {
+        l.split_once('\t').is_some_and(|(padres, asunto)| {
+            asunto == historia::ASUNTO_RAMA_FORMATO_2 && padres.split(' ').next() == Some(base)
+        })
+    });
+    if hija { Ok(()) } else { Err(sin) }
+}
+
+/// La orden: con `esperado` `None`, `--simular --desde <desde>`; con el
+/// hash, `--plan <hash> --desde <desde>`.
+pub(super) fn orden(
+    g: &Git,
+    dir: &Path,
+    desde: &str,
+    esperado: Option<&str>,
+    json: bool,
+    idioma: Idioma,
+) -> Salida {
+    match evaluar(g, dir, desde, esperado) {
+        Ok((r, fin)) => {
+            let acciones = r.acciones();
+            con_acciones(
+                &acciones.iter().collect::<Vec<_>>(),
+                fin.salida_en(json, idioma),
+                json,
+            )
+        }
+        Err(i) => i.salida_en(json, idioma),
+    }
+}
+
+fn evaluar(
+    g: &Git,
+    dir: &Path,
+    desde: &str,
+    esperado: Option<&str>,
+) -> Result<(Recuperacion, Informe), Informe> {
+    let o = super::origen(g, dir, desde)?;
+    if o.tareas.is_empty() {
+        return Err(historia::rechazada(
+            "sin-origen",
+            Mensaje::nuevo(&txt::RECUPERAR_SIN_TAREAS).con("desde", o.base.as_str()),
+        ));
+    }
+    es_base(g, &o.principal, &o.base)?;
+    let origen = al_legado(&o.tareas);
+    let vista = match esperado {
+        None => estado::leer_fresco(g, &o.principal, crate::fecha::ahora()).map(|(v, _)| v),
+        Some(_) => estado::leer(g, &o.principal),
+    }
+    .map_err(|i| i.renombrado(NOMBRE))?;
+    let punta = vista.commit().unwrap_or_default().to_owned();
+    let r = por_anadir(&o.base, &punta, &origen, &vista).map_err(|f| f.informe(NOMBRE))?;
+    let hash = r.hash();
+    let fin = |resultado: Resultado| {
+        Informe::nuevo(NOMBRE, resultado)
+            .con("recuperacion", "si")
+            .con("desde", o.base.as_str())
+            .con("estado", punta.as_str())
+            .con("recuperadas", r.tareas.len().to_string())
+            .con("claves-anadidas", r.claves().to_string())
+            .con("ausentes", r.ausentes.len().to_string())
+    };
+    let sin_nada = if r.claves() == 0 {
+        Resultado::SinCambios
+    } else {
+        Resultado::Ok
+    };
+    let Some(esperado) = esperado else {
+        let i = fin(sin_nada).con("simulado", "si").con("plan", hash);
+        return Ok((r, i));
+    };
+    if esperado != hash {
+        return Err(super::plan_distinto(&hash, esperado));
+    }
+    if r.claves() == 0 {
+        let i = fin(sin_nada).con("plan", hash);
+        return Ok((r, i));
+    }
+    let op = RecuperarLegado {
+        base: o.base.clone(),
+        punta: punta.clone(),
+        origen,
+        hash: hash.clone(),
+    };
+    let ninguna = |_: &str| -> Option<Box<dyn Operacion>> { None };
+    let mut c = Contexto::nuevo(g, &o.principal, &ninguna, None);
+    c.exacta = Some(punta.clone());
+    let i = estado::como_orden(estado::transaccion(&c, &op), NOMBRE, "recuperacion", "si");
+    if i.resultado != Resultado::Ok {
+        return Err(i.con("desde", o.base.as_str()));
+    }
+    let i = i
+        .con("desde", o.base.as_str())
+        .con("recuperadas", r.tareas.len().to_string())
+        .con("claves-anadidas", r.claves().to_string())
+        .con("plan", hash);
+    Ok((r, i))
+}
+
+#[cfg(test)]
+#[allow(clippy::unwrap_used, clippy::panic)]
+mod tests {
+    use super::*;
+
+    /// La relectura antes del commit: fuera de `legado:`, byte a byte; un
+    /// cambio en otra clave, en el cuerpo o en los finales de linea del
+    /// frontmatter no pasa; el bloque `legado:` y sus lineas de continuacion
+    /// si se quitan.
+    #[test]
+    fn sin_legado_quita_solo_el_bloque() {
+        let con = "---\r\nid: x\r\nlegado:\r\n  a: 1\r\n\r\n  # nota\r\n  b: |\r\n    t\r\nz: 2\r\n---\r\nlegado: no es frontmatter\r\n";
+        assert_eq!(
+            sin_legado(con),
+            "---\r\nid: x\r\nz: 2\r\n---\r\nlegado: no es frontmatter\r\n"
+        );
+        assert_eq!(sin_legado("---\nid: x\n---\n"), "---\nid: x\n---\n");
+    }
+
+    /// La relectura mira tambien el `legado:` escrito: el de antes y las
+    /// anadidas detras, en ese orden; otro orden u otro valor no pasa aunque
+    /// lo de fuera sea igual.
+    #[test]
+    fn intacta_relee_el_legado() {
+        use crate::tarea::{Cuerpo, Tarea};
+        let md = Tarea::nueva("TASK-001", "Uno", "2026-12-18").escribir(&Cuerpo::plantilla());
+        let con = |bloque: &str| {
+            md.replacen(
+                "dependencias: []\n",
+                &format!("dependencias: []\n{bloque}"),
+                1,
+            )
+        };
+        let antes = con("legado:\n  a: 1\n");
+        let e = |k: &str, v: &str| (k.to_owned(), format!("{k}: {v}\n"));
+        let (previo, anadidas) = ([e("a", "1")], [e("b", "2")]);
+        assert!(intacta(
+            &antes,
+            &con("legado:\n  a: 1\n  b: 2\n"),
+            &previo,
+            &anadidas
+        ));
+        for malo in [
+            "legado:\n  b: 2\n  a: 1\n",
+            "legado:\n  a: 3\n  b: 2\n",
+            "legado:\n  a: 1\n",
+        ] {
+            assert!(!intacta(&antes, &con(malo), &previo, &anadidas), "{malo}");
+        }
+    }
+
+    /// C1 de TASK-212d, guarda antes del commit: una tarea que al
+    /// reescribirse cambiaria fuera de `legado:` (un comentario o `\r\n` en
+    /// el frontmatter, que `escribir` no conserva) para con `reescritura`;
+    /// un blob que no es UTF-8, con `no-utf8`; una que no es de formato 2,
+    /// con `ilegible`. La que no esta sale `ausente` y la que ya lo tiene
+    /// todo no sale.
+    #[test]
+    fn por_anadir_para_antes_de_escribir() {
+        use crate::estado::prueba::estado;
+        use crate::tarea::{Cuerpo, Tarea};
+        let md = Tarea::nueva("TASK-001", "Uno", "2026-12-18").escribir(&Cuerpo::plantilla());
+        let entradas = vec![(
+            "revision_codex".to_owned(),
+            "revision_codex: false\n".to_owned(),
+        )];
+        let origen: BTreeMap<String, Vec<(String, String)>> = ["TASK-001", "TASK-002"]
+            .into_iter()
+            .map(|id| (id.to_owned(), entradas.clone()))
+            .collect();
+        let motivo =
+            |texto: String| match por_anadir("b", "p", &origen, &estado(&[("TASK-001", texto)])) {
+                Err(Fallo::Rechazada { motivo, .. }) => motivo,
+                otro => format!("{otro:?}"),
+            };
+        let comentado = md.replacen("sprint: 0\n", "sprint: 0 # nota\n", 1);
+        assert_ne!(comentado, md);
+        assert_eq!(motivo(comentado), "reescritura");
+        let crlf = md.replacen("tipo: \"feature\"\n", "tipo: \"feature\"\r\n", 1);
+        assert_ne!(crlf, md);
+        assert_eq!(motivo(crlf), "reescritura");
+        assert_eq!(motivo(md.replacen("Uno", "U\u{FFFD}no", 1)), "no-utf8");
+        assert_eq!(motivo("---\nid: TASK-001\n---\n".to_owned()), "ilegible");
+
+        let r = por_anadir("b", "p", &origen, &estado(&[("TASK-001", md.clone())])).unwrap();
+        let esperado = md.replacen(
+            "dependencias: []\n",
+            "dependencias: []\nlegado:\n  revision_codex: false\n",
+            1,
+        );
+        assert_eq!(
+            r.tareas,
+            [Recuperada {
+                ruta: "TASK-001/tarea.md".to_owned(),
+                claves: vec!["revision_codex".to_owned()],
+                texto: esperado.clone(),
+            }]
+        );
+        assert_eq!(
+            r.ausentes,
+            [(
+                "TASK-002/tarea.md".to_owned(),
+                vec!["revision_codex".to_owned()]
+            )]
+        );
+        let ya = por_anadir("b", "p", &origen, &estado(&[("TASK-001", esperado)])).unwrap();
+        assert!(ya.tareas.is_empty());
+        // La punta entra en el hash.
+        assert_ne!(
+            r.hash(),
+            Recuperacion {
+                punta: "q".to_owned(),
+                ..r.clone()
+            }
+            .hash()
+        );
+    }
+}
diff --git a/crates/tc2/src/tarea/modelo.rs b/crates/tc2/src/tarea/modelo.rs
index dcfd17dc..5fb50a1e 100644
--- a/crates/tc2/src/tarea/modelo.rs
+++ b/crates/tc2/src/tarea/modelo.rs
@@ -788,6 +788,21 @@ impl Tarea {
         &self.legado
     }
 
+    /// Anade a `legado:` las entradas de `entradas` (crudas, como las de
+    /// [`Tarea::desde_v1`]) cuya clave aun no tiene, detras de las suyas y en
+    /// su orden; las que ya tiene no se tocan, aunque su valor sea otro
+    /// (TASK-212d, decision de Carlos). Devuelve las claves anadidas.
+    pub fn anadir_legado(&mut self, entradas: &[(String, String)]) -> Vec<String> {
+        let mut anadidas = Vec::new();
+        for (k, crudo) in entradas {
+            if !self.legado.iter().any(|(ya, _)| ya == k) {
+                self.legado.push((k.clone(), crudo.clone()));
+                anadidas.push(k.clone());
+            }
+        }
+        anadidas
+    }
+
     /// Entrada `estimacion:` cruda tal como se leyo; `None` si es `null`.
     pub fn estimacion(&self) -> Option<&str> {
         self.estimacion.as_deref()
@@ -1332,6 +1347,53 @@ mod tests {
         }
     }
 
+    /// C1 de TASK-212d: `anadir_legado` solo anade las claves que faltan,
+    /// detras de las que ya hay y sin tocar su valor; sin legado previo, el
+    /// bloque sale tras `dependencias`; repetirlo no anade nada.
+    #[test]
+    fn anadir_legado_solo_las_que_faltan() {
+        use super::Tarea;
+        use crate::tarea::{Cuerpo, Documento, leer};
+        let base = Tarea::nueva("TASK-001", "Uno", "2026-12-18").escribir(&Cuerpo::plantilla());
+        let con = base.replacen(
+            "dependencias: []\n",
+            "dependencias: []\nlegado:\n  revision_codex: true\n",
+            1,
+        );
+        let Ok(Documento::Formato2(mut t, c)) = leer(&con) else {
+            panic!("{con}");
+        };
+        let origen = [
+            ("estado".to_owned(), "estado: planificada\n".to_owned()),
+            (
+                "revision_codex".to_owned(),
+                "revision_codex: false\n".to_owned(),
+            ),
+        ];
+        assert_eq!(t.anadir_legado(&origen), ["estado"]);
+        assert_eq!(
+            t.escribir(&c),
+            base.replacen(
+                "dependencias: []\n",
+                "dependencias: []\nlegado:\n  revision_codex: true\n  estado: planificada\n",
+                1,
+            )
+        );
+        assert!(t.anadir_legado(&origen).is_empty());
+        let Ok(Documento::Formato2(mut sin, c)) = leer(&base) else {
+            panic!("{base}");
+        };
+        assert_eq!(sin.anadir_legado(&origen), ["estado", "revision_codex"]);
+        assert_eq!(
+            sin.escribir(&c),
+            base.replacen(
+                "dependencias: []\n",
+                "dependencias: []\nlegado:\n  estado: planificada\n  revision_codex: false\n",
+                1,
+            )
+        );
+    }
+
     /// F4-7 (D2a de TASK-086): la base de una tarea es su `base:` (solo
     /// `lote/<nombre>`) y, sin ella, la del prefijo; `base:` se escribe tras
     /// `dependencias` solo con valor y se vuelve a leer igual.
````

## Excluido del diff (10 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-212d/tarea.md                                                                        | 48 ------------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-212d/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212d/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212d/planificacion/brainstorm/peticion-brainstorm-testing-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212d/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212d/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212d/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212d/planificacion/brainstorm/salida-brainstorm-testing-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212d/planificacion/plan-final.md                                    |  0
 tareas/02-en-curso/TASK-212d/tarea.md                                                                         | 68 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 10 files changed, 68 insertions(+), 48 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/actualizar_proyecto.rs"
````

````
crates/tc2/tests/actualizar_proyecto.rs | 306 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 1 file changed, 306 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Origen` (crates/tc2/src/migrar.rs:322) ~ `Origen` (crates/tc2/src/descarga.rs:54), `Origen` (crates/tc2/src/hallazgos/mod.rs:1979), `Origen` (crates/tc2/src/inventario.rs:75) y 1 mas
- `origen` (crates/tc2/src/migrar.rs:335) ~ `Origen` (crates/tc2/src/descarga.rs:54), `Origen` (crates/tc2/src/hallazgos/mod.rs:1979), `Origen` (crates/tc2/src/inventario.rs:75) y 1 mas
- `acciones` (crates/tc2/src/migrar/recuperar.rs:73) ~ `acciones` (crates/tc2/src/migrar/adopcion.rs:120)
- `claves` (crates/tc2/src/migrar/recuperar.rs:89) ~ `clave` (crates/tc2/src/i18n/mod.rs:142), `clave` (crates/tc2/src/lote/diario.rs:105), `clave` (crates/tc2/src/metricas/informe.rs:58) y 6 mas
- `hash` (crates/tc2/src/migrar/recuperar.rs:95) ~ `hash` (crates/tc2/src/migrar.rs:170)
- `cambios` (crates/tc2/src/migrar/recuperar.rs:104) ~ `Cambio` (crates/tc2/src/git/estado.rs:21), `cambios` (crates/tc2/src/estado/lectura.rs:92)
- `al_legado` (crates/tc2/src/migrar/recuperar.rs:115) ~ `AlLegado` (crates/tc2/src/migrar/legado.rs:252), `al_legado` (crates/tc2/src/migrar/legado.rs:263)
- `de_tarea` (crates/tc2/src/migrar/recuperar.rs:176) ~ `de_tarea` (crates/tc2/src/estado/transaccion.rs:58), `de_tarea` (crates/tc2/src/estimacion/historico.rs:207), `de_tarea` (crates/tc2/src/seleccion/orden.rs:174)
- `nombre` (crates/tc2/src/migrar/recuperar.rs:241) ~ `nombre` (crates/tc2/src/alta.rs:402), `nombre` (crates/tc2/src/auto/fase.rs:27), `nombre` (crates/tc2/src/carril.rs:39) y 61 mas
- `anotacion` (crates/tc2/src/migrar/recuperar.rs:245) ~ `anotacion` (crates/tc2/src/alta.rs:405), `anotacion` (crates/tc2/src/ciclo/autorrevision.rs:49), `anotacion` (crates/tc2/src/ciclo/liberar.rs:225) y 38 mas
- `exige_red` (crates/tc2/src/migrar/recuperar.rs:249) ~ `exige_red` (crates/tc2/src/alta.rs:408), `exige_red` (crates/tc2/src/ciclo/autorrevision.rs:59), `exige_red` (crates/tc2/src/ciclo/autorrevision.rs:166) y 37 mas
- `aplicar` (crates/tc2/src/migrar/recuperar.rs:254) ~ `aplica` (crates/tc2/src/inventario.rs:779), `aplicar` (crates/tc2/src/alta.rs:412), `aplicar` (crates/tc2/src/ciclo/autorrevision.rs:65) y 41 mas
- `orden` (crates/tc2/src/migrar/recuperar.rs:296) ~ `orden` (crates/tc2/src/actualizar_cli.rs:85), `orden` (crates/tc2/src/auto/mod.rs:77), `orden` (crates/tc2/src/confianza/mod.rs:338) y 29 mas
- `evaluar` (crates/tc2/src/migrar/recuperar.rs:317) ~ `evaluar` (crates/tc2/src/migrar/criterio.rs:248), `evaluar` (crates/tc2/src/migrar/informe.rs:268), `evaluar` (crates/tc2/src/plataforma/puertas.rs:71)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `Origen` (crates/tc2/src/migrar.rs:322) ~ `origen` (crates/tc2/src/migrar.rs:335)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `claves` (crates/tc2/src/migrar/recuperar.rs:89) ~ `yaml` (crates/tc2/src/tarea/yaml.rs:68): 97 %
- `plan_distinto` (crates/tc2/src/migrar.rs:1221) ~ `rama_reescrita` (crates/tc2/src/estado/frescura.rs:152): 90 %
- `plan_distinto` (crates/tc2/src/migrar.rs:1221) ~ `no_mergeable` (crates/tc2/src/plataforma/errores.rs:188): 85 %
- `plan_distinto` (crates/tc2/src/migrar.rs:1221) ~ `validacion` (crates/tc2/src/plataforma/errores.rs:198): 85 %

