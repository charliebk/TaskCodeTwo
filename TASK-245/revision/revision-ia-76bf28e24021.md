# Revision IA de TASK-245 (PR 40, commit 76bf28e24021fc64c3f6ed2ce9e954645702b8d0)

Veredicto: **verde** (conclusion success). Ronda 3: 1 nuevos, 0 persisten, 3 cerrados. Abiertos: 0 CRITICO, 0 IMPORTANTE, 1 MENOR.

Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.

| revisora | ronda | estado | id | severidad | clase | fichero | linea | evidencia | descripcion |
|---|---|---|---|---|---|---|---|---|---|
| taskcodetwo:code-quality-reviewer | 3 | abierto | M-R3-1 | MENOR | fidelidad-evidencia | crates/tc2/src/presencia.rs | 14 | reproduccion | La doc asegura que con una -sk cada firma sigue pidiendo el gesto aunque el agente se alcance por la tuberia por defecto; con el servicio ssh-agent parado y deshabilitado \(medido en esta maquina\) cualquier proceso de la persona puede quedarse con esa tuberia, y entonces el gesto no lo garantiza tc2. No reproducido de punta a punta. |
| taskcodetwo:code-quality-reviewer | 2 | cerrado | H5 | IMPORTANTE | puerta-seguridad | crates/tc2/src/presencia.rs | 394 | reproduccion | SSH\_QUITADAS quita SSH\_SK\_PROVIDER pero no SSH\_SK\_HELPER: el ssh-keygen del sistema \(9.5p2\) lanza el ssh-sk-helper que diga esa variable para alta y firma -sk, asi que quien lanza tc2 con una ecdsa-sk suya dada de alta con un ayudante falso obtiene Concedida sin gesto y el token de la persona, contra C3 \(misma clase que H1\). |
| taskcodetwo:code-quality-reviewer | 2 | cerrado | H6 | MENOR | fidelidad-evidencia | crates/tc2/src/presencia.rs | 455 | mutante | Ningun test fija que firmar lance ssh-keygen por orden\_ssh: volver a Command::new deja heredar askpass, agente y ayudante FIDO y todo sigue en verde. |
| taskcodetwo:code-quality-reviewer | 1 | cerrado | H3 | MENOR | fidelidad-evidencia | crates/tc2/src/lib.rs | 819 | mutante | El tty=true del resolver real del camino confirmado no lo fija ningun test \(los tests usan un resolver doble\); con false el camino confirmado dejaria de funcionar sin que nada salga rojo. |

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple
