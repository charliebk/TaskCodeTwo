---
formato: 2
id: "TASK-264"
titulo: "Panel: tres familias de pestanas Informacion, Trabajo y Accion"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-264-panel-tres-familias-de-pestanas"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura"], reglas: ["M04", "S02", "S14"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M04", "S09", "S12", "S14", "S16"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-28T11:32:00Z"
  nivel: "carril"
  n: 20
  por_fase: {implementacion: [72, 118], rondas: [0, 0], cierre: [57, 91]}
  total: [136, 184]
  agente: null
tokens_diseno: 3971073
tokens_implementacion: 8573001
tokens_revision: 1939555
creado: "2026-12-26"
actualizado: "2026-12-28"
dependencias: ["TASK-263"]
---
## Objetivo

Separar el panel en tres familias con cabecera, color e icono propios (ADR F11-2, pieza 1). Accion se carga en diferido y no existe en modo lectura.

## Criterios de aceptacion

- [ ] Accion no aparece en el DOM ni se descarga en modo lectura (test)
- [ ] En lectura sigue el 405 a todo lo que no sea GET/HEAD (test)
- [ ] Informacion y Trabajo no tienen controles que cambien estado (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

### Implementado

- Tres familias de pestañas en el panel, cada una con barra de color, icono SVG, nombre y descripción (el color nunca va solo): Información (azul, ojo), Trabajo (violeta, pulso; recibe Planificación) y Acción (ámbar, rayo). El contenido se enmarca con el color de la familia activa, Acción lleva aviso fijo de Windows Hello y la cabecera muestra la pastilla del modo.
- Acción vive en `web/src/accion/` y Vite la emite como chunk aparte `app-accion.js`, cargado con `defineAsyncComponent` solo con `v-if="trabajo"`.
- Servidor: `web.rs` separa `RECURSOS` y `RECURSOS_TRABAJO`; `buscar(ruta, trabajo)` solo consulta la segunda con `tc2 panel --trabajo` (llamador único en `servidor.rs`). En lectura el chunk da 404.
- Acción trae solo la Bandeja, de solo lectura; los botones llegan con la TASK-268.
- `dist` regenerado con `cargo xtask web`; ayuda de `tc2 panel` y `docs/referencia*.md` regeneradas.
- Desviaciones menores del plan: `Icono.vue` para no duplicar el SVG; helper `peticion()` en los tests; `solo_accion_puede_escribir` reutiliza el listado de `distribucion::manifiesto::calcular`.

### Evidencia

- 7 tests (criterios 1-3), cada uno comprobado por mutación (rojo visto y restaurado).
- `tc2 verificar --perfil rapida` en verde (2929 s) sobre 9420f959.
- Navegador (Chrome DevTools, build de debug): en lectura `familia-accion` y `pestana-bandeja` no existen y no se pide `app-accion.js`; con `--trabajo` aparecen y el chunk se pide una vez. Capturas tomadas en los dos modos.

### Revisión

- Ronda 1 (taskcodetwo:code-quality-reviewer): verde, 0 CRÍTICO, 0 IMPORTANTE, 2 MENOR. Se aceptan sin corregir (ciclo corto):
  - H1 (MENOR): ningún test fija que el cliente no pida el chunk en lectura; lo impide `v-if="trabajo"` (`App.vue:91`). La garantía real (404 del servidor) sí está probada. El test de DOM en navegador queda para la TASK-136.
  - H2 (MENOR): en `en_lectura_todo_lo_que_no_es_get_head_da_405` la espera de 100 ms y la aserción del ejecutor vacío no pueden fallar en lectura; es redundante, no una premisa falsa.

### Fuera de alcance

- Con el build de debug, `/api/v1/panel` tarda unos 27 s en este repo; ya pasaba antes.

## Autorrevision

- 4D — 9420f959: helper buscado (Icono.vue unifica el SVG, peticion() en tests, listado de src desde manifiesto::calcular), usos buscados (buscar() con su unico llamador servidor.rs:566), criterios 1-3 citados, 7 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 72 | 53 | 19 | 0.35 | 1.35 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 57 | 8 | 49 | 6.48 | 7.48 |
| total | 136 | 61 | 75 | 1.23 | 2.23 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-28T00:35:35Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-28T00:43:21Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-28T11:32:00Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-28T12:35:21Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-28T12:42:58Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-28T12:42:58Z | diseno | agente:a55b6ae02ee661b2b | 62 | 141762 | 3795996 | 33253 | - | 3971073 | - | - |
| 2026-12-28T12:42:58Z | implementacion | agente:adffd37fe5abe53b0 | 118 | 184120 | 8344214 | 44549 | - | 8573001 | - | - |
| 2026-12-28T12:42:58Z | revision | agente:af691f997440d3d27 | 36 | 126324 | 1797493 | 15702 | - | 1939555 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a55b6ae02ee661b2b | claude-opus-5-5 |
| agente:adffd37fe5abe53b0 | claude-opus-5-5 |
| agente:af691f997440d3d27 | claude-opus-5-5 |
