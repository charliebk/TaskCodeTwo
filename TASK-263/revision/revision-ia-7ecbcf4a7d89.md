# Revision IA de TASK-263 (PR 43, commit 7ecbcf4a7d89dab8a4ae744f391b4fa265678e2e)

Veredicto: **rojo** (conclusion failure). Ronda 1: 9 nuevos, 0 persisten, 0 cerrados. Abiertos: 0 CRITICO, 3 IMPORTANTE, 6 MENOR.

Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.

| revisora | ronda | estado | id | severidad | clase | fichero | linea | evidencia | descripcion |
|---|---|---|---|---|---|---|---|---|---|
| taskcodetwo:code-quality-reviewer | 1 | abierto | I1 | IMPORTANTE | fidelidad-evidencia | docs/adr/F11-2-panel-puesto-de-trabajo.md | 368 | borde | El paso del hito de decisiones de F1-18 usa tc2 approve --hito \<n\>, que en el codigo es la aprobacion de un hito del roadmap \(F4-3, plan/mod.rs:213\); F1-18 firma con tc2 hito abrir/no-necesario, que no existe y ninguna N1..N17 construye. Igual en el recorrido \(c\) paso 5. |
| taskcodetwo:code-quality-reviewer | 1 | abierto | I2 | IMPORTANTE | fidelidad-evidencia | docs/adr/F11-2-panel-puesto-de-trabajo.md | 182 | reproduccion | La contencion C1 declara bloqueante el seguimiento finish exige persona siempre, pero no hay ninguna tarea con ese seguimiento y la N8 \(TASK-271\) depende solo de TASK-264 y TASK-269: el bloqueo no existe en el grafo. |
| taskcodetwo:code-quality-reviewer | 1 | abierto | I3 | IMPORTANTE | fidelidad-evidencia | docs/adr/F11-2-panel-puesto-de-trabajo.md | 263 | borde | El ADR afirma que el agente nunca asigna, pero ciclo/liberar.rs:7 permite al agente del dueno reasignar su tarea a otra persona y ninguna N quita ese camino de terminal; contradice la decision 6 de Carlos sin decirlo. |
| taskcodetwo:code-quality-reviewer | 1 | abierto | M1 | MENOR | contrato | docs/adr/F11-2-panel-puesto-de-trabajo.md | 275 | borde | La lanzadora Inicio se abre con tc2 panel sin exigir --trabajo y tiene acciones \(nuevo, unirme, gestos\) fuera de la familia Accion, y la decision 8 de Carlos dice que los botones que cambian algo solo viven en Accion y solo con --trabajo. |
| taskcodetwo:code-quality-reviewer | 1 | abierto | M2 | MENOR | contrato | docs/adr/F11-2-panel-puesto-de-trabajo.md | 126 | mutante | El lote se limita a approve y elegir, pero elegir no es una orden ni un verbo de tc2; las elecciones son approve --elecciones. |
| taskcodetwo:code-quality-reviewer | 1 | abierto | M3 | MENOR | fidelidad-evidencia | docs/adr/F11-2-panel-puesto-de-trabajo.md | 418 | borde | N6, N10 y N12 ponen '—' en Depende de, pero TASK-269, 273 y 274 dependen de TASK-263, y N1 si la lista: la tabla no sigue un criterio. |
| taskcodetwo:code-quality-reviewer | 1 | abierto | M4 | MENOR | contrato | docs/adr/F11-2-panel-puesto-de-trabajo.md | 264 | reproduccion | F1-17 \(l. 50\) fija next --personas N con repartir y reclama el reparto como contrato suyo; F11-2 lo cambia a reparto::proponer sin adenda en F1-17, aunque si la anade en F1-6, F1-9, F1-13 y F11-1. |
| taskcodetwo:code-quality-reviewer | 1 | abierto | M5 | MENOR | fidelidad-evidencia | docs/adr/F11-2-panel-puesto-de-trabajo.md | 526 | borde | Los criterios y dependencias de 133, 134, 136, 260, 261 y 092 se reescriben sin dueno ni fecha; hoy TASK-092 depende de \[TASK-040b, TASK-136\] y puede arrancar sin N1-N15, contra el orden declarado respecto a la 2.0.0. |
| taskcodetwo:code-quality-reviewer | 1 | abierto | M6 | MENOR | fidelidad-evidencia | docs/adr/F11-2-panel-puesto-de-trabajo.md | 414 | borde | La N2 presenta 'Desafio con verbo' y 'el desafio nombra el verbo' como novedad, pero presencia.rs ya tiene Desafio.verbo y texto\(\) firma verbo=...; lo nuevo es ampliar los verbos. |

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple
