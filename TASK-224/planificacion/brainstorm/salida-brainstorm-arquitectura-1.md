## Enfoque
Repetir el precedente TASK-196/202 (ADR F1-15, líneas ~998-1025, que movió las 5 revisoras a `plugin/skills/` con id `taskcodetwo:`). Crear `plugin/agents/` con los 6 `brainstorm-*` (+ `task-workflow` si S07 queda) y cambiar los ids de S02-S07 en la tabla del ADR de `taskcode-plugin:` a `taskcodetwo:`. La selección no se toca: lee las filas del ADR con `include_str!` (`crates/tc2/src/seleccion/tabla.rs:12`) y el inventario ya indexa `agents/<n>.md` de cada plugin con prefijo `plugin:id` (`inventario.rs:16,524`).

## Piezas y limites
- `plugin/agents/brainstorm-{arquitectura,riesgos,testing,dominio,rendimiento,unificador}.md` — nuevas: existe copia legible en el 0.23 `agents/` (solo referencia), no hay equivalente en `plugin/` — se adaptan a tc2 (`tc2 plan guardar`, sin `taskctl`) como se hizo con las revisoras.
- `docs/adr/F1-15-...md` filas S02-S07 (líneas 519-524) y ejemplo de línea 361 — solo prefijo de ids — es la única fuente de verdad; el código no hardcodea ids de diseño.
- `plugin/skills/code-quality-reviewer` y las otras 4 revisoras — ya existen. El aviso `no-instalado:taskcodetwo:code-quality-reviewer` sale de que el plugin no está instalado/habilitado, no de que falte la skill (`mod.rs:789-793`).
- `crates/tc2/src/plan/operacion.rs:331` `roles_de` — casa por sufijo tras `rsplit(':')`, sirve con cualquier prefijo.
- `plugin/.claude-plugin/plugin.json` — se extiende solo si Claude Code no autodescubre `agents/` (suposición); subir versión.
- Fixtures y tests con prefijo viejo (`seleccion/mod.rs:899,1440-1475`, `metricas/fila.rs:508-550`, `metricas/acierto.rs:720`, `tests/plan.rs`, `tests/aprobar.rs`) — se actualizan; los de métricas son históricos y pueden quedarse como datos de entrada.

## Orden de construccion
1. Crear `plugin/agents/*.md` (6 roles) desde la 0.23, adaptando referencias; sube la versión del plugin.
2. Cambiar prefijo en S02-S07 del ADR + nota de decisión (como la de TASK-202); `tabla.rs` lo recoge solo.
3. Actualizar tests/fixtures de selección y plan; comprobar `las_tablas_del_adr_se_leen`.
4. Criterio 2 (revisoras vacías para `.taskcode/config.yml` en riesgo-alto): comprobar si S08/S09 dan genérica con solo `taskcodetwo` instalado; si sigue vacío es otra causa (ruta sin dominio / umbral) y se arregla aquí.
5. Verificar en sesión limpia con plugin legado apagado: `tc2 plan` sin avisos.

## Alternativa descartada
- Alias o doble resolución (`taskcode-plugin:X` o `taskcodetwo:X` en `instalado()`) — mete en el código una tabla de equivalencias que el ADR decidió no tener (decisión 1: reglas fuera del código) y deja al plugin legado como dependencia encubierta.
- Copiar los agentes a `.claude/agents/` del proyecto — ids sin prefijo y no sirve a otros repos.

## Desacuerdos previstos
- riesgos — PR abiertos y métricas con ids viejos — sin equivalencia, igual que en 202; no añadir mapeo de prefijos.
- riesgos/dominio — mover también `task-workflow` — dejarlo fuera salvo que tc2 tenga equivalente (es del flujo 0.16).

## Suposiciones no verificadas
- Claude Code autodescubre `plugin/agents/` sin declararlo en `plugin.json` — mirar docs o probar en carpeta limpia.
- El criterio 2 se arregla solo con el prefijo — reproducir `tc2 auto` y ver qué filas S08/S09 disparan.
- El plugin `taskcodetwo` está habilitado en `installed_plugins.json` de esta máquina — si no, el aviso es de instalación y no de diseño.
- Más sitios con `taskcode-plugin:` en docs/skills (`plugin/skills/auto/SKILL.md`, `docs/ci/revision-ia.md`) — grep antes de cerrar.
