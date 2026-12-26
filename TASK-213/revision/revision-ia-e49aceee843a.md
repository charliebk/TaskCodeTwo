# Revision IA de TASK-213 (PR 42, commit e49aceee843a00f0d5d772d481ec1aebd2ad969c)

Veredicto: **verde** (conclusion success). Ronda 3: 4 nuevos, 0 persisten, 4 cerrados. Abiertos: 0 CRITICO, 0 IMPORTANTE, 4 MENOR.

Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.

| revisora | ronda | estado | id | severidad | clase | fichero | linea | evidencia | descripcion |
|---|---|---|---|---|---|---|---|---|---|
| taskcodetwo:code-quality-reviewer | 3 | abierto | R3-1 | MENOR | contrato | docs/panel/vistas-del-dashboard.md | 305 | borde | La frontera solo admite agrupar, sumar, contar y apilar como pintar y declara calcular todo lo demas, pero el documento deja a la pagina divisiones y restas sin campo: medias por tarea de V-coste-fase, lead time por tarea de V-ciclo y el coste medio, progreso y desviacion de los criterios actuales de la 133. |
| taskcodetwo:code-quality-reviewer | 3 | abierto | R3-2 | MENOR | fidelidad-evidencia | docs/panel/vistas-del-dashboard.md | 309 | reproduccion | Atribuye a la decision P6 del plan el 80 % de horas y estimacion y el minimo de dos personas para la carga; la P6 de plan-final.md:434 solo fija 80 % de coste y 30 cierres en 28 dias, y deja el valor final a la eleccion de Carlos, que no los fijo. |
| taskcodetwo:code-quality-reviewer | 3 | abierto | R3-3 | MENOR | fidelidad-evidencia | docs/panel/vistas-del-dashboard.md | 285 | reproduccion | La tabla de eleccion ya exige ciclo/espera y cobertura, pero el Mapa de vistas \(lineas 56-67\) sigue con V-ciclo solo de Fila, sin cobertura ni sin\_estimar, y la linea 85 dice que la suma por hito la calcularia Fila; la 4D de la ronda afirma mapa con los campos nuevos. |
| taskcodetwo:code-quality-reviewer | 3 | abierto | R3-4 | MENOR | contrato | docs/panel/vistas-del-dashboard.md | 264 | borde | Cada vista debe mostrar su veredicto de cobertura con test en el umbral, pero solo hay umbral para coste, horas/estimacion, prevision y carga; V-burnup, V-cfd, V-ciclo y V-ritmo no tienen umbral y su suficiente queda sin definir. |
| taskcodetwo:code-quality-reviewer | 2 | cerrado | N1 | IMPORTANTE | contrato | docs/panel/vistas-del-dashboard.md | 301 | reproduccion | La regla endurecida prohibe a la pagina recuentos y sumas, pero V-coste-fase \(tokens por fase y dia, medias\), V-avance-hito \(horas por hito\), V-carga \(recuento por persona y veredicto de una sola persona\) y V-cfd \(recuento diario por banda\) siguen necesitandolos y no tienen campo ni dueno en la tabla de huecos; tampoco hay umbral de suficiente para V-burndown-horas ni V-carga. |
| taskcodetwo:code-quality-reviewer | 2 | cerrado | N2 | MENOR | contrato | docs/panel/vistas-del-dashboard.md | 265 | borde | El dueno de los resumenes ciclo y espera es Fila, que es una fila por tarea; el agregado entre tareas con mediana y p80 ya vive en metricas::agregado \(Calibracion, que usa cuantil y P80\), y asignarlo a Fila empuja a un segundo agregador. |
| taskcodetwo:code-quality-reviewer | 2 | cerrado | N3 | MENOR | contrato | docs/panel/vistas-del-dashboard.md | 313 | borde | La paridad remite a la tabla de Hechos medidos, que no trae ninguna cifra de los campos nuevos \(ritmo, ciclo, cobertura y prevision estan en los apartados 6 de cada vista\), y no fija el instante de la foto ni la copia, de los que dependen las ventanas de 7 y 28 dias. |
| taskcodetwo:code-quality-reviewer | 2 | cerrado | N4 | MENOR | fidelidad-evidencia | docs/panel/vistas-del-dashboard.md | 266 | borde | Los campos nuevos \(ciclo, espera, sin\_estimar, cobertura\) estan en la tabla de huecos y en los criterios pero no en la tabla de eleccion ni en el mapa de vistas, que siguen pidiendo solo metricas\[\] para V-ciclo y horas\[\] para V-burndown-horas. |

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple
