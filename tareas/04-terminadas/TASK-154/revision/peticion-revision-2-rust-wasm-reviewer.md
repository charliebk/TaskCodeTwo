# Peticion de revision — TASK-154 (ronda 2)

- Tarea: TASK-154 — Regla 4D: Capa de ordenes de git y estado
- Rama revisada: fix/task-154-regla-4d-capa-de-ordenes-de-git-y-estado
- Rama base: develop
- Commit revisado (HEAD): a9214c379f3c51659c732b32cac07ec92c265548
- Fecha: 2026-11-26
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-154 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 61390fa908859fac9bfb740a315595f45d59fc16 (el commit revisado en la ronda anterior)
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

- tareas/03-en-revision/TASK-154/tarea.md
- tareas/03-en-revision/TASK-154/planificacion/
- crates/tc2/src/confianza/mod.rs
- crates/tc2/src/verificacion/ejecutar.rs
- docs/adr/F1-6-identidades-agente-revisor-persona.md

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 1 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/confianza/mod.rs:328 | informe-revision-1-rust-wasm-reviewer.md |

## Commits a revisar (git log 61390fa908859fac9bfb740a315595f45d59fc16..HEAD)

````
a9214c3 fix(TASK-154): IMP-1 renombrado en confianza y verificacion, MEN-1 adenda del ADR F1-6
a233e75 chore(TASK-154): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 61390fa908859fac9bfb740a315595f45d59fc16..HEAD)

````diff
diff --git a/crates/tc2/src/confianza/mod.rs b/crates/tc2/src/confianza/mod.rs
index 6f756e1..3f0ecba 100644
--- a/crates/tc2/src/confianza/mod.rs
+++ b/crates/tc2/src/confianza/mod.rs
@@ -324,10 +324,7 @@ fn confiar_en(clave: &str) -> Result<Informe, Informe> {
     })?;
     let almacen = almacen_del_proceso(NOMBRE)?;
     let repo = abrir(&Git::nuevo(), &dir, NOMBRE)?;
-    let config = crate::config::del_arbol(&repo.raiz).map_err(|mut i| {
-        i.comando = NOMBRE.to_owned();
-        i
-    })?;
+    let config = crate::config::del_arbol(&repo.raiz).map_err(|i| i.renombrado(NOMBRE))?;
     let Some(orden) = orden_configurada(&config, clave) else {
         return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
             .con("motivo", "sin-orden")
diff --git a/crates/tc2/src/verificacion/ejecutar.rs b/crates/tc2/src/verificacion/ejecutar.rs
index fc12f0f..a4f9705 100644
--- a/crates/tc2/src/verificacion/ejecutar.rs
+++ b/crates/tc2/src/verificacion/ejecutar.rs
@@ -207,10 +207,7 @@ fn decidir_y_lanzar(
     captura: Option<&Path>,
 ) -> Result<Informe, Informe> {
     let repo = confianza::abrir(git, dir, NOMBRE)?;
-    let config = crate::config::del_arbol(&repo.raiz).map_err(|mut i| {
-        i.comando = NOMBRE.to_owned();
-        i
-    })?;
+    let config = crate::config::del_arbol(&repo.raiz).map_err(|i| i.renombrado(NOMBRE))?;
     let rechazo = |motivo: &str, m: Mensaje| {
         Informe::nuevo(NOMBRE, Resultado::Rechazada)
             .con("motivo", motivo)
diff --git a/docs/adr/F1-6-identidades-agente-revisor-persona.md b/docs/adr/F1-6-identidades-agente-revisor-persona.md
index beda6f0..287e770 100644
--- a/docs/adr/F1-6-identidades-agente-revisor-persona.md
+++ b/docs/adr/F1-6-identidades-agente-revisor-persona.md
@@ -979,3 +979,7 @@ y de `plataforma/entorno_git.rs`):
 `entorno-push` del adaptador de producción, comprueban que el PR/MR lo abre
 el agente contra `develop` con el título y el cuerpo, que repetir converge y
 que `revision-ia` sale `pendiente`; cierran el PR/MR y borran la rama.
+
+## Adenda (TASK-154, 2026-11-26)
+
+`Git::con_entorno_extra` y `Git::con_entorno` hacian lo mismo y se unificaron en `Git::con_entorno`, que acumula las variables a las del puerto sin quitarlas. Las menciones de arriba a `con_entorno_extra` se leen como `con_entorno`.
````

## Excluido del diff (5 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 61390fa908859fac9bfb740a315595f45d59fc16..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-154/planificacion/brainstorm/peticion-plan-1.md |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-154/planificacion/plan-final.md                 |    0
 tareas/03-en-revision/TASK-154/revision/informe-revision-1-rust-wasm-reviewer.md            |   28 +++
 tareas/03-en-revision/TASK-154/revision/peticion-revision-1-rust-wasm-reviewer.md           | 1282 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-154/tarea.md                                    |    7 +-
 5 files changed, 1315 insertions(+), 2 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

