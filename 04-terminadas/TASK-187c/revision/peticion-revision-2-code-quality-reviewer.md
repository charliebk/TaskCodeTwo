# Peticion de revision — TASK-187c (ronda 2)

- Tarea: TASK-187c — marcador y escritura hasta `fijar` (55 min; criterio 10, y 2 y 3 hasta `fijar`) (parte c de TASK-187)
- Rama revisada: feature/task-187-transaccion-vuelta-atras-y-reanudacion-d
- Rama base: develop
- Commit revisado (HEAD): d4911ddeda36818c52ea629d89584d26605b2b43
- Fecha: 2026-12-12
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-187c (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 248d71f1960479f889d8a13dcf3c37e7cfd1f139 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (7 hallazgo(s)))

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

- tareas/03-en-revision/TASK-187c/tarea.md
- tareas/03-en-revision/TASK-187c/planificacion/
- crates/tc2/src/escritura.rs
- crates/tc2/src/git/rama.rs
- crates/tc2/src/i18n/catalogo/actualizar.rs
- crates/tc2/src/migrar.rs
- crates/tc2/src/migrar/aplicar.rs
- crates/tc2/src/migrar/marcador.rs
- crates/tc2/tests/actualizar_proyecto.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 3 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/migrar/aplicar.rs:96 | informe-revision-1-code-quality-reviewer.md |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/migrar/aplicar.rs:105 | informe-revision-1-code-quality-reviewer.md |

## Commits a revisar (git log 248d71f1960479f889d8a13dcf3c37e7cfd1f139..HEAD)

````
d4911dde chore(TASK-187c): autorrevision ronda 2
8afd9c94 chore(TASK-187c): ronda 1 corregida
4bb54eae fix(TASK-187c): IMP-1, IMP-2 y MEN-1..3 de la ronda 1
9a93791e chore(TASK-187c): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 248d71f1960479f889d8a13dcf3c37e7cfd1f139..HEAD)

````diff
diff --git a/crates/tc2/src/escritura.rs b/crates/tc2/src/escritura.rs
index 1ffa0893..91c88e52 100644
--- a/crates/tc2/src/escritura.rs
+++ b/crates/tc2/src/escritura.rs
@@ -35,6 +35,14 @@ pub(crate) fn atomica(ruta: &Path, contenido: &[u8]) -> io::Result<()> {
     atomica_con(ruta, contenido, &ESPERAS_RENAME)
 }
 
