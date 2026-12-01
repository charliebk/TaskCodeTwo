# Peticion de revision — TASK-172b (ronda 1)

- Tarea: TASK-172b — coste al parar (parte b de TASK-172)
- Rama revisada: feature/task-172-f3-14-parar-una-tarea-guardando-todos-su
- Rama base: develop
- Commit revisado (HEAD): 8927cef00837af665c65f4d8aa8a392d0d2d18f1
- Fecha: 2026-12-01
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-172b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-172b/tarea.md
- tareas/03-en-revision/TASK-172b/planificacion/
- crates/tc2/src/ciclo/mod.rs
- crates/tc2/src/ciclo/operacion.rs
- crates/tc2/src/estimacion/real.rs
- crates/tc2/src/i18n/catalogo/ciclo.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/lote/mod.rs
- crates/tc2/src/tarea/coste.rs
- crates/tc2/src/tarea/cuerpo.rs
- crates/tc2/src/tarea/mod.rs
- crates/tc2/src/transcripcion.rs
- crates/tc2/tests/ciclo.rs

## Commits a revisar (git log develop..HEAD)

````
8927cef0 docs(TASK-172b): autorrevision
77eb3cd6 feat(TASK-172b): tc2 pausa --sesion registra el coste de la sesion en ## Coste sin duplicarlo y reanudar lo muestra
be650a2c chore(TASK-172b): tarea en curso
715b0a63 merge(TASK-172b): develop en feature/task-172-f3-14-parar-una-tarea-guardando-todos-su para seguir con la parte
````

## Diff de tu dominio (11 fichero(s) de 11; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/ciclo/mod.rs b/crates/tc2/src/ciclo/mod.rs
index 0a6ea94f..d71aa404 100644
--- a/crates/tc2/src/ciclo/mod.rs
+++ b/crates/tc2/src/ciclo/mod.rs
@@ -24,6 +24,15 @@
 //!   (`push=pendiente`) y lo publica la siguiente `pausa` o `reanudar` con
 //!   red. `reanudar` exige ese commit en la rama local o en `origin`,
 //!   recupera rama y worktree y dice fase y nota.
+//!   Desde TASK-172b, `pausa ... [--sesion <id>]` mide lo que gasto la
+//!   sesion de Claude Code `<id>` (la de `CLAUDE_CODE_SESSION_ID`) con la
+//!   tarea en curso ([`crate::transcripcion::medir`]) y la pausa lo registra
+//!   en `## Coste` y `tokens_<fase>` en su mismo commit, restando lo ya
+//!   anotado: `coste-sumado=<n>` (0 si no habia nada nuevo). Si no se puede
+//!   medir o registrar, la pausa se hace igual y lo dice
+//!   (`coste-no-medido=<motivo>` o `coste-no-registrado=<motivo>`), nunca
+//!   con una cifra inventada. `reanudar` dice el coste registrado de la
+//!   tarea (`coste=`, la suma de sus `tokens_*`, la cifra del lote).
 //!
 //! - `liberar [--json] TASK-NNN` y `reasignar [--json] TASK-NNN <login>`
 //!   (F3-10, RR-12): como `descartar`, `fetch` completo (exigen red), quien
@@ -50,8 +59,9 @@ use crate::estado::{self, Operacion, como_orden, con_arreglo, con_dueno};
 use crate::git::{self, Git};
 use crate::i18n::catalogo::ciclo as txt;
 use crate::i18n::{Mensaje, Texto};
-use crate::tarea::{Asignado, EN_REVISION, Retomada};
+use crate::tarea::{Aplicado, Asignado, Coste, Documento, EN_REVISION, FASE_PAUSA, Retomada};
 use crate::toma::Entorno;
+use crate::transcripcion::{Medida, medir};
 
 pub use liberar::{DIAS_POR_DEFECTO, Dejar, LIBERAR, Liberar, REASIGNAR, Reasignar};
 pub use operacion::{DESCARTAR, Descartar, MOTIVO_MAX, Pausar, motivo_valido, nota_valida};
