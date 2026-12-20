---
formato: 2
id: "TASK-225"
titulo: "Fricciones de tc2 encontradas en su uso real (TASK-040b a 224)"
tipo: "fix"
sprint: 0
etiquetas: ["uso-real"]
complejidad: null
carril: "fix"
estado: "descartada"
motivo: "Troceada por decision de Carlos (2026-12-19) en TASK-231 (a), TASK-232 (b), TASK-233 (c) y TASK-234 (d), segun la seccion Troceo de su plan"
plan_aprobado: false
rama: "fix/task-225-fricciones-de-tc2-encontradas-en-su-uso"
asignado_a: null
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M02", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:palabra:token"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M02"], senales: ["puertas-seguridad:palabra:token"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-19T22:26:36Z"
  nivel: "repo"
  n: 238
  por_fase: {implementacion: [45, 66], rondas: [0, 45], cierre: [36, 59]}
  total: [95, 144]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-19"
actualizado: "2026-12-20"
dependencias: []
---
## Objetivo

Corregir los fallos y fricciones que salieron al desarrollar TaskCodeTwo con el propio tc2 (lista completa y numerada fuera del repo en pruebas-claude/taskcodetwo/hallazgos-210.md, 16 entradas): salidas que PowerShell pinta como error aunque vayan bien, finish que no ensena nada al acabar bien, auto que da fallo sobre una tarea terminada, autorrevision con formato rigido y error mudo, new sin tipo chore, no hay orden para devolver al plan una tarea en curso, rondas locales que no cuentan, falta de abiertos en modo local, tokens por fase sin registrar, y avisos falsos de review y doctor. Lo que no quepa se reparte en partes.

## Criterios de aceptacion

- [ ] finish, desinstalar y el resto de ordenes que acaban bien no escriben en stderr; finish imprime su linea ok en la terminal de la persona (test)
- [ ] tc2 auto sobre una tarea terminada responde terminada sin diagnostico de fallo (test)
- [ ] tc2 autorrevision acepta una linea 4D con detalle y, si la rechaza, dice que formato espera (test)
- [ ] En modo local, la segunda revision guarda ronda=2 y los abiertos de la ronda anterior se pasan al revisor sin CI (test)
- [ ] finish registra los tokens por fase cuando los recibe y el resumen F8-7 los muestra (test)
- [ ] Cada entrada de la lista queda corregida o con su motivo de no hacerlo en el Resultado

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-19T22:36:40Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T00:47:16Z | descartar | automatico | agente | 0.1.0-rc.1 |
