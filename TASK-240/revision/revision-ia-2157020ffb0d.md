# Revision IA de TASK-240 (PR 20, commit 2157020ffb0d78688725f7a66e6877f57e3ef2f7)

Veredicto: **verde** (conclusion success). Ronda 1: 6 nuevos, 0 persisten, 0 cerrados. Abiertos: 0 CRITICO, 0 IMPORTANTE, 6 MENOR.

Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.

| revisora | ronda | estado | id | severidad | clase | fichero | linea | evidencia | descripcion |
|---|---|---|---|---|---|---|---|---|---|
| rust-wasm-reviewer | 1 | abierto | H1 | MENOR | fidelidad-evidencia | crates/tc2/src/panel/servidor.rs | 1 | reproduccion | Mojibake en la cabecera del modulo: las comillas angulares salen como Â« y Â» en las lineas 1 y 2 \(4 apariciones\). |
| rust-wasm-reviewer | 1 | abierto | H2 | MENOR | contrato | crates/tc2/src/panel/servidor.rs | 365 | borde | host\_valido \(y origin\_valido\) aceptan localhost:\<puerto\>; el plan fija que todo Host distinto de 127.0.0.1:\<puerto\> da 421 y nunca localhost, y el test host\_ajeno\_da\_421 consagra la desviacion. |
| rust-wasm-reviewer | 1 | abierto | H3 | MENOR | fidelidad-evidencia | crates/tc2/src/panel/vivo.rs | 119 | mutante | Ningun test comprueba que el reuso exija el id del proyecto: quitando las dos comparaciones de id la suite sigue en verde. |
| rust-wasm-reviewer | 1 | abierto | H4 | MENOR | fidelidad-evidencia | crates/tc2/src/panel/servidor.rs | 40 | mutante | El tope de conexiones simultaneas no tiene test: subirlo a usize::MAX deja panel\_servidor en verde. |
| rust-wasm-reviewer | 1 | abierto | H5 | MENOR | fidelidad-evidencia | crates/tc2/src/panel/servidor.rs | 308 | mutante | La respuesta 431 por cabecera demasiado grande no tiene test: multiplicar el tope por 1000 deja panel\_servidor en verde. |
| rust-wasm-reviewer | 1 | abierto | H6 | MENOR | fidelidad-evidencia | crates/tc2/tests/panel\_servidor.rs | 34 | reproduccion | El plan pide comprobar en los tests el panel sobre Fuente016 y el bind a 127.0.0.1:N con otro proceso en 0.0.0.0:N; proyecto\(\) solo monta la rama de la 2.0 y el mock solo ocupa 127.0.0.1. |

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple
