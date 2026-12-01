# Peticion de revision — TASK-171 (ronda 1)

- Tarea: TASK-171 — F9-0 Rectificar el H9: piloto unico en Topoplanet
- Rama revisada: feature/task-171-f9-0-rectificar-el-h9-piloto-unico-en-to
- Rama base: develop
- Commit revisado (HEAD): 7225fde4ee8f5c246d7610a970b19bb2ca8464ed
- Fecha: 2026-12-01
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-171 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-171/tarea.md
- tareas/03-en-revision/TASK-171/planificacion/
- docs/adr/F1-12-actualizacion-entre-versiones.md
- docs/plan/AMPLIACION-2026-11-14.md
- docs/plan/PLAN-TASKCODE-2.md

## Commits a revisar (git log develop..HEAD)

````
7225fde4 docs(TASK-171): autorrevision
24a8752b docs(TASK-171): piloto unico en Topoplanet, TASK-070 descartada sin fusionar
735ecf4d chore(TASK-171): tarea en curso
````

## Diff completo (git diff develop..HEAD)

````diff
diff --git a/docs/adr/F1-12-actualizacion-entre-versiones.md b/docs/adr/F1-12-actualizacion-entre-versiones.md
index 0168ee32..1e3812ed 100644
--- a/docs/adr/F1-12-actualizacion-entre-versiones.md
+++ b/docs/adr/F1-12-actualizacion-entre-versiones.md
@@ -698,3 +698,7 @@ Este ADR se planificó con un solo rol (arquitectura). Lo que no cubrió:
   Homebrew y del índice de winget el 2026-11-14; pueden cambiar.
 - **`taskctl doctor`** de este repo no se ejecutó en la implementación (la
   tarea pidió no lanzar `taskctl` aquí); queda para el cierre.
+
+## Adenda TASK-171 (2026-12-01)
+
+Revisa la decisión 9 (D3a, orden de pilotos): por decisión de Carlos del 2026-11-28 el piloto único de la 2.0 es Topoplanet (F9-7), que sustituye a OpenDockTrading y a ToolsaWeb; F9-8 (ToolsaWeb) queda descartada sin fusionar nada en F9-7. Se mantiene que el relevo de TaskCodeTwo (F4-5) depende de F9-7. Lo demás del ADR no cambia.
diff --git a/docs/plan/AMPLIACION-2026-11-14.md b/docs/plan/AMPLIACION-2026-11-14.md
index edb2444c..ec80c4cb 100644
--- a/docs/plan/AMPLIACION-2026-11-14.md
+++ b/docs/plan/AMPLIACION-2026-11-14.md
@@ -275,6 +275,8 @@ F4-9 ← F4-7, F3-12 · F8-7 ← F8-1, F3-13.
 ## 5. H9: el último piloto es el propio TaskCodeTwo
 
 > Decidido por Carlos el 2026-11-14. Se añade junto con lo anterior.
+>
+> Revisado el 2026-12-01 (TASK-171): el piloto único es Topoplanet (decisión de Carlos del 2026-11-28); F9-8 (ToolsaWeb) queda descartada y el orden pasa a Topoplanet (F9-7) → TaskCodeTwo (F9-8b) → 2.0.0 (F9-9).
 
 Orden de pilotos en H9: OpenDockTrading (F9-7) → ToolsaWeb (F9-8) →
 **TaskCodeTwo (F9-8b)** → publicar 2.0.0 (F9-9). El relevo de F4-5 pasa
diff --git a/docs/plan/PLAN-TASKCODE-2.md b/docs/plan/PLAN-TASKCODE-2.md
index 3399ef48..f4fa8077 100644
--- a/docs/plan/PLAN-TASKCODE-2.md
+++ b/docs/plan/PLAN-TASKCODE-2.md
@@ -430,11 +430,11 @@ dependencias. Las fases 1 a 9 son tareas de TaskCodeTwo; la 0, del repo TaskCode
 | F9-4b | Prueba nocturna: lote de 10 tareas reales desatendido en un repo de pruebas (RR-18) | Por la mañana: PR del lote, informe y ninguna integración en rojo | F4-8, F9-4 |
 | F9-5 | Prueba de seguridad (PR malicioso, config hostil, inyección en tareas) | Ninguno ejecuta código ni salta una puerta | F6-7 |
 | F9-6 | Auditoría externa repetida con el mismo encargo | Las tres preguntas responden «sí» | F9-4, F9-5 |
