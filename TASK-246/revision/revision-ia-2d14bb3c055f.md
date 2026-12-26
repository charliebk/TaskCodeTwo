# Revision IA de TASK-246 (PR 41, commit 2d14bb3c055f8bb0bf5879e03115c03d105b02cf)

Veredicto: **verde** (conclusion success). Ronda 2: 1 nuevos, 1 persisten, 4 cerrados. Abiertos: 0 CRITICO, 0 IMPORTANTE, 2 MENOR.

Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.

| revisora | ronda | estado | id | severidad | clase | fichero | linea | evidencia | descripcion |
|---|---|---|---|---|---|---|---|---|---|
| taskcodetwo:code-quality-reviewer | 2 | abierto | N1 | MENOR | correccion | crates/tc2/src/panel/trabajo.rs | 212 | borde | Solo sin-respuesta y sin-linea se tratan como hijo ya lanzado, pero no-se-lanza tambien sale tras el spawn cuando try\_wait falla en esperar\_con\_plazo \(se mata al hijo\): las tareas quedan error aunque el hijo pudo publicar; el comentario dice que los demas Err son de antes de lanzar. |
| taskcodetwo:code-quality-reviewer | 1 | cerrado | H1 | IMPORTANTE | correccion | crates/tc2/src/panel/trabajo.rs | 210 | reproduccion | Con Err de la accion \(sin-respuesta por plazo o sin-linea\) todas las tareas del trabajo salen resultado=error, aunque el hijo pudo publicar commits antes de morir; el plan \(paso 7\) y la decision 11 de la adenda piden desconocido. |
| taskcodetwo:code-quality-reviewer | 1 | abierto | H5 | MENOR | fidelidad-evidencia | crates/tc2/src/terminar/mod.rs | 156 | mutante | Que finish --confirmar so tome confirmacion.lock no tiene test: quitarlo deja los 34 tests de terminar.rs en verde. |
| taskcodetwo:code-quality-reviewer | 1 | cerrado | H2 | MENOR | fidelidad-evidencia | crates/tc2/src/panel/servidor.rs | 394 | mutante | El tope de 8 KiB del cuerpo \(413\) no tiene test; tampoco el 400 por Transfer-Encoding \(linea 388\) ni el 415 \(linea 609\): sus mutantes sobreviven a lib y panel\_servidor. |
| taskcodetwo:code-quality-reviewer | 1 | cerrado | H3 | MENOR | fidelidad-evidencia | crates/tc2/src/panel/accion.rs | 164 | mutante | Ningun test prueba un lote de exactamente MAX\_LOTE \(5\): el cambio de \> a \>= aqui, en post\_trabajo y en validar\_lote sobrevive y rechazaria lotes de 5. |
| taskcodetwo:code-quality-reviewer | 1 | cerrado | H4 | MENOR | fidelidad-evidencia | crates/tc2/src/plan/mod.rs | 495 | mutante | El rechazo no-pendiente del lote antes del gesto \(decision 5 de la adenda\) no tiene test: anularlo deja todo en verde. |

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple
