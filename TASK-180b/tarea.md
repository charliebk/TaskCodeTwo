---
formato: 2
id: "TASK-180b"
titulo: "el check carril impone las puertas del carril (parte b de TASK-180)"
tipo: "fix"
sprint: 0
etiquetas: ["seguimiento-h7"]
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "fix/task-180-publicar-el-check-carril-en-ci"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-09"
actualizado: "2026-12-09"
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
