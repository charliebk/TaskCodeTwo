# Peticion de revision — TASK-088 (ronda 3)

- Tarea: TASK-088 — F4-9 Progreso del lote en el terminal
- Rama revisada: feature/task-088-f4-9-progreso-del-lote-en-el-terminal
- Rama base: develop
- Commit revisado (HEAD): aca2edab4ffe43d01a2a409bc5033624bdeae4e4
- Fecha: 2026-12-01
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-088 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 9bdd437175750744be0cc51babb384474d948020 (el commit revisado en la ronda anterior)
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
informe de esta ronda (informe-revision-3-rust-wasm-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-088/tarea.md
- tareas/03-en-revision/TASK-088/planificacion/
- crates/tc2/src/lote/mod.rs

## Hallazgos de la ronda 2 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/progreso/lote.rs:107 | informe-revision-2-rust-wasm-reviewer.md |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/estimacion/estimar.rs:554 | informe-revision-2-rust-wasm-reviewer.md |

## Commits a revisar (git log 9bdd437175750744be0cc51babb384474d948020..HEAD)

````
aca2edab docs(TASK-088): ronda extra 3
6fee8b5a docs(TASK-088): ronda 2, estado de los hallazgos
f9a5a890 fix(TASK-088): ronda 2, reescribir el progreso tambien tras pasos esperando o sin-cambios
edc30cd5 chore(TASK-088): peticion de revision ronda 2
````

## Diff desde la ronda anterior (git diff 9bdd437175750744be0cc51babb384474d948020..HEAD)

````diff
diff --git a/crates/tc2/src/lote/mod.rs b/crates/tc2/src/lote/mod.rs
index 1ca9522f..a60ca283 100644
--- a/crates/tc2/src/lote/mod.rs
+++ b/crates/tc2/src/lote/mod.rs
@@ -194,18 +194,22 @@ enum QueProgreso {
     Nada,
 }
 
-/// Que hacer con el progreso tras un paso de `etapa` (`ok` si su resultado
-/// es `ok`): borrarlo en `parar`, `final` y `fin`; escribirlo si el paso
-/// cambio los recuentos (`crear-rama-lote`, `reservar`, `integrar`) o si
-/// cualquier otro paso `ok` no lo encuentra (`existe`, que solo se mira
-/// entonces: reanudar tras parar, o reintentar un `no-escrito`; el
-/// historico O(N) no se abre en cada paso).
-fn que_progreso(etapa: &str, ok: bool, existe: impl FnOnce() -> bool) -> QueProgreso {
+/// Que hacer con el progreso tras un paso de `etapa` con resultado `r`:
+/// borrarlo en `parar`, `final` y `fin`; escribirlo si el paso cambio los
+/// recuentos (`crear-rama-lote`, `reservar` o `integrar` con `ok`) o si
+/// cualquier otro paso que sigue en marcha (`ok`, `sin-cambios` o
+/// `esperando`: delegar en `auto` o esperar el check) no lo encuentra
+/// (`existe`, que solo se mira entonces: reanudar tras parar, o reintentar
+/// un `no-escrito`; el historico O(N) no se abre en cada paso).
+fn que_progreso(etapa: &str, r: Resultado, existe: impl FnOnce() -> bool) -> QueProgreso {
+    let en_marcha = matches!(
+        r,
+        Resultado::Ok | Resultado::SinCambios | Resultado::Esperando
+    );
     match etapa {
         "parar" | "final" | "fin" => QueProgreso::Borrar,
-        _ if !ok => QueProgreso::Nada,
-        "crear-rama-lote" | "reservar" | "integrar" => QueProgreso::Escribir,
-        _ if existe() => QueProgreso::Nada,
+        "crear-rama-lote" | "reservar" | "integrar" if r == Resultado::Ok => QueProgreso::Escribir,
+        _ if !en_marcha || existe() => QueProgreso::Nada,
         _ => QueProgreso::Escribir,
     }
 }
@@ -383,8 +387,7 @@ impl<'a> Lote<'a> {
     fn con_progreso(&self, i: Informe) -> Informe {
         let b = self.e.base;
         let etapa = i.valor("etapa").unwrap_or_default().to_owned();
-        let ok = i.resultado == Resultado::Ok;
-        let que = que_progreso(&etapa, ok, || {
+        let que = que_progreso(&etapa, i.resultado, || {
             crate::progreso::hay_lote(b.git, b.dir, &self.p.nombre)
         });
         let hecho = match que {
@@ -665,10 +668,11 @@ mod tests {
     #[test]
     fn que_progreso_tras_cada_paso() {
         let nunca = || -> bool { unreachable!("no hace falta mirar el fichero") };
+        use Resultado::{Error, Esperando, Ok as Hecho, Rechazada, SinCambios};
         for etapa in ["parar", "final", "fin"] {
-            for ok in [true, false] {
+            for r in [Hecho, Esperando, Error] {
                 assert_eq!(
-                    que_progreso(etapa, ok, nunca),
+                    que_progreso(etapa, r, nunca),
                     QueProgreso::Borrar,
                     "{etapa}"
                 );
@@ -676,19 +680,23 @@ mod tests {
         }
         for etapa in ["crear-rama-lote", "reservar", "integrar"] {
             assert_eq!(
-                que_progreso(etapa, true, nunca),
+                que_progreso(etapa, Hecho, nunca),
                 QueProgreso::Escribir,
                 "{etapa}"
             );
             assert_eq!(
-                que_progreso(etapa, false, nunca),
+                que_progreso(etapa, Rechazada, nunca),
                 QueProgreso::Nada,
                 "{etapa}"
             );
         }
-        assert_eq!(que_progreso("tarea", true, || false), QueProgreso::Escribir);
-        assert_eq!(que_progreso("tarea", true, || true), QueProgreso::Nada);
-        assert_eq!(que_progreso("tarea", false, nunca), QueProgreso::Nada);
+        // Reanudar: el paso `tarea` sigue en marcha (`ok`, `sin-cambios` o
+        // `esperando`, IMP-1 de la ronda 2) y reescribe si falta el fichero.
+        for r in [Hecho, SinCambios, Esperando] {
+            assert_eq!(que_progreso("tarea", r, || false), QueProgreso::Escribir);
+            assert_eq!(que_progreso("tarea", r, || true), QueProgreso::Nada);
+        }
+        assert_eq!(que_progreso("tarea", Error, nunca), QueProgreso::Nada);
     }
 
     /// IMP-2 de la ronda 1 de TASK-088: las integradas son las del diario y
````

## Excluido del diff (5 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 9bdd437175750744be0cc51babb384474d948020..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/03-en-revision/TASK-088/revision/informe-revision-2-code-quality-reviewer.md  | 128 +++++++++++++++++++++++++
 tareas/03-en-revision/TASK-088/revision/informe-revision-2-rust-wasm-reviewer.md     | 113 ++++++++++++++++++++++
 tareas/03-en-revision/TASK-088/revision/peticion-revision-2-code-quality-reviewer.md | 550 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-088/revision/peticion-revision-2-rust-wasm-reviewer.md    | 548 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-088/tarea.md                                              |  10 +-
 5 files changed, 1348 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

