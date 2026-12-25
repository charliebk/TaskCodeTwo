# Revision IA de TASK-245 (PR 40, commit 535b0765e837275a6ea1919706fabf4fa0b9ce0c)

Veredicto: **rojo** (conclusion failure). Ronda 2: 2 nuevos, 1 persisten, 3 cerrados. Abiertos: 0 CRITICO, 1 IMPORTANTE, 2 MENOR.

Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.

| revisora | ronda | estado | id | severidad | clase | fichero | linea | evidencia | descripcion |
|---|---|---|---|---|---|---|---|---|---|
| taskcodetwo:code-quality-reviewer | 2 | abierto | H5 | IMPORTANTE | puerta-seguridad | crates/tc2/src/presencia.rs | 394 | reproduccion | SSH\_QUITADAS quita SSH\_SK\_PROVIDER pero no SSH\_SK\_HELPER: el ssh-keygen del sistema \(9.5p2\) lanza el ssh-sk-helper que diga esa variable para alta y firma -sk, asi que quien lanza tc2 con una ecdsa-sk suya dada de alta con un ayudante falso obtiene Concedida sin gesto y el token de la persona, contra C3 \(misma clase que H1\). |
| taskcodetwo:code-quality-reviewer | 2 | abierto | H6 | MENOR | fidelidad-evidencia | crates/tc2/src/presencia.rs | 455 | mutante | Ningun test fija que firmar lance ssh-keygen por orden\_ssh: volver a Command::new deja heredar askpass, agente y ayudante FIDO y todo sigue en verde. |
| taskcodetwo:code-quality-reviewer | 1 | cerrado | H1 | IMPORTANTE | puerta-seguridad | crates/tc2/src/presencia.rs | 399 | reproduccion | firmar lanza el ssh-keygen del sistema heredando SSH\_ASKPASS/SSH\_ASKPASS\_REQUIRE \(y SSH\_SK\_PROVIDER\) en el camino de terminal --confirmar so; con una clave con frase puesta en user.signingkey por quien lanza tc2 \(Proteccion::Frase\), un askpass suyo contesta la frase y confirmar da Concedida sin persona, contra C3. Solo la accion del panel limpia esas variables. |
| taskcodetwo:code-quality-reviewer | 1 | cerrado | H2 | IMPORTANTE | fidelidad-evidencia | crates/tc2/src/lib.rs | 381 | mutante | Ningun test pasa por el despacho de --confirmar so en lib.rs: si finish lo ignora, tc2 finish --confirmar so hace el finish de terminal \(acepta al agente y mergea en ci\) y la suite tocada sigue en verde. |
| taskcodetwo:code-quality-reviewer | 1 | abierto | H3 | MENOR | fidelidad-evidencia | crates/tc2/src/lib.rs | 819 | mutante | El tty=true del resolver real del camino confirmado no lo fija ningun test \(los tests usan un resolver doble\); con false el camino confirmado dejaria de funcionar sin que nada salga rojo. |
| taskcodetwo:code-quality-reviewer | 1 | cerrado | H4 | MENOR | puerta-seguridad | crates/tc2/src/presencia.rs | 593 | borde | GhAuthToken lanza gh por nombre, resuelto por el PATH del entorno \(que el hijo del panel conserva\), contra 'Nada de esto lo elige el entorno' de lib.rs; la guarda ninguna\_variable\_elige\_el\_confirmador solo busca env::var y no lo ve. |

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple
