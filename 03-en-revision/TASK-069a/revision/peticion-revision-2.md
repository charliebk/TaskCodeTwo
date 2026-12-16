# Peticion de revision — TASK-069a (ronda 2)

- Tarea: TASK-069a — Topoplanet migrado de verdad (parte a de TASK-069)
- Rama revisada: feature/task-069-f9-7-piloto-topoplanet-actualizado
- Rama base: develop
- Commit revisado (HEAD): baefc843a9b268d91f31f42575b485f51a7896fb
- Fecha: 2026-12-16
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-069a (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 073d2cfe1ddda18fec755c09ff8aa2dea4d2f56e (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (4 hallazgo(s)))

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
informe de esta ronda (informe-revision-2.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-069a/tarea.md
- tareas/03-en-revision/TASK-069a/planificacion/
- docs/adr/F1-12-actualizacion-entre-versiones.md

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 1 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | tareas/03-en-revision/TASK-069a/tarea.md | informe-revision-1.md |
| IMP-2 | IMPORTANTE | corregido | docs/adr/F1-12-actualizacion-entre-versiones.md | informe-revision-1.md |

## Commits a revisar (git log 073d2cfe1ddda18fec755c09ff8aa2dea4d2f56e..HEAD)

````
baefc843 chore(TASK-069a): ronda 1, IMP-1 e IMP-2 corregidos
6e42efa1 docs(TASK-069a): adenda F1-12 con el panel y doctor completos (revision ronda 1)
ed4f1fbf chore(TASK-069a): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 073d2cfe1ddda18fec755c09ff8aa2dea4d2f56e..HEAD)

````diff
diff --git a/docs/adr/F1-12-actualizacion-entre-versiones.md b/docs/adr/F1-12-actualizacion-entre-versiones.md
index 25aecfa0..ed9e04e5 100644
--- a/docs/adr/F1-12-actualizacion-entre-versiones.md
+++ b/docs/adr/F1-12-actualizacion-entre-versiones.md
@@ -893,11 +893,11 @@ Revisa la decisión 9 (D3a, orden de pilotos): por decisión de Carlos del 2026-
 - `--simular --config .taskcode/config-2.yml --inventario <fuera del repo>` como guardian: `huecos-bloqueantes=0 precondiciones=0`; `--simular --config` repetido dos veces con el mismo `plan=`.
 - `--plan 3298123e...7572 --config .taskcode/config-2.yml` (25 min): `actualizar esperando motivo=pr ... tareas=1200/1200 formato2=1200/1200 diferencias=0 roadmap=iguales merge-base=ninguna historia=1200/1200 follow=1200/1200`; publico `taskcodetwo/tareas` (19050dc) y `actualizar/formato-2` (321692d) sin force.
 - PR #1 mergeado por Carlos con merge commit (80a9f67, segundo padre 321692d: lo que busca `--deshacer`), con CI verde en ubuntu y windows y la rama de estado montada (`Fichas: 1200 ... 0 fallo(s)`). PR #2 borro `config-2.yml` (feff595), CI verde.
-- Despues: 1200 TASK-* en `origin/taskcodetwo/tareas` = 1200 carpetas 0.16 del primer padre (mismos nombres); el panel cuenta lo mismo (69 terminadas, 1131 pendientes, tokens y horas iguales); stash de Carlos intacto; `doctor`: `entorno config ok`.
+- Despues: 1200 TASK-* en `origin/taskcodetwo/tareas` = 1200 carpetas 0.16 del primer padre (mismos nombres); el panel cuenta lo mismo (69 terminadas, 1131 pendientes, tokens y horas iguales); stash de Carlos intacto; `doctor`: `entorno config ok` (formato 2), con un fallo de la maquina, no del repo (plugin `taskcodetwo` sin instalar, `tc2 doctor --recursos`). Con el worktree de estado completo (ver A) el panel muestra tambien los mismos hitos (M0 a H21) y la misma siguiente lista (TASK-022, 1121 listas).
 
 Lo que queda abierto:
 
 - **Puertas (D2a)**: en un repo privado con cuenta gratuita GitHub no deja rulesets (`403 Upgrade to GitHub Pro or make this repository public`) ni, segun su documentacion, entornos con secretos; `init --aplicar-puertas` se negaria (`motivo=plan`) y `doctor` queda en `aviso motivo=plan`. Carlos decidio aceptarlo (sin gasto, repo privado): en Topoplanet no hay puertas impuestas ni revision IA en CI. Las puertas reales siguen probadas solo en el repo E2E publico.
-- **Hallazgos**: (A) cambiar a un `develop` anterior a la migracion con el worktree `tareas/` montado pisa sus ficheros (borro `ROADMAP.md`, recuperado identico); (B) el panel propio de Topoplanet pone el coste a 0 con el formato 2 (lee `modelo_sugerido`, que pasa a `roles.implementacion.modelo`); (C, D) `doctor` avisa de `exclude`, `gitignore` y `versionar` aunque estan. Quedan para revisar en la parada tras TASK-069.
+- **Hallazgos**: (A) cambiar a un `develop` anterior a la migracion con el worktree `tareas/` montado pisa sus ficheros (borro `ROADMAP.md`, recuperado identico; mientras falto, el panel perdio los hitos y la lista de siguientes); (B) el panel propio de Topoplanet pone el coste a 0 con el formato 2 (lee `modelo_sugerido`, que pasa a `roles.implementacion.modelo`); (C, D) `doctor` avisa de `exclude`, `gitignore` y `versionar` aunque estan. Quedan para revisar en la parada tras TASK-069.
 - `--deshacer` sobre GitHub real no se ha ejecutado (no hizo falta).
````

## Excluido del diff (6 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 073d2cfe1ddda18fec755c09ff8aa2dea4d2f56e..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/02-en-curso/TASK-069a/tarea.md                                                        |  77 -------------------------------------------------------------
 tareas/{02-en-curso => 03-en-revision}/TASK-069a/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-069a/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-069a/revision/informe-revision-1.md                               |  34 +++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-069a/revision/peticion-revision-1.md                              |  98 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-069a/tarea.md                                                     | 124 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 6 files changed, 256 insertions(+), 77 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

