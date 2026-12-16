# Brainstorm — TASK-196, rol arquitectura (ronda 1)

- Rol: `brainstorm-arquitectura`
- Agente: a2db164400622a0f3

## Enfoque

Vía A. Solo se toca el paso «Consultar al modelo» del job `consultar` en `.github/workflows/revision-ia.yml` (líneas 500-581). El `curl` a Messages pasa a `claude -p` (CLI de Claude Code, instalado con npm en un `run`), autenticado con `CLAUDE_CODE_OAUTH_TOKEN` del entorno `revisor`. El contrato de salida no cambia (`r<i>`/`e<i>`, tope de 64 KiB, base64), así que `validar`, `publicar`, `leer_revision` y la puerta de `tc2 review`/`auto`/`lote` siguen igual. La decisión va en una adenda a F1-8 y F1-15, no en un ADR nuevo.

## Piezas y limites

- **Paso `modelo` del job `consultar` (se extiende).** Solo cambia cómo se hace la llamada (de `jq`+`curl` a `claude -p --model "$modelo" --output-format json`, sin herramientas) y cómo se saca el texto (`.result` en vez de `.content[].text`). El bucle sobre `lista.tsv`, el corte por la mitad, los huecos y el vocabulario de `estado` no cambian. Es la frontera más estrecha posible: un solo productor de `r<i>` con la misma forma de salida.
- **Backend en el mismo paso (se extiende).** Con el token OAuth, el CLI; sin token y con `ANTHROPIC_API_KEY`, `curl` como hoy; sin ninguno, `sin-clave-del-modelo`. Es un productor con dos transportes, no dos jobs ni dos workflows, para no romper a los llamadores que pagan la API. Si el ADR quita la API del todo, se borra la rama `curl`.
- **Lint `xtask/src/workflows.rs`, mapa de secretos (líneas 2842-2852) (se extiende).** Se añade `("CLAUDE_CODE_OAUTH_TOKEN", "consultar")`. `ACCIONES_ADMITIDAS` (línea 349) no se toca: el CLI se instala con `npm` en un `run`, no con `uses: anthropics/claude-code-action`, que la lista blanca rechazaría.
- **`crates/tc2` (no se toca):** `plataforma/github.rs::leer_revision`, `plataforma/puertas.rs`, `hallazgos/*`. La puerta ya exige que el check venga de la App de origen (`ronda::revision_de_origen(runs, origen)`, github.rs:934) y que el título case con los aceptados (`dictamen_publicado`, línea 967), sin depender de qué modelo escribió la respuesta.
- **Adendas en F1-8 y F1-15 (se extienden).** El secreto de `consultar` pasa a ser el token de suscripción de la persona (con más alcance que una clave de API), el CLI corre sin herramientas y el coste pasa de «por token» a «cuota de suscripción».
- **Llamador del repo E2E (se extiende).** Subir el SHA fijado de `revision-ia.yml@<sha>` y dar de alta el secreto en su entorno `revisor`.

## Orden de construccion

1. Adenda del ADR (F1-8 y F1-15) con A frente a B y la decisión.
2. Paso `consultar` con los dos transportes y la tupla nueva en el lint. Se puede entregar solo: sin el token se comporta igual que hoy.
3. La persona ejecuta `claude setup-token` (interactivo) y da de alta el secreto en el entorno `revisor` del repo E2E.
4. Subir el SHA en el llamador E2E y ejecutar el lote de 2 tareas hasta `lote/<nombre>`, guardando la evidencia.

Troceo: pasa de una hora, sobre todo por el E2E. Propone 196a (pasos 1 y 2, con su revisión) y 196b (pasos 3 y 4, que depende de 196a y del paso manual de la persona).

## Alternativa descartada

- **B, subagente local más publicación con la clave de la App revisora en la máquina.** Choca con F1-6 D5b («Revisor en la máquina del agente… Descartada: el agente la leería y publicaría `revision-ia` como revisor», línea 59), con F1-6 línea 420 («ni la persona ni el agente la tienen en local») y con la adenda 3 de F1-8 (línea 548). Además duplicaría en local `preparar` y `validar` y ataría `tc2 lote`, que es desatendido, al arnés de Claude Code.
- **`anthropics/claude-code-action` en `consultar`.** Habría que ampliar `ACCIONES_ADMITIDAS`, metería código de terceros en un job con privilegio y trae herramientas y acceso al repo que `consultar` no debe tener.

## Desacuerdos previstos

- **Con testing, sobre el criterio 2:** con la vía A no hay código nuevo en `tc2` que mutar, porque la puerta es la misma y ya tiene sus pruebas (github.rs:1379-1471). El test mutable que corresponde es el del lint. No conviene inventar código en `tc2` solo para tener algo que mutar.
- **Con riesgos, sobre la inyección de prompt:** aceptable si el CLI corre sin herramientas y sin checkout, como hoy `curl`. Me opongo a un job aislado aparte, que duplicaría `consultar`.
- **Sobre la rama `curl`:** la defiende como respaldo dentro del mismo paso; si la regla de no gastar se lee como «quitar la API», que lo decida el ADR, no con dos workflows.

## Suposiciones no verificadas

- Que `claude -p` acepta los ids de modelo de `tc2 revisoras` y algo equivalente a `effort: high`, y que con `--output-format json` el texto sale en `.result` con `is_error` y `usage`.
- Que el CLI da prioridad a `ANTHROPIC_API_KEY` sobre el token OAuth si están las dos.
- Que los términos de la suscripción admiten `claude setup-token` en CI y que la cuota (ventanas de 5 h) aguanta un lote.
- Que una adenda a F1-8 y F1-15 cumple «decidida en un ADR de docs/adr/».
- Que el repo E2E llama a `revision-ia.yml` fijado por SHA y tiene el entorno `revisor`.
