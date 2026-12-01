# Evidencia del criterio 1 — `tc2 metricas` frente a EFECTO-016

Orden (2026-12-01, binario de la rama, solo lectura en los dos repos: `git status` limpio antes y despues):

```
tc2 metricas --por-version --hasta 2026-11-13 --repo <ToolsaWeb> --repo <OpenDockTrading>
metricas ok proyectos=ToolsaWeb,OpenDockTrading tareas=198 terminadas=198 ilegibles=0
```

Fuente: sin rama de estado, las carpetas `tareas/00..04` del commit de `develop` de cada repo.
Solo cifras agregadas; no se copia ningun `tarea.md`.

## Comparativa (las 6 filas de la tabla de EFECTO)

| Proyecto | Version | Tareas EFECTO / tc2 | Plan→finish EFECTO / tc2 | Rondas EFECTO / tc2 | Tokens impl. EFECTO / tc2 | Tokens revision EFECTO / tc2 |
|---|---|---|---|---|---|---|
| ToolsaWeb | 0.12 | 8 / 8 | 172 / 172 | 3,75 / 3,75 | 47,6 M / 47,6 M | 37,9 M / 37,9 M |
| ToolsaWeb | 0.14 | 21 / 21 | 134 / **133** | 2,62 / 2,62 | 20,9 M / 20,9 M | 14,3 M / 14,3 M |
| ToolsaWeb | 0.16 | 1 / 1 | 146 / 146 | 2 / 2 | 10,0 M / 10,0 M | 5,6 M / 5,6 M |
| OpenDockTrading | 0.13 | 8 / 8 | 86 / 86 | 4,75 / 4,75 | 12,1 M / 12,1 M | 15,2 M / 15,2 M |
| OpenDockTrading | 0.14 | 26 / 26 | 75 / **72** | 2,5 / 2,5 | 9,4 M / 9,4 M | 8,6 M / 8,6 M |
| OpenDockTrading | 0.16 | 2 / **3** | 114 / **82** | 2,5 / **2,67** | 19,2 M / **17,0 M** | 12,7 M / **10,2 M** |

tc2 agrupa por la version exacta del `finish` (`0.12.0`, `0.14.0`, `0.16.0`), como `taskctl metricas --por-version`;
en estos repos cada grupo de EFECTO es una sola version exacta. tc2 da ademas grupos que EFECTO no puso en su
tabla (ToolsaWeb 0.13.0 con 2 tareas, OpenDockTrading 0.12.0 con 2, y las «sin version», anteriores a que el
`finish` anotara la version); no cambian las 6 filas.

## Diferencias y su causa

1. **Plan→finish de las dos filas 0.14 (133 frente a 134, 72 frente a 75): EFECTO no desconto las pausas.**
   En cada uno de esos grupos hay una tarea con una fila `pausa` (de 160 a 114 min en ToolsaWeb, de 80 a 70 min
   en OpenDockTrading). Recalculado sin descontar pausas, la mediana sale 134,15 y 75,47: exactamente las de
   EFECTO. tc2 aplica la regla vigente de taskctl (TASK-086, `duracionSinPausas`: la pausa hasta la transicion
   siguiente no cuenta), que es la que pide el plan; el script de duraciones de EFECTO medía el calendario bruto.
   Rondas y tokens de esos grupos coinciden.
2. **OpenDockTrading 0.16: 3 tareas en lugar de 2: TASK-069 se cerro el mismo dia 13, despues de la medicion.**
   EFECTO la da «en curso»; su `finish` es de las 23:01 UTC del 13-11 y `--hasta` es por dia, asi que entra.
   Sin ella (las dos de EFECTO, TASK-016 y TASK-063) tc2 da exactamente 113,9 → 114 min, 2,5 rondas, 19,2 M y
   12,7 M. No hay forma de acotar por hora con `--hasta AAAA-MM-DD`, y no se ha anadido: el criterio pide el dia.

Con esas dos causas explicadas, las 6 filas se reproducen en n, mediana, rondas medias y tokens medios.
