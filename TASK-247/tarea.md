---
formato: 2
id: "TASK-247"
titulo: "tc2 confiar exige a la persona o el hook muestra cambiado"
tipo: "fix"
sprint: 0
etiquetas: ["seguridad"]
complejidad: "media"
carril: "fix"
estado: "descartada"
motivo: "Troceada en TASK-248 (parte a, puerta de persona en confiar) y TASK-249 (parte b, aviso del hook y adenda F1-8); plan de 110 min con troceo recomendado"
plan_aprobado: false
rama: "fix/task-247-tc2-confiar-exige-a-la-persona-o-el-hook"
asignado_a: null
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M03", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:identidad", "puertas-seguridad:palabra:token"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M03"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:identidad", "puertas-seguridad:palabra:token"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-22T07:22:23Z"
  nivel: "repo"
  n: 256
  por_fase: {implementacion: [45, 70], rondas: [0, 43], cierre: [37, 64]}
  total: [98, 149]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-22"
actualizado: "2026-12-22"
dependencias: ["TASK-197"]
---
## Objetivo

Cerrar el hueco de que un agente vuelva a confiar verificacion.comando por su cuenta (riesgo 1 del brainstorm de TASK-197): confianza::orden no pide identidad de persona y el hook traga cambiado con codigo 0

## Criterios de aceptacion

- [ ] tc2 confiar sin la identidad de la persona (TC2_TOKEN_PERSONA o la que decida el ADR) sale en rojo y no escribe el almacen
- [ ] tc2 verificar --hook con confianza=cambiado lo hace visible (aviso en stderr con el motivo) sin bloquear el commit
- [ ] El ADR F1-8 recoge quien puede volver a confiar, con alternativas y motivo

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-22T16:07:53Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-22T16:15:58Z | descartar | automatico | agente | 0.1.0-rc.1 |
