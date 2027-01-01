---
formato: 2
id: "TASK-274"
titulo: "Campo papel en personas.yml (solo esquema)"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-274-campo-papel-en-personas-yml-solo-esquema"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura"], reglas: ["M04", "S02", "S14"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M04", "S09", "S12", "S14", "S16"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-28T20:37:51Z"
  nivel: "carril+complejidad+tamano"
  n: 6
  por_fase: {implementacion: [57, 96], rondas: [0, 0], cierre: [27, 59]}
  total: [105, 163]
  agente: null
tokens_diseno: 5761613
tokens_implementacion: 12327870
tokens_revision: 2674480
creado: "2026-12-26"
actualizado: "2026-12-28"
dependencias: ["TASK-263"]
---
## Objetivo

papel: responsable o miembro, con al menos un responsable (ADR F11-2, pieza 8). CODEOWNERS de .taskcode/ solo para responsables, y doctor lo comprueba.

## Criterios de aceptacion

- [ ] Lista sin responsable rechazada (test)
- [ ] doctor avisa de CODEOWNERS sin responsables (test)
- [ ] Lista sin papel se lee con un valor por defecto documentado (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Campo `papel` en `personas.yml` (responsable por defecto; la lista se rechaza si no queda ningun responsable) y comprobacion `personas codeowners` en `tc2 doctor`: lee CODEOWNERS (GitHub y GitLab, con secciones) y avisa si un dueno de `.taskcode/` no es responsable, si ninguno lo es, si hay equipos, correos o roles no verificables, si un patron no vale o si no hay CODEOWNERS. Adenda en el ADR F11-2 (papel, CODEOWNERS y la nota de zonas de la TASK-273).

Commits: dc7e0fe8 (feat), ee6965ea (docs), 7bc5d394 (fix ronda 1). Verificacion rapida en verde tras cada ronda (3322 s y 3059 s). 19 mutantes de la implementacion y 3 de la ronda 1, todos en rojo.

Revision (taskcodetwo:code-quality-reviewer, local):
- Ronda 1, rojo: I1 IMPORTANTE (exclusion `!` de GitLab daba ok falso) y I2 IMPORTANTE (duplicaba `Personas::por_login`), corregidos en 7bc5d394. MENOR M2 (BOM sin test) y M4 (`@@rol` salia sin-responsables), corregidos en el mismo commit.
- Ronda 2, incremental, verde: I1 e I2 cerrados, sin hallazgos nuevos.

No corregido (MENOR, aceptado):
- M1: una cabecera de seccion de GitLab dentro de `.github/CODEOWNERS` se toma como seccion; GitHub no las tiene y la regla sin duenos podria salir ok. Caso poco probable.
- M3: el desempate entre veredictos iguales de varios ficheros (gana el primero) no lo fija ningun test.

Desviaciones del plan: el test de integracion instala la revisora para que `doctor` salga con 0 (el codigo 3 venia del fallo previo `recursos no-instalados`); caso extra `personas.yml @luis` sin anclar; orden de gravedad sin-responsables > dueno-no-responsable > dueno-no-verificable; textos del catalogo sin tildes como el resto de `identidad.rs`.

## Autorrevision

- 4D — ee6965ea: helper buscado (Personas::leer, personas_de_base, leer_blobs, glob::compilar, Hallazgo/legado), usos buscados (aserciones de doctor y personas en tests), criterios citados, 19 tests mutados
- 4D ronda 1 — 7bc5d394: helper buscado (Personas::por_login reutilizado), usos buscados (login_de, secciones), criterios citados, 3 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 57 | 70 | 13 | 0.18 | 0.82 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 27 | 60 | 33 | 0.55 | 0.45 |
| total | 105 | 130 | 25 | 0.19 | 0.81 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-28T18:51:11Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-28T19:01:36Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-28T20:37:51Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-28T21:58:53Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-28T23:10:38Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-28T23:10:38Z | diseno | agente:a4e807eee9a6a6314 | 94 | 170475 | 5556094 | 34950 | - | 5761613 | - | - |
| 2026-12-28T23:10:38Z | implementacion | agente:a02ae5e097b86eca0 | 150 | 228780 | 12048504 | 50436 | - | 12327870 | - | - |
| 2026-12-28T23:10:38Z | revision | agente:ab6cae9d8e4aaad23 | 34 | 134104 | 1882877 | 20054 | - | 2037069 | - | - |
| 2026-12-28T23:10:38Z | revision | agente:adc5ff33c797bd3f0 | 16 | 90135 | 542461 | 4799 | - | 637411 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a02ae5e097b86eca0 | claude-opus-5-5 |
| agente:a4e807eee9a6a6314 | claude-opus-5-5 |
| agente:ab6cae9d8e4aaad23 | claude-opus-5-5 |
| agente:adc5ff33c797bd3f0 | claude-opus-5-5 |
