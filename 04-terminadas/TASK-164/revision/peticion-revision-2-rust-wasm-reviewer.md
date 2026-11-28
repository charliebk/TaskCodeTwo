# Peticion de revision — TASK-164 (ronda 2)

- Tarea: TASK-164 — Regla 4D: Seleccion
- Rama revisada: fix/task-164-regla-4d-seleccion
- Rama base: develop
- Commit revisado (HEAD): 709986043357b0cf09ab547621a1393c45c16fdf
- Fecha: 2026-11-28
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-164 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 509a08aaf027722f76623ef1f957eb54c41ca606 (el commit revisado en la ronda anterior)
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

- tareas/03-en-revision/TASK-164/tarea.md
- tareas/03-en-revision/TASK-164/planificacion/
- crates/tc2/src/seleccion/mod.rs
- crates/tc2/tests/revisoras.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 1 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/seleccion/orden.rs:126 | informe-revision-1-rust-wasm-reviewer.md |

## Commits a revisar (git log 509a08aaf027722f76623ef1f957eb54c41ca606..HEAD)

````
7099860 chore(TASK-164): veredicto ronda 1, coste y autorrevision ronda 2
2989e25 fix(TASK-164): IMP-1 test de agentes de la base y MEN-1 igualdad tras permutar
d097d8a chore(TASK-164): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 509a08aaf027722f76623ef1f957eb54c41ca606..HEAD)

````diff
diff --git a/crates/tc2/src/seleccion/mod.rs b/crates/tc2/src/seleccion/mod.rs
index ab9b1a6..0cdec30 100644
--- a/crates/tc2/src/seleccion/mod.rs
+++ b/crates/tc2/src/seleccion/mod.rs
@@ -1111,8 +1111,9 @@ mod tests {
             assert_eq!(celdas(&s), esperado, "{}", t.tarea);
             primera.push((t, texto, carril, cx.to_owned(), s));
         }
-        // Determinista: con el catalogo y el inventario en otro orden, la
-        // misma huella (el «mismo hash» de la PoC) y la misma seleccion.
+        // Determinista: con el catalogo y el inventario en otro orden, los
+        // constructores dan el mismo valor (y la misma huella, el «mismo
+        // hash» de la PoC); la repeticion confirma la misma seleccion.
         let mut rs: Vec<Revisora> = cat.revisoras().to_vec();
         rs.extend(cat.otros().iter().cloned());
         rs.reverse();
@@ -1122,6 +1123,8 @@ mod tests {
         let mut ps = inv.plugins().to_vec();
         ps.reverse();
         let inv2 = Inventario::nuevo(es, ps);
+        assert_eq!(cat2, cat);
+        assert_eq!(inv2, inv);
         assert_eq!(cat2.huella(), cat.huella());
         assert_eq!(inv2.huella(), inv.huella());
         for (t, texto, carril, cx, s) in &primera {
````

## Excluido del diff (5 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 509a08aaf027722f76623ef1f957eb54c41ca606..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-164/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-164/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-164/revision/informe-revision-1-rust-wasm-reviewer.md            |  82 ++++++++++++++++++++
 tareas/03-en-revision/TASK-164/revision/peticion-revision-1-rust-wasm-reviewer.md           | 411 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-164/tarea.md                                    |  15 +++-
 5 files changed, 505 insertions(+), 3 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff 509a08aaf027722f76623ef1f957eb54c41ca606..HEAD -- ":(literal)crates/tc2/tests/revisoras.rs"
````

````
crates/tc2/tests/revisoras.rs | 61 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 1 file changed, 61 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

