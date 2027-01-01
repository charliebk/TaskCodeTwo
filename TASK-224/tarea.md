---
formato: 2
id: "TASK-224"
titulo: "Agentes de rol y revisoras propios de tc2, sin depender del plugin legado"
tipo: "fix"
sprint: 0
etiquetas: ["plugin"]
complejidad: null
carril: "fix"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-224-agentes-de-rol-y-revisoras-propios-de"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M02", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:palabra:carril"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M02"], senales: ["puertas-seguridad:palabra:carril"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: [], regla: null, reglas: ["M02", "S09", "S11", "S12", "S14"], senales: ["puertas-seguridad:palabra:carril"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:.gitattributes", "desviacion:docs/adr/F1-15-seleccion-de-skills-agentes-y-modelo.md", "diluvio:1065/550"]}
estimacion:
  calculada: "2026-12-19T19:57:21Z"
  nivel: "repo"
  n: 237
  por_fase: {implementacion: [45, 65], rondas: [0, 45], cierre: [36, 59]}
  total: [95, 144]
  agente: null
tokens_diseno: 611353
tokens_implementacion: 9654789
tokens_revision: 2560670
creado: "2026-12-19"
actualizado: "2026-12-19"
dependencias: []
---
## Objetivo

Que tc2 plan y tc2 auto nombren agentes y skills que instala el propio plugin de tc2, no los de taskcode-plugin (TaskCode 0.23): hoy tc2 avisa no-instalado:taskcode-plugin:brainstorm-* y no-instalado:taskcodetwo:code-quality-reviewer, y con el plugin legado apagado (como en este repo) una sesion nueva no tiene con que planificar ni revisar. Hallazgo 11 del uso real (TASK-221).

## Criterios de aceptacion

- [ ] tc2 plan en este repo no da avisos no-instalado con solo el plugin de tc2 instalado
- [ ] tc2 auto da revisoras no vacia para un cambio de .taskcode/config.yml en carril riesgo-alto
- [ ] Una sesion nueva con el plugin legado apagado puede lanzar todos los roles y revisoras que nombran las peticiones

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

tc2 ya no depende del plugin legado para planificar ni para revisar: los seis agentes de rol viven en `plugin/agents/` con id `taskcodetwo:brainstorm-<rol>`, y la revision nunca queda sin revisora (fila S16 del ADR F1-15).

### Commits

- `03ade627`: `plugin/agents/brainstorm-{arquitectura,riesgos,testing,dominio,rendimiento,unificador}.md`, copias propias de los de la 0.23 adaptadas a tc2 (el unificador no publica; quien lo lanza guarda con `tc2 plan guardar`); `plugin/agents/** text eol=lf` en `.gitattributes`.
- `29e00711`: ADR F1-15, filas S02-S05 con prefijo `taskcodetwo:` y adenda; S07 (`task-workflow`) se queda en el legado. Fila nueva S16 (`revisoras-vacias` -> `generica-suelo`) con soporte en `seleccion/tabla.rs` y `seleccion/mod.rs`. Tests y fixtures de seleccion, plan y aprobar al prefijo nuevo; historicos de metricas sin tocar.
- `8d44036a`: tests C1, C2, C3 y convivencia.
- `1842c124`: `tests/revision.rs` fijaba `revisoras=` vacia (el fallo que arregla la tarea); ahora espera la generica como suelo.
- `d8d0ef76`: correcciones de la revision (R1, R3, R4, R5).

### Causa real del criterio 2

`tc2 revisoras` con `.taskcode/config.yml` en riesgo-alto: S09 elegia la generica, S14 la quitaba por `no-instalado:taskcodetwo:code-quality-reviewer` (el plugin de tc2 no esta instalado en esta maquina) y la revision pasaba con cero revisores. S16 la devuelve como suelo, con su aviso una sola vez, para que la falta se vea en vez de pasar como revisada.

### Criterios

- C1 (tc2 plan sin avisos `no-instalado` con solo el plugin de tc2): cumplido en el repo; `plan_anota_modelos_distintos` con la fixture de agentes reales y `avisos=""`.
- C2 (revisoras no vacia con config en riesgo-alto): cumplido; `config_en_riesgo_alto_nunca_queda_sin_revisora` (unitario) y `config_en_riesgo_alto_nunca_da_revisoras_vacia` (binario).
- C3 (sesion nueva sin el legado lanza todos los roles): **PENDIENTE DE RELEASE**. El repo trae los agentes y `tests/plugin.rs::los_roles_del_adr_estan_en_el_plugin` lo comprueba, pero `plugin.json` sigue en `0.1.0-rc.1` (atado a la version del workspace) y el tag instalable `plugin-v0.1.0-rc.1` no trae `plugin/agents`; `cli.lock` solo sale de una release publicada. Hasta la siguiente release (decision de Carlos) una sesion nueva no ve `taskcodetwo:brainstorm-*`. Tampoco se pudo hacer la prueba manual en sesion limpia: `taskcodetwo` no esta en `installed_plugins.json` de esta maquina.

### Mutaciones (cada test nuevo, rojo con la mutacion y restaurado)

- `los_roles_del_adr_estan_en_el_plugin`: cambiar `name:` de un agente; S05 vuelto a `taskcode-plugin:`.
- `plan_anota_modelos_distintos`: borrar `plugin/agents/brainstorm-riesgos.md`.
- `con_el_legado_instalado_la_seleccion_sigue_siendo_la_de_tc2`: `instalado()` que mapea `taskcodetwo:` a `taskcode-plugin:`.
- `config_en_riesgo_alto_nunca_queda_sin_revisora` y `sin_revisoras_de_dominio_instaladas_entra_la_generica`: quitar el `push` del suelo (3 tests rojos).
- `config_en_riesgo_alto_nunca_da_revisoras_vacia`: quitar S16 del ADR.
- `el_suelo_no_repite_el_aviso_de_la_generica`: quitar la comprobacion de aviso repetido.

### Verificacion

`tc2 verificar --perfil rapida`: rojo en la primera pasada (`tests/revision.rs`, corregido en `1842c124`), verde en `1842c124` (2319 s) y en `d8d0ef76` (2463 s; lib 804 ok, 2 ignorados).

### Revision por pares (local; tc2 dio `revisoras=[]` porque el binario instalado aun no lleva S16)

Revisora `taskcode-plugin:rust-wasm-reviewer`, agente independiente con opus.

- Ronda 1 (`1842c124`): rojo, 0-2-3.
  - IMPORTANTE R1: la adenda del ADR quedo corrompida (escapes de PowerShell convertidos en tabuladores y CR). Corregido: reescrita, 0 tabuladores y 0 CR.
  - IMPORTANTE R2: no se subio la version del plugin ni `cli.lock`. No corregible sin release; documentado en la adenda («Distribucion»). En la ronda 2 el revisor lo baja a MENOR y queda abierto: C3 pendiente de release.
  - MENOR R3: S16 tomaba la generica de S09 e ignoraba su columna. Corregido: usa el id de su fila.
  - MENOR R4: aviso `no-instalado` repetido. Corregido con test.
  - MENOR R5: la adenda decia que un test cubria `roles_de`. Corregido el texto.
- Ronda 2 (`d8d0ef76`): verde, 0-0-1 (R2 abierto como MENOR); informe `TASK-224/revision/revision-ia-d8d0ef760a21.json`.

### Para Carlos

- Para que C3 se cumpla de verdad hace falta una release del plugin (`0.1.0-rc.2` o la que decidas) e instalar `taskcodetwo` en esta maquina.
- `review` avisa `desviacion:.gitattributes` y `desviacion:docs/adr/...` (el ADR es la fuente de la seleccion: falso positivo) y `diluvio:1065/550` (seis agentes copiados del legado).

## Autorrevision

- 4D — 1842c124: helper buscado, usos buscados, criterios citados, 7 tests mutados
- 4D ronda 2 — d8d0ef76: helper buscado, usos buscados, criterios citados, 1 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 45 | 89 | 44 | 0.50 | 0.50 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 36 | 52 | 16 | 0.30 | 0.70 |
| total | 95 | 141 | 46 | 0.33 | 0.67 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-19T19:52:47Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-19T19:57:07Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-19T19:57:21Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-19T21:26:37Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-19T22:18:21Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-19T22:18:21Z | diseno | agente:a621b1fccf734f981 | 26 | 39195 | 354507 | 7067 | - | 400795 | - | - |
| 2026-12-19T22:18:21Z | diseno | agente:adc49d439b409bdc6 | 10 | 26162 | 82322 | 3326 | - | 111820 | - | - |
| 2026-12-19T22:18:21Z | diseno | agente:af13351bdf6dd9add | 8 | 30189 | 63796 | 4745 | - | 98738 | - | - |
| 2026-12-19T22:18:21Z | implementacion | agente:a1a8abf5e46067884 | 134 | 207749 | 9402686 | 44220 | - | 9654789 | - | - |
| 2026-12-19T22:18:21Z | revision | agente:acc5b7d3e611af69b | 40 | 313775 | 2226695 | 20160 | - | 2560670 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a1a8abf5e46067884 | claude-sonnet-5-5 |
| agente:a621b1fccf734f981 | claude-sonnet-5-5 |
| agente:acc5b7d3e611af69b | claude-opus-5-5 |
| agente:adc49d439b409bdc6 | claude-sonnet-5-5 |
| agente:af13351bdf6dd9add | claude-sonnet-5-5 |
