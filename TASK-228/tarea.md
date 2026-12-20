---
formato: 2
id: "TASK-228"
titulo: "doctor parte a: ok en exclude, gitignore y versionar tras migrar (troceo de TASK-210)"
tipo: "fix"
sprint: 0
etiquetas: ["cli", "doctor"]
complejidad: "media"
carril: "fix"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "fix/task-228-doctor-parte-a-ok-en-exclude-gitignore-y"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura"], reglas: ["M03", "S02", "S14"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M03"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M03", "S09", "S12", "S14"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/i18n/catalogo/actualizar.rs", "desviacion:crates/tc2/src/migrar.rs", "desviacion:crates/tc2/src/migrar/deshacer.rs"]}
estimacion:
  calculada: "2026-12-20T06:33:43Z"
  nivel: "repo"
  n: 242
  por_fase: {implementacion: [45, 66], rondas: [0, 45], cierre: [36, 59]}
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

Troceo de TASK-210 por decision de Carlos (2026-12-19). Plan de referencia: el plan-final de TASK-210, seccion Troceo. Parte 210a: regla unica en huella, actualizar escribe todas las LINEAS_* con su marcador compatible y versionar con dos motivos. Decision de Carlos: el criterio se cumple si una migracion nueva da ok y el Topoplanet ya migrado avisa con su arreglo (tc2 init), sin relajar avisos ciertos.

## Criterios de aceptacion

- [ ] tc2 doctor da ok en exclude, gitignore y versionar en un proyecto recien migrado con tc2 actualizar (test con mutacion)
- [ ] Un proyecto migrado antes del arreglo, como Topoplanet, recibe un aviso con su arreglo (tc2 init) en vez de un falso fallo (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — abc10239: helper buscado, usos buscados, criterios citados, 4 tests mutados
- 4D ronda 2 — f2e2e641: helper buscado, usos buscados, criterios citados, 3 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-20T00:48:28Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T01:05:26Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-20T06:33:43Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T07:33:03Z | review | automatico | agente | 0.1.0-rc.1 |
