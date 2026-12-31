---
formato: 2
id: "TASK-297"
titulo: "T-B confirmacion remota: verificacion D4 pura y claves Confirmacion reservadas"
tipo: "feature"
sprint: 0
etiquetas: ["seguridad"]
complejidad: null
carril: "funcionalidad"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "feature/task-297-t-b-confirmacion-remota-verificacion-d4"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M04", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], senales: ["puertas-seguridad:etiqueta:seguridad"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M04", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:etiqueta:seguridad"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-31T02:42:12Z"
  nivel: "carril+complejidad+tamano"
  n: 12
  por_fase: {implementacion: [64, 83], rondas: [0, 0], cierre: [16, 59]}
  total: [85, 141]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-30"
actualizado: "2026-12-31"
dependencias: []
---
## Objetivo

ADR F11-3 (TASK-295), D1 y D4: modulo confirmacion_remota con la funcion pura que deriva titulo, cuerpo y S del desafio y verifica una review (persona de la lista, APPROVED, commit_id == S, igualdad byte a byte, base tc2/confirmaciones, sin eventos renamed, S de un solo uso, submitted_at posterior a la ultima decision). ReviewApi lee submitted_at. Claves Confirmacion, Confirmacion-Pr y Confirmacion-Commit reservadas en fijo_valido. Incluye R295-N2: fijar el commit canonico de taskcodetwo/tareas del enlace al plan (p. ej. el primero que introduce el blob) o declararlo como dato de fuera.

## Criterios de aceptacion

- [ ] verificar acepta el caso positivo y rechaza cada condicion de D4 por separado (tests con mutantes)
- [ ] Commit canonico del enlace definido y probado (R295-N2)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — c0ddb1f2: helper buscado (distribucion::hex_minuscula y github::repo_valido reutilizados; es_hex nuevo por falta de longitud), usos buscados (Aprobador en estado-puertas y puerta_d6a), criterios citados (D1-D12 del plan y criterios 1 y 2), 32 tests mutados
- 4D ronda 2 — 7321c4f1: helper buscado (sin helpers nuevos, solo tests), usos buscados (fijo_valido es el unico consumidor de CLAVES), criterios citados (I1, M1 y M2 de la ronda 1), 3 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-30T23:24:50Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T23:35:46Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-31T02:42:12Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-31T03:52:27Z | review | automatico | agente | 0.1.0-rc.1 |
