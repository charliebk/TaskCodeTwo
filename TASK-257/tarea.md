---
formato: 2
id: "TASK-257"
titulo: "Windows Hello con la cara: presencia sin intencion en --confirmar so"
tipo: "fix"
sprint: 11
etiquetas: ["seguridad"]
complejidad: null
carril: "fix"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "fix/task-257-windows-hello-con-la-cara-presencia-sin"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M02", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M02"], senales: ["puertas-seguridad:etiqueta:seguridad"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M02", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:etiqueta:seguridad"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-30T20:06:13Z"
  nivel: "carril"
  n: 20
  por_fase: {implementacion: [64, 106], rondas: [0, 0], cierre: [27, 81]}
  total: [129, 178]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-25"
actualizado: "2026-12-30"
dependencias: []
---
## Objetivo

Seguimiento de la TASK-245: con Windows Hello Face el dialogo de --confirmar so se acepta solo si la persona esta delante de la camara. Documentarlo en la adenda TASK-245 del ADR F11-1 como riesgo aceptado por Carlos, que tc2 doctor avise si Hello tiene reconocimiento facial, y recoger los MENOR H3 (mutante tty en lib.rs), H4 (gh por PATH) y M-R3-1 (comentario sobre la tuberia openssh-ssh-agent) de la TASK-245.

## Criterios de aceptacion

- [ ] La adenda del ADR F11-1 recoge que con la cara el gesto es presencia, no intencion, y la decision de Carlos
- [ ] tc2 doctor avisa cuando Windows Hello tiene un sensor facial activo (test)
- [ ] H3, H4 y M-R3-1 de la TASK-245 corregidos o descartados con motivo

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — 67ff3077: helper buscado (ejecutar_con_limite, patron de hallazgo_git y puerto opcional de doctor::Entorno, resolver_quien_con reutilizado en resolver_tras_el_gesto), usos buscados (seis construcciones de Entorno, LANZAN_PROCESOS, guarda de literales), criterios citados (adenda del ADR, aviso de doctor, H3/H4/M-R3-1), 8 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-30T19:54:07Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T20:05:39Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-30T20:06:13Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T21:16:17Z | review | automatico | agente | 0.1.0-rc.1 |
