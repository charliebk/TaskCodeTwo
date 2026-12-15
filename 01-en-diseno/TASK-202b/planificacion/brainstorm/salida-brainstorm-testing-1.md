# Salida — brainstorm-testing (ronda 1)

## Comprobabilidad
Si. C1 con el lint de xtask sobre el YAML real; C2 con el artefacto `revision-ia-prompts` de un run real. La cabecera «Tu SKILL.md, de la rama base» (prompt.rs:92) sale igual con el respaldo `git -C base show`: hay que comprobar de que fichero sale el contenido.

## Pruebas
- En `cada_mutacion_del_revisor_da_su_error`, regla propia (p. ej. `skills_del_propio_tc2`) y 5 mutaciones con error distinto: (1) entrada `plugin-repo` => «entrada plugin-* no admitida»; (2) checkout `repository: ${{ inputs.plugin-repo }}`/`path: plugin` => «checkout de un repository distinto de charliebk/TaskCodeTwo»; (3) `repository: charliebk/TaskCode` => el mismo; (4) `PLUGIN` fuera de `tc2-src/plugin`; (5) prefijo distinto de `taskcodetwo`. Rojo si la regla devuelve `Ok(())` siempre.
- `el_workflow_del_revisor_pasa_el_lint`: la regla da Ok y ninguna clave de `inputs` empieza por `plugin-`.
- Guia y reutilizable: cada clave `with:` del llamador de docs/ci existe en `inputs` (mirar si ya hay prueba).
- E2E C2: PR con un `.rs`, llamador al SHA nuevo; `gh run download <id> -n revision-ia-prompts`: `resumen.txt` con `taskcodetwo:rust-wasm-reviewer`, ningun `taskcode-plugin:`, `avisos=` sin `no-instalado`; `detalle.json` `.revisoras[].skill` bajo `tc2-src/plugin/skills`; cada `prompts/<i>.md` con la cabecera y un fragmento de «Que se revisa» comparado con `git show <sha>:plugin/skills/...`.
- Contraejemplo: el run viejo (49556387219) debe fallar las aserciones (si conserva artefacto).

## Gasto
`preparar` no llama al modelo; `consultar` si, con `CLAUDE_CODE_OAUTH_TOKEN` (cuota de suscripcion, no API de pago). Recomienda aceptar una consulta (un `.rs`, una revisora); cancelar entre jobs es una carrera.

## Lo que se rompe
- Las 11 anclas de `cada_mutacion_del_revisor_da_su_error` no tocan el plugin (confirmar ejecutandolo).
- `llamador_de_revision_ia_hereda_solo_hacia_revision_ia` solo si la guia pasa `plugin-*`.
- Comentarios yml:13 y 449 obsoletos.

## No cubierto
Respaldo `git -C base show` (haria falta otro repo); calidad del texto de las skills; llamadores de terceros.

## Desacuerdos
- Con arquitectura: regla en `Perfil` o funcion suelta, da igual si cada error tiene su mutacion; nada de «no contiene plugin».
- Con riesgos: mejor una consulta que un E2E con carrera.

## Suposiciones
`$salida` dentro del artefacto; `mutaciones_dan_su_error` asevera que el ancla existe; llamador E2E sin `plugin-*`; entorno `revisor` sin revisor obligatorio; bloque llamador de docs sin `plugin-*`.
