# Peticion de revision — TASK-069a (ronda 1)

- Tarea: TASK-069a — Topoplanet migrado de verdad (parte a de TASK-069)
- Rama revisada: feature/task-069-f9-7-piloto-topoplanet-actualizado
- Rama base: develop
- Commit revisado (HEAD): 073d2cfe1ddda18fec755c09ff8aa2dea4d2f56e
- Fecha: 2026-12-16
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-069a (criterios de aceptacion y plan)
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
informe de esta ronda (informe-revision-1.md), sin borrar la
peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-069a/tarea.md
- tareas/03-en-revision/TASK-069a/planificacion/
- docs/adr/F1-12-actualizacion-entre-versiones.md

## Commits a revisar (git log develop..HEAD)

````
073d2cfe chore(TASK-069a): resultado y autorrevision
8bbf63d0 docs(TASK-069a): adenda F1-12, RR-13 sobre Topoplanet real en GitHub
7d675fbf chore(TASK-069a): tarea en curso
````

## Diff completo (git diff develop..HEAD)

````diff
diff --git a/docs/adr/F1-12-actualizacion-entre-versiones.md b/docs/adr/F1-12-actualizacion-entre-versiones.md
index ed74f833..25aecfa0 100644
--- a/docs/adr/F1-12-actualizacion-entre-versiones.md
+++ b/docs/adr/F1-12-actualizacion-entre-versiones.md
@@ -884,3 +884,20 @@ Este ADR se planificó con un solo rol (arquitectura). Lo que no cubrió:
 ## Adenda TASK-171 (2026-12-01)
 
 Revisa la decisión 9 (D3a, orden de pilotos): por decisión de Carlos del 2026-11-28 el piloto único de la 2.0 es Topoplanet (F9-7), que sustituye a OpenDockTrading y a ToolsaWeb; F9-8 (ToolsaWeb) queda descartada sin fusionar nada en F9-7. Se mantiene que el relevo de TaskCodeTwo (F4-5) depende de F9-7. Lo demás del ADR no cambia.
+
+## Adenda TASK-069a (2026-12-16): RR-13 sobre Topoplanet real en GitHub
+
+`tc2 actualizar` se ejecuto sobre el Topoplanet real (charliebk/topoplanet, privado, cuenta gratuita), con `tc2` 0.1.0-rc.1:
+
+- Preparacion con la 0.16 en Topoplanet: TASK-1175a-c y TASK-1176 (panel, `comprobar fichas` y CI leen las dos formas y montan `taskcodetwo/tareas`), TASK-1177a-b (`comprobar puerta --perfil`; config de formato 2 en `.taskcode/config-2.yml`) y TASK-1178 (los tests de muestra no dependen de la config viva: el `--simular` destapo que el PR de migracion habria salido en rojo).
+- `--simular --config .taskcode/config-2.yml --inventario <fuera del repo>` como guardian: `huecos-bloqueantes=0 precondiciones=0`; `--simular --config` repetido dos veces con el mismo `plan=`.
+- `--plan 3298123e...7572 --config .taskcode/config-2.yml` (25 min): `actualizar esperando motivo=pr ... tareas=1200/1200 formato2=1200/1200 diferencias=0 roadmap=iguales merge-base=ninguna historia=1200/1200 follow=1200/1200`; publico `taskcodetwo/tareas` (19050dc) y `actualizar/formato-2` (321692d) sin force.
+- PR #1 mergeado por Carlos con merge commit (80a9f67, segundo padre 321692d: lo que busca `--deshacer`), con CI verde en ubuntu y windows y la rama de estado montada (`Fichas: 1200 ... 0 fallo(s)`). PR #2 borro `config-2.yml` (feff595), CI verde.
+- Despues: 1200 TASK-* en `origin/taskcodetwo/tareas` = 1200 carpetas 0.16 del primer padre (mismos nombres); el panel cuenta lo mismo (69 terminadas, 1131 pendientes, tokens y horas iguales); stash de Carlos intacto; `doctor`: `entorno config ok`.
+
+Lo que queda abierto:
+
+- **Puertas (D2a)**: en un repo privado con cuenta gratuita GitHub no deja rulesets (`403 Upgrade to GitHub Pro or make this repository public`) ni, segun su documentacion, entornos con secretos; `init --aplicar-puertas` se negaria (`motivo=plan`) y `doctor` queda en `aviso motivo=plan`. Carlos decidio aceptarlo (sin gasto, repo privado): en Topoplanet no hay puertas impuestas ni revision IA en CI. Las puertas reales siguen probadas solo en el repo E2E publico.
+- **Hallazgos**: (A) cambiar a un `develop` anterior a la migracion con el worktree `tareas/` montado pisa sus ficheros (borro `ROADMAP.md`, recuperado identico); (B) el panel propio de Topoplanet pone el coste a 0 con el formato 2 (lee `modelo_sugerido`, que pasa a `roles.implementacion.modelo`); (C, D) `doctor` avisa de `exclude`, `gitignore` y `versionar` aunque estan. Quedan para revisar en la parada tras TASK-069.
+- `--deshacer` sobre GitHub real no se ha ejecutado (no hizo falta).
+
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-069a/tarea.md                                                     | 55 -------------------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-069a/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-069a/planificacion/plan-final.md                 |  0
 tareas/02-en-curso/TASK-069a/tarea.md                                                      | 77 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 77 insertions(+), 55 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

