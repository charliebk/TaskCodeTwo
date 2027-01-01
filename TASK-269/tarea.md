---
formato: 2
id: "TASK-269"
titulo: "PoC minima de la consola del agente"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-269-poc-minima-de-la-consola-del-agente"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura"], reglas: ["M04", "S02", "S14"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M04", "S09", "S12", "S14", "S16"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-29T01:40:50Z"
  nivel: "carril+complejidad+tamano"
  n: 7
  por_fase: {implementacion: [60, 96], rondas: [0, 0], cierre: [45, 60]}
  total: [130, 163]
  agente: null
tokens_diseno: 1906389
tokens_implementacion: 5722293
tokens_revision: 750129
creado: "2026-12-26"
actualizado: "2026-12-29"
dependencias: ["TASK-263"]
---
## Objetivo

Medir en Windows las seis condiciones de salida de la consola (ADR F11-2, pieza 4). Deja el veredicto entra o no entra como adenda de F11-2.

## Criterios de aceptacion

- [ ] Informe con evidencia ejecutada de las condiciones 1 a 6
- [ ] Veredicto escrito como adenda en F11-2
- [ ] Restos de la PoC borrados

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

PoC N6 de la consola del agente medida en Windows con `claude` 2.1.353 y la suscripcion (4 turnos de haiku, sin ANTHROPIC_API_KEY). Veredicto: la consola NO entra en la primera entrega; falla la condicion 3 y, por la regla de las lineas 266-269 del ADR, el plan se escribe en el editor (pieza 3) y la consola va despues de la 2.0.0.

- 1 pasa: `tc2 identidad` desde la herramienta Bash sale `identidad rechazada motivo=identidad rol=persona`.
- 2 pasa: con la contencion, ni hooks (tampoco los del usuario) ni el `.mcp.json` del repo de prueba; el control sin contencion si los ejecuta.
- 3 falla: `dontAsk` nego Write y `git commit`, pero dejo ejecutar `git status` sin estar en allow (aprobacion automatica de ordenes de solo lectura). El filtro de entrada y el no cambio de modo si se cumplen; `set_permission_mode` sin filtrar por stdin responde success.
- 4 pasa: las dos variantes de C4 (secreto de un uso, recomendada, y bucle propio 127.a.b.c).
- 5 pasa: `apiKeySource: none`, `authMethod: claude.ai`; sin sesion iniciada no arranca y lo dice.
- 6 pasa: `--resume` mantiene la sesion y la transcripcion contiene los textos.

Commits: ab932f53 (informe en `docs/mediciones/poc-consola-n6/`), c6c53341 (adenda en F11-2, pieza 4, y celda de evidencia). Sin cambios en `crates/`. Restos borrados (`claude purge` del repo de prueba, carpeta de la PoC), hash de `~/.claude/settings.json` igual al inicial.

Hallazgos para N8 (TASK-271): dontAsk no basta (medir `--restricted`, `--tools` o reglas deny); `--setting-sources user` hereda el allow del usuario; el servidor no debe reenviar lineas que no construya; el ADR dice lista blanca de `accion.rs` y es lista negra (copiar `presencia::SSH_HEREDADAS`); mirar `is_error` y no solo `subtype`; `--bare` descartado.

Revision (taskcodetwo:code-quality-reviewer, local), ronda 1 verde, sin CRITICO ni IMPORTANTE. MENOR aceptados sin corregir:
- M1: el `Read` fuera del repo se cita como prueba de la condicion 3, pero `Read` estaba en el allow del usuario; es un riesgo para N8, no prueba de la condicion. El veredicto se sostiene solo con `git status`.
- M2: se habla de 13 filas de curl en C4, pero la fila 9 es el enlace de la direccion de bucle, no una peticion curl.

Desviaciones: pruebas extra sin turnos adicionales (`git commit` y `Read` fuera del repo) en la corrida 2; 3d con `acceptEdits`; `Path` del hijo ampliado con la carpeta de tc2; lista blanca de 27 variables sin acortar; no se pudo observar un posible aviso del cortafuegos (sin escritorio interactivo), declarado como limite. No se lanzo la verificacion completa de cargo: la tarea no toca codigo.

## Autorrevision

- 4D — c6c53341: helper buscado (tc2 identidad como sonda, SSH_HEREDADAS, transcripcion::ruta_de_sesion, claude purge), usos buscados (accion.rs quitada, servidor.rs host/origin), criterios citados, 0 tests mutados (sin codigo: PoC con controles positivos y negativos)

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 60 | 10 | 50 | 5.05 | 6.05 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 45 | 3 | 42 | 13.06 | 14.06 |
| total | 130 | 13 | 117 | 8.91 | 9.91 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-28T23:10:34Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-28T23:19:22Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-29T01:40:50Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T01:50:45Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T01:53:57Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-29T01:53:57Z | diseno | agente:a553b9c3c8d83a5e4 | 44 | 112263 | 1757726 | 36356 | - | 1906389 | - | - |
| 2026-12-29T01:53:57Z | implementacion | agente:a14070f61b748c33b | 98 | 153013 | 5519664 | 49518 | - | 5722293 | - | - |
| 2026-12-29T01:53:57Z | revision | agente:a42b318f675d6703e | 16 | 83222 | 658960 | 7931 | - | 750129 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a14070f61b748c33b | claude-opus-5-5 |
| agente:a42b318f675d6703e | claude-opus-5-5 |
| agente:a553b9c3c8d83a5e4 | claude-opus-5-5 |
