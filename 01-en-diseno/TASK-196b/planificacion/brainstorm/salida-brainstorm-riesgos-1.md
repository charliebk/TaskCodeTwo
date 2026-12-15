# Salida — brainstorm riesgos (ronda 1), TASK-196b

## Riesgos, de mayor a menor dano

- **Token publicado en el check-run publico.** Si `--tools ""` en el CLI real 2.1.346 no deja al modelo sin herramientas (196a solo lo probo con un `claude` falso) y una inyeccion en el diff le hace leer `env`, `consultar` pasa `.result` en base64 (revision-ia.yml:592), el enmascarado no reconoce el token codificado y `publicar` lo pone en `texto.md`. Contencion: en la primera ejecucion real, demostrar con la salida del CLI (init/`tools`, `permission_denials`) que no hay herramientas, y comparar el texto con `$CLAUDE_CODE_OAUTH_TOKEN` antes del base64.
- **El lote agota la cuota de la sesion de trabajo.** Lote y agente comparten suscripcion y periodo: 2 PR × N revisoras en Opus `--effort high` × rondas. Consecuencia: 429 en el runner o agente sin cuota a mitad de ciclo. Contencion: sin otras sesiones abiertas, contar llamadas antes y aceptar el 429 como resultado valido.
- **«Sin gasto» falso si la suscripcion tiene uso extra de pago activado** (hipotesis no comprobada). Contencion: la persona comprueba y deja constancia de que esta desactivado.
- **Check `revision-ia` de la App equivocada y el lote integra igual** si `TC2_APP_REVISOR_ID` vale 5832411 o `plataforma.revisor_id` de la base E2E no es 5846307. El origen de `guardar_informe` y `terminar` (lineas 342 y 277) no tiene test (mutacion superviviente, 196a). Contencion: evidencia desde `gh api .../commits/<sha>/check-runs` (`app.id`), no desde el log; cerrar el hueco o dejarlo como hallazgo.
- **Se pierden todas las respuestas si una revisora agota el tiempo:** `timeout-minutes: 60` en `consultar` frente a `timeout 900` × hasta 6 revisoras = 90 min. Con 2 revisoras no pasa; anotarlo como limite, no verificado para 6.
- **401 con el token nuevo** si la revocacion fue posterior al `setup-token`. Contencion: una consulta (un PR, una revisora) antes del lote.
- **Reintentos que ensucian la evidencia:** cada relanzamiento publica otro check-run y gasta cuota; tentacion de retocar el diff hasta que el modelo apruebe (Desviacion 4D). Contencion: recoger todos los check-runs del SHA.

## Puntos sin retorno

- Exposicion del token: solo cabe revocar (cierra sesion en todos los dispositivos).
- Check-runs publicados: no se borran por API.
- Cuota consumida.

## Descartado a proposito

- Llamador sin `checks: read`: se ve enseguida y no dana; se copia el llamador documentado.
- PR de forks y autoactualizador: ya excluidos (`DISABLE_AUTOUPDATER=1`, revision-ia.yml:515).
- Lint esquivable linea a linea (MEN-4 de 196a): ya aceptado.

## Desacuerdos previstos

- Con testing: la ausencia de `ANTHROPIC_API_KEY` en el entorno no basta; `secrets: inherit` entrega secretos de repo y organizacion: listar los tres niveles y prueba positiva (origen de la autenticacion en la salida del CLI). `total_cost_usd` es una estimacion.
- Con arquitectura: no relanzar hasta que salga verde; un `failure` legitimo se documenta; tareas de prueba triviales elegidas antes.
- Con arquitectura: solo la persona manipula el token.

## Suposiciones no verificadas

- `--tools ""` deja al modelo sin herramientas en el CLI real.
- Las formas de salida del CLI real ante 401, 429 o timeout coinciden con las del doble.
- GitHub descarta salidas de job con secretos en claro y procesa `GITHUB_OUTPUT` al terminar el paso.
- El token nuevo se genero despues de la revocacion.
- No hay `ANTHROPIC_API_KEY` en repo ni organizacion, y el uso extra esta desactivado.
