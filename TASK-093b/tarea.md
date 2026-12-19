---
formato: 2
id: "TASK-093b"
titulo: "maquina (parte b de TASK-093)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-093-f9-10-desinstalacion-limpia-de-taskcode"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-18"
actualizado: "2026-12-18"
dependencias: ["TASK-093a", "TASK-219"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-093 (F9-10 Desinstalacion limpia de TaskCode 0.16), partes TASK-093a, TASK-093b en la rama feature/task-093-f9-10-desinstalacion-limpia-de-taskcode.

TASK-093b (120 min): paso 4 (plugin, cache del marketplace, status line, hooks, PATH) y la unificacion de `nombra`/`plugins()`. Mitad de maquina de C1; test T2. Depende de 093a.

Estrategia de Carlos (2026-12-18, patron estrangulador; ver docs/plan/PLAN-CIERRE.md): va al final, cuando todos los proyectos de Carlos esten migrados (TASK-219): CivilBoots y este mismo repo usaban TaskCode legacy y quitarlo de la maquina antes los dejaria sin herramienta. La opcion es `--taskcode`, no `--016` (TaskCode legacy va por la 0.23). La ejecucion real sobre la maquina la decide siempre Carlos.


## Criterios de aceptacion
- [ ] En una maquina con la 0.16, `tc2 desinstalar --taskcode --maquina` no deja rastro de ella: el plugin y la cache del marketplace salen como orden para la persona, la status line de `taskctl` se quita sin poner otra, los hooks con `taskctl` se avisan y la entrada de `taskctl` del PATH de usuario se quita, con test
- [ ] `tc2 desinstalar --taskcode --maquina` se niega (rechazada, sin tocar nada) mientras quede en la maquina algun proyecto con TaskCode legacy sin migrar, y los nombra, con test
