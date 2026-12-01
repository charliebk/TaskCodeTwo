# Peticion de revision — TASK-172a (ronda 1)

- Tarea: TASK-172a — pausa con worktree, push, nota y reanudar (parte a de TASK-172)
- Rama revisada: feature/task-172-f3-14-parar-una-tarea-guardando-todos-su
- Rama base: develop
- Commit revisado (HEAD): 074f8730530895893cf61d1d42011803605a013c
- Fecha: 2026-12-01
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-172a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-172a/tarea.md
- tareas/03-en-revision/TASK-172a/planificacion/
- crates/tc2/src/ciclo/mod.rs
- crates/tc2/src/ciclo/operacion.rs
- crates/tc2/src/git/guardar.rs
- crates/tc2/src/git/mod.rs
- crates/tc2/src/git/remoto.rs
- crates/tc2/src/i18n/catalogo/ciclo.rs
- crates/tc2/src/i18n/catalogo/git.rs
- crates/tc2/src/tarea/cuerpo.rs
- crates/tc2/src/tarea/mod.rs
- crates/tc2/tests/ciclo.rs
- crates/tc2/tests/progreso.rs

## Commits a revisar (git log develop..HEAD)

````
074f8730 docs(TASK-172a): autorrevision
6cbb7f58 feat(TASK-172a): tc2 pausa guarda el worktree en un commit de trabajo, lo publica y anota nota y SHA; reanudar lo restaura
48a6c407 chore(TASK-172a): tarea en curso
````

## Diff de tu dominio (11 fichero(s) de 11; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/ciclo/mod.rs b/crates/tc2/src/ciclo/mod.rs
index 4c47dda9..2b7e7d9a 100644
--- a/crates/tc2/src/ciclo/mod.rs
+++ b/crates/tc2/src/ciclo/mod.rs
@@ -16,6 +16,14 @@
 //! - `pausa [--json] TASK-NNN` y `reanudar [--json] TASK-NNN`: quien la
 //!   lanza y la fila por la transaccion; sin red quedan pendientes y la
 //!   siguiente transaccion con red las publica (D4, ADR F1-2 punto 5).
+//!   Desde TASK-172a, `pausa [--json] TASK-NNN [--nota "<texto>"]` guarda
+//!   antes todo el trabajo del worktree de la tarea en un commit de su rama
+//!   ([`git::guardar_todo`], que falla cerrado ante secretos, ficheros
+//!   grandes o un estado roto) y lo publica sin force; la fila lleva el
+//!   commit y la nota en `## Retomada`. Sin red el commit queda en local
+//!   (`push=pendiente`) y lo publica la siguiente `pausa` o `reanudar` con
+//!   red. `reanudar` exige ese commit en la rama local o en `origin`,
+//!   recupera rama y worktree y dice fase y nota.
 //!
 //! - `liberar [--json] TASK-NNN` y `reasignar [--json] TASK-NNN <login>`
 //!   (F3-10, RR-12): como `descartar`, `fetch` completo (exigen red), quien
@@ -37,16 +45,16 @@ pub mod operacion;
 
 use std::path::Path;
 
-use crate::contrato::{Informe, Resultado};
+use crate::contrato::{Informe, Resultado, corto};
 use crate::estado::{self, Operacion, como_orden, con_arreglo, con_dueno};
 use crate::git::{self, Git};
 use crate::i18n::catalogo::ciclo as txt;
 use crate::i18n::{Mensaje, Texto};
-use crate::tarea::Asignado;
+use crate::tarea::{Asignado, EN_REVISION, Retomada};
 use crate::toma::Entorno;
 
 pub use liberar::{DIAS_POR_DEFECTO, Dejar, LIBERAR, Liberar, REASIGNAR, Reasignar};
-pub use operacion::{DESCARTAR, Descartar, MOTIVO_MAX, Pausar, motivo_valido};
+pub use operacion::{DESCARTAR, Descartar, MOTIVO_MAX, Pausar, motivo_valido, nota_valida};
 
 /// Reconstruye una operacion de este modulo desde su anotacion (para el
 /// catalogo): las de [`operacion`] y las de [`liberar`].
@@ -86,7 +94,13 @@ pub fn orden_descartar(args: &[String], e: &Entorno<'_>) -> Informe {
     }
 }
 
-/// `pausa TASK-NNN` o, con `reanudar`, `reanudar TASK-NNN`.
+/// Opcion de `pausa` con la nota de retomada (TASK-172a).
+pub const OPCION_NOTA: &str = "--nota";
+
+/// `pausa TASK-NNN [--nota "<texto>"]` o, con `reanudar`, `reanudar
+/// TASK-NNN`. Una nota vacia, con saltos de linea, caracteres de control o
+/// `|`, o de mas de [`MOTIVO_MAX`] caracteres, `uso motivo=nota-invalida`
+/// sin leer ni escribir nada.
 pub fn orden_pausa(args: &[String], reanudar: bool, e: &Entorno<'_>) -> Informe {
     let (nombre, m): (&str, &'static Texto) = if reanudar {
         (REANUDAR, &txt::USO_REANUDAR)
@@ -94,9 +108,21 @@ pub fn orden_pausa(args: &[String], reanudar: bool, e: &Entorno<'_>) -> Informe
         (PAUSA, &txt::USO_PAUSA)
     };
     match args {
-        [id] if crate::tarea::id_valido(id) => pausa_en(e, id, reanudar),
-        [_] => uso(nombre, "id-invalido", m),
         [] => uso(nombre, "sin-id", m),
+        [id, ..] if !crate::tarea::id_valido(id) => uso(nombre, "id-invalido", m),
+        [id] => pausa_en(e, id, reanudar, None),
+        [_, o] if !reanudar && o == OPCION_NOTA => uso(nombre, "sin-nota", m),
+        [id, o, nota] if !reanudar && o == OPCION_NOTA => {
+            if nota_valida(nota) {
+                pausa_en(e, id, false, Some(nota))
+            } else {
+                uso(
+                    nombre,
+                    "nota-invalida",
+                    Mensaje::nuevo(&txt::NOTA_INVALIDA).con("max", MOTIVO_MAX.to_string()),
+                )
+            }
+        }
         _ => uso(nombre, "argumentos-de-mas", m),
     }
 }
@@ -305,15 +331,242 @@ pub fn descartar_en(e: &Entorno<'_>, id: &str, motivo: &str) -> Informe {
     como_orden(i, DESCARTAR, "id", id)
 }
 
-/// `pausa` (o `reanudar`) de la tarea `id` en el repo de `e`.
-pub fn pausa_en(e: &Entorno<'_>, id: &str, reanudar: bool) -> Informe {
-    let op = match (e.quien)() {
-        Ok(q) => Pausar::nueva(id, &q, reanudar, e.ahora),
-        Err(i) => return como_orden(i, if reanudar { REANUDAR } else { PAUSA }, "id", id),
+/// `pausa` (o `reanudar`) de la tarea `id` en el repo de `e`; la pausa, con
+/// la nota de retomada `nota` (ya validada, [`nota_valida`]).
+pub fn pausa_en(e: &Entorno<'_>, id: &str, reanudar: bool, nota: Option<&str>) -> Informe {
+    let (nombre, paso) = if reanudar {
+        (REANUDAR, paso_reanudar(e, id))
+    } else {
+        (PAUSA, paso_pausa(e, id, nota))
     };
-    let t = crate::roadmap::transaccion_con_roadmap(e.git, e.dir, e.catalogo, &op);
+    let i = match paso {
+        Ok(i) | Err(i) => i,
+    };
+    como_orden(i, nombre, "id", id)
+}
+
+/// Mensaje del commit de trabajo de `tc2 pausa` (TASK-172a): reconocible en
+/// la historia de la rama (y en `develop` si la plataforma no aplasta).
+fn mensaje_de_trabajo(id: &str) -> String {
+    format!("wip({id}): trabajo guardado por tc2 pausa")
+}
+
+/// El trabajo del worktree de la tarea que guardo `pausa` (TASK-172a).
+struct Trabajo {
+    /// SHA completo de la punta de la rama tras guardar.
+    commit: String,
+    /// Si hubo commit de trabajo (si no, el worktree ya estaba limpio).
+    guardado: bool,
+    /// Punta antes de guardar: la que vio la revision, si estaba en ella.
+    antes: String,
+    /// Como acabo el push de la rama.
+    push: Resultado,
+}
+
+impl Trabajo {
+    /// La linea de la pausa con `trabajo=guardado|limpio`, `trabajo-commit=`
+    /// y `push=`; en revision y con commit nuevo, `revision=desfasada` y el
+    /// commit revisado (`revisado=`).
+    fn en(&self, i: Informe, en_revision: bool) -> Informe {
+        let mut i = i
+            .con("trabajo", if self.guardado { "guardado" } else { "limpio" })
+            .con("trabajo-commit", corto(&self.commit))
+            .con("push", valor_push(self.push));
+        if self.guardado && en_revision {
+            i = i
+                .con("revision", "desfasada")
+                .con("revisado", corto(&self.antes));
+        }
+        i
+    }
+}
+
+/// `push=` de la linea: `ok`, `al-dia`, `pendiente` (sin red: lo publica la
+/// siguiente `pausa` o `reanudar` con red) o el resultado del fallo
+/// (`rechazada`, `denegada`, `error`).
+fn valor_push(r: Resultado) -> &'static str {
+    match r {
+        Resultado::Ok => "ok",
+        Resultado::SinCambios => "al-dia",
+        Resultado::Sinred => "pendiente",
+        otro => otro.texto(),
+    }
+}
+
+/// Guarda todo el trabajo del worktree `wt` en un commit de su rama
+/// ([`git::guardar_todo`]) y la publica sin force ([`git::push`]). Un
+/// rechazo de `guardar_todo` corta sin escribir nada; un push que falla no:
+/// el commit queda en local y se dice en `push=`.
+fn guardar_trabajo(g: &Git, wt: &Path, id: &str) -> Result<Trabajo, Informe> {
+    let antes = git::commit_de(g, wt, PAUSA, "HEAD")?.unwrap_or_default();
+    let guardado = git::guardar_todo(g, wt, &mensaje_de_trabajo(id));
+    let guardado = match guardado.resultado {
+        Resultado::Ok => true,
+        Resultado::SinCambios => false,
+        _ => return Err(guardado.renombrado(PAUSA)),
+    };
+    let commit = git::commit_de(g, wt, PAUSA, "HEAD")?.unwrap_or_default();
+    let push = git::push(g, wt, &git::ESPERAS_PUSH).resultado;
+    Ok(Trabajo {
+        commit,
+        guardado,
+        antes,
+        push,
+    })
+}
+
+/// `pausa` (TASK-172a): con worktree de la tarea en este clon, primero la
+/// pausa en seco sobre el estado conocido (sus rechazos, sin tocar nada),
+/// despues el trabajo guardado y publicado, y por ultimo la fila con la
+/// retomada (commit y nota) por la transaccion. Sin worktree, solo la fila.
+fn paso_pausa(e: &Entorno<'_>, id: &str, nota: Option<&str>) -> Result<Informe, Informe> {
+    let g = e.git;
+    let quien = (e.quien)()?;
+    let wt = git::localizar_principal(g, e.dir)?
+        .join(git::CARPETA_WORKTREES)
+        .join(id);
+    let mut trabajo = None;
+    let mut en_revision = false;
+    if wt.is_dir() {
+        let vista = estado::leer(g, e.dir)?;
+        let seco = Pausar::nueva(id, &quien, false, e.ahora);
+        if let Err(f) = seco.aplicar(&vista) {
+            return Err(con_dueno(f.informe(PAUSA), seco.base.dueno.login()));
+        }
+        en_revision = estado::tarea_de(&vista, id).is_ok_and(|(t, _)| t.estado == EN_REVISION);
+        trabajo = Some(guardar_trabajo(g, &wt, id)?);
+    }
+    let op = Pausar::nueva(id, &quien, false, e.ahora).con_retomada(Retomada {
+        commit: trabajo.as_ref().map(|t| t.commit.clone()),
+        nota: nota.map(str::to_owned),
+    });
+    let t = crate::roadmap::transaccion_con_roadmap(g, e.dir, e.catalogo, &op);
     let i = con_dueno(t, op.base.dueno.login());
-    como_orden(i, op.nombre(), "id", id)
+    Ok(match &trabajo {
+        Some(tr) => tr.en(i, en_revision),
+        None => i,
+    })
+}
+
+/// `reanudar` (TASK-172a): si la pausa dejo commit de trabajo, falla cerrado
+/// antes de escribir si no esta ni en la rama local ni en `origin`
+/// ([`commit_disponible`]); despues la fila por la transaccion y, levantada
+/// una pausa, `fase=` y `nota=` en la linea, la rama y el worktree que
+/// falten ([`git::reanudar`]) y el push pendiente de la rama.
+fn paso_reanudar(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
+    let g = e.git;
+    let quien = (e.quien)()?;
+    // La pausa publicada mas reciente: otra persona puede reanudar en otro
+    // clon. Sin red, lo ultimo traido.
+    let (vista, _) = estado::leer_fresco(g, e.dir, e.ahora)?;
+    let previa = estado::tarea_de(&vista, id)
+        .ok()
+        .filter(|(_, c)| c.en_pausa());
+    let retomada = previa
+        .as_ref()
+        .and_then(|(_, c)| c.retomada())
+        .unwrap_or_default();
+    let rama = previa.as_ref().and_then(|(t, _)| t.rama.clone());
+    if let (Some(sha), Some(rama)) = (&retomada.commit, &rama) {
+        commit_disponible(g, e.dir, rama, sha)?;
+    }
+    let op = Pausar::nueva(id, &quien, true, e.ahora);
+    let t = crate::roadmap::transaccion_con_roadmap(g, e.dir, e.catalogo, &op);
+    let mut i = con_dueno(t, op.base.dueno.login());
+    // La pausa levantada: con `ok`, la que acaba de leer la transaccion (si
+    // la pausa era una pendiente de este clon sin publicar, no estaba en lo
+    // traido antes); `## Retomada` sigue tras la fila `reanudar`. Sin red,
+    // la de antes.
+    let levantada = match i.resultado {
+        Resultado::Ok => estado::leer(g, e.dir)
+            .ok()
+            .and_then(|v| estado::tarea_de(&v, id).ok()),
+        Resultado::Sinred => previa,
+        _ => None,
+    };
+    let Some((t, c)) = levantada else {
+        return Ok(i);
+    };
+    let retomada = c.retomada().unwrap_or_default();
+    let rama = t.rama.clone();
+    i = i.con("fase", t.estado.as_str());
+    if let Some(n) = &retomada.nota {
+        i = i.con("nota", n.as_str());
+    }
+    Ok(match (&retomada.commit, &rama) {
+        (Some(_), Some(rama)) => con_rama_recuperada(i, g, e.dir, id, rama),
+        _ => i,
+    })
+}
+
+/// Falla cerrado si el commit de trabajo `sha` de la pausa no esta en la
+/// rama local `rama` ni en `origin/<rama>` (TASK-172a): reanudar sin el
+/// seguiria encima de un trabajo que no esta. Si esta en `origin` pero la
+/// rama local existe sin el, tambien (`rama-local-atrasada`: lo trae `tc2
+/// actualizar-rama`). Sin red y sin el commit en local, el `sinred` del
+/// `fetch`. Nada se escribe.
+fn commit_disponible(g: &Git, dir: &Path, rama: &str, sha: &str) -> Result<(), Informe> {
+    let principal = git::localizar_principal(g, dir)?;
+    let contiene = |referencia: &str| -> Result<bool, Informe> {
+        Ok(git::commit_de(g, &principal, REANUDAR, sha)?.is_some()
+            && git::commit_de(g, &principal, REANUDAR, referencia)?.is_some()
+            && git::es_ancestro(g, &principal, REANUDAR, sha, referencia)?)
+    };
+    let local = format!("refs/heads/{rama}");
+    if contiene(&local)? {
+        return Ok(());
+    }
+    git::traer(g, dir, REANUDAR)?;
+    let rechazo = |motivo: &str, m: &'static Texto| {
+        Err(Informe::nuevo(REANUDAR, Resultado::Rechazada)
+            .con("motivo", motivo)
+            .con("commit", corto(sha))
+            .diagnostico(
+                Mensaje::nuevo(m)
+                    .con("commit", corto(sha))
+                    .con("rama", rama),
+            ))
+    };
+    if !contiene(&format!("refs/remotes/{}/{rama}", git::REMOTO))? {
+        return rechazo("commit-no-publicado", &txt::COMMIT_NO_PUBLICADO);
+    }
+    if git::commit_de(g, &principal, REANUDAR, &local)?.is_some() {
+        return rechazo("rama-local-atrasada", &txt::RAMA_LOCAL_ATRASADA);
+    }
+    Ok(())
+}
+
+/// Tras reanudar una pausa con commit de trabajo: la rama y el worktree de
+/// la tarea en este clon ([`git::reanudar`] crea lo que falte:
+/// `worktree=recuperado`; si no puede, `worktree=no-recuperado` con
+/// `worktree-motivo=`) y el push de la rama que quedo pendiente (`push=`).
+fn con_rama_recuperada(i: Informe, g: &Git, dir: &Path, id: &str, rama: &str) -> Informe {
+    let no_recuperado = |i: Informe, motivo: &str| {
+        i.con("worktree", "no-recuperado")
+            .con("worktree-motivo", motivo)
+    };
+    let Some((tipo, slug)) = git::partes_de_rama(id, rama) else {
+        return no_recuperado(i, "rama-invalida");
+    };
+    let r = git::reanudar(g, dir, id, &tipo, &slug);
+    let i = match r.resultado {
+        Resultado::Ok => i.con("worktree", "recuperado"),
+        Resultado::SinCambios => i,
+        _ => {
+            let motivo = r.valor("motivo").unwrap_or("error").to_owned();
+            return no_recuperado(i, &motivo);
+        }
+    };
+    match git::localizar_principal(g, dir) {
+        Ok(p) => {
+            let wt = p.join(git::CARPETA_WORKTREES).join(id);
+            i.con(
+                "push",
+                valor_push(git::push(g, &wt, &git::ESPERAS_PUSH).resultado),
+            )
+        }
+        Err(_) => i,
+    }
 }
 
 fn paso_descartar(e: &Entorno<'_>, id: &str, motivo: &str) -> Result<Informe, Informe> {
diff --git a/crates/tc2/src/ciclo/operacion.rs b/crates/tc2/src/ciclo/operacion.rs
index 45defc15..c373e207 100644
--- a/crates/tc2/src/ciclo/operacion.rs
+++ b/crates/tc2/src/ciclo/operacion.rs
@@ -16,6 +16,11 @@
 //!   `reanudar` sin tocar estado, asignado ni rama
 //!   ([`crate::tarea::Cuerpo::en_pausa`]). Repetirla, o reanudar una que no
 //!   esta en pausa, `sin-cambios`. Sin red queda pendiente (D4).
+//!   Desde TASK-172a la pausa lleva su [`Retomada`] (commit de trabajo y
+//!   nota) en `## Retomada` y en la anotacion:
+//!   `pausa|TASK-NNN|<id>|<login>|<instante>[|<commit>|<nota>]` (sin
+//!   retomada, la forma de antes). Repetida con algo nuevo, reescribe solo
+//!   `## Retomada`, sin otra fila.
 
 use crate::estado::{
     AnotacionConDueno, Cambio, Dueno, Estado, Fallo, Operacion, cambio_de_fase, por_estado,
@@ -25,7 +30,7 @@ use crate::fecha::instante;
 use crate::i18n::catalogo::ciclo as txt;
 use crate::identidad::Quien;
 use crate::plan::operacion::modo_de_fila;
-use crate::tarea::{ABIERTOS, Asignado, Cuerpo, DESCARTADA, PAUSA, REANUDAR, Tarea};
+use crate::tarea::{ABIERTOS, Asignado, Cuerpo, DESCARTADA, PAUSA, REANUDAR, Retomada, Tarea};
 
 /// Nombre de `descartar`, de su operacion y de su fila de transicion.
 pub const DESCARTAR: &str = "descartar";
@@ -41,6 +46,12 @@ pub fn motivo_valido(motivo: &str) -> bool {
     crate::tarea::titulo_valido(motivo) && motivo.chars().count() <= MOTIVO_MAX
 }
 
+/// Si `nota` vale como nota de retomada de `tc2 pausa` (TASK-172a): la regla
+/// de [`motivo_valido`] y sin `|`, que separa los campos de la anotacion.
+pub fn nota_valida(nota: &str) -> bool {
+    motivo_valido(nota) && !nota.contains('|')
+}
+
 /// Lo comun de las operaciones de una tarea (tambien las de
 /// [`super::liberar`]): la tarea, quien la lanza y cuando.
 #[derive(Debug)]
@@ -101,6 +112,18 @@ impl Lanzada {
         )]
     }
 
+    /// El `tarea.md` con `actualizado` de hoy y sin fila nueva.
+    fn reescribir(&self, mut t: Tarea, cuerpo: &Cuerpo) -> Vec<Cambio> {
+        instante(self.ahora)
+            .get(..10)
+            .unwrap_or_default()
+            .clone_into(&mut t.actualizado);
+        vec![Cambio::nuevo(
+            format!("{}/tarea.md", self.id),
+            t.escribir(cuerpo),
+        )]
+    }
+
     /// `<nombre>|TASK-NNN|<id>|<login>|<resto>` ([`AnotacionConDueno`]).
     pub(super) fn anotacion(&self, nombre: &str, resto: &str) -> String {
         AnotacionConDueno {
@@ -165,6 +188,7 @@ impl Operacion for Descartar {
 pub struct Pausar {
     pub(super) base: Lanzada,
     reanudar: bool,
+    retomada: Retomada,
 }
 
 impl Pausar {
@@ -174,9 +198,18 @@ impl Pausar {
         Self {
             base: Lanzada::nueva(id, quien.asignado(), quien.decidido_por(), ahora),
             reanudar,
+            retomada: Retomada::default(),
         }
     }
 
+    /// La pausa con lo que deja para retomarla (TASK-172a): el commit de
+    /// trabajo y la nota, ya validada ([`nota_valida`]).
+    #[must_use]
+    pub fn con_retomada(mut self, r: Retomada) -> Self {
+        self.retomada = r;
+        self
+    }
+
     fn fase(&self) -> &'static str {
         if self.reanudar { REANUDAR } else { PAUSA }
     }
@@ -190,8 +223,18 @@ impl Operacion for Pausar {
     fn anotacion(&self) -> String {
         // Con el instante: si queda pendiente sin red, la fila lleva la hora
         // de la pausa y no la de su publicacion (F1-17 mide las pausas).
-        self.base
-            .anotacion(self.fase(), &self.base.ahora.to_string())
+        let instante = self.base.ahora.to_string();
+        let r = &self.retomada;
+        let resto = if r.vacia() {
+            instante
+        } else {
+            format!(
+                "{instante}|{}|{}",
+                r.commit.as_deref().unwrap_or_default(),
+                r.nota.as_deref().unwrap_or_default()
+            )
+        };
+        self.base.anotacion(self.fase(), &resto)
     }
 
     fn exige_red(&self) -> bool {
@@ -200,21 +243,45 @@ impl Operacion for Pausar {
     }
 
     fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
-        let (t, cuerpo) = self.base.tarea(estado, self.fase())?;
+        let (t, mut cuerpo) = self.base.tarea(estado, self.fase())?;
         if !ABIERTOS.contains(&t.estado.as_str()) {
             return Err(self.base.estado_no_valido(&t.estado, self.fase()));
         }
-        if cuerpo.en_pausa() != self.reanudar {
-            // Ya en pausa (o ya sin ella): nada que escribir.
+        if self.reanudar {
+            if !cuerpo.en_pausa() {
+                // Ya sin pausa: nada que escribir.
+                return Ok(Vec::new());
+            }
+            return Ok(self.base.escribir(t, cuerpo, REANUDAR));
+        }
+        if !cuerpo.en_pausa() {
+            // La retomada de una pausa anterior no vale para esta.
+            cuerpo.poner_retomada(&self.retomada);
+            return Ok(self.base.escribir(t, cuerpo, PAUSA));
+        }
+        // Ya en pausa: sin fila nueva; solo lo nuevo de la retomada (otro
+        // commit de trabajo u otra nota).
+        let antes = cuerpo.retomada().unwrap_or_default();
+        let nueva = Retomada {
+            commit: self
+                .retomada
+                .commit
+                .clone()
+                .or_else(|| antes.commit.clone()),
+            nota: self.retomada.nota.clone().or_else(|| antes.nota.clone()),
+        };
+        if nueva == antes {
             return Ok(Vec::new());
         }
-        Ok(self.base.escribir(t, cuerpo, self.fase()))
+        cuerpo.poner_retomada(&nueva);
+        Ok(self.base.reescribir(t, &cuerpo))
     }
 }
 
 /// Reconstruye una operacion de este modulo desde su anotacion (para el
 /// catalogo): `descartar|TASK-NNN|<id>|<login>|<motivo>`,
-/// `pausa|TASK-NNN|<id>|<login>|<instante>` o `reanudar|...`. Se re-ejecuta
+/// `pausa|TASK-NNN|<id>|<login>|<instante>[|<commit>|<nota>]` o
+/// `reanudar|TASK-NNN|<id>|<login>|<instante>`. Se re-ejecuta
 /// sin persona delante: `decidido_por: agente`, como en
 /// [`crate::toma::desde_anotacion`].
 pub fn desde_anotacion(a: &str) -> Option<Box<dyn Operacion>> {
@@ -231,16 +298,36 @@ pub fn desde_anotacion(a: &str) -> Option<Box<dyn Operacion>> {
             motivo: resto.to_owned(),
         })),
         PAUSA | REANUDAR => {
-            let ahora: u64 = resto.parse().ok()?;
+            let mut campos = resto.split('|');
+            let ahora: u64 = campos.next()?.parse().ok()?;
+            let retomada = match (nombre, campos.next(), campos.next(), campos.next()) {
+                (_, None, _, _) => Retomada::default(),
+                (PAUSA, Some(commit), Some(nota), None) => Retomada {
+                    commit: campo(commit, crate::git::es_sha)?,
+                    nota: campo(nota, nota_valida)?,
+                },
+                _ => return None,
+            };
             Some(Box::new(Pausar {
                 base: Lanzada::nueva(id, asignado, "agente", ahora),
                 reanudar: nombre == REANUDAR,
+                retomada,
             }))
         }
         _ => None,
     }
 }
 
+/// Un campo opcional de la anotacion de la pausa: vacio, `Some(None)`; que
+/// vale, `Some(Some(_))`; que no vale, `None` (anotacion ilegible).
+fn campo(texto: &str, vale: fn(&str) -> bool) -> Option<Option<String>> {
+    if texto.is_empty() {
+        Some(None)
+    } else {
+        vale(texto).then(|| Some(texto.to_owned()))
+    }
+}
+
 #[cfg(test)]
 mod tests {
     use super::*;
@@ -340,6 +427,89 @@ mod tests {
         assert_eq!(reanudar.nombre(), "reanudar");
     }
 
+    /// TASK-172a (C3, unitario): la pausa con retomada escribe `## Retomada`
+    /// y su fila; repetida con otro commit, solo reescribe la retomada
+    /// (conserva la nota, sin fila); repetida igual, nada; reanudar anade
+    /// su fila y deja la retomada; la pausa siguiente sin retomada la quita.
+    #[test]
+    fn pausa_con_retomada() {
+        let yo = ana().asignado();
+        let antes = md("TASK-001", "en-curso", Some(yo));
+        let s = estado(&[("TASK-001", antes)]);
+        let (c1, c2) = ("1".repeat(40), "2".repeat(40));
+        let r = |commit: &str, nota: Option<&str>| Retomada {
+            commit: Some(commit.to_owned()),
+            nota: nota.map(str::to_owned),
+        };
+        let pausa = Pausar::nueva("TASK-001", &ana(), false, AHORA)
+            .con_retomada(r(&c1, Some("seguir por C3")));
+        let pausada = texto(&pausa.aplicar(&s));
+        let c = Cuerpo::leer(&pausada);
+        assert!(c.en_pausa());
+        assert_eq!(c.retomada(), Some(r(&c1, Some("seguir por C3"))));
+        assert!(pausada.ends_with(&fila("pausa")), "{pausada}");
+        let s = estado(&[("TASK-001", pausada.clone())]);
+        let otra = Pausar::nueva("TASK-001", &ana(), false, AHORA).con_retomada(r(&c2, None));
+        let repetida = texto(&otra.aplicar(&s));
+        assert_eq!(
+            repetida,
+            pausada.replace(&format!("- commit: {c1}"), &format!("- commit: {c2}"))
+        );
+        assert_eq!(pausa.aplicar(&s), Ok(Vec::new()));
+        let s = estado(&[("TASK-001", repetida.clone())]);
+        let vuelta = texto(&Pausar::nueva("TASK-001", &ana(), true, AHORA).aplicar(&s));
+        assert_eq!(vuelta, repetida.clone() + &fila("reanudar"));
+        let s = estado(&[("TASK-001", vuelta)]);
+        let sin = texto(&Pausar::nueva("TASK-001", &ana(), false, AHORA).aplicar(&s));
+        assert_eq!(Cuerpo::leer(&sin).retomada(), None);
+        assert!(nota_valida("seguir por C3") && !nota_valida("a | b") && !nota_valida("a\nb"));
+    }
+
+    /// TASK-172a (C3, unitario): la anotacion con retomada va y vuelta; la
+    /// de antes (solo el instante) se sigue leyendo; con un commit que no es
+    /// SHA, una nota con control o campos de mas, ilegible.
+    #[test]
+    fn anotacion_de_la_pausa_con_retomada() {
+        let sha = "a".repeat(40);
+        let con = |commit: Option<&str>, nota: Option<&str>| {
+            Pausar::nueva("TASK-001", &ana(), false, AHORA).con_retomada(Retomada {
+                commit: commit.map(str::to_owned),
+                nota: nota.map(str::to_owned),
+            })
+        };
+        for (op, esperada) in [
+            (
+                con(Some(&sha), Some("seguir")),
+                format!("pausa|TASK-001|7|ana|1794910830|{sha}|seguir"),
+            ),
+            (
+                con(Some(&sha), None),
+                format!("pausa|TASK-001|7|ana|1794910830|{sha}|"),
+            ),
+            (
+                con(None, Some("solo nota")),
+                "pausa|TASK-001|7|ana|1794910830||solo nota".to_owned(),
+            ),
+            (
+                con(None, None),
+                "pausa|TASK-001|7|ana|1794910830".to_owned(),
+            ),
+        ] {
+            assert_eq!(op.anotacion(), esperada);
+            let r = desde_anotacion(&esperada).map(|x| x.anotacion());
+            assert_eq!(r.as_deref(), Some(esperada.as_str()));
+        }
+        for mala in [
+            "pausa|TASK-001|7|ana|1|xyz|nota".to_owned(),
+            format!("pausa|TASK-001|7|ana|1|{sha}|a\u{7}b"),
+            format!("pausa|TASK-001|7|ana|1|{sha}|n|de-mas"),
+            format!("pausa|TASK-001|7|ana|1|{sha}"),
+            format!("reanudar|TASK-001|7|ana|1|{sha}|n"),
+        ] {
+            assert!(desde_anotacion(&mala).is_none(), "{mala}");
+        }
+    }
+
     /// Criterio 2 de TASK-039: con el modo congelado por `tc2 plan`, la
     /// fila de la pausa lleva ese modo, no `manual` fijo.
     #[test]
diff --git a/crates/tc2/src/git/guardar.rs b/crates/tc2/src/git/guardar.rs
index 6e68aa4b..d1a325a3 100644
--- a/crates/tc2/src/git/guardar.rs
+++ b/crates/tc2/src/git/guardar.rs
@@ -2,10 +2,18 @@
 //! ellas, nunca `add -A` (RF-23, ADR F1-4 D2a). Con un merge abierto (lo deja
 //! `actualizar-rama` tras un conflicto) cierra el merge si las rutas resuelven
 //! todos los conflictos y ya no tienen marcas.
+//!
+//! [`guardar_todo`] (TASK-172a, `tc2 pausa`) guarda todo el trabajo del
+//! worktree con la misma lista explicita: lo que da `status` (seguidos y no
+//! seguidos no ignorados; los ignorados no salen y no se guardan nunca).
+//! Falla cerrado, sin commit, ante un merge, rebase, cherry-pick o revert a
+//! medias, HEAD suelto o `develop`/`main`, una ruta que casa con
+//! [`PATRONES_SECRETO`] o un fichero de mas de [`TAMANO_MAX`] bytes: lo que se
+//! guarda se publica y sin force no hay vuelta atras.
 
-use std::path::{Component, Path};
+use std::path::{Component, Path, PathBuf};
 
-use super::remoto::{merge_abierto, sin_resolver};
+use super::remoto::{merge_abierto, rama_de_tarea, sin_resolver};
 use super::{Git, Paso, Subcomando, commit_de, entradas_status, exigir, registros_status};
 use crate::contrato::{Informe, Resultado, corto};
 use crate::i18n::Mensaje;
@@ -18,6 +26,153 @@ pub fn guardar(git: &Git, dir: &Path, mensaje: &str, rutas: &[&str]) -> Informe
     guardar_paso(git, dir, mensaje, rutas).unwrap_or_else(|i| i)
 }
 
+/// Nombres de fichero que [`guardar_todo`] no publica nunca (TASK-172a): se
+/// comparan con el ultimo componente de la ruta, sin distinguir mayusculas.
+/// `*.x` casa con lo que acaba en `.x`; `x.*`, con lo que empieza por `x.`;
+/// el resto, con el nombre exacto. Salvo [`EXCEPCIONES_SECRETO`].
+pub const PATRONES_SECRETO: &[&str] = &[
+    ".env",
+    ".env.*",
+    "*.pem",
+    "*.key",
+    "*.p12",
+    "*.pfx",
+    "*.jks",
+    "*.keystore",
+    "*.kdbx",
+    "*.ppk",
+    "id_rsa",
+    "id_dsa",
+    "id_ecdsa",
+    "id_ed25519",
+    ".netrc",
+    "_netrc",
+    ".npmrc",
+    ".pypirc",
+    ".git-credentials",
+    "credentials.json",
+    "secrets.json",
+    "secrets.yaml",
+    "secrets.yml",
+];
+
+/// Plantillas sin secretos que casan con [`PATRONES_SECRETO`] y si se
+/// guardan.
+pub const EXCEPCIONES_SECRETO: &[&str] = &[".env.example", ".env.sample", ".env.template"];
+
+/// Tamano maximo de un fichero que guarda [`guardar_todo`], en bytes (5 MiB):
+/// lo que pasa de ahi es un binario o un volcado que no va en la rama.
+pub const TAMANO_MAX: u64 = 5 * 1024 * 1024;
+
+/// Si el nombre de `ruta` casa con [`PATRONES_SECRETO`].
+fn es_secreto(ruta: &str) -> bool {
+    let nombre = ruta.rsplit('/').next().unwrap_or(ruta).to_lowercase();
+    if EXCEPCIONES_SECRETO.contains(&nombre.as_str()) {
+        return false;
+    }
+    PATRONES_SECRETO.iter().any(|p| {
+        if let Some(fin) = p.strip_prefix('*') {
+            nombre.ends_with(fin)
+        } else if let Some(inicio) = p.strip_suffix('*') {
+            nombre.starts_with(inicio)
+        } else {
+            nombre == *p
+        }
+    })
+}
+
+/// Guarda en un commit todo el trabajo del worktree de `dir` con `mensaje`
+/// (TASK-172a): `ok` con `commit=`, `sin-cambios` si no hay nada, o
+/// `rechazada` sin commit (`motivo=estado-roto` con `a-medias=`, `sin-rama`,
+/// `rama-protegida`, `secreto` o `demasiado-grande`, con `ficheros=`).
+pub fn guardar_todo(git: &Git, dir: &Path, mensaje: &str) -> Informe {
+    guardar_todo_paso(git, dir, mensaje).unwrap_or_else(|i| i)
+}
+
+fn guardar_todo_paso(git: &Git, dir: &Path, mensaje: &str) -> Paso<Informe> {
+    let raiz =
+        PathBuf::from(exigir(git, dir, OP, Subcomando::RevParse, &["--show-toplevel"])?.trim());
+    if let Some(operacion) = a_medias(git, &raiz)? {
+        return Ok(Informe::nuevo(OP, Resultado::Rechazada)
+            .con("motivo", "estado-roto")
+            .con("a-medias", operacion)
+            .diagnostico(Mensaje::nuevo(&txt::ESTADO_ROTO).con("operacion", operacion)));
+    }
+    rama_de_tarea(git, &raiz, OP)?;
+    let salida = exigir(
+        git,
+        &raiz,
+        OP,
+        Subcomando::Status,
+        &["--porcelain", "-z", "--untracked-files=all"],
+    )?;
+    let mut rutas = Vec::new();
+    for (xy, ruta, origen) in registros_status(&salida) {
+        // El origen de un renombrado tambien entra: si no, su borrado queda
+        // en el indice y el worktree no queda limpio.
+        if let (Some(o), true) = (origen, xy.starts_with('R')) {
+            rutas.push(o);
+        }
+        rutas.push(ruta);
+    }
+    if rutas.is_empty() {
+        return Ok(Informe::nuevo(OP, Resultado::SinCambios));
+    }
+    let en_disco = |r: &String| raiz.join(r).symlink_metadata().ok();
+    let secretos: Vec<String> = rutas
+        .iter()
+        .filter(|r| es_secreto(r) && en_disco(r).is_some())
+        .cloned()
+        .collect();
+    if !secretos.is_empty() {
+        return Ok(Informe::nuevo(OP, Resultado::Rechazada)
+            .con("motivo", "secreto")
+            .con_lista("ficheros", secretos.clone())
+            .diagnostico(
+                Mensaje::nuevo(&txt::SECRETO_SIN_PUBLICAR).con("ficheros", secretos.join(" ")),
+            ));
+    }
+    let grandes: Vec<String> = rutas
+        .iter()
+        .filter(|r| en_disco(r).is_some_and(|m| m.len() > TAMANO_MAX))
+        .cloned()
+        .collect();
+    if !grandes.is_empty() {
+        return Ok(Informe::nuevo(OP, Resultado::Rechazada)
+            .con("motivo", "demasiado-grande")
+            .con_lista("ficheros", grandes.clone())
+            .diagnostico(
+                Mensaje::nuevo(&txt::DEMASIADO_GRANDE)
+                    .con("ficheros", grandes.join(" "))
+                    .con("max", TAMANO_MAX.to_string()),
+            ));
+    }
+    let lista: Vec<&str> = rutas.iter().map(String::as_str).collect();
+    guardar_paso(git, &raiz, mensaje, &lista)
+}
+
+/// La operacion de git que esta a medias en `dir` (merge, rebase,
+/// cherry-pick o revert), si hay una.
+fn a_medias(git: &Git, dir: &Path) -> Paso<Option<&'static str>> {
+    for (r, nombre) in [
+        ("MERGE_HEAD", "merge"),
+        ("CHERRY_PICK_HEAD", "cherry-pick"),
+        ("REVERT_HEAD", "revert"),
+        ("REBASE_HEAD", "rebase"),
+    ] {
+        if commit_de(git, dir, OP, r)?.is_some() {
+            return Ok(Some(nombre));
+        }
+    }
+    for carpeta in ["rebase-merge", "rebase-apply"] {
+        let p = exigir(git, dir, OP, Subcomando::RevParse, &["--git-path", carpeta])?;
+        if dir.join(p.trim()).exists() {
+            return Ok(Some("rebase"));
+        }
+    }
+    Ok(None)
+}
+
 fn uso(motivo: &str) -> Informe {
     Informe::nuevo(OP, Resultado::Uso)
         .con("motivo", motivo)
@@ -215,7 +370,34 @@ fn relativa_a_la_raiz(prefijo: &str, ruta: &str) -> Option<String> {
 
 #[cfg(test)]
 mod tests {
-    use super::{entradas_con_origen, relativa_a_la_raiz};
+    use super::{entradas_con_origen, es_secreto, relativa_a_la_raiz};
+
+    /// TASK-172a: los patrones de secreto por el nombre del fichero, sin
+    /// distinguir mayusculas, con las plantillas de `.env` fuera.
+    #[test]
+    fn patrones_de_secreto() {
+        for s in [
+            ".env",
+            "conf/.ENV.local",
+            "a/b/servidor.pem",
+            "clave.KEY",
+            "id_ed25519",
+            ".git-credentials",
+            "infra/secrets.yaml",
+        ] {
+            assert!(es_secreto(s), "{s}");
+        }
+        for no in [
+            ".env.example",
+            "src/env.rs",
+            "id_ed25519.pub",
+            "keys.rs",
+            "README.md",
+            "secretos.md",
+        ] {
+            assert!(!es_secreto(no), "{no}");
+        }
+    }
 
     /// Un renombrado (`R`) aporta su origen como `D `; una copia (`C`), no.
     #[test]
diff --git a/crates/tc2/src/git/mod.rs b/crates/tc2/src/git/mod.rs
index 43a2d8d1..125c2131 100644
--- a/crates/tc2/src/git/mod.rs
+++ b/crates/tc2/src/git/mod.rs
@@ -23,7 +23,7 @@ mod worktree;
 
 pub use diff::{diff_tarea, ficheros_de_rama};
 pub use estado::{Cambio, Sello};
-pub use guardar::guardar;
+pub use guardar::{EXCEPCIONES_SECRETO, PATRONES_SECRETO, TAMANO_MAX, guardar, guardar_todo};
 pub use puerto::{ErrorGit, Git, PREFIJO_REFS_PROPIAS, SalidaCruda, SalidaGit, Subcomando};
 pub use rama::{
     comprobar_id, comprobar_id_salvo, crear_rama_y_worktree, fechas_de_ramas, ids_con_rama,
diff --git a/crates/tc2/src/git/remoto.rs b/crates/tc2/src/git/remoto.rs
index f43d9cf7..e93d0a4f 100644
--- a/crates/tc2/src/git/remoto.rs
+++ b/crates/tc2/src/git/remoto.rs
@@ -404,7 +404,7 @@ fn push_paso(git: &Git, dir: &Path, op: &str, esperas: &[Duration]) -> Paso<Info
 }
 
 /// La rama actual, si es de tarea (ni HEAD suelto ni `develop`/`main`).
-fn rama_de_tarea(git: &Git, dir: &Path, op: &str) -> Paso<String> {
+pub(crate) fn rama_de_tarea(git: &Git, dir: &Path, op: &str) -> Paso<String> {
     match rama_actual(git, dir, op)? {
         None => Err(Informe::nuevo(op, Resultado::Rechazada)
             .con("motivo", "sin-rama")
diff --git a/crates/tc2/src/i18n/catalogo/ciclo.rs b/crates/tc2/src/i18n/catalogo/ciclo.rs
index 046ad697..ea4b26b9 100644
--- a/crates/tc2/src/i18n/catalogo/ciclo.rs
+++ b/crates/tc2/src/i18n/catalogo/ciclo.rs
@@ -31,8 +31,20 @@ crate::i18n::textos! {
         en: "usage: descartar [--json] TASK-NNN \"<reason>\"",
     }
     USO_PAUSA {
-        es: "uso: pausa [--json] TASK-NNN",
-        en: "usage: pausa [--json] TASK-NNN",
+        es: "uso: pausa [--json] TASK-NNN [--nota \"<texto>\"]",
+        en: "usage: pausa [--json] TASK-NNN [--nota \"<text>\"]",
+    }
+    NOTA_INVALIDA {
+        es: "la nota de retomada no puede estar vacia ni llevar saltos de linea, caracteres de control o |, y tiene como mucho {max} caracteres",
+        en: "the resume note cannot be empty or contain line breaks, control characters or |, and has at most {max} characters",
+    }
+    COMMIT_NO_PUBLICADO {
+        es: "el trabajo de la pausa (commit {commit}) no esta en origin/{rama} ni en este clon: publicalo con tc2 pausa o tc2 reanudar desde el clon que lo tiene antes de reanudar aqui",
+        en: "the work saved by the pause (commit {commit}) is neither on origin/{rama} nor in this clone: publish it with tc2 pausa or tc2 reanudar from the clone that has it before resuming here",
+    }
+    RAMA_LOCAL_ATRASADA {
+        es: "la rama local {rama} no tiene el trabajo de la pausa (commit {commit}), que si esta en origin: traelo con tc2 actualizar-rama en su worktree y vuelve a reanudar",
+        en: "the local branch {rama} does not have the work saved by the pause (commit {commit}), which is on origin: bring it with tc2 actualizar-rama in its worktree and resume again",
     }
     USO_REANUDAR {
         es: "uso: reanudar [--json] TASK-NNN",
diff --git a/crates/tc2/src/i18n/catalogo/git.rs b/crates/tc2/src/i18n/catalogo/git.rs
index 691a4c59..7b1fe200 100644
--- a/crates/tc2/src/i18n/catalogo/git.rs
+++ b/crates/tc2/src/i18n/catalogo/git.rs
@@ -148,6 +148,18 @@ crate::i18n::textos! {
     }
 
     // `guardar`.
+    ESTADO_ROTO {
+        es: "hay un {operacion} a medias en el worktree: terminalo o abortalo a mano antes de pausar (tc2 no guarda un estado roto)",
+        en: "there is a {operacion} in progress in the worktree: finish or abort it by hand before pausing (tc2 does not save a broken state)",
+    }
+    SECRETO_SIN_PUBLICAR {
+        es: "estos ficheros parecen secretos y no se publican ({ficheros}): sacalos del worktree o anadelos a .gitignore antes de pausar",
+        en: "these files look like secrets and are not published ({ficheros}): move them out of the worktree or add them to .gitignore before pausing",
+    }
+    DEMASIADO_GRANDE {
+        es: "estos ficheros pasan de {max} bytes y no se publican ({ficheros}): sacalos del worktree o anadelos a .gitignore antes de pausar",
+        en: "these files are larger than {max} bytes and are not published ({ficheros}): move them out of the worktree or add them to .gitignore before pausing",
+    }
     RESUELVE_Y_GUARDA_CON_EL_RESTO {
         es: "resuelve {ficheros} y guardalo con el resto",
         en: "resolve {ficheros} and save it with the rest",
diff --git a/crates/tc2/src/tarea/cuerpo.rs b/crates/tc2/src/tarea/cuerpo.rs
index bd34eb85..2c21c3b7 100644
--- a/crates/tc2/src/tarea/cuerpo.rs
+++ b/crates/tc2/src/tarea/cuerpo.rs
@@ -251,6 +251,63 @@ impl Cuerpo {
             == Some(PAUSA)
     }
 
+    /// Lo que dejo la ultima `tc2 pausa` para retomar la tarea (TASK-172a),
+    /// leido de `## Retomada`; sin esa seccion, `None`.
+    pub fn retomada(&self) -> Option<Retomada> {
+        let s = self.seccion(RETOMADA)?;
+        let mut r = Retomada::default();
+        for l in s.texto.lines() {
+            if let Some(c) = l.strip_prefix(COMMIT_RETOMADA) {
+                r.commit = Some(c.trim().to_owned());
+            } else if let Some(n) = l.strip_prefix(NOTA_RETOMADA) {
+                r.nota = Some(n.to_owned());
+            }
+        }
+        Some(r)
+    }
+
+    /// Escribe `## Retomada` con `r` (la reescribe si ya estaba; si no, va
+    /// justo antes de `## Transiciones`, o al final sin ella); con `r` vacia,
+    /// la quita. El resto del cuerpo queda byte a byte, salvo la linea en
+    /// blanco que separa la seccion de la anterior.
+    pub fn poner_retomada(&mut self, r: &Retomada) {
+        let ya = self.secciones.iter().position(|s| s.titulo == RETOMADA);
+        if r.vacia() {
+            if let Some(i) = ya {
+                self.secciones.remove(i);
+            }
+            return;
+        }
+        let mut texto = format!("## {RETOMADA}\n\n");
+        if let Some(c) = &r.commit {
+            texto.push_str(&format!("{COMMIT_RETOMADA}{c}\n"));
+        }
+        if let Some(n) = &r.nota {
+            texto.push_str(&format!("{NOTA_RETOMADA}{n}\n"));
+        }
+        texto.push('\n');
+        if let Some(i) = ya {
+            self.secciones[i].texto = texto;
+            return;
+        }
+        let i = self
+            .secciones
+            .iter()
+            .position(|s| s.titulo == TRANSICIONES)
+            .unwrap_or(self.secciones.len());
+        match i.checked_sub(1).and_then(|j| self.secciones.get_mut(j)) {
+            Some(s) => separar(&mut s.texto),
+            None => separar(&mut self.preambulo),
+        }
+        self.secciones.insert(
+            i,
+            Seccion {
+                titulo: RETOMADA.to_owned(),
+                texto,
+            },
+        );
+    }
+
     /// Instante, en segundos desde 1970 (UTC), de la ultima fila de
     /// `## Transiciones` cuya fecha se entiende (F3-10, D2a: la actividad de
     /// la tarea; cuentan tambien `pausa` y `reanudar`). Sin seccion o sin
@@ -292,6 +349,30 @@ pub const REANUDAR: &str = "reanudar";
 /// Titulo de la seccion de transiciones.
 const TRANSICIONES: &str = "Transiciones";
 
+/// Titulo de la seccion que deja `tc2 pausa` (TASK-172a).
+const RETOMADA: &str = "Retomada";
+/// Linea del commit de trabajo en `## Retomada`.
+const COMMIT_RETOMADA: &str = "- commit: ";
+/// Linea de la nota en `## Retomada`.
+const NOTA_RETOMADA: &str = "- nota: ";
+
+/// Lo que deja `tc2 pausa` para retomar la tarea (TASK-172a): el commit de
+/// trabajo de la rama (el que `reanudar` exige en `origin`) y la nota.
+#[derive(Debug, Clone, Default, PartialEq, Eq)]
+pub struct Retomada {
+    /// SHA completo del commit de trabajo; `None` sin worktree en el clon.
+    pub commit: Option<String>,
+    /// Nota de retomada, ya validada; `None` sin `--nota`.
+    pub nota: Option<String>,
+}
+
+impl Retomada {
+    /// Si no lleva nada.
+    pub fn vacia(&self) -> bool {
+        self.commit.is_none() && self.nota.is_none()
+    }
+}
+
 /// Cabecera de la tabla de transiciones (plantilla de F1-9, punto 6).
 const CABECERA_TRANSICIONES: &str =
     "| fecha | fase | modo | decidido_por | version |\n|---|---|---|---|---|\n";
@@ -476,6 +557,54 @@ mod tests {
         assert!(!Cuerpo::leer("").en_pausa());
     }
 
+    /// TASK-172a: `## Retomada` va justo antes de `## Transiciones` (cuya
+    /// ultima linea sigue siendo la ultima fila), se reescribe en su sitio,
+    /// se lee igual y con una retomada vacia se quita.
+    #[test]
+    fn retomada_antes_de_transiciones_ida_y_vuelta() {
+        let mut c = Cuerpo::plantilla();
+        c.anadir_transicion(&T);
+        assert_eq!(c.retomada(), None);
+        let r = Retomada {
+            commit: Some("a".repeat(40)),
+            nota: Some("seguir por el test | de C3".to_owned()),
+        };
+        c.poner_retomada(&r);
+        let t = c.escribir();
+        assert!(
+            t.contains(&format!(
+                "\n\n## Retomada\n\n- commit: {}\n- nota: seguir por el test | de C3\n\n## Transiciones\n",
+                "a".repeat(40)
+            )),
+            "{t}"
+        );
+        assert!(t.ends_with(FILA), "{t}");
+        assert_eq!(Cuerpo::leer(&t).retomada(), Some(r));
+        let solo_nota = Retomada {
+            commit: None,
+            nota: Some("otra".to_owned()),
+        };
+        c.poner_retomada(&solo_nota);
+        assert_eq!(c.retomada(), Some(solo_nota));
+        assert_eq!(
+            c.secciones.iter().filter(|s| s.titulo == RETOMADA).count(),
+            1
+        );
+        c.poner_retomada(&Retomada::default());
+        assert_eq!(c.retomada(), None);
+        assert_eq!(c.escribir(), format!("{PLANTILLA}{FILA}"));
+        // Sin `## Transiciones`, al final.
+        let mut c = Cuerpo::leer("## Objetivo\nx");
+        c.poner_retomada(&Retomada {
+            commit: None,
+            nota: Some("n".to_owned()),
+        });
+        assert_eq!(
+            c.escribir(),
+            "## Objetivo\nx\n\n## Retomada\n\n- nota: n\n\n"
+        );
+    }
+
     /// TASK-081 (D2a): la ultima fila fechada de `## Transiciones`, tambien
     /// una `pausa`; sin filas, ni cabecera ni separador cuentan; una fila de
     /// otra seccion, tampoco.
diff --git a/crates/tc2/src/tarea/mod.rs b/crates/tc2/src/tarea/mod.rs
index 17c317fa..ad3cf6ce 100644
--- a/crates/tc2/src/tarea/mod.rs
+++ b/crates/tc2/src/tarea/mod.rs
@@ -17,7 +17,7 @@ pub(crate) mod yaml;
 
 use std::fmt;
 
-pub use cuerpo::{Cuerpo, FilaTransicion, PAUSA, REANUDAR, Seccion, Transicion};
+pub use cuerpo::{Cuerpo, FilaTransicion, PAUSA, REANUDAR, Retomada, Seccion, Transicion};
 pub use modelo::{
     ABIERTOS, Asignado, CERRADOS, COMPLEJIDADES, DESCARTADA, EN_CURSO, EN_DISENO, EN_REVISION,
     ESTADOS, Heredado, LOGIN_MAX, PLANIFICADA, PREFIJO_LOTE, REGLAS, Rol, Roles, TERMINADA, TIPOS,
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-172a/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-172a/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-172a/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-172a/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-172a/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-172a/planificacion/plan-final.md                                    |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-172a/tarea.md                                                       | 11 +++++++++--
 7 files changed, 9 insertions(+), 2 deletions(-)
````

## Tests del diff (2 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/ciclo.rs" ":(literal)crates/tc2/tests/progreso.rs"
````

````
crates/tc2/tests/ciclo.rs    | 281 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++--
 crates/tc2/tests/progreso.rs |   7 +++--
 2 files changed, 282 insertions(+), 6 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `nota_valida` (crates/tc2/src/ciclo/operacion.rs:51) ~ `ruta_valida` (crates/tc2/src/git/estado.rs:40)
- `reescribir` (crates/tc2/src/ciclo/operacion.rs:116) ~ `reescribir` (crates/tc2/src/desinstalar/mod.rs:466)
- `campo` (crates/tc2/src/ciclo/operacion.rs:323) ~ `Campo` (crates/tc2/src/config/claves.rs:140), `campos` (crates/tc2/src/hallazgos/mod.rs:245)
- `rama_de_tarea` (crates/tc2/src/git/remoto.rs:407) ~ `ramas_de_tarea` (crates/tc2/src/git/rama.rs:95)
- `vacia` (crates/tc2/src/tarea/cuerpo.rs:371) ~ `vacia` (crates/tc2/src/estado/lectura.rs:64), `Vacio` (crates/tc2/src/plataforma/prueba.rs:16), `Vacio` (crates/tc2/tests/soporte.rs:512)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `Retomada` (crates/tc2/src/tarea/cuerpo.rs:362) ~ `retomada` (crates/tc2/src/tarea/cuerpo.rs:256)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `guardar_todo` (crates/tc2/src/git/guardar.rs:88) ~ `diff_tarea` (crates/tc2/src/git/diff.rs:16): 100 %
- `guardar_todo` (crates/tc2/src/git/guardar.rs:88) ~ `actualizar_principal` (crates/tc2/src/git/remoto.rs:554): 100 %
- `guardar_todo` (crates/tc2/src/git/guardar.rs:88) ~ `quitar_worktree` (crates/tc2/src/git/worktree.rs:78): 100 %