@@ -97,34 +107,70 @@ pub fn orden_descartar(args: &[String], e: &Entorno<'_>) -> Informe {
 /// Opcion de `pausa` con la nota de retomada (TASK-172a).
 pub const OPCION_NOTA: &str = "--nota";
 
-/// `pausa TASK-NNN [--nota "<texto>"]` o, con `reanudar`, `reanudar
-/// TASK-NNN`. Una nota vacia, con saltos de linea, caracteres de control o
-/// `|`, o de mas de [`MOTIVO_MAX`] caracteres, `uso motivo=nota-invalida`
-/// sin leer ni escribir nada.
-pub fn orden_pausa(args: &[String], reanudar: bool, e: &Entorno<'_>) -> Informe {
+/// Opcion de `pausa` con el id de la sesion cuyo coste se registra
+/// (TASK-172b).
+pub const OPCION_SESION: &str = "--sesion";
+
+/// Lo que lleva una `pausa` ademas del id.
+#[derive(Debug, Clone, Copy, Default)]
+pub struct OpcionesPausa<'a> {
+    /// Nota de retomada, ya validada ([`nota_valida`]).
+    pub nota: Option<&'a str>,
+    /// Sesion de Claude Code cuyo coste se mide (sin validar: una que no
+    /// vale no bloquea la pausa).
+    pub sesion: Option<&'a str>,
+    /// Carpeta de configuracion de Claude Code, donde estan las
+    /// transcripciones (`CLAUDE_CONFIG_DIR` o `~/.claude`).
+    pub claude: Option<&'a Path>,
+}
+
+/// `pausa TASK-NNN [--nota "<texto>"] [--sesion <id>]` (en cualquier orden)
+/// o, con `reanudar`, `reanudar TASK-NNN`. Una nota vacia, con saltos de
+/// linea, caracteres de control o `|`, o de mas de [`MOTIVO_MAX`]
+/// caracteres, `uso motivo=nota-invalida`; una opcion sin valor,
+/// `sin-nota` o `sin-sesion`; repetida o desconocida, `argumentos-de-mas`.
+/// Nada se lee ni se escribe antes. `claude` es la carpeta de
+/// configuracion de Claude Code.
+pub fn orden_pausa(
+    args: &[String],
+    reanudar: bool,
+    e: &Entorno<'_>,
+    claude: Option<&Path>,
+) -> Informe {
     let (nombre, m): (&str, &'static Texto) = if reanudar {
         (REANUDAR, &txt::USO_REANUDAR)
     } else {
         (PAUSA, &txt::USO_PAUSA)
     };
-    match args {
-        [] => uso(nombre, "sin-id", m),
-        [id, ..] if !crate::tarea::id_valido(id) => uso(nombre, "id-invalido", m),
-        [id] => pausa_en(e, id, reanudar, None),
-        [_, o] if !reanudar && o == OPCION_NOTA => uso(nombre, "sin-nota", m),
-        [id, o, nota] if !reanudar && o == OPCION_NOTA => {
-            if nota_valida(nota) {
-                pausa_en(e, id, false, Some(nota))
-            } else {
-                uso(
-                    nombre,
-                    "nota-invalida",
-                    Mensaje::nuevo(&txt::NOTA_INVALIDA).con("max", MOTIVO_MAX.to_string()),
-                )
-            }
-        }
-        _ => uso(nombre, "argumentos-de-mas", m),
+    let id = match args.first() {
+        None => return uso(nombre, "sin-id", m),
+        Some(id) if !crate::tarea::id_valido(id) => return uso(nombre, "id-invalido", m),
+        Some(id) => id,
+    };
+    let mut o = OpcionesPausa {
+        claude,
+        ..OpcionesPausa::default()
+    };
+    let mut resto = args.get(1..).unwrap_or_default().iter();
+    while let Some(opcion) = resto.next() {
+        let (hueco, sin_valor) = match opcion.as_str() {
+            OPCION_NOTA if !reanudar && o.nota.is_none() => (&mut o.nota, "sin-nota"),
+            OPCION_SESION if !reanudar && o.sesion.is_none() => (&mut o.sesion, "sin-sesion"),
+            _ => return uso(nombre, "argumentos-de-mas", m),
+        };
+        let Some(valor) = resto.next() else {
+            return uso(nombre, sin_valor, m);
+        };
+        *hueco = Some(valor.as_str());
+    }
+    if o.nota.is_some_and(|n| !nota_valida(n)) {
+        return uso(
+            nombre,
+            "nota-invalida",
+            Mensaje::nuevo(&txt::NOTA_INVALIDA).con("max", MOTIVO_MAX.to_string()),
+        );
     }
+    pausa_en(e, id, reanudar, &o)
 }
 
 /// `liberar TASK-NNN` (sin `--json`, que quita `lib.rs`).
@@ -332,12 +378,12 @@ pub fn descartar_en(e: &Entorno<'_>, id: &str, motivo: &str) -> Informe {
 }
 
 /// `pausa` (o `reanudar`) de la tarea `id` en el repo de `e`; la pausa, con
-/// la nota de retomada `nota` (ya validada, [`nota_valida`]).
-pub fn pausa_en(e: &Entorno<'_>, id: &str, reanudar: bool, nota: Option<&str>) -> Informe {
+/// lo de `o` (nota y sesion).
+pub fn pausa_en(e: &Entorno<'_>, id: &str, reanudar: bool, o: &OpcionesPausa<'_>) -> Informe {
     let (nombre, paso) = if reanudar {
         (REANUDAR, paso_reanudar(e, id))
     } else {
-        (PAUSA, paso_pausa(e, id, nota))
+        (PAUSA, paso_pausa(e, id, o))
     };
     let i = match paso {
         Ok(i) | Err(i) => i,
@@ -444,11 +490,65 @@ fn guardar_trabajo(g: &Git, wt: &Path, id: &str) -> Result<Trabajo, Informe> {
     })
 }
 
+/// Lo que gasto la sesion `sesion` con la tarea `id` en curso hasta ahora
+/// (TASK-172b), como [`Coste`] de la pausa; si no se puede medir, el
+/// motivo. Lee la tarea del estado conocido y la transcripcion, antes de
+/// la transaccion: la re-ejecucion de la pendiente no vuelve a medir.
+fn medir_sesion(
+    e: &Entorno<'_>,
+    id: &str,
+    sesion: &str,
+    claude: Option<&Path>,
+) -> Result<Coste, &'static str> {
+    let vista = estado::leer(e.git, e.dir).map_err(|_| "sin-tarea")?;
+    let (t, cuerpo) = estado::tarea_de(&vista, id).map_err(|_| "sin-tarea")?;
+    let raiz = git::localizar_principal(e.git, e.dir).map_err(|_| "sin-raiz")?;
+    let hasta_ms = i64::try_from(e.ahora)
+        .unwrap_or(i64::MAX)
+        .saturating_mul(1000);
+    let uso = medir(&Medida {
+        config: claude,
+        sesion,
+        cuerpo: &cuerpo,
+        rama: t.rama.as_deref(),
+        raiz: &raiz,
+        hasta_ms,
+    })?;
+    Ok(Coste {
+        sesion: sesion.to_owned(),
+        fase: FASE_PAUSA.to_owned(),
+        uso,
+    })
+}
+
+/// El coste en la linea de una pausa que salio bien (o quedo pendiente):
+/// `coste-sumado=<n>`, `coste-no-registrado=<motivo>` (medido, pero la
+/// tabla no admite sumarlo) o `coste-no-medido=<motivo>`. Sin `--sesion`,
+/// nada.
+fn con_coste(
+    i: Informe,
+    medido: Option<&Result<Coste, &'static str>>,
+    aplicado: Option<Aplicado>,
+) -> Informe {
+    if !i.resultado.es_exito() && i.resultado != Resultado::Sinred {
+        return i;
+    }
+    match (medido, aplicado) {
+        (Some(Err(m)), _) => i.con("coste-no-medido", *m),
+        (Some(Ok(_)), Some(Aplicado::Sumado(n))) => i.con("coste-sumado", n.to_string()),
+        (Some(Ok(_)), Some(Aplicado::Omitido(m))) => i.con("coste-no-registrado", m),
+        _ => i,
+    }
+}
+
 /// `pausa` (TASK-172a): con worktree de la tarea en este clon, primero la
 /// pausa en seco sobre el estado conocido (sus rechazos, sin tocar nada),
 /// despues el trabajo guardado y publicado, y por ultimo la fila con la
 /// retomada (commit y nota) por la transaccion. Sin worktree, solo la fila.
-fn paso_pausa(e: &Entorno<'_>, id: &str, nota: Option<&str>) -> Result<Informe, Informe> {
+/// Con `--sesion` (TASK-172b), antes de la transaccion se mide el coste
+/// ([`medir_sesion`]) y la pausa lo registra; si no se puede, la pausa
+/// sigue sin el ([`con_coste`]).
+fn paso_pausa(e: &Entorno<'_>, id: &str, o: &OpcionesPausa<'_>) -> Result<Informe, Informe> {
     let g = e.git;
     let quien = (e.quien)()?;
     let wt = git::localizar_principal(g, e.dir)?
@@ -465,12 +565,17 @@ fn paso_pausa(e: &Entorno<'_>, id: &str, nota: Option<&str>) -> Result<Informe,
         en_revision = estado::tarea_de(&vista, id).is_ok_and(|(t, _)| t.estado == EN_REVISION);
         trabajo = Some(guardar_trabajo(g, &wt, id)?);
     }
-    let op = Pausar::nueva(id, &quien, false, e.ahora).con_retomada(Retomada {
+    let medido = o.sesion.map(|s| medir_sesion(e, id, s, o.claude));
+    let mut op = Pausar::nueva(id, &quien, false, e.ahora).con_retomada(Retomada {
         commit: trabajo.as_ref().map(|t| t.commit.clone()),
-        nota: nota.map(str::to_owned),
+        nota: o.nota.map(str::to_owned),
     });
+    if let Some(Ok(c)) = &medido {
+        op = op.con_coste(c.clone());
+    }
     let t = crate::roadmap::transaccion_con_roadmap(g, e.dir, e.catalogo, &op);
     let i = con_dueno(t, op.base.dueno.login());
+    let i = con_coste(i, medido.as_ref(), op.aplicado());
     Ok(match &trabajo {
         Some(tr) => tr.en(i, en_revision),
         None => i,
@@ -530,6 +635,11 @@ fn paso_reanudar(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
     if let Some(n) = &retomada.nota {
         i = i.con("nota", n.as_str());
     }
+    // TASK-172b: el coste registrado, la misma cifra que lee el lote.
+    let doc = Documento::Formato2(t, c);
+    if let Some(n) = crate::metricas::fila("", &doc, &[]).tokens_total() {
+        i = i.con("coste", n.to_string());
+    }
     Ok(match (&retomada.commit, &rama) {
         (Some(sha), Some(rama)) => con_rama_recuperada(i, g, e.dir, id, (rama, sha)),
         _ => i,
diff --git a/crates/tc2/src/ciclo/operacion.rs b/crates/tc2/src/ciclo/operacion.rs
index 8a59b7cd..3f8b73cf 100644
--- a/crates/tc2/src/ciclo/operacion.rs
+++ b/crates/tc2/src/ciclo/operacion.rs
@@ -21,6 +21,16 @@
 //!   `pausa|TASK-NNN|<id>|<login>|<instante>[|<commit>|<nota>]` (sin
 //!   retomada, la forma de antes). Repetida con algo nuevo, reescribe solo
 //!   `## Retomada`, sin otra fila.
+//!   Desde TASK-172b puede llevar ademas lo medido de una sesion
+//!   ([`Coste`], cifra ACUMULADA), que aplica en el mismo `tarea.md` (fila
+//!   de `## Coste` y `tokens_<fase>`, [`Coste::aplicar_a`]) restando lo ya
+//!   anotado: repetirla o re-ejecutar la pendiente no duplica. La anotacion
+//!   lo lleva detras de la retomada:
+//!   `...|<instante>|<commit>|<nota>|<sesion>|<fase>|<e>|<cw>|<cr>|<s>`. La
+//!   re-ejecucion nunca vuelve a medir: una pendiente sin cifra (las de
+//!   TASK-172a) se aplica sin coste, y una con la cifra ilegible, tambien.
+
+use std::cell::Cell;
 
 use crate::estado::{
     AnotacionConDueno, Cambio, Dueno, Estado, Fallo, Operacion, cambio_de_fase, por_estado,
@@ -29,8 +39,11 @@ use crate::estado::{
 use crate::fecha::instante;
 use crate::i18n::catalogo::ciclo as txt;
 use crate::identidad::Quien;
+use crate::metricas::FASES_TOKENS;
 use crate::plan::operacion::modo_de_fila;
-use crate::tarea::{ABIERTOS, Asignado, Cuerpo, DESCARTADA, PAUSA, REANUDAR, Retomada, Tarea};
+use crate::tarea::{
+    ABIERTOS, Aplicado, Asignado, Coste, Cuerpo, DESCARTADA, PAUSA, REANUDAR, Retomada, Tarea, Uso,
+};
 
 /// Nombre de `descartar`, de su operacion y de su fila de transicion.
 pub const DESCARTAR: &str = "descartar";
@@ -189,6 +202,9 @@ pub struct Pausar {
     pub(super) base: Lanzada,
     reanudar: bool,
     retomada: Retomada,
+    coste: Option<Coste>,
+    /// Lo que hizo el coste en la ultima aplicacion (para la linea).
+    aplicado: Cell<Option<Aplicado>>,
 }
 
 impl Pausar {
@@ -199,6 +215,8 @@ impl Pausar {
             base: Lanzada::nueva(id, quien.asignado(), quien.decidido_por(), ahora),
             reanudar,
             retomada: Retomada::default(),
+            coste: None,
+            aplicado: Cell::new(None),
         }
     }
 
@@ -210,9 +228,33 @@ impl Pausar {
         self
     }
 
+    /// La pausa con lo medido de una sesion (TASK-172b), cifra acumulada.
+    #[must_use]
+    pub fn con_coste(mut self, c: Coste) -> Self {
+        self.coste = Some(c);
+        self
+    }
+
+    /// Lo que hizo el coste en la ultima aplicacion; `None` sin coste o si
+    /// no se llego a aplicar (rechazada).
+    pub fn aplicado(&self) -> Option<Aplicado> {
+        self.aplicado.get()
+    }
+
     fn fase(&self) -> &'static str {
         if self.reanudar { REANUDAR } else { PAUSA }
     }
+
+    /// Aplica el coste (si lo lleva) a la tarea y su cuerpo con la fecha de
+    /// la pausa; si sumo algo, `true`.
+    fn aplicar_coste(&self, t: &mut Tarea, cuerpo: &mut Cuerpo) -> bool {
+        let Some(c) = &self.coste else {
+            return false;
+        };
+        let r = c.aplicar_a(t, cuerpo, &instante(self.base.ahora));
+        self.aplicado.set(Some(r));
+        matches!(r, Aplicado::Sumado(n) if n > 0)
+    }
 }
 
 impl Operacion for Pausar {
@@ -225,7 +267,7 @@ impl Operacion for Pausar {
         // de la pausa y no la de su publicacion (F1-17 mide las pausas).
         let instante = self.base.ahora.to_string();
         let r = &self.retomada;
-        let resto = if r.vacia() {
+        let mut resto = if r.vacia() && self.coste.is_none() {
             instante
         } else {
             format!(
@@ -234,6 +276,10 @@ impl Operacion for Pausar {
                 r.nota.as_deref().unwrap_or_default()
             )
         };
+        if let Some(c) = &self.coste {
+            let [e, cw, cr, s] = c.uso.campos();
+            resto.push_str(&format!("|{}|{}|{e}|{cw}|{cr}|{s}", c.sesion, c.fase));
+        }
         self.base.anotacion(self.fase(), &resto)
     }
 
@@ -243,7 +289,8 @@ impl Operacion for Pausar {
     }
 
     fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
-        let (t, mut cuerpo) = self.base.tarea(estado, self.fase())?;
+        self.aplicado.set(None);
+        let (mut t, mut cuerpo) = self.base.tarea(estado, self.fase())?;
         if !ABIERTOS.contains(&t.estado.as_str()) {
             return Err(self.base.estado_no_valido(&t.estado, self.fase()));
         }
@@ -257,6 +304,7 @@ impl Operacion for Pausar {
         if !cuerpo.en_pausa() {
             // La retomada de una pausa anterior no vale para esta.
             cuerpo.poner_retomada(&self.retomada);
+            self.aplicar_coste(&mut t, &mut cuerpo);
             return Ok(self.base.escribir(t, cuerpo, PAUSA));
         }
         // Ya en pausa: sin fila nueva; solo lo nuevo de la retomada (otro
@@ -270,7 +318,9 @@ impl Operacion for Pausar {
                 .or_else(|| antes.commit.clone()),
             nota: self.retomada.nota.clone().or_else(|| antes.nota.clone()),
         };
-        if nueva == antes {
+        // Y la diferencia del coste, si crecio desde lo ya anotado.
+        let sumado = self.aplicar_coste(&mut t, &mut cuerpo);
+        if nueva == antes && !sumado {
             return Ok(Vec::new());
         }
         cuerpo.poner_retomada(&nueva);
@@ -280,7 +330,7 @@ impl Operacion for Pausar {
 
 /// Reconstruye una operacion de este modulo desde su anotacion (para el
 /// catalogo): `descartar|TASK-NNN|<id>|<login>|<motivo>`,
-/// `pausa|TASK-NNN|<id>|<login>|<instante>[|<commit>|<nota>]` o
+/// `pausa|TASK-NNN|<id>|<login>|<instante>[|<commit>|<nota>[|<sesion>|<fase>|<e>|<cw>|<cr>|<s>]]` o
 /// `reanudar|TASK-NNN|<id>|<login>|<instante>`. Se re-ejecuta
 /// sin persona delante: `decidido_por: agente`, como en
 /// [`crate::toma::desde_anotacion`].
@@ -298,26 +348,52 @@ pub fn desde_anotacion(a: &str) -> Option<Box<dyn Operacion>> {
             motivo: resto.to_owned(),
         })),
         PAUSA | REANUDAR => {
-            let mut campos = resto.split('|');
-            let ahora: u64 = campos.next()?.parse().ok()?;
-            let retomada = match (nombre, campos.next(), campos.next(), campos.next()) {
-                (_, None, _, _) => Retomada::default(),
-                (PAUSA, Some(commit), Some(nota), None) => Retomada {
-                    commit: campo(commit, crate::git::es_sha)?,
-                    nota: campo(nota, nota_valida)?,
-                },
+            let campos: Vec<&str> = resto.split('|').collect();
+            let ahora: u64 = campos.first()?.parse().ok()?;
+            let (retomada, coste) = match (nombre, campos.get(1..).unwrap_or_default()) {
+                (_, []) => (Retomada::default(), None),
+                (PAUSA, [commit, nota, medido @ ..]) if matches!(medido.len(), 0 | 6) => (
+                    Retomada {
+                        commit: campo(commit, crate::git::es_sha)?,
+                        nota: campo(nota, nota_valida)?,
+                    },
+                    coste_de(medido),
+                ),
                 _ => return None,
             };
             Some(Box::new(Pausar {
                 base: Lanzada::nueva(id, asignado, "agente", ahora),
                 reanudar: nombre == REANUDAR,
                 retomada,
+                coste,
+                aplicado: Cell::new(None),
             }))
         }
         _ => None,
     }
 }
 
+/// El coste de la anotacion de una pausa (`<sesion>|<fase>|<e>|<cw>|<cr>|<s>`);
+/// sin esos campos o con alguno ilegible, `None`: la pausa se re-ejecuta
+/// sin coste (nunca vuelve a medir) en vez de perderse.
+fn coste_de(medido: &[&str]) -> Option<Coste> {
+    let [sesion, fase, e, cw, cr, s] = medido else {
+        return None;
+    };
+    let n = |x: &str| -> Option<u64> {
+        (!x.is_empty() && x.bytes().all(|b| b.is_ascii_digit()))
+            .then(|| x.parse().ok())
+            .flatten()
+    };
+    let uso = Uso::de_campos([n(e)?, n(cw)?, n(cr)?, n(s)?]);
+    let vale = crate::transcripcion::sesion_valida(sesion) && FASES_TOKENS.contains(fase);
+    vale.then(|| Coste {
+        sesion: (*sesion).to_owned(),
+        fase: (*fase).to_owned(),
+        uso,
+    })
+}
+
 /// Un campo opcional de la anotacion de la pausa: vacio, `Some(None)`; que
 /// vale, `Some(Some(_))`; que no vale, `None` (anotacion ilegible).
 fn campo(texto: &str, vale: fn(&str) -> bool) -> Option<Option<String>> {
@@ -510,6 +586,129 @@ mod tests {
         }
     }
 
+    /// Lo medido de la sesion `s-1`, acumulado.
+    fn medido(uso: [u64; 4]) -> Coste {
+        Coste {
+            sesion: "s-1".to_owned(),
+            fase: crate::tarea::FASE_PAUSA.to_owned(),
+            uso: Uso::de_campos(uso),
+        }
+    }
+
+    /// `tokens_implementacion` de un `tarea.md`.
+    fn tokens(md: &str) -> Option<u64> {
+        match crate::tarea::leer(md) {
+            Ok(crate::tarea::Documento::Formato2(t, _)) => t.tokens_implementacion,
+            _ => None,
+        }
+    }
+
+    /// TASK-172b C1 y C2 (unitario): la pausa con coste escribe la fila de
+    /// `## Coste` y `tokens_implementacion` en el mismo `tarea.md` que su
+    /// fila `pausa`; repetida con la misma cifra no escribe nada; con una
+    /// mayor, solo la diferencia (`dif:`), sin otra fila de transicion.
+    #[test]
+    fn pausa_con_coste_resta_lo_ya_anotado() {
+        let antes = md("TASK-001", "en-curso", Some(ana().asignado()));
+        let s = estado(&[("TASK-001", antes)]);
+        let op = Pausar::nueva("TASK-001", &ana(), false, AHORA).con_coste(medido([1, 2, 3, 4]));
+        let r = op.aplicar(&s);
+        assert_eq!(r.as_ref().map(Vec::len), Ok(1));
+        let pausada = texto(&r);
+        assert_eq!(op.aplicado(), Some(Aplicado::Sumado(10)));
+        assert_eq!(tokens(&pausada), Some(10));
+        let c = Cuerpo::leer(&pausada);
+        assert!(c.en_pausa());
+        let filas = c.costes();
+        assert_eq!(
+            filas
+                .iter()
+                .map(|f| (f.fuente, f.total()))
+                .collect::<Vec<_>>(),
+            [("sesion:s-1", "10")]
+        );
+        assert_eq!(filas[0].texto_fecha, instante(AHORA));
+        let s = estado(&[("TASK-001", pausada)]);
+        assert_eq!(op.aplicar(&s), Ok(Vec::new()));
+        assert_eq!(op.aplicado(), Some(Aplicado::Sumado(0)));
+        let mas = Pausar::nueva("TASK-001", &ana(), false, AHORA).con_coste(medido([1, 2, 13, 4]));
+        let otra = texto(&mas.aplicar(&s));
+        assert_eq!(tokens(&otra), Some(20));
+        let c2 = Cuerpo::leer(&otra);
+        assert_eq!(c2.transiciones().len(), c.transiciones().len());
+        assert_eq!(
+            c2.costes()
+                .iter()
+                .map(|f| (f.fuente, f.total()))
+                .collect::<Vec<_>>(),
+            [("sesion:s-1", "10"), ("sesion:dif:s-1", "10")]
+        );
+        // Reanudar no toca el coste.
+        let s = estado(&[("TASK-001", otra.clone())]);
+        let vuelta = texto(&Pausar::nueva("TASK-001", &ana(), true, AHORA).aplicar(&s));
+        assert_eq!(tokens(&vuelta), Some(20));
+        assert_eq!(Cuerpo::leer(&vuelta).costes().len(), 2);
+    }
+
+    /// TASK-172b C2 (unitario): la anotacion lleva la cifra ACUMULADA y va y
+    /// vuelta (con y sin retomada); re-ejecutar la pendiente dos veces deja
+    /// una sola fila; una pendiente sin cifra (la de TASK-172a) o con la
+    /// cifra ilegible se re-ejecuta como pausa sin coste: nunca mide.
+    #[test]
+    fn pendiente_con_coste_no_duplica() -> Result<(), String> {
+        let op = Pausar::nueva("TASK-001", &ana(), false, AHORA).con_coste(medido([1, 2, 3, 4]));
+        let a = op.anotacion();
+        assert_eq!(
+            a,
+            "pausa|TASK-001|7|ana|1794910830|||s-1|implementacion|1|2|3|4"
+        );
+        let leida = |a: &str| desde_anotacion(a).ok_or_else(|| format!("ilegible: {a}"));
+        assert_eq!(leida(&a)?.anotacion(), a);
+        let s = estado(&[(
+            "TASK-001",
+            md("TASK-001", "en-curso", Some(ana().asignado())),
+        )]);
+        let una = texto(&leida(&a)?.aplicar(&s));
+        assert_eq!(tokens(&una), Some(10));
+        let s2 = estado(&[("TASK-001", una.clone())]);
+        assert_eq!(leida(&a)?.aplicar(&s2), Ok(Vec::new()));
+        assert_eq!(Cuerpo::leer(&una).costes().len(), 1);
+        for sin in [
+            "pausa|TASK-001|7|ana|1794910830",
+            "pausa|TASK-001|7|ana|1794910830||",
+            "pausa|TASK-001|7|ana|1794910830|||s-1|implementacion|1|x|3|4",
+            "pausa|TASK-001|7|ana|1794910830|||s-1|implementacion|1||3|4",
+            "pausa|TASK-001|7|ana|1794910830|||../s|implementacion|1|2|3|4",
+            "pausa|TASK-001|7|ana|1794910830|||s-1|plan|1|2|3|4",
+        ] {
+            let p = texto(&leida(sin)?.aplicar(&s));
+            let c = Cuerpo::leer(&p);
+            assert!(c.en_pausa(), "{sin}");
+            assert!(c.costes().is_empty(), "{sin}");
+            assert_eq!(tokens(&p), None, "{sin}");
+        }
+        for mala in [
+            "pausa|TASK-001|7|ana|1|||s-1|implementacion|1|2|3",
+            "pausa|TASK-001|7|ana|1|||s-1|implementacion|1|2|3|4|5",
+            "pausa|TASK-001|7|ana|1|xyz||s-1|implementacion|1|2|3|4",
+            "reanudar|TASK-001|7|ana|1|||s-1|implementacion|1|2|3|4",
+        ] {
+            assert!(desde_anotacion(mala).is_none(), "{mala}");
+        }
+        let sha = "a".repeat(40);
+        let con = op.con_retomada(Retomada {
+            commit: Some(sha.clone()),
+            nota: Some("n".to_owned()),
+        });
+        let a = con.anotacion();
+        assert_eq!(
+            a,
+            format!("pausa|TASK-001|7|ana|1794910830|{sha}|n|s-1|implementacion|1|2|3|4")
+        );
+        assert_eq!(leida(&a)?.anotacion(), a);
+        Ok(())
+    }
+
     /// Criterio 2 de TASK-039: con el modo congelado por `tc2 plan`, la
     /// fila de la pausa lleva ese modo, no `manual` fijo.
     #[test]
diff --git a/crates/tc2/src/estimacion/real.rs b/crates/tc2/src/estimacion/real.rs
index 689b62a5..d4680c10 100644
--- a/crates/tc2/src/estimacion/real.rs
+++ b/crates/tc2/src/estimacion/real.rs
@@ -15,8 +15,6 @@
 //!
 //! Puro: no lee git ni ficheros.
 
-use crate::fecha::segundos_de;
-use crate::tabla_md::{celda, tabla};
 use crate::tarea::Cuerpo;
 
 /// Minutos a partir de los cuales un hueco sin eventos cuenta solo eso
@@ -139,10 +137,10 @@ pub fn eventos(cuerpo: &Cuerpo, commits: Vec<i64>) -> Eventos {
             None => ev.filas_malas += 1,
         }
     }
-    for f in tabla(cuerpo.seccion("Coste").map_or("", |s| s.texto.as_str())) {
-        let total = celda(&f, "total").unwrap_or_default();
+    for f in cuerpo.costes() {
+        let total = f.total();
         let total_ok = total.is_empty() || total.parse::<i64>().is_ok();
-        match celda(&f, "fecha").and_then(segundos_de) {
+        match f.fecha {
             Some(ts) if total_ok => ev.coste.push(ts),
             _ => ev.filas_malas += 1,
         }
diff --git a/crates/tc2/src/i18n/catalogo/ciclo.rs b/crates/tc2/src/i18n/catalogo/ciclo.rs
index d5a820e5..ed2f6009 100644
--- a/crates/tc2/src/i18n/catalogo/ciclo.rs
+++ b/crates/tc2/src/i18n/catalogo/ciclo.rs
@@ -31,8 +31,8 @@ crate::i18n::textos! {
         en: "usage: descartar [--json] TASK-NNN \"<reason>\"",
     }
     USO_PAUSA {
-        es: "uso: pausa [--json] TASK-NNN [--nota \"<texto>\"]",
-        en: "usage: pausa [--json] TASK-NNN [--nota \"<text>\"]",
+        es: "uso: pausa [--json] TASK-NNN [--nota \"<texto>\"] [--sesion <id>]",
+        en: "usage: pausa [--json] TASK-NNN [--nota \"<text>\"] [--sesion <id>]",
     }
     NOTA_INVALIDA {
         es: "la nota de retomada no puede estar vacia ni llevar saltos de linea, caracteres de control o |, y tiene como mucho {max} caracteres",
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index be3ff8c3..229da702 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -72,6 +72,7 @@ mod tabla_md;
 pub mod tablero;
 pub mod tarea;
 pub mod toma;
+pub mod transcripcion;
 pub mod verificacion;
 pub mod version;
 mod yaml;
@@ -180,8 +181,9 @@ where
         }),
         ciclo::PAUSA | ciclo::REANUDAR => {
             let reanudar = orden == ciclo::REANUDAR;
+            let claude = dir_claude();
             de_una_tarea(orden, (json, idioma), |e| {
-                ciclo::orden_pausa(&resto, reanudar, e)
+                ciclo::orden_pausa(&resto, reanudar, e, claude.as_deref())
             })
         }
         ciclo::LIBERAR => de_una_tarea(ciclo::LIBERAR, (json, idioma), |e| {
diff --git a/crates/tc2/src/lote/mod.rs b/crates/tc2/src/lote/mod.rs
index 6d96a71d..8c87b45f 100644
--- a/crates/tc2/src/lote/mod.rs
+++ b/crates/tc2/src/lote/mod.rs
@@ -59,9 +59,10 @@
 //! paradas); la tarea tipica, la mediana de las integradas (0 sin ninguna,
 //! D-d2). Divergencias con el ADR F1-16, anotadas sin editarlo (D-d4): los
 //! tokens salen del frontmatter de cada tarea y no de un contador del lote
-//! (D3; ningun codigo de `tc2` escribe aun `tokens_*`, asi que
-//! `--presupuesto-tokens` solo para con lo que alguien anoto, y el tope
-//! fiable es `--presupuesto-tiempo`), y el tiempo va en minutos y no en
+//! (D3; en `tc2` solo `pausa --sesion` escribe `tokens_implementacion`,
+//! desde TASK-172b, asi que `--presupuesto-tokens` para con lo que se
+//! registro al pausar o anoto alguien, y el tope fiable sigue siendo
+//! `--presupuesto-tiempo`), y el tiempo va en minutos y no en
 //! horas (D-d3).
 //!
 //! Progreso (F4-9): tras `crear-rama-lote`, `reservar` e `integrar`
diff --git a/crates/tc2/src/tarea/coste.rs b/crates/tc2/src/tarea/coste.rs
new file mode 100644
index 00000000..6a6623bd
--- /dev/null
+++ b/crates/tc2/src/tarea/coste.rs
@@ -0,0 +1,481 @@
+//! `## Coste` de `tarea.md` (TASK-172b): el desglose del coste por fase de
+//! la 0.16 (`core/coste-registro.ts`), la misma tabla de 11 columnas que
+//! escribe `taskctl registrar-coste`, y la fila que anade `tc2 pausa` con
+//! lo medido en la transcripcion de una sesion: fuente `sesion:<id>`, o
+//! `sesion:dif:<id>` si ya habia filas suyas (`filasDeVolcado` de
+//! `core/coste-automatico.ts`, para una sola fuente).
+//!
+//! La cifra medida es ACUMULADA (todo lo de la sesion dentro de las
+//! ventanas): [`Coste::aplicar_a`] resta lo que ya suman las filas de esa
+//! sesion y solo anade la diferencia, con `tokens_<fase>` del frontmatter
+//! en el mismo `tarea.md`. Repetir no duplica: sin diferencia no escribe.
+//!
+//! Como la 0.16, no escribe nada (fallo cerrado) si la sesion ya esta
+//! anotada en otra fase, junto a otros ids o sin desglose, si algun campo
+//! encoge (otra transcripcion, o recortada) o si el total dejaria de ser un
+//! entero seguro para la 0.16 (2^53 - 1). `lecturas` va como `-`: tc2 no
+//! cuenta las lecturas (no porta `esComandoBashDeLectura`), y `-` es «sin
+//! dato», no 0 (`leerNumero` de la 0.16 lo admite).
+//!
+//! Puro: no lee ficheros; la medida es de [`crate::transcripcion`].
+
+use super::{Cuerpo, Tarea};
+use crate::metricas::FASES_TOKENS;
+use crate::tabla_md::{celda, tabla};
+
+/// Titulo de la seccion del desglose del coste.
+const COSTE: &str = "Coste";
+
+/// Cabecera de la tabla (`CABECERA_COSTE` de la 0.16, 11 columnas desde
+/// TASK-081) con su separador.
+const CABECERA_COSTE: &str = "| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |\n|---|---|---|---|---|---|---|---|---|---|---|\n";
+
+/// Prefijo de la fuente del hilo principal de una sesion (TASK-085 de la
+/// 0.16).
+const PREFIJO_SESION: &str = "sesion:";
+
+/// Prefijo de un id cuya fila es la diferencia con lo ya anotado
+/// (TASK-065 de la 0.16).
+const PREFIJO_DIFERENCIA: &str = "dif:";
+
+/// Celda sin dato (no es 0).
+const SIN_DATO: &str = "-";
+
+/// Mayor entero que la 0.16 lee de una celda (`Number.isSafeInteger`).
+const ENTERO_SEGURO: u64 = (1 << 53) - 1;
+
+/// Fase del coste de `tc2 pausa`: las ventanas de la 0.16 van de cada
+/// `start` a la `review` siguiente, asi que lo medido es implementacion.
+pub const FASE_PAUSA: &str = FASES_TOKENS[1];
+
+/// Los cuatro campos del `usage` de una transcripcion, sumados.
+#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
+pub struct Uso {
+    /// `input_tokens`.
+    pub entrada: u64,
+    /// `cache_creation_input_tokens`.
+    pub cache_escritura: u64,
+    /// `cache_read_input_tokens`.
+    pub cache_lectura: u64,
+    /// `output_tokens`.
+    pub salida: u64,
+}
+
+impl Uso {
+    /// Los cuatro campos en el orden de la tabla.
+    pub fn campos(&self) -> [u64; 4] {
+        [
+            self.entrada,
+            self.cache_escritura,
+            self.cache_lectura,
+            self.salida,
+        ]
+    }
+
+    /// Lo contrario de [`Uso::campos`].
+    pub fn de_campos([entrada, cache_escritura, cache_lectura, salida]: [u64; 4]) -> Self {
+        Self {
+            entrada,
+            cache_escritura,
+            cache_lectura,
+            salida,
+        }
+    }
+
+    /// Los tokens procesados: la suma de los cuatro campos.
+    pub fn total(&self) -> u64 {
+        self.campos().into_iter().fold(0, u64::saturating_add)
+    }
+}
+
+/// Lo medido de una sesion al parar: la cifra ACUMULADA de su transcripcion
+/// en las ventanas, la fase a la que va y la sesion.
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub struct Coste {
+    /// Id de la sesion de Claude Code ([`crate::transcripcion::sesion_valida`]).
+    pub sesion: String,
+    /// Fase, una de [`FASES_TOKENS`].
+    pub fase: String,
+    /// Lo medido, acumulado.
+    pub uso: Uso,
+}
+
+/// Lo que hizo [`Coste::aplicar_a`].
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+pub enum Aplicado {
+    /// Fila escrita y `tokens_<fase>` sumado con esta diferencia (0 si no
+    /// habia nada nuevo y no se escribio nada).
+    Sumado(u64),
+    /// No se escribio nada por este motivo (`otra-fase`, `sin-reparto`,
+    /// `encoge`, `fuera-de-rango`, `fase-invalida`).
+    Omitido(&'static str),
+}
+
+/// Una fila de `## Coste` leida ([`Cuerpo::costes`]): las celdas tal cual
+/// (vacias sin la columna).
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+pub struct FilaCoste<'a> {
+    /// Instante en segundos desde 1970 (UTC); `None` si la fecha no tiene
+    /// la forma exacta `AAAA-MM-DDTHH:MM:SSZ`.
+    pub fecha: Option<i64>,
+    /// La celda `fecha` tal cual.
+    pub texto_fecha: &'a str,
+    /// `diseno`, `implementacion` o `revision`.
+    pub fase: &'a str,
+    /// `agente:<id>[,<id>...]`, `sesion:<id>` o `manual`.
+    pub fuente: &'a str,
+    /// `entrada`, `cache_escritura`, `cache_lectura`, `salida`, `lecturas`
+    /// y `total`, en ese orden.
+    pub numeros: [&'a str; 6],
+}
+
+impl Cuerpo {
+    /// Las filas de `## Coste` en el orden del fichero, por su cabecera
+    /// (el unico lector, como [`Cuerpo::transiciones`]). Sin seccion o sin
+    /// cabecera y separador, ninguna.
+    pub fn costes(&self) -> Vec<FilaCoste<'_>> {
+        let texto = self.seccion(COSTE).map_or("", |s| s.texto.as_str());
+        tabla(texto)
+            .iter()
+            .map(|f| {
+                let c = |k: &str| celda(f, k).unwrap_or_default();
+                FilaCoste {
+                    fecha: celda(f, "fecha").and_then(crate::fecha::segundos_de),
+                    texto_fecha: c("fecha"),
+                    fase: c("fase"),
+                    fuente: c("fuente"),
+                    numeros: [
+                        c("entrada"),
+                        c("cache_escritura"),
+                        c("cache_lectura"),
+                        c("salida"),
+                        c("lecturas"),
+                        c("total"),
+                    ],
+                }
+            })
+            .collect()
+    }
+}
+
+/// Una celda numerica como `leerNumero` de la 0.16: `-` es `Some(None)`
+/// (sin dato); un entero seguro, `Some(Some(n))`; otra cosa, `None`.
+fn numero(c: &str) -> Option<Option<u64>> {
+    if c == SIN_DATO {
+        return Some(None);
+    }
+    let ok = !c.is_empty() && c.bytes().all(|b| b.is_ascii_digit());
+    ok.then(|| c.parse().ok().filter(|n| *n <= ENTERO_SEGURO))
+        .flatten()
+        .map(Some)
+}
+
+/// Lo que cuenta de una fila valida para restar lo ya anotado.
+struct Anotada<'a> {
+    fase: &'a str,
+    fuente: &'a str,
+    /// Los cuatro campos del `usage`; `None` si alguno no tiene dato.
+    desglose: Option<[u64; 4]>,
+    total: u64,
+}
+
+impl<'a> FilaCoste<'a> {
+    /// La celda `total` tal cual.
+    pub fn total(&self) -> &'a str {
+        self.numeros[5]
+    }
+
+    /// La fila si la leeria `leerCostes` de la 0.16: fecha de instante o
+    /// de dia, una fase de [`FASES_TOKENS`], fuente, numeros validos y
+    /// `total` con dato. Si no, `None` (no cuenta).
+    fn anotada(&self) -> Option<Anotada<'a>> {
+        let dia =
+            self.texto_fecha.len() == 10 && crate::fecha::ms_de_iso(self.texto_fecha).is_some();
+        if (self.fecha.is_none() && !dia)
+            || !FASES_TOKENS.contains(&self.fase)
+            || self.fuente.is_empty()
+        {
+            return None;
+        }
+        let mut n = [None; 6];
+        for (v, c) in n.iter_mut().zip(self.numeros) {
+            *v = numero(c)?;
+        }
+        let [e, cw, cr, s, _, total] = n;
+        let desglose = e
+            .zip(cw)
+            .zip(cr)
+            .zip(s)
+            .map(|(((e, cw), cr), s)| [e, cw, cr, s]);
+        Some(Anotada {
+            fase: self.fase,
+            fuente: self.fuente,
+            desglose,
+            total: total?,
+        })
+    }
+}
+
+/// Los ids de una fuente `sesion:a,dif:b`, con si son diferencia; vacio si
+/// no es de sesion (`idsDeFuente` de la 0.16, para el prefijo `sesion:`).
+fn ids_de_sesion(fuente: &str) -> Vec<(&str, bool)> {
+    let Some(resto) = fuente.strip_prefix(PREFIJO_SESION) else {
+        return Vec::new();
+    };
+    resto
+        .split(',')
+        .map(str::trim)
+        .filter(|s| !s.is_empty())
+        .map(|s| match s.strip_prefix(PREFIJO_DIFERENCIA) {
+            Some(id) => (id, true),
+            None => (s, false),
+        })
+        .collect()
+}
+
+/// `tokens_<fase>` de `t`, por la posicion de `fase` en [`FASES_TOKENS`].
+fn tokens_de<'t>(t: &'t mut Tarea, fase: &str) -> Option<&'t mut Option<u64>> {
+    match FASES_TOKENS.iter().position(|f| *f == fase)? {
+        0 => Some(&mut t.tokens_diseno),
+        1 => Some(&mut t.tokens_implementacion),
+        2 => Some(&mut t.tokens_revision),
+        _ => None,
+    }
+}
+
+impl Coste {
+    /// Anade a `cuerpo` la fila de lo que crecio la sesion desde lo ya
+    /// anotado (con fecha `fecha`, `AAAA-MM-DDTHH:MM:SSZ`) y lo suma a
+    /// `tokens_<fase>` de `t`, todo o nada (ver la cabecera del modulo).
+    pub fn aplicar_a(&self, t: &mut Tarea, cuerpo: &mut Cuerpo, fecha: &str) -> Aplicado {
+        if !FASES_TOKENS.contains(&self.fase.as_str()) {
+            return Aplicado::Omitido("fase-invalida");
+        }
+        let filas = cuerpo.costes();
+        let suyas: Vec<Anotada<'_>> = filas
+            .iter()
+            .filter_map(FilaCoste::anotada)
+            .filter(|a| {
+                ids_de_sesion(a.fuente)
+                    .iter()
+                    .any(|(id, _)| *id == self.sesion)
+            })
+            .collect();
+        if suyas.iter().any(|a| a.fase != self.fase) {
+            return Aplicado::Omitido("otra-fase");
+        }
+        let mut anotado = [0u64; 4];
+        let mut anotado_total = 0u64;
+        for a in &suyas {
+            let Some(d) = a.desglose.filter(|_| ids_de_sesion(a.fuente).len() == 1) else {
+                return Aplicado::Omitido("sin-reparto");
+            };
+            for (x, y) in anotado.iter_mut().zip(d) {
+                *x = x.saturating_add(y);
+            }
+            anotado_total = anotado_total.saturating_add(a.total);
+        }
+        let medido = self.uso.campos();
+        let mut delta = [0u64; 4];
+        for ((d, m), a) in delta.iter_mut().zip(medido).zip(anotado) {
+            let Some(x) = m.checked_sub(a) else {
+                return Aplicado::Omitido("encoge");
+            };
+            *d = x;
+        }
+        let Some(total) = self.uso.total().checked_sub(anotado_total) else {
+            return Aplicado::Omitido("encoge");
+        };
+        if total == 0 {
+            return Aplicado::Sumado(0);
+        }
+        let Some(campo) = tokens_de(t, &self.fase) else {
+            return Aplicado::Omitido("fase-invalida");
+        };
+        let Some(nuevo) = campo
+            .unwrap_or(0)
+            .checked_add(total)
+            .filter(|n| *n <= ENTERO_SEGURO)
+        else {
+            return Aplicado::Omitido("fuera-de-rango");
+        };
+        *campo = Some(nuevo);
+        let dif = if suyas.is_empty() {
+            ""
+        } else {
+            PREFIJO_DIFERENCIA
+        };
+        let [e, cw, cr, s] = delta;
+        let fila = format!(
+            "| {fecha} | {} | {PREFIJO_SESION}{dif}{} | {e} | {cw} | {cr} | {s} | {SIN_DATO} | {total} | {SIN_DATO} | {SIN_DATO} |\n",
+            self.fase, self.sesion
+        );
+        cuerpo.anadir_fila(COSTE, CABECERA_COSTE, &fila);
+        Aplicado::Sumado(total)
+    }
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    const FECHA: &str = "2026-11-17T10:20:30Z";
+
+    fn tarea() -> Tarea {
+        Tarea::nueva("TASK-001", "Uno", "2026-11-01")
+    }
+
+    fn coste(sesion: &str, uso: [u64; 4]) -> Coste {
+        Coste {
+            sesion: sesion.to_owned(),
+            fase: FASE_PAUSA.to_owned(),
+            uso: Uso::de_campos(uso),
+        }
+    }
+
+    /// C1: la primera vez, una fila `sesion:<id>` de 11 columnas al final
+    /// del cuerpo (seccion nueva) y `tokens_implementacion` con su total,
+    /// en el mismo `tarea.md`.
+    #[test]
+    fn primera_fila_y_tokens_de_la_fase() {
+        let mut t = tarea();
+        t.tokens_implementacion = Some(5);
+        let mut c = Cuerpo::plantilla();
+        let r = coste("s-1", [1, 20, 300, 4]).aplicar_a(&mut t, &mut c, FECHA);
+        assert_eq!(r, Aplicado::Sumado(325));
+        assert_eq!(t.tokens_implementacion, Some(330));
+        let fila = format!(
+            "| {FECHA} | implementacion | sesion:s-1 | 1 | 20 | 300 | 4 | - | 325 | - | - |\n"
+        );
+        assert!(
+            c.escribir()
+                .ends_with(&format!("\n\n## Coste\n\n{CABECERA_COSTE}{fila}")),
+            "{}",
+            c.escribir()
+        );
+        let filas = c.costes();
+        assert_eq!(filas.len(), 1);
+        assert_eq!(filas[0].fuente, "sesion:s-1");
+        assert_eq!(filas[0].numeros, ["1", "20", "300", "4", "-", "325"]);
+        assert_eq!(filas[0].fecha, crate::fecha::segundos_de(FECHA));
+    }
+
+    /// C2: la misma cifra otra vez no escribe nada (ni toca los tokens); una
+    /// mayor anade solo la diferencia como `sesion:dif:<id>`; otra sesion es
+    /// otra fila entera.
+    #[test]
+    fn repetir_resta_lo_ya_anotado() {
+        let mut t = tarea();
+        let mut c = Cuerpo::plantilla();
+        let medido = coste("s-1", [1, 20, 300, 4]);
+        assert_eq!(
+            medido.aplicar_a(&mut t, &mut c, FECHA),
+            Aplicado::Sumado(325)
+        );
+        let (t1, c1) = (t.clone(), c.clone());
+        assert_eq!(medido.aplicar_a(&mut t, &mut c, FECHA), Aplicado::Sumado(0));
+        assert_eq!((&t, &c), (&t1, &c1));
+        let mas = coste("s-1", [2, 20, 310, 6]);
+        assert_eq!(mas.aplicar_a(&mut t, &mut c, FECHA), Aplicado::Sumado(13));
+        assert_eq!(t.tokens_implementacion, Some(338));
+        assert!(
+            c.escribir().ends_with(&format!(
+                "| {FECHA} | implementacion | sesion:dif:s-1 | 1 | 0 | 10 | 2 | - | 13 | - | - |\n"
+            )),
+            "{}",
+            c.escribir()
+        );
+        assert_eq!(mas.aplicar_a(&mut t, &mut c, FECHA), Aplicado::Sumado(0));
+        let otra = coste("s-2", [0, 0, 7, 0]);
+        assert_eq!(otra.aplicar_a(&mut t, &mut c, FECHA), Aplicado::Sumado(7));
+        assert_eq!(t.tokens_implementacion, Some(345));
+        assert_eq!(c.costes().len(), 3);
+    }
+
+    /// Los fallos cerrados de la 0.16: anotada en otra fase, junto a otros
+    /// ids o sin desglose, un campo que encoge, un total fuera de rango o una
+    /// fase que no existe. Nada cambia.
+    #[test]
+    fn fallos_cerrados_sin_tocar_nada() {
+        let cabecera = format!("## Coste\n\n{CABECERA_COSTE}");
+        for (filas, medido, motivo) in [
+            (
+                "| 2026-11-01T00:00:00Z | diseno | sesion:s-1 | 1 | 1 | 1 | 1 | - | 4 | - | - |\n",
+                [9, 9, 9, 9],
+                "otra-fase",
+            ),
+            (
+                "| 2026-11-01T00:00:00Z | implementacion | sesion:s-1,s-9 | 1 | 1 | 1 | 1 | - | 4 | - | - |\n",
+                [9, 9, 9, 9],
+                "sin-reparto",
+            ),
+            (
+                "| 2026-11-01 | implementacion | sesion:s-1 | - | - | - | - | - | 4 | - | - |\n",
+                [9, 9, 9, 9],
+                "sin-reparto",
+            ),
+            (
+                "| 2026-11-01T00:00:00Z | implementacion | sesion:s-1 | 1 | 5 | 1 | 1 | - | 8 | - | - |\n",
+                [9, 4, 9, 9],
+                "encoge",
+            ),
+            ("", [ENTERO_SEGURO, 1, 0, 0], "fuera-de-rango"),
+        ] {
+            let mut t = tarea();
+            let mut c = Cuerpo::leer(&format!("{cabecera}{filas}"));
+            let antes = (t.clone(), c.clone());
+            let r = coste("s-1", medido).aplicar_a(&mut t, &mut c, FECHA);
+            assert_eq!(r, Aplicado::Omitido(motivo), "{filas}");
+            assert_eq!((t, c), antes, "{filas}");
+        }
+        let mut malo = coste("s-1", [1, 1, 1, 1]);
+        malo.fase = "plan".to_owned();
+        let (mut t, mut c) = (tarea(), Cuerpo::plantilla());
+        assert_eq!(
+            malo.aplicar_a(&mut t, &mut c, FECHA),
+            Aplicado::Omitido("fase-invalida")
+        );
+        assert_eq!(c, Cuerpo::plantilla());
+    }
+
+    /// Las filas que la 0.16 no leeria no cuentan para restar (fecha,
+    /// fase o numeros que no valen); las de otra fuente con el mismo id
+    /// tampoco (`agente:s-1`, `manual`).
+    #[test]
+    fn solo_restan_las_filas_validas_de_la_sesion() {
+        let filas = "| x | implementacion | sesion:s-1 | 1 | 1 | 1 | 1 | - | 4 | - | - |\n\
+                     | 2026-11-01T00:00:00Z | plan | sesion:s-1 | 1 | 1 | 1 | 1 | - | 4 | - | - |\n\
+                     | 2026-11-01T00:00:00Z | implementacion | sesion:s-1 | 1 | a | 1 | 1 | - | 4 | - | - |\n\
+                     | 2026-11-01T00:00:00Z | implementacion | agente:s-1 | 1 | 1 | 1 | 1 | - | 4 | - | - |\n\
+                     | 2026-11-01T00:00:00Z | implementacion | manual | - | - | - | - | - | 4 | - | - |\n";
+        let mut c = Cuerpo::leer(&format!("## Coste\n\n{CABECERA_COSTE}{filas}"));
+        let mut t = tarea();
+        let r = coste("s-1", [1, 1, 1, 1]).aplicar_a(&mut t, &mut c, FECHA);
+        assert_eq!(r, Aplicado::Sumado(4));
+        assert!(
+            c.escribir().ends_with(&format!(
+                "| {FECHA} | implementacion | sesion:s-1 | 1 | 1 | 1 | 1 | - | 4 | - | - |\n"
+            )),
+            "{}",
+            c.escribir()
+        );
+    }
+
+    #[test]
+    fn celdas_numericas_como_la_016() {
+        assert_eq!(numero("-"), Some(None));
+        assert_eq!(numero("0"), Some(Some(0)));
+        assert_eq!(
+            numero(&ENTERO_SEGURO.to_string()),
+            Some(Some(ENTERO_SEGURO))
+        );
+        for malo in ["", "+1", "1.5", "-1", &(ENTERO_SEGURO + 1).to_string()] {
+            assert_eq!(numero(malo), None, "{malo}");
+        }
+        assert_eq!(
+            ids_de_sesion("sesion: a ,dif:b,,"),
+            [("a", false), ("b", true)]
+        );
+        assert!(ids_de_sesion("agente:a").is_empty());
+    }
+}
diff --git a/crates/tc2/src/tarea/cuerpo.rs b/crates/tc2/src/tarea/cuerpo.rs
index 9456b010..b1728ca2 100644
--- a/crates/tc2/src/tarea/cuerpo.rs
+++ b/crates/tc2/src/tarea/cuerpo.rs
@@ -189,7 +189,17 @@ impl Cuerpo {
             "| {} | {} | {} | {} | {} |\n",
             t.fecha, t.fase, t.modo, t.decidido_por, t.version
         );
-        if let Some(s) = self.secciones.iter_mut().find(|s| s.titulo == TRANSICIONES) {
+        self.anadir_fila(TRANSICIONES, CABECERA_TRANSICIONES, &fila);
+    }
+
+    /// Anade `fila` (con su salto de linea) a la tabla de la seccion
+    /// `titulo`, justo detras de su ultima fila; el resto del cuerpo queda
+    /// byte a byte. Sin tabla, la crea con `cabecera` (cabecera y separador)
+    /// al final de la seccion; sin seccion, la crea al final del cuerpo. El
+    /// mismo algoritmo para `## Transiciones` y `## Coste` (como
+    /// `anadirFilaATabla` de la 0.16, TASK-160c).
+    pub(super) fn anadir_fila(&mut self, titulo: &str, cabecera: &str, fila: &str) {
+        if let Some(s) = self.secciones.iter_mut().find(|s| s.titulo == titulo) {
             let lineas: Vec<&str> = s.texto.split_inclusive('\n').collect();
             let texto = match lineas.iter().rposition(|l| l.trim_start().starts_with('|')) {
                 Some(i) => {
@@ -202,7 +212,7 @@ impl Cuerpo {
                 None => {
                     let mut t = s.texto.clone();
                     separar(&mut t);
-                    format!("{t}{CABECERA_TRANSICIONES}{fila}")
+                    format!("{t}{cabecera}{fila}")
                 }
             };
             s.texto = texto;
@@ -213,8 +223,8 @@ impl Cuerpo {
             None => separar(&mut self.preambulo),
         }
         self.secciones.push(Seccion {
-            titulo: TRANSICIONES.to_owned(),
-            texto: format!("## {TRANSICIONES}\n\n{CABECERA_TRANSICIONES}{fila}"),
+            titulo: titulo.to_owned(),
+            texto: format!("## {titulo}\n\n{cabecera}{fila}"),
         });
     }
 }
diff --git a/crates/tc2/src/tarea/mod.rs b/crates/tc2/src/tarea/mod.rs
index ad3cf6ce..7a39c55c 100644
--- a/crates/tc2/src/tarea/mod.rs
+++ b/crates/tc2/src/tarea/mod.rs
@@ -10,6 +10,7 @@
 //!
 //! Hoja pura: no depende de git, de la red ni de la rama de estado.
 
+mod coste;
 mod cuerpo;
 mod modelo;
 pub mod texto;
@@ -17,6 +18,7 @@ pub(crate) mod yaml;
 
 use std::fmt;
 
+pub use coste::{Aplicado, Coste, FASE_PAUSA, FilaCoste, Uso};
 pub use cuerpo::{Cuerpo, FilaTransicion, PAUSA, REANUDAR, Retomada, Seccion, Transicion};
 pub use modelo::{
     ABIERTOS, Asignado, CERRADOS, COMPLEJIDADES, DESCARTADA, EN_CURSO, EN_DISENO, EN_REVISION,
diff --git a/crates/tc2/src/transcripcion.rs b/crates/tc2/src/transcripcion.rs
new file mode 100644
index 00000000..9f907811
--- /dev/null
+++ b/crates/tc2/src/transcripcion.rs
@@ -0,0 +1,410 @@
+//! Lo que gasto una sesion de Claude Code con la tarea en curso, segun su
+//! transcripcion (TASK-172b). Port minimo de la 0.16:
+//!
+//! - `sumarUsoTranscripcion` (`core/coste-transcripcion.ts`): una linea
+//!   JSON por linea; cuentan las `type: "assistant"` con `message.usage`,
+//!   cada `message.id` UNA vez con su ULTIMA aparicion (el streaming repite
+//!   el id) y las sin id tal cual; un campo ausente o no numerico cuenta 0.
+//!   Lo que no es JSON (tambien la ultima linea a medio escribir de una
+//!   sesion viva) se ignora. Sin `lecturas` (ver [`crate::tarea::Coste`]).
+//! - `ventanasEnCurso` y `filtroDeTarea` (`core/coste-automatico.ts`): de
+//!   cada `start` de `## Transiciones` a la `review` siguiente (o hasta el
+//!   instante de la pausa); una fila sin instante no abre ventana. Una linea
+//!   cuenta si su `timestamp` cae en una ventana, su `gitBranch` (si lo
+//!   trae) es la rama de la tarea y su `cwd` (si lo trae) esta dentro del
+//!   repo. Mismo filtro que la 0.16 para que la fuente `sesion:<id>` sea la
+//!   misma medida en los dos registradores (si no, uno pierde o duplica).
+//! - `transcripcionDeSesion` (`fs/coste-automatico.ts`): la transcripcion
+//!   es `<config>/projects/*/<id>.jsonl` (`<config>`: `CLAUDE_CONFIG_DIR` o
+//!   `~/.claude`). En la 0.16 gana la primera; aqui, con mas de una, no se
+//!   mide (`sesion-ambigua`): no se sabe cual es.
+//!
+//! Ninguna medida inventa una cifra: sin ventana, sin rama, sin
+//! transcripcion o sin lineas que cuenten, [`medir`] dice el motivo.
+
+use std::cell::RefCell;
+use std::collections::HashMap;
+use std::path::{Path, PathBuf};
+
+use serde_json::{Map, Value};
+
+use crate::tarea::{Cuerpo, Uso};
+
+/// Largo maximo de un id de sesion.
+const SESION_MAX: usize = 128;
+
+/// Si `id` vale como id de sesion (`SESION_ID_RE` de la 0.16:
+/// `[0-9A-Za-z_-]{1,128}`). Se valida antes de componer rutas.
+pub fn sesion_valida(id: &str) -> bool {
+    (1..=SESION_MAX).contains(&id.len())
+        && id
+            .bytes()
+            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
+}
+
+/// Intervalos semiabiertos `[desde, hasta)` en milisegundos UTC en los que
+/// la tarea estuvo en curso segun `## Transiciones` (`ventanasEnCurso`).
+pub fn ventanas_en_curso(cuerpo: &Cuerpo, hasta_ms: i64) -> Vec<(i64, i64)> {
+    let mut ventanas = Vec::new();
+    let mut abierta: Option<i64> = None;
+    for f in cuerpo.transiciones() {
+        let Some(t) = f.fecha.map(|s| s.saturating_mul(1000)) else {
+            continue;
+        };
+        match (f.fase, abierta) {
+            ("start", None) => abierta = Some(t),
+            ("review", Some(a)) => {
+                if t > a {
+                    ventanas.push((a, t));
+                }
+                abierta = None;
+            }
+            _ => {}
+        }
+    }
+    if let Some(a) = abierta.filter(|a| hasta_ms > *a) {
+        ventanas.push((a, hasta_ms));
+    }
+    ventanas
+}
+
+/// Una ruta para comparar: canonica si existe (en Windows resuelve los
+/// nombres cortos como `NULLCA~1`), con `/`, sin el prefijo `\\?\` y, en
+/// Windows, en minusculas (como `path.relative` de Node).
+fn normalizar(ruta: &Path) -> String {
+    let r = std::fs::canonicalize(ruta).unwrap_or_else(|_| ruta.to_path_buf());
+    let s = r.to_string_lossy().replace('\\', "/");
+    let s = s.strip_prefix("//?/").unwrap_or(&s);
+    let s = if cfg!(windows) {
+        s.to_lowercase()
+    } else {
+        s.to_owned()
+    };
+    s.trim_end_matches('/').to_owned()
+}
+
+/// El filtro de lineas de una tarea (`filtroDeTarea` de la 0.16).
+pub struct Filtro<'a> {
+    ventanas: &'a [(i64, i64)],
+    rama: &'a str,
+    raiz: String,
+    /// `cwd` ya normalizados: una transcripcion repite el mismo en cada
+    /// linea.
+    vistos: RefCell<HashMap<String, bool>>,
+}
+
+impl<'a> Filtro<'a> {
+    /// El filtro con las `ventanas`, la `rama` de la tarea y la `raiz` del
+    /// repo.
+    pub fn nuevo(ventanas: &'a [(i64, i64)], rama: &'a str, raiz: &Path) -> Self {
+        Self {
+            ventanas,
+            rama,
+            raiz: normalizar(raiz),
+            vistos: RefCell::new(HashMap::new()),
+        }
+    }
+
+    /// Si `cwd` es la raiz o esta dentro.
+    fn dentro(&self, cwd: &str) -> bool {
+        if let Some(v) = self.vistos.borrow().get(cwd) {
+            return *v;
+        }
+        let n = normalizar(Path::new(cwd));
+        let v = n == self.raiz
+            || n.strip_prefix(self.raiz.as_str())
+                .is_some_and(|r| r.starts_with('/'));
+        self.vistos.borrow_mut().insert(cwd.to_owned(), v);
+        v
+    }
+
+    /// Si la linea de asistente `linea` cuenta (ver la cabecera).
+    pub fn incluye(&self, linea: &Map<String, Value>) -> bool {
+        let texto = |k: &str| linea.get(k).and_then(Value::as_str);
+        let Some(t) = texto("timestamp").and_then(crate::fecha::ms_de_iso) else {
+            return false;
+        };
+        if !self.ventanas.iter().any(|(d, h)| t >= *d && t < *h) {
+            return false;
+        }
+        if texto("gitBranch").is_some_and(|r| !r.is_empty() && r != self.rama) {
+            return false;
+        }
+        !texto("cwd").is_some_and(|c| !c.is_empty() && !self.dentro(c))
+    }
+}
+
+/// Un campo del `usage`: entero no negativo; otra cosa, 0.
+fn campo(usage: &Map<String, Value>, k: &str) -> u64 {
+    usage.get(k).and_then(Value::as_u64).unwrap_or(0)
+}
+
+/// Lo gastado segun la transcripcion `texto`, con las lineas de asistente
+/// que `incluir` acepta (ver la cabecera). `None` si ninguna cuenta.
+pub fn sumar_uso(texto: &str, incluir: impl Fn(&Map<String, Value>) -> bool) -> Option<Uso> {
+    let mut por_id: HashMap<String, Uso> = HashMap::new();
+    let mut sin_id: Vec<Uso> = Vec::new();
+    for linea in texto.lines() {
+        if linea.trim().is_empty() {
+            continue;
+        }
+        let Ok(Value::Object(obj)) = serde_json::from_str::<Value>(linea) else {
+            continue;
+        };
+        if obj.get("type").and_then(Value::as_str) != Some("assistant") || !incluir(&obj) {
+            continue;
+        }
+        let Some(mensaje) = obj.get("message").and_then(Value::as_object) else {
+            continue;
+        };
+        let Some(usage) = mensaje.get("usage").and_then(Value::as_object) else {
+            continue;
+        };
+        let uso = Uso {
+            entrada: campo(usage, "input_tokens"),
+            cache_escritura: campo(usage, "cache_creation_input_tokens"),
+            cache_lectura: campo(usage, "cache_read_input_tokens"),
+            salida: campo(usage, "output_tokens"),
+        };
+        match mensaje.get("id").and_then(Value::as_str) {
+            Some(id) if !id.is_empty() => {
+                // La ultima aparicion gana.
+                por_id.insert(id.to_owned(), uso);
+            }
+            _ => sin_id.push(uso),
+        }
+    }
+    if por_id.is_empty() && sin_id.is_empty() {
+        return None;
+    }
+    let mut suma = [0u64; 4];
+    for u in por_id.values().chain(&sin_id) {
+        for (s, x) in suma.iter_mut().zip(u.campos()) {
+            *s = s.saturating_add(x);
+        }
+    }
+    Some(Uso::de_campos(suma))
+}
+
+/// La transcripcion de la sesion `id`: `<config>/projects/*/<id>.jsonl`.
+/// Ninguna, `sin-transcripcion`; mas de una, `sesion-ambigua`.
+pub fn ruta_de_sesion(config: &Path, id: &str) -> Result<PathBuf, &'static str> {
+    let nombre = format!("{id}.jsonl");
+    let halladas: Vec<PathBuf> = std::fs::read_dir(config.join("projects"))
+        .map(|dirs| {
+            dirs.flatten()
+                .map(|d| d.path().join(&nombre))
+                .filter(|p| p.is_file())
+                .collect()
+        })
+        .unwrap_or_default();
+    match halladas.as_slice() {
+        [] => Err("sin-transcripcion"),
+        [una] => Ok(una.clone()),
+        _ => Err("sesion-ambigua"),
+    }
+}
+
+/// Lo que hace falta para medir una sesion al parar una tarea.
+pub struct Medida<'a> {
+    /// Carpeta de configuracion de Claude Code; `None` si no se sabe.
+    pub config: Option<&'a Path>,
+    /// Id de la sesion (sin validar).
+    pub sesion: &'a str,
+    /// Cuerpo de la tarea (sus `## Transiciones`).
+    pub cuerpo: &'a Cuerpo,
+    /// Rama de la tarea.
+    pub rama: Option<&'a str>,
+    /// Raiz del repo (el worktree principal).
+    pub raiz: &'a Path,
+    /// Instante de la pausa, en milisegundos UTC.
+    pub hasta_ms: i64,
+}
+
+/// Lo gastado por la sesion con la tarea en curso, acumulado; si no se
+/// puede medir, el motivo (`sesion-invalida`, `sin-ventana`, `sin-rama`,
+/// `sin-config`, `sin-transcripcion`, `sesion-ambigua`, `ilegible`,
+/// `sin-uso`).
+pub fn medir(m: &Medida<'_>) -> Result<Uso, &'static str> {
+    if !sesion_valida(m.sesion) {
+        return Err("sesion-invalida");
+    }
+    let ventanas = ventanas_en_curso(m.cuerpo, m.hasta_ms);
+    if ventanas.is_empty() {
+        return Err("sin-ventana");
+    }
+    let rama = m.rama.filter(|r| !r.is_empty()).ok_or("sin-rama")?;
+    let config = m.config.ok_or("sin-config")?;
+    let ruta = ruta_de_sesion(config, m.sesion)?;
+    let bytes = std::fs::read(ruta).map_err(|_| "ilegible")?;
+    let filtro = Filtro::nuevo(&ventanas, rama, m.raiz);
+    sumar_uso(&String::from_utf8_lossy(&bytes), |l| filtro.incluye(l))
+        .filter(|u| u.total() > 0)
+        .ok_or("sin-uso")
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    /// Una linea de asistente sintetica.
+    fn linea(id: &str, ts: &str, rama: &str, cwd: &str, uso: [u64; 4]) -> String {
+        let [e, cw, cr, s] = uso;
+        let id = if id.is_empty() {
+            String::new()
+        } else {
+            format!("\"id\":\"{id}\",")
+        };
+        format!(
+            "{{\"type\":\"assistant\",\"timestamp\":\"{ts}\",\"gitBranch\":\"{rama}\",\"cwd\":\"{cwd}\",\"message\":{{{id}\"usage\":{{\"input_tokens\":{e},\"cache_creation_input_tokens\":{cw},\"cache_read_input_tokens\":{cr},\"output_tokens\":{s}}}}}}}\n"
+        )
+    }
+
+    fn cuerpo(filas: &[(&str, &str)]) -> Cuerpo {
+        let mut t = String::from(
+            "## Transiciones\n\n| fecha | fase | modo | decidido_por | version |\n|---|---|---|---|---|\n",
+        );
+        for (fecha, fase) in filas {
+            t.push_str(&format!("| {fecha} | {fase} | manual | agente | 0.1 |\n"));
+        }
+        Cuerpo::leer(&t)
+    }
+
+    fn ms(iso: &str) -> i64 {
+        crate::fecha::ms_de_iso(iso).unwrap_or_default()
+    }
+
+    /// `ventanasEnCurso`: de cada `start` a la `review` siguiente; un
+    /// segundo `start` sin `review` no abre otra; una fila de solo dia no
+    /// abre; la ultima abierta llega hasta la pausa.
+    #[test]
+    fn ventanas_de_start_a_review() {
+        let c = cuerpo(&[
+            ("2026-11-01", "start"),
+            ("2026-11-02T10:00:00Z", "plan"),
+            ("2026-11-02T11:00:00Z", "start"),
+            ("2026-11-02T11:30:00Z", "start"),
+            ("2026-11-02T12:00:00Z", "review"),
+            ("2026-11-02T12:10:00Z", "pausa"),
+            ("2026-11-02T13:00:00Z", "start"),
+        ]);
+        let hasta = ms("2026-11-02T14:00:00Z");
+        assert_eq!(
+            ventanas_en_curso(&c, hasta),
+            [
+                (ms("2026-11-02T11:00:00Z"), ms("2026-11-02T12:00:00Z")),
+                (ms("2026-11-02T13:00:00Z"), hasta),
+            ]
+        );
+        // En diseno (sin start), ninguna; abierta y la pausa en el mismo
+        // instante, tampoco.
+        assert!(ventanas_en_curso(&cuerpo(&[("2026-11-02T10:00:00Z", "plan")]), hasta).is_empty());
+        let c = cuerpo(&[("2026-11-02T13:00:00Z", "start")]);
+        assert!(ventanas_en_curso(&c, ms("2026-11-02T13:00:00Z")).is_empty());
+    }
+
+    /// C1: fuera de la ventana, de otra rama o de otro `cwd` no cuenta; sin
+    /// `gitBranch` ni `cwd`, si; el mismo `message.id` cuenta una vez con
+    /// su ultima aparicion; una sin id, tal cual; lo que no es JSON, las de
+    /// usuario y la ultima linea a medio escribir, no.
+    #[test]
+    fn filtro_de_lineas_como_la_016() -> Result<(), Box<dyn std::error::Error>> {
+        let raiz = std::env::temp_dir();
+        let dentro = raiz.to_string_lossy().replace('\\', "/");
+        let fuera = "/otro/repo";
+        let ventanas = [(ms("2026-11-02T11:00:00Z"), ms("2026-11-02T12:00:00Z"))];
+        let rama = "feature/task-001-uno";
+        let en = "2026-11-02T11:15:00.500Z";
+        let mut t = String::new();
+        t += &linea("m1", en, rama, &dentro, [1, 1, 1, 1]);
+        t += &linea("m1", en, rama, &dentro, [10, 20, 30, 40]);
+        t += &linea("", en, rama, &dentro, [1, 0, 0, 0]);
+        t += &linea("m2", "2026-11-02T10:59:59Z", rama, &dentro, [1000, 0, 0, 0]);
+        t += &linea("m3", "2026-11-02T12:00:00Z", rama, &dentro, [1000, 0, 0, 0]);
+        t += &linea("m4", en, "otra", &dentro, [1000, 0, 0, 0]);
+        t += &linea("m5", en, rama, fuera, [1000, 0, 0, 0]);
+        t += &linea("m6", en, "", "", [0, 0, 0, 100]);
+        t += "no es json\n{\"type\":\"user\",\"message\":{\"usage\":{\"input_tokens\":5}}}\n";
+        t += &format!(
+            "{{\"type\":\"assistant\",\"timestamp\":\"{en}\",\"message\":{{\"id\":\"m7\",\"usage\":{{\"input_tok"
+        );
+        let filtro = Filtro::nuevo(&ventanas, rama, &raiz);
+        let uso = sumar_uso(&t, |l| filtro.incluye(l)).ok_or("sin uso")?;
+        assert_eq!(uso.campos(), [11, 20, 30, 140]);
+        assert_eq!(uso.total(), 201);
+        // Sin filtro cuentan todas las de asistente completas.
+        assert_eq!(sumar_uso(&t, |_| true).map(|u| u.entrada), Some(4011));
+        assert_eq!(sumar_uso("x\n{\"type\":\"user\"}\n", |_| true), None);
+        Ok(())
+    }
+
+    #[test]
+    fn sesiones_validas() {
+        assert!(sesion_valida("940ae0b2-00e1-413d-8ffb-ac7dac528bb6"));
+        assert!(sesion_valida(&"a".repeat(SESION_MAX)));
+        for mala in [
+            "",
+            "../x",
+            "a b",
+            "a/b",
+            "a.jsonl",
+            &"a".repeat(SESION_MAX + 1),
+        ] {
+            assert!(!sesion_valida(mala), "{mala}");
+        }
+    }
+
+    /// La transcripcion por su id: ninguna, una o mas de una (ambigua, no
+    /// se adivina). Los fallos de [`medir`] dicen el motivo sin inventar.
+    #[test]
+    fn transcripcion_de_la_sesion_y_motivos() -> Result<(), Box<dyn std::error::Error>> {
+        let dir = std::env::temp_dir().join(format!("tc2-transcripcion-{}", std::process::id()));
+        let _ = std::fs::remove_dir_all(&dir);
+        let (a, b) = (
+            dir.join("projects").join("a"),
+            dir.join("projects").join("b"),
+        );
+        std::fs::create_dir_all(&a)?;
+        std::fs::create_dir_all(&b)?;
+        let rama = "feature/task-001-uno";
+        let c = cuerpo(&[("2026-11-02T11:00:00Z", "start")]);
+        let hasta_ms = ms("2026-11-02T12:00:00Z");
+        let m = |sesion: &'static str, rama: Option<&'static str>, config: Option<&Path>| {
+            medir(&Medida {
+                config,
+                sesion,
+                cuerpo: &c,
+                rama,
+                raiz: &dir,
+                hasta_ms,
+            })
+        };
+        assert_eq!(ruta_de_sesion(&dir, "s1"), Err("sin-transcripcion"));
+        assert_eq!(m("s1", Some(rama), Some(&dir)), Err("sin-transcripcion"));
+        let texto = linea("m1", "2026-11-02T11:30:00Z", rama, "", [1, 2, 3, 4]);
+        std::fs::write(a.join("s1.jsonl"), &texto)?;
+        assert_eq!(ruta_de_sesion(&dir, "s1"), Ok(a.join("s1.jsonl")));
+        assert_eq!(m("s1", Some(rama), Some(&dir)).map(|u| u.total()), Ok(10));
+        assert_eq!(m("s1", None, Some(&dir)), Err("sin-rama"));
+        assert_eq!(m("s1", Some(rama), None), Err("sin-config"));
+        assert_eq!(m("../s1", Some(rama), Some(&dir)), Err("sesion-invalida"));
+        std::fs::write(b.join("s1.jsonl"), &texto)?;
+        assert_eq!(m("s1", Some(rama), Some(&dir)), Err("sesion-ambigua"));
+        std::fs::write(
+            a.join("s2.jsonl"),
+            linea("m1", "2026-11-02T10:00:00Z", rama, "", [1, 2, 3, 4]),
+        )?;
+        assert_eq!(m("s2", Some(rama), Some(&dir)), Err("sin-uso"));
+        let en_diseno = medir(&Medida {
+            config: Some(&dir),
+            sesion: "s2",
+            cuerpo: &cuerpo(&[("2026-11-02T11:00:00Z", "plan")]),
+            rama: Some(rama),
+            raiz: &dir,
+            hasta_ms,
+        });
+        assert_eq!(en_diseno, Err("sin-ventana"));
+        std::fs::remove_dir_all(&dir)?;
+        Ok(())
+    }
+}
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-172b/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-172b/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-172b/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-172b/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-172b/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-172b/planificacion/plan-final.md                                    |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-172b/tarea.md                                                       | 11 +++++++++--
 7 files changed, 9 insertions(+), 2 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/ciclo.rs"
````

````
crates/tc2/tests/ciclo.rs | 148 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 1 file changed, 148 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `medido` (crates/tc2/src/ciclo/operacion.rs:590) ~ `Pedido` (crates/tc2/src/lote/mod.rs:120), `pedido` (crates/tc2/tests/lote.rs:351)
- `tokens` (crates/tc2/src/ciclo/operacion.rs:599) ~ `token` (crates/tc2/src/plataforma/app_github.rs:282), `token` (crates/tc2/src/plataforma/conexion.rs:77), `token` (crates/tc2/src/plataforma/credenciales.rs:125) y 2 mas
- `Uso` (crates/tc2/src/tarea/coste.rs:53) ~ `uso` (crates/tc2/src/alta.rs:140), `uso` (crates/tc2/src/ciclo/mod.rs:71), `uso` (crates/tc2/src/git/guardar.rs:220) y 8 mas
- `campos` (crates/tc2/src/tarea/coste.rs:66) ~ `campo` (crates/tc2/src/ciclo/operacion.rs:323), `Campo` (crates/tc2/src/config/claves.rs:140), `campos` (crates/tc2/src/hallazgos/mod.rs:245)
- `total` (crates/tc2/src/tarea/coste.rs:86) ~ `total` (crates/tc2/src/estimacion/real.rs:80)
- `Coste` (crates/tc2/src/tarea/coste.rs:94) ~ `Corte` (crates/tc2/tests/comun/http_mock.rs:24)
- `numero` (crates/tc2/src/tarea/coste.rs:163) ~ `numero` (crates/tc2/src/alta.rs:663), `numero` (crates/tc2/src/estado/pendientes.rs:89), `numero` (crates/tc2/src/seleccion/tabla.rs:156) y 2 mas
- `aplicar_a` (crates/tc2/src/tarea/coste.rs:250) ~ `aplicar` (crates/tc2/src/alta.rs:412), `aplicar` (crates/tc2/src/ciclo/liberar.rs:234), `aplicar` (crates/tc2/src/ciclo/liberar.rs:317) y 33 mas
- `tarea` (crates/tc2/src/tarea/coste.rs:324) ~ `tarea` (crates/tc2/src/ciclo/operacion.rs:84), `tarea` (crates/tc2/src/lote/mod.rs:875), `tarea` (crates/tc2/src/lote/planificar.rs:143) y 8 mas
- `coste` (crates/tc2/src/tarea/coste.rs:328) ~ `Corte` (crates/tc2/tests/comun/http_mock.rs:24)
- `sesion_valida` (crates/tc2/src/transcripcion.rs:38) ~ `version_valida` (crates/distribucion/src/lib.rs:162)
- `normalizar` (crates/tc2/src/transcripcion.rs:74) ~ `normalizar` (crates/tc2/src/confianza/cierre.rs:129), `normalizar` (crates/tc2/src/git/mod.rs:239), `normalizar` (crates/tc2/src/seleccion/mod.rs:147) y 1 mas
- `nuevo` (crates/tc2/src/transcripcion.rs:99) ~ `nueva` (crates/tc2/src/alta.rs:54), `nueva` (crates/tc2/src/alta.rs:323), `nueva` (crates/tc2/src/ciclo/liberar.rs:83) y 59 mas
- `dentro` (crates/tc2/src/transcripcion.rs:109) ~ `dentro` (crates/tc2/src/desinstalar/proyecto.rs:26)
- `campo` (crates/tc2/src/transcripcion.rs:138) ~ `campo` (crates/tc2/src/ciclo/operacion.rs:323), `Campo` (crates/tc2/src/config/claves.rs:140), `campos` (crates/tc2/src/hallazgos/mod.rs:245)
- ... y 3 mas (tope 15)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `con_coste` (crates/tc2/src/ciclo/mod.rs:528) ~ `con_coste` (crates/tc2/src/ciclo/operacion.rs:233)
- `aplicado` (crates/tc2/src/ciclo/operacion.rs:240) ~ `Aplicado` (crates/tc2/src/tarea/coste.rs:105)
- `medido` (crates/tc2/src/ciclo/operacion.rs:590) ~ `Medida` (crates/tc2/src/transcripcion.rs:209)
- `campos` (crates/tc2/src/tarea/coste.rs:66) ~ `campo` (crates/tc2/src/transcripcion.rs:138)
- `Coste` (crates/tc2/src/tarea/coste.rs:94) ~ `coste` (crates/tc2/src/tarea/coste.rs:328)
- `Coste` (crates/tc2/src/tarea/coste.rs:94) ~ `costes` (crates/tc2/src/tarea/coste.rs:136)
- `Anotada` (crates/tc2/src/tarea/coste.rs:174) ~ `anotada` (crates/tc2/src/tarea/coste.rs:191)
- `coste` (crates/tc2/src/tarea/coste.rs:328) ~ `costes` (crates/tc2/src/tarea/coste.rs:136)

