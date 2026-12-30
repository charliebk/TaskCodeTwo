# Revision IA de TASK-295 (PR 61, commit daf30aa045e5aaf2c9e4625d216f2ab2946e0610)

Veredicto: **rojo** (conclusion failure). Ronda 1: 7 nuevos, 0 persisten, 0 cerrados. Abiertos: 0 CRITICO, 4 IMPORTANTE, 3 MENOR.

Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.

| revisora | ronda | estado | id | severidad | clase | fichero | linea | evidencia | descripcion |
|---|---|---|---|---|---|---|---|---|---|
| taskcodetwo:code-quality-reviewer | 1 | abierto | R295-1 | IMPORTANTE | puerta-seguridad | docs/adr/F11-3-confirmacion-remota.md | 82 | reproduccion | El phishing se da por contenido con titulo, cuerpo y S, pero titulo y cuerpo los escribe la App \(el agente\) y D4 no los comprueba; la primera linea de S es 'tc2-confirmacion' \(NAMESPACE\) y la version es un hash de blob que Carlos no puede relacionar con el plan desde el movil, asi que lo aprobado puede no ser lo visto. |
| taskcodetwo:code-quality-reviewer | 1 | abierto | R295-2 | IMPORTANTE | puerta-seguridad | docs/adr/F11-3-confirmacion-remota.md | 187 | reproduccion | D7, la unica condicion que sostiene RR-04 en B1, solo nombra gh, GCM y navegadores: deja fuera TC2\_TOKEN\_PERSONA \(como lanza Carlos approve y finish segun CLAUDE.md\) y otros tokens OAuth de charliebk con repo en el administrador de credenciales de Windows \(VS Code, GitHub Desktop\); tampoco dice que --confirmar so lee 'gh auth token' \(presencia.rs:1058\) y debe seguir funcionando con el PAT de lectu… |
| taskcodetwo:code-quality-reviewer | 1 | abierto | R295-3 | IMPORTANTE | puerta-seguridad | docs/adr/F11-3-confirmacion-remota.md | 181 | borde | D5 hace que puerta\_del\_plan acepte la firma o D4, pero no dice como se calculan los firmantes que usa puerta\_d6a \(hoy salen solo de las firmas, carril.rs:474-484\); si T-D los deja vacios en el camino D4, una sola persona cubre la aprobacion del plan y la 'otra persona' de D6a. |
| taskcodetwo:code-quality-reviewer | 1 | abierto | R295-4 | IMPORTANTE | fidelidad-evidencia | docs/adr/F11-3-confirmacion-remota.md | 106 | reproduccion | El motivo de no hacer P1 vale para P1 y P4, pero no para P2 y P3: la aprobacion desde GitHub Mobile fuera de casa \(latencia y toques\) y la lectura de la review \(User 11063961, commit\_id == head\) se pueden medir ya sobre un PR normal que abrio la App con tc2 review, leyendo sin autenticar porque el repo es publico, como hizo P0. |
| taskcodetwo:code-quality-reviewer | 1 | abierto | R295-5 | MENOR | fidelidad-evidencia | docs/adr/F11-3-confirmacion-remota.md | 117 | borde | Dice que tc2 review abre el PR contra develop, pero revision::publicar usa tarea::base\_de, que da develop, main para hotfix/ o el base: de la tarea \(su lote\). |
| taskcodetwo:code-quality-reviewer | 1 | abierto | R295-6 | MENOR | puerta-seguridad | docs/adr/F11-3-confirmacion-remota.md | 177 | borde | D4 'lee S como Desafio' en vez de exigir que el mensaje sea byte a byte el Desafio::texto\(\) reconstruido \(D1 lo promete\), lo que deja hueco a parseos laxos; y la regla de submitted\_at solo mira la 'ultima decision firmada', no las tomadas por B1, que no van firmadas. |
| taskcodetwo:code-quality-reviewer | 1 | abierto | R295-7 | MENOR | contrato | docs/adr/F11-3-confirmacion-remota.md | 260 | reproduccion | El criterio 3 pide las tareas dadas de alta y el commit solo las lista \(las dara de alta quien cierre\); ademas las tareas que sustituyen a T-C y T-E en el plan B \(PoC de A' e implementacion\) no tienen orden ni dependencias, ni se dice de que dependen T-F y T-G. |

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple
