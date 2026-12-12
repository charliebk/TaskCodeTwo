# Brainstorm — TASK-066, rol testing (ronda 1)

- Rol: `brainstorm-testing`
- Agente: a197cba61ed291841

## Comprobabilidad del enfoque
Se puede demostrar desde fuera: binario `tc2` real con tres clones contra un remoto bare local (`comun::remoto::Fixture`, `clon_github`, `identificar(dir, id, login)`) y comprobación de lo publicado (`f.publicado(&bare, ...)`) y de `status`/`roadmap --json`. La plataforma real solo hace falta para «merge solo con puertas». En la plataforma no hay tres personas humanas reales.

## Pruebas que hacen falta
- Tres altas a la vez (`Barrier::new(3)`), dos con el mismo título: tres IDs y tres ramas distintas en el bare, y aviso de duplicado — bare local — mutación: que `alta::siguiente_id` no tenga en cuenta `ocupados` del remoto, o que no se reintente el push rechazado en `git/remoto.rs::push`.
- Tres `start` de la misma tarea a la vez: exactamente un `ok` y dos `rechazada motivo=tomada asignado=<ganador>`; `asignado_a: {id, login}` del ganador en el bare; solo él tiene rama y worktree — mutación: publicar sin lease → dos `ok`. Solo vale si se pone roja con 3 y no lo detecta ya `toma::c1_dos_clones_a_la_vez_solo_uno_la_toma`; si no, sobra (4D).
- Escenario encadenado (núcleo de F9-4): ana toma T1 y publica una rama que toca `src/x`; beto toma T2, que toca `src/x` → aviso con `ana`, `T1` y el fichero; ana abandona, se reasigna a carla y carla sigue en la misma rama con los commits de ana — mutaciones: `liberar`/`reasignar` borra o recrea la rama; el solape no lee las ramas en curso.
- «Todos ven lo mismo»: tras cada paso, `status --json` y `roadmap` de los tres clones iguales salvo la hora de sincronización, y coinciden con la rama de estado del bare — mutación: que `status` lea la rama de estado local sin traerla (rompe F3-5b).
- Merge solo con puertas dentro del flujo: con T1 y T2 solapadas, `finish` de T2 con check rojo sale `rechazada` sin merge mientras T1 ya está mergeada — doble de `comun/plataforma.rs` — mutación: saltarse la comprobación de checks. Sin repetir `terminar::finish_con_check_rojo_sale_rechazada_sin_merge`.
- Variante `#[ignore]` contra GitHub real con las identidades que hay (token de persona + App 5832411): el «quién» publicado es el login real y el agente figura como agente (`TC2_E2E_REPO`, `TC2_E2E_APP_ID`).

## Lo que se rompe de lo existente
- Nada en expectativas. Si se extrae un ayudante de N clones con barrera desde `toma.rs`, `alta.rs` y `estado_concurrencia.rs`, sus aserciones no cambian.

## No cubierto a propósito
- Tres cuentas humanas reales en GitHub/GitLab (no existen; sin gasto extra).
- Intercalados exhaustivos de la concurrencia.
- Aviso de «sin actividad en N días» con reloj real: ya en `liberar::c5_c6_c10_tarea_de_otra_persona_por_actividad` y `tablero::c9_c10_inactivas_y_ya_no_tuyas`.

## Coste de mantenimiento
El escenario encadenado es frágil: si falla el paso 2 no se sabe nada de los siguientes. Asertar por clave con `valor()`, normalizar solo la hora. Con tres clones y procesos reales, varios segundos por caso (solo `alta` 12-15 s según TASK-019).

## Desacuerdos previstos
- Arquitectura: reutilizar `comun::remoto::Fixture`; nada de arnés nuevo.
- Riesgos: plataforma real solo para identidad y puertas, con `#[ignore]`.
- Dominio: igualdad salvo la hora de sincronización.

## Suposiciones no verificadas
- Que `clon_github` admite un tercer clon sin colisiones de rutas ni de cachés.
- Que `tc2` expone `reasignar` como orden (mirar `liberar::c3_reasignar_y_el_nuevo_sigue_en_la_rama`).
- Que el aviso de solape exige rama publicada (`solape::c6_en_curso_sin_rama_publicada_no_avisa`).
- Cuánto tarda hoy la suite completa.
- Qué asevera `tablero::dos_clones_dan_lo_mismo`.
