# Revision IA de TASK-242 (PR 21, commit 0b6b954c2bd6f06b3215bb2a6858647842764d99)

Veredicto: **rojo** (conclusion failure). Ronda 1: 4 nuevos, 0 persisten, 0 cerrados. Abiertos: 0 CRITICO, 1 IMPORTANTE, 3 MENOR.

Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.

| revisora | ronda | estado | id | severidad | clase | fichero | linea | evidencia | descripcion |
|---|---|---|---|---|---|---|---|---|---|
| rust-wasm-reviewer | 1 | abierto | H1 | IMPORTANTE | contrato | crates/tc2/src/metricas/coste.rs | 73 | borde | TARIFAS\_PUBLICAS omite modelos vigentes y no retirados de la pagina oficial \(Opus 5.6, Sonnet 5.6, Opus 4.5, Sonnet 4.6\), aunque el comentario y la adenda F1-11 dicen que solo faltan los retirados, Fable, Mythos y Haiku 5.5; una tarea con claude-opus-5-6 sale sin importe. |
| rust-wasm-reviewer | 1 | abierto | H2 | MENOR | fidelidad-evidencia | crates/tc2/src/estimacion/real.rs | 141 | reproduccion | El plan y la autorrevision dicen que estimacion/real.rs pasa a FilaCoste::cifras\(\), pero usa un segundo lector publico \(total\_entero\) y cambia sin declararlo la cuenta de filas malas \(total -5, +5 o mayor que 2^53\). |
| rust-wasm-reviewer | 1 | abierto | H3 | MENOR | fidelidad-evidencia | crates/tc2/src/metricas/coste.rs | 187 | mutante | Ningun test fija que desglose\_por\_fase marque como incompleta una fase con filas sin las cuatro celdas: el mutante sobrevive con los 62 tests de metricas en verde. |
| rust-wasm-reviewer | 1 | abierto | H4 | MENOR | fidelidad-evidencia | crates/tc2/src/metricas/coste.rs | 379 | mutante | La rama Publica de CosteProyecto.fuente no tiene test: forzarla siempre a Config deja los tests en verde. |

## Regla 4D

- Duplicacion: cumple
- Desviacion: H2
- Diluvio: cumple
- Disfraz: cumple