+/// Borra la carpeta `ruta` con todo lo que tenga; si no existe, nada.
+pub(crate) fn borrar_carpeta(ruta: &Path) -> io::Result<()> {
+    match std::fs::remove_dir_all(ruta) {
+        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
+        _ => Ok(()),
+    }
+}
+
 fn atomica_con(ruta: &Path, contenido: &[u8], esperas: &[Duration]) -> io::Result<()> {
     let destino = match std::fs::symlink_metadata(ruta) {
         Ok(m) if m.file_type().is_symlink() => std::fs::canonicalize(ruta)?,
diff --git a/crates/tc2/src/git/rama.rs b/crates/tc2/src/git/rama.rs
index 80d53fd6..32b1a817 100644
--- a/crates/tc2/src/git/rama.rs
+++ b/crates/tc2/src/git/rama.rs
@@ -250,11 +250,12 @@ fn leer_exclude(git: &Git, principal: &Path, op: &str) -> Paso<(PathBuf, String)
     match std::fs::read_to_string(&fichero) {
         Ok(t) => Ok((fichero, t)),
         Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok((fichero, String::new())),
-        Err(e) => Err(error_de_exclude(op, &fichero, &e)),
+        Err(e) => Err(informe_de_fichero(op, &fichero, &e)),
     }
 }
 
-fn error_de_exclude(op: &str, fichero: &Path, e: &std::io::Error) -> Informe {
+/// El error de sistema `e` sobre `fichero` como informe de error de `op`.
+pub(crate) fn informe_de_fichero(op: &str, fichero: &Path, e: &std::io::Error) -> Informe {
     Informe::nuevo(op, Resultado::Error).diagnostico(error_de_fichero(fichero, e))
 }
 
@@ -286,7 +287,7 @@ pub(crate) fn quitar_exclusion(git: &Git, principal: &Path, op: &str, linea: &st
         return Ok(());
     }
     crate::escritura::atomica(&fichero, nuevo.as_bytes())
-        .map_err(|e| error_de_exclude(op, &fichero, &e))
+        .map_err(|e| informe_de_fichero(op, &fichero, &e))
 }
 
 /// Borra la rama propia `rama` si sigue en `sha` (CAS de
@@ -308,7 +309,7 @@ pub(crate) fn borrar_propia(
 /// Anade `linea` a `info/exclude` del repo comun si no esta (no versionado).
 pub(crate) fn excluir(git: &Git, principal: &Path, op: &str, linea: &str) -> Paso<()> {
     let (fichero, actual) = leer_exclude(git, principal, op)?;
-    let error = |e: std::io::Error| error_de_exclude(op, &fichero, &e);
+    let error = |e: std::io::Error| informe_de_fichero(op, &fichero, &e);
     if tiene_linea(&actual, linea) {
         return Ok(());
     }
diff --git a/crates/tc2/src/i18n/catalogo/actualizar.rs b/crates/tc2/src/i18n/catalogo/actualizar.rs
index e491dabc..55bc27cf 100644
--- a/crates/tc2/src/i18n/catalogo/actualizar.rs
+++ b/crates/tc2/src/i18n/catalogo/actualizar.rs
@@ -135,12 +135,24 @@ crate::i18n::textos! {
         en: "the migration is applied from the main folder of the repo, not from a linked worktree",
     }
     MIGRACION_A_MEDIAS {
-        es: "hay una migracion a medias (el marcador {ruta}): no se ha tocado nada. Su vuelta atras se paro: borra a mano las ramas que nombra el marcador, si siguen en esos SHA, y despues su carpeta",
-        en: "there is a half-done migration (the marker {ruta}): nothing was touched. Its rollback stopped: delete by hand the branches the marker names, if they are still at those SHAs, and then its folder",
+        es: "hay una migracion a medias: se corto o su vuelta atras se paro. No se ha tocado nada. {deshacer}",
+        en: "there is a half-done migration: it was cut off or its rollback stopped. Nothing was touched. {deshacer}",
     }
     MARCADOR_INVALIDO {
-        es: "el marcador {ruta} no se entiende ({error}): no se ha tocado nada",
-        en: "the marker {ruta} cannot be understood ({error}): nothing was touched",
+        es: "el marcador {ruta} no se entiende ({error}): no se ha tocado nada. {deshacer}",
+        en: "the marker {ruta} cannot be understood ({error}): nothing was touched. {deshacer}",
+    }
+    DESHACER_A_MANO {
+        es: "Para deshacerla a mano: borra las ramas {formato2} y {estado} si siguen en los SHA de \"formato2\" y \"estado\" del marcador {ruta} (git update-ref -d refs/heads/<rama> <sha>), quita la linea /tareas/ de .git/info/exclude si \"exclude_tareas\" es true, y borra .git/subtree-cache y la carpeta del marcador; despues repite --simular",
+        en: "To undo it by hand: delete the branches {formato2} and {estado} if they are still at the \"formato2\" and \"estado\" SHAs of the marker {ruta} (git update-ref -d refs/heads/<branch> <sha>), remove the /tareas/ line from .git/info/exclude if \"exclude_tareas\" is true, and delete .git/subtree-cache and the marker folder; then run --simular again",
+    }
+    VUELTA_PARADA {
+        es: "la vuelta atras se paro en el paso {paso}: {parada}. {deshacer}",
+        en: "the rollback stopped at the step {paso}: {parada}. {deshacer}",
+    }
+    TRAS_EL_FALLO {
+        es: "{fallo}; despues, {resto}",
+        en: "{fallo}; then {resto}",
     }
     CONFIG_A_DECLARAR {
         es: "falta la config de la 2.0: simula y aplica con --config <ruta>",
diff --git a/crates/tc2/src/migrar.rs b/crates/tc2/src/migrar.rs
index 91ffba1e..5a57629b 100644
--- a/crates/tc2/src/migrar.rs
+++ b/crates/tc2/src/migrar.rs
@@ -750,8 +750,10 @@ fn preparar_aplicacion(g: &Git, dir: &Path) -> Result<Aplicacion, Informe> {
         return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
             .con("motivo", "migracion-a-medias")
             .diagnostico(
-                crate::i18n::Mensaje::nuevo(&txt::MIGRACION_A_MEDIAS)
-                    .con("ruta", marcador::ruta(&comun).display().to_string()),
+                crate::i18n::Mensaje::nuevo(&txt::MIGRACION_A_MEDIAS).con_mensaje(
+                    "deshacer",
+                    aplicar::a_mano(&marcador::ruta(&comun).display().to_string()),
+                ),
             ));
     }
     Ok(Aplicacion {
diff --git a/crates/tc2/src/migrar/aplicar.rs b/crates/tc2/src/migrar/aplicar.rs
index 5bc7f7d9..85658542 100644
--- a/crates/tc2/src/migrar/aplicar.rs
+++ b/crates/tc2/src/migrar/aplicar.rs
@@ -100,14 +100,55 @@ pub(super) fn ejecutar(
     let hecho = hasta_fijar(g, principal, comun, plan, base, config_2, &mut m);
     match (hecho, vuelta_atras(g, principal, comun, &m)) {
         (Ok(()), Ok(())) => Ok(()),
-        (Ok(()), Err((paso, i))) => Err(parada(i, paso)),
         (Err(i), Ok(())) => Err(i.con("vuelta-atras", "hecha")),
-        (Err(i), Err((paso, _))) => Err(parada(i, paso)),
+        (fallo, Err((paso, v))) => Err(parada(fallo.err(), paso, v, comun)),
     }
 }
 
-fn parada(i: Informe, paso: &str) -> Informe {
-    i.con("vuelta-atras", "parada").con("paso", paso)
+/// La vuelta atras se paro en `paso` con `v`, tras el fallo `fallo` (o tras
+/// el ensayo, sin fallo): el informe del fallo, o el de `v`, con
+/// `vuelta-atras=parada`, el paso, la causa de la parada (su `motivo` o el
+/// subcomando de git) y la ruta del marcador que queda; el diagnostico dice
+/// los dos errores y que deshacer a mano (IMP-2 y MEN-1 de la ronda 1).
+fn parada(fallo: Option<Informe>, paso: &str, v: Informe, comun: &Path) -> Informe {
+    let ruta = marcador::ruta(comun).display().to_string();
+    let causa = v
+        .valor("motivo")
+        .or_else(|| v.valor("git"))
+        .map(str::to_owned);
+    let mut diag = Mensaje::nuevo(&txt::VUELTA_PARADA)
+        .con("paso", paso)
+        .con_mensaje("deshacer", a_mano(&ruta));
+    diag = match &v.diagnostico {
+        Some(d) => diag.con_mensaje("parada", d.clone()),
+        None => diag.con("parada", v.linea()),
+    };
+    let (i, diag) = match fallo {
+        Some(i) => {
+            let d = match &i.diagnostico {
+                Some(d) => Mensaje::nuevo(&txt::TRAS_EL_FALLO)
+                    .con_mensaje("fallo", d.clone())
+                    .con_mensaje("resto", diag),
+                None => diag,
+            };
+            (i, d)
+        }
+        None => (v, diag),
+    };
+    let i = i.con("vuelta-atras", "parada").con("paso", paso);
+    let i = match causa {
+        Some(c) => i.con("causa", c),
+        None => i,
+    };
+    i.con("marcador", ruta).diagnostico(diag)
+}
+
+/// Que deshacer a mano con el marcador `ruta` delante.
+pub(super) fn a_mano(ruta: &str) -> Mensaje {
+    Mensaje::nuevo(&txt::DESHACER_A_MANO)
+        .con("ruta", ruta)
+        .con("formato2", RamaPropia::Formato2.nombre())
+        .con("estado", RamaPropia::Estado.nombre())
 }
 
 /// Del marcador a `fijar`. La segunda escritura va antes de `fijar` (decision
@@ -124,9 +165,12 @@ fn hasta_fijar(
     m: &mut Marcador,
 ) -> Result<(), Informe> {
     m.escribir(comun)?;
+    // El fallo de `construir`, si lo hubo, antes que el de la cache (MEN-2
+    // de rust-wasm en la ronda 1).
     let h = historia::construir(g, principal, base, plan, config_2);
-    borrar_cache_subtree(comun)?;
+    let cache = borrar_cache_subtree(comun);
     let h = h?;
+    cache?;
     m.formato2 = Some(h.rama_formato2.clone());
     m.estado = Some(h.formato2.clone());
     m.escribir(comun)?;
@@ -136,13 +180,7 @@ fn hasta_fijar(
 /// `<comun>/subtree-cache`, la cache que deja `git subtree split`.
 fn borrar_cache_subtree(comun: &Path) -> Result<(), Informe> {
     let c = comun.join("subtree-cache");
-    match std::fs::remove_dir_all(&c) {
-        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
-            Err(Informe::nuevo(NOMBRE, Resultado::Error)
-                .diagnostico(git::rama::error_de_fichero(&c, &e)))
-        }
-        _ => Ok(()),
-    }
+    crate::escritura::borrar_carpeta(&c).map_err(|e| git::rama::informe_de_fichero(NOMBRE, &c, &e))
 }
 
 /// Deshace lo que dice `m`, en orden: las ramas (solo por CAS con los SHA
@@ -187,7 +225,9 @@ pub(super) fn vuelta_atras(
             Some(_) => git::rama::borrar_propia(g, principal, rama, sha).map_err(|msg| {
                 (
                     "ramas",
-                    Informe::nuevo(NOMBRE, Resultado::Error).diagnostico(msg),
+                    Informe::nuevo(NOMBRE, Resultado::Error)
+                        .con("git", "update-ref")
+                        .diagnostico(msg),
                 )
             })?,
         }
@@ -304,6 +344,46 @@ mod tests {
         assert_eq!(marcador::leer(&comun).unwrap(), Some(m));
     }
 
+    /// IMP-2 y MEN-1 de la ronda 1: con un fallo y la vuelta atras parada,
+    /// el informe es el del fallo con el paso, la causa de la parada y el
+    /// marcador, y el diagnostico dice los dos errores y que deshacer; tras
+    /// el ensayo, el de la parada.
+    #[test]
+    fn parada_con_su_causa() {
+        let comun = Path::new("c");
+        let texto = |m: &Mensaje| {
+            Informe::nuevo(NOMBRE, Resultado::Error)
+                .diagnostico(m.clone())
+                .diagnostico_en(crate::i18n::Idioma::Es)
+                .unwrap()
+        };
+        let original = Mensaje::nuevo(&txt::CONFIG_A_DECLARAR);
+        let movida = Mensaje::nuevo(&txt::RAMA_MOVIDA)
+            .con("rama", "x")
+            .con("sha", "y");
+        let fallo = Informe::nuevo(NOMBRE, Resultado::Error).diagnostico(original.clone());
+        let v = Informe::nuevo(NOMBRE, Resultado::Rechazada)
+            .con("motivo", "rama-movida")
+            .diagnostico(movida.clone());
+        let i = parada(Some(fallo), "ramas", v.clone(), comun);
+        assert_eq!(i.resultado, Resultado::Error);
+        assert_eq!(i.valor("vuelta-atras"), Some("parada"));
+        assert_eq!(i.valor("paso"), Some("ramas"));
+        assert_eq!(i.valor("causa"), Some("rama-movida"));
+        let ruta = marcador::ruta(comun).display().to_string();
+        assert_eq!(i.valor("marcador"), Some(ruta.as_str()));
+        let d = i.diagnostico_en(crate::i18n::Idioma::Es).unwrap();
+        for trozo in [texto(&original), texto(&movida), texto(&a_mano(&ruta))] {
+            assert!(d.contains(&trozo), "{trozo}: {d}");
+        }
+        let i = parada(None, "exclude", v, comun);
+        assert_eq!(i.resultado, Resultado::Rechazada);
+        assert_eq!(i.valor("causa"), Some("rama-movida"));
+        let sin_motivo = Informe::nuevo(NOMBRE, Resultado::Error).con("git", "update-ref");
+        let i = parada(None, "ramas", sin_motivo, comun);
+        assert_eq!(i.valor("causa"), Some("update-ref"));
+    }
+
     /// C2: la linea `/tareas/` de `info/exclude` se quita solo si el marcador
     /// dice que la anadio; el resto del fichero queda igual.
     #[test]
diff --git a/crates/tc2/src/migrar/marcador.rs b/crates/tc2/src/migrar/marcador.rs
index 9d719572..831ab030 100644
--- a/crates/tc2/src/migrar/marcador.rs
+++ b/crates/tc2/src/migrar/marcador.rs
@@ -10,7 +10,7 @@ use serde::{Deserialize, Serialize};
 
 use super::{MARCADOR, NOMBRE};
 use crate::contrato::{Informe, Resultado};
-use crate::git::rama::error_de_fichero;
+use crate::git::rama::informe_de_fichero;
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::actualizar as txt;
 
@@ -48,7 +48,7 @@ fn carpeta(comun: &Path) -> PathBuf {
 }
 
 fn error(r: &Path, e: &std::io::Error) -> Informe {
-    Informe::nuevo(NOMBRE, Resultado::Error).diagnostico(error_de_fichero(r, e))
+    informe_de_fichero(NOMBRE, r, e)
 }
 
 /// El marcador de `comun`, si hay. Uno que no se entiende o de otra version
@@ -66,7 +66,8 @@ pub fn leer(comun: &Path) -> Result<Option<Marcador>, Informe> {
             .diagnostico(
                 Mensaje::nuevo(&txt::MARCADOR_INVALIDO)
                     .con("ruta", r.display().to_string())
-                    .con("error", detalle),
+                    .con("error", detalle)
+                    .con_mensaje("deshacer", super::aplicar::a_mano(&r.display().to_string())),
             )
     };
     let m: Marcador = serde_json::from_str(&texto).map_err(|e| invalido(e.to_string()))?;
@@ -89,10 +90,7 @@ impl Marcador {
 /// Borra la carpeta del marcador entera; si no existe, nada.
 pub fn borrar_carpeta(comun: &Path) -> Result<(), Informe> {
     let c = carpeta(comun);
-    match std::fs::remove_dir_all(&c) {
-        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(error(&c, &e)),
-        _ => Ok(()),
-    }
+    crate::escritura::borrar_carpeta(&c).map_err(|e| error(&c, &e))
 }
 
 #[cfg(test)]
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 248d71f1960479f889d8a13dcf3c37e7cfd1f139..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-187c/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-187c/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-187c/revision/informe-revision-1-code-quality-reviewer.md         |  56 ++++++
 tareas/03-en-revision/TASK-187c/revision/informe-revision-1-rust-wasm-reviewer.md            |  51 ++++++
 tareas/03-en-revision/TASK-187c/revision/peticion-revision-1-code-quality-reviewer.md        | 125 +++++++++++++
 tareas/03-en-revision/TASK-187c/revision/peticion-revision-1-rust-wasm-reviewer.md           | 986 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-187c/tarea.md                                    |  13 +-
 7 files changed, 1228 insertions(+), 3 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff 248d71f1960479f889d8a13dcf3c37e7cfd1f139..HEAD -- ":(literal)crates/tc2/tests/actualizar_proyecto.rs"
````

````
crates/tc2/tests/actualizar_proyecto.rs | 66 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 1 file changed, 66 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `parada` (crates/tc2/src/migrar/aplicar.rs:113) ~ `parada` (crates/tc2/src/lote/diario.rs:571)
- `a_mano` (crates/tc2/src/migrar/aplicar.rs:147) ~ `tamano` (crates/tc2/src/estimacion/estimar.rs:139)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `borrar_carpeta` (crates/tc2/src/escritura.rs:39) ~ `quitar_si_existe` (crates/tc2/src/progreso/fichero.rs:117): 100 %

