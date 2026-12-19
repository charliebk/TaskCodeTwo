---
formato: 2
id: "TASK-171"
titulo: "F9-0 Rectificar el H9: piloto unico en Topoplanet"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: "simple"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-171-f9-0-rectificar-el-h9-piloto-unico-en-to"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1047565
tokens_implementacion: 2949884
tokens_revision: 1216081
creado: "2026-12-01"
actualizado: "2026-12-01"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Carlos decidio el 2026-11-28 que el piloto de la 2.0 se hace solo en Topoplanet (C:\Users\nullcad2025\Documents\sources\Personal\Topoplanet), que sustituye a OpenDockTrading (TASK-069) y a ToolsaWeb (TASK-070). Esta tarea rectifica la planificacion del H9 sin tocar codigo: TASK-069 pasa a ser el piloto en Topoplanet (titulo, objetivo y criterios: Topoplanet actualizado con taskctl actualizar y 10 tareas con la 2.0, metricas frente a la 0.16); TASK-070 se descarta con su motivo (decision de Carlos 2026-12-01: no se fusiona nada en la 069); se ajustan las dependencias de TASK-040, TASK-092 y TASK-072 que apuntaban a la 070; se reescribe el texto del hito H9 en la zona manual de tareas/ROADMAP.md y se revisan las menciones a OpenDockTrading y ToolsaWeb como pilotos en docs/plan/PLAN-TASKCODE-2.md (F9-7, F9-8, F9-8b).

## Criterios de aceptacion
- [x] TASK-069 describe el piloto en Topoplanet con criterios comprobables y TASK-070 queda descartada con su motivo, sin fusionar nada
- [x] Ninguna tarea planificada depende de TASK-070 y taskctl roadmap no avisa de dependencias rotas
- [x] El texto del H9 en ROADMAP.md y las fases F9-7, F9-8 y F9-8b del plan nombran a Topoplanet como unico piloto

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-01T15:39:01Z | plan | automatico | persona | 0.20.0 |
| 2026-12-01T15:44:41Z | approve | automatico | persona | 0.20.0 |
| 2026-12-01T15:44:43Z | start | automatico | persona | 0.20.0 |
| 2026-12-01T15:46:04Z | review | automatico | persona | 0.20.0 |
| 2026-12-01T15:48:26Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-01T15:44:41Z | diseno | agente:a39d478caba65ff67 | 52 | 58663 | 973634 | 15216 | 42 | 1047565 | - | - |
| 2026-12-01T15:46:04Z | implementacion | sesion:940ae0b2-00e1-413d-8ffb-ac7dac528bb6 | 10 | 14988 | 2929157 | 5729 | 0 | 2949884 | - | - |
| 2026-12-01T15:48:14Z | revision | agente:a9779406c91e890be | 24 | 113594 | 1095549 | 6914 | 2 | 1216081 | 1 | - |

## Autorrevision

- code-quality-reviewer — 24a8752b
- 4D — 24a8752b: precedente buscado (descarte de TASK-113, formato tachado de la Fase 10), usos buscados (TASK-070 en todas las planificadas, OpenDockTrading/ToolsaWeb como piloto en Fase 9, ROADMAP y AMPLIACION), criterios citados (C1-C3), 0 tests mutados (sin codigo)

## Resultado

**Hecho (solo planificacion).** Piloto unico de la 2.0 en Topoplanet (decision de Carlos del 2026-11-28; el 2026-12-01: TASK-070 se descarta y no se fusiona nada). TASK-069 pasa a «F9-7 Piloto: Topoplanet actualizado y 10 tareas con la 2.0» con la ruta del repo y tres criterios comprobables (actualizar sin perder tareas, dependencias, hitos ni historial; 10 tareas con la 2.0; metricas frente a las ultimas 10 de la 0.16) y su rama renombrada. TASK-070 (F9-8 ToolsaWeb) borrada, como hizo TASK-113 con la Fase 10; el motivo queda en la fila F9-8 tachada del plan, en el H9 del ROADMAP y aqui. TASK-092 depende de TASK-040 y TASK-069; TASK-072 deja de depender de la 070; TASK-040 no dependia de la 070 y no cambia. Plan: F9-7, F9-8 (tachada), F9-8b, F9-9, §9 y §10 con Topoplanet. Nota de revision en AMPLIACION §5 y adenda TASK-171 en el ADR F1-12 (sin tocar la decision 9 aceptada).

**Comprobado.** Ninguna planificada referencia TASK-070; `taskctl roadmap` sin «que no existe»; las filas F9-7..F9-9 y el H9 nombran solo a Topoplanet como piloto (OpenDockTrading y ToolsaWeb siguen en F9-1 y F9-2 como datos de prueba de la migracion, a proposito).

**Revision (1 ronda, code-quality).** Aprobada con correcciones, 2 MENOR aceptados: MEN-1 ROADMAP y BOARD generados desfasados en la rama (se regeneran en el cierre); MEN-2 el cuerpo de AMPLIACION §5 conserva el orden antiguo bajo la nota de revision (documento historico).

## Verificacion de documentacion

- 2026-12-01T15:48:16Z: la tarea solo cambia documentacion (16 fichero(s) dentro de rutas_documentacion de "develop"); no se ejecuta `cargo xtask verificar --perfil rapida`, sin comprobacion de documentacion declarada

## Duracion

- Estimada: 25 min
- Real (de la rama abierta al cierre con merge, sin pausas): 4 min
- Cierre (finish): 10 s, de 2026-12-01T15:48:16Z a 2026-12-01T15:48:26Z
