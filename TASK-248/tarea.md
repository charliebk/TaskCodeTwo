---
formato: 2
id: "TASK-248"
titulo: "Confiar exige a la persona (parte a de TASK-247)"
tipo: "fix"
sprint: 0
etiquetas: ["seguridad"]
complejidad: "media"
carril: "fix"
estado: "en-diseno"
motivo: null
plan_aprobado: true
rama: "fix/task-248-confiar-exige-a-la-persona-parte-a-de"
asignado_a: null
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M03", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:identidad", "puertas-seguridad:palabra:token"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M03"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:identidad", "puertas-seguridad:palabra:token"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-22T16:15:42Z"
  nivel: "repo"
  n: 258
  por_fase: {implementacion: [45, 70], rondas: [0, 43], cierre: [37, 66]}
  total: [98, 152]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-22"
actualizado: "2026-12-22"
dependencias: []
---
## Objetivo

Parte a de TASK-247: tc2 confiar solo lo lanza la persona (Quien::Persona, como approve), sin escribir el almacen si no

## Criterios de aceptacion

- [ ] tc2 confiar sin la identidad de la persona (sin terminal o sin TC2_TOKEN_PERSONA valido) sale en rojo con motivo=identidad rol=persona y no escribe el almacen

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-22T16:16:15Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-22T16:17:36Z | approve | automatico | persona | 0.1.0-rc.1 |
