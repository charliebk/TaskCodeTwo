# Plan — TASK-196b: token, secreto y lote E2E real (parte b de TASK-196)

(Lo consolida el agente unificador a partir de 3 roles de brainstorm
lanzados en paralelo: arquitectura, riesgos, testing. 3 roles porque la
complejidad declarada es alta y la heuristica dice simple; se lanza el mayor.
La estimacion de abajo da la razon a la declarada. Los desacuerdos se senalan,
no se promedian. Marcado [orquestador]: hechos comprobados el 2026-12-15 por quien lanza.)

## Enfoque propuesto

Duracion estimada: 185 min
(de la rama abierta al cierre con merge; senales: 1-2 ficheros de codigo en TC2 (tests/lote.rs y, si D1, tests/plataforma_e2e.rs), 2 llamadores y config en el repo E2E, 2 criterios con esperas de CI real)
- C1 ya cumplido salvo dejar la evidencia [orquestador]: el entorno `revisor` solo tiene CLAUDE_CODE_OAUTH_TOKEN, TC2_APP_REVISOR_ID y TC2_APP_REVISOR_CLAVE; el repo no tiene secretos de repo ni de organizacion.
- Orden [arquitectura, con el humo que tambien pide riesgos]: (a) doble de lote.rs filtrando origen + mutaciones 342/277 [testing]; (b) llamadores `verificacion` y `revision-ia` en `main` del E2E fijados al SHA de develop con 196a, config `revisor_id: 5846307` y 2 tareas de carril sin plan en `develop` del E2E; (c) humo con 1 PR y 1 revisora; (d) lote de 2 tareas hasta `lote/<n>` y evidencia.
- Implementacion de las tareas del lote: commit determinista sin modelo; la unica cuota es `claude -p` en el runner (2 tareas x revisoras) [arquitectura].
- Un failure legitimo se documenta y no se relanza; el agente nunca toca el token OAuth [orquestador, riesgos].

## Reutilizacion (Regla 4D)
- `Arnes`, `Limpieza`, `agente_app` — crates/tc2/tests/plataforma_e2e.rs:83/179/224 — arnes de la prueba E2E (si D1) [arquitectura; existencia comprobada por el unificador].
- `arnes_e2e::sufijo`, `comun::hasta_no_agotada` — tests/arnes_e2e/mod.rs:67, tests/comun/mod.rs:498 — nombres unicos y reintento ante cuota de GitHub [arquitectura].
- Llamador documentado — docs/ci/revision-ia.md:132-156 — se copia tal cual, con `checks: read` y `secrets: inherit` [arquitectura, riesgos].
- Nuevo: filtro de origen en el doble `leer_revision` de tests/lote.rs:126, con el contrato de github.rs:934 [testing]. Hueco 4D: el mismo doble ciego esta en tests/auto.rs:72 (testing lo deja como MENOR) y ningun rol miro si el doble compartido de tests/comun/plataforma.rs vale; arquitectura propone ademas copiar la forma del `Bucle` de lote.rs a la prueba E2E sin nombrar que eso duplica: el revisor lo mira como Duplicacion.

## Desacuerdos entre roles, y como se resuelven
- Prueba `#[ignore]` del lote real vs evidencia unica — arquitectura: `lote_real_contra_github` en plataforma_e2e.rs, porque TASK-091 (091-2) pide la misma pieza / testing: una ejecucion con evidencia, un `#[ignore]` gasta cuota cada vez — recomendacion: arquitectura, porque el lote necesita un conductor que obedezca `etapa`/`accion` de todos modos, y el revisor par tiene que reproducirlo; `#[ignore]` no corre en CI y la regla "no relanzar" contiene la cuota. No es claro: la necesidad de 091 es afirmacion de arquitectura sin verificar -> D1.
- Mutacion de la linea 342 (revision/mod.rs) — testing: arreglar el doble de lote.rs, sin test nuevo (duplicaria revision.rs:391/579) / riesgos: cerrar el hueco o dejarlo como hallazgo / arquitectura: no lo trata — gana testing: es el cambio minimo que convierte el doble en el contrato real; si la mutacion no pone rojo, se anota como hallazgo (lo que riesgos admite).
- Llamadores en `main` del E2E al cerrar — arquitectura: se quedan para TASK-091, aunque TASK-049 los retiro / riesgos y testing: no fijan postura (arquitectura la preveia de riesgos, que no la escribio) — sin oposicion escrita, pero revierte una decision de TASK-049 -> D2.
- Relanzar hasta verde — arquitectura: no lo descarta (paso 3 humo, paso 4 lote) / riesgos: no relanzar, failure legitimo se documenta, recoger todos los check-runs del SHA — gana riesgos: es restriccion de Carlos [orquestador].
- Prueba de "sin gasto" — testing: ausencia de la clave + `ok tokens=` por revisora; `total_cost_usd` no prueba nada / riesgos: ademas listar tres niveles y prueba positiva del origen de la autenticacion en la salida del CLI, y que el uso extra de pago este desactivado — gana riesgos en lo barato (origen de auth leido del log del run); los niveles ya estan [orquestador]; el uso extra solo lo ve la persona -> D3.
- Token de GitHub de la persona para subir los workflows — arquitectura: `TC2_E2E_TOKEN=$(gh auth token)` solo para preparar, porque la App 5832411 probablemente no tiene `workflows` / riesgos: "solo la persona manipula el token" (lo dice del OAuth) — no chocan si la regla se lee solo para el OAuth; si Carlos la extiende al token de gh, la subida la hace el -> D3.

