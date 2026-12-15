# Plan — TASK-202b: workflow sin plugin externo y E2E (parte b de TASK-202)

(Consolidado por el unificador a partir de 3 roles lanzados en paralelo: arquitectura, riesgos, testing. Son 3 porque la complejidad declarada es alta y la heuristica da simple (solo la dependencia de TASK-202a): el enunciado subestima el coste del E2E real. Los desacuerdos se senalan, no se promedian.)

## Enfoque propuesto
Duracion estimada: 80 min (de la rama abierta al cierre con merge; senales: 2 ficheros de codigo (`.github/workflows/revision-ia.yml`, `xtask/src/workflows.rs`) mas `docs/ci/revision-ia.md`, 2 capas (workflow+lint, E2E externo), 2 criterios, 1 run real con una consulta; el troceo estimaba 75)
- Orden (arquitectura): 1) lint nuevo, rojo con el yml actual; 2) yml: fuera entradas `plugin-*` (yml:106-121) y checkout `path: plugin` (173-178), `PLUGIN=tc2-src/plugin`, `PLUGIN_NOMBRE: taskcodetwo` literal, comentarios 13 y 449; `cargo test -p xtask` verde.
- 3) docs/ci: fuera la fila 191, `tc2-sha` fija tambien las revisoras, llamador de ejemplo sin `plugin-*`, regla «tras el cambio de prefijo, ronda completa» (decision 5 de la persona; hoy no esta escrita: grep del unificador) y «al subir el SHA, quitar `plugin-*`» (riesgos).
- 4) push y `gh api .../commits/<sha>` (riesgos); llamador del E2E sin `plugin-*` al SHA nuevo; 5) PR real con un `.rs` y `gh run download -n revision-ia-prompts` (testing).

## Reutilizacion (Regla 4D)
- `lint_revision` (workflows.rs:491) y su patron `sin_api_de_pago` (514) — xtask — sitio de la regla de entradas `plugin-*` y `PLUGIN` (arquitectura).
- `lint_con` (562) y `Perfil` — xtask — se extiende con `repos_checkout`; una funcion aparte recorreria los jobs dos veces (arquitectura).
- `cada_mutacion_del_revisor_da_su_error` (2976), `mutaciones_dan_su_error` (1716), `el_workflow_del_revisor_pasa_el_lint` (2909), `llamador_de_revision_ia_hereda_solo_hacia_revision_ia` (3321) — xtask — se amplian, no se crean tests paralelos (arquitectura, testing).
- Nuevo: ninguna pieza fuera de la regla de lint (arquitectura). Hueco: xtask no referencia `huella::NOMBRE` del crate tc2 (grep del unificador); atar el prefijo a esa constante pide dependencia nueva o un literal duplicado: sube a decision.

## Desacuerdos entre roles, y como se resuelven
- Origen del prefijo — arquitectura: `PLUGIN_NOMBRE: taskcodetwo` literal / riesgos: `jq` solo si falla en cerrado y un test lo ata a `huella::NOMBRE`; el plan de 202a decia `jq -r .name` de plugin.json — gana arquitectura (literal: sin modo de fallo de `jq`), con la contencion de testing (mutacion 5: prefijo distinto de `taskcodetwo` da error) — el atado a `huella::NOMBRE` va a decision 1. Es una desviacion del plan de 202a y se anota en el Resultado.
- Forma del lint — arquitectura: campo `repos_checkout` en `Perfil` + funcion en `lint_revision` / testing: da igual la forma si cada error tiene su mutacion, pero nada de «no contiene plugin» — gana arquitectura con la condicion de testing: 5 errores distintos, 5 mutaciones.
- Comprobar llamadores — arquitectura: no hace falta lint del llamador, GitHub rechaza la entrada no declarada / riesgos: eso esta sin verificar / testing: probar que cada `with:` del llamador de docs/ci existe en `inputs` — gana testing para el llamador de la guia (esta en el repo, barato) y arquitectura para los externos (E2E, Topoplanet: se miran a mano, riesgos).
- Evidencia de C2 — riesgos y testing coinciden contra «preparar en verde» solo: asercion sobre `prompts/<i>.md` y `avisos=`; arquitectura se queda en descargar el artefacto — gana riesgos+testing: el respaldo `git -C base show` (yml:449-455) da la misma cabecera sin SKILL.md propia (testing).
- Cabecera «Tu SKILL.md, de la rama base» (prompt.rs:92) inexacta — arquitectura: no tocarla, MENOR para otra tarea / ni riesgos ni testing piden cambiarla — gana arquitectura; cruza al crate tc2.
- Consulta en el E2E — testing: aceptar una consulta (un `.rs`, una revisora) en vez de cancelar entre jobs (carrera) / riesgos no propone cancelar — sin choque real; vale con la decision vigente (cuota OAuth de suscripcion, no API de pago; el agente no toca el token).

