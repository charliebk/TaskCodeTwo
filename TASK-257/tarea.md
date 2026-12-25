---
formato: 2
id: "TASK-257"
titulo: "Windows Hello con la cara: presencia sin intencion en --confirmar so"
tipo: "fix"
sprint: 11
etiquetas: ["seguridad"]
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "fix/task-257-windows-hello-con-la-cara-presencia-sin"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-25T19:49:17Z"
  nivel: "repo"
  n: 272
  por_fase: {implementacion: [45, 74], rondas: [0, 41], cierre: [37, 64]}
  total: [99, 152]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-25"
actualizado: "2026-12-25"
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

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
