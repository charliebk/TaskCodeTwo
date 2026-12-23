---
formato: 2
id: "TASK-252"
titulo: "operacion CambiarDependencias en la rama de estado (parte b de TASK-250)"
tipo: "feature"
sprint: 0
etiquetas: ["cli"]
complejidad: "media"
carril: "funcionalidad"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "feature/task-252-operacion-cambiardependencias-en-la-rama"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M05", "S02", "S05", "S14"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M05"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M05", "S09", "S12", "S14"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/i18n/catalogo/ciclo.rs"]}
estimacion:
  calculada: "2026-12-23T02:23:00Z"
  nivel: "carril+complejidad"
  n: 8
  por_fase: {implementacion: [82, 135], rondas: [0, 0], cierre: [75, 91]}
  total: [175, 225]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-23"
actualizado: "2026-12-23"
dependencias: ["TASK-251"]
---
## Objetivo

Operacion de estado que cambia las dependencias de una tarea planificada o en diseno, con todas las validaciones sobre el estado fresco dentro de aplicar, para la orden tc2 dependencias (TASK-252).

## Criterios de aceptacion

- [ ] CambiarDependencias quita y pone dependencias de una tarea planificada o en diseno con plan sin aprobar en un solo commit de la rama de estado que reescribe solo dependencias y actualizado del tarea.md y actualiza el ROADMAP; si no cambia nada da sin-cambios sin commit
- [ ] Rechaza con motivo y sin escribir: tarea en curso, terminada o descartada, plan ya aprobado, dependencia inexistente o con forma invalida y cambio que crea un ciclo que pasa por la tarea (autodependencia incluida); un ciclo ajeno no la bloquea y poner una descartada solo avisa

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — a740c13f: helper buscado (tarea_de, por_estado, Lanzada::reescribir, situacion::calcular, grafo::ciclo_por, mensajes de importar y plan), usos buscados (reescribir ampliado a pub(super)), criterios citados C1 y C2, 6 tests mutados
- 4D ronda 2 — 41943bee: helper buscado (existe_tarea y exigir_existentes en alta), usos buscados (alta, dependencias e importar unificados; git/estado.rs no es la misma regla), criterios citados C1 y C2, 4 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-23T02:17:03Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T02:18:26Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-23T02:23:00Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T03:17:34Z | review | automatico | agente | 0.1.0-rc.1 |
