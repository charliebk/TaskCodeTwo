# Peticion de revision — TASK-060b (ronda 2)

- Tarea: TASK-060b — ningún cambio del método sin dato (parte b de TASK-060)
- Rama revisada: feature/task-060-f8-3-ciclo-de-iteracion
- Rama base: develop
- Commit revisado (HEAD): 42cef50d4527866588c68738a3170b91e3adc15b
- Fecha: 2026-12-08
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-060b (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 799fd6ae5279fcb38018ea9b5dc5562cfaea3207 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (9 hallazgo(s)))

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

- tareas/03-en-revision/TASK-060b/tarea.md
- tareas/03-en-revision/TASK-060b/planificacion/
- crates/tc2/src/revision/operacion.rs
- crates/tc2/src/tarea/cuerpo.rs
- crates/tc2/tests/revision.rs
- docs/adr/F1-11-extensiones-declaradas.md

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 2 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido (d3a10e2f) | crates/tc2/src/revision/mod.rs (paso, llamada a operacion::metodo_con_dato) | informe-revision-1-rust-wasm-reviewer.md |

## Commits a revisar (git log 799fd6ae5279fcb38018ea9b5dc5562cfaea3207..HEAD)

````
42cef50d docs(TASK-060b): informes y estados de la ronda 1
77ee760f docs(TASK-060b): autorrevision de la ronda 2
d3a10e2f fix(TASK-060b): correcciones de la ronda 1 (test de integracion de review, varias approve)
2e5aaee8 chore(TASK-060b): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 799fd6ae5279fcb38018ea9b5dc5562cfaea3207..HEAD)

````diff
diff --git a/crates/tc2/src/revision/operacion.rs b/crates/tc2/src/revision/operacion.rs
index 4aaa1901..0e2ddaab 100644
--- a/crates/tc2/src/revision/operacion.rs
+++ b/crates/tc2/src/revision/operacion.rs
@@ -491,6 +491,26 @@ mod tests {
         );
     }
 
+    /// MEN-1 de la ronda 1 (rust-wasm): con varias filas `approve` manda la
+    /// ultima (una tarea re-aprobada con otra version).
+    #[test]
+    fn aprobada_desde_mira_la_ultima_approve() {
+        let filas = |a: &str, b: &str| {
+            Cuerpo::leer(&format!(
+                "## Transiciones\n\n| fecha | fase | modo | decidido_por | version |\n|---|---|---|---|---|\n\
+                 | 2026-11-01T00:00:00Z | approve | manual | persona | {a} |\n\
+                 | 2026-11-02T00:00:00Z | approve | manual | persona | {b} |\n"
+            ))
+        };
+        assert!(aprobada_desde(
+            &filas("0.22.0", "2.0.0"),
+            METODO_CON_DATO_DESDE
+        ));
+        assert!(!aprobada_desde(
+            &filas("2.0.0", "0.22.0"),
+            METODO_CON_DATO_DESDE
+        ));
+    }
     #[test]
     fn anotacion_ida_y_vuelta() {
         let op = Revisar::nueva("TASK-001", &ana(), AHORA);
diff --git a/crates/tc2/src/tarea/cuerpo.rs b/crates/tc2/src/tarea/cuerpo.rs
index d593b0c9..343563d6 100644
--- a/crates/tc2/src/tarea/cuerpo.rs
+++ b/crates/tc2/src/tarea/cuerpo.rs
@@ -328,7 +328,7 @@ impl Cuerpo {
     /// la comprueba la revision por pares.
     pub fn dato_que_lo_motiva(&self) -> bool {
         self.seccion(DATO_QUE_LO_MOTIVA)
-            .is_some_and(|s| s.texto.lines().skip(1).any(linea_con_dato))
+            .is_some_and(|s| s.texto.lines().any(linea_con_dato))
     }
 
     /// Escribe `## Retomada` con `r` (la reescribe si ya estaba; si no, va
diff --git a/docs/adr/F1-11-extensiones-declaradas.md b/docs/adr/F1-11-extensiones-declaradas.md
index de11d364..e73b1e75 100644
--- a/docs/adr/F1-11-extensiones-declaradas.md
+++ b/docs/adr/F1-11-extensiones-declaradas.md
@@ -874,7 +874,7 @@ Plan de TASK-060b (parte b de TASK-060), decisiones aceptadas por Carlos el
   cifra; si falta, `rechazada motivo=metodo-sin-dato`. Vacía, no se
   comprueba nada (los proyectos de usuario no cambian). Si el diff no se
   puede leer con la clave declarada, `rechazada motivo=metodo-sin-diff`
-  (falla cerrado). Los globs se validan como `rutas_carril` y se comparan
+  (falla cerrado). Con la configuración de la base ilegible, `review` usa el suelo (`rutas_metodo` vacía) y la regla no se comprueba, como `revisor_id`: queda el aviso `config-de-base-no-leida`, y la configuración inválida ya la paran las demás puertas. Los globs se validan como `rutas_carril` y se comparan
   con `confianza::cierre::compilar_glob`.
 - **El tope de claves de primer nivel sube de 13 a 14**
   (`config::TOPE_CLAVES`): la alternativa (meter la lista en `rutas_carril`)
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 799fd6ae5279fcb38018ea9b5dc5562cfaea3207..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-060b/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-060b/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-060b/revision/informe-revision-1-code-quality-reviewer.md         |  47 +++++++++
 tareas/03-en-revision/TASK-060b/revision/informe-revision-1-rust-wasm-reviewer.md            |  49 ++++++++++
 tareas/03-en-revision/TASK-060b/revision/peticion-revision-1-code-quality-reviewer.md        | 145 +++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-060b/revision/peticion-revision-1-rust-wasm-reviewer.md           | 529 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-060b/tarea.md                                    |  13 ++-
 7 files changed, 780 insertions(+), 3 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff 799fd6ae5279fcb38018ea9b5dc5562cfaea3207..HEAD -- ":(literal)crates/tc2/tests/revision.rs"
````

````
crates/tc2/tests/revision.rs | 67 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 1 file changed, 67 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

