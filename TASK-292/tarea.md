---
formato: 2
id: "TASK-292"
titulo: "N2 parte c: --confirmar so en confiar, init y actualizar --plan"
tipo: "feature"
sprint: 0
etiquetas: ["seguridad"]
complejidad: "media"
carril: "funcionalidad"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "feature/task-292-n2-parte-c-confirmar-so-en-confiar-init"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M05", "S02", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:firma"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M05"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:firma"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M05", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:firma"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/migrar/recuperar.rs"]}
estimacion:
  calculada: "2026-12-30T11:32:06Z"
  nivel: "carril+complejidad+tamano"
  n: 7
  por_fase: {implementacion: [70, 90], rondas: [0, 0], cierre: [58, 62]}
  total: [130, 137]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-29"
actualizado: "2026-12-30"
dependencias: ["TASK-265"]
---
## Objetivo

Troceo de la TASK-265 (parte c del plan): las ordenes de repo confiar, init y actualizar --plan aceptan --confirmar so con desafio objeto=, version (huella, hash del inventario, hash del plan) comprobada antes y despues del gesto. Antes de implementar, Carlos decide D7: si init y actualizar confirmados admiten la cuenta verificada sin personas.yml (por defecto no, fallan cerrado).

## Criterios de aceptacion

- [ ] Cada una de las tres ordenes rechaza sin firma valida sin escribir (test)
- [ ] El desafio de las ordenes de repo nombra el verbo y el objeto (test)
- [ ] Un cambio entre la vista y el gesto da version-cambiada o plan-distinto antes del gesto (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — bccc34dd: helper buscado (previo_confirmado, previo_de_tarea, con_confirmacion, personas_de_base, Plan::hash, plan_distinto), usos buscados (confianza::confiar, sha256::hex(lineas.join 2 sitios unificados, plan_distinto, CONFIRMAR_INVALIDO, USO_INIT, MIGRACION_USO_ACTUALIZAR), criterios citados (1, 2, 3 antes y durante el gesto, D7), 25 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-30T02:55:24Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T03:06:18Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-30T11:32:06Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T12:55:50Z | review | automatico | agente | 0.1.0-rc.1 |
