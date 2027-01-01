---
formato: 2
id: "TASK-231"
titulo: "fricciones parte a: salida limpia, auto terminada y precondicion de autorrevision (troceo de TASK-225)"
tipo: "fix"
sprint: 0
etiquetas: ["uso-real"]
complejidad: "media"
carril: "fix"
estado: "terminada"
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
tokens_implementacion: 67526767
tokens_revision: 11505862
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

Implementado (parte a de la antigua TASK-225, fricciones de salida):
- `Salida::con_avisos` (lib.rs) es el unico punto de salida de avisos: con codigo 0 van a stdout tras la linea de contrato o, con `--json`, a `avisos_persona` (siempre en espanol); con fallo, a stderr. Lo usan new, import, start y transiciones, finish, desinstalar, init, next, status, board, espejo y confiar.
- `auto` sobre una terminada da `sin-cambios motivo=terminada`, codigo 0, antes de mirar worktree o rama.
- `GUARDA` lleva el motivo real.
- `auto` no abre el PR sin la linea 4D de autorrevision (`rechazada motivo=sin-autorrevision-4d`).
- Adenda al ADR F1-4 con tres excepciones: status line, hook de `verificar` y `roadmap` en texto (su stdout es el documento).

Verificacion rapida en verde: 2921 s (adae2944) y 2732 s (1613d9d7).

Revision (rust-wasm-reviewer, opus):
- R1 (adae2944): 0 CRITICO, 2 IMPORTANTE, 5 MENOR.
  - I1: clave `avisos_persona` duplicada en `start --json`. Corregido: se funden en una clave.
  - I2: el atajo `terminada` sin test que lo fije. Corregido con el test del worktree sin rama.
  - M1, M2, M4, M5 y salto de linea final: corregidos.
  - M3 (test de `finish` por el binario): aceptado, `finish` real necesita token de persona y plataforma.
- R2 (1613d9d7): verde, con 1 MENOR aceptado sin corregir. R2-M1: `quitar_hermano_json` corta lo que siga a `avisos_persona` si no es la ultima clave. Hoy nadie llama a `con_avisos` tras `poner_en`, asi que no ocurre. Pasa como nota a la TASK-232.

Desviaciones aceptadas por la revision: roadmap en texto con avisos en stderr, `avisos_persona` en espanol, claves anexadas sin reordenar y dobles de agente que anotan la autorrevision.

## Autorrevision

- 4D — adae2944: helper buscado (Resumen::poner_en reutilizado en Salida::con_hermano_json; un unico Salida::con_avisos), usos buscados (consumidores de stderr en plugin, docs, .github y scripts; tests que contaban lineas de stdout), criterios citados (1, 2, friccion 14), 5 tests mutados
- 4D ronda 2 — 1613d9d7: helper buscado (con_hermano_json reutilizado con quitar_hermano_json, sin segundo camino), usos buscados (llamadas a con_avisos en start y docs que citan stderr), criterios citados (I1, I2, M1, M2, M4, M5), 3 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 45 | 135 | 90 | 0.67 | 0.33 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 36 | 85 | 49 | 0.57 | 0.43 |
| total | 95 | 220 | 125 | 0.57 | 0.43 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-20T00:49:01Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T01:17:21Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-20T12:22:33Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T15:39:14Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T17:12:42Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-20T17:12:42Z | implementacion | agente:a3b0bf068000bacec | 464 | 1285617 | 66110587 | 130099 | - | 67526767 | - | - |
| 2026-12-20T17:12:42Z | revision | agente:a7807af25be05edbc | 142 | 621222 | 10837481 | 47017 | - | 11505862 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a3b0bf068000bacec | claude-sonnet-5-5 |
| agente:a7807af25be05edbc | claude-opus-5-5 |
