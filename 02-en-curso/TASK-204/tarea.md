---
id: TASK-204
titulo: "E2E de la revision IA con las revisoras de TaskCodeTwo (criterio 2 de TASK-202b)"
tipo: fix
sprint: 9
etiquetas: [ci]
complejidad: simple
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-204-revision-ia-con-taskcodetwo-privado-cred
asignado_a: agente-claude
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 809792
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-15
actualizado: 2026-12-15
dependencias: [TASK-202b]
---
## Objetivo

Reformulada el 2026-12-15 por decision de Carlos. Se probo TaskCodeTwo privado y la cuenta es GitHub Free: en privado GitHub desactiva rulesets y proteccion de ramas (F1-5) y, en el E2E, el entorno `revisor` con sus secretos (API: «Upgrade to GitHub Pro or make this repository public»). Carlos decide volver TaskCodeTwo a publico; las skills revisoras se publican con su LICENSE propietaria (Source Available). Ya no hace falta credencial: esta tarea queda en el criterio 2 que TASK-202b traslado aqui. Subir develop con TASK-202a/b, fijar el llamador del repo E2E al SHA nuevo (sin entradas `plugin-*`) y demostrar con un PR real que `preparar` lee las revisoras de `tc2-src/plugin`.

## Criterios de aceptacion
- [ ] TaskCodeTwo de nuevo publico (API: `visibility` PUBLIC; sin rulesets ni proteccion de ramas, como antes del cambio) y develop con TASK-202a/b en GitHub
- [ ] Run real del E2E con el llamador al SHA nuevo: `preparar` en verde; `resumen.txt` con `taskcodetwo:rust-wasm-reviewer`, sin `taskcode-plugin:` ni `no-instalado`; `detalle.json` con `skill` bajo `tc2-src/plugin/skills`; cada `prompts/<i>.md` con un fragmento de «Que se revisa» igual al de `git show <sha>:plugin/skills/...`; citado en el Resultado

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-15T16:05:28Z | plan | automatico | persona | 0.22.0 |
| 2026-12-15T16:11:54Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-15T16:11:56Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-15T16:11:54Z | diseno | agente:a2cdb91bf7b5c0182,a2976f176f550c5ae,a67b09b3f282172fc | 44 | 142339 | 645138 | 22271 | 32 | 809792 | - | - |
