# Peticion de revision — TASK-093a (ronda 1)

- Tarea: TASK-093a — proyecto, puerta y simular (parte a de TASK-093)
- Rama revisada: feature/task-093-f9-10-desinstalacion-limpia-de-taskcode
- Rama base: develop
- Commit revisado (HEAD): b3cb5637f08a96d68ec2f7dadd0f91086cc6a62b
- Fecha: 2026-12-18
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-093a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-093a/tarea.md
- tareas/03-en-revision/TASK-093a/planificacion/
- docs/adr/F1-12-actualizacion-entre-versiones.md
- docs/distribucion/instalar.md
- docs/referencia.en.md
- docs/referencia.md

## Commits a revisar (git log develop..HEAD)

````
b3cb5637 docs(TASK-093a): resultado y autorrevision
ebf1ef8d docs(TASK-093a): desinstalar --taskcode en instalar.md y el No verificado de F1-12
78c7a6d0 feat(TASK-093a): desinstalar --taskcode --proyecto --desde con la puerta del informe
16ae98d3 test(TASK-093a): mover las fixtures del proyecto migrado a tests/comun/migrado.rs
775411dd refactor(TASK-093a): unificar el dueno taskcode-016 en DUENO_TASKCODE
7f37ad8e refactor(TASK-093a): partir el informe sin perdida en calculo y presentacion
c8dc51a0 chore(TASK-093a): tarea en curso
````

## Diff de tu dominio (4 fichero(s) de 17; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/adr/F1-12-actualizacion-entre-versiones.md b/docs/adr/F1-12-actualizacion-entre-versiones.md
index 1c43e93d..b102750f 100644
--- a/docs/adr/F1-12-actualizacion-entre-versiones.md
+++ b/docs/adr/F1-12-actualizacion-entre-versiones.md
@@ -1235,9 +1235,12 @@ Ejecutado el 2026-12-17, solo lectura.
   `.taskcode/doctor-deploy.yml`; sus hooks viven en el plugin; la status line
   la pone `taskctl doctor` en `~/.claude/settings.json` (hoy esta máquina
   tiene otra, `echo TASK-110 ...`, de una prueba).
-- **No verificado**: que la desinstalación de la 0.16 borre `.git/taskcode/`.
-  Ni `tc2 desinstalar --proyecto` (`desinstalar/proyecto.rs`: lo de la 0.16
-  se lista y se conserva) ni `taskctl` 0.22 tienen una orden que lo borre; el
-  riesgo real es reclonar o limpiar el clon. Tampoco se ha ejecutado `tc2`
+- **Verificado en tests (TASK-093a)**: `tc2 desinstalar --taskcode --proyecto
+  --desde <sha>` (`desinstalar/taskcode.rs`) borra `.git/taskcode/` solo con
+  el informe sin pérdida de `<sha>` en verde y fichero a fichero si sus bytes
+  son los de su copia en `legado/git-taskcode/`; uno cambiado tras migrar se
+  conserva y bloquea. Sigue sin ejecutarse sobre un proyecto real; el riesgo
+  de reclonar o limpiar el clon antes de migrar no cambia. Tampoco se ha
+  ejecutado `tc2`
   sobre una tarea con `legado:`: su lectura sale del código (fila de tipos).
 
diff --git a/docs/distribucion/instalar.md b/docs/distribucion/instalar.md
index 3e4ed9f2..4587fb08 100644
--- a/docs/distribucion/instalar.md
+++ b/docs/distribucion/instalar.md
@@ -149,6 +149,7 @@ tc2 desinstalar --proyecto             # worktrees, .git/taskcodetwo/, exclude
 tc2 desinstalar --proyecto --config --borrar-tareas taskcodetwo/tareas
 tc2 desinstalar --maquina --simular
 tc2 desinstalar --maquina
+tc2 desinstalar --taskcode --proyecto --desde <sha> --simular   # lo de TaskCode
 ```
 
 - **Salida**: una línea por acción, `accion ruta=... clase=... dueno=...
@@ -197,7 +198,7 @@ tc2 desinstalar --maquina
   del gestor: `npm uninstall -g taskcodetwo`, `brew uninstall taskcodetwo`,
   `winget uninstall taskcodetwo`, `scoop uninstall taskcodetwo` o `cargo
   uninstall tc2`); y nada de la 0.16 (`taskctl`, `taskcode-plugin`, su status
-  line, `.git/taskcode/`), que desinstala F9-10.
+  line, `.git/taskcode/`), que desinstala F9-10 con `--taskcode` (abajo).
 - **Qué quita `--proyecto`**: el worktree de la rama de estado (`tareas/`) y
   los de tarea (`.taskcodetwo/worktrees/<id>`), con sus registros;
   `.git/taskcodetwo/` (cerrojo, caché de identidad, índices temporales) y las
@@ -217,6 +218,29 @@ tc2 desinstalar --maquina
   decida la persona. Si la rama local tiene commits que el remoto no tiene,
   la línea lleva `motivo=adelantada-del-remoto sha=<sha>` y stderr dice cómo
   recuperarlos (`git branch taskcodetwo/tareas <sha>`).
+- **Lo de TaskCode (0.16 a 0.2x) en un proyecto migrado** (F9-10,
+  TASK-093a): `tc2 desinstalar --taskcode --proyecto --desde <sha>
+  [--simular]`, con `<sha>` la base de la migración (la de `tc2 actualizar
+  --informe --desde <sha>`). Con `--taskcode` el plan solo tiene lo de
+  TaskCode. Solo procede con el informe sin pérdida en verde: si no
+  (`perdidos`, `sin-migracion`, `sin-origen`, `desde`...), una sola línea
+  `clase=informe ... motivo=<motivo>` y `rechazada` (3) sin tocar nada,
+  también con `--simular`. En verde, cada línea dice el tipo de su dato
+  (`dato=legado|regenerado|del-proyecto`) y, si está en el legado, dónde
+  (`a=<commit de la migración>:<ruta en la rama de estado>`). Borra cada
+  fichero de `.git/taskcode/` igual a su copia del legado, solo si sus
+  bytes no han cambiado desde el plan, `cadena.lock` (`dato=regenerado`) y
+  sus carpetas si quedan vacías; uno que cambió tras migrar (o que el
+  informe no comparó) se conserva y bloquea (`motivo=cambiado-tras-migrar`).
+  `logs/` y `.claude/` son del proyecto y se quedan. Lo versionado de tipo
+  legado del commit actual (`docs/BOARD.md`, `docs/INDEX.md`,
+  `docs/METRICAS.md`, `docs/registro-puertas.md`, `docs/doctor-deploy/**`,
+  `.taskcode/doctor-deploy.yml`) sale `decision=persona` con `orden=git rm
+  -- '<ruta>'` si es igual a su copia del legado (si no,
+  `conserva motivo=distinto-del-legado`): `tc2` no escribe en `develop`. No
+  toca la rama de estado, `develop` ni la config de formato 2. La parte de
+  la máquina (plugin, status line, PATH) es de TASK-093b: hasta entonces
+  `--taskcode --maquina` da `uso`.
 - **Uso**: `--config` y `--borrar-tareas` sin `--proyecto` dan `uso` (2), y
   otro nombre de rama en `--borrar-tareas`, también. Con `--maquina
   --proyecto` fuera de un repo sale `rechazada motivo=no-es-repo` sin hacer
diff --git a/docs/referencia.en.md b/docs/referencia.en.md
index d0538ece..8a04c834 100644
--- a/docs/referencia.en.md
+++ b/docs/referencia.en.md
@@ -141,7 +141,7 @@ tc2 descartar [--json] TASK-NNN "<reason>"
 Removes tc2 from the machine or the project; with --simular it only shows the plan.
 
 ```text
-tc2 desinstalar (--maquina | --proyecto) [--simular] [--config] [--borrar-tareas <branch>] [--json]; --config and --borrar-tareas only with --proyecto
+tc2 desinstalar (--maquina | --proyecto) [--simular] [--config] [--borrar-tareas <branch>] [--json]; --config and --borrar-tareas only with --proyecto. What TaskCode (0.16 to 0.2x) left: desinstalar --taskcode --proyecto --desde <sha> [--simular] [--json]
 ```
 
 ## doctor
