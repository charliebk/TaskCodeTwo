---
formato: 2
id: "TASK-231"
titulo: "fricciones parte a: salida limpia, auto terminada y precondicion de autorrevision (troceo de TASK-225)"
tipo: "fix"
sprint: 0
etiquetas: ["uso-real"]
complejidad: "media"
carril: "fix"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "fix/task-231-fricciones-parte-a-salida-limpia-auto"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura"], reglas: ["M03", "S02", "S14"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M03"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M03", "S09", "S12", "S14"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md", "desviacion:docs/ci/verificacion-reutilizable.md", "desviacion:docs/distribucion/instalar.md"]}
estimacion:
  calculada: "2026-12-20T12:22:33Z"
  nivel: "repo"
  n: 245
  por_fase: {implementacion: [45, 65], rondas: [0, 43], cierre: [36, 60]}
  total: [95, 144]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-20"
actualizado: "2026-12-20"
dependencias: []
---
## Objetivo

Troceo de TASK-225 por decision de Carlos (2026-12-19). Plan de referencia: el plan-final de TASK-225, seccion Troceo; lista de fricciones en el cuerpo de TASK-225. Parte a: fricciones 5, 8, 9 y 14. Decision de Carlos: el ok de finish va a stdout normal.

## Criterios de aceptacion

- [ ] finish, desinstalar y el resto de ordenes que acaban bien no escriben en stderr y finish imprime su linea ok por stdout (test)
- [ ] tc2 auto sobre una tarea terminada responde terminada sin diagnostico de fallo (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — adae2944: helper buscado (Resumen::poner_en reutilizado en Salida::con_hermano_json; un unico Salida::con_avisos), usos buscados (consumidores de stderr en plugin, docs, .github y scripts; tests que contaban lineas de stdout), criterios citados (1, 2, friccion 14), 5 tests mutados
- 4D ronda 2 — 1613d9d7: helper buscado (con_hermano_json reutilizado con quitar_hermano_json, sin segundo camino), usos buscados (llamadas a con_avisos en start y docs que citan stderr), criterios citados (I1, I2, M1, M2, M4, M5), 3 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-20T00:49:01Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T01:17:21Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-20T12:22:33Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T15:39:14Z | review | automatico | agente | 0.1.0-rc.1 |
