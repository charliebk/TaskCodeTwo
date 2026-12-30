---
formato: 2
id: "TASK-297"
titulo: "T-B confirmacion remota: verificacion D4 pura y claves Confirmacion reservadas"
tipo: "feature"
sprint: 0
etiquetas: ["seguridad"]
complejidad: null
carril: "funcionalidad"
estado: "en-diseno"
motivo: null
plan_aprobado: true
rama: "feature/task-297-t-b-confirmacion-remota-verificacion-d4"
asignado_a: null
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M04", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], senales: ["puertas-seguridad:etiqueta:seguridad"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-30T23:02:50Z"
  nivel: "repo"
  n: 293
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

ADR F11-3 (TASK-295), D1 y D4: modulo confirmacion_remota con la funcion pura que deriva titulo, cuerpo y S del desafio y verifica una review (persona de la lista, APPROVED, commit_id == S, igualdad byte a byte, base tc2/confirmaciones, sin eventos renamed, S de un solo uso, submitted_at posterior a la ultima decision). ReviewApi lee submitted_at. Claves Confirmacion, Confirmacion-Pr y Confirmacion-Commit reservadas en fijo_valido. Incluye R295-N2: fijar el commit canonico de taskcodetwo/tareas del enlace al plan (p. ej. el primero que introduce el blob) o declararlo como dato de fuera.

## Criterios de aceptacion

- [ ] verificar acepta el caso positivo y rechaza cada condicion de D4 por separado (tests con mutantes)
- [ ] Commit canonico del enlace definido y probado (R295-N2)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-30T23:24:50Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T23:35:46Z | approve | automatico | persona | 0.1.0-rc.1 |
