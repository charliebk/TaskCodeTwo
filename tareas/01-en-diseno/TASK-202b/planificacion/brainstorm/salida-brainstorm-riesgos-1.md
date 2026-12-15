# Salida — brainstorm-riesgos (ronda 1)

## Riesgos, de mayor a menor dano
- Prompt sin SKILL.md con `preparar` en verde: si la skill no esta en `tc2-src/plugin/skills` (un `tc2-sha` anterior a 202a, o `PLUGIN` a otra carpeta), yml:449-455 cae a `git -C base show` con `2>/dev/null` y compone sin `--skill`. Disfraz previo; nuevo disparador: `tc2-sha` decide tambien las skills. Contencion: el E2E no pasa `tc2-sha` y se asevera «Tu SKILL.md» en cada `prompts/<i>.md`.
- Llamador que sigue pasando `plugin-*` se queda sin revision al subir el SHA (GitHub rechaza la entrada no declarada; sin verificar). Contencion: buscar `plugin-` en el llamador del E2E y de Topoplanet; linea en docs/ci «al subir el SHA, quitar las entradas `plugin-*`».
- Ids no revisoras con `taskcode-plugin:` (task-workflow, brainstorm-*; seleccion/mod.rs 874-899) dejan de estar instaladas en CI: si la revision las evalua, `avisos=no-instalado:...`. Contencion: mirar `resumen.txt` entero.
- Prefijo del `--plugin` distinto de `huella::NOMBRE`: todas no instaladas, en silencio. Contencion: `jq` que falle en cerrado (valor no vacio) y atarlo a `huella::NOMBRE`.
- SHA nuevo no subido a GitHub: «workflow not found», sin check. Contencion: push y `gh api repos/charliebk/TaskCodeTwo/commits/<sha>` antes de tocar `main` del E2E.
- Filtro de dueno literal `charliebk/TaskCodeTwo` (yml:159, 182): falla en cerrado y el mensaje recomienda `tc2-sha`, que lleva al primer riesgo. Contencion: el mensaje avisa de que `tc2-sha` cambia tambien las skills.
- E2E pisado por PR abiertos al cambiar el llamador en `main`. Contencion: comprobar PR abiertos y anotar el SHA fijado.

## Puntos sin retorno
- El push con `plugin/skills/*-reviewer` y su LICENSE propietaria si el repo es publico (puede estar ya cruzado: comprobar).
- Lo demas es reversible (llamador a `@a606ecf1`, si `charliebk/TaskCode@b044e75` sigue accesible).

## Descartado a proposito
- `tc2-src` privado: ya se saca hoy para compilar.
- Dos SHAs del reutilizable: `unique | length == 1` ya falla en cerrado.
- Volumen de `plugin/` en el checkout: no cambia la seleccion.

## Desacuerdos previstos
- Con testing: «preparar pasa» no prueba C2 sin la asercion sobre `prompts/<i>.md` y `avisos=`.
- Con arquitectura: prefijo por `jq` solo si falla en cerrado y un test lo ata a `huella::NOMBRE`.

## Suposiciones no verificadas
- Llamadores del E2E/Topoplanet sin `plugin-*`.
- GitHub rechaza `with:` no declarada.
- `tc2 revisoras` en CI no evalua S02-S07.
- develop con 202a en GitHub y visibilidad del repo.
- `skill` de `detalle.json` absoluta bajo `tc2-src/plugin` (inventario.rs 486-510).
