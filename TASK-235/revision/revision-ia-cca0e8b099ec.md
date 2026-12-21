# Revision IA de TASK-235 (PR 17, commit cca0e8b099ec49ee5077692c4e32c3cfa88875a6)

Veredicto: **rojo** (conclusion failure). Ronda 1: 1 nuevos, 0 persisten, 0 cerrados. Abiertos: 1 CRITICO, 0 IMPORTANTE, 0 MENOR.

Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.

| revisora | ronda | estado | id | severidad | clase | fichero | linea | evidencia | descripcion |
|---|---|---|---|---|---|---|---|---|---|
| rust-wasm-reviewer | 1 | abierto | H1b | CRITICO | puerta-seguridad | crates/tc2/src/git/estado.rs | 338 | reproduccion | El approve-hito avala a cualquier tarea del mismo sprint con el mismo blob de plan, no solo a las del lote: una tarea dada de alta en ese sprint despues de aprobar \(o movida editando sprint en tarea.md\) a la que el agente copia el plan aprobado sale con puertas=ok. Hay que exigir que el commit del hito toque \<id\>/tarea.md \(diff-tree del sha\). |

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple
