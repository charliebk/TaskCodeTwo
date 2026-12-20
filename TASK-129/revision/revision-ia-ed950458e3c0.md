# Revision IA de TASK-129 (PR 7, commit ed950458e3c05ccb070c47bf59825ce4eb0a92f6)

Veredicto: **rojo** (conclusion failure). Ronda 1: 4 nuevos, 0 persisten, 0 cerrados. Abiertos: 0 CRITICO, 2 IMPORTANTE, 2 MENOR.

Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.

| revisora | ronda | estado | id | severidad | clase | fichero | linea | evidencia | descripcion |
|---|---|---|---|---|---|---|---|---|---|
| code-quality-reviewer | 1 | abierto | H1 | IMPORTANTE | contrato | docs/adr/F11-1-panel-web.md | 130 | borde | Bloqueadas de Topoplanet son bloqueos externos marcados en el titulo con su fuente; el ADR las mapea a grafo:\:Orden::atascadas \(tareas en ciclos, solo ids, sin 'falta'\) y dice 'Se reproduce' sin justificar la diferencia; bloqueadas\[\].falta queda sin modulo dueno. |
| code-quality-reviewer | 1 | abierto | H2 | IMPORTANTE | fidelidad-evidencia | docs/adr/F11-1-panel-web.md | 165 | reproduccion | El ADR promete datos en vivo y que ningun GET escribe en .git, pero no decide la frescura: metricas:\:fuente::abrir usa estado::leer sin fetch \(datos viejos en equipo\) y la lectura fresca de board/next \(leer\_fresco\) escribe refs/remotes y la marca sincronizacion en .git. |
| code-quality-reviewer | 1 | abierto | H3 | MENOR | contrato | docs/adr/F11-1-panel-web.md | 92 | borde | tareas\[\].carril se atribuye a situacion::Ficha y Situacion, que no tienen ese campo; esta en metricas:\:fila:\:Fila::carril. |
| code-quality-reviewer | 1 | abierto | H4 | MENOR | fidelidad-evidencia | docs/adr/F11-1-panel-web.md | 273 | reproduccion | Atribuye el Plan-Blob a F1-18 FI1, que trata de la firma del registro del hito de decisiones; Plan-Blob es el trailer de approve de F1-6/F1-5 y F1-16 ya define el lote firmado con un Plan-Blob por tarea. |

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple
