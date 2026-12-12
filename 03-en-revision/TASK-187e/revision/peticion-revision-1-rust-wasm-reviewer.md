# Peticion de revision — TASK-187e (ronda 1)

- Tarea: TASK-187e — reanudacion (55 min; criterio 5 y la mitad "migra" del 9) (parte e de TASK-187)
- Rama revisada: feature/task-187-transaccion-vuelta-atras-y-reanudacion-d
- Rama base: develop
- Commit revisado (HEAD): 3b7a54b2d67b467a8db323afec2a3c0b4891913e
- Fecha: 2026-12-12
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-187e (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-187e/tarea.md
- tareas/03-en-revision/TASK-187e/planificacion/
- crates/tc2/src/git/mod.rs
- crates/tc2/src/i18n/catalogo/actualizar.rs
- crates/tc2/src/migrar.rs
- crates/tc2/src/migrar/aplicar.rs
- crates/tc2/src/migrar/historia.rs
- crates/tc2/src/migrar/marcador.rs
- crates/tc2/tests/actualizar_proyecto.rs

## Commits a revisar (git log develop..HEAD)

````
3b7a54b2 chore(TASK-187e): autorrevision
04518ac9 test(TASK-187e): el hash al reanudar es el del marcador
1f940e68 test(TASK-187e): reanudar con HEAD en formato-2 y texto de no-reanudable
6f42f801 feat(TASK-187e): reanudacion de tc2 actualizar --plan
e5383e5d chore(TASK-187e): tarea en curso
1eb21c80 merge(TASK-187e): develop en feature/task-187-transaccion-vuelta-atras-y-reanudacion-d para seguir con la parte
````

## Diff de tu dominio (7 fichero(s) de 8; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/git/mod.rs b/crates/tc2/src/git/mod.rs
index fe4271a5..c464993d 100644
--- a/crates/tc2/src/git/mod.rs
+++ b/crates/tc2/src/git/mod.rs
@@ -131,13 +131,18 @@ pub(crate) fn exigir(
 
 /// Commit al que apunta `referencia`, o `None` si no existe.
 pub(crate) fn commit_de(git: &Git, dir: &Path, op: &str, referencia: &str) -> Paso<Option<String>> {
-    let r = format!("{referencia}^{{commit}}");
+    objeto_de(git, dir, op, &format!("{referencia}^{{commit}}"))
+}
+
+/// SHA del objeto que nombra `expresion` (`<commit>^{tree}`,
+/// `<commit>:<ruta>`...), o `None` si no existe.
+pub(crate) fn objeto_de(git: &Git, dir: &Path, op: &str, expresion: &str) -> Paso<Option<String>> {
     let s = correr(
         git,
         dir,
         op,
         Subcomando::RevParse,
-        &["-q", "--verify", "--end-of-options", &r],
+        &["-q", "--verify", "--end-of-options", expresion],
     )?;
     Ok(s.exito().then(|| s.stdout.trim().to_owned()))
 }
diff --git a/crates/tc2/src/i18n/catalogo/actualizar.rs b/crates/tc2/src/i18n/catalogo/actualizar.rs
index 37c6eb10..203aef0f 100644
--- a/crates/tc2/src/i18n/catalogo/actualizar.rs
+++ b/crates/tc2/src/i18n/catalogo/actualizar.rs
@@ -134,9 +134,13 @@ crate::i18n::textos! {
         es: "la migracion se aplica desde la carpeta principal del repo, no desde un worktree enlazado",
         en: "the migration is applied from the main folder of the repo, not from a linked worktree",
     }
-    MIGRACION_A_MEDIAS {
-        es: "hay una migracion a medias: se corto o su vuelta atras se paro. No se ha tocado nada. {deshacer}",
-        en: "there is a half-done migration: it was cut off or its rollback stopped. Nothing was touched. {deshacer}",
+    NO_REANUDABLE {
+        es: "hay una migracion a medias que no se puede reanudar (sus ramas o su historia ya no cuadran con el marcador): se deshace y la orden para aqui. Cuando la vuelta atras acabe, repite --simular",
+        en: "there is a half-done migration that cannot be resumed (its branches or its history no longer match the marker): it is undone and the command stops here. Once the rollback finishes, run --simular again",
+    }
+    TERMINADA {
+        es: "la migracion de este clon ya termino (marcador {ruta}): no se aplica ni se deshace nada",
+        en: "this clone's migration already finished (marker {ruta}): nothing is applied or undone",
     }
     MARCADOR_INVALIDO {
         es: "el marcador {ruta} no se entiende ({error}): no se ha tocado nada. Abrelo a mano: si aun se leen sus SHA, borra las ramas {formato2} y {estado} solo si siguen en ellos; si no, compara esas ramas con git log antes de borrarlas. Despues quita /tareas/ de .git/info/exclude si no la pusiste tu, borra .git/subtree-cache y la carpeta del marcador, y repite --simular",
diff --git a/crates/tc2/src/migrar.rs b/crates/tc2/src/migrar.rs
index 8907e5ff..8104feac 100644
--- a/crates/tc2/src/migrar.rs
+++ b/crates/tc2/src/migrar.rs
@@ -498,7 +498,23 @@ pub fn planificar(
     let Some(c) = git::commit_de(g, &principal, NOMBRE, "HEAD")? else {
         return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada).con("motivo", "sin-commit"));
     };
-    let vista = Vista::nueva(g, &principal, Some(c.clone())).map_err(|i| i.renombrado(NOMBRE))?;
+    planificar_sobre(g, &principal, c, true, inventario, declarada)
+}
+
+/// El plan sobre el commit `c` del repo `principal`. Con `comprobar_arbol`,
+/// las precondiciones del arbol de trabajo (sucio, sueltos en `tareas/`,
+/// HEAD desacoplado); sin el, al reanudar sobre el SHA del marcador
+/// (TASK-187e): ese arbol ya es el de la migracion, no el de la base, y un
+/// plan que se aplico las tenia a cero, asi que el hash es el mismo.
+fn planificar_sobre(
+    g: &Git,
+    principal: &Path,
+    c: String,
+    comprobar_arbol: bool,
+    inventario: Option<&[adopcion::Practica]>,
+    declarada: Option<&str>,
+) -> Result<Plan, Informe> {
+    let vista = Vista::nueva(g, principal, Some(c.clone())).map_err(|i| i.renombrado(NOMBRE))?;
     let texto_config = vista
         .leer_varios(&[CONFIG.to_owned()])
         .map_err(error_de)?
@@ -543,7 +559,23 @@ pub fn planificar(
     let mut acciones = movimientos(&vista, &mut plan)?;
     acciones.extend(config(&plana, convertida.as_deref()));
     plan.config_2 = convertida;
-    let sucio = arbol_sucio(g, &principal)?;
+    if comprobar_arbol {
+        precondiciones_del_arbol(g, principal, &mut plan, &mut acciones)?;
+    }
+    acciones.extend(estado_real(g, principal)?);
+    acciones.extend(adopcion(&vista, inventario, &mut plan)?);
+    plan.acciones = acciones;
+    Ok(plan)
+}
+
+/// Las precondiciones del arbol de trabajo de `principal`.
+fn precondiciones_del_arbol(
+    g: &Git,
+    principal: &Path,
+    plan: &mut Plan,
+    acciones: &mut Vec<Accion>,
+) -> Result<(), Informe> {
+    let sucio = arbol_sucio(g, principal)?;
     if sucio > 0 {
         plan.precondiciones += 1;
         acciones.push(
@@ -552,21 +584,18 @@ pub fn planificar(
                 .con("ficheros", sucio.to_string()),
         );
     }
-    for (ruta, motivo) in sueltos_en_tareas(g, &principal)? {
+    for (ruta, motivo) in sueltos_en_tareas(g, principal)? {
         plan.precondiciones += 1;
         acciones.push(Accion::nueva(ruta, "precondicion", "bloquea").con("motivo", motivo));
     }
     // Sin rama no hay a donde volver si la migracion falla.
-    if git::rama_actual(g, &principal, NOMBRE)?.is_none() {
+    if git::rama_actual(g, principal, NOMBRE)?.is_none() {
         plan.precondiciones += 1;
         acciones.push(
             Accion::nueva("HEAD", "precondicion", "bloquea").con("motivo", "head-desacoplado"),
         );
     }
-    acciones.extend(estado_real(g, &principal)?);
-    acciones.extend(adopcion(&vista, inventario, &mut plan)?);
-    plan.acciones = acciones;
-    Ok(plan)
+    Ok(())
 }
 
 /// Lo que pide la orden: simular, o validar el plan de un hash.
@@ -659,7 +688,18 @@ pub fn orden(args: &[String], g: &Git, dir: &Path, json: bool, idioma: Idioma) -
             Some(r) => Some(leer_fichero(dir, r).map_err(config_invalida)?),
             None => None,
         };
-        let plan = planificar(g, dir, inventario.as_deref(), declarada.as_deref())?;
+        let (inventario, declarada) = (inventario.as_deref(), declarada.as_deref());
+        // Al reanudar, el plan se recalcula sobre el SHA del marcador, no
+        // sobre HEAD (TASK-187e).
+        let reanudable = aplicacion
+            .as_ref()
+            .and_then(|a| a.reanudable.as_ref().map(|(m, _)| (a, m)));
+        let plan = match reanudable {
+            Some((a, m)) => {
+                planificar_sobre(g, &a.principal, m.sha.clone(), false, inventario, declarada)?
+            }
+            None => planificar(g, dir, inventario, declarada)?,
+        };
         Ok((o.modo, plan, aplicacion))
     }) {
         Ok(r) => r,
@@ -712,19 +752,24 @@ fn con_acciones(acciones: &[&Accion], fin: Salida, json: bool) -> Salida {
 }
 
 /// Lo que `--plan` prepara antes de planificar: el principal, la carpeta
-/// comun y el cerrojo del clon, tomado hasta el final de la orden.
+/// comun, el cerrojo del clon, tomado hasta el final de la orden, y la
+/// migracion a medias que se reanuda, si hay (TASK-187e).
 struct Aplicacion {
     principal: PathBuf,
     comun: PathBuf,
     cerrojo: crate::estado::Cerrojo,
+    reanudable: Option<(marcador::Marcador, historia::Historia)>,
 }
 
 /// Antes de planificar, en este orden: fuera de un repo, el mismo rechazo
 /// que `--simular` (MEN-3 de la ronda 1 de TASK-187b); desde un worktree
 /// enlazado, `worktree-enlazado` (`planificar` lee desde el principal y lo
 /// taparia, MEN-4 de F9-1); el cerrojo del clon, sin esperar (`cerrojo`); y
-/// el marcador, leido ya con el cerrojo tomado: si hay uno, `migracion-a-
-/// medias` sin tocar nada (TASK-187c; la reanudacion es de la parte e).
+/// el marcador, leido ya con el cerrojo tomado y [`aplicar::clasificar`]
+/// (TASK-187e): uno reanudable viaja en la [`Aplicacion`]; uno de una
+/// migracion terminada sale `sin-cambios motivo=terminada` sin tocar nada;
+/// otro se deshace y sale `rechazada motivo=no-reanudable` (el `Err` es la
+/// salida de la orden).
 fn preparar_aplicacion(g: &Git, dir: &Path) -> Result<Aplicacion, Informe> {
     let principal = git::localizar_principal(g, dir).map_err(|i| i.renombrado(NOMBRE))?;
     if git::estado::es_worktree_enlazado(g, dir, NOMBRE)? {
@@ -746,20 +791,26 @@ fn preparar_aplicacion(g: &Git, dir: &Path) -> Result<Aplicacion, Informe> {
             ));
         }
     };
-    if marcador::leer(&comun)?.is_some() {
-        return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
-            .con("motivo", "migracion-a-medias")
-            .diagnostico(
-                crate::i18n::Mensaje::nuevo(&txt::MIGRACION_A_MEDIAS).con_mensaje(
-                    "deshacer",
-                    aplicar::a_mano(&marcador::ruta(&comun).display().to_string()),
-                ),
-            ));
-    }
+    let reanudable = match marcador::leer(&comun)? {
+        None => None,
+        Some(m) => match aplicar::clasificar(g, &principal, m)? {
+            aplicar::Previo::Reanudable(m, h) => Some((m, h)),
+            aplicar::Previo::Terminada => {
+                let ruta = marcador::ruta(&comun).display().to_string();
+                return Err(Informe::nuevo(NOMBRE, Resultado::SinCambios)
+                    .con("motivo", "terminada")
+                    .diagnostico(crate::i18n::Mensaje::nuevo(&txt::TERMINADA).con("ruta", ruta)));
+            }
+            aplicar::Previo::NoReanudable(m) => {
+                return Err(aplicar::deshacer_no_reanudable(g, &principal, &comun, &m));
+            }
+        },
+    };
     Ok(Aplicacion {
         principal,
         comun,
         cerrojo,
+        reanudable,
     })
 }
 
@@ -767,9 +818,11 @@ fn preparar_aplicacion(g: &Git, dir: &Path) -> Result<Aplicacion, Informe> {
 /// de [`aplicar::validar`] lleva delante las lineas de sus causas y no
 /// escribe nada; si nada lo impide, [`aplicar::ejecutar`] escribe hasta
 /// `fijar`, cambia y monta, y lo deshace (el ensayo de TASK-187c y 187d),
-/// y sale `rechazada motivo=sin-aplicar` (3), porque esta version aun no aplica (decision de
-/// Carlos: que un script no lo tome por un exito). Ya en formato 2 no hay
-/// nada que aplicar.
+/// y sale `rechazada motivo=sin-aplicar` (3), porque esta version aun no
+/// aplica (decision de Carlos: que un script no lo tome por un exito). Con
+/// una migracion a medias, el hash tiene que ser el del marcador y
+/// [`aplicar::reanudar`] sigue desde `fijar`, con `reanudada=si`
+/// (TASK-187e). Ya en formato 2 no hay nada que aplicar.
 fn orden_plan(
     g: &Git,
     a: &Aplicacion,
@@ -786,17 +839,30 @@ fn orden_plan(
                 .con("plan", plan.hash()),
         )
     } else {
-        match aplicar::validar(plan, esperado)
-            .and_then(|()| aplicar::ejecutar(g, &a.principal, &a.comun, &a.cerrojo, plan))
-        {
+        let aplicado = aplicar::validar(plan, esperado).and_then(|()| match &a.reanudable {
+            None => aplicar::ejecutar(g, &a.principal, &a.comun, &a.cerrojo, plan),
+            Some((m, _)) if m.plan != esperado => Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
+                .con("motivo", "plan-distinto")
+                .con("plan", m.plan.as_str())
+                .con("esperado", esperado)
+                .diagnostico(
+                    crate::i18n::Mensaje::nuevo(&txt::PLAN_DISTINTO).con("esperado", esperado),
+                )),
+            Some((m, h)) => aplicar::reanudar(g, &a.principal, &a.comun, &a.cerrojo, m, h),
+        });
+        match aplicado {
             Err(i) => (aplicar::causas(plan, &i), i),
-            Ok(()) => (
-                Vec::new(),
-                Informe::nuevo(NOMBRE, Resultado::Rechazada)
+            Ok(()) => {
+                let i = Informe::nuevo(NOMBRE, Resultado::Rechazada)
                     .con("motivo", "sin-aplicar")
-                    .con("plan", plan.hash())
-                    .diagnostico(&txt::SIN_APLICAR),
-            ),
+                    .con("plan", plan.hash());
+                let i = if a.reanudable.is_some() {
+                    i.con("reanudada", "si")
+                } else {
+                    i
+                };
+                (Vec::new(), i.diagnostico(&txt::SIN_APLICAR))
+            }
         }
     };
     con_acciones(&causas, fin.salida_en(json, idioma), json)
@@ -846,6 +912,7 @@ mod tests {
             principal: comun.to_path_buf(),
             comun: comun.to_path_buf(),
             cerrojo: crate::estado::Cerrojo::tomar(&comun, std::time::Duration::ZERO).unwrap(),
+            reanudable: None,
         };
         let s = orden_plan(&Git::nuevo(), &a, &plan, &"0".repeat(64), false, Idioma::Es);
         assert_eq!(s.codigo, Resultado::SinCambios.codigo(), "{}", s.stdout);
diff --git a/crates/tc2/src/migrar/aplicar.rs b/crates/tc2/src/migrar/aplicar.rs
index 0909bd69..23ccb09e 100644
--- a/crates/tc2/src/migrar/aplicar.rs
+++ b/crates/tc2/src/migrar/aplicar.rs
@@ -2,14 +2,17 @@
 //! punto 4): aplica solo el plan que la persona simulo. [`validar`] dice si
 //! se puede; [`ejecutar`] escribe el marcador, la historia y las ramas hasta
 //! `fijar`, cambia a `actualizar/formato-2` y monta `tareas/` (TASK-187d) y,
-//! mientras no haya criterio de salida ni reanudacion, lo deshace entero con
+//! mientras no haya criterio de salida, lo deshace entero con
 //! [`vuelta_atras`]: un ensayo que deja el repo como estaba (decisiones de
-//! Carlos en TASK-187c y TASK-187d).
+//! Carlos en TASK-187c, 187d y 187e). Un marcador previo se [`clasificar`]:
+//! una migracion a medias que cuadra se [`reanudar`] desde `fijar`, sin
+//! volver a construir la historia (TASK-187e).
 
 use std::path::Path;
 
+use super::historia::{self, Historia};
 use super::marcador::{self, Marcador};
-use super::{Accion, NOMBRE, Plan, historia};
+use super::{Accion, NOMBRE, Plan};
 use crate::contrato::{Informe, Resultado};
 use crate::estado::Cerrojo;
 use crate::git::{self, Git, RamaPropia, Subcomando};
@@ -100,10 +103,99 @@ pub(super) fn ejecutar(
         exclude_tareas: !git::rama::esta_excluida(g, principal, NOMBRE, EXCLUDE_TAREAS)?,
         formato2: None,
         estado: None,
+        completa: false,
     };
     let hecho = hasta_fijar(g, principal, comun, plan, base, config_2, &mut m)
         .and_then(|()| cambiar_y_montar(g, principal, cerrojo, &m));
-    match (hecho, vuelta_atras(g, principal, comun, &m)) {
+    ensayo(g, principal, comun, &m, hecho)
+}
+
+/// Lo que dice un marcador previo, leido con el cerrojo tomado (TASK-187e).
+#[derive(Debug)]
+pub(super) enum Previo {
+    /// Una migracion a medias que cuadra con el repo: se sigue desde `fijar`
+    /// con su historia.
+    Reanudable(Marcador, Historia),
+    /// Una migracion que termino: nunca se deshace.
+    Terminada,
+    /// Lo demas: se deshace al entrar.
+    NoReanudable(Marcador),
+}
+
+/// Clasifica `m`: `Terminada` si el marcador lo dice (`completa`, decision
+/// de Carlos en TASK-187e); `Reanudable` si tiene los dos SHA, cada rama
+/// propia falta o esta en el suyo y la historia releida con
+/// [`historia::raiz`] cuadra con su base (la raiz, no la punta); si no,
+/// `NoReanudable`.
+pub(super) fn clasificar(g: &Git, principal: &Path, m: Marcador) -> Result<Previo, Informe> {
+    if m.completa {
+        return Ok(Previo::Terminada);
+    }
+    let (Some(estado), Some(formato2)) = (m.estado.clone(), m.formato2.clone()) else {
+        return Ok(Previo::NoReanudable(m));
+    };
+    for (rama, sha) in [
+        (RamaPropia::Estado, &estado),
+        (RamaPropia::Formato2, &formato2),
+    ] {
+        let r = format!("refs/heads/{}", rama.nombre());
+        match git::commit_de(g, principal, NOMBRE, &r)? {
+            Some(p) if p != *sha => return Ok(Previo::NoReanudable(m)),
+            _ => {}
+        }
+    }
+    Ok(
+        match historia::raiz(g, principal, &m.sha, &estado, &formato2)? {
+            Some(h) => Previo::Reanudable(m, h),
+            None => Previo::NoReanudable(m),
+        },
+    )
+}
+
+/// Sigue la migracion de `m` desde `fijar` con su historia `h`, ya
+/// validado el plan: lo mismo que [`ejecutar`] tras construir, sin volver a
+/// llamar a [`historia::construir`].
+pub(super) fn reanudar(
+    g: &Git,
+    principal: &Path,
+    comun: &Path,
+    cerrojo: &Cerrojo,
+    m: &Marcador,
+    h: &Historia,
+) -> Result<(), Informe> {
+    let hecho =
+        historia::fijar(g, principal, h).and_then(|()| cambiar_y_montar(g, principal, cerrojo, m));
+    ensayo(g, principal, comun, m, hecho)
+}
+
+/// Un marcador que no se puede reanudar se deshace al entrar y la orden
+/// para ahi (decision de Carlos en TASK-187e): `rechazada
+/// motivo=no-reanudable` con `vuelta-atras=hecha`, o con la parada.
+pub(super) fn deshacer_no_reanudable(
+    g: &Git,
+    principal: &Path,
+    comun: &Path,
+    m: &Marcador,
+) -> Informe {
+    let i = Informe::nuevo(NOMBRE, Resultado::Rechazada)
+        .con("motivo", "no-reanudable")
+        .diagnostico(&txt::NO_REANUDABLE);
+    match vuelta_atras(g, principal, comun, m) {
+        Ok(()) => i.con("vuelta-atras", "hecha"),
+        Err((paso, v)) => parada(Some(i), paso, v, comun),
+    }
+}
+
+/// El final del ensayo: la vuelta atras entera tras `hecho`, salga bien o
+/// mal; el fallo lleva `vuelta-atras=hecha` o la parada.
+fn ensayo(
+    g: &Git,
+    principal: &Path,
+    comun: &Path,
+    m: &Marcador,
+    hecho: Result<(), Informe>,
+) -> Result<(), Informe> {
+    match (hecho, vuelta_atras(g, principal, comun, m)) {
         (Ok(()), Ok(())) => Ok(()),
         (Err(i), Ok(())) => Err(i.con("vuelta-atras", "hecha")),
         (fallo, Err((paso, v))) => Err(parada(fallo.err(), paso, v, comun)),
@@ -191,17 +283,27 @@ fn con_la_cache<T>(h: Result<T, Informe>, cache: Result<(), Informe>) -> Result<
     }
 }
 
-/// Tras `fijar`: si HEAD ya no es el SHA del marcador (la persona hizo un
-/// commit mientras), `rechazada motivo=head-movido` sin switch; si no, switch
-/// a `actualizar/formato-2` y [`crate::estado::montar_bajo`] con el cerrojo de
-/// aplicar. Un montaje que no es exito es un fallo, con su informe.
+/// Tras `fijar`: si HEAD ya esta en `actualizar/formato-2` en el SHA del
+/// marcador (una migracion reanudada que ya cambio), sin switch; si HEAD ya
+/// no es el SHA de la base (la persona hizo un commit mientras),
+/// `rechazada motivo=head-movido` sin switch; si no, switch a
+/// `actualizar/formato-2`. Despues [`crate::estado::montar_bajo`] con el
+/// cerrojo de aplicar. Un montaje que no es exito es un fallo, con su
+/// informe.
 fn cambiar_y_montar(
     g: &Git,
     principal: &Path,
     cerrojo: &Cerrojo,
     m: &Marcador,
 ) -> Result<(), Informe> {
+    let formato2 = RamaPropia::Formato2.nombre();
     let head = git::commit_de(g, principal, NOMBRE, "HEAD")?;
+    let ya_cambiada = git::rama_actual(g, principal, NOMBRE)?.as_deref() == Some(formato2)
+        && head.is_some()
+        && head == m.formato2;
+    if ya_cambiada {
+        return montar(g, principal, cerrojo);
+    }
     if head.as_deref() != Some(m.sha.as_str()) {
         return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
             .con("motivo", "head-movido")
@@ -212,7 +314,12 @@ fn cambiar_y_montar(
                     .con("sha", m.sha.as_str()),
             ));
     }
-    cambiar(g, principal, RamaPropia::Formato2.nombre())?;
+    cambiar(g, principal, formato2)?;
+    montar(g, principal, cerrojo)
+}
+
+/// [`crate::estado::montar_bajo`]; lo que no es exito es un fallo.
+fn montar(g: &Git, principal: &Path, cerrojo: &Cerrojo) -> Result<(), Informe> {
     let i = crate::estado::montar_bajo(g, principal, cerrojo);
     if i.resultado.es_exito() {
         Ok(())
@@ -328,7 +435,7 @@ pub(super) fn causas<'a>(plan: &'a Plan, rechazo: &Informe) -> Vec<&'a Accion> {
 }
 
 #[cfg(test)]
-#[allow(clippy::unwrap_used, clippy::expect_used)]
+#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
 mod tests {
     use super::*;
     use crate::migrar::adopcion::Totales;
@@ -394,6 +501,7 @@ mod tests {
             exclude_tareas: exclude,
             formato2: formato2.map(str::to_owned),
             estado: estado.map(str::to_owned),
+            completa: false,
         }
     }
 
@@ -601,4 +709,138 @@ mod tests {
         assert!(r.join("tareas").join(".git").exists());
         assert_eq!(marcador::leer(&comun).unwrap(), Some(m));
     }
+    fn reanudable(g: &Git, r: &Path, m: &Marcador) -> Historia {
+        match clasificar(g, r, m.clone()).unwrap() {
+            Previo::Reanudable(otro, h) => {
+                assert_eq!(&otro, m);
+                h
+            }
+            p => panic!("{p:?}"),
+        }
+    }
+
+    /// C1: una migracion cortada tras `fijar` (HEAD aun en `develop`) o
+    /// tras el switch y el montaje es reanudable; reanudar no llama a
+    /// `git subtree` (no vuelve a construir), no crea otra historia (las
+    /// ramas siguen en los SHA del marcador hasta el ensayo) y deja el repo
+    /// como estaba.
+    #[test]
+    fn reanuda_sin_construir_ni_duplicar() {
+        for (nombre, montada) in [
+            ("aplicar-reanuda", false),
+            ("aplicar-reanuda-montada", true),
+        ] {
+            let (d, g, r, m, c, antes) = fijado(nombre);
+            if montada {
+                cambiar_y_montar(&g, &r, &c, &m).unwrap();
+            }
+            let comun = r.join(".git");
+            let g2 = Git::nuevo().con_entorno(crate::git::prueba::entorno(&d));
+            let h = reanudable(&g2, &r, &m);
+            assert_eq!(Some(&h.formato2), m.estado.as_ref());
+            assert_eq!(Some(&h.rama_formato2), m.formato2.as_ref());
+            historia::fijar(&g2, &r, &h).unwrap();
+            assert_eq!(
+                sh(&d, &r, &["rev-parse", "refs/heads/taskcodetwo/tareas"]).unwrap(),
+                h.formato2
+            );
+            reanudar(&g2, &r, &comun, &c, &m, &h).unwrap();
+            assert!(
+                g2.registro().iter().all(|l| !l.contains("subtree")),
+                "{:?}",
+                g2.registro()
+            );
+            assert_eq!(rama(&d, &r), "develop");
+            assert_eq!(sh(&d, &r, &["for-each-ref"]).unwrap(), antes);
+            assert_eq!(sh(&d, &r, &["status", "--porcelain"]).unwrap(), "");
+            assert_eq!(marcador::leer(&comun).unwrap(), None);
+        }
+    }
+
+    /// C1: un marcador sin los SHA (se corto dentro de `construir`), uno con
+    /// una base que no es la de su historia o con una rama movida no es
+    /// reanudable: se deshace al entrar y sale `no-reanudable`.
+    #[test]
+    fn no_reanudable_deshace_al_entrar() {
+        let (d, g) = repo_016("aplicar-no-reanudable");
+        let r = d.join("repo");
+        let comun = r.join(".git");
+        let antes = sh(&d, &r, &["for-each-ref"]).unwrap();
+        let m = marcador(None, None, false);
+        m.escribir(&comun).unwrap();
+        std::fs::create_dir_all(comun.join("subtree-cache")).unwrap();
+        assert!(matches!(
+            clasificar(&g, &r, m.clone()).unwrap(),
+            Previo::NoReanudable(_)
+        ));
+        let i = deshacer_no_reanudable(&g, &r, &comun, &m);
+        assert_eq!(i.resultado, Resultado::Rechazada);
+        assert_eq!(i.valor("motivo"), Some("no-reanudable"));
+        assert_eq!(i.valor("vuelta-atras"), Some("hecha"));
+        assert!(!comun.join("subtree-cache").exists());
+        assert_eq!(marcador::leer(&comun).unwrap(), None);
+        assert_eq!(sh(&d, &r, &["for-each-ref"]).unwrap(), antes);
+
+        let (d, g, r, mut m, _c, antes) = fijado("aplicar-no-reanudable-base");
+        let comun = r.join(".git");
+        m.sha = sh(&d, &r, &["rev-parse", "HEAD^"]).unwrap();
+        assert!(matches!(
+            clasificar(&g, &r, m.clone()).unwrap(),
+            Previo::NoReanudable(_)
+        ));
+        let i = deshacer_no_reanudable(&g, &r, &comun, &m);
+        assert_eq!(i.valor("vuelta-atras"), Some("hecha"));
+        assert_eq!(sh(&d, &r, &["for-each-ref"]).unwrap(), antes);
+
+        let (d, g, r, m, _c, _) = fijado("aplicar-no-reanudable-movida");
+        sh(&d, &r, &["branch", "-f", "actualizar/formato-2", &m.sha]).unwrap();
+        assert!(matches!(
+            clasificar(&g, &r, m.clone()).unwrap(),
+            Previo::NoReanudable(_)
+        ));
+        let i = deshacer_no_reanudable(&g, &r, &r.join(".git"), &m);
+        assert_eq!(i.valor("motivo"), Some("no-reanudable"));
+        assert_eq!(i.valor("vuelta-atras"), Some("parada"));
+        assert_eq!(i.valor("paso"), Some("ramas"));
+    }
+
+    /// C1: un marcador que dice `completa` es de una migracion terminada,
+    /// tenga o no los SHA y cuadre o no.
+    #[test]
+    fn terminada_no_se_deshace() {
+        let (d, g) = repo_016("aplicar-terminada");
+        let mut m = marcador(None, None, false);
+        m.completa = true;
+        let r = d.join("repo");
+        assert!(matches!(clasificar(&g, &r, m).unwrap(), Previo::Terminada));
+    }
+
+    /// C2: una base con un submodulo llega al montaje con el gitlink en
+    /// `actualizar/formato-2` y la vuelta atras deja el repo limpio.
+    #[test]
+    fn submodulo_conserva_el_gitlink() {
+        use crate::migrar::historia::tests::{GITLINK, con_submodulo};
+        let (d, g) = repo_016("aplicar-submodulo");
+        con_submodulo(&d, &d.join("repo"));
+        let (r, base, plan, config_2) = preparar(&d, &g);
+        assert_eq!(plan.precondiciones, 0, "{plan:?}");
+        let comun = r.join(".git");
+        let antes = sh(&d, &r, &["for-each-ref"]).unwrap();
+        let c = tomar(&comun);
+        let mut m = marcador(None, None, true);
+        m.sha = base.clone();
+        hasta_fijar(&g, &r, &comun, &plan, &base, &config_2, &mut m).unwrap();
+        cambiar_y_montar(&g, &r, &c, &m).unwrap();
+        assert_eq!(rama(&d, &r), RamaPropia::Formato2.nombre());
+        assert!(
+            sh(&d, &r, &["ls-tree", "actualizar/formato-2", "vendor/sub"])
+                .unwrap()
+                .starts_with(&format!("160000 commit {GITLINK}"))
+        );
+        assert_eq!(sh(&d, &r, &["status", "--porcelain"]).unwrap(), "");
+        vuelta_atras(&g, &r, &comun, &m).unwrap();
+        assert_eq!(rama(&d, &r), "develop");
+        assert_eq!(sh(&d, &r, &["for-each-ref"]).unwrap(), antes);
+        assert_eq!(sh(&d, &r, &["status", "--porcelain"]).unwrap(), "");
+    }
 }
diff --git a/crates/tc2/src/migrar/historia.rs b/crates/tc2/src/migrar/historia.rs
index eb0cef63..79ebe0cf 100644
--- a/crates/tc2/src/migrar/historia.rs
+++ b/crates/tc2/src/migrar/historia.rs
@@ -189,7 +189,7 @@ pub fn construir(
         Some(&split),
         &aplanadas,
         &[],
-        &format!("taskcodetwo: tareas/ aplanada\n\nMigrado-desde: {base}\n"),
+        &format!("taskcodetwo: tareas/ aplanada\n\n{}\n", trailer(base)),
     )?;
 
     let rutas: Vec<String> = movs
@@ -255,16 +255,83 @@ pub fn construir(
     })
 }
 
-/// Escribe las refs de `h`: `actualizar/formato-2` y, por fast-forward,
-/// `taskcodetwo/tareas`. No cambia de rama ni monta `tareas/`.
+/// El trailer del aplanado, que dice de que commit sale la migracion.
+fn trailer(base: &str) -> String {
+    format!("Migrado-desde: {base}")
+}
+
+/// La historia ya construida sobre `base` cuya punta de formato 2 es
+/// `estado` y cuya rama de formato 2 es `rama_formato2`, releida del repo
+/// sin `git subtree` (TASK-187e): el aplanado es `estado` o su padre (si
+/// ninguna tarea cambio, son el mismo commit) y lleva el trailer de `base`;
+/// el split es su padre y su arbol es el de `<base>:tareas` (la raiz, no la
+/// punta); y el padre de `rama_formato2` es `base`. `None` si algo no
+/// cuadra o falta algun objeto.
+pub fn raiz(
+    g: &Git,
+    principal: &Path,
+    base: &str,
+    estado: &str,
+    rama_formato2: &str,
+) -> Result<Option<Historia>, Informe> {
+    let commit = |r: &str| git::commit_de(g, principal, NOMBRE, r);
+    let lleva_trailer = |c: &str| -> Result<bool, Informe> {
+        Ok(ge::mensaje_de(g, principal, NOMBRE, c)?
+            .lines()
+            .any(|l| l.trim() == trailer(base)))
+    };
+    let Some(formato2) = commit(estado)? else {
+        return Ok(None);
+    };
+    let aplanado = if lleva_trailer(&formato2)? {
+        formato2.clone()
+    } else {
+        match commit(&format!("{formato2}^"))? {
+            Some(p) if lleva_trailer(&p)? => p,
+            _ => return Ok(None),
+        }
+    };
+    let Some(split) = commit(&format!("{aplanado}^"))? else {
+        return Ok(None);
+    };
+    let arbol = |e: String| git::objeto_de(g, principal, NOMBRE, &e);
+    let cuadra = match arbol(format!("{split}^{{tree}}"))? {
+        Some(a) => arbol(format!("{base}:tareas"))?.as_deref() == Some(a.as_str()),
+        None => false,
+    };
+    let Some(rama) = commit(rama_formato2)? else {
+        return Ok(None);
+    };
+    if !cuadra || commit(&format!("{rama}^"))?.as_deref() != Some(base) {
+        return Ok(None);
+    }
+    Ok(Some(Historia {
+        split,
+        aplanado,
+        formato2,
+        rama_formato2: rama,
+    }))
+}
+
+/// Escribe las refs de `h`: `actualizar/formato-2` (si no esta ya en su
+/// SHA: al reanudar, TASK-187e) y, por fast-forward, `taskcodetwo/tareas`.
+/// No cambia de rama ni monta `tareas/`.
 pub fn fijar(g: &Git, principal: &Path, h: &Historia) -> Result<(), Informe> {
-    git::exigir(
+    let actual = git::commit_de(
         g,
         principal,
         NOMBRE,
-        Subcomando::Branch,
-        &[RAMA_FORMATO_2, &h.rama_formato2],
+        &format!("refs/heads/{RAMA_FORMATO_2}"),
     )?;
+    if actual.as_deref() != Some(h.rama_formato2.as_str()) {
+        git::exigir(
+            g,
+            principal,
+            NOMBRE,
+            Subcomando::Branch,
+            &[RAMA_FORMATO_2, &h.rama_formato2],
+        )?;
+    }
     match crate::estado::adelantar(g, principal, &h.formato2).map_err(|i| i.renombrado(NOMBRE))? {
         Tareas::SinMontar | Tareas::AlDia => Ok(()),
         otra => Err(rechazada(
@@ -638,22 +705,76 @@ pub(super) mod tests {
     fn base_con_submodulo_planifica() {
         let (d, g) = repo_016("submodulo");
         let r = d.join("repo");
-        let sha = "1234567890123456789012345678901234567890";
+        con_submodulo(&d, &r);
+        let plan = super::super::planificar(&g, &r, None, Some(DECLARADA)).unwrap();
+        assert_eq!(plan.tareas, 2, "{plan:?}");
+        assert!(!plan.ya_migrado);
+    }
+
+    /// El commit de un submodulo sin inicializar en `vendor/sub`, el SHA de
+    /// su gitlink, que no esta en el repo.
+    pub(in crate::migrar) const GITLINK: &str = "1234567890123456789012345678901234567890";
+
+    /// Un commit con el gitlink [`GITLINK`] en `vendor/sub` (IMP-3 de la
+    /// ronda 1 de TASK-186) y su carpeta vacia, como la deja `git clone`
+    /// con un submodulo sin inicializar (sin ella, `status` lo da borrado).
+    pub(in crate::migrar) fn con_submodulo(d: &Carpeta, r: &Path) {
+        std::fs::create_dir_all(r.join("vendor").join("sub")).unwrap();
         sh(
-            &d,
-            &r,
+            d,
+            r,
             &[
                 "update-index",
                 "--add",
                 "--cacheinfo",
-                &format!("160000,{sha},vendor/sub"),
+                &format!("160000,{GITLINK},vendor/sub"),
             ],
         )
         .unwrap();
-        sh(&d, &r, &["commit", "-q", "-m", "submodulo"]).unwrap();
-        let plan = super::super::planificar(&g, &r, None, Some(DECLARADA)).unwrap();
-        assert_eq!(plan.tareas, 2, "{plan:?}");
-        assert!(!plan.ya_migrado);
+        sh(d, r, &["commit", "-q", "-m", "submodulo"]).unwrap();
+    }
+
+    /// C1 de TASK-187e: [`raiz`] relee la historia que dejo `construir` sin
+    /// `git subtree`; con otra base (el trailer no cuadra), con la punta en
+    /// el split o con una rama de formato 2 que no sale de la base, `None`.
+    #[test]
+    fn raiz_relee_la_historia() {
+        let (d, g) = repo_016("raiz");
+        let (r, base, plan, config_2) = preparar(&d, &g);
+        let h = construir(&g, &r, &base, &plan, &config_2).unwrap();
+        let g2 = Git::nuevo().con_entorno(entorno(&d));
+        assert_eq!(
+            raiz(&g2, &r, &base, &h.formato2, &h.rama_formato2).unwrap(),
+            Some(h.clone())
+        );
+        assert!(g2.registro().iter().all(|l| !l.contains("subtree")));
+        let previo = sh(&d, &r, &["rev-parse", "HEAD^"]).unwrap();
+        // Con el trailer de la base pero sobre un split cuyo arbol no es el
+        // de `<base>:tareas`: la raiz no cuadra.
+        let otra_raiz = sh(
+            &d,
+            &r,
+            &[
+                "commit-tree",
+                &format!("{}^{{tree}}", h.aplanado),
+                "-p",
+                &base,
+                "-m",
+                "x",
+                "-m",
+                &trailer(&base),
+            ],
+        )
+        .unwrap();
+        for (b, estado, rama) in [
+            (&base, &otra_raiz, &h.rama_formato2),
+            (&previo, &h.formato2, &h.rama_formato2),
+            (&base, &h.split, &h.rama_formato2),
+            (&base, &h.formato2, &h.formato2),
+            (&base, &"0".repeat(40), &h.rama_formato2),
+        ] {
+            assert_eq!(raiz(&g, &r, b, estado, rama).unwrap(), None, "{estado}");
+        }
     }
 
     /// El hash del plan no cuenta las acciones del estado real (marcador y
diff --git a/crates/tc2/src/migrar/marcador.rs b/crates/tc2/src/migrar/marcador.rs
index 240d030d..8bc0aaf4 100644
--- a/crates/tc2/src/migrar/marcador.rs
+++ b/crates/tc2/src/migrar/marcador.rs
@@ -33,6 +33,11 @@ pub struct Marcador {
     /// conocen (segunda escritura).
     pub formato2: Option<String>,
     pub estado: Option<String>,
+    /// Si la migracion termino de verdad: ese marcador nunca se deshace
+    /// (decision de Carlos en TASK-187e). Lo pone a `true` quien deja la
+    /// migracion puesta (TASK-064c); un marcador sin el campo es `false`.
+    #[serde(default)]
+    pub completa: bool,
 }
 
 /// La ruta del marcador bajo la carpeta comun `comun`.
@@ -114,6 +119,7 @@ mod tests {
             exclude_tareas: true,
             formato2: None,
             estado: None,
+            completa: false,
         };
         m.escribir(&comun).unwrap();
         m.formato2 = Some("c".repeat(40));
@@ -140,4 +146,23 @@ mod tests {
         assert!(!carpeta(&comun).exists());
         borrar_carpeta(&comun).unwrap();
     }
+
+    /// Un marcador de TASK-187d, sin `completa`, se lee con `false`; uno con
+    /// `completa: true` se lee asi.
+    #[test]
+    fn marcador_sin_completa() {
+        let comun = temporal("marcador-sin-completa").unwrap();
+        std::fs::create_dir_all(carpeta(&comun)).unwrap();
+        let viejo = format!(
+            "{{\"version\":1,\"plan\":\"{}\",\"rama\":\"develop\",\"sha\":\"{}\",\"exclude_tareas\":true,\"formato2\":null,\"estado\":null}}",
+            "a".repeat(64),
+            "b".repeat(40)
+        );
+        std::fs::write(ruta(&comun), &viejo).unwrap();
+        let mut m = leer(&comun).unwrap().unwrap();
+        assert!(!m.completa);
+        m.completa = true;
+        m.escribir(&comun).unwrap();
+        assert!(leer(&comun).unwrap().unwrap().completa);
+    }
 }
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-187e/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-187e/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-187e/tarea.md                                    | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/actualizar_proyecto.rs"
````

````
crates/tc2/tests/actualizar_proyecto.rs | 183 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++-----
 1 file changed, 177 insertions(+), 6 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Previo` (crates/tc2/src/migrar/aplicar.rs:115) ~ `previa` (crates/tc2/src/hallazgos/ronda.rs:402), `Previo` (crates/tc2/src/init/inventario.rs:244)
- `clasificar` (crates/tc2/src/migrar/aplicar.rs:130) ~ `planificar` (crates/tc2/src/lote/planificar.rs:98), `planificar` (crates/tc2/src/migrar.rs:491), `Planificar` (crates/tc2/src/plan/operacion.rs:109) y 1 mas
- `reanudar` (crates/tc2/src/migrar/aplicar.rs:158) ~ `reanudar` (crates/tc2/src/git/rama.rs:446)
- `montar` (crates/tc2/src/migrar/aplicar.rs:322) ~ `contar` (crates/tc2/src/doctor/capacidades.rs:388), `montar` (crates/tc2/src/estado/montaje.rs:150), `contar` (crates/tc2/src/estado/pendientes.rs:71)
- `trailer` (crates/tc2/src/migrar/historia.rs:259) ~ `trailers` (crates/tc2/tests/lote.rs:367)
- `raiz` (crates/tc2/src/migrar/historia.rs:270) ~ `raiz` (crates/tc2/src/doctor/recursos.rs:62), `raiz` (crates/tc2/src/estimacion/historico.rs:490)

