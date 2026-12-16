# Brainstorm — TASK-196, rol riesgos (ronda 1)

- Rol: `brainstorm-riesgos`
- Agente: a09da2f823660e974

## Riesgos, de mayor a menor dano

- **Vía B: la puerta se puede falsificar.** El agente que implementa tiene en su máquina la clave de la App revisora, y `es_revision_de` (ronda.rs:106) solo compara `name` y `app.id`. Cualquier proceso local con esa clave publica un `revision-ia: verde` válido sin revisar nada, con la identidad que hoy certifica la independencia. Mitigación: en B, la clave no sale nunca del entorno `revisor`; publica solo el workflow, nunca `tc2` en local.
- **Vía B: un verde local tapa un rojo de CI.** `revision_de_origen` (ronda.rs:121) toma el check más nuevo de la App en el commit. Si B publica después que CI, o en carrera con él, gana el último en escribir. Lo dispara un reintento de `tc2 review` o un lote que relanza la revisión, y el lote integra con hallazgos abiertos. Mitigación: una sola vía publica en cada repo, o un nombre o `external_id` que `tc2` distinga.
- **Vía A: prompt injection con herramientas.** El prompt lleva el diff entero, que controla quien abre el PR. Si `claude -p` corre con Bash o WebFetch activos, el job ve `GH_TOKEN` (yml:503) y `CLAUDE_CODE_OAUTH_TOKEN` y puede sacarlos o escribir su propio JSON de veredicto. Mitigación: herramientas apagadas con una lista explícita y vacía de herramientas permitidas (no basta con una lista de prohibidas) y el paso sin `GH_TOKEN` en su `env`.
- **Vía A: el texto del CLI se cuela como veredicto.** Si se agota la cuota o falla la autenticación, el CLI puede salir con código 0 e imprimir un aviso, que entraría como `r<i>` válido. Hoy `validar` lo dejaría en `incompleta` por faltarle el bloque json (supuesto). Mitigación: comprobar el código de salida y el `is_error` de `--output-format json` antes de escribir `r<i>`, y terminar en `estado=error-...`.
- **La suscripción se agota a mitad de lote.** Unas tareas ya tienen verde y otras quedan en `incompleta`, que no cuenta (ronda.rs:160). El lote se queda colgado con ramas a medias. Mitigación: `tc2 lote` corta y lo dice, sin reintentar en bucle ni degradar la puerta. Reintentar es seguro porque `incompleta` no sirve de base.
- **El token OAuth caduca, se revoca o cambia la suscripción.** Todas las revisiones salen sin respuesta y el lote se bloquea sin aviso. En B, si se filtra la clave de la App, alguien firma verdes hasta que se rote. Mitigación: aviso `::error::` distinguible y la rotación documentada en el ADR.
- **Equivalencia de modelo.** La ruta actual usa `fallbacks: "default"`, `effort: high` y `max_tokens: 16000` (yml:537-540), que el CLI no tiene iguales: el mismo título de check puede cubrir otra calidad de revisión. Mitigación: la cabecera del resumen dice con qué vía se revisó.

## Puntos sin retorno

- Publicar un check-run verde en un commit que después se integra: GitHub no deja borrar check-runs, y el merge `--no-ff` en `lote/<nombre>` ya usó ese veredicto.
- En la vía B, copiar la clave privada de la App a la máquina del agente: desde ese momento queda expuesta y solo se vuelve atrás rotándola.

## Descartado a proposito

- Compatibilidad con los checks ya publicados: con el mismo formato de título y resumen y la misma App, `elegir` los lee igual.
- Dos workflows de la vía A sobre el mismo SHA: pasa lo mismo hoy con la API; no empeora.

## Desacuerdos previstos

- **Con arquitectura, si propone la vía B:** la rechazo de raíz. Rompe la independencia entre revisor y agente que justifica la puerta. La vía A es la segura: solo cambia cómo se llama al modelo dentro de `consultar`, y `preparar`, `validar`, `publicar` y el lector de `tc2` no cambian.
- **Con testing:** el test que la mute y salga en rojo tiene que cubrir también un verde publicado por la App pero generado fuera del workflow. En la vía B ese verde no se distingue y ese test no se puede escribir.

## Suposiciones no verificadas

- Que los términos de uso permitan usar el token OAuth de la suscripción (`claude setup-token`) en CI. Hay que mirar los términos y `claude-code-action`.
- Cuánto dura el token y si los límites de la ventana de uso aguantan 6 revisoras con prompts grandes por tarea.
- Con qué código de salida y qué salida estándar acaba el CLI con `-p --output-format json` cuando se agota la cuota.
- Que `validar` convierta un `r<i>` sin bloque json en `incompleta` y no en verde (yml:583-705, no leído).
- Que el entorno `revisor` tenga protecciones que impidan a un PR leer el secreto nuevo.

Leído: `.github/workflows/revision-ia.yml` (472-586 y cabecera) y `crates/tc2/src/hallazgos/ronda.rs` (95-174).
