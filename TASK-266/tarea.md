---
formato: 2
id: "TASK-266"
titulo: "Cerrojo de confirmacion por usuario"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: "funcionalidad"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "feature/task-266-cerrojo-de-confirmacion-por-usuario"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura"], reglas: ["M04", "S02", "S14"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M04", "S09", "S12", "S14", "S16"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-28T12:56:40Z"
  nivel: "carril+complejidad"
  n: 5
  por_fase: {implementacion: [53, 53], rondas: [0, 0], cierre: [8, 45]}
  total: [61, 141]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-26"
actualizado: "2026-12-28"
dependencias: []
---
## Objetivo

confirmacion.lock pasa de por clon a por usuario, para que dos clones no intercalen dialogos de Hello (ADR F11-2, pieza 2).

## Criterios de aceptacion

- [ ] Dos clones a la vez: el segundo sale confirmacion-ocupada sin dialogo (test)
- [ ] El cerrojo se libera al terminar o morir el hijo (test)
- [ ] Un cerrojo huerfano de un proceso muerto no bloquea (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — 73c6fc57: helper buscado (estado::Cerrojo reutilizado, tomar_en sustituido por tomar_en_carpeta, raiz_de_datos extraida de confianza::almacen, entorno_de_variables compartido con dir_claude), usos buscados (3 llamadas de tomar_confirmacion y 16 literales de Confirmacion), criterios 1-3 citados, 5 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-28T12:43:48Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-28T12:53:17Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-28T12:56:40Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-28T14:14:36Z | review | automatico | agente | 0.1.0-rc.1 |
