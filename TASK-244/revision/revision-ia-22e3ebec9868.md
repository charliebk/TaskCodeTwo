# Revision IA de TASK-244 (PR 22, commit 22e3ebec9868b779d85aa3410820818881ca868c)

Veredicto: **rojo** (conclusion failure). Ronda 1: 5 nuevos, 0 persisten, 0 cerrados. Abiertos: 0 CRITICO, 2 IMPORTANTE, 3 MENOR.

Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.

| revisora | ronda | estado | id | severidad | clase | fichero | linea | evidencia | descripcion |
|---|---|---|---|---|---|---|---|---|---|
| rust-wasm-reviewer | 1 | abierto | R1-dup-plan-redactado | IMPORTANTE | correccion | crates/tc2/src/panel/mod.rs | 132 | reproduccion | puertas\_de copia literalmente la deduccion de plan\_redactado \(y la rama por defecto\) de auto::paso en auto/mod.rs:203-207; si cambia el criterio del esqueleto, auto y el panel divergen, contra la decision 1 del ADR \(el panel no tiene otra logica\). |
| rust-wasm-reviewer | 1 | abierto | R1-desde-sin-comprobar | IMPORTANTE | fidelidad-evidencia | crates/tc2/tests/panel.rs | 352 | reproduccion | La asercion sobre desde \(is\_null o is\_string\) es siempre cierta para un Option\<String\> y el fixture no tiene transiciones: el campo desde del contrato no se comprueba y el mutante desde: None sobrevive. |
| rust-wasm-reviewer | 1 | abierto | R1-aviso-config-espurio | MENOR | contrato | crates/tc2/src/panel/mod.rs | 116 | borde | config\_no\_leida se emite tambien con sin-base o sin-config \(el suelo normal, que auto acepta sin aviso\) y es un codigo nuevo de avisos\[\] que el ADR no lista. |
| rust-wasm-reviewer | 1 | abierto | R1-esqueleto-sin-test | MENOR | fidelidad-evidencia | crates/tc2/src/panel/mod.rs | 132 | mutante | Ningun test cubre una tarea con plan exigido cuyo plan-final.md es el esqueleto de plan; la condicion es\_esqueleto puede quitarse sin que nada falle. |
| rust-wasm-reviewer | 1 | abierto | R1-exige-plan-sin-congelado | MENOR | correccion | crates/tc2/src/panel/mod.rs | 133 | borde | exige\_plan solo mira el carril declarado; auto exige ademas fase::congelado y, sin modo congelado o sin roles, no da la puerta approve \(para con ese motivo\), pero el panel si la lista. |

## Regla 4D

- Duplicacion: R1-dup-plan-redactado
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: R1-desde-sin-comprobar
