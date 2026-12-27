# Revision IA de TASK-263 (PR 43, commit 4c8f141195716fb5e15fe8b686ca6964c33bbf4c)

Veredicto: **rojo** (conclusion failure). Ronda 3: 3 nuevos, 0 persisten, 3 cerrados. Abiertos: 0 CRITICO, 1 IMPORTANTE, 2 MENOR.

Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.

| revisora | ronda | estado | id | severidad | clase | fichero | linea | evidencia | descripcion |
|---|---|---|---|---|---|---|---|---|---|
| taskcodetwo:code-quality-reviewer | 3 | abierto | I4 | IMPORTANTE | fidelidad-evidencia | docs/adr/F11-2-panel-puesto-de-trabajo.md | 504 | borde | La correccion de H2 \(proponer no firma\) no llega a TASK-284: su objetivo y su criterio 3 siguen exigiendo persona tambien a proponer, y ni Como cambian \(l. 504\) ni Consecuencias listan TASK-284 entre las tareas cuyos criterios se reescriben. |
| taskcodetwo:code-quality-reviewer | 3 | abierto | M1 | MENOR | fidelidad-evidencia | docs/adr/F11-2-panel-puesto-de-trabajo.md | 513 | borde | El ADR dice que TASK-092 hoy depende solo de \[TASK-040b, TASK-136\] y que las dependencias se ponen al cerrar TASK-263, pero ya estan puestas y contradice la l. 427-432. |
| taskcodetwo:code-quality-reviewer | 3 | abierto | M2 | MENOR | fidelidad-evidencia | docs/adr/F11-2-panel-puesto-de-trabajo.md | 457 | borde | La fila N9 pone 'N7 \(y N8 si entra\)' aunque la l. 431 dice que la columna es la lista real; TASK-272 solo depende de TASK-270. |
| taskcodetwo:code-quality-reviewer | 2 | cerrado | H1 | IMPORTANTE | fidelidad-evidencia | docs/adr/F11-2-panel-puesto-de-trabajo.md | 431 | borde | El ADR afirma que la columna Depende de es la lista real de dependencias, pero N8, N11 y N14 declaran N19, N20 y N18 y TASK-271, TASK-275 y TASK-277 no las tienen: las aristas en que se apoya la correccion de I1-I3 no existen en el grafo. |
| taskcodetwo:code-quality-reviewer | 1 | cerrado | I2 | IMPORTANTE | fidelidad-evidencia | docs/adr/F11-2-panel-puesto-de-trabajo.md | 182 | reproduccion | La contencion C1 declara bloqueante el seguimiento finish exige persona siempre, pero no hay ninguna tarea con ese seguimiento y la N8 \(TASK-271\) depende solo de TASK-264 y TASK-269: el bloqueo no existe en el grafo. |
| taskcodetwo:code-quality-reviewer | 2 | cerrado | H2 | MENOR | contrato | docs/adr/F11-2-panel-puesto-de-trabajo.md | 464 | borde | N18 exige firma de persona y requiere-persona tambien para tc2 hito proponer, que en F1-18 \(D4a\) solo escribe la propuesta fuera del repo y no firma; la firma es de abrir y no-necesario. |

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple
