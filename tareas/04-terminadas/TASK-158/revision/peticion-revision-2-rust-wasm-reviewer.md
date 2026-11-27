# Peticion de revision — TASK-158 (ronda 2)

- Tarea: TASK-158 — Regla 4D: Soporte de tests unitarios
- Rama revisada: fix/task-158-regla-4d-soporte-de-tests-unitarios
- Rama base: develop
- Commit revisado (HEAD): 85658953b79c51689f76de3a491a65870182067d
- Fecha: 2026-11-26
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-158 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde a4858af31eb826271843c220c7c81ada737e8afe (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (2 hallazgo(s)))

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

- tareas/03-en-revision/TASK-158/tarea.md
- tareas/03-en-revision/TASK-158/planificacion/
- crates/tc2/src/ciclo/mod.rs
- crates/tc2/src/identidad.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/identidad.rs:647 | informe-revision-1-rust-wasm-reviewer.md |

## Commits a revisar (git log a4858af31eb826271843c220c7c81ada737e8afe..HEAD)

````
8565895 fix(TASK-158): IMP-1 estado::prueba::cuenta en identidad y ciclo
9ac4a5f chore(TASK-158): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff a4858af31eb826271843c220c7c81ada737e8afe..HEAD)

````diff
diff --git a/crates/tc2/src/ciclo/mod.rs b/crates/tc2/src/ciclo/mod.rs
index 14953dc..ac10ad7 100644
--- a/crates/tc2/src/ciclo/mod.rs
+++ b/crates/tc2/src/ciclo/mod.rs
@@ -366,10 +366,9 @@ fn dentro_de(dir: &Path, wt: &Path) -> bool {
 #[cfg(test)]
 mod tests {
     use super::*;
-    use crate::estado::prueba::sin_catalogo;
+    use crate::estado::prueba::{cuenta, sin_catalogo};
     use crate::git::prueba::{Carpeta, R, aislar, carpeta, entorno, sh};
-    use crate::identidad::{Cuenta, Quien};
-    use crate::plataforma::Proveedor;
+    use crate::identidad::Quien;
     use std::path::PathBuf;
 
     const PERSONAS: &str =
@@ -378,11 +377,7 @@ mod tests {
     const DIA: u64 = 86_400;
 
     fn persona(id: u64, login: &str) -> Quien {
-        Quien::Persona(Cuenta {
-            proveedor: Proveedor::GitHub,
-            id,
-            login: login.to_owned(),
-        })
+        Quien::Persona(cuenta(id, login))
     }
 
     /// Escenario git de los dos tests: un bare `remoto.git` y su clon.
diff --git a/crates/tc2/src/identidad.rs b/crates/tc2/src/identidad.rs
index bbfe0ed..230cc98 100644
--- a/crates/tc2/src/identidad.rs
+++ b/crates/tc2/src/identidad.rs
@@ -605,6 +605,7 @@ pub fn resolver(e: Entorno<'_>) -> Paso<Quien> {
 #[cfg(test)]
 mod tests {
     use super::*;
+    use crate::estado::prueba::cuenta;
     use crate::git::prueba::{R, carpeta};
     use crate::plataforma::prueba::{Doble, Parcial};
     use std::cell::Cell;
@@ -644,11 +645,7 @@ mod tests {
         let d = carpeta("identidad-huella")?;
         let cache = Cache::en(&d);
         assert_eq!(cache.ruta(), d.join("taskcodetwo").join("identidad.yml"));
-        let ana = Cuenta {
-            proveedor: Proveedor::GitHub,
-            id: 7,
-            login: "ana".to_owned(),
-        };
+        let ana = cuenta(7, "ana");
         assert_eq!(cache.guardar(&ana, AHORA), Ok(()));
         assert!(cache.ruta().is_file());
         let sueltos: Vec<_> = std::fs::read_dir(&d)
@@ -710,11 +707,7 @@ mod tests {
         );
         // Sin terminal, con la cache de ana: agente en su nombre, sin
         // llamar a la plataforma.
-        let cuenta = Cuenta {
-            proveedor: gh,
-            id: 7,
-            login: "ana".to_owned(),
-        };
+        let cuenta = cuenta(7, "ana");
         assert_eq!(cache.guardar(&cuenta, AHORA), Ok(()));
         let antes = ana.0.llamadas.get();
         assert_eq!(antes, 1, "con terminal se pregunta a la plataforma una vez");
@@ -746,11 +739,7 @@ mod tests {
             linea(AHORA),
             "identidad rechazada motivo=identidad cache=falta"
         );
-        let ana = Cuenta {
-            proveedor: gh,
-            id: 7,
-            login: "ana".to_owned(),
-        };
+        let ana = cuenta(7, "ana");
         assert_eq!(cache.guardar(&ana, AHORA), Ok(()));
         assert!(linea(AHORA + TTL_SEGUNDOS).ends_with("cache=caducada"));
         assert!(linea(AHORA - MARGEN_RELOJ - 1).ends_with("cache=caducada"));
@@ -808,11 +797,7 @@ mod tests {
     fn cache_con_tope_y_login_con_longitud_maxima() -> std::io::Result<()> {
         let d = carpeta("identidad-tope")?;
         let cache = Cache::en(&d);
-        let cuenta = |login: &str| Cuenta {
-            proveedor: Proveedor::GitHub,
-            id: 7,
-            login: login.to_owned(),
-        };
+        let cuenta = |login: &str| cuenta(7, login);
         assert_eq!(cache.guardar(&cuenta("ana"), AHORA), Ok(()));
         assert!(cache.leer().is_some());
         // La misma cache con relleno de comentario hasta pasar el tope.
````

## Excluido del diff (5 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff a4858af31eb826271843c220c7c81ada737e8afe..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-158/planificacion/brainstorm/peticion-unificador-1.md |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-158/planificacion/plan-final.md                       |    0
 tareas/03-en-revision/TASK-158/revision/informe-revision-1-rust-wasm-reviewer.md                  |   28 ++
 tareas/03-en-revision/TASK-158/revision/peticion-revision-1-rust-wasm-reviewer.md                 | 2131 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-158/tarea.md                                          |   12 +-
 5 files changed, 2169 insertions(+), 2 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

