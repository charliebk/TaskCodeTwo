# Peticion de revision — TASK-061c (ronda 1)

- Tarea: TASK-061c — orden tc2 espejo (parte c de TASK-061)
- Rama revisada: feature/task-061-f8-4-espejo-opcional-en-issues-de-github
- Rama base: develop
- Commit revisado (HEAD): 8ebdcd4ead8eee123fd6034423aa267236046026
- Fecha: 2026-12-08
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-061c (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-061c/tarea.md
- tareas/03-en-revision/TASK-061c/planificacion/
- crates/tc2/src/espejo.rs
- crates/tc2/src/i18n/catalogo/tablero.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/tablero.rs
- crates/tc2/tests/comun/adaptadores.rs
- crates/tc2/tests/plataforma.rs
- crates/tc2/tests/plataforma_gitlab.rs
- crates/tc2/tests/tablero.rs

## Commits a revisar (git log develop..HEAD)

````
8ebdcd4e chore(TASK-061c): criterios y autorrevision
3aeb8f56 feat(TASK-061c): orden tc2 espejo con el tablero en un issue
f1bf2e8c chore(TASK-061c): tarea en curso
2360e7a6 merge(TASK-061c): develop en feature/task-061-f8-4-espejo-opcional-en-issues-de-github para seguir con la parte
````

## Diff de tu dominio (8 fichero(s) de 9; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/espejo.rs b/crates/tc2/src/espejo.rs
new file mode 100644
index 00000000..13d1292e
--- /dev/null
+++ b/crates/tc2/src/espejo.rs
@@ -0,0 +1,87 @@
+//! `tc2 espejo [--json]` (F8-4, TASK-061c): copia el texto de `board` en un
+//! unico issue de la plataforma, «Tablero de TaskCode», para quien sigue el
+//! proyecto desde la web.
+//!
+//! Es opcional y la lanza una persona desde su terminal, con su token
+//! (`TC2_TOKEN_PERSONA`): sin clave de configuracion ni hooks. Lee el estado
+//! como `board` (trae antes la rama de estado) y escribe solo en la
+//! plataforma, con [`crate::plataforma::Plataforma::espejo_tablero`]: no toca
+//! la rama de estado ni `tareas/`, y lo leido del issue no vuelve al estado
+//! (una edicion hecha en la web se sobrescribe).
+//!
+//! El cuerpo sale de [`tablero::cuerpo_espejo`], sin hora ni marcas de
+//! inactividad: el mismo estado da los mismos bytes y el issue no se
+//! reescribe. Va en el idioma de quien la lanza (decision de la persona en el
+//! plan); el issue se busca por la marca, no por el titulo. Si no se pueden
+//! leer los PR, falla sin escribir: el cuerpo no alterna entre con y sin
+//! columna de PR.
+//!
+//! Linea: `espejo <resultado> issue=N [actualizado=si] [duplicados=M]
+//! commit=<12>`; la frescura de la lectura, como aviso en stderr.
+
+use crate::Salida;
+use crate::contrato::{Informe, Resultado};
+use crate::i18n::catalogo::tablero as txt;
+use crate::i18n::{Idioma, Mensaje};
+use crate::plataforma::Rol;
+use crate::tablero::{self, Consulta, Entorno};
+
+/// Nombre de la orden.
+pub const NOMBRE: &str = "espejo";
+
+/// `espejo [--json]` (sin `--json`, que quita `lib.rs`).
+pub fn orden(args: &[String], json: bool, idioma: Idioma, e: &Entorno<'_>) -> Salida {
+    if !args.is_empty() {
+        return Informe::nuevo(NOMBRE, Resultado::Uso)
+            .con("motivo", "argumentos")
+            .diagnostico(&txt::USO_ESPEJO)
+            .salida_en(json, idioma);
+    }
+    let (i, aviso) = match escribir(e, idioma) {
+        Ok(par) => par,
+        Err(i) => (i, None),
+    };
+    let mut s = i.salida_en(json, idioma);
+    if let Some(m) = aviso {
+        s.stderr.push_str(&tablero::lineas(&[m], idioma));
+    }
+    s
+}
+
+/// Lee, compone y escribe: el informe y el aviso de frescura, si lo hay.
+fn escribir(e: &Entorno<'_>, idioma: Idioma) -> Result<(Informe, Option<Mensaje>), Informe> {
+    // El estado primero: sin rama de estado no se habla con nadie.
+    let l = tablero::tablero_en(e.git, e.dir, NOMBRE, false)?;
+    let c = (e.conectar)(&l.personas).map_err(|c| match c {
+        Consulta::NoConfigurada => Informe::nuevo(NOMBRE, Resultado::Rechazada)
+            .con("motivo", "plataforma")
+            .diagnostico(&txt::ESPEJO_SIN_PLATAFORMA),
+        _ => sin_persona(),
+    })?;
+    // Solo la persona: el agente no escribe en la plataforma en su nombre.
+    if c.rol != Rol::Persona {
+        return Err(sin_persona());
+    }
+    let prs = c
+        .plataforma
+        .prs_abiertos(c.rol)
+        .map_err(|i| i.renombrado(NOMBRE))?;
+    let cuerpo = tablero::cuerpo_espejo(&l.tablero, &Consulta::Hecha(prs), idioma);
+    let titulo = Mensaje::nuevo(&txt::TITULO_ESPEJO).texto(idioma);
+    let i = c
+        .plataforma
+        .espejo_tablero(&titulo, &cuerpo)
+        .renombrado(NOMBRE);
+    let i = if i.resultado.es_exito() {
+        i.con("commit", l.tablero.commit.clone())
+    } else {
+        i
+    };
+    Ok((i, l.frescura.aviso(l.ahora)))
+}
+
+fn sin_persona() -> Informe {
+    Informe::nuevo(NOMBRE, Resultado::Rechazada)
+        .con("motivo", "identidad")
+        .diagnostico(&txt::ESPEJO_SIN_PERSONA)
+}
diff --git a/crates/tc2/src/i18n/catalogo/tablero.rs b/crates/tc2/src/i18n/catalogo/tablero.rs
index 81fbafb6..7b8bfd4a 100644
--- a/crates/tc2/src/i18n/catalogo/tablero.rs
+++ b/crates/tc2/src/i18n/catalogo/tablero.rs
@@ -9,6 +9,26 @@ crate::i18n::textos! {
         es: "uso: board [--sin-plataforma] [--json]",
         en: "usage: board [--sin-plataforma] [--json]",
     }
+    USO_ESPEJO {
+        es: "uso: espejo [--json]",
+        en: "usage: espejo [--json]",
+    }
+    ESPEJO_SIN_PERSONA {
+        es: "espejo escribe el issue del tablero con la identidad de una persona: lanzalo desde tu terminal con TC2_TOKEN_PERSONA",
+        en: "espejo writes the board issue with a person's identity: run it from your terminal with TC2_TOKEN_PERSONA",
+    }
+    ESPEJO_SIN_PLATAFORMA {
+        es: "espejo necesita la plataforma de origin: configura la clave plataforma",
+        en: "espejo needs the platform of origin: set the plataforma key",
+    }
+    TITULO_ESPEJO {
+        es: "Tablero de TaskCode",
+        en: "TaskCode board",
+    }
+    FUENTE_ESPEJO {
+        es: "Copia de tc2 board desde la rama de estado taskcodetwo/tareas. No lo edites aqui: tc2 espejo lo sobrescribe.",
+        en: "Copy of tc2 board from the taskcodetwo/tareas state branch. Do not edit it here: tc2 espejo overwrites it.",
+    }
     AVISO_PLATAFORMA_NO_CONFIGURADA {
         es: "aviso: no se consultaron los PR: no se reconoce la plataforma de origin; configura la clave plataforma o usa --sin-plataforma",
         en: "warning: pull requests were not read: the platform of origin is not recognised; set the plataforma key or use --sin-plataforma",
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index 825e064a..60415877 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -25,7 +25,7 @@
 //! (`hallazgos`, hallazgos con evidencia, F6-4) y [`auto`] (el orquestador
 //! del modo automatico, F4-4) y [`lote`] (`lote`, F4-7) y [`metricas`]
 //! (`metricas`, F8-1) y [`regla4d`] (pistas deterministas de la Regla 4D,
-//! F7-5). Las capas
+//! F7-5) y [`espejo`] (`espejo`, el tablero en un issue, F8-4). Las capas
 //! que vienen entran como modulos de esta biblioteca.
 
 pub mod actualizar_cli;
@@ -41,6 +41,7 @@ pub mod descarga;
 pub mod desinstalar;
 pub mod doctor;
 mod escritura;
+pub mod espejo;
 pub mod estado;
 pub mod estimacion;
 pub mod fecha;
@@ -158,7 +159,9 @@ where
         }
         siguiente::NOMBRE => siguiente::orden(&resto, json, idioma),
         roadmap::NOMBRE => roadmap::orden(&resto, json, idioma, &catalogo),
-        tablero::STATUS | tablero::BOARD => orden_tablero(orden, &resto, json, idioma),
+        tablero::STATUS | tablero::BOARD | espejo::NOMBRE => {
+            orden_tablero(orden, &resto, json, idioma)
+        }
         version::VERSION => orden_version(json, &resto, idioma),
         version::COMPATIBLE => {
             // Sin `current_exe` (no deberia pasar) se toma el del
@@ -780,7 +783,7 @@ fn orden_metricas(args: &[String], json: bool, idioma: Idioma) -> Salida {
     metricas::orden(args, json, idioma, &dir, &git::Git::nuevo())
 }
 
-/// `status` o `board` (F3-5) en la carpeta actual.
+/// `status` o `board` (F3-5), o `espejo` (F8-4), en la carpeta actual.
 fn orden_tablero(orden: &str, args: &[String], json: bool, idioma: Idioma) -> Salida {
     let dir = match tablero::carpeta_actual(orden) {
         Ok(d) => d,
@@ -793,10 +796,10 @@ fn orden_tablero(orden: &str, args: &[String], json: bool, idioma: Idioma) -> Sa
         git: &g,
         conectar: &conectar,
     };
-    if orden == tablero::STATUS {
-        tablero::orden_status(args, json, idioma, &e)
-    } else {
-        tablero::orden_board(args, json, idioma, &e)
+    match orden {
+        tablero::STATUS => tablero::orden_status(args, json, idioma, &e),
+        espejo::NOMBRE => espejo::orden(args, json, idioma, &e),
+        _ => tablero::orden_board(args, json, idioma, &e),
     }
 }
 
diff --git a/crates/tc2/src/tablero.rs b/crates/tc2/src/tablero.rs
index 928c14ff..c56c7f59 100644
--- a/crates/tc2/src/tablero.rs
+++ b/crates/tc2/src/tablero.rs
@@ -422,20 +422,20 @@ fn rellenar(t: &str, ancho: usize) -> String {
 /// Aviso: la lista de personas existe y no se pudo leer.
 const PERSONAS_ILEGIBLES: &str = "personas-ilegibles";
 
-/// Lo leido para `status` y `board`.
-struct Leido {
+/// Lo leido para `status`, `board` y `espejo`.
+pub(crate) struct Leido {
     /// El tablero, con la hora para el texto.
-    tablero: Tablero,
+    pub(crate) tablero: Tablero,
     /// Avisos de personas.
     avisos: Vec<&'static str>,
     /// La lista de personas de la base.
-    personas: Personas,
+    pub(crate) personas: Personas,
     /// La frescura de la lectura.
-    frescura: Frescura,
+    pub(crate) frescura: Frescura,
     /// Lo del propio clon, si se pidio (solo `status`).
     local: Option<Local>,
     /// Cuando se leyo, para el «hace N».
-    ahora: u64,
+    pub(crate) ahora: u64,
     /// Las tareas con worktree en este clon que ya no son de quien lo usa.
     ya_no_tuyas: Vec<(String, Quien)>,
 }
@@ -443,7 +443,7 @@ struct Leido {
 /// El tablero del estado que conoce el clon de `dir` tras traer la rama de
 /// estado (F3-5b), con los avisos de personas. Sin rama de estado,
 /// `rechazada motivo=sin-rama-de-estado`.
-fn tablero_en(g: &Git, dir: &Path, op: &str, con_local: bool) -> Result<Leido, Informe> {
+pub(crate) fn tablero_en(g: &Git, dir: &Path, op: &str, con_local: bool) -> Result<Leido, Informe> {
     let ahora = crate::fecha::ahora();
     let (vista, frescura) =
         estado::leer_fresco(g, dir, ahora).map_err(|i: Informe| i.renombrado(op))?;
@@ -751,6 +751,33 @@ pub fn board_de(
     )
 }
 
+/// El cuerpo del issue de `tc2 espejo` (F8-4, funcion pura): la marca, una
+/// linea que dice de donde sale y el texto de `board` en `idioma`, sin la
+/// hora de sincronizacion ni las marcas de inactividad (cambian sin que
+/// cambie el estado y reescribirian el issue en cada ejecucion).
+pub fn cuerpo_espejo(t: &Tablero, consulta: &Consulta, idioma: Idioma) -> String {
+    let limpio = Tablero {
+        sincronizado: None,
+        inactivas: BTreeMap::new(),
+        ..t.clone()
+    };
+    let (texto, _) = board_de(&limpio, consulta, &[], idioma);
+    // La valla, mas larga que cualquier racha de comillas de un titulo: un
+    // titulo con tres no cierra el bloque.
+    let racha = texto.split(|c| c != '`').map(str::len).max().unwrap_or(0);
+    let valla = "`".repeat(racha.max(2) + 1);
+    format!(
+        "{}
+{}
+
+{valla}text
+{texto}{valla}
+",
+        crate::plataforma::MARCA_ESPEJO,
+        Mensaje::nuevo(&txt::FUENTE_ESPEJO).texto(idioma),
+    )
+}
+
 fn informe_board(t: &Tablero, plataforma: &str, cruce: Option<&Cruce>, avisos: &[&str]) -> Informe {
     let mut i = Informe::nuevo(BOARD, Resultado::Ok)
         .con("commit", t.commit.clone())
@@ -1363,4 +1390,61 @@ mod tests {
             format!("nothing in progress or ready to start · commit {COMMIT}")
         );
     }
+
+    /// F8-4, C3 de TASK-061c: el cuerpo del espejo es el mismo con y sin
+    /// hora de sincronizacion y marcas de inactividad, lleva la marca y el
+    /// texto de `board` en un bloque, va en el idioma pedido y un titulo con
+    /// tres comillas no cierra el bloque.
+    #[test]
+    fn cuerpo_espejo_no_depende_de_la_hora() {
+        let limpio = de_prueba();
+        let mut sucio = de_prueba();
+        sucio.sincronizado = Some("2026-12-08T10:00:00Z".to_owned());
+        sucio.inactivas.insert("TASK-002".to_owned(), 9);
+        let hecha = Consulta::Hecha(Vec::new());
+        let es = cuerpo_espejo(&limpio, &hecha, Idioma::Es);
+        assert_eq!(cuerpo_espejo(&sucio, &hecha, Idioma::Es), es);
+        let marca = crate::plataforma::MARCA_ESPEJO;
+        assert!(
+            es.starts_with(&format!(
+                "{marca}
+"
+            )),
+            "{es}"
+        );
+        let texto = board_de(&limpio, &hecha, &[], Idioma::Es).0;
+        assert!(
+            es.ends_with(&format!(
+                "
+```text
+{texto}```
+"
+            )),
+            "{es}"
+        );
+        let en = cuerpo_espejo(&limpio, &hecha, Idioma::En);
+        assert!(
+            en.contains(
+                "
+```text
+Board · commit "
+            ),
+            "{en}"
+        );
+        let mut comillas = de_prueba();
+        comillas.listas[0].titulo = "a ```` b".to_owned();
+        let c = cuerpo_espejo(&comillas, &hecha, Idioma::Es);
+        assert!(
+            c.contains(
+                "
+`````text
+"
+            ) && c.ends_with(
+                "
+`````
+"
+            ),
+            "{c}"
+        );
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
tareas/{01-en-diseno => 02-en-curso}/TASK-061c/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-061c/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-061c/tarea.md                                    | 15 +++++++++++----
 3 files changed, 11 insertions(+), 4 deletions(-)
````

## Tests del diff (4 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/comun/adaptadores.rs" ":(literal)crates/tc2/tests/plataforma.rs" ":(literal)crates/tc2/tests/plataforma_gitlab.rs" ":(literal)crates/tc2/tests/tablero.rs"
````

````
crates/tc2/tests/comun/adaptadores.rs |  34 ++++++++++++++++++++
 crates/tc2/tests/plataforma.rs        |  34 +-------------------
 crates/tc2/tests/plataforma_gitlab.rs |   9 +-----
 crates/tc2/tests/tablero.rs           | 270 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 306 insertions(+), 41 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `orden` (crates/tc2/src/espejo.rs:33) ~ `orden` (crates/tc2/src/actualizar_cli.rs:85), `orden` (crates/tc2/src/auto/mod.rs:73), `orden` (crates/tc2/src/confianza/mod.rs:294) y 22 mas
- `escribir` (crates/tc2/src/espejo.rs:52) ~ `escribir` (crates/tc2/src/ciclo/operacion.rs:140), `escribir` (crates/tc2/src/estado/dueno.rs:81), `escribir` (crates/tc2/src/inventario.rs:961) y 7 mas
- `sin_persona` (crates/tc2/src/espejo.rs:83) ~ `sin_persona` (crates/tc2/src/plan/mod.rs:304)
- `Leido` (crates/tc2/src/tablero.rs:426) ~ `leido` (crates/tc2/src/estimacion/historico.rs:147), `Leida` (crates/tc2/src/inventario.rs:434), `leido` (crates/tc2/src/verificacion/informe.rs:195)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `sin_persona` (crates/tc2/src/espejo.rs:83) ~ `uso` (crates/tc2/src/verificacion/ejecutar.rs:91): 100 %

