---
formato: 2
id: "TASK-265"
titulo: "Confirmar so en todas las ordenes de persona"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-265-confirmar-so-en-todas-las-ordenes-de"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M04", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:palabra:firma"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], senales: ["puertas-seguridad:palabra:firma"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M04", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:palabra:firma"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-29T20:44:50Z"
  nivel: "carril+complejidad+tamano"
  n: 10
  por_fase: {implementacion: [65, 83], rondas: [0, 0], cierre: [14, 59]}
  total: [90, 141]
  agente: null
tokens_diseno: 6992804
tokens_implementacion: 21064512
tokens_revision: 4862949
creado: "2026-12-26"
actualizado: "2026-12-29"
dependencias: ["TASK-264", "TASK-258", "TASK-259"]
---
## Objetivo

Desafio con verbo y camino Hello para approve --pedir-cambios, reasignar, liberar, dependencias, confiar, init y actualizar --plan (ADR F11-2). fetch y comparacion de la version remota antes del gesto.

## Criterios de aceptacion

- [ ] Cada orden rechaza sin firma valida (test)
- [ ] Version remota distinta da version-cambiada antes del gesto (test)
- [ ] El desafio nombra el verbo (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

**Troceo**: al planificar se troceo en tres partes (D10, lo recomendado; ~510 min). Esta tarea implementa la parte a. La parte b (pedir-cambios, reasignar, liberar, dependencias) es la TASK-291 y la parte c (confiar, init, actualizar --plan, pendiente de la decision D7 de Carlos sobre aceptar la cuenta verificada sin personas.yml) es la TASK-292. El criterio 1 queda cubierto aqui para approve, finish, criterios y ronda-extra y, para las ordenes nuevas, en 291 y 292.

**Implementado** (commit 5df7473c, PR 54):
- `presencia::Verbo` cerrado (11 verbos, `nombre()`, `TODOS`, `de_repo()`); `Desafio::nuevo(verbo: Verbo, ..)`; texto firmado de approve y finish byte a byte igual (test dorado).
- `presencia::previo_confirmado`: cerrojo, lectura sin red, `git::traer`, nueva lectura y comparacion con lo visto (o `--vistas`): si difiere, `rechazada motivo=version-cambiada` antes del gesto, sin token ni escritura (`VERSION_REMOTA_CAMBIADA`, es/en). Une las tres copias del esquema (`con_persona`, `aprobar_lote_confirmado`, `terminar_confirmado_con_tokens`); `version_vista` retirado. La comprobacion tras el gesto no cambia.
- ADR: adenda TASK-265 en F11-2 (pieza 2, D2: fetch antes del gesto en el camino confirmado) y nota en la adenda TASK-258 de F11-1.

**Divergencias con el plan**: la comparacion va tarea a tarea (conserva el orden de rechazos del lote); tres tests de finish ajustados por D2 (t1 y t2_1 hacen fetch antes de medir la huella; t258 sin punta borra la rama tambien en el remoto), justificados por el revisor; `con_persona` conserva su `git::traer` tras el gesto.

**Verificacion**: `tc2 verificar --perfil rapida` en verde (2902 s); 5 mutantes del implementador y 3 del revisor (2 muertos, 1 superviviente: M2 de abajo).

**Revision** (ronda 1, code-quality-reviewer, independiente): VERDE, 0 CRITICO, 0 IMPORTANTE, 2 MENOR, aceptados sin corregir por ciclo corto y para la TASK-291:
- M1: la adenda de F11-2 (linea 206) y la nota de F11-1 dicen que una rama que solo esta en origin ya tiene punta tras el fetch; en realidad la primera vez sale `version-cambiada` (vista `-` frente a P) y al relanzar se pide el gesto. Comportamiento seguro; la frase hay que corregirla.
- M2: ningun test fija que `no-pendiente` del lote se compruebe solo tras el fetch (sobrevive el mutante `if lote`); idem `if tras && version == "-"` en finish.
- Observacion: `docs/referencia.md` no cuenta el fetch antes del gesto ni el `version-cambiada` sin `--vistas`.
- Detalle del implementador: si falla el azar, el error de `Desafio::nuevo` lleva el nombre del verbo como orden (afecta a pedir-cambios, TASK-291).

## Autorrevision

- 4D — 5df7473c: helper buscado (Desafio, tomar_confirmacion, quien_confirmado, version_de_la_rama, git::traer, exigir_version; tres copias del esquema unidas en previo_confirmado), usos buscados (Desafio::nuevo, con_persona, aprobar_lote_confirmado, terminar_confirmado, version_vista retirado), criterios citados (N2 pieza 2.4 de F11-2, D2 de TASK-258), 5 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 65 | 69 | 4 | 0.06 | 0.94 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 14 | 17 | 3 | 0.19 | 0.81 |
| total | 90 | 86 | 4 | 0.04 | 1.04 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-29T19:50:07Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T20:00:27Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-29T20:44:50Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T22:04:03Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T22:21:16Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-29T22:21:16Z | diseno | agente:ab27bd2e065a5fa93 | 90 | 229320 | 6722193 | 41201 | - | 6992804 | - | - |
| 2026-12-29T22:21:16Z | implementacion | agente:a27cb1f1b5b9eb75a | 192 | 302102 | 20694712 | 67506 | - | 21064512 | - | - |
| 2026-12-29T22:21:16Z | revision | agente:a3359c28bb453f8aa | 76 | 164491 | 4676064 | 22318 | - | 4862949 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a27cb1f1b5b9eb75a | claude-opus-5-5 |
| agente:a3359c28bb453f8aa | claude-opus-5-5 |
| agente:ab27bd2e065a5fa93 | claude-opus-5-5 |
