---
formato: 2
id: "TASK-292"
titulo: "N2 parte c: --confirmar so en confiar, init y actualizar --plan"
tipo: "feature"
sprint: 0
etiquetas: ["seguridad"]
complejidad: "media"
carril: "funcionalidad"
estado: "terminada"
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
tokens_diseno: 5147684
tokens_implementacion: 37887769
tokens_revision: 2977611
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

Implementado en 037b225a y bccc34dd:

- `--confirmar so` en `confiar <clave>`, `init --plan <hash>` y `actualizar --plan <hash>` con el nucleo comun `presencia::previo_de_repo` (hermano de `ciclo::previo_de_tarea`): `identidad::exigir_lista` (D7) antes del cerrojo y del gesto, despues `previo_confirmado` con un objeto (`objeto=<clave|repo>`) y la version ya comprobada, sin `fetch` (D5).
- Version firmada: huella completa del cierre en `confiar`, `hash_del_plan` del inventario en `init` (nuevo `plan=` en `init --simular`) y `Plan::hash` en `actualizar`. Comprobacion antes del gesto (`plan-distinto`, `precondicion`, `sin-orden`, `cierre-vacio`, `sin-cambios` sin gesto) y otra vez antes de escribir (`exigir_misma` en confiar, inventario rehecho en init, replanificar sin volver a tomar el cerrojo en actualizar).
- D7 por defecto (decision de Carlos al aprobar): sin `personas.yml` en la base las tres fallan cerrado antes del gesto con `identidad rol=persona`. El camino de terminal no cambia (D6).
- Extracciones sin cambio de comportamiento: `con_confirmacion_en`, `clave_de`, `init::ejecutar`, `migrar::plan_de` y `comprobar`.
- Desviaciones del plan por la Regla 4D: no hay `INIT_PLAN_DISTINTO`, se reutiliza `PLAN_DISTINTO` subiendo `plan_distinto` a `plan_dato`; `plan_dato::hash_de_lineas` unifica tambien la copia de `migrar/recuperar.rs` (aviso `desviacion` de review por ese fichero, esperado).
- Textos en el catalogo es/en, referencia regenerada y adenda TASK-292 en F11-2 (Pieza 9 y recorridos a, b y c con la consecuencia de D7).

Verificacion: `tc2 verificar --perfil rapida` en verde (2905 s). 25 mutantes del implementador, 25 muertos.

Revision (taskcodetwo:code-quality-reviewer, opus), ronda 1 verde:
- R1-H1 MENOR (fidelidad-evidencia), aceptado sin corregir (ciclo corto): falta un test dorado de `Plan::hash` tras delegar en `hash_de_lineas`; el valor no cambia (misma formula, comprobado leyendo el codigo) pero un cambio coherente entre `--simular` y `--plan` no lo detectaria ningun test.
- Residuo anotado por el implementador: `init_confirmado` construye el inventario con las credenciales del entorno del proceso, como `init` por terminal; no fija a la persona.

## Autorrevision

- 4D — bccc34dd: helper buscado (previo_confirmado, previo_de_tarea, con_confirmacion, personas_de_base, Plan::hash, plan_distinto), usos buscados (confianza::confiar, sha256::hex(lineas.join 2 sitios unificados, plan_distinto, CONFIRMAR_INVALIDO, USO_INIT, MIGRACION_USO_ACTUALIZAR), criterios citados (1, 2, 3 antes y durante el gesto, D7), 25 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 70 | 79 | 9 | 0.12 | 0.88 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 58 | 9 | 49 | 5.82 | 6.82 |
| total | 130 | 88 | 42 | 0.48 | 1.48 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-30T02:55:24Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T03:06:18Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-30T11:32:06Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T12:55:50Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T13:04:20Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-30T13:04:20Z | diseno | agente:a7acffa6b95ae29c2 | 78 | 204618 | 4892463 | 50525 | - | 5147684 | - | - |
| 2026-12-30T13:04:20Z | implementacion | agente:a2cd5ae8c2a52d688 | 250 | 415870 | 37351733 | 119916 | - | 37887769 | - | - |
| 2026-12-30T13:04:20Z | revision | agente:a544a4d7296d92376 | 42 | 169345 | 2790312 | 17912 | - | 2977611 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a2cd5ae8c2a52d688 | claude-opus-5-5 |
| agente:a544a4d7296d92376 | claude-opus-5-5 |
| agente:a7acffa6b95ae29c2 | claude-opus-5-5 |
