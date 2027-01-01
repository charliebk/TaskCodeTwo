---
formato: 2
id: "TASK-258"
titulo: "finish por POST del panel con una tarea y la punta de la rama exigida"
tipo: "feature"
sprint: 11
etiquetas: ["panel", "seguridad"]
complejidad: null
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-258-finish-por-post-del-panel-con-una-tarea"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M04", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], senales: ["puertas-seguridad:etiqueta:seguridad"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M04", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:etiqueta:seguridad"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-29T16:32:00Z"
  nivel: "carril+complejidad+tamano"
  n: 8
  por_fase: {implementacion: [57, 96], rondas: [0, 0], cierre: [27, 60]}
  total: [99, 163]
  agente: null
tokens_diseno: 5945339
tokens_implementacion: 11103804
tokens_revision: 3177320
creado: "2026-12-25"
actualizado: "2026-12-29"
dependencias: ["TASK-246"]
---
## Objetivo

Seguimiento de la TASK-246: permitir finish desde el panel por POST solo con N=1, comprobando antes de integrar que la punta de la rama es la confirmada en el desafio (hoy terminar_confirmado no la revalida y sin rama vale '-').

## Criterios de aceptacion

- [ ] finish por POST con N mayor que 1 se rechaza (test)
- [ ] Si la punta de la rama cambia tras el gesto, finish se rechaza sin integrar (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

**Implementado** (commit 109a841a, PR 52):
- `finish --confirmar so` exige en `integrar` que el `head` de `merge_de_la_rama` (una sola lectura, la que cierra) sea la punta firmada en el desafio; si no, `rechazada motivo=version-cambiada rama=<r>` sin escribir. `paso` recibe `confirmada: Option<&str>` (terminal: `None`).
- Punta `-`: `rechazada motivo=sin-punta` antes del gesto y sin red (D6). Hotfix confirmado: `carril-no-soportado` antes de integrar (D3).
- Panel: el POST admite `finish` con exactamente 1 tarea (`400 tareas-invalidas` sin lanzar), `version` ausente o null en finish y obligatoria en approve (`400 cuerpo-invalido`), lanza con el verbo pedido; `Verbo::dialogos` (approve 1+N, finish 1).
- i18n: `PUNTA_CAMBIADA`, `SIN_PUNTA`, `HOTFIX_CONFIRMADO` en es/en.
- ADR: adenda TASK-258 en F11-1; seguimiento de la decision 1 de TASK-246 cumplido.

**Divergencias con el plan**: ajuste de `tests/aprobar.rs::confirmar_so_por_el_binario_va_al_camino_confirmado` (con D6 el finish de una tarea sin rama sale sin-punta); T1.1 comprueba algo mas que el plan; T2.3 comprueba refs del bare, estado y worktree en vez de la huella completa (el rechazo va tras el fetch).

**Verificacion**: `tc2 verificar --perfil rapida` en verde (2802 s); 9 mutantes del implementador y 6 del revisor, todos en rojo. La prueba manual en Windows desde el panel no se ha hecho (sin boton en la UI hasta N5, D5).

**Revision** (ronda 1, code-quality-reviewer, independiente): VERDE, 0 CRITICO, 0 IMPORTANTE, 1 MENOR.
- H1 (MENOR, aceptado sin corregir por ciclo corto, llevado a la tarea de seguimiento TASK-289): el test del binario ya no fija que finish --confirmar so use el confirmador real, porque la tarea del fixture no tiene rama y sale sin-punta antes.
- Observaciones (tambien en TASK-289): el hotfix confirmado pide el gesto antes de rechazarse; la ayuda de finish no nombra los rechazos nuevos; la tabla de la adenda no tiene fila para D5.

**Limites aceptados**: sin fetch antes del gesto (rechazo falso posible con ref local vieja, se resuelve reintentando; raiz en N2); Hello facial vale presente; tc2 compilado por el agente no contenido (TASK-257).

## Autorrevision

- 4D — 109a841a: helper buscado (version_de_la_rama, merge_de_la_rama, motivo version-cambiada, Verbo::orden, Fijo.durante, Apunta), usos buscados (paso/integrar en terminar, post_trabajo, dialogos en trabajo.rs, aprobar.rs), criterios citados (F11-1 decision 1 adenda TASK-246, N2/N5), 9 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 57 | 71 | 14 | 0.19 | 0.81 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 27 | 13 | 14 | 1.01 | 2.01 |
| total | 99 | 84 | 15 | 0.18 | 1.18 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-29T15:49:10Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T15:57:40Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-29T16:32:00Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T17:45:06Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T17:58:30Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-29T17:58:30Z | diseno | agente:a5e1ecd915ea1fbf1 | 94 | 185076 | 5722629 | 37540 | - | 5945339 | - | - |
| 2026-12-29T17:58:30Z | implementacion | agente:ad998e197ea34e4c4 | 144 | 207212 | 10854721 | 41727 | - | 11103804 | - | - |
| 2026-12-29T17:58:30Z | revision | agente:af3be8f7116c322c6 | 48 | 152527 | 3006201 | 18544 | - | 3177320 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a5e1ecd915ea1fbf1 | claude-opus-5-5 |
| agente:ad998e197ea34e4c4 | claude-opus-5-5 |
| agente:af3be8f7116c322c6 | claude-opus-5-5 |
