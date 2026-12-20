# Plan — TASK-230: doctor parte c: atajo de las guias y test de revisado_en_ci (troceo de TASK-210)

(Lo consolida el unificador a partir de 2 roles: arquitectura, riesgos; los desacuerdos se señalan, no se promedian.)

## Enfoque propuesto

Duracion estimada: 25 min (de la rama abierta al cierre con merge; señales: 0 ficheros de producción, 2 guías alargadas en una línea, 2 ficheros de test (`tests/referencia.rs`, `tests/terminar.rs`), 2 criterios)

1. **Criterio 1, guías** (arquitectura): en `docs/guia.md:93` y `docs/guia.en.md:93` se alarga la línea del Atajo con una cláusula. En es: «…y para solo en las dos puertas; con `modo_revision: local` para también en el merge, que haces tú». En en, lo mismo. Sin líneas nuevas: las dos guías tienen 100 líneas y `TOPE = 100` (`tests/referencia.rs:150`), según arquitectura y riesgos. El texto sigue a la skill (`plugin/skills/auto/SKILL.md:37-47,55-56`): `/auto` para y la persona mergea; nunca dice que `/auto` mergee o cierre (riesgos).
2. **Test del criterio 1** (arquitectura, con el anclaje que pide riesgos): se extiende `guias_dicen_lo_que_exige_a_la_persona` (`tests/referencia.rs:291`).
   - El tramo empieza en la línea con `` `/auto TASK-001` `` y llega hasta el siguiente `\n#`.
   - Exige `modo_revision: local` y `merge` dentro de ese tramo.
   - No se busca en toda la guía: el paso 5 ya contiene `modo_revision: local` (`guia.md:87`), y sería un falso verde.
3. **Criterio 2, test de `revisado_en_ci`** (arquitectura; precondiciones de riesgos): test nuevo en `tests/terminar.rs` junto a la línea 1242, sin tocar `src/`. Se monta con piezas que ya existen:
   - `en_revision(&f, &g, repo(&f), &FEATURE)` (línea 101): modo `ci` con `revisor_id: 99001` y el informe verde del `HEAD` guardado, de origen `Ci` (`tests/comun/terminar.rs:58-68`, `src/hallazgos/mod.rs:2063`).
   - Asserts de precondición: `estado_en(..) == "en-revision"` y el informe guardado es del `HEAD`.
   - `mergear_a_mano(&f, &bare, "persona")` (línea 513).
   - `finish(&g, &clon, &Nada)`: `Ok`, `rama=RAMA`, sin `pr=`, y la tarea `terminada`.
   - `Nada` (`tests/comun/plataforma.rs:200`) hace `panic!` si `revisado_en_ci` intenta conectar (`src/terminar/mod.rs:457`).
4. Orden: la rama sale de un `develop` con TASK-229 ya integrada (`dependencias: ["TASK-229"]`). Esa parte alarga la línea 97 de las mismas guías y añade un test a `referencia.rs`.

## Reutilizacion (Regla 4D)

- `guias_dicen_lo_que_exige_a_la_persona` (`tests/referencia.rs:291-380`) se extiende con un tramo más, como hizo TASK-209e con `paso5` (líneas 360-367). No se crea otro recorrido de `GUIAS`.
- Ayudantes de `tests/terminar.rs` y `tests/comun/`, sin ninguno nuevo:
  - `en_revision` (línea 101; lo usa `finish_en_verde_mergea_termina_y_repetir_converge`, línea 357);
  - `mergear_a_mano` (línea 513; lo usan las líneas 547, 1247, 1302…);
  - `estado_en` (línea 197);
  - `finish` y `Nada` (usados en las líneas 413, 446, 549…).
- El test nuevo es el gemelo en `ci` de `finish_sin_puertas_cierra_la_rama_mergeada_sin_conectar` (línea 543, modo `local`). Se escribe aparte y no parametrizado: el montaje difiere (`en_revision` frente a `en_revision_local`) y la ruta de producción también (`tras_el_merge`, línea 424, solo entra en `revisado_en_ci` con `Ci`).
- No se crea nada en `src/`.

## Desacuerdos entre roles, y como se resuelven

- Dónde se mide la cláusula de la guía:
  - arquitectura la ancla en `` `/auto TASK-001` `` porque es igual en los dos idiomas;
  - riesgos pide además que la mutación «borrar la cláusula» dé rojo, contra el falso verde del paso 5.
  - No hay choque, son complementarios: se adopta el anclaje de arquitectura y la mutación de riesgos es obligatoria al implementar.
- Qué prueba el test del atajo:
  - arquitectura se queda en «`Nada` no conecta y cierra»;
  - riesgos advierte de que el test puede salir en verde sin pasar por el atajo si la tarea ya no está `en-revision` (el caso de `tests/terminar.rs:1277-1278`, origen del MEN-1), o en rojo por otra razón si el informe es `local`.
  - Gana riesgos: se añaden asserts de precondición antes de `finish` y la mutación manual de `src/terminar/mod.rs:454` a `if false` tiene que dar rojo por el `panic!` de `Nada`.
- Alarma del unificador: los roles casi no discrepan. Es esperable en una parte simple, sin producción y con el diseño ya verificado en TASK-210. Aun así, se dice: los dos leyeron el mismo plan de referencia y eso reduce la independencia.

## Riesgos aceptados y que los contiene

- La guía puede pasar del tope o chocar con sus reglas:
  - el tope de 100 líneas;
  - un solo bloque `>` (`referencia.rs:273`);
  - las skills citadas tienen que existir (líneas 242-259);
  - sin marcas de TASK-218 (líneas 405-444).
  - Lo contiene alargar la línea 93 con texto plano y citar solo `` `/auto` ``; los tests existentes lo vigilan (riesgos).
- Choque de merge con TASK-229 en `tests/referencia.rs`. Lo contiene la dependencia declarada: esta rama sale después (riesgos y arquitectura).
- Que `finish` exija la sección de la Regla 4D en el camino `tras_el_merge` (`src/ciclo/operacion.rs:1060-1075`). Lo contiene que `en_revision` ya cierra en `ci` en `finish_en_verde_mergea_termina_y_repetir_converge` (línea 354). Riesgos lo comprobó en el código, sin ejecutarlo.
- El test depende de que `finish` traiga el `develop` publicado desde otro clon. Se acepta: el gemelo de la línea 1242 pasa con el mismo montaje (riesgos).

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- C1 — `tests/referencia.rs`, extensión de `guias_dicen_lo_que_exige_a_la_persona`: en cada guía, el tramo desde `` `/auto TASK-001` `` hasta el siguiente encabezado contiene `modo_revision: local` y `merge`.
  - Mutación: quitar la cláusula de `guia.md` o de `guia.en.md` lo pone rojo, con el nombre del fichero.
  - `guias_caben_en_el_tope_y_estan_enlazadas` sigue en verde.
- C2 — `tests/terminar.rs`, test nuevo `finish_en_ci_tras_merge_a_mano_con_el_informe_ya_guardado_no_conecta`:
  - preparación: `en_revision`, asserts de `en-revision` y del informe del `HEAD`, `mergear_a_mano`;
  - `finish` con `Nada` da `Ok`, `rama=RAMA`, sin `pr=`, y la tarea `terminada`.
  - Mutación: cambiar `src/terminar/mod.rs:454` a `if false` (o quitar el `return Ok(())` de la línea 455) lo pone rojo por el `panic!` de `Nada`. La mutación se hace a mano y se revierte, y se anota en el `## Resultado`.
- Solo la CI que toca: `cargo test -p tc2 --test referencia --test terminar`, con su propio `target`.

## Lo que necesita decision de una persona

- Aprobar el plan con `tc2 approve TASK-230`. Ninguna parte se implementa sin esa aprobación.
- Lo demás ya está decidido (ver la última sección).

## Troceo

No se trocea: 25 min, por debajo de 60.

## Decisiones de la persona

- Carlos, 2026-12-19, «lo recomendado»: TASK-210 se trocea en 210a/210b/210c y esta es la 210c, que va después de la 210b porque toca las mismas guías.
- Resuelto en automático con la opción más segura (Carlos pidió seguir siempre en automático):
  - No se sube `TOPE = 100`; se alarga la línea del Atajo.
  - La aserción se ancla en el tramo del Atajo, no en toda la guía, para que no haya falso verde.
  - El test de `finish` no toca producción y se valida con la mutación manual de `src/terminar/mod.rs:454`.
