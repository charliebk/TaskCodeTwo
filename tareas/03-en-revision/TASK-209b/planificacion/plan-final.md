# Plan — TASK-209b: auto sin parada (parte b de TASK-209)

(Lo consolida el agente unificador a partir de 3 roles de brainstorm
lanzados en paralelo: arquitectura, riesgos, testing.
Los desacuerdos entre roles se senalan, no se promedian.)

## Enfoque propuesto

Duracion estimada: 125 min (de la rama abierta al cierre con merge; senales: ~7 ficheros de codigo (`revision/guardar.rs`, `revision/mod.rs`, `auto/fase.rs`, `auto/mod.rs`, `lote/*`, `tests/auto.rs`, `tests/revision.rs`) mas skill y `docs/referencia{,.en}.md`, 3 capas (revision, auto, lote), 1 criterio compuesto; arquitectura estimo 110 sin el rechazo del lote)
Orden (arquitectura): 1) lector del informe por sha en `guardar.rs` y constructor de `Guardado` compartido con `guardar()`; 2) `review` en `Local` sin `--informe` lee `revision-ia-<sha12 del head>.json` y emite `hallazgos=`, `informe=`, `ronda=`, `sha=`; 3) `Delegado::Local` y su brazo en `Ctx::delegar`;
4) brazos de `tras_review`: `("local", None)` -> `Delegar(Local)`, `local` con hallazgos como `ok`/`fallo`, `("sin-revisor", _) => Detener` intacto; `sin_revisor_para` -> `sin_revisor_para_en_ci` sin tocar su asercion;
5) `lote` rechaza `modo_revision: local` con motivo propio (desacuerdo 3); 6) skill `auto` (vineta `delegar=local`) y valores de `delegar=` en `docs/referencia{,.en}.md`.

## Reutilizacion (Regla 4D)

- `guardar::ruta()` — `revision/guardar.rs:79` — ruta exacta `TASK-NNN/revision/revision-ia-<sha12>.json` para el lector por sha (arquitectura).
- `Guardado` y `guardar()` — `revision/mod.rs:584`, `641-665` — un solo constructor desde `InformeTarea` para escribir y leer (arquitectura); el lector de modo de 209a para el rechazo del lote, sin segundo lector de config (riesgos: «modo leido por dos sitios»).
- `tabla_tras_review` (`auto/mod.rs:532`), `Bucle::correr` y `CONFIG_SIN_REVISOR` (`tests/auto.rs`), `veredicto_local` (`tests/revision.rs:761`, usado en 805 y 908; moverlo a `tests/comun` si `auto.rs` lo usa) — testing.
- Nuevo: lector JSON por sha del head — hueco 4D: ningun rol nombro los otros lectores de `revision-ia-*` (`informes_de_ultima_ronda` en `ciclo/operacion.rs:329`, que lee `.md` por ronda; `metricas/fila.rs:141`; `ciclo/operacion.rs:881`); el implementador justifica en la tarea por que ninguno vale o lo reutiliza.

## Desacuerdos entre roles, y como se resuelven

- Donde se lee el informe del head — arquitectura: `review` lo lee y lo pone en su linea, unica fuente de `hallazgos=` / riesgos: `auto` lee la rama de estado y comprueba que el `sha` del informe es el head — gana arquitectura (testing la apoya: «la costura es la linea de `review`») — un solo lector evita la Duplicacion 4D y el «modo leido por dos sitios» que el propio riesgos senala; la exigencia de riesgos se cumple porque el lector va por ruta exacta del sha12 del head: un informe de otro sha (ronda anterior o correccion posterior) no da `hallazgos=` y `auto` vuelve a delegar. Se prueba (test 3).
- Nombre de la variante — arquitectura: `Delegado::Revision`, `delegar=revision` / testing: `Delegado::Local`, `delegar=local` — gana `Local` — lo dice el objetivo literal de la tarea.
- Lote en local — riesgos: `tras_auto` (`lote/paso.rs:145-157`) traduce `merge-pr hallazgos=verde` a `Integrar` y mergea sin la persona; hay que cerrarlo explicito / arquitectura: supone que el lote deja pasar el `delegar=` nuevo / testing: fuera de la 209b, sin prueba — gana riesgos con la salida minima «el lote rechaza `modo_revision: local` con motivo claro (p. ej. `lote-sin-modo-local`) antes de lanzar `auto`» — Carlos decidio en 209a «lote fuera» y «en local mergea la persona»: dejarlo pasar viola la segunda; cambiar la linea `merge-pr` de `auto` en local altera un contrato que consumen skill y lote. El rechazo no mete el lote en el alcance; darle soporte local si lo cambiaria (decision de Carlos).
- Quien revisa lo delegado — arquitectura: la autorrevision del mismo agente se acepta, el control en `Local` es el merge de la persona / riesgos: un agente revisor distinto del implementador, y la skill lo dice — gana riesgos — el `CLAUDE.md` del proyecto exige revision por agente independiente; cuesta una frase en la vineta y su asercion. No es comprobable por codigo: queda como texto de skill (riesgo aceptado abajo).
- Brazos de `tras_review` — testing: clasificador unico de «informe leido» para no triplicar literales / arquitectura: anadir `local` a los brazos `"ok" | "fallo"` — gana arquitectura — es un valor mas en el or-pattern existente y la tabla lo cubre; un clasificador es pieza nueva para un caso.
- Nombre del test renombrado — arquitectura: `sin_revisor_para_en_ci` / testing: `sin_revisor_en_ci_para` — gana arquitectura, sin consecuencia; la asercion no cambia (los tres roles coinciden).

## Riesgos aceptados y que los contiene

- Informe local viejo leido como verde del head actual -> merge de un commit sin revisar (punto sin retorno) — riesgos — lector por sha12 exacto del head; test 3.
- `tc2 lote` integra en local sin la persona — riesgos — rechazo de `modo_revision: local` en el lote; test 6.
- Bucle infinito de delegacion `("local", None)` — riesgos y testing — `review` emite `hallazgos=` si el head ya tiene informe; test 1 (agota las 20 iteraciones si falla).
- `local` como comodin a verde, o `None`/`sin-leer` como verde — riesgos — brazos explicitos; cualquier otro caso para con `hallazgos-sin-leer`; tests 2 y 4.
- La ronda cae a 0 por `unwrap_or(0)` (`auto/mod.rs:357`) y el tope no salta — riesgos — `ronda=` sale del informe guardado (arquitectura); si no se lee, se para (riesgos).
- Consumidores de `delegar=` que no conocen `local` — riesgos y testing — buscar todos: skill `auto`, `panic!("delegar desconocido")` de `tests/auto.rs:242` (gana brazo) y `tests/lote.rs:379` (se conserva), `docs/referencia{,.en}.md`; la vineta dice «nunca merges».
- La exigencia de revisor distinto es solo texto de skill — riesgos (aceptado aqui) — lo contiene el merge por la persona en local (decision de 209a).
- Suposicion no verificada: `review` sin `--informe` toma el head con `git::commit_de(refs/heads/<rama>)` y casa con el `sha12` guardado; `roles.revision` trae `agentes`/`modelo` tras `review` — arquitectura — mirar `revision/mod.rs:355`, `guardar.rs:50`, `tarea/modelo.rs:397`.
- Suposicion no verificada: `veredicto_local` sirve para un verde (`respuesta-menor.md`) e `informe_de` no exige ficheros del diff — testing; tras un merge a mano `auto` en `en-revision` no reabre el PR — riesgos (`fase.rs:94-101`).
- Suposicion no verificada: `delegar=` no esta enumerado en un esquema o test de contrato; la ronda de `ronda_de_titulo` casa con la de `tras_review` (MENOR de 209a, va a 209c) — arquitectura.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; se pasa a 7 porque el unico criterio es compuesto —no parar en `Local`, renombrado, invariante— y riesgos trae dos puntos sin retorno que necesitan su prueba):
- Bucle E2E en `local` de `planificada` a `merge-pr` (`implementacion`, `local` rojo, `correccion`, `local` verde, `merge-pr`, sin `sin-revisor`) — `Bucle::correr`, git real, plataforma doble, `veredicto_local` — quitar el brazo `"local"` o delegar con el head ya revisado — testing.
- `sin_revisor_para_en_ci` con `CONFIG_SIN_REVISOR` sigue en `detener motivo=sin-revisor` — `tests/auto.rs:383` — `("local", _)` comodin o `sin-revisor` tratado como `local` — testing y riesgos.
- Commit nuevo tras `review --informe`: `review` no da `hallazgos=` y `auto` delega `local`, nunca `merge-pr` — git real — leer el ultimo informe guardado en vez del del sha del head — riesgos.
- Filas nuevas de `tabla_tras_review` (`("local", None)` -> `Delegar(Local)`; `local` verde/rojo/tope/incompleta/raro como `ok`/`fallo`) y `Delegado::Local` con `nombre()=="local"`, `fase()==Review` en `paso_por_estado` — unitario — `("local", None)` -> ok — testing.
- Repetir `auto` en `merge-pr` con informe local verde no delega `local` — como `tests/auto.rs:328` — no reconocer el head revisado — testing.
- `tc2 lote` con `modo_revision: local` se rechaza con su motivo y no llega a `Integrar` — `tests/lote.rs` — quitar el rechazo — riesgos.
- Vineta `delegar=local` de la skill nombra `tc2 hallazgos veredicto`, `tc2 review --informe`, revisor distinto y «nunca merges», sin `implementacion`/`correccion` — texto de `plugin/skills/auto/SKILL.md` (test de `auto/mod.rs:431`) — borrar cualquiera de esas frases — testing y riesgos.
Cambio legitimo de expectativa: `tests/revision.rs:887-892` pasa a incluir `hallazgos=`; se justifica en la propia prueba (testing).

## Lo que necesita decision de una persona

- Lote en local: aprobar el rechazo (recomendado) o, si Carlos quiere que el lote sirva en local, eso cambia el alcance decidido en 209a y va a otra parte o tarea — solo Carlos fija el alcance.
- Duracion de 125 min sin trocear (ver `## Troceo`) — el troceo lo acepta una persona.
- Aprobacion del plan entero con `taskctl approve`; nada se implementa antes.

## Troceo

No se trocea mas: las piezas van encadenadas (lector -> linea de `review` -> `tras_review`) y partirlas deja `auto` delegando en bucle o un cambio de `review` sin consumidor en `develop`; precedente: Carlos aprobo 209a con 140 min el 2026-12-16. Si se partiera, el corte posible es «rechazo del lote + skill/docs» aparte (~25 min).

## Decidido por la persona

- Carlos (2026-12-17): `tc2 lote` rechaza `modo_revision: local` con un motivo propio y su test; el lote sigue fuera del alcance.
- Carlos (2026-12-17): se aprueba entera, sin trocear. Motivo para no trocear: piezas encadenadas; precedente TASK-209a (140 min).

