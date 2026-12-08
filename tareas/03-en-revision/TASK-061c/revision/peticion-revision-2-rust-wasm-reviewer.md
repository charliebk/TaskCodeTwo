# Peticion de revision — TASK-061c (ronda 2)

- Tarea: TASK-061c — orden tc2 espejo (parte c de TASK-061)
- Rama revisada: feature/task-061-f8-4-espejo-opcional-en-issues-de-github
- Rama base: develop
- Commit revisado (HEAD): 172cdb1f230e9410c8e5f9e2e45b2ff4d49645e9
- Fecha: 2026-12-08
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-061c (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 8ebdcd4ead8eee123fd6034423aa267236046026 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (5 hallazgo(s)))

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

- tareas/03-en-revision/TASK-061c/tarea.md
- tareas/03-en-revision/TASK-061c/planificacion/
- crates/tc2/src/espejo.rs
- crates/tc2/src/i18n/catalogo/tablero.rs
- crates/tc2/tests/tablero.rs
- docs/adr/F1-13-adaptador-de-plataforma.md

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 1 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/espejo.rs (`escribir`, tras `tablero::tablero_en`) | informe-revision-1-rust-wasm-reviewer.md |

## Commits a revisar (git log 8ebdcd4ead8eee123fd6034423aa267236046026..HEAD)

````
172cdb1f chore(TASK-061c): informes de la ronda 1 y autorrevision de la ronda 2
3f5f54e4 fix(TASK-061c): espejo no escribe sin traer la rama de estado
42913e84 chore(TASK-061c): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 8ebdcd4ead8eee123fd6034423aa267236046026..HEAD)

````diff
diff --git a/crates/tc2/src/espejo.rs b/crates/tc2/src/espejo.rs
index 13d1292e..3494a4e2 100644
--- a/crates/tc2/src/espejo.rs
+++ b/crates/tc2/src/espejo.rs
@@ -14,10 +14,14 @@
 //! reescribe. Va en el idioma de quien la lanza (decision de la persona en el
 //! plan); el issue se busca por la marca, no por el titulo. Si no se pueden
 //! leer los PR, falla sin escribir: el cuerpo no alterna entre con y sin
-//! columna de PR.
+//! columna de PR. Si no se pudo traer la rama de estado (sin red, `origin`
+//! que no responde), tambien: `espejo rechazada motivo=sin-frescura` con
+//! `remoto=` y `sincronizado=`, sin hablar con la plataforma, para no pisar
+//! con un tablero viejo el que otra persona ya publico (ronda 1 de TASK-061c,
+//! decision de la persona).
 //!
 //! Linea: `espejo <resultado> issue=N [actualizado=si] [duplicados=M]
-//! commit=<12>`; la frescura de la lectura, como aviso en stderr.
+//! commit=<12>`.
 
 use crate::Salida;
 use crate::contrato::{Informe, Resultado};
@@ -37,21 +41,44 @@ pub fn orden(args: &[String], json: bool, idioma: Idioma, e: &Entorno<'_>) -> Sa
             .diagnostico(&txt::USO_ESPEJO)
             .salida_en(json, idioma);
     }
-    let (i, aviso) = match escribir(e, idioma) {
-        Ok(par) => par,
-        Err(i) => (i, None),
-    };
-    let mut s = i.salida_en(json, idioma);
-    if let Some(m) = aviso {
-        s.stderr.push_str(&tablero::lineas(&[m], idioma));
+    match escribir(e, idioma) {
+        Ok(i) | Err(Fallo::Informe(i)) => i.salida_en(json, idioma),
+        Err(Fallo::SinFrescura(i, aviso)) => {
+            let mut s = i.salida_en(json, idioma);
+            s.stderr
+                .push_str(&tablero::lineas(std::slice::from_ref(&aviso), idioma));
+            s
+        }
     }
-    s
 }
 
