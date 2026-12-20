# Revision IA de TASK-232 (PR 14, commit 6228fe69144b2955e36afe6755ab16eaf399fdd3)

Veredicto: **rojo** (conclusion failure). Ronda 1: 4 nuevos, 0 persisten, 0 cerrados. Abiertos: 0 CRITICO, 2 IMPORTANTE, 2 MENOR.

Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.

| revisora | ronda | estado | id | severidad | clase | fichero | linea | evidencia | descripcion |
|---|---|---|---|---|---|---|---|---|---|
| rust-wasm-reviewer | 1 | abierto | H1 | IMPORTANTE | correccion | crates/tc2/src/hallazgos/ronda.rs | 242 | borde | anterior\_local desempata informes de la misma ronda por el orden de la lista \(el sha12 de la ruta\), no por cual es el mas reciente: con los informes de ronda 1 ya guardados \(TASK-231, TASK-227\) o mezclando CI y local, toma un commit viejo como anterior y pierde los IMPORTANTES abiertos del nuevo. |
| rust-wasm-reviewer | 1 | abierto | H2 | IMPORTANTE | fidelidad-evidencia | crates/tc2/src/hallazgos/orden.rs | 645 | mutante | Ningun test comprueba los ficheros cambiados que calcula la ronda local: con un conjunto vacio la suite sigue verde, aunque el propio comentario advierte de que una lista vacia con anterior verde da una ronda ligera sin mirar nada, y el docstring del test de integracion dice cubrir los ficheros cambiados de git. |
| rust-wasm-reviewer | 1 | abierto | H3 | MENOR | fidelidad-evidencia | crates/tc2/src/revision/mod.rs | 397 | mutante | La excepcion de la ronda ligera en ronda\_no\_repetida no tiene test: sin ella, una ligera legitima se rechazaria como ronda-repetida y la suite \(revision, auto y lib revision\) sigue verde. |
| rust-wasm-reviewer | 1 | abierto | H4 | MENOR | fidelidad-evidencia | crates/tc2/src/tarea/cuerpo.rs | 557 | mutante | El caso sha de la\_linea\_4d\_invalida\_dice\_la\_parte\_y\_el\_ejemplo es vacuo: la plantilla del diagnostico ya contiene \<sha\>, asi que contains\("sha"\) pasa aunque la parte sea otra. |

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: H2
