# Revision IA de TASK-231 (PR 13, commit adae29446e99b07e4ffa39a7736899c9c473ab74)

Veredicto: **rojo** (conclusion failure). Ronda 1: 7 nuevos, 0 persisten, 0 cerrados. Abiertos: 0 CRITICO, 2 IMPORTANTE, 5 MENOR.

Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.

| revisora | ronda | estado | id | severidad | clase | fichero | linea | evidencia | descripcion |
|---|---|---|---|---|---|---|---|---|---|
| rust-wasm-reviewer | 1 | abierto | I1 | IMPORTANTE | contrato | crates/tc2/src/lib.rs | 147 | reproduccion | con\_hermano\_json anade la clave sin mirar si ya existe: start --json con progreso=no-escrito y solape llama dos veces a con\_avisos y emite avisos\_persona duplicada; serde\_json, jq y JSON.parse se quedan con la ultima y se pierde el aviso del progreso. |
| rust-wasm-reviewer | 1 | abierto | I2 | IMPORTANTE | fidelidad-evidencia | crates/tc2/src/auto/mod.rs | 192 | mutante | Ningun test fija el atajo de la tarea terminada: desactivado, auto\_sobre\_una\_terminada\_es\_sin\_cambios\_sin\_diagnostico sigue en verde \(sin worktree ya pasa\); con la carpeta de worktree y sin rama, el mutante da auto error motivo=entorno-no-responde. |
| rust-wasm-reviewer | 1 | abierto | M1 | MENOR | fidelidad-evidencia | docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md | 608 | borde | La adenda dice que los avisos van detras de todo lo que la orden imprime, pero en finish en texto el resumen F8-7 se anade despues del aviso de progreso=no-escrito \(lib.rs:301-309\). |
| rust-wasm-reviewer | 1 | abierto | M2 | MENOR | fidelidad-evidencia | crates/tc2/src/auto/mod.rs | 385 | mutante | La rama Err \(linea 4D mal formada\) de la precondicion no tiene test: el mutante que solo para con Ok\(None\) deja intactos los tests de auto, lote y lib. |
| rust-wasm-reviewer | 1 | abierto | M3 | MENOR | fidelidad-evidencia | crates/tc2/src/lib.rs | 1435 | reproduccion | finish\_imprime\_su\_ok\_por\_stdout\_con\_stderr\_vacio no ejecuta finish: construye un Informe finish a mano para con\_progreso, sin pasar por terminar::orden ni Resumen::poner\_en; el test del binario del plan \(tests/terminar.rs\) falta. |
| rust-wasm-reviewer | 1 | abierto | M4 | MENOR | fidelidad-evidencia | docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md | 605 | borde | La adenda saca los avisos de un exito de stderr, pero docs/distribucion/instalar.md:159 y :218 \(desinstalar\) y docs/ci/verificacion-reutilizable.md:584 \(tc2 confiar\) siguen diciendo que van por stderr. |
| rust-wasm-reviewer | 1 | abierto | M5 | MENOR | correccion | crates/tc2/tests/equipo.rs | 196 | borde | El comentario que encabezaba el bloque de la carrera ha quedado pegado al final del assert anterior: ya no describe las lineas que siguen. |

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: I2