-| F9-7 | Piloto: OpenDockTrading actualizado y 10 tareas con la 2.0 | Métricas frente a la 0.16 | F9-2 |
-| F9-8 | ToolsaWeb actualizado y 10 tareas con la 2.0 | Minutos de verificación repetidos ≈ 0 | F9-7, F4-5 |
-| F9-8b | Piloto final: TaskCodeTwo actualizado a la 2.0 completa con `taskctl actualizar` y 10 tareas suyas trabajadas con ella, incluida al menos una en paralelo por dos personas o agentes | Sin pérdida de tareas ni historial; métricas frente a ToolsaWeb y OpenDockTrading; lo que falle bloquea la 2.0.0 | F9-8, F4-5 |
+| F9-7 | Piloto único: Topoplanet actualizado y 10 tareas con la 2.0 (sustituye a OpenDockTrading y ToolsaWeb, decisión de Carlos del 2026-11-28) | Métricas frente a la 0.16 | F9-2 |
+| F9-8 | ~~ToolsaWeb actualizado y 10 tareas con la 2.0~~ — descartada el 2026-12-01 (TASK-171): el piloto único es Topoplanet; no se fusiona nada en F9-7 | — | — |
+| F9-8b | Piloto final: TaskCodeTwo actualizado a la 2.0 completa con `taskctl actualizar` y 10 tareas suyas trabajadas con ella, incluida al menos una en paralelo por dos personas o agentes | Sin pérdida de tareas ni historial; métricas frente al piloto de Topoplanet (F9-7) y la 0.16; lo que falle bloquea la 2.0.0 | F9-7, F4-5 |
 | F9-9a | Prueba de instalación en máquinas limpias (Windows, macOS, Linux) por ejecutable, por la línea de internet y por el marketplace | Primera tarea hecha en 15 min desde cero en cada sistema | F2-11, F8-5 |
-| F9-9 | Publicar 2.0.0 (ejecutables, instaladores y plugin en el marketplace) | Changelog, guía de actualización y release | F9-6..8, F9-8b, F9-9a, F9-10 |
+| F9-9 | Publicar 2.0.0 (ejecutables, instaladores y plugin en el marketplace) | Changelog, guía de actualización y release | F9-6, F9-7, F9-8b, F9-9a, F9-10 |
 | F9-10 | Desinstalación limpia de TaskCode 0.16 en la máquina y en los proyectos (plugin, status line, hooks, ficheros de estado bajo `.git`, `logs/`, caché del marketplace), tras actualizar o sin hacerlo, con `--simular` (RR-16) | En una máquina y un proyecto con la 0.16 no queda rastro de ella; las tareas y su historial se conservan | F9-2, F1-12 |
 
 ### Fase 10 — Memoria del proyecto (RR-20)
@@ -494,8 +494,8 @@ motivo en [AMPLIACION-2026-11-16](AMPLIACION-2026-11-16.md).
   aprobación de una persona, en GitHub y en GitLab.
 - Dos personas trabajan a la vez sin conflictos de IDs, estado ni ficheros
   generados; el roadmap no toca la verificación.
-- ToolsaWeb y OpenDockTrading actualizados con `taskctl actualizar`, sin perder
-  tareas, dependencias ni historial.
+- Topoplanet actualizado con `taskctl actualizar`, sin perder tareas,
+  dependencias ni historial (piloto único desde el 2026-12-01, TASK-171).
 - Cero verificaciones repetidas sobre el mismo SHA.
 - Un lote nocturno de 10 tareas acaba en un único PR revisable por la mañana.
 - Durante cada tarea se ven en el terminal las fases que faltan y el tiempo estimado.
@@ -516,8 +516,8 @@ motivo en [AMPLIACION-2026-11-16](AMPLIACION-2026-11-16.md).
 3. Fase 2 → Fase 3 → Fase 4. En paralelo, F5-1 (workflow de verificación) y
    F6-1 (identidades), que no dependen del núcleo.
 4. **F4-5: relevo**, TaskCodeTwo pasa a la 2.0 (requiere F9-2).
-5. Fases 6–8, y la Fase 9 al final, con el piloto en OpenDockTrading antes que
-   ToolsaWeb.
+5. Fases 6–8, y la Fase 9 al final, con el piloto único en Topoplanet
+   (ToolsaWeb descartada el 2026-12-01, TASK-171).
 6. ~~**Fase 10** (memoria del proyecto)~~ — descartada el 2026-11-16 (TASK-113): F1-19 → F10-1 → F10-2 y F10-3 → resto;
    el conversor de tareas va pronto para medir con datos reales antes de la IA.
````

## Excluido del diff (8 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/00-planificadas/TASK-069/tarea.md                                                  | 12 +++++++-----
 tareas/00-planificadas/TASK-070/tarea.md                                                  | 33 ---------------------------------
 tareas/00-planificadas/TASK-072/tarea.md                                                  |  6 +++---
 tareas/00-planificadas/TASK-092/tarea.md                                                  |  8 ++++----
 tareas/{01-en-diseno => 02-en-curso}/TASK-171/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-171/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-171/tarea.md                                    |  8 +++++++-
 tareas/ROADMAP.md                                                                         |  2 +-
 8 files changed, 22 insertions(+), 47 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

