---
formato: 2
id: "TASK-241"
titulo: "F11-4b App Vue embebida en tc2 panel: build reproducible con xtask web"
tipo: "feature"
sprint: 11
etiquetas: ["panel", "vue"]
complejidad: "media"
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-241-f11-4b-app-vue-embebida-en-tc2-panel"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M05", "S02", "S05", "S14"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M05"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M05", "S09", "S12", "S14"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:.gitattributes", "desviacion:.gitignore", "diluvio:2139/2000"]}
estimacion:
  calculada: "2026-12-21T20:33:55Z"
  nivel: "carril+complejidad"
  n: 5
  por_fase: {implementacion: [70, 74], rondas: [0, 0], cierre: [49, 60]}
  total: [130, 169]
  agente: null
tokens_diseno: null
tokens_implementacion: 47634944
tokens_revision: 10805027
creado: "2026-12-21"
actualizado: "2026-12-22"
dependencias: ["TASK-240"]
---
## Objetivo

Parte b de la TASK-132 (troceada por la regla de una hora; plan en tareas/TASK-132/planificacion/plan-final.md, seccion Troceo, Parte b): la app Vue con SFC precompilados sustituye la pagina estatica de la TASK-240.

## Criterios de aceptacion

- [ ] La app Vue sustituye la pagina estatica y muestra las pestanas Dashboard y Planificacion con tema claro y oscuro (test)
- [ ] Los ficheros de la web van embebidos en el ejecutable y el build sigue siendo reproducible (F2-1): dist versionado con nombres fijos, generado solo por cargo xtask web
- [ ] Un test Rust falla si web/src o el lockfile cambian sin regenerar el dist (manifiesto de hashes)
- [ ] Funciona sin Node instalado y sin red en tiempo de ejecucion, y la CI de Rust no necesita Node

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Implementada la app Vue del panel en `crates/tc2/web/` (vue 3.5.48, vite 8.4.5, @vitejs/plugin-vue 6.1.2 con versiones exactas y lockfile), con pestanas Dashboard y Planificacion, tema claro/oscuro e i18n. El dist con nombres fijos se versiona en `crates/tc2/web/dist/` con `manifiesto.json` (sha256 de fuentes, lockfile y dist, calculado por `distribucion::manifiesto`), lo regenera `cargo xtask web` y `panel/web.rs` lo embebe con `include_bytes!`; se borra `panel/estatico/`. `.gitattributes` y `.gitignore` adaptados. Corrige tambien el mojibake de `panel/servidor.rs` (MENOR H1 de la TASK-240).

Verificacion: `tc2 verificar` rechaza en el worktree (sin-confianza: la tarea cambia `xtask/src`, friccion 29 para la 210). En su lugar: fmt, clippy -D warnings y `cargo test --workspace` en verde del implementador; el revisor repitio la suite completa (1657 ok) y comprobo que `npm ci` + `vite build` reproducen los mismos sha256 del manifiesto. Mutantes: 14 en la implementacion y 4 en la ronda 2, todos caen.

Revision por pares (code-quality-reviewer):
- Ronda 1 rojo: I1 IMPORTANTE (el test de C1 buscaba textos de i18n y no detectaba quitar la pestaña), I2 IMPORTANTE (ningun test comparaba web/dist con RECURSOS), M1 MENOR (`carga_externa` no veia `import("https://...")`), M2 MENOR (accesibilidad de pestanas). Corregidos I1, I2 y M1 en e4dfbe76 y c656d85a.
- Ronda 2 verde. Aceptados sin corregir (ciclo corto):
  - M2: a las pestanas les faltan `aria-controls`, `tabindex` y `aria-labelledby` (corregirlo regenera el dist).
  - N1: el caso de WebSocket del test usa una forma que no existe en JS; `new WebSocket("wss://...")` no lo detecta `carga_externa` (la CSP `default-src 'self'` lo bloquea igual).
- No verificado: que vite genere el mismo dist en Linux, la app en un navegador real y `xtask verificar --perfil completa`. Queda abierta la decision de Carlos sobre versionar el dist.

## Autorrevision

- 4D — ac01f595: helper buscado (sha256 de distribucion, tabla y servicio de panel/web.rs), usos buscados (manifiesto en xtask web y test de tc2; carga_externa en test unitario e integracion), criterios C1-C4 citados, 14 tests mutados
- 4D ronda 2 — c656d85a: helper buscado (carga_externa y RECURSOS existentes), usos buscados (tests de panel::web y panel_servidor), criterios citados (I1, I2, M1 de la ronda 1), 4 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 70 | 135 | 65 | 0.48 | 0.52 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 49 | 91 | 42 | 0.46 | 0.54 |
| total | 130 | 226 | 96 | 0.43 | 0.57 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-21T19:26:03Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T19:29:29Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-21T20:33:55Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-22T02:12:12Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-22T06:16:32Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-22T06:16:32Z | implementacion | agente:a7deaf898cae6a0b7 | 494 | 495532 | 47033545 | 105373 | - | 47634944 | - | - |
| 2026-12-22T06:16:32Z | revision | agente:a5472afcdaf7e35ff | 170 | 276910 | 10481891 | 46056 | - | 10805027 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a5472afcdaf7e35ff | claude-opus-5-5 |
| agente:a7deaf898cae6a0b7 | claude-sonnet-5-5 |
