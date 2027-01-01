---
formato: 2
id: "TASK-291"
titulo: "N2 parte b: --confirmar so en pedir-cambios, reasignar, liberar y dependencias"
tipo: "feature"
sprint: 0
etiquetas: ["seguridad"]
complejidad: "media"
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-291-n2-parte-b-confirmar-so-en-pedir-cambios"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M05", "S02", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:firma"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M05"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:firma"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M05", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:firma"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-30T00:32:20Z"
  nivel: "carril+complejidad+tamano"
  n: 6
  por_fase: {implementacion: [66, 90], rondas: [0, 0], cierre: [57, 60]}
  total: [124, 132]
  agente: null
tokens_diseno: 6666558
tokens_implementacion: 42734185
tokens_revision: 5631925
creado: "2026-12-29"
actualizado: "2026-12-30"
dependencias: ["TASK-265"]
---
## Objetivo

Troceo de la TASK-265 (parte b del plan): las ordenes de tarea approve --pedir-cambios, reasignar, liberar y dependencias aceptan --confirmar so sobre previo_confirmado (TASK-265 parte a), con version que ata los argumentos, comprobacion tras el gesto (con_version y exigir_version) y textos USO_* al dia. El camino de terminal no cambia.

## Criterios de aceptacion

- [ ] Cada una de las cuatro ordenes rechaza sin firma valida sin escribir (test)
- [ ] reasignar y dependencias con version remota distinta dan version-cambiada antes del gesto (test)
- [ ] pedir-cambios firma verbo=pedir-cambios (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Implementado en 0c44b0b3 y a707504e (ronda 2):

- `--confirmar so` en `approve --pedir-cambios`, `reasignar`, `liberar` y `dependencias`, con el nucleo comun `ciclo::previo_de_tarea` (sacado de `con_persona`) sobre `presencia::previo_confirmado`: cerrojo, fetch antes del gesto, `version-cambiada` sin gesto, desafio con su verbo y persona tras el gesto.
- La version firmada se ata a los argumentos (`liberar`, `reasignar=<login en minusculas>`, `quitar=..;poner=..`, blob del plan mas contenido de cambios con LF) y se vuelve a exigir en cada `aplicar` (`exigir_version`) antes de escribir.
- `fuera-de-lista` de reasignar sale antes del gesto. `--vistas`/`--origen` con pedir-cambios dan `argumentos-de-mas`; un id invalido da `id-invalido`.
- Remanentes de la TASK-265: frase del ADR sobre la rama solo en origin (F11-1 y F11-2), tests de `if lote && tras` y `if tras && version=="-"`, el fetch contado en la ayuda (`QUE_*`) y el error del azar con el nombre de la orden (`Desafio::con_nonce`).
- Textos nuevos en el catalogo i18n (`LIBERAR_SIN_PERSONA`, `REASIGNAR_CONFIRMADO_SIN_PERSONA`, `PEDIR_CAMBIOS_SIN_PERSONA`, `USO_*`, `QUE_*`) y referencia regenerada.

Verificacion: `tc2 verificar --perfil rapida` en verde en las dos rondas (2529 s y 2525 s). 24 mutantes en la implementacion (23 muertos; vivo el segundo fetch tras el gesto en `con_persona`, equivalente porque `exigir_version` rechaza igual sobre el estado fresco).

Revision (taskcodetwo:code-quality-reviewer, opus):
- Ronda 1 (0c44b0b3), roja: I1, I2, I3 IMPORTANTE (fidelidad-evidencia): faltaba el test de la tarea o el plan cambiados durante el gesto en dependencias, liberar y pedir-cambios (tres mutantes vivos). M1 MENOR: id invalido con `--pedir-cambios --confirmar so` daba `argumentos-de-mas`.
- Ronda 2 (a707504e), verde: los cuatro cerrados, cada mutante muere con su test nuevo; sin hallazgos nuevos.
- No corregido (fuera de alcance, previo): un lote de varios ids con alguno invalido da `argumentos-de-mas` en el camino confirmado e `id-invalido` en el normal.

## Autorrevision

- 4D — 0c44b0b3: helper buscado (previo_confirmado, con_persona, exigir_version, sacar_confirmar, paso_dejar), usos buscados (Desafio::nuevo 4, orden_dependencias 2, dejar_en 9, paso_pedir_cambios 2), criterios citados (1, 2, 3 y remanentes M1/M2 de la 265), 20 tests mutados (19 muertos; el segundo fetch tras el gesto es equivalente)
- 4D ronda 2 — a707504e: helper buscado (Fijo.durante y el test de reasignar ampliado en bucle, sin duplicar), usos buscados (con_version en paso_dejar, CambiarDependencias y paso_pedir_cambios), criterios citados (I1, I2, I3, M1 de rev1), 4 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 66 | 75 | 9 | 0.12 | 0.88 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 57 | 62 | 5 | 0.07 | 0.93 |
| total | 124 | 137 | 13 | 0.09 | 0.91 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-29T22:22:16Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T22:31:59Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-30T00:32:20Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T01:47:45Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T02:54:05Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-30T02:54:05Z | diseno | agente:aa9d429243bf234ce | 86 | 224241 | 6397919 | 44312 | - | 6666558 | - | - |
| 2026-12-30T02:54:05Z | implementacion | agente:a53ffd46d5098457a | 270 | 1219444 | 41404079 | 110392 | - | 42734185 | - | - |
| 2026-12-30T02:54:05Z | revision | agente:a4fec466a14334afa | 60 | 182393 | 4136361 | 22624 | - | 4341438 | - | - |
| 2026-12-30T02:54:05Z | revision | agente:a08bd8e433b17b361 | 36 | 98762 | 1181672 | 10017 | - | 1290487 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a08bd8e433b17b361 | claude-opus-5-5 |
| agente:a4fec466a14334afa | claude-opus-5-5 |
| agente:a53ffd46d5098457a | claude-opus-5-5 |
| agente:aa9d429243bf234ce | claude-opus-5-5 |
