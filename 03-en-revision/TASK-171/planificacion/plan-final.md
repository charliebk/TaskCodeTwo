# Plan — TASK-171: F9-0 Rectificar el H9: piloto unico en Topoplanet

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 25 min

Solo planificacion: sin codigo ni tests de Rust. En orden, para que `taskctl roadmap` quede sin avisos:

1. **TASK-069**: titulo «F9-7 Piloto: Topoplanet actualizado y 10 tareas con la 2.0»; el Objetivo nombra `C:\Users\nullcad2025\Documents\sources\Personal\Topoplanet`, la decision de Carlos del 2026-11-28 y que sustituye a OpenDockTrading y ToolsaWeb. Criterios: (a) Topoplanet actualizado con `taskctl actualizar` (mismo numero de tareas, dependencias e hitos, roadmap igual); (b) 10 tareas de Topoplanet de principio a fin con la 2.0; (c) metricas frente a las ultimas 10 tareas terminadas con la 0.16 (tokens por fase, minutos, rondas y hallazgos). Nada de F9-8 (no se fusiona). `rama` → `feature/task-069-f9-7-piloto-topoplanet-actualizado` si no existe ya una rama de la 069; `dependencias: [TASK-064]` igual.
2. **Dependencias que apuntan a la 070**: TASK-092 `[TASK-040, TASK-070]` → `[TASK-040, TASK-069]`; TASK-072 quita TASK-070. TASK-040 no se toca (no depende de la 070; era la 070 la que dependia de la 040).
3. **Textos de TASK-092 y TASK-072**: «despues de OpenDockTrading (F9-7) y ToolsaWeb (F9-8)» → «despues del piloto en Topoplanet (F9-7)»; en TASK-092 «metricas frente a ToolsaWeb y OpenDockTrading» → «metricas frente al piloto de Topoplanet (F9-7) y frente a la 0.16».
4. **Descartar TASK-070**: `git rm -r tareas/00-planificadas/TASK-070` (precedente de TASK-113, que borro TASK-096..112 dejando el motivo escrito). `tc2 descartar` publica en la rama de estado de la 2.0 y este repo sigue en la 0.16; `taskctl` 0.20 no tiene descarte. El motivo queda en la fila F9-8 del plan, en el H9 del ROADMAP y en el `## Resultado`.
5. **`docs/plan/PLAN-TASKCODE-2.md`**: F9-7 Topoplanet; F9-8 tachada con «— descartada el 2026-12-01 (TASK-171): el piloto unico es Topoplanet; no se fusiona nada en F9-7» (formato de la Fase 10); F9-8b metricas frente al piloto de Topoplanet y la 0.16, dependencias «F9-7, F4-5»; F9-9 sin F9-8 en dependencias; §9 y §10 con el piloto unico en Topoplanet.
6. **`tareas/ROADMAP.md`** (zona manual, H9): piloto unico en Topoplanet (ToolsaWeb descartada el 2026-12-01, TASK-171) y piloto final en TaskCodeTwo.
7. **ADR**: nota «Revisado el 2026-12-01 (TASK-171): piloto unico en Topoplanet; F9-8 descartada» bajo la decision 9 (D3a) de `docs/adr/F1-12-actualizacion-entre-versiones.md` y al principio de §5 de `docs/plan/AMPLIACION-2026-11-14.md`.
8. **Regenerar** `taskctl roadmap` y `taskctl board`.

## Reutilizacion (Regla 4D)

- Precedente de descarte de TASK-113 (borrar la tarea, aviso fechado con la tarea que lo decide); formato `~~…~~ — descartada el … (TASK-NNN)` del plan; aviso de dependencias rotas de `taskctl`; regeneracion de ROADMAP y BOARD por `taskctl`.
- Nada nuevo. No se reescriben menciones a ToolsaWeb y OpenDockTrading fuera de la Fase 9 ni en ADR que los usan como datos de medicion (no son pilotos). F9-1 y F9-2 («copias de ToolsaWeb y OpenDockTrading», 404 tareas) se quedan: son datos de prueba de la migracion.

## Lo que el rol no cubrio

- C1: la redaccion de las metricas de TASK-069 es de dominio (sale de F8-7).
- C2: no se revisa si `doctor` se queja de una tarea borrada (rol de riesgos).
- C3: la comprobacion con grep la propone arquitectura, sin rol de testing.

## Riesgos aceptados y que los contiene

- **Perder el motivo de la 070 al borrarla** (arquitectura): fila tachada de F9-8, linea del H9 y `## Resultado` de TASK-171.
- **Reabrir el ADR F1-12 sin que se vea** (arquitectura): nota «Revisado el 2026-12-01» bajo la decision 9.
- **El renombre de `rama` choca con una rama existente** (arquitectura): `git branch -a --list "*task-069*"` vacio antes de editar; si no, se deja la rama.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo): sin tests automaticos (no hay codigo); comprobaciones reproducibles:

- C1: no existe `tareas/00-planificadas/TASK-070`; `rg "Topoplanet"` en TASK-069 da titulo, objetivo y criterios y `rg "OpenDockTrading|ToolsaWeb"` en ella da 0 (mut.: titulo viejo); `rg "descartada el 2026-12-01 \(TASK-171\)"` en el plan da la fila F9-8 (mut.: borrar la 070 sin motivo).
- C2: `taskctl roadmap` sin «depende de … que no existe» (mut.: TASK-070 en las dependencias de la 072); `rg "TASK-070" tareas/00-planificadas` da 0 (mut.: dejarla en la 092).
- C3: en `tareas/ROADMAP.md` solo queda la mencion del descarte en la linea del H9 (mut.: no tocar el H9); las filas F9-7, F9-8, F9-8b y F9-9 del plan no nombran a ToolsaWeb ni OpenDockTrading como piloto (en F9-8 solo tachados con el aviso).

## Lo que necesita decision de una persona

El checkpoint humano es obligatorio: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

Decididas con la opcion recomendada (Carlos 2026-12-01: «TASK-070 se descarta, no se fusiona nada»):
- TASK-070 se borra (precedente TASK-113) con el motivo escrito en plan, ROADMAP y Resultado.
- F9-1 y F9-2 se quedan como estan (datos de prueba de la migracion).
- Se anade la nota de revision en el ADR F1-12 y en AMPLIACION §5.
- Metricas de TASK-069: las de F8-7 (tokens por fase, minutos, rondas y hallazgos) frente a las ultimas 10 tareas terminadas con la 0.16.
