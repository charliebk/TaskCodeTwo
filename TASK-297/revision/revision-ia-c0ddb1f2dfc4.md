# Revision IA de TASK-297 (PR 63, commit c0ddb1f2dfc45663e8965f2f29946970ceacaabe)

Veredicto: **rojo** (conclusion failure). Ronda 1: 4 nuevos, 0 persisten, 0 cerrados. Abiertos: 0 CRITICO, 1 IMPORTANTE, 3 MENOR.

Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.

| revisora | ronda | estado | id | severidad | clase | fichero | linea | evidencia | descripcion |
|---|---|---|---|---|---|---|---|---|---|
| taskcodetwo:code-quality-reviewer | 1 | abierto | I1 | IMPORTANTE | fidelidad-evidencia | crates/tc2/src/confirmacion\_remota.rs | 49 | mutante | El test de reservas recorre la propia constante CLAVES; si se quita Confirmacion-Pr de CLAVES deja de estar reservada en fijo\_valido y el test sigue en verde \(comprobado en el clon\), aunque el plan afirma que el mutante 'sin una de las tres' se detecta. |
| taskcodetwo:code-quality-reviewer | 1 | abierto | M1 | MENOR | fidelidad-evidencia | crates/tc2/src/confirmacion\_remota.rs | 347 | mutante | Ningun test cubre el caso sin decision previa \(umbral None\): el mutante que rechaza toda aprobacion cuando no hay ultima\_decision sobrevive \(comprobado en el clon\). |
| taskcodetwo:code-quality-reviewer | 1 | abierto | M2 | MENOR | fidelidad-evidencia | crates/tc2/src/confirmacion\_remota.rs | 211 | mutante | D3 del plan exige enlace None en finish, pero ningun test lo prueba: aceptar un finish con enlace Some sobrevive \(comprobado en el clon\). |
| taskcodetwo:code-quality-reviewer | 1 | abierto | M3 | MENOR | fidelidad-evidencia | crates/tc2/src/confirmacion\_remota.rs | 351 | mutante | La eleccion entre FechaIlegible y AprobacionAnterior con varios candidatos no se prueba: cambiar any por all sobrevive \(comprobado en el clon\); solo afecta al motivo del rechazo. |

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: I1
