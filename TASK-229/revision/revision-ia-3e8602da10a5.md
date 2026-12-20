# Revision IA de TASK-229 (PR 11, commit 3e8602da10a51118bb2e62692276f7cd3afcba21)

Veredicto: **rojo** (conclusion failure). Ronda 1: 7 nuevos, 0 persisten, 0 cerrados. Abiertos: 0 CRITICO, 1 IMPORTANTE, 6 MENOR.

Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.

| revisora | ronda | estado | id | severidad | clase | fichero | linea | evidencia | descripcion |
|---|---|---|---|---|---|---|---|---|---|
| rust-wasm-reviewer | 1 | abierto | H1 | IMPORTANTE | puerta-seguridad | crates/tc2/src/estado/sin\_guardar.rs | 52 | reproduccion | git restore interpreta cada ruta como pathspec con comodines: un borrado cuyo nombre lleva \[, \] o \* restaura tambien otros ficheros que coinciden con el patron, incluido un modificado a mano, y destruye esa edicion. Falta --literal-pathspecs \(o :\(literal\)\). |
| rust-wasm-reviewer | 1 | abierto | H2 | MENOR | correccion | crates/tc2/src/estado/sin\_guardar.rs | 49 | borde | Con mas de 20 borrados el arreglo es solo git status, que no recupera nada, aunque la guia promete que dicen como recuperarlos; git checkout-index --all recupera lo que falta sin tope y sin pisar ficheros existentes. |
| rust-wasm-reviewer | 1 | abierto | H3 | MENOR | fidelidad-evidencia | crates/tc2/src/tablero.rs | 495 | mutante | Ningun test fija que un fallo de git en tareas/ no rompa status ni board: propagar el error con ? deja en verde todos los tests del autor; una sonda con tareas/.git apuntando a un gitdir inexistente lo pone en rojo. |
| rust-wasm-reviewer | 1 | abierto | H4 | MENOR | fidelidad-evidencia | crates/tc2/src/estado/sin\_guardar.rs | 49 | mutante | Ningun test fija el borde del tope: con exactamente 20 borrados el arreglo deberia restaurar, y cambiar \<= por \< deja en verde los tests de sin\_guardar. |
| rust-wasm-reviewer | 1 | abierto | H5 | MENOR | correccion | crates/tc2/src/estado/sin\_guardar.rs | 106 | borde | Un borrado preparado en el indice \(X='D'\) se clasifica como borrado, pero restore --worktree restaura desde el indice, donde ya no esta: el arreglo falla y no recupera nada. |
| rust-wasm-reviewer | 1 | abierto | H6 | MENOR | fidelidad-evidencia | crates/tc2/tests/tablero.rs | 374 | mutante | La asercion busca 'git -C commit', que no puede salir nunca porque tras -C va la carpeta: es una comprobacion muerta \(la no destruccion la cubren otros tests\). |
| rust-wasm-reviewer | 1 | abierto | H7 | MENOR | correccion | crates/tc2/src/doctor/estado.rs | 96 | borde | Con la carpeta tareas/ borrada entera \(worktree prunable\), carpeta\_montada da None y doctor dice 'estado worktree ok', sin ninguna otra linea que lo senale; el plan pedia no-comprobado en ese caso. |

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple
