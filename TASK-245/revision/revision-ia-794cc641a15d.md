# Revision IA de TASK-245 (PR 40, commit 794cc641a15daa23080c1d2fd8e1f280993065d0)

Veredicto: **rojo** (conclusion failure). Ronda 1: 4 nuevos, 0 persisten, 0 cerrados. Abiertos: 0 CRITICO, 2 IMPORTANTE, 2 MENOR.

Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.

| revisora | ronda | estado | id | severidad | clase | fichero | linea | evidencia | descripcion |
|---|---|---|---|---|---|---|---|---|---|
| taskcodetwo:code-quality-reviewer | 1 | abierto | H1 | IMPORTANTE | puerta-seguridad | crates/tc2/src/presencia.rs | 399 | reproduccion | firmar lanza el ssh-keygen del sistema heredando SSH\_ASKPASS/SSH\_ASKPASS\_REQUIRE \(y SSH\_SK\_PROVIDER\) en el camino de terminal --confirmar so; con una clave con frase puesta en user.signingkey por quien lanza tc2 \(Proteccion::Frase\), un askpass suyo contesta la frase y confirmar da Concedida sin persona, contra C3. Solo la accion del panel limpia esas variables. |
| taskcodetwo:code-quality-reviewer | 1 | abierto | H2 | IMPORTANTE | fidelidad-evidencia | crates/tc2/src/lib.rs | 381 | mutante | Ningun test pasa por el despacho de --confirmar so en lib.rs: si finish lo ignora, tc2 finish --confirmar so hace el finish de terminal \(acepta al agente y mergea en ci\) y la suite tocada sigue en verde. |
| taskcodetwo:code-quality-reviewer | 1 | abierto | H3 | MENOR | fidelidad-evidencia | crates/tc2/src/lib.rs | 819 | mutante | El tty=true del resolver real del camino confirmado no lo fija ningun test \(los tests usan un resolver doble\); con false el camino confirmado dejaria de funcionar sin que nada salga rojo. |
| taskcodetwo:code-quality-reviewer | 1 | abierto | H4 | MENOR | puerta-seguridad | crates/tc2/src/presencia.rs | 593 | borde | GhAuthToken lanza gh por nombre, resuelto por el PATH del entorno \(que el hijo del panel conserva\), contra 'Nada de esto lo elige el entorno' de lib.rs; la guarda ninguna\_variable\_elige\_el\_confirmador solo busca env::var y no lo ve. |

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple
