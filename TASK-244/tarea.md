---
formato: 2
id: "TASK-244"
titulo: "F11-9a Bandeja Pendiente de ti en tc2 panel --json"
tipo: "feature"
sprint: 11
etiquetas: ["panel"]
complejidad: "media"
carril: "funcionalidad"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "feature/task-244-f11-9a-bandeja-pendiente-de-ti-en-tc2"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M05", "S02", "S05", "S14"], senales: ["puertas-seguridad:palabra:merge", "puertas-seguridad:palabra:puerta"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M05"], senales: ["puertas-seguridad:palabra:merge", "puertas-seguridad:palabra:puerta"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M05", "S09", "S11", "S12", "S14"], senales: ["puertas-seguridad:palabra:merge", "puertas-seguridad:palabra:puerta"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/auto/fase.rs", "desviacion:crates/tc2/src/auto/mod.rs", "desviacion:crates/tc2/src/panel/mod.rs", "desviacion:docs/adr/F11-1-panel-web.md"]}
estimacion:
  calculada: "2026-12-21T20:34:08Z"
  nivel: "carril+complejidad"
  n: 5
  por_fase: {implementacion: [70, 74], rondas: [0, 0], cierre: [49, 60]}
  total: [130, 169]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-21"
actualizado: "2026-12-22"
dependencias: ["TASK-240"]
---
## Objetivo

Parte a de la TASK-223 (troceada por la regla de una hora; plan en tareas/TASK-223/planificacion/plan-final.md, seccion Troceo, Parte a): la bandeja de tareas que esperan a la persona (puertas approve y merge-pr), solo lectura.

## Criterios de aceptacion

- [ ] tc2 panel --json trae pendiente_de_ti con exactamente las tareas en puerta approve y merge-pr de la rama de estado (test)
- [ ] La bandeja reutiliza auto::fase::Paso::Puerta, sin un segundo clasificador (Regla 4D)
- [ ] El contrato v1 solo crece de forma aditiva: no cambia ni quita campos existentes (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — 22e3ebec: helper buscado (auto::fase::Paso::Puerta, paso_de, informe_del_commit), usos buscados (puerta_de reexportada, sin segundo clasificador de approve), criterios citados C1-C3, 4 tests mutados (4 en rojo)
- 4D ronda 2 — aa07b958: helper buscado (plan_redactado y rama_de_tarea extraidos en auto), usos buscados (auto::paso, panel::puertas_de, es_esqueleto en plan/aprobar), criterios citados (R1-dup, R1-desde, R1-esqueleto), 2 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-21T19:37:09Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T19:38:16Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-21T20:34:08Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-22T01:10:30Z | review | automatico | agente | 0.1.0-rc.1 |
