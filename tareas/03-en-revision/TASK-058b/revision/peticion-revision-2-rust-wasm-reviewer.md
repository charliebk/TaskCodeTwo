# Peticion de revision — TASK-058b (ronda 2)

- Tarea: TASK-058b — hallazgos por severidad y «a la primera» (parte b de TASK-058)
- Rama revisada: feature/task-058-f8-1-metricas-tiempo-por-fase-rondas-hal
- Rama base: develop
- Commit revisado (HEAD): 449c35c6fa9acc8f3da39fe7b41c0d68f939b211
- Fecha: 2026-12-07
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-058b (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 4e40c6fe53bd4e5e9982a54a6d7436ec685c3558 (el commit revisado en la ronda anterior)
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

- tareas/03-en-revision/TASK-058b/tarea.md
- tareas/03-en-revision/TASK-058b/planificacion/
- crates/tc2/src/metricas/agregado.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 1 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/tests/metricas.rs:72-177 | informe-revision-1-rust-wasm-reviewer.md |

## Commits a revisar (git log 4e40c6fe53bd4e5e9982a54a6d7436ec685c3558..HEAD)

````
449c35c6 docs(TASK-058b): informe ronda 1 con hallazgos corregidos
a8a18e14 docs(TASK-058b): cita commit correccion ronda 2
3053ac4e fix(TASK-058b): test % a la primera sobre con_revision
254daf50 chore(TASK-058b): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 4e40c6fe53bd4e5e9982a54a6d7436ec685c3558..HEAD)

````diff
diff --git a/crates/tc2/src/metricas/agregado.rs b/crates/tc2/src/metricas/agregado.rs
index 524b1eb2..33dc6fb9 100644
--- a/crates/tc2/src/metricas/agregado.rs
+++ b/crates/tc2/src/metricas/agregado.rs
@@ -46,7 +46,8 @@ pub struct GrupoVersion {
     pub tokens: [CifraTokens; 5],
     /// Terminadas con revision que aprobaron en ronda 1.
     pub aprobadas_primera: usize,
-    /// Porcentaje (un decimal) sobre [`Self::con_revision`]; `None` si es 0.
+    /// Porcentaje (un decimal) sobre [`Self::con_revision`]; `None` sin
+    /// revisadas; `Some(0.0)` si ninguna aprobo a la primera.
     pub pct_aprobada_primera: Option<f64>,
     /// Con tabla de hallazgos en todos los informes.
     pub con_hallazgos: usize,
@@ -210,6 +211,20 @@ mod tests {
         assert_eq!(redondeo(2.0 / 3.0, 2), 0.67);
     }
 
+    /// Criterio 1 / IMP-1: el % «a la primera» divide por `con_revision`,
+    /// no por `n`. Mutacion: `aprobadas / filas.len()` → 33.3 en vez de 50.
+    #[test]
+    fn pct_a_la_primera_sobre_con_revision_no_n() {
+        let mut a = f(Some("1.0.0"), TERMINADA, Some(10.0), Some(1));
+        a.a_la_primera = true;
+        let b = f(Some("1.0.0"), TERMINADA, Some(20.0), Some(2));
+        let c = f(Some("1.0.0"), TERMINADA, Some(30.0), None);
+        let g = &por_version(&[a, b, c])[0];
+        assert_eq!((g.n, g.con_revision, g.aprobadas_primera), (3, 2, 1));
+        assert_eq!(g.pct_aprobada_primera, Some(50.0));
+        assert_ne!(g.pct_aprobada_primera, Some(redondeo(100.0 / 3.0, 1)));
+    }
+
     /// La cifra de plan a finish es la mediana, no la media: con 10, 20 y
     /// 90 es 20 (la media seria 40).
     #[test]
````

## Excluido del diff (5 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 4e40c6fe53bd4e5e9982a54a6d7436ec685c3558..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-058b/planificacion/brainstorm/peticion-plan-1.md |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-058b/planificacion/plan-final.md                 |    0
 tareas/03-en-revision/TASK-058b/revision/informe-revision-1-rust-wasm-reviewer.md            |   76 +++++++
 tareas/03-en-revision/TASK-058b/revision/peticion-revision-1-rust-wasm-reviewer.md           | 1171 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-058b/tarea.md                                    |    5 +-
 5 files changed, 1251 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

