# Informe de revision — TASK-171 (ronda 1)

- Commit revisado: 7225fde4ee8f5c246d7610a970b19bb2ca8464ed
- Revisor: code-quality-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | tareas/ROADMAP.md:208 | implementacion |
| MEN-2 | MENOR | aceptado | docs/plan/AMPLIACION-2026-11-14.md:281 | implementacion |

Reproduccion (clon en %LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-171-r1, borrado al terminar; sin cargo, es una tarea solo de documentacion):

- C1 cumple: `tareas/*/TASK-070` no existe. Las referencias a TASK-070 que quedan son los datos de prueba de crates/tc2 (tareas.rs, fixture toolsaweb), el historico de tareas terminadas, los ficheros de la propia TASK-171 y los dos generados de abajo. Ninguna tarea planificada la referencia (TASK-072 depende de 068, 069, 071, 092, 093; TASK-092 de 040 y 069; TASK-040 de 039, 064 y 069).
- C2 cumple: `taskctl roadmap` (0.20.0) en el clon no contiene «que no existe»; da TASK-069 como «F9-7 Piloto: Topoplanet...», sin TASK-070 y con las dependencias de 072 y 092 ya corregidas.
- C3 cumple: TASK-069 describe el piloto en Topoplanet (ruta, `taskctl actualizar`, 10 tareas, metricas frente a las ultimas 10 de la 0.16) con 4 criterios comprobables. Filas F9-7, F9-8, F9-8b y F9-9 del plan, texto del H9 en tareas/ROADMAP.md:35, TASK-072 y TASK-092 y adenda del ADR F1-12 dicen lo mismo (F9-7 Topoplanet, F9-8 descartada, F9-8b y F9-9 dependen de F9-7). En la Fase 9 y en las tareas del H9 no queda OpenDockTrading ni ToolsaWeb como piloto; los de F9-1, F9-2 (TASK-063, TASK-064) son datos de prueba de la migracion, a proposito.

MEN-1. `tareas/ROADMAP.md` (filas 208, 209, 212, 214) y `docs/BOARD.md:27-28` estan desfasados en la rama: `taskctl roadmap --comparar` da 7 diferencias (TASK-069 aun «OpenDockTrading», TASK-070 listada, TASK-072 y TASK-092 dependiendo de ella; la septima, el estado de TASK-171, es la normal de la fase). Son generados y se regeneran en las transiciones, asi que el cierre debe dejarlos bien; solo se anota por si `finish` no los regenera. Comprobar con `taskctl roadmap --comparar` antes de cerrar.

MEN-2. El cuerpo de docs/plan/AMPLIACION-2026-11-14.md §5 (lineas 281-300) conserva el orden antiguo (OpenDockTrading → ToolsaWeb), la fila F9-8b con «metricas frente a ToolsaWeb y OpenDockTrading», dependencia F9-8 y «F9-6..8»; solo lleva la nota de revision encima. Es un documento historico y la nota es explicita, y la fila vigente esta en el PLAN, por eso es MENOR y se puede aceptar.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

Se leyeron, para comprobar C1 y C3, tareas/00-planificadas/TASK-072, TASK-092, TASK-040, tareas/ROADMAP.md y docs/BOARD.md (generados): el motivo es verificar que nadie referencia TASK-070 y que el roadmap es coherente.
