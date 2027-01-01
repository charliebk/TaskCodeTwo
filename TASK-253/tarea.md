---
formato: 2
id: "TASK-253"
titulo: "orden tc2 dependencias con persona exigida (parte c de TASK-250)"
tipo: "feature"
sprint: 0
etiquetas: ["cli"]
complejidad: "media"
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-253-orden-tc2-dependencias-con-persona"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M05", "S02", "S05", "S14"], senales: ["puertas-seguridad:palabra:identidad"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M05"], senales: ["puertas-seguridad:palabra:identidad"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M05", "S09", "S11", "S12", "S14"], senales: ["puertas-seguridad:palabra:identidad"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-23T04:22:02Z"
  nivel: "carril+complejidad"
  n: 9
  por_fase: {implementacion: [74, 135], rondas: [0, 0], cierre: [60, 91]}
  total: [169, 225]
  agente: null
tokens_diseno: null
tokens_implementacion: 6198916
tokens_revision: 5811717
creado: "2026-12-23"
actualizado: "2026-12-23"
dependencias: ["TASK-252"]
---
## Objetivo

La orden tc2 dependencias TASK-NNN --quitar --poner, lanzada solo por una persona, sobre la operacion CambiarDependencias, para repuntar TASK-133 y TASK-134 que dependen de tareas descartadas.

## Criterios de aceptacion

- [ ] tc2 dependencias TASK-NNN --quitar TASK-AAA --poner TASK-BBB (repetibles) sale con ok y la lista nueva; un agente sale rechazada motivo=identidad rol=persona sin escribir; documentada en docs/referencia.md y .en.md
- [ ] Tras repuntar TASK-133 y TASK-134 a las partes de TASK-131 y TASK-132, tc2 next deja de listar depende-de-descartada para ellas (el repunte real lo lanza la persona)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Parte c de la TASK-250: orden `tc2 dependencias TASK-NNN [--quitar TASK-AAA]... [--poner TASK-BBB]...` sobre la operacion `CambiarDependencias` (TASK-252).

- Puerta de persona con `identidad::exigir_persona` (como `approve` y `confiar`): un agente sale `dependencias rechazada motivo=identidad rol=persona`, codigo 3, sin escribir. Sin variable de escape.
- Operacion en seco y luego `roadmap::transaccion_con_roadmap` (ROADMAP en el mismo commit); salida `dependencias ok id=.. commit=.. dependencias=<lista>`; `sin-cambios` sin commit; aviso de descartadas; referencia inexistente da `uso` (2) y ciclo `rechazada` (3). Mensajes propios (`DEPENDENCIA_INEXISTENTE`, `DEPENDENCIAS_CICLO`, `DEPENDENCIAS_SIN_PERSONA`); `alta::exigir_existentes` recibe el mensaje, `new` e `import` conservan el suyo. `docs/referencia.md` y `.en.md` regeneradas.
- Commit b006ee63. Tests de integracion `tests/dependencias.rs` (agente rechazado sin escribir, persona cambia en un commit con el ROADMAP, rechazos sin escribir, criterio 3: `next` deja de listar `depende-de-descartada` tras repuntar) y un unitario, mutados. Verificacion rapida verde (2279 s).
- El repunte real de TASK-133 y TASK-134 lo lanza la persona (la puerta impide al agente).

### Revision (ronda 1, opus): verde, 0-0-4 (aceptados)
- H1: `git::traer` va antes de la puerta: un agente sin red sale `sinred` (4) y no `rechazada` (3).
- H2: `--quitar --poner` toma `--poner` como valor y una errata en `--quitar` sale `sin-cambios` con codigo 0 en vez de `uso motivo=sin-dependencia`.
- H3: ningun test recorre el paso de los avisos por el binario.
- H4: ningun test fija el mensaje de `new` ante una dependencia inexistente.

### Seguimiento
- H1 y H2 (contrato de la orden) en una tarea pequena.
- Riesgo residual (fuera del diff, del revisor): la puerta solo existe en el cliente; una anotacion `dependencias|...` pendiente se reaplicaria sin persona y un agente con push puede editar `tarea.md` directamente. Una puerta real exigiria comprobarlo en el servidor (CI de la rama de estado).

## Autorrevision

- 4D — b006ee63: helper buscado (paso_replanificar, exigir_persona, sin_persona, transaccion_con_roadmap, aviso_descartadas, referencia_a_uso, exigir_existentes con mensaje), usos buscados (new e import conservan su mensaje), criterios citados C1 y C2, 5 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 74 | 51 | 23 | 0.44 | 1.44 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 60 | 14 | 46 | 3.31 | 4.31 |
| total | 169 | 65 | 104 | 1.59 | 2.59 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-23T02:33:08Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T02:34:24Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-23T04:22:02Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T05:13:22Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T05:27:17Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-23T05:27:17Z | implementacion | agente:a52ea897420110234 | 80 | 214941 | 5947931 | 35964 | - | 6198916 | - | - |
| 2026-12-23T05:27:17Z | revision | agente:a69e23237e67deba0 | 90 | 173402 | 5610447 | 27778 | - | 5811717 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a52ea897420110234 | claude-sonnet-5-5 |
| agente:a69e23237e67deba0 | claude-opus-5-5 |
