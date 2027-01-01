---
formato: 2
id: "TASK-248"
titulo: "Confiar exige a la persona (parte a de TASK-247)"
tipo: "fix"
sprint: 0
etiquetas: ["seguridad"]
complejidad: "media"
carril: "fix"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-248-confiar-exige-a-la-persona-parte-a-de"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M03", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:identidad", "puertas-seguridad:palabra:token"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M03"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:identidad", "puertas-seguridad:palabra:token"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M03", "S09", "S11", "S12", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:identidad", "puertas-seguridad:palabra:token"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/i18n/catalogo/verificacion.rs"]}
estimacion:
  calculada: "2026-12-22T22:13:21Z"
  nivel: "carril+complejidad+tamano"
  n: 8
  por_fase: {implementacion: [77, 107], rondas: [0, 0], cierre: [77, 90]}
  total: [155, 180]
  agente: null
tokens_diseno: null
tokens_implementacion: 9095127
tokens_revision: 2975145
creado: "2026-12-22"
actualizado: "2026-12-23"
dependencias: []
---
## Objetivo

Parte a de TASK-247: tc2 confiar solo lo lanza la persona (Quien::Persona, como approve), sin escribir el almacen si no

## Criterios de aceptacion

- [ ] tc2 confiar sin la identidad de la persona (sin terminal o sin TC2_TOKEN_PERSONA valido) sale en rojo con motivo=identidad rol=persona y no escribe el almacen

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Parte a de la TASK-247 (criterio C1): `tc2 confiar` exige identidad de persona.

- `identidad::exigir_persona` y `identidad::sin_persona` nuevos; `plan` migrado a ellos.
- `confianza::orden` exige `Quien::Persona` antes de confiar; agente o identidad no resoluble: `confiar rechazada motivo=identidad rol=persona` (codigo 3, el de `Rechazada`; el plan decia 4, pero 4 es `Sinred`) y el almacen no se escribe. Sin variable de escape.
- `resolver_quien` extraido de `transicion` (comportamiento identico, comprobado por la revision).
- El arnes de tests confia en proceso con `tc2::confianza::confiar_clave`.
- 5 tests nuevos (3 unitarios, 2 de integracion), mutados; verificacion rapida verde (2653 s).

### Revision (ronda 1, opus): verde, 0-0-2
- H1 MENOR (aceptado): los fallos de identidad que no son rechazo (error, sinred) salen con el nombre de orden `identidad` en vez de `confiar`. Seguimiento: `.map_err(|i| i.renombrado(confianza::NOMBRE))`.
- H2 MENOR (aceptado): el comentario de `exigir_persona` dice que sin red se rechaza con `sin_persona`; en realidad `Sinred` se propaga con codigo 4 (sigue fallando cerrado).

### Seguimiento
- Unificar con `exigir_persona` las comprobaciones de `plataforma/conexion.rs`, `credenciales.rs::rol_no_valido` y `espejo.rs::sin_persona`.
- Comprobar el `confiar` del vigilante (consola con TTY y `TC2_TOKEN_PERSONA`) tras el merge.
- Parte b (TASK-249): mensajes `CAMBIADA`/`NUNCA_CONFIADA`, referencia y ADR F1-8.

## Autorrevision

- 4D — 59f6e6e4: helper buscado (sin_persona en plan, conexion, espejo; exigir_persona nuevo en identidad), usos buscados (plan migrado; conexion, credenciales y espejo de seguimiento), criterios citados C1 de TASK-247, 5 tests mutados (2 mutaciones)

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 77 | 90 | 13 | 0.14 | 0.86 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 77 | 10 | 67 | 6.56 | 7.56 |
| total | 155 | 100 | 55 | 0.55 | 1.55 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-22T16:16:15Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-22T16:17:36Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-22T22:13:21Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-22T23:54:54Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T00:05:05Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-23T00:05:05Z | implementacion | agente:a807ee2c86b875661 | 140 | 520165 | 8536541 | 38281 | - | 9095127 | - | - |
| 2026-12-23T00:05:05Z | revision | agente:ac2211569901e56f0 | 52 | 139078 | 2814940 | 21075 | - | 2975145 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a807ee2c86b875661 | claude-sonnet-5-5 |
| agente:ac2211569901e56f0 | claude-opus-5-5 |