## Riesgos aceptados y que los contiene
- Token OAuth publicado en el check-run publico si `--tools ""` no desarma el CLI real 2.1.346 (196a solo lo probo con un falso); el base64 de `consultar` esquiva el enmascarado — riesgos — en el humo, leer init/`tools` y `permission_denials` del CLI antes del lote; la comparacion del texto con `$CLAUDE_CODE_OAUTH_TOKEN` que pide riesgos choca con "el agente nunca toca el token" -> D3.
- El lote agota la cuota de la sesion de trabajo (2 PR x revisoras Opus `--effort high`) — riesgos — sin otras sesiones abiertas, contar llamadas antes, 429 es resultado valido y se documenta.
- Check de la App equivocada y el lote integra igual (origen sin test en 342 y 277) — riesgos — evidencia por `app.id` desde `gh api`, no desde el log; doble de lote.rs + mutaciones [testing].
- 401 con el token nuevo — riesgos — humo de 1 PR y 1 revisora antes del lote; el token se genero tras la revocacion [orquestador].
- `timeout-minutes: 60` frente a 6 revisoras x 900 s — riesgos — con 2 revisoras no aplica; se anota como limite no verificado.
- Check-runs, cuota consumida y exposicion del token no tienen vuelta atras — riesgos — tareas triviales elegidas antes; ningun retoque del diff para que apruebe.
- Suposicion no verificada: `revision-ia.yml` funciona con `base=lote/<n>` y el llamador `verificacion` admite `lote/**` — arquitectura — lo demuestra o tumba el propio lote.
- Suposicion no verificada: hay un carril sin plan admitido en lote con la config por defecto — arquitectura — mirar `carril::politica` antes de crear las tareas.
- Suposicion no verificada: con el doble filtrando, la mutacion 342 pone rojo lote.rs y la 277 pone rojo terminar.rs:241 — testing — ejecutar ambas y anotar el resultado.
- Suposicion no verificada: `check_name=` filtra en `/commits/<sha>/check-runs`, `referenced_workflows` aparece y el resumen lleva estado por revisora — testing — lo confirma la primera lectura del humo.

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; C2 lleva 4 + 1 porque las mutaciones 342/277 cierran un hueco que 196a dejo abierto):
- C1: `gh api .../environments/revisor/secrets` y `.../actions/secrets` sin ANTHROPIC_API_KEY — repo E2E — que aparezca ese nombre en cualquiera — testing.
- C2: `app=5846307`, `conclusion=success`, `head_sha` por PR en `/commits/<head>/check-runs?check_name=revision-ia` — repo E2E — control negativo: el PR 14 de TASK-049 (neutral) no pasa el filtro — testing.
- C2: `git log --first-parent develop..origin/lote/<n>` da 2 merges con trailer `Tarea:` y segundo padre = `head_sha` revisado — repo E2E — integrar un SHA distinto del revisado — testing.
- C2 sin API: `ok tokens=` por revisora, ningun `sin-clave-del-modelo`/`error-cli-*`, origen de auth del CLI = suscripcion, `referenced_workflows[].sha` desciende de 196a — runs del E2E — llamador fijado a un SHA sin 196a — testing, riesgos.
- C2 humo: el CLI real arranca sin herramientas (init `tools` vacio) — run del humo — quitar `--tools ""` — riesgos.
- Doble de lote.rs:126 filtra `origen` como github.rs:934 — cargo test lote — `let origen = Some(5_832_411)` en revision/mod.rs:342; y `p.revisor_id` -> `Some(5_832_411)` en terminar/mod.rs:277 contra terminar.rs:241 — testing.
- (Si D1) `lote_real_contra_github` `#[ignore]` ejecutado una sola vez — repo E2E real — su resultado es la evidencia de C2 — arquitectura.

## Lo que necesita decision de una persona
- D1: prueba `#[ignore]` reutilizable (arquitectura, recomendada) o evidencia unica con guion manual (testing); confirmar si TASK-091 la necesita de verdad — cambia la parte d entre ~60 y ~40 min.
- D2: dejar los llamadores en `main` del E2E tras el cierre (arquitectura) o retirarlos como hizo TASK-049 — es base de TASK-091 y deshace una decision anterior.
- D3: (i) como se comprueba que el texto publicado no contiene el token sin que el agente lo toque (riesgos lo pide, la restriccion lo impide); (ii) Carlos confirma que el uso extra de pago de la suscripcion esta desactivado; (iii) si el agente puede usar `gh auth token` de la persona para subir los workflows.
- Aprobacion del plan entero y del troceo con `taskctl approve`: este plan no vale ni se implementa sin ella.

## Troceo

### Parte a: doble de lote.rs filtrando el origen
Duracion estimada: 35 min
Cierra el hueco de 196a en el origen del check [testing, riesgos]: el doble de tests/lote.rs:126 responde como GitHub cuando el origen no es el publicado, y se ejecutan las mutaciones 342 y 277.
- [ ] El doble de tests/lote.rs devuelve `Esperando motivo=sin-check` si `origen` no es el publicado, y la suite de lote sigue verde
- [ ] Las mutaciones de revision/mod.rs:342 y terminar/mod.rs:277 ponen rojo algun test (o se anota como hallazgo), con la salida en el Resultado

### Parte b: repo E2E preparado
Duracion estimada: 45 min
Llamadores `verificacion` y `revision-ia` en `main` del E2E fijados al SHA de develop con 196a, config con `revisor_id: 5846307` y 2 tareas triviales de carril sin plan en `develop` [arquitectura].
- [ ] `main` del E2E tiene los dos llamadores con el SHA de develop que contiene 196a
- [ ] `develop` del E2E tiene la config con `revisor_id: 5846307` y 2 tareas que `tc2 lote` admite sin `approve`
- [ ] La evidencia de C1 (`gh api .../environments/revisor/secrets` y `.../actions/secrets`) esta en el Resultado

### Parte c: humo con 1 PR y 1 revisora
Duracion estimada: 45 min
Una sola consulta real antes del lote para ver el 401, la ausencia de herramientas y el `app.id` del check [riesgos, arquitectura]; no se relanza si falla.
- [ ] Un PR contra `develop` del E2E tiene un check `revision-ia` de la App 5846307 (o el failure documentado)
- [ ] La salida del CLI real muestra que no hay herramientas y que la autenticacion es la suscripcion

### Parte d: lote real hasta lote/<n> y evidencia
Duracion estimada: 60 min
`tc2 lote` con 2 tareas integra en `lote/<n>` con la App del agente, sin token de persona en la sesion [arquitectura]; segun D1, desde `lote_real_contra_github` o desde un guion.
- [ ] `lote/<n>` tiene 2 merges con trailer `Tarea:` cuyo segundo padre es el `head_sha` revisado
- [ ] 2 check-runs `revision-ia` success de la App 5846307, con ids de runs, `app.id` y resumen en el Resultado
- [ ] Lote, PR y ramas de prueba limpiados segun D2

## Decidido por la persona (2026-12-15)

1. Aprobar entera (185 min, las 4 partes en orden), sin trocear: es una cadena en la que cada parte depende de la anterior y `taskctl` no trocea una parte.
2. D1: prueba `#[ignore]` reutilizable en `plataforma_e2e.rs` (sirve a TASK-091).
3. D2 y D3 (iii): los llamadores se suben a `main` del E2E con el `gh` de la persona, solo para preparar, y se quedan tras el cierre para TASK-091.
4. D3 (ii): la persona confirma que el uso extra de pago de la suscripcion esta desactivado.
5. D3 (i), resuelta por quien orquesta: el agente no compara con el valor del token; la contencion es la evidencia de la salida del CLI real (herramientas vacias en init y sin `permission_denials` de uso) y que el texto publicado no contiene el prefijo `sk-ant-`.
