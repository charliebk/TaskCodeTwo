# Peticion de revision — TASK-120 (ronda 3)

- Tarea: TASK-120 — Seguimiento de F3-2: menores aceptados de tc2 import
- Rama revisada: fix/task-120-seguimiento-de-f3-2-menores-aceptados-de
- Rama base: develop
- Commit revisado (HEAD): e46837ce2d67f5b5556c3f848ac948fada8af7fc
- Fecha: 2026-11-29
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-120 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 6720957298f3cf6bc5499fa6be6ff280e5ffa0d2 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (6 hallazgo(s)))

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
informe de esta ronda (informe-revision-3-rust-wasm-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-120/tarea.md
- tareas/03-en-revision/TASK-120/planificacion/
- crates/tc2/src/importar/mod.rs

## Hallazgos de la ronda 2 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 2 hallazgo(s) MENOR de la ronda 2 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/lib.rs:682 y crates/tc2/src/importar/mod.rs:402 | informe-revision-2-rust-wasm-reviewer.md |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/importar/mod.rs:185 | informe-revision-2-rust-wasm-reviewer.md |

## Commits a revisar (git log 6720957298f3cf6bc5499fa6be6ff280e5ffa0d2..HEAD)

````
e46837c chore(TASK-120): ronda extra 3
5c2eaa8 chore(TASK-120): autorrevision 4D ronda 2
79dc7f1 fix(TASK-120): test del titulo plegado en la segunda via (IMP-2 ronda 2)
61c0976 chore(TASK-120): peticion de revision ronda 2
````

## Diff desde la ronda anterior (git diff 6720957298f3cf6bc5499fa6be6ff280e5ffa0d2..HEAD)

````diff
diff --git a/crates/tc2/src/importar/mod.rs b/crates/tc2/src/importar/mod.rs
index e900b45..944a693 100644
--- a/crates/tc2/src/importar/mod.rs
+++ b/crates/tc2/src/importar/mod.rs
@@ -595,6 +595,18 @@ mod tests {
         let op =
             Importar::nuevo("lote-copia", 0, entradas("### A1 Uno\n> o\n- c\n")).sin_cabecera();
         assert_eq!(plan_de(&op, &e), (0, vec!["TASK-001".to_owned()]));
+        // Plegado, no identico: mayusculas y signos no cuentan.
+        let e = prueba::estado(&[(
+            "TASK-001",
+            importada("TASK-001", "A1 Exportar informes", "lote/A1"),
+        )]);
+        let op = Importar::nuevo(
+            "lote-copia",
+            0,
+            entradas("### A1 exportar INFORMES!!\n> o\n- c\n"),
+        )
+        .sin_cabecera();
+        assert_eq!(plan_de(&op, &e), (0, vec!["TASK-001".to_owned()]));
     }
 
     /// TASK-120 C2: la segunda via exige el titulo plegado igual y solo vale
````

## Excluido del diff (5 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 6720957298f3cf6bc5499fa6be6ff280e5ffa0d2..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/03-en-revision/TASK-120/revision/informe-revision-2-code-quality-reviewer.md  |  52 ++++++++++++++++++++++++
 tareas/03-en-revision/TASK-120/revision/informe-revision-2-rust-wasm-reviewer.md     |  82 +++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-120/revision/peticion-revision-2-code-quality-reviewer.md | 230 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-120/revision/peticion-revision-2-rust-wasm-reviewer.md    | 235 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-120/tarea.md                                              |   8 +++-
 5 files changed, 606 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

