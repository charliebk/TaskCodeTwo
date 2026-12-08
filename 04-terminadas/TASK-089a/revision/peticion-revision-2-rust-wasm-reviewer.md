# Peticion de revision — TASK-089a (ronda 2)

- Tarea: TASK-089a — datos de eleccion, hallazgos desglosados y escapados (parte a de TASK-089)
- Rama revisada: feature/task-089-f8-6-medicion-del-acierto-de-skills-agen
- Rama base: develop
- Commit revisado (HEAD): 5c82df5b26c0226fb2e9c8ebb967d46ad4b9f1f0
- Fecha: 2026-12-08
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-089a (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 90e203543eadf440dea4e4008106765ab2627391 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (3 hallazgo(s)))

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

- tareas/03-en-revision/TASK-089a/tarea.md
- tareas/03-en-revision/TASK-089a/planificacion/
- crates/tc2/src/metricas/fila.rs
- crates/tc2/src/metricas/hallazgos.rs

## Hallazgos de la ronda 1 pendientes de verificar

Tus 2 hallazgo(s) MENOR de la ronda 1 no se reverifican (los comprueba
quien coordina): recibes esta ronda porque la correccion
toca ficheros de tu dominio. Revisa en el diff de esta ronda lo que la correccion
cambia en tu terreno y si abre un fallo.

## Commits a revisar (git log 90e203543eadf440dea4e4008106765ab2627391..HEAD)

````
5c82df5b chore(TASK-089a): ronda 2 para verificar los tests de MEN-1 y MEN-2
25dd422a chore(TASK-089a): informe, veredicto y resultado
9f366e4d test(TASK-089a): desglose 0.16 en la fila e informes 2.0 sin orden
df445055 chore(TASK-089a): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 90e203543eadf440dea4e4008106765ab2627391..HEAD)

````diff
diff --git a/crates/tc2/src/metricas/fila.rs b/crates/tc2/src/metricas/fila.rs
index c3d12e5e..8e243b6f 100644
--- a/crates/tc2/src/metricas/fila.rs
+++ b/crates/tc2/src/metricas/fila.rs
@@ -432,6 +432,26 @@ pub(crate) mod tests {
         );
         assert_eq!(f.acierto.tokens_revisora.len(), 1);
         assert_eq!(f.acierto.escapados, None);
+        // Con un informe 0.16 que trae un IMPORTANTE de puertas, la fila
+        // lleva el desglose pero no escapados (la 0.16 no anota el diseno).
+        let doc = crate::tarea::leer(&md)?;
+        let nombre = "informe-revision-1-rust-wasm-reviewer.md";
+        let texto = "## Hallazgos
+
+| ID | Severidad | Estado | Clase |
+|---|---|---|---|
+| IMP-1 | IMPORTANTE | abierto | puerta-seguridad |
+";
+        let f = con_hallazgos(
+            fila("p", &doc, &[nombre]),
+            &doc,
+            &[nombre],
+            &[Some(texto.to_owned())],
+        );
+        let hs = f.acierto.hallazgos.as_deref().unwrap_or_default();
+        assert_eq!(hs.len(), 1);
+        assert_eq!(hs[0].revisora, "rust-wasm-reviewer");
+        assert_eq!(f.acierto.escapados, None);
 
         let md2 = "---
 formato: 2
diff --git a/crates/tc2/src/metricas/hallazgos.rs b/crates/tc2/src/metricas/hallazgos.rs
index 6aa90958..3316007d 100644
--- a/crates/tc2/src/metricas/hallazgos.rs
+++ b/crates/tc2/src/metricas/hallazgos.rs
@@ -629,6 +629,11 @@ mod tests {
                 ],
             ),
         ];
+        // Los `revision-ia-<sha>.json` llegan sin orden de ronda: el mismo
+        // resultado con la ronda 2 primero.
+        let mut al_reves = json.clone();
+        al_reves.reverse();
+        assert_eq!(desglose_20(&al_reves), desglose_20(&json));
         let d = desglose_20(&json).unwrap();
         let v: Vec<(&str, Option<usize>, Option<Clase>, u32)> = d
             .iter()
````

## Excluido del diff (5 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 90e203543eadf440dea4e4008106765ab2627391..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-089a/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-089a/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-089a/revision/informe-revision-1-rust-wasm-reviewer.md            |  37 ++++
 tareas/03-en-revision/TASK-089a/revision/peticion-revision-1-rust-wasm-reviewer.md           | 923 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-089a/tarea.md                                    |  26 ++-
 5 files changed, 980 insertions(+), 6 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