## Riesgos aceptados y que los contiene
- Prompt compuesto sin SKILL.md con `preparar` en verde (respaldo `2>/dev/null`; `tc2-sha` anterior a 202a) — riesgos — el E2E no pasa `tc2-sha`; asercion de un fragmento de «Que se revisa» frente a `git show <sha>:plugin/skills/...` (testing).
- Llamador externo con `plugin-*` se queda sin revision al subir el SHA — riesgos — grep de `plugin-` en el llamador del E2E y de Topoplanet antes de tocar `main`; linea en docs/ci.
- Ids no revisoras `taskcode-plugin:` (task-workflow, brainstorm-*) dejan de estar instaladas en CI y salen `avisos=no-instalado` — riesgos — leer `resumen.txt` entero; choca con la asercion de testing «`avisos=` sin `no-instalado`» si se materializa.
- SHA no subido: «workflow not found» sin check — riesgos — push y `gh api` del commit antes de cambiar el llamador.
- Mensaje del filtro de dueno (yml:159, 182) recomienda `tc2-sha`, que cambia tambien las skills — riesgos — el mensaje lo avisa.
- PR abiertos en el E2E pisados al cambiar `main` — riesgos — comprobar PR abiertos y anotar el SHA fijado; reversible al `@a606ecf1` (riesgos).
- Sin cubrir: el respaldo `git -C base show`, la calidad del texto de las skills y llamadores de terceros (testing) — fuera de esta tarea, se anota en el Resultado.
- Suposicion no verificada: los llamadores del E2E/Topoplanet pasan (arquitectura) o no pasan (riesgos) `plugin-*` — mirarlos antes del paso 4.
- Suposicion no verificada: GitHub rechaza un `with:` no declarado; `tc2 revisoras` en CI no evalua S02-S07 (riesgos); `skill` de `detalle.json` absoluta bajo `tc2-src/plugin` (arquitectura, riesgos) — se ve en el artefacto del run.
- Suposicion no verificada: `lint_con` puede leer `repository` literal; el job de yml:614 no usa `plugin` (arquitectura); develop con 202a y las LICENSE propias ya en GitHub, visibilidad del repo (riesgos) — leer workflows.rs y `gh repo view`.

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):
- C1: 5 mutaciones en `cada_mutacion_del_revisor_da_su_error`, cada una con su error (entrada `plugin-repo`; checkout `repository: ${{ inputs.plugin-repo }}`; `repository: charliebk/TaskCode`; `PLUGIN` fuera de `tc2-src/plugin`; prefijo distinto de `taskcodetwo`) — yml real — rojo si la regla devuelve `Ok(())` siempre — testing. Cuenta como un test ampliado.
- C1: `el_workflow_del_revisor_pasa_el_lint` asevera ademas que ninguna clave de `inputs` empieza por `plugin-` — yml real — rojo al reintroducir `plugin-repo` — testing.
- C1: cada clave `with:` del llamador de docs/ci existe en `inputs` (si no hay ya prueba) — docs real — rojo si la guia vuelve a pasar `plugin-*` — testing.
- C2: PR con un `.rs` en el E2E; `resumen.txt` con `taskcodetwo:rust-wasm-reviewer`, sin `taskcode-plugin:` ni `no-instalado`; `.revisoras[].skill` bajo `tc2-src/plugin/skills`; cada `prompts/<i>.md` con la cabecera y un fragmento de «Que se revisa» igual al de `git show` — run real y artefacto — rojo si compone sin SKILL.md — testing, riesgos.
- C2: contraejemplo, el run viejo 49556387219 falla las mismas aserciones (si conserva artefacto) — testing.

## Lo que necesita decision de una persona
- (1) Prefijo: literal `taskcodetwo` comprobado por el lint (recomendada: barato, sin dependencia nueva de xtask hacia tc2) o atarlo a `huella::NOMBRE` como pide riesgos (dependencia de xtask al crate) — elegir dependencia entre crates no es de este rol.
- (2) E2E con una consulta real (un `.rs`, una revisora) con cuota OAuth de suscripcion — recomendada (testing); la alternativa de cancelar entre jobs es una carrera — confirma el uso de cuota, sin gasto extra.
- (3) Si el E2E sale con `avisos=no-instalado` por ids no revisoras `taskcode-plugin:` (riesgos): aceptar el aviso y anotarlo o abrir tarea aparte — recomendada: tarea aparte, MENOR; esta tarea solo arregla las revisoras.
- Ya decidido en TASK-202a (no se pregunta): troceo a/b, LICENSE propio, adaptar solo referencias y `description`, duplicadas en tarea aparte, regla «ronda completa» en docs/ci. Y la aprobacion del plan entero con `taskctl approve`: no se implementa nada sin ella.

## Decidido por la persona (2026-12-15)

1. Aprobar entera aunque pase de 60 min: ya es una parte de TASK-202 y el workflow sin su E2E quedaria sin probar.
2. E2E con una consulta real (un `.rs`, una revisora) con la cuota OAuth de la suscripcion, no API de pago.
3. Prefijo: literal `taskcodetwo` comprobado por el lint (opcion recomendada, modo automatico).
4. Si el E2E da `avisos=no-instalado` por skills no revisoras: tarea aparte MENOR (opcion recomendada, modo automatico).
