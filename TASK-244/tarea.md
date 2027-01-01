---
formato: 2
id: "TASK-244"
titulo: "F11-9a Bandeja Pendiente de ti en tc2 panel --json"
tipo: "feature"
sprint: 11
etiquetas: ["panel"]
complejidad: "media"
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-244-f11-9a-bandeja-pendiente-de-ti-en-tc2"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M05", "S02", "S05", "S14"], senales: ["puertas-seguridad:palabra:merge", "puertas-seguridad:palabra:puerta"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M05"], senales: ["puertas-seguridad:palabra:merge", "puertas-seguridad:palabra:puerta"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M05", "S09", "S11", "S12", "S14"], senales: ["puertas-seguridad:palabra:merge", "puertas-seguridad:palabra:puerta"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/auto/fase.rs", "desviacion:crates/tc2/src/auto/mod.rs", "desviacion:crates/tc2/src/panel/mod.rs", "desviacion:docs/adr/F11-1-panel-web.md"]}
estimacion:
  calculada: "2026-12-21T20:34:08Z"
  nivel: "carril+complejidad"
  n: 5
  por_fase: {implementacion: [70, 74], rondas: [0, 0], cierre: [49, 60]}
  total: [130, 169]
  agente: null
tokens_diseno: null
tokens_implementacion: 27384405
tokens_revision: 11532089
creado: "2026-12-21"
actualizado: "2026-12-22"
dependencias: ["TASK-240"]
---
## Objetivo

Parte a de la TASK-223 (troceada por la regla de una hora; plan en tareas/TASK-223/planificacion/plan-final.md, seccion Troceo, Parte a): la bandeja de tareas que esperan a la persona (puertas approve y merge-pr), solo lectura.

## Criterios de aceptacion

- [ ] tc2 panel --json trae pendiente_de_ti con exactamente las tareas en puerta approve y merge-pr de la rama de estado (test)
- [ ] La bandeja reutiliza auto::fase::Paso::Puerta, sin un segundo clasificador (Regla 4D)
- [ ] El contrato v1 solo crece de forma aditiva: no cambia ni quita campos existentes (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Implementada la bandeja `pendiente_de_ti` en `tc2 panel --json`: lista las tareas paradas en una puerta de la persona (`approve` y `merge-pr`) con `desde` (ultima transicion), clasificadas con `auto::fase::puerta_de` y las funciones comunes `auto::plan_redactado` y `auto::rama_de_tarea`, que usan tanto `auto::paso` como el panel (sin otra logica). Solo lectura y sin red. Adenda al ADR F11-1 con el campo y sus falsos negativos conocidos (check verde en CI sin guardar, rama solo remota).

Verificacion `tc2 verificar --perfil rapida` en verde (3171 s, sobre aa07b958); la verificacion 1 salio roja por un test inestable ajeno (friccion 28) y la 2 verde. Mutantes: 4 en la implementacion y 2 en la ronda 2, todos caen.

Revision por pares (rust-wasm-reviewer):
- Ronda 1 rojo: R1-dup-plan-redactado IMPORTANTE (copia de la deduccion de plan redactado de auto en el panel), R1-desde-sin-comprobar IMPORTANTE (asercion siempre cierta sobre `desde`), R1-esqueleto-sin-test MENOR. Corregidos en bc4133cd y aa07b958.
- Ronda 2 verde, sin hallazgos nuevos. Aceptados sin corregir (ciclo corto):
  - R1-aviso-config-espurio: `config_no_leida` sale tambien con sin-base o sin-config (el suelo normal, que auto acepta sin aviso) y es un codigo de `avisos[]` que el ADR no lista.
  - R1-exige-plan-sin-congelado: `exige_plan` solo mira el carril declarado; sin modo congelado o sin roles `auto` se detiene y el panel muestra la puerta `approve` (falso positivo posible).

## Autorrevision

- 4D — 22e3ebec: helper buscado (auto::fase::Paso::Puerta, paso_de, informe_del_commit), usos buscados (puerta_de reexportada, sin segundo clasificador de approve), criterios citados C1-C3, 4 tests mutados (4 en rojo)
- 4D ronda 2 — aa07b958: helper buscado (plan_redactado y rama_de_tarea extraidos en auto), usos buscados (auto::paso, panel::puertas_de, es_esqueleto en plan/aprobar), criterios citados (R1-dup, R1-desde, R1-esqueleto), 2 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 70 | 90 | 20 | 0.22 | 0.78 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 49 | 90 | 41 | 0.46 | 0.54 |
| total | 130 | 180 | 50 | 0.28 | 0.72 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-21T19:37:09Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T19:38:16Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-21T20:34:08Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-22T01:10:30Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-22T07:12:28Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-22T07:12:28Z | implementacion | agente:af29408a75b4be4e4 | 260 | 261821 | 27064421 | 57903 | - | 27384405 | - | - |
| 2026-12-22T07:12:28Z | revision | agente:a06969e9017fa05f0 | 130 | 315125 | 7956569 | 37717 | - | 8309541 | - | - |
| 2026-12-22T07:12:28Z | revision | agente:ae300348795abecd5 | 68 | 215854 | 2991082 | 15544 | - | 3222548 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a06969e9017fa05f0 | claude-opus-5-5 |
| agente:ae300348795abecd5 | claude-sonnet-5-5 |
| agente:af29408a75b4be4e4 | claude-sonnet-5-5 |
