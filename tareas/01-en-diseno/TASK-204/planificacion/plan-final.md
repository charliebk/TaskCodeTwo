# Plan — TASK-204: E2E de la revision IA con las revisoras de TaskCodeTwo (criterio 2 de TASK-202b)

(Lo consolida el agente unificador a partir de 2 roles de brainstorm
lanzados en paralelo: arquitectura, riesgos. Los dos se lanzaron sobre la
premisa de TaskCodeTwo privado, ya descartada; de sus salidas solo entra lo
que sigue valiendo para el E2E. Los desacuerdos se senalan, no se promedian.)

## Enfoque propuesto

Duracion estimada: 60 min (de la rama abierta al cierre con merge; senales: 0 ficheros de codigo de producto, 2 ficheros YAML del repo E2E, 1 run real con espera de CI, 2 criterios)
1. TaskCodeTwo: comprobar `visibility` PUBLIC y sin rulesets ni proteccion de ramas (`gh api`); subir develop con TASK-202a/b (autorizado por Carlos); fijar el SHA con `gh api repos/charliebk/TaskCodeTwo/commits/develop`.
2. Repo E2E (charliebk/taskcodetwo-e2e-github): en `main`, `revision-ia.yml` llamador al SHA nuevo y sin entradas `plugin-*`; en su develop, `verificacion.yml` al mismo SHA.
3. PR con un `.rs` (o el #32, ver decision) -> run real; `gh run download` de `revision-ia-prompts`; aserciones del criterio 2 contra `git show <sha>:plugin/skills/...`; check `revision-ia` publicado.
4. Citar run, SHA y aserciones en el `## Resultado`. Sin codigo de producto: un fallo por codigo se anota y se decide, no se arregla aqui.

## Reutilizacion (Regla 4D)

- Artefacto `revision-ia-prompts` — `.github/workflows/revision-ia.yml` l.448 (lo sube `preparar`), l.500 y l.628 (lo leen los otros jobs) — es lo que se descarga y se asierta; no se crea otro.
- `resumen.txt` — `revision-ia.yml` l.379-382 (`revisoras=...`) — fuente de la asercion `taskcodetwo:rust-wasm-reviewer`, sin `taskcode-plugin:` ni `no-instalado`.
- PR #32, rama `fix/task-900-humo-196b` del repo E2E — PR con `.rs` ya abierto, candidato a reutilizar (decision abajo).
- Nuevo: nada. Ninguna pieza de codigo ni script nuevo; las aserciones son comandos citados en el Resultado.

## Desacuerdos entre roles, y como se resuelven

- Credencial para `tc2-src` — arquitectura: PAT fine-grained `TC2_LECTURA` en el `with.token` de los checkouts, campo nuevo en `Perfil` del lint (xtask/src/workflows.rs) y adenda a F1-8 / riesgos: «Credencial para `tc2-src`: innecesaria con el repo publico» — gana riesgos — el `tarea.md` reformulado (TaskCodeTwo publico) elimina la credencial; todo el diseno de lint, adenda y PAT de arquitectura cae.
- Asercion del run — arquitectura: criterio «preparar en verde» y asercion del artefacto / riesgos: exigir ademas el check `revision-ia` publicado, porque `validar` (yml:589-594) tambien saca TaskCodeTwo y `publicar` puede salir verde sin check (yml:728-730) — gana riesgos — «preparar en verde» solo es la mitad; sin check publicado el verde es disfraz.
- `carril.yml` (l.104, saca TaskCodeTwo) — arquitectura: entra aqui o en tarea hermana / riesgos: solo lo cita como otro sitio que lee TaskCodeTwo — ninguno lo exige en el E2E; con repo publico no se rompe: fuera de alcance, sin asercion.
- PAT frente a App 5846307 (arquitectura) y App nunca en job «ejecuta» (riesgos) — coinciden y queda sin objeto sin credencial.
- Alarma parcial: ninguno de los dos roles trabajo sobre el enunciado vigente; sus acuerdos y desacuerdos son sobre un diseno descartado, no sobre los pasos del E2E.

## Riesgos aceptados y que los contiene

- `publicar` en verde sin check publicado — riesgos — asercion explicita del check `revision-ia` en el PR (`gh api .../check-runs`).
- Lo que fue publico sigue fuera; volver a publico expone las revisoras — riesgos — aceptado por Carlos: LICENSE propietaria (Source Available).
- Entorno `revisor` y sus secretos se pierden en repos privados con GitHub Free — riesgos (403 «Upgrade to GitHub Pro», comprobado por el orquestador) — comprobar con `gh api` que el repo E2E tambien es publico antes del run.
- Consulta real al modelo — enunciado de la peticion — cuota OAuth de la suscripcion, aceptada por Carlos; no es API de pago.
- Sin cubrir: pasos del E2E (push de develop, SHA, llamador `main` sin `plugin-*`, `verificacion.yml`, PR, `gh run download`) — ningun rol los cubrio — los ordena este plan desde la peticion, sin respaldo de rol.
- Sin cubrir: criterio 1 «sin rulesets ni proteccion de ramas, como antes del cambio» — ningun rol — `gh api repos/.../rulesets` y `.../branches/develop/protection` citados en el Resultado.
- Suposicion no verificada: los minutos de Actions en repos publicos no consumen cuota — riesgos — no bloquea; mirar facturacion si el run se repite.
- Suposicion no verificada: Topoplanet es privado y sin entorno `revisor` — riesgos — fuera de esta tarea; anotar en el Resultado.
- Suposicion no verificada: releases e instaladores anonimos rotos en privado (release.yml l.505, l.559) — arquitectura — con repo publico deja de aplicar; no se mira.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo). No hay tests de codigo: son aserciones del run real, citadas en el Resultado.
- C1: `visibility` PUBLIC y develop de GitHub == SHA local con TASK-202a/b — contra `gh api` — rojo si develop no se sube o el SHA no coincide — peticion (sin rol).
- C2: `preparar` verde y `resumen.txt` con `taskcodetwo:rust-wasm-reviewer`, sin `taskcode-plugin:` ni `no-instalado` — artefacto `revision-ia-prompts` — rojo si el llamador sigue en el SHA viejo o conserva `plugin-*` — arquitectura (asercion del artefacto).
- C2: `detalle.json` con `skill` bajo `tc2-src/plugin/skills` y cada `prompts/<i>.md` con un fragmento de «Que se revisa» igual al de `git show <sha>:plugin/skills/...` — artefacto frente a git — rojo si `preparar` lee las revisoras del plugin instalado — arquitectura.
- C2: check `revision-ia` publicado en el PR — `gh api .../check-runs` — rojo si `publicar` sale verde sin check — riesgos.

## Lo que necesita decision de una persona

- PR del run: reutilizar el #32 (`fix/task-900-humo-196b`) o abrir uno nuevo con un `.rs` — recomendado: reutilizar el #32 con un commit nuevo que toque un `.rs`; la TASK-196b lo necesita igual y evita otro PR que limpiar; el riesgo es mezclar evidencias de las dos tareas, que se contiene citando el run por id.
- Aprobacion del plan entero con `taskctl approve`: este plan no vale ni se empieza sin ella.

## Decidido (modo automatico, opcion recomendada, 2026-12-15)

- PR #32 (rama `fix/task-900-humo-196b`) con un commit nuevo que toque un `.rs`; el run se cita por su id.
