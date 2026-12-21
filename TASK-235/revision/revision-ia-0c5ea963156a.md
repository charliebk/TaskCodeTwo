# Revision IA de TASK-235 (PR 17, commit 0c5ea963156afdba4868fc20a01e4093cc51307d)

Veredicto: **rojo** (conclusion failure). Ronda 1: 8 nuevos, 0 persisten, 0 cerrados. Abiertos: 1 CRITICO, 1 IMPORTANTE, 6 MENOR.

Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.

| revisora | ronda | estado | id | severidad | clase | fichero | linea | evidencia | descripcion |
|---|---|---|---|---|---|---|---|---|---|
| rust-wasm-reviewer | 1 | abierto | H1 | CRITICO | puerta-seguridad | crates/tc2/src/git/estado.rs | 332 | reproduccion | Un approve-hito vale para cualquier tarea cuyo plan-final.md tenga el mismo blob, sin comprobar que la tarea es del hito: el agente copia con plan guardar un plan aprobado en otra tarea nunca aprobada y carril da puertas=ok con la firma real de la persona. |
| rust-wasm-reviewer | 1 | abierto | H2 | IMPORTANTE | puerta-seguridad | crates/tc2/src/seleccion/carril.rs | 137 | borde | Con --base, una --tarea que no se lee se queda en el aviso tarea-no-leida: el carril baja al minimo por rutas \(nunca funcionalidad\) y la puerta del plan no se evalua; el error acaba en verde en vez de fallar cerrado. |
| rust-wasm-reviewer | 1 | abierto | H3 | MENOR | fidelidad-evidencia | crates/tc2/src/git/estado.rs | 332 | mutante | Ningun test fija que el approve sea de la misma tarea: quitar a.id == id sigue en verde. |
| rust-wasm-reviewer | 1 | abierto | H4 | MENOR | fidelidad-evidencia | crates/tc2/src/git/estado.rs | 329 | mutante | Ningun test fija que Plan-Blob sea una linea entera del mensaje \(y no una subcadena que casa el grep --fixed-strings\): quitar la comprobacion sigue en verde. |
| rust-wasm-reviewer | 1 | abierto | H5 | MENOR | fidelidad-evidencia | crates/tc2/src/seleccion/carril.rs | 270 | mutante | Ningun test cubre riesgo alto con una sola persona \(decision del plan: sin D6a\); cambiar \>= 2 por \>= 1 sigue en verde. |
| rust-wasm-reviewer | 1 | abierto | H6 | MENOR | fidelidad-evidencia | crates/tc2/src/seleccion/carril.rs | 50 | mutante | Ningun test cubre el tope de 4 MiB del fichero de --firma: quitarlo sigue en verde. |
| rust-wasm-reviewer | 1 | abierto | H7 | MENOR | puerta-seguridad | crates/tc2/src/seleccion/carril.rs | 190 | borde | Las partes se recorren con map\_while\(... .ok\(\)\): una parte que no se lee o un hueco de letra corta el recorrido en silencio y las partes siguientes no pasan la puerta del plan, contra la decision de exigir approve en todas las partes. |
| rust-wasm-reviewer | 1 | abierto | H8 | MENOR | correccion | crates/tc2/tests/aprobar.rs | 445 | borde | El diff estropea la codificacion de un comentario que no tiene que ver con la tarea \(las comillas angulares quedan como mojibake\). |

## Regla 4D

- Duplicacion: cumple
- Desviacion: H8
- Diluvio: cumple
- Disfraz: cumple
