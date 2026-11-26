# Peticion de revision — TASK-156 (ronda 1)

- Tarea: TASK-156 — Regla 4D: Alta, importar y regeneracion del ROADMAP
- Rama revisada: fix/task-156-regla-4d-alta-importar-y-regeneracion-de
- Rama base: develop
- Commit revisado (HEAD): a24574eaba8677be87a3238e91e05c0b02996949
- Fecha: 2026-11-26
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-156 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-156/tarea.md
- tareas/03-en-revision/TASK-156/planificacion/
- crates/tc2/src/alta.rs
- crates/tc2/src/ciclo/mod.rs
- crates/tc2/src/config/mod.rs
- crates/tc2/src/hallazgos/orden.rs
- crates/tc2/src/importar/mod.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/plan/mod.rs
- crates/tc2/src/revision/mod.rs
- crates/tc2/src/roadmap/mod.rs
- crates/tc2/src/seleccion/orden.rs
- crates/tc2/src/toma/mod.rs
- crates/tc2/tests/alta.rs
- crates/tc2/tests/config.rs
- crates/tc2/tests/roadmap.rs

## Commits a revisar (git log develop..HEAD)

````
a24574e chore(TASK-156): autorrevision rust-wasm-reviewer
cb2163f chore(TASK-156): resultado y autorrevision
f7e1017 fix(TASK-156): 4D-21 restos de seleccion/orden.rs (A5-10)
af5c088 fix(TASK-156): 4D-20 una sola politica de config de base o suelo con aviso
a5da3b3 fix(TASK-156): 4D-18 una sola lectura de ocupados para new e import
60fcddb fix(TASK-156): 4D-19 una sola transaccion con ROADMAP regenerado
5fc860a chore(TASK-156): tarea en curso
````

## Diff de tu dominio (14 fichero(s) de 14; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/alta.rs b/crates/tc2/src/alta.rs
index 0158b9a..c684177 100644
--- a/crates/tc2/src/alta.rs
+++ b/crates/tc2/src/alta.rs
@@ -632,6 +632,25 @@ fn numero(ruta: &str) -> Option<u32> {
     id.get(PREFIJO.len()..)?.parse().ok()
 }
 
+/// Los IDs con rama `*/task-*` para el alta de `orden` (`new` o `import`,
+/// 4D-18), leidos una vez antes de la transaccion: el ID nuevo queda por
+/// encima de todos (F2-4b). Sin red no se reserva nada: el informe va a
+/// nombre de `orden` y con `pendiente=no`.
+pub fn ocupados_de(
+    g: &crate::git::Git,
+    dir: &std::path::Path,
+    orden: &str,
+) -> Result<BTreeSet<u32>, crate::contrato::Informe> {
+    crate::git::ids_con_rama(g, dir, orden).map_err(|i| {
+        let i = i.renombrado(orden);
+        if i.resultado == crate::contrato::Resultado::Sinred {
+            i.con("pendiente", "no")
+        } else {
+            i
+        }
+    })
+}
+
 /// Siguiente ID: el maximo de las carpetas `TASK-<cifras>` y de los IDs con
 /// rama (`ocupados`) mas uno (cuentan terminadas y descartadas, que no se
 /// borran; los huecos no se rellenan). Adenda de F2-4b al ADR F1-2 punto 3.
diff --git a/crates/tc2/src/ciclo/mod.rs b/crates/tc2/src/ciclo/mod.rs
index 9b944b7..0fc3ac7 100644
--- a/crates/tc2/src/ciclo/mod.rs
+++ b/crates/tc2/src/ciclo/mod.rs
@@ -246,7 +246,7 @@ fn paso_dejar(e: &Entorno<'_>, id: &str, destino: Option<&str>) -> Result<Inform
                     .con("que", m),
             ));
     }
-    let t = e.escribir(op.op());
+    let t = crate::roadmap::transaccion_con_roadmap(e.git, e.dir, e.catalogo, op.op());
     match t.resultado {
         Resultado::Ok | Resultado::SinCambios => {
             let mut i = t;
@@ -313,7 +313,7 @@ pub fn pausa_en(e: &Entorno<'_>, id: &str, reanudar: bool) -> Informe {
         Ok(q) => Pausar::nueva(id, &q, reanudar, e.ahora),
         Err(i) => return como_orden(i, if reanudar { REANUDAR } else { PAUSA }, "id", id),
     };
-    let t = e.escribir(&op);
+    let t = crate::roadmap::transaccion_con_roadmap(e.git, e.dir, e.catalogo, &op);
     let i = con_dueno(t, op.base.dueno.login());
     como_orden(i, op.nombre(), "id", id)
 }
@@ -325,7 +325,7 @@ fn paso_descartar(e: &Entorno<'_>, id: &str, motivo: &str) -> Result<Informe, In
     let principal = git::traer(g, e.dir, DESCARTAR)?;
     let quien = (e.quien)()?;
     let op = Descartar::nueva(id, &quien, motivo, e.ahora);
-    let t = e.escribir(&op);
+    let t = crate::roadmap::transaccion_con_roadmap(e.git, e.dir, e.catalogo, &op);
     match t.resultado {
         // Publicado, o ya descartada (repetir termina de quitar el worktree).
         Resultado::Ok | Resultado::SinCambios => Ok(con_worktree(t, g, &principal, e.dir, id)),
diff --git a/crates/tc2/src/config/mod.rs b/crates/tc2/src/config/mod.rs
index 332ce48..eb9459f 100644
--- a/crates/tc2/src/config/mod.rs
+++ b/crates/tc2/src/config/mod.rs
@@ -542,6 +542,17 @@ pub fn de_base_o_suelo(git: &Git, dir: &Path, orden: &str) -> Result<Config, Inf
     }
 }
 
+/// La politica de lectura de la base que nunca falla (4D-20), para las
+/// ordenes que solo la consultan: la configuracion de la base o, si no se
+/// lee por lo que sea, el [`Config::suelo`] con el aviso
+/// `config-de-base-no-leida` en `avisos`.
+pub fn de_base_o_suelo_con_aviso(git: &Git, dir: &Path, avisos: &mut Vec<String>) -> Config {
+    de_base(git, dir).unwrap_or_else(|_| {
+        avisos.push("config-de-base-no-leida".to_owned());
+        Config::suelo()
+    })
+}
+
 /// Lee la configuracion del arbol de trabajo de `raiz` (F1-8 decision 5:
 /// la orden que se confia y se ejecuta es la del arbol, no la de la base).
 /// `Err` lleva el informe `config rechazada` (sin fichero, `sin-config`), o
diff --git a/crates/tc2/src/hallazgos/orden.rs b/crates/tc2/src/hallazgos/orden.rs
index 3a70158..7cd1c9c 100644
--- a/crates/tc2/src/hallazgos/orden.rs
+++ b/crates/tc2/src/hallazgos/orden.rs
@@ -439,10 +439,7 @@ fn origen_y_config(
     dir: &Path,
 ) -> (Option<u64>, crate::config::Config, Vec<String>) {
     let mut avisos = Vec::new();
-    let config = crate::config::de_base(g, dir).unwrap_or_else(|_| {
-        avisos.push("config-de-base-no-leida".to_owned());
-        crate::config::Config::suelo()
-    });
+    let config = crate::config::de_base_o_suelo_con_aviso(g, dir, &mut avisos);
     let origen = origen
         .or_else(|| config.plataforma.as_ref().and_then(|p| p.revisor_id))
         .filter(|id| *id != 0);
diff --git a/crates/tc2/src/importar/mod.rs b/crates/tc2/src/importar/mod.rs
index 8756787..9d2ab8b 100644
--- a/crates/tc2/src/importar/mod.rs
+++ b/crates/tc2/src/importar/mod.rs
@@ -315,16 +315,9 @@ fn importar_en(
             .unwrap_or_default();
         crate::tarea::texto::slug(&tallo)
     });
-    // Las ramas `*/task-*` una vez, antes de la transaccion (F2-4b).
-    let ocupados = match git::ids_con_rama(g, dir, NOMBRE) {
+    let ocupados = match alta::ocupados_de(g, dir, NOMBRE) {
         Ok(x) => x,
-        Err(i) => {
-            let mut i = i.renombrado(NOMBRE);
-            if i.resultado == Resultado::Sinred {
-                i = i.con("pendiente", "no");
-            }
-            return i;
-        }
+        Err(i) => return i,
     };
     // La historia de `develop` para la estimacion (F3-13), una vez.
     let op = Importar::nuevo(&nombre, sprint, lote.entradas)
@@ -333,10 +326,7 @@ fn importar_en(
     if o.simular {
         return simular(g, dir, &op, parecidas);
     }
-    let personas = crate::roadmap::personas(g, dir);
-    let generar = crate::roadmap::generador(&personas);
-    let c = estado::Contexto::nuevo(g, dir, catalogo, Some(&generar));
-    let mut i = estado::transaccion(&c, &op).renombrado(NOMBRE);
+    let mut i = crate::roadmap::transaccion_con_roadmap(g, dir, catalogo, &op).renombrado(NOMBRE);
     alta::referencia_a_uso(&mut i);
     if i.resultado.es_exito()
         && let Some(p) = op.plan()
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index fd287f0..9c07e54 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -717,26 +717,15 @@ fn orden_new(args: &[String], parecidas: &mut Vec<alta::Parecida>) -> Informe {
         }
     };
     let g = git::Git::nuevo();
-    // Las ramas `*/task-*` se leen una vez, antes de la transaccion: el ID
-    // nuevo queda por encima de todas (F2-4b). Sin red no se reserva nada.
-    let ocupados = match git::ids_con_rama(&g, &dir, alta::NOMBRE) {
+    let ocupados = match alta::ocupados_de(&g, &dir, alta::NOMBRE) {
         Ok(o) => o,
-        Err(i) => {
-            let mut i = i.renombrado(alta::NOMBRE);
-            if i.resultado == Resultado::Sinred {
-                i = i.con("pendiente", "no");
-            }
-            return i;
-        }
+        Err(i) => return i,
     };
     // La historia de `develop` para la estimacion (F3-13), tambien antes.
     let op = alta::Alta::con_entrada(entrada)
         .con_ocupados(ocupados)
         .con_commits(estimacion::commits_de(&g, &dir));
-    let personas = roadmap::personas(&g, &dir);
-    let generar = roadmap::generador(&personas);
-    let c = estado::Contexto::nuevo(&g, &dir, &catalogo, Some(&generar));
-    let mut i = estado::transaccion(&c, &op).renombrado(alta::NOMBRE);
+    let mut i = roadmap::transaccion_con_roadmap(&g, &dir, &catalogo, &op).renombrado(alta::NOMBRE);
     alta::referencia_a_uso(&mut i);
     if i.resultado == Resultado::Ok
         && let (Some(id), Some(rama)) = (op.id(), op.rama())
diff --git a/crates/tc2/src/plan/mod.rs b/crates/tc2/src/plan/mod.rs
index dc8a9ed..bb578aa 100644
--- a/crates/tc2/src/plan/mod.rs
+++ b/crates/tc2/src/plan/mod.rs
@@ -261,7 +261,7 @@ pub fn aprobar_hito_en(e: &Entorno<'_>, hito: u32) -> Informe {
 fn paso_aprobar_hito(e: &Entorno<'_>, hito: u32) -> Result<Informe, Informe> {
     let (op, config) = persona_y_config(e, |q| aprobar::AprobarHito::nueva(hito, q, e.ahora))?;
     let op = op.con_config(&config);
-    let t = e.escribir(&op);
+    let t = crate::roadmap::transaccion_con_roadmap(e.git, e.dir, e.catalogo, &op);
     match t.resultado {
         Resultado::Ok => Ok(t.con_lista("aprobadas", op.aprobadas())),
         Resultado::SinCambios => Ok(t),
@@ -338,7 +338,7 @@ fn persona_y_config<O>(
 fn paso_aprobar(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
     let (op, config) = persona_y_config(e, |q| Aprobar::nueva(id, q, e.ahora))?;
     let op = op.con_config(&config);
-    let t = e.escribir(&op);
+    let t = crate::roadmap::transaccion_con_roadmap(e.git, e.dir, e.catalogo, &op);
     match t.resultado {
         Resultado::Ok | Resultado::SinCambios => Ok(con_seleccion(t, op.roles())),
         _ => Err(con_dueno(t, op.dueno.login())),
@@ -373,7 +373,7 @@ fn paso_pedir_cambios(e: &Entorno<'_>, id: &str, contenido: &str) -> Result<Info
     let quien = (e.quien)()?;
     git::traer(e.git, e.dir, NOMBRE)?;
     let op = PedirCambios::nueva(id, &quien, contenido);
-    let t = e.escribir(&op);
+    let t = crate::roadmap::transaccion_con_roadmap(e.git, e.dir, e.catalogo, &op);
     match t.resultado {
         Resultado::Ok | Resultado::SinCambios => {
             let n = op.ronda().unwrap_or_default();
@@ -414,7 +414,7 @@ fn paso_plan(e: &Entorno<'_>, id: &str, carril: Option<Carril>) -> Result<Inform
     let f = crate::seleccion::orden::fuentes(e.git, e.dir, claude.as_deref(), &[]);
     let op = Planificar::nueva(id, &quien, carril, &config, e.ahora)
         .con_fuentes(f.inventario, f.catalogo);
-    let t = e.escribir(&op);
+    let t = crate::roadmap::transaccion_con_roadmap(e.git, e.dir, e.catalogo, &op);
     match t.resultado {
         Resultado::Ok | Resultado::SinCambios => Ok(con_resumen(t, op.resumen())),
         _ => Err(con_dueno(t, op.dueno.login())),
@@ -432,7 +432,7 @@ fn paso_guardar(
     let Some(op) = Guardar::nueva(id, &quien, destino, contenido) else {
         return Err(uso("destino-invalido"));
     };
-    let t = e.escribir(&op);
+    let t = crate::roadmap::transaccion_con_roadmap(e.git, e.dir, e.catalogo, &op);
     match t.resultado {
         Resultado::Ok | Resultado::SinCambios => Ok(t),
         _ => Err(con_dueno(t, op.dueno.login())),
diff --git a/crates/tc2/src/revision/mod.rs b/crates/tc2/src/revision/mod.rs
index 509cdec..4dcb069 100644
--- a/crates/tc2/src/revision/mod.rs
+++ b/crates/tc2/src/revision/mod.rs
@@ -205,10 +205,7 @@ fn paso(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
     let sondeo = Revisar::nueva(id, &quien, ahora);
     if let Err(f) = sondeo.aplicar(&vista) {
         let i = f.informe(NOMBRE);
-        return Err(match sondeo.dueno.login() {
-            Some(l) if i.resultado == Resultado::Rechazada => i.con("asignado", l),
-            _ => i,
-        });
+        return Err(estado::con_dueno(i, sondeo.dueno.login()));
     }
     let (t, cuerpo) = estado::tarea_de(&vista, id).map_err(|f| f.informe(NOMBRE))?;
     // 3. La rama, contra `develop` (D3) y con su worktree.
@@ -256,9 +253,9 @@ fn paso(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
     // ronda anterior): despues del push el PR apunta al commit nuevo y ese
     // check ya no se lee por el PR.
     let p = (e.conectar)()?;
-    let personas = crate::roadmap::personas(g, dir);
-    let generar = crate::roadmap::generador(&personas);
-    let ctx = estado::Contexto::nuevo(g, dir, e.base.catalogo, Some(&generar));
+    let escribir = |op: &dyn estado::Operacion| {
+        crate::roadmap::transaccion_con_roadmap(g, dir, e.base.catalogo, op)
+    };
     let revisor = config::de_base(g, &principal)
         .ok()
         .and_then(|c| c.plataforma)
@@ -276,7 +273,7 @@ fn paso(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
             "ok" | "fallo"
         )
     {
-        previo = guardar_informe(p.as_ref(), &ctx, (id, &quien), abierto.numero, origen)
+        previo = guardar_informe(p.as_ref(), &escribir, (id, &quien), abierto.numero, origen)
             .map_err(|i| con_pr(i, abierto.numero))?;
     }
     let publicado = publicar(
@@ -297,15 +294,14 @@ fn paso(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
         senales: sel.senales.clone(),
         avisos: sel.avisos.clone(),
     });
-    let tr = estado::transaccion(&ctx, &op);
+    let tr = escribir(&op);
     match tr.resultado {
         Resultado::Ok | Resultado::SinCambios => {}
         _ => {
-            let mut tr = tr.con("rama", rama.as_str()).con("pr", pr);
-            if let Some(l) = op.dueno.login() {
-                tr = tr.con("asignado", l);
-            }
-            return Err(tr);
+            return Err(estado::con_dueno(
+                tr.con("rama", rama.as_str()).con("pr", pr),
+                op.dueno.login(),
+            ));
         }
     }
     // 7. `revision-ia`, leido con el agente.
@@ -314,7 +310,7 @@ fn paso(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
     let mut leido_tras_push: Option<Option<Guardado>> = None;
     if let (Some(origen), "ok" | "fallo") = (origen, ria) {
         leido_tras_push = Some(
-            guardar_informe(p.as_ref(), &ctx, (id, &quien), publicado.pr, origen)
+            guardar_informe(p.as_ref(), &escribir, (id, &quien), publicado.pr, origen)
                 .map_err(|i| con_pr(i, publicado.pr))?,
         );
     }
@@ -386,7 +382,7 @@ impl Guardado {
 /// pudo leer (o su titulo no es de tc2); `Err` si la escritura fallo.
 fn guardar_informe(
     p: &dyn Plataforma,
-    ctx: &estado::Contexto<'_>,
+    escribir: &dyn Fn(&dyn estado::Operacion) -> Informe,
     (id, quien): (&str, &crate::identidad::Quien),
     pr: u64,
     origen: u64,
@@ -406,16 +402,11 @@ fn guardar_informe(
         return Ok(None);
     };
     let op = GuardarRevision::nueva(id, quien, &informe);
-    let gr = estado::transaccion(ctx, &op);
+    let gr = escribir(&op);
     let escrito = match gr.resultado {
         Resultado::Ok => true,
         Resultado::SinCambios => false,
-        _ => {
-            return Err(match op.dueno.login() {
-                Some(l) => gr.con("asignado", l),
-                None => gr,
-            });
-        }
+        _ => return Err(estado::con_dueno(gr, op.dueno.login())),
     };
     Ok(Some(Guardado {
         veredicto: informe.veredicto.texto(),
@@ -451,10 +442,7 @@ pub fn seleccion_de(
     let f = seleccion::orden::fuentes(g, principal, claude, &[]);
     avisos.extend(f.avisos.iter().cloned());
     let (carril, r) = seleccion::orden::de_tarea(t, cuerpo);
-    let cfg = config::de_base(g, principal).unwrap_or_else(|_| {
-        avisos.push("config-de-base-no-leida".to_owned());
-        config::Config::suelo()
-    });
+    let cfg = config::de_base_o_suelo_con_aviso(g, principal, &mut avisos);
     let ctx = seleccion::Contexto {
         carril,
         complejidad: Some(seleccion::orden::complejidad(&r)),
diff --git a/crates/tc2/src/roadmap/mod.rs b/crates/tc2/src/roadmap/mod.rs
index 4c2f7e7..5bba398 100644
--- a/crates/tc2/src/roadmap/mod.rs
+++ b/crates/tc2/src/roadmap/mod.rs
@@ -103,6 +103,23 @@ pub fn generador(personas: &Personas) -> impl Fn(&dyn Estado) -> Result<String,
     move |e: &dyn Estado| de_estado(e, personas)
 }
 
+/// `op` por el punto unico de escritura con el `ROADMAP.md` regenerado en
+/// el mismo commit (4D-19): las personas de la base y su [`generador`]. Lo
+/// usan todas las ordenes que escriben la rama de estado.
+pub fn transaccion_con_roadmap(
+    g: &Git,
+    dir: &Path,
+    catalogo: Catalogo<'_>,
+    op: &dyn Operacion,
+) -> Informe {
+    let personas = personas(g, dir);
+    let generar = generador(&personas);
+    estado::transaccion(
+        &estado::Contexto::nuevo(g, dir, catalogo, Some(&generar)),
+        op,
+    )
+}
+
 /// El `ROADMAP.md` de `estado`: generado alrededor de su zona manual (o la
 /// de por defecto), o el que hay tal cual si su zona esta rota (D3).
 pub fn de_estado(estado: &dyn Estado, personas: &Personas) -> Result<String, Fallo> {
@@ -498,7 +515,7 @@ pub fn escribir_en(g: &Git, dir: &Path, catalogo: Catalogo<'_>) -> Informe {
         Ok(r) => r,
         Err(i) => return i.renombrado(NOMBRE),
     };
-    let (personas, mut avisos) = personas_con_avisos(g, dir);
+    let (_, mut avisos) = personas_con_avisos(g, dir);
     let mut preparado = None;
     let mut editada = false;
     let op = match (lectura, carpeta.as_deref()) {
@@ -518,9 +535,7 @@ pub fn escribir_en(g: &Git, dir: &Path, catalogo: Catalogo<'_>) -> Informe {
         }
         _ => Regenerar::nueva(),
     };
-    let generar = generador(&personas);
-    let c = estado::Contexto::nuevo(g, dir, catalogo, Some(&generar));
-    let mut i = estado::transaccion(&c, &op).renombrado(NOMBRE);
+    let mut i = transaccion_con_roadmap(g, dir, catalogo, &op).renombrado(NOMBRE);
     if let (Some(p), Some(carpeta)) = (&preparado, carpeta.as_deref())
         && i.resultado != Resultado::Ok
         && let Err(e) = restaurar_indice(g, carpeta, p)
diff --git a/crates/tc2/src/seleccion/orden.rs b/crates/tc2/src/seleccion/orden.rs
index 17a5386..0fa0fd0 100644
--- a/crates/tc2/src/seleccion/orden.rs
+++ b/crates/tc2/src/seleccion/orden.rs
@@ -239,6 +239,23 @@ fn tabla_ilegible(comando: &str, error: String) -> Informe {
         .diagnostico(Mensaje::nuevo(&txt::TABLA_ILEGIBLE).con("error", error))
 }
 
+/// El informe de error de `comando` si `ruta` no se lee (o no se escribe).
+fn no_se_lee(comando: &str, ruta: &str, error: String) -> Informe {
+    Informe::nuevo(comando, Resultado::Error).diagnostico(
+        Mensaje::nuevo(&txt::NO_SE_LEE)
+            .con("ruta", ruta)
+            .con("error", error),
+    )
+}
+
+/// El texto de `ruta` hasta [`TOPE_RUTAS`] bytes (con `U+FFFD`), o el
+/// informe [`no_se_lee`] de `comando` si no se lee o pasa del tope.
+fn leer_con_tope(comando: &str, ruta: &str) -> Result<String, Informe> {
+    crate::lectura::texto_con_tope_lossy(Path::new(ruta), TOPE_RUTAS)
+        .map_err(|x| no_se_lee(comando, ruta, x.to_string()))?
+        .ok_or_else(|| no_se_lee(comando, ruta, format!("mas de {TOPE_RUTAS} bytes")))
+}
+
 /// La complejidad de la seleccion: la mayor entre la declarada y la
 /// heuristica (F1-15 decision 1).
 pub fn complejidad(r: &heuristica::Resolucion) -> &'static str {
@@ -408,23 +425,14 @@ pub fn orden(a: &[String], e: &Entorno<'_>) -> Informe {
 
 fn paso(a: &[String], e: &Entorno<'_>) -> Result<Informe, Informe> {
     let a = args(a)?;
-    let fallo_lectura = |ruta: &str, error: String| {
-        Informe::nuevo(NOMBRE, Resultado::Error).diagnostico(
-            Mensaje::nuevo(&txt::NO_SE_LEE)
-                .con("ruta", ruta)
-                .con("error", error),
-        )
-    };
     let texto = match a.rutas.as_deref() {
         Some("-") => {
             let b = (e.stdin)()
-                .map_err(|x| fallo_lectura("-", x.to_string()))?
-                .ok_or_else(|| fallo_lectura("-", format!("mas de {TOPE_RUTAS} bytes")))?;
-            String::from_utf8(b).map_err(|x| fallo_lectura("-", x.to_string()))?
+                .map_err(|x| no_se_lee(NOMBRE, "-", x.to_string()))?
+                .ok_or_else(|| no_se_lee(NOMBRE, "-", format!("mas de {TOPE_RUTAS} bytes")))?;
+            String::from_utf8(b).map_err(|x| no_se_lee(NOMBRE, "-", x.to_string()))?
         }
-        Some(f) => crate::lectura::texto_con_tope_lossy(Path::new(f), TOPE_RUTAS)
-            .map_err(|x| fallo_lectura(f, x.to_string()))?
-            .ok_or_else(|| fallo_lectura(f, format!("mas de {TOPE_RUTAS} bytes")))?,
+        Some(f) => leer_con_tope(NOMBRE, f)?,
         None => return Err(uso("sin-rutas")),
     };
     let rutas = separar_rutas(&texto, a.nul);
@@ -432,10 +440,7 @@ fn paso(a: &[String], e: &Entorno<'_>) -> Result<Informe, Informe> {
     let mut avisos = f.avisos.clone();
     let mut carril = Carril::Funcionalidad;
     let mut cx: Option<String> = None;
-    let config = crate::config::de_base(e.git, e.dir).unwrap_or_else(|_| {
-        avisos.push("config-de-base-no-leida".to_owned());
-        crate::config::Config::suelo()
-    });
+    let config = crate::config::de_base_o_suelo_con_aviso(e.git, e.dir, &mut avisos);
     let mut doms = dominios_de(None, &rutas, &config).map_err(|x| tabla_ilegible(NOMBRE, x))?;
     if let Some(id) = &a.tarea {
         let leida = crate::estado::leer(e.git, e.dir)
@@ -482,10 +487,7 @@ fn paso(a: &[String], e: &Entorno<'_>) -> Result<Informe, Informe> {
         &f.inventario,
         &ctx,
     )
-    .map_err(|x| {
-        Informe::nuevo(NOMBRE, Resultado::Error)
-            .diagnostico(Mensaje::nuevo(&txt::TABLA_ILEGIBLE).con("error", x))
-    })?;
+    .map_err(|x| tabla_ilegible(NOMBRE, x))?;
     avisos.append(&mut s.avisos);
     s.avisos = avisos;
     let mut i = con_seleccion(Informe::nuevo(NOMBRE, Resultado::Ok), &s)
@@ -496,13 +498,13 @@ fn paso(a: &[String], e: &Entorno<'_>) -> Result<Informe, Informe> {
         let (estado, seccion) = informe_revisor(inf, artefacto);
         if let Some(texto) = seccion {
             std::fs::write(sec, texto)
-                .map_err(|x| fallo_lectura(&sec.display().to_string(), x.to_string()))?;
+                .map_err(|x| no_se_lee(NOMBRE, &sec.display().to_string(), x.to_string()))?;
         }
         i = i.con("informe", estado);
     }
     if let Some(d) = &a.detalle {
         std::fs::write(d, detalle(&s, &f.catalogo))
-            .map_err(|x| fallo_lectura(&d.display().to_string(), x.to_string()))?;
+            .map_err(|x| no_se_lee(NOMBRE, &d.display().to_string(), x.to_string()))?;
     }
     Ok(i)
 }
@@ -560,20 +562,9 @@ fn paso_seleccion(a: &[String], e: &Entorno<'_>) -> Result<Informe, Informe> {
             _ => return Err(uso_seleccion("argumento-desconocido")),
         }
     }
-    let error = |ruta: &str, err: String| {
-        Informe::nuevo(SELECCION, Resultado::Error).diagnostico(
-            Mensaje::nuevo(&txt::NO_SE_LEE)
-                .con("ruta", ruta)
-                .con("error", err),
-        )
-    };
     let (t, c) = match (&fichero, &id) {
-        (Some(f), _) => {
-            let texto = crate::lectura::texto_con_tope_lossy(Path::new(f), TOPE_RUTAS)
-                .map_err(|x| error(f, x.to_string()))?
-                .ok_or_else(|| error(f, format!("mas de {TOPE_RUTAS} bytes")))?;
-            tarea_de_fichero(&texto).map_err(|x| error(f, x))?
-        }
+        (Some(f), _) => tarea_de_fichero(&leer_con_tope(SELECCION, f)?)
+            .map_err(|x| no_se_lee(SELECCION, f, x))?,
         (None, Some(id)) => {
             let v = crate::estado::leer(e.git, e.dir).map_err(|i| i.renombrado(SELECCION))?;
             crate::estado::tarea_de(&v, id).map_err(|f| f.informe(SELECCION))?
@@ -581,20 +572,12 @@ fn paso_seleccion(a: &[String], e: &Entorno<'_>) -> Result<Informe, Informe> {
         (None, None) => return Err(uso_seleccion("sin-tarea")),
     };
     let rutas = match &rutas_f {
-        Some(f) => separar_rutas(
-            &crate::lectura::texto_con_tope_lossy(Path::new(f), TOPE_RUTAS)
-                .map_err(|x| error(f, x.to_string()))?
-                .ok_or_else(|| error(f, format!("mas de {TOPE_RUTAS} bytes")))?,
-            false,
-        ),
+        Some(f) => separar_rutas(&leer_con_tope(SELECCION, f)?, false),
         None => Vec::new(),
     };
     let f = fuentes(e.git, e.dir, e.claude, &[]);
     let mut avisos = f.avisos.clone();
-    let config = crate::config::de_base(e.git, e.dir).unwrap_or_else(|_| {
-        avisos.push("config-de-base-no-leida".to_owned());
-        crate::config::Config::suelo()
-    });
+    let config = crate::config::de_base_o_suelo_con_aviso(e.git, e.dir, &mut avisos);
     let (carril, r) = de_tarea(&t, &c);
     let cx = complejidad(&r);
     let n = carril.roles_diseno(r.roles, &t.tipo, &config);
diff --git a/crates/tc2/src/toma/mod.rs b/crates/tc2/src/toma/mod.rs
index 59c0b00..5e2d4f7 100644
--- a/crates/tc2/src/toma/mod.rs
+++ b/crates/tc2/src/toma/mod.rs
@@ -65,17 +65,6 @@ pub struct Entorno<'a> {
     pub ahora: u64,
 }
 
-impl Entorno<'_> {
-    /// La operacion por el punto unico de escritura, con el `ROADMAP.md`
-    /// regenerado en el mismo commit (A8-09).
-    pub(crate) fn escribir(&self, op: &dyn Operacion) -> Informe {
-        let personas = crate::roadmap::personas(self.git, self.dir);
-        let generar = crate::roadmap::generador(&personas);
-        let ctx = estado::Contexto::nuevo(self.git, self.dir, self.catalogo, Some(&generar));
-        estado::transaccion(&ctx, op)
-    }
-}
-
 /// `start TASK-NNN` (sin `--json`, que quita `lib.rs`).
 pub fn orden(args: &[String], e: &Entorno<'_>) -> Informe {
     orden_con_solape(args, e).0
@@ -188,7 +177,7 @@ fn paso(e: &Entorno<'_>, id: &str, s: &mut Option<Solape>) -> Result<Informe, In
     let commits = crate::estimacion::commits_de(g, &principal);
     let leido = commits.leido();
     let op = Tomar::nueva(id, &quien, e.ahora).con_commits(commits);
-    let t = e.escribir(&op);
+    let t = crate::roadmap::transaccion_con_roadmap(e.git, e.dir, e.catalogo, &op);
     match t.resultado {
         Resultado::Ok => {
             let commit = t.valor("commit").map(str::to_owned);
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-156/tarea.md                                                           | 40 ----------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-156/planificacion/brainstorm/peticion-unificador-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-156/planificacion/plan-final.md                       |  0
 tareas/02-en-curso/TASK-156/tarea.md                                                            | 79 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 79 insertions(+), 40 deletions(-)
````

## Tests del diff (3 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/alta.rs" ":(literal)crates/tc2/tests/config.rs" ":(literal)crates/tc2/tests/roadmap.rs"
````

````
crates/tc2/tests/alta.rs    | 21 +++++++++++++++++++++
 crates/tc2/tests/config.rs  | 12 ++++++++++++
 crates/tc2/tests/roadmap.rs | 16 ++++++++++++++++
 3 files changed, 49 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `no_se_lee` (crates/tc2/src/seleccion/orden.rs:243) ~ `no_se_lee` (crates/tc2/src/lectura.rs:32)