-/// Lee, compone y escribe: el informe y el aviso de frescura, si lo hay.
-fn escribir(e: &Entorno<'_>, idioma: Idioma) -> Result<(Informe, Option<Mensaje>), Informe> {
+/// Por que no se escribe.
+enum Fallo {
+    /// El informe del fallo.
+    Informe(Informe),
+    /// La rama de estado no se pudo traer: el informe y el aviso de
+    /// frescura para stderr.
+    SinFrescura(Informe, Mensaje),
+}
+
+impl From<Informe> for Fallo {
+    fn from(i: Informe) -> Self {
+        Self::Informe(i)
+    }
+}
+
+/// Lee, compone y escribe.
+fn escribir(e: &Entorno<'_>, idioma: Idioma) -> Result<Informe, Fallo> {
     // El estado primero: sin rama de estado no se habla con nadie.
     let l = tablero::tablero_en(e.git, e.dir, NOMBRE, false)?;
+    // Sin el estado recien traido no se escribe (ni se habla con la
+    // plataforma): el issue quedaria por detras del que ya publico otro.
+    if let Some(aviso) = l.frescura.aviso(l.ahora) {
+        let i = Informe::nuevo(NOMBRE, Resultado::Rechazada)
+            .con("motivo", "sin-frescura")
+            .diagnostico(&txt::ESPEJO_SIN_FRESCURA);
+        return Err(Fallo::SinFrescura(l.frescura.anotar(i), aviso));
+    }
     let c = (e.conectar)(&l.personas).map_err(|c| match c {
         Consulta::NoConfigurada => Informe::nuevo(NOMBRE, Resultado::Rechazada)
             .con("motivo", "plataforma")
@@ -60,7 +87,7 @@ fn escribir(e: &Entorno<'_>, idioma: Idioma) -> Result<(Informe, Option<Mensaje>
     })?;
     // Solo la persona: el agente no escribe en la plataforma en su nombre.
     if c.rol != Rol::Persona {
-        return Err(sin_persona());
+        return Err(sin_persona().into());
     }
     let prs = c
         .plataforma
@@ -72,12 +99,11 @@ fn escribir(e: &Entorno<'_>, idioma: Idioma) -> Result<(Informe, Option<Mensaje>
         .plataforma
         .espejo_tablero(&titulo, &cuerpo)
         .renombrado(NOMBRE);
-    let i = if i.resultado.es_exito() {
+    Ok(if i.resultado.es_exito() {
         i.con("commit", l.tablero.commit.clone())
     } else {
         i
-    };
-    Ok((i, l.frescura.aviso(l.ahora)))
+    })
 }
 
 fn sin_persona() -> Informe {
diff --git a/crates/tc2/src/i18n/catalogo/tablero.rs b/crates/tc2/src/i18n/catalogo/tablero.rs
index 7b8bfd4a..df12da14 100644
--- a/crates/tc2/src/i18n/catalogo/tablero.rs
+++ b/crates/tc2/src/i18n/catalogo/tablero.rs
@@ -21,6 +21,10 @@ crate::i18n::textos! {
         es: "espejo necesita la plataforma de origin: configura la clave plataforma",
         en: "espejo needs the platform of origin: set the plataforma key",
     }
+    ESPEJO_SIN_FRESCURA {
+        es: "espejo no escribe sin traer antes la rama de estado: el issue podria quedar con un tablero mas viejo que el que ya tiene; reintentalo cuando origin responda",
+        en: "espejo does not write without fetching the state branch first: the issue could end up with an older board than the one it has; try again when origin responds",
+    }
     TITULO_ESPEJO {
         es: "Tablero de TaskCode",
         en: "TaskCode board",
diff --git a/docs/adr/F1-13-adaptador-de-plataforma.md b/docs/adr/F1-13-adaptador-de-plataforma.md
index 4d5b7da1..f3d78fb6 100644
--- a/docs/adr/F1-13-adaptador-de-plataforma.md
+++ b/docs/adr/F1-13-adaptador-de-plataforma.md
@@ -647,6 +647,9 @@ del 2026-12-08 en el plan de TASK-061.
   Va en el idioma de quien la lanza, como el título (decisión de la persona
   en el plan): con dos idiomas el issue se reescribe sin cambio de estado,
   sin duplicarse (se busca por la marca). La línea:
-  `espejo <resultado> issue=N [actualizado=si] [duplicados=M] commit=<12>`;
-  la frescura, aviso en stderr. No escribe en la rama de estado ni en
-  `tareas/`.
+  `espejo <resultado> issue=N [actualizado=si] [duplicados=M] commit=<12>`.
+  Si no pudo traer la rama de estado (sin red, `origin` que no responde),
+  `espejo rechazada motivo=sin-frescura remoto=... sincronizado=...` con el
+  aviso de frescura en stderr, sin hablar con la plataforma: no pisa con un
+  tablero viejo el que otra persona ya publicó (ronda 1 de la revisión,
+  decisión de la persona). No escribe en la rama de estado ni en `tareas/`.
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 8ebdcd4ead8eee123fd6034423aa267236046026..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-061c/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-061c/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-061c/revision/informe-revision-1-code-quality-reviewer.md         |  50 ++++++++++++
 tareas/03-en-revision/TASK-061c/revision/informe-revision-1-rust-wasm-reviewer.md            |  63 +++++++++++++++
 tareas/03-en-revision/TASK-061c/revision/peticion-revision-1-code-quality-reviewer.md        | 109 ++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-061c/revision/peticion-revision-1-rust-wasm-reviewer.md           | 426 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-061c/tarea.md                                    |  13 ++-
 7 files changed, 658 insertions(+), 3 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff 8ebdcd4ead8eee123fd6034423aa267236046026..HEAD -- ":(literal)crates/tc2/tests/tablero.rs"
````

````
crates/tc2/tests/tablero.rs | 71 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 1 file changed, 71 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Fallo` (crates/tc2/src/espejo.rs:56) ~ `fallo` (.github/scripts/comprobar-repo.sh:20), `fallo` (crates/tc2/src/auto/mod.rs:144), `Fallo` (crates/tc2/src/descarga.rs:97) y 6 mas
- `from` (crates/tc2/src/espejo.rs:65) ~ `from` (crates/tc2/src/contrato.rs:266), `from` (crates/tc2/src/i18n/mod.rs:175), `from` (crates/tc2/src/plataforma/errores.rs:92) y 3 mas
- `escribir` (crates/tc2/src/espejo.rs:71) ~ `escribir` (crates/tc2/src/ciclo/operacion.rs:140), `escribir` (crates/tc2/src/estado/dueno.rs:81), `escribir` (crates/tc2/src/inventario.rs:961) y 7 mas

