---
formato: 2
id: "TASK-293"
titulo: "Hello acepto la firma -sk sin gesto en un equipo solo con PIN: reproducir y explicar"
tipo: "fix"
sprint: 0
etiquetas: ["seguridad"]
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "fix/task-293-hello-acepto-la-firma-sk-sin-gesto-en-un"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-30T21:26:57Z"
  nivel: "repo"
  n: 292
  por_fase: {implementacion: [45, 75], rondas: [0, 36], cierre: [36, 63]}
  total: [98, 152]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-30"
actualizado: "2026-12-30"
dependencias: []
---
## Objetivo

Seguimiento de la TASK-257 (D11): en la parada 2 de la TASK-245 la firma ssh-sk de --confirmar so se acepto en 1-2 s sin pulsar nada, en un equipo donde Windows Hello solo tiene PIN (WinBio sin cara, evento 5702 biometrico=false). Reproducir el caso con medida de solo lectura, explicar la causa (cache de UV, PIN recordado, otro autenticador) y decidir si tc2 debe exigir algo mas.

## Criterios de aceptacion

- [ ] Medida reproducible del caso, con los eventos de WebAuthN y HelloForBusiness, en docs/mediciones/
- [ ] Causa explicada o descartada con evidencia, y decision anotada en el ADR F11-1
- [ ] Si la causa permite un gesto no pedido, tarea de correccion dada de alta

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
