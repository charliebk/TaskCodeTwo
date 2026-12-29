# PoC N6 de la consola del agente (TASK-269, 2026-12-28)

Medición en Windows de las seis condiciones de salida de la consola del agente
embebida en el panel (ADR [F11-2](../../adr/F11-2-panel-puesto-de-trabajo.md),
pieza 4, «Condición de salida: PoC mínima N6»).

**Veredicto: la consola NO entra en la primera entrega.** Pasan las condiciones
1, 2, 4, 5 y 6; **falla la 3**: con `--permission-mode dontAsk` y una lista
`allow` que solo nombra `tc2 identidad`, el agente ejecutó `git status` (orden
de solo lectura que Claude Code aprueba sola) y leyó un fichero fuera del repo
con `Read` (regla `allow` heredada de los ajustes de usuario por
`--setting-sources user`). Por la regla del ADR (líneas 266-269), si falla
cualquiera de 1-5 el plan se escribe en el editor (pieza 3) y la consola va
detrás, después de la 2.0.0.

- [`informe.md`](informe.md): montaje, banderas, lista blanca del entorno, lo
  ejecutado y las líneas decisivas por condición, hallazgos para N8 y límites.

La PoC no es código de producto: los scripts (`lanzar.ps1`, `filtro.ps1`,
`c4-servidor.ps1`, `marcar.ps1`), el repo de prueba y la evidencia cruda
vivieron fuera del repo, en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-269\poc\`,
y se borraron al terminar; las transcripciones del repo de prueba se borraron
con `claude purge`. Lo que hace falta para revisar está citado en el informe.

Coste: 4 turnos de usuario con `--model haiku` (resuelto a
`claude-haiku-5-5`) sobre la suscripción, sin `ANTHROPIC_API_KEY`.
