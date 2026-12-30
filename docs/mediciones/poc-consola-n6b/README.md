# PoC N6b de la consola del agente (TASK-288, 2026-12-30)

Medición en Windows de si `--restricted`, `--tools` o una regla `deny` de
Claude Code arreglan la condición 3 de la consola del agente (ADR
[F11-2](../../adr/F11-2-panel-puesto-de-trabajo.md), pieza 4), que falló en la
[PoC N6](../poc-consola-n6/README.md): con `dontAsk`, `git status` se ejecutó
sin estar en la lista `allow`.

**Veredicto: ninguna variante desbloquea la consola; sigue fuera de la primera
entrega.** O la shell existe y Claude Code aprueba solo `git status` (control,
`--tools`, `--restricted --tools`), o la shell desaparece entera y con ella
`tc2 identidad` (`--restricted`, `deny ["Bash","PowerShell"]`, porque el `deny`
gana al `allow` específico). Con `--setting-sources project` en un repo sin
ajustes ya no se heredan los `allow` del usuario: el `Read` fuera del repo se
denegó en las cinco corridas.

- [`informe.md`](informe.md): pregunta, tabla por variante, regla de veredicto
  D5, montaje, banderas, líneas decisivas, hallazgos para N8, desviaciones y
  límites.
- [`medir.ps1`](medir.ps1): script reproducible (PowerShell 5.1). `-Seco` monta
  e imprime las órdenes sin llamar al modelo; `-Variante`, `-Repetir` y
  `-SoloClasificar`; `-Raiz` se valida (fuera del repo, bajo
  `%LOCALAPPDATA%\pruebas-claude\`). Solo lee el SHA-256 de
  `~/.claude/settings.json` y se para si cambia.

La salida cruda (rutas con el usuario, `session_id`) vive fuera del repo, en
`%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-288\evidencia\`, y se borra al
cerrar la tarea; lo necesario para revisar está citado en el informe.

Coste: 5 turnos de usuario con `--model haiku` (resuelto a `claude-haiku-5-5`)
sobre la suscripción, sin `ANTHROPIC_API_KEY`; `total_cost_usd` informado
0,0130 en total. La reserva (sexto turno) no se usó.