diff --git a/docs/referencia.md b/docs/referencia.md
index 96cd4e05..767cdf27 100644
--- a/docs/referencia.md
+++ b/docs/referencia.md
@@ -141,7 +141,7 @@ tc2 descartar [--json] TASK-NNN "<motivo>"
 Quita tc2 de la maquina o del proyecto; con --simular solo muestra el plan.
 
 ```text
-tc2 desinstalar (--maquina | --proyecto) [--simular] [--config] [--borrar-tareas <rama>] [--json]; --config y --borrar-tareas solo con --proyecto
+tc2 desinstalar (--maquina | --proyecto) [--simular] [--config] [--borrar-tareas <rama>] [--json]; --config y --borrar-tareas solo con --proyecto. Lo de TaskCode (0.16 a 0.2x): desinstalar --taskcode --proyecto --desde <sha> [--simular] [--json]
 ```
 
 ## doctor
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-093a/tarea.md                                                     | 59 -----------------------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-093a/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-093a/planificacion/plan-final.md                 |  0
 tareas/02-en-curso/TASK-093a/tarea.md                                                      | 84 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 84 insertions(+), 59 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `puerta` (crates/tc2/src/desinstalar/taskcode.rs:48) ~ `Puerta` (crates/tc2/src/plataforma/puertas.rs:177), `puertas` (crates/tc2/src/init/aplicar.rs:62), `puertas` (crates/tc2/src/init/inventario.rs:863) y 2 mas
- `borra` (crates/tc2/src/desinstalar/taskcode.rs:56) ~ `Borrar` (crates/tc2/src/actualizar_cli.rs:603), `borrar` (crates/tc2/src/progreso/fichero.rs:226), `borrar` (crates/tc2/src/progreso/lote.rs:278) y 2 mas
- `tipo_de` (crates/tc2/src/desinstalar/taskcode.rs:65) ~ `tipo_de` (crates/tc2/tests/hallazgos.rs:769)
- `diagnostico` (crates/tc2/src/desinstalar/taskcode.rs:73) ~ `diagnostico` (crates/tc2/src/contrato.rs:130), `diagnostico_en` (crates/tc2/src/contrato.rs:219)
- `git_taskcode` (crates/tc2/src/desinstalar/taskcode.rs:122) ~ `git_taskcode` (crates/tc2/tests/actualizar_proyecto.rs:1077)
- `versionados` (crates/tc2/src/desinstalar/taskcode.rs:190) ~ `versionado` (crates/tc2/src/confianza/cierre.rs:121)
- `Local` (crates/tc2/src/migrar/informe.rs:330) ~ `Local` (crates/tc2/src/estado/lectura.rs:239), `local` (crates/tc2/src/hallazgos/mod.rs:2068), `Local` (crates/tc2/src/migrar.rs:491)
- `Veredicto` (crates/tc2/src/migrar/informe.rs:343) ~ `Veredicto` (crates/tc2/src/desinstalar/maquina.rs:364), `Veredicto` (crates/tc2/src/hallazgos/mod.rs:1531), `veredicto` (crates/tc2/src/hallazgos/mod.rs:1676) y 4 mas
- `evaluar` (crates/tc2/src/migrar/informe.rs:371) ~ `evaluar` (crates/tc2/src/migrar/criterio.rs:248), `evaluar` (crates/tc2/src/migrar/recuperar.rs:314), `evaluar` (crates/tc2/src/plataforma/puertas.rs:71)
- `informe` (crates/tc2/src/migrar/informe.rs:458) ~ `informe` (crates/tc2/src/config/mod.rs:439), `Informe` (crates/tc2/src/contrato.rs:90), `informe` (crates/tc2/src/descarga.rs:157) y 11 mas

