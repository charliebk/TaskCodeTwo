# Peticion de revision — TASK-201a (ronda 1)

- Tarea: TASK-201a — claves del criterio en verde y notas del ADR F1-12 (parte a de TASK-201)
- Rama revisada: feature/task-201-tc2-actualizar-medida-real-sobre-una-cop
- Rama base: develop
- Commit revisado (HEAD): 3a04a036fd060bb22fc20dbd43501cad4e5fcf9d
- Fecha: 2026-12-16
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-201a (criterios de aceptacion y plan)
- Alcance: completa (motivo: primera ronda de revision)

## Instrucciones para el agente revisor

Eres un revisor INDEPENDIENTE del agente que implemento. Tu trabajo es
reproducir empiricamente, no leer el diff y opinar: clona el repo a un
directorio temporal, corre la suite tu mismo (salvo que esta
peticion ya traiga la verificacion de la ronda en verde para el commit revisado;
entonces vale ese resultado) y construye el caso que
rompe el codigo antes de reportarlo. Clasifica cada hallazgo como
CRITICO (perdida de datos, corrupcion de estado, el comando hace lo
contrario de lo que dice), IMPORTANTE (comportamiento incorrecto en un
caso real, no de borde) o MENOR (todo lo demas). Un "sin hallazgos"
explicito tambien vale; inventar hallazgos, no. Vuelca tu salida en el
informe de esta ronda (informe-revision-1-code-quality-reviewer.md), sin borrar la
peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-201a/tarea.md
- tareas/03-en-revision/TASK-201a/planificacion/
- docs/adr/F1-12-actualizacion-entre-versiones.md

## Commits a revisar (git log develop..HEAD)

````
3a04a036 chore(TASK-201a): resultado y autorrevision
7c57935c docs(TASK-201a): notas del ADR F1-12 sobre la salida real de --plan y --deshacer
94d37f5c test(TASK-201a): exigir las claves del criterio en la linea de verde
46575fbf feat(TASK-201a): claves del criterio en la linea de verde de actualizar --plan
59b29502 chore(TASK-201a): tarea en curso
````

## Diff de tu dominio (1 fichero(s) de 3; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/adr/F1-12-actualizacion-entre-versiones.md b/docs/adr/F1-12-actualizacion-entre-versiones.md
index 4309e17d..afc57786 100644
--- a/docs/adr/F1-12-actualizacion-entre-versiones.md
+++ b/docs/adr/F1-12-actualizacion-entre-versiones.md
@@ -490,6 +490,57 @@ algo: sin `tareas-json` la migración se niega (código y ficheros cambiados:
    - Después del push, `tc2 actualizar --deshacer` revierte el commit de
      `develop` por PR y deja la rama de estado **congelada** con un commit que
      lo dice: F1-5 prohíbe borrarla o forzarla.
+   - *Nota de TASK-064c, TASK-199 y TASK-200 (2026-12-16, decisiones de
+     Carlos del 2026-12-15):* sustituye a lo que dicen las notas de
+     TASK-187c y TASK-187d sobre el ensayo (`rechazada motivo=sin-aplicar`)
+     y al «Código 6» del criterio en rojo; la salida real es esta (rutas
+     bajo `crates/tc2/src/`).
+     **Criterio en rojo:** `rechazada motivo=criterio` con sus claves
+     (`migrar/criterio.rs:239-240`), vuelta atrás automática y
+     `vuelta-atras=hecha`, o la parada si no acaba
+     (`migrar/aplicar.rs:247-248`); código 3, el de `rechazada`
+     (`contrato.rs:64`), no el 6, que es `conflicto` (`contrato.rs:67`).
+     **En verde:** el marcador pasa a `completa: true` antes del primer push
+     (`migrar/aplicar.rs:234-240`); se publican las dos ramas, la de estado
+     primero (`migrar/aplicar.rs:255-259`), cada una como
+     `<sha>:refs/heads/<rama>` sin force (`migrar/aplicar.rs:297-298`), y
+     sale `esperando motivo=pr` (7, `contrato.rs:68`;
+     `migrar/aplicar.rs:244` y `412`) con `plan=`, `rama=actualizar/formato-2`
+     y `base=` (`migrar/aplicar.rs:389-395`), las claves del criterio
+     detrás (`tareas= formato2= diferencias= roadmap= merge-base= historia=
+     follow=`, `migrar/aplicar.rs:396-399` con `migrar/criterio.rs:203`,
+     TASK-201a) y, en el diagnóstico, las órdenes `gh pr create` y `glab mr
+     create` (`migrar/aplicar.rs:424`, `i18n/catalogo/actualizar.rs:135-137`).
+     Un push que falla deja el marcador `completa` y sin vuelta atrás; el
+     reintento es el mismo `--plan`: el marcador terminado solo republica
+     (`migrar.rs:884-885`) y sale `esperando motivo=pr ... reintento=si`
+     sin las claves, porque no reevalúa el criterio
+     (`migrar/aplicar.rs:184-186`), o `sin-cambios motivo=terminada` si no
+     queda nada que publicar (`migrar/aplicar.rs:187-188`). `sin-aplicar`
+     desaparece: no queda en el código (`grep -rn sin-aplicar crates/` sin
+     resultados).
+     **`--deshacer`** (`migrar/deshacer.rs`): exige un marcador con
+     `completa: true` y la punta de `actualizar/formato-2` (si no,
+     `rechazada motivo=sin-migracion`, `:92` y `:102`); busca el merge de
+     `actualizar/formato-2` en `origin/<base>` y en la `<base>` local sin
+     `fetch` (si no está, `rechazada motivo=sin-merge`, `:118` y `:155`);
+     construye el revert con `merge-tree` y `commit-tree` sin tocar árbol ni
+     índice (`:201` y `:217`; `git/mod.rs:191`; con conflictos, `rechazada
+     motivo=conflicto`, `:204`) con el trailer `Deshace: <merge>` (`:166`)
+     en `actualizar/deshacer` (`huella.rs:44`), que solo crea si no existía
+     (`:61-68`); una `actualizar/deshacer` sin ese trailer es `rechazada
+     motivo=deshacer-existente` (`:190`). Congela la rama de estado con un
+     commit `Congelada-por: <revert>` (`:171`, `:239`), sobre la remota si
+     va por delante (`:274-280`), y la adelanta solo por fast-forward
+     (`:70`; `migrar/historia.rs:354`); si diverge de verdad, `rechazada
+     motivo=estado-diverge` (`:285`). Publica las dos sin borrar ni forzar
+     (`:72-77`, con `migrar/aplicar.rs:297`): un rechazo que la punta real
+     de `origin` (por `ls-remote`, `migrar/aplicar.rs:371-372`,
+     `git/remoto.rs:199-200`) ya contiene cuenta como al día
+     (`migrar/aplicar.rs:316`); si no, `rechazada motivo=no-fast-forward`
+     (`migrar/aplicar.rs:329`). Sale `esperando motivo=pr
+     rama=actualizar/deshacer` (7, `:78-83`) sin `plan=` ni claves del
+     criterio. Todos los rechazos salen con código 3 (`contrato.rs:64`).
 
 5. **Criterio de salida** (CR1), todo medible y sin juicio:
    - misma instantánea `{id → título, estado, dependencias, sprint,
@@ -578,6 +629,11 @@ algo: sin `tareas-json` la migración se niega (código y ficheros cambiados:
    F9-7 deja de depender de F9-6; F4-5 pasa a depender de F9-7; F9-8 pasa a
    depender de F4-5. Antes de migrar OpenDockTrading, sus lectores tienen que
    leer la carpeta fija o `tc2 tareas --json` (punto 8).
+   - *Nota de TASK-201a (2026-12-16, adenda de TASK-171):* el párrafo
+     anterior queda sustituido en lo que dice de los pilotos: el piloto
+     único de la 2.0 es **Topoplanet** (F9-7), que sustituye a
+     OpenDockTrading y a ToolsaWeb; F9-8 (ToolsaWeb) queda descartada (ver
+     «Adenda TASK-171» al final). El texto original se conserva.
 
 ## Divergencias
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-201a/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-201a/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-201a/tarea.md                                    | 27 ++++++++++++++++++++++-----
 3 files changed, 22 insertions(+), 5 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `criterio` (crates/tc2/src/migrar/aplicar.rs:436) ~ `criterio` (crates/tc2/src/importar/fichero.rs:371), `Criterio` (crates/tc2/src/migrar/criterio.rs:170), `criterios` (crates/tc2/src/estimacion/historico.rs:304)

