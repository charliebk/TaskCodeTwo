---
id: TASK-093b
titulo: "maquina (parte b de TASK-093)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: planificada
plan_aprobado: false
rama: feature/task-093-f9-10-desinstalacion-limpia-de-taskcode
asignado_a: null
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-18
actualizado: 2026-12-18
dependencias: [TASK-093a]
---
## Objetivo

Parte b del troceo de TASK-093 (F9-10 Desinstalacion limpia de TaskCode 0.16), partes TASK-093a, TASK-093b en la rama feature/task-093-f9-10-desinstalacion-limpia-de-taskcode.

TASK-093b (120 min): paso 4 (plugin, cache del marketplace, status line, hooks, PATH) y la unificacion de `nombra`/`plugins()`. Mitad de maquina de C1; test T2. Depende de 093a.

## Criterios de aceptacion
- [ ] En una maquina con la 0.16, `tc2 desinstalar --016 --maquina` no deja rastro de ella: el plugin y la cache del marketplace salen como orden para la persona, la status line de `taskctl` se quita sin poner otra, los hooks con `taskctl` se avisan y la entrada de `taskctl` del PATH de usuario se quita, con test
