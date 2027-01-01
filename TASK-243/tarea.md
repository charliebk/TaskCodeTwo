---
formato: 2
id: "TASK-243"
titulo: "F11-3b Coste por tarea en tc2 panel --json"
tipo: "feature"
sprint: 11
etiquetas: ["panel", "coste"]
complejidad: "simple"
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-243-f11-3b-coste-por-tarea-en-tc2-panel-json"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M04", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:palabra:token"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], senales: ["puertas-seguridad:palabra:token"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: [], regla: null, reglas: ["M04", "S09", "S11", "S12", "S14"], senales: ["puertas-seguridad:palabra:token"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/panel/datos.rs", "desviacion:crates/tc2/src/panel/mod.rs", "desviacion:docs/adr/F11-1-panel-web.md"]}
estimacion:
  calculada: "2026-12-22T06:17:16Z"
  nivel: "carril"
  n: 9
  por_fase: {implementacion: [70, 135], rondas: [0, 0], cierre: [49, 91]}
  total: [130, 225]
  agente: null
tokens_diseno: null
tokens_implementacion: 10075710
tokens_revision: 4128910
creado: "2026-12-21"
actualizado: "2026-12-22"
dependencias: ["TASK-242"]
---
## Objetivo

Parte b de la TASK-131 (troceada por la regla de una hora; plan en tareas/TASK-131/planificacion/plan-final.md, seccion Troceo, Parte b): tc2 panel --json expone el coste de metricas::coste en tareas[].coste y en coste raiz, solo aditivo al contrato v1.

## Criterios de aceptacion

- [ ] tc2 panel --json da tareas[].coste por fase (modelo, tokens, usd_micro, exacto, estimado) y un coste raiz con el total, equivalente_api y fuente_tarifa (test)
- [ ] El total raiz es la suma exacta de las tareas y los campos existentes del contrato v1 no cambian (test)
- [ ] Adenda al ADR F11-1 que nombra metricas::coste como dueno de los campos nuevos

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Implementado el coste por tarea y de proyecto en `tc2 panel --json`: `tareas[].coste` (`equivalente_api`, `usd_micro`, `completo`, `exacto`, `fuente_tarifa`, `fases[]`, `avisos[]`) y `coste` en la raiz como suma de las tareas. El panel no calcula: llama a `metricas::coste::de_tarea` y `de_proyecto` (TASK-242) y lee `tarifas` de la config con `config::de_base_o_suelo`. Contrato solo aditivo (`version` 1, `tokens` igual). Adenda TASK-243 en el ADR F11-1 (coste medio por terminada y `por_dia[]` quedan para F11-5).

Verificacion `tc2 verificar --perfil rapida` en verde (3131 s). Mutantes: 11 del implementador, todos caen; del revisor, 2 caen y 3 sobreviven (ver abajo).

Revision por pares (rust-wasm-reviewer), ronda 1 verde. MENOR aceptados sin corregir (ciclo corto):
- H1: ningun test fija `avisos` ni `estimado` dentro de `fases[]` ni hay fixture solo-total en el panel (`datos.rs:273`); sobreviven los mutantes `avisos: Vec::new()` y `estimado: false`. tc2 lo rechazo como `severidad-bajo-minimo-4d` (disfraz por debajo de IMPORTANTE) y se deja anotado aqui.
- H2: `coste_sin_fila` no se ejecuta en los tests (`datos.rs:313`); sobrevive `completo: false`.
- H3: una config invalida falla cerrado con `de_base_o_suelo` (`panel/mod.rs:64`), como deciden las «Decisiones tomadas» del plan, pero cualquier error de config (no solo de `tarifas`) tumba `tc2 panel` y el futuro `GET /api/v1/panel`; la politica 4D-20 (`de_base_o_suelo_con_aviso`) no falla nunca. Documentado en la adenda; lo decide Carlos.

Integracion con develop (TASK-244): conflicto solo en el ADR F11-1 (se conservan las dos adendas, tc2 actualizar-rama, 7d331893) y ajuste del test contrato_v1_solo_crece_de_forma_aditiva para admitir coste (d4202326). Verificacion 3 en verde (2421 s). Ronda 2 verde, sin hallazgos; observacion MENOR aceptada: panel_de lee la config con de_base_o_suelo y puertas_de la relee con de_base_o_suelo_con_aviso (lectura duplicada con politicas distintas; se podria pasar la ya leida).

## Autorrevision

- 4D — f4cc9e91: helper buscado (metricas::coste::de_tarea y de_proyecto, config::de_base_o_suelo), usos buscados (panel/datos.rs y panel/mod.rs, sin calculo propio), criterios citados (C1-C4 del plan), 11 tests mutados
- 4D ronda 2 — d4202326: helper buscado (tc2 actualizar-rama), usos buscados (contrato_v1_solo_crece_de_forma_aditiva de TASK-244 frente a coste de TASK-243), criterios citados (criterio 3 de TASK-244 y contrato aditivo de TASK-243), 0 tests mutados (solo integracion)

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 70 | 142 | 72 | 0.51 | 0.49 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 49 | 135 | 86 | 0.64 | 0.36 |
| total | 130 | 277 | 147 | 0.53 | 0.47 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-21T16:46:16Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T16:47:16Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-22T06:17:16Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-22T09:03:33Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-22T13:14:42Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-22T13:14:42Z | implementacion | agente:abce7d4e571fa904a | 150 | 692299 | 9347348 | 35913 | - | 10075710 | - | - |
| 2026-12-22T13:14:42Z | revision | agente:a07da7aa6c026e064 | 90 | 478548 | 3634787 | 15485 | - | 4128910 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a07da7aa6c026e064 | claude-sonnet-5-5 |
| agente:abce7d4e571fa904a | claude-sonnet-5-5 |
