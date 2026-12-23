---
formato: 2
id: "TASK-250"
titulo: "tc2 dependencias: cambiar las dependencias de una tarea sin empezar"
tipo: "feature"
sprint: 0
etiquetas: ["cli"]
complejidad: "media"
carril: "funcionalidad"
estado: "descartada"
motivo: "troceada en TASK-251 (detector de ciclos en grafo), TASK-252 (operacion CambiarDependencias) y TASK-253 (orden tc2 dependencias con persona)"
plan_aprobado: false
rama: "feature/task-250-tc2-dependencias-cambiar-las"
asignado_a: null
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M05", "S02", "S05", "S14"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M05"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-23T01:13:10Z"
  nivel: "repo"
  n: 261
  por_fase: {implementacion: [45, 70], rondas: [0, 43], cierre: [37, 64]}
  total: [98, 152]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-23"
actualizado: "2026-12-23"
dependencias: []
---
## Objetivo

Hoy no hay orden para cambiar las dependencias de una tarea planificada; next avisa de depende-de-descartada (TASK-133 y TASK-134 dependen de las descartadas TASK-131 y TASK-132) y nadie puede repuntarlas sin editar la rama de estado a mano.

## Criterios de aceptacion

- [ ] tc2 dependencias TASK-NNN --quitar TASK-AAA --poner TASK-BBB cambia las dependencias de una tarea planificada o en diseno con un commit en la rama de estado y sale con ok y la lista nueva
- [ ] Rechaza con motivo una tarea en curso o terminada, una dependencia inexistente y una que cree un ciclo, sin escribir nada
- [ ] Tras repuntar TASK-133 y TASK-134 a TASK-241 y TASK-243, tc2 next deja de listar depende-de-descartada para ellas

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-23T01:13:20Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T01:21:57Z | descartar | automatico | agente | 0.1.0-rc.1 |
