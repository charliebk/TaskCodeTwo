# Revision IA de TASK-213 (PR 42, commit 23a64258e1caa41de6c9ea9f111fac386adb2ef0)

Veredicto: **rojo** (conclusion failure). Ronda 2: 4 nuevos, 0 persisten, 3 cerrados. Abiertos: 0 CRITICO, 1 IMPORTANTE, 3 MENOR.

Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.

| revisora | ronda | estado | id | severidad | clase | fichero | linea | evidencia | descripcion |
|---|---|---|---|---|---|---|---|---|---|
| taskcodetwo:code-quality-reviewer | 2 | abierto | N1 | IMPORTANTE | contrato | docs/panel/vistas-del-dashboard.md | 301 | reproduccion | La regla endurecida prohibe a la pagina recuentos y sumas, pero V-coste-fase \(tokens por fase y dia, medias\), V-avance-hito \(horas por hito\), V-carga \(recuento por persona y veredicto de una sola persona\) y V-cfd \(recuento diario por banda\) siguen necesitandolos y no tienen campo ni dueno en la tabla de huecos; tampoco hay umbral de suficiente para V-burndown-horas ni V-carga. |
| taskcodetwo:code-quality-reviewer | 2 | abierto | N2 | MENOR | contrato | docs/panel/vistas-del-dashboard.md | 265 | borde | El dueno de los resumenes ciclo y espera es Fila, que es una fila por tarea; el agregado entre tareas con mediana y p80 ya vive en metricas::agregado \(Calibracion, que usa cuantil y P80\), y asignarlo a Fila empuja a un segundo agregador. |
| taskcodetwo:code-quality-reviewer | 2 | abierto | N3 | MENOR | contrato | docs/panel/vistas-del-dashboard.md | 313 | borde | La paridad remite a la tabla de Hechos medidos, que no trae ninguna cifra de los campos nuevos \(ritmo, ciclo, cobertura y prevision estan en los apartados 6 de cada vista\), y no fija el instante de la foto ni la copia, de los que dependen las ventanas de 7 y 28 dias. |
| taskcodetwo:code-quality-reviewer | 2 | abierto | N4 | MENOR | fidelidad-evidencia | docs/panel/vistas-del-dashboard.md | 266 | borde | Los campos nuevos \(ciclo, espera, sin\_estimar, cobertura\) estan en la tabla de huecos y en los criterios pero no en la tabla de eleccion ni en el mapa de vistas, que siguen pidiendo solo metricas\[\] para V-ciclo y horas\[\] para V-burndown-horas. |
| taskcodetwo:code-quality-reviewer | 1 | cerrado | H1 | IMPORTANTE | contrato | docs/panel/vistas-del-dashboard.md | 306 | reproduccion | Los criterios nuevos dicen que la pagina no calcula \(decision 2 del ADR F11-1\), pero le dejan contar «sin estimar», la cobertura «con dato: N de M», el umbral del 80 % por dia y la mediana y el p80 del ciclo, sin ningun campo ni dueno en la tabla de huecos. La 133 no se puede cumplir sin incumplir el ADR o sin pedir un campo que el documento no pide. |
| taskcodetwo:code-quality-reviewer | 1 | cerrado | H2 | MENOR | contrato | docs/panel/vistas-del-dashboard.md | 308 | reproduccion | El criterio de paridad compara con las cifras del prototipo, que no esta en el repo \(carpeta de pruebas temporal o artifact privado\), asi que un test no puede leerlas. Ademas no reformula el criterio 6 de la 133 ni la paridad de la 136, como pedian el paso 3 y P4 del plan. |
| taskcodetwo:code-quality-reviewer | 1 | cerrado | H3 | MENOR | fidelidad-evidencia | docs/panel/vistas-del-dashboard.md | 203 | borde | La lista de campos de coste.fases\[\] esta incompleta: los JSON reales traen tambien avisos y fuente\_tarifa. La conclusion de que no hay modelo si es cierta. |

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple
