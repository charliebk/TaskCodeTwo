---
formato: 2
id: "TASK-253"
titulo: "orden tc2 dependencias con persona exigida (parte c de TASK-250)"
tipo: "feature"
sprint: 0
etiquetas: ["cli"]
complejidad: "media"
carril: "funcionalidad"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "feature/task-253-orden-tc2-dependencias-con-persona"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M05", "S02", "S05", "S14"], senales: ["puertas-seguridad:palabra:identidad"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M05"], senales: ["puertas-seguridad:palabra:identidad"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M05", "S09", "S11", "S12", "S14"], senales: ["puertas-seguridad:palabra:identidad"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-23T04:22:02Z"
  nivel: "carril+complejidad"
  n: 9
  por_fase: {implementacion: [74, 135], rondas: [0, 0], cierre: [60, 91]}
  total: [169, 225]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-23"
actualizado: "2026-12-23"
dependencias: ["TASK-252"]
---
## Objetivo

La orden tc2 dependencias TASK-NNN --quitar --poner, lanzada solo por una persona, sobre la operacion CambiarDependencias, para repuntar TASK-133 y TASK-134 que dependen de tareas descartadas.

## Criterios de aceptacion

- [ ] tc2 dependencias TASK-NNN --quitar TASK-AAA --poner TASK-BBB (repetibles) sale con ok y la lista nueva; un agente sale rechazada motivo=identidad rol=persona sin escribir; documentada en docs/referencia.md y .en.md
- [ ] Tras repuntar TASK-133 y TASK-134 a las partes de TASK-131 y TASK-132, tc2 next deja de listar depende-de-descartada para ellas (el repunte real lo lanza la persona)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — b006ee63: helper buscado (paso_replanificar, exigir_persona, sin_persona, transaccion_con_roadmap, aviso_descartadas, referencia_a_uso, exigir_existentes con mensaje), usos buscados (new e import conservan su mensaje), criterios citados C1 y C2, 5 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-23T02:33:08Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T02:34:24Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-23T04:22:02Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T05:13:22Z | review | automatico | agente | 0.1.0-rc.1 |
