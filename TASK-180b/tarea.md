---
formato: 2
id: "TASK-180b"
titulo: "el check carril impone las puertas del carril (parte b de TASK-180)"
tipo: "fix"
sprint: 0
etiquetas: ["seguimiento-h7"]
complejidad: null
carril: "fix"
estado: "descartada"
motivo: "Troceada por decision de Carlos (2026-12-19) en TASK-235 (a), TASK-236 (b) y TASK-237 (c, tras TASK-205), segun la seccion Troceo de su plan"
plan_aprobado: false
rama: "fix/task-180-publicar-el-check-carril-en-ci"
asignado_a: null
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M03", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:palabra:aprobacion", "puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:firma", "puertas-seguridad:palabra:puerta", "puertas-seguridad:palabra:seguridad", "puertas-seguridad:palabra:workflow"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M03"], senales: ["puertas-seguridad:palabra:aprobacion", "puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:firma", "puertas-seguridad:palabra:puerta", "puertas-seguridad:palabra:seguridad", "puertas-seguridad:palabra:workflow"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-09"
actualizado: "2026-12-20"
dependencias: ["TASK-180a"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-180 (publicar el check carril en CI), partes TASK-180a, TASK-180b en la rama fix/task-180-publicar-el-check-carril-en-ci.

El workflow de la parte a deja de publicar verde sin mas: con el carril
efectivo, exige la aprobacion del plan en funcionalidad y riesgo alto
(minimo 2 personas en riesgo alto, D4a/D6a), `revision-ia` en hotfix y sale
en rojo con el motivo si falta alguna.

Nota de TASK-180a (decision de Carlos, 2026-12-09): TaskCodeTwo no llama aun al reutilizable `carril.yml`; su llamador `pull_request_target` (el de `docs/ci/carril.md`) va con la migracion de su `.taskcode/config.yml` a la 2.0, que hoy tc2 rechaza.

Aparcada por decision de Carlos (2026-12-09): pasa de la hora y abre dos decisiones de seguridad. Al retomarla:
- D6a (riesgo alto con 2 o mas personas: firmante del plan distinto del aprobador del PR) exige leer las reviews del PR con `pull-requests: read`, que el lint de lista blanca no admite hoy.
- El hotfix exige `revision-ia` en verde, que llega despues de `carril`: hay que relanzar `carril` al terminar `revision-ia` (p. ej. `workflow_run`), otro evento que el lint no admite.
- La aprobacion del plan por un firmante de la lista solo lee la rama de estado: se puede hacer sola, como primera parte.

## Criterios de aceptacion
- [ ] el check carril sale en rojo en funcionalidad o riesgo alto sin la aprobacion del plan
- [ ] el check carril sale en rojo en un hotfix sin revision-ia verde
- [ ] con las puertas cumplidas el check carril sale en verde

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-19T23:21:03Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T00:47:49Z | descartar | automatico | agente | 0.1.0-rc.1 |
