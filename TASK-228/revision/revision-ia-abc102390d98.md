# Revision IA de TASK-228 (PR 10, commit abc102390d987a3b4af4e919cf45f5f741a0844a)

Veredicto: **rojo** (conclusion failure). Ronda 1: 4 nuevos, 0 persisten, 0 cerrados. Abiertos: 0 CRITICO, 2 IMPORTANTE, 2 MENOR.

Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.

| revisora | ronda | estado | id | severidad | clase | fichero | linea | evidencia | descripcion |
|---|---|---|---|---|---|---|---|---|---|
| rust-wasm-reviewer | 1 | abierto | I1 | IMPORTANTE | fidelidad-evidencia | crates/tc2/src/init/inventario.rs | 732 | mutante | Ningun test cubre la rama sin-versionar real: con la mutacion, todo versionar sale cambia-al-iniciar y doctor cambiaria el arreglo git commit por tc2-init en un repo sin versionar, con toda la suite en verde; queda sin proteger la decision de no relajar avisos ciertos. |
| rust-wasm-reviewer | 1 | abierto | I2 | IMPORTANTE | fidelidad-evidencia | crates/tc2/src/migrar/aplicar.rs | 113 | mutante | Ningun test fija el calculo de exclude\_worktrees: con true, la vuelta atras de una migracion fallida borraria una linea /.taskcodetwo/worktrees/ que la persona ya tenia, y toda la suite de migrar y actualizar\_proyecto sigue en verde \(con false, tambien\). |
| rust-wasm-reviewer | 1 | abierto | N1 | MENOR | contrato | crates/tc2/src/migrar/aplicar.rs | 673 | reproduccion | vuelta\_atras quita tambien la linea de worktrees, pero los mensajes DESHACER\_A\_MANO y MARCADOR\_INVALIDO solo mandan quitar /tareas/ segun exclude\_tareas: quien deshace a mano deja la linea. |
| rust-wasm-reviewer | 1 | abierto | N2 | MENOR | fidelidad-evidencia | crates/tc2/src/git/rama.rs | 326 | reproduccion | El comentario dice que excluir\_todas es el unico sitio que escribe LINEAS\_EXCLUDE, pero excluir\_worktrees \(rama.rs:235, tc2 start\) sigue escribiendo la de worktrees con su propio format\! de CARPETA\_WORKTREES. |

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple
