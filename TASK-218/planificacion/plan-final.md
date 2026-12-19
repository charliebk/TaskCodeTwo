# Plan final — TASK-218: ocultar la migracion desde TaskCode de la referencia y las guias

Duracion estimada: 45 min

## Enfoque

La referencia sale de los textos `USO_X`/`QUE_X` del catalogo (`crates/tc2/src/referencia.rs:45-85`); la migracion se oculta ahi. `USO_ACTUALIZAR`, `QUE_ACTUALIZAR` y `USO_DESINSTALAR` pasan a hablar solo de lo publico (`actualizar --cli`, `desinstalar --maquina|--proyecto`). El texto completo de la migracion va a dos entradas nuevas cuyo nombre no empieza por `USO_` (`MIGRACION_USO_ACTUALIZAR`, `MIGRACION_USO_DESINSTALAR`): `catalogo::usos()` (`i18n/catalogo/mod.rs:21`) filtra por ese prefijo, asi que ni `ayuda` ni `docs/referencia*.md` las ven. La logica del binario no cambia. Se regeneran `docs/referencia*.md` con `TC2_ESCRIBIR_REFERENCIA=1` y se quita la mencion de `docs/distribucion/instalar.md`.

## Reutilizacion (Regla 4D)

- Generador de la referencia (`referencia.rs:45-85`): no se toca; referencia, `tc2 ayuda` y uso global cambian a la vez.
- `referencia_publicada_es_la_generada` (`tests/referencia.rs:26`): es el criterio 2.
- `USO_ACTUALIZAR` (`i18n/catalogo/actualizar.rs:41`; usos `actualizar_cli.rs:56`, `migrar.rs:969`), `QUE_ACTUALIZAR` (`actualizar.rs:287`), `USO_DESINSTALAR` (`catalogo/desinstalar.rs:4`; uso `desinstalar/mod.rs:72`): se recortan.
- Tests existentes de comportamiento (`tests/desinstalar.rs` T1, T3, T4, T5, T7 de TASK-093a; tests de `migrar`/`actualizar`): deben seguir en verde sin cambios.
- Patron de `tests/referencia.rs` (`GUIAS`, `ruta()`, `comun::correr`) para los tests nuevos.
- Nuevo: los dos textos `MIGRACION_USO_*` (los errores de uso siguen dando la ayuda completa a quien migra). Se duplica la primera mitad del texto de `desinstalar`; lo contiene un test.
- Busqueda: `docs/guia*.md` y `README.md` sin menciones; `docs/distribucion/instalar.md` l. 152 y 221-225 si (se quitan); `docs/adr/*`, `docs/plan/*` y `tareas/` no se tocan.

## Piezas y limites

1. Catalogo (`i18n/catalogo/actualizar.rs`, `desinstalar.rs`): recortar los tres textos publicos y anadir los `MIGRACION_USO_*` (es y en).
2. `migrar.rs:958-970`: el cierre `uso` usa `MIGRACION_USO_ACTUALIZAR` si los argumentos traen `--simular`, `--plan`, `--deshacer`, `--informe` o `--desde`; si no, el publico. Motivo y codigo de salida igual.
3. `desinstalar/mod.rs:68-73`: `MIGRACION_USO_DESINSTALAR` con `--taskcode` o `--desde`; si no, el publico.
4. Docs: regenerar `docs/referencia.md` y `.en.md`; editar `docs/distribucion/instalar.md`.
5. Tests nuevos en `tests/referencia.rs`.

## Orden de construccion

1. Catalogo. 2. Cierres `uso`. 3. Regenerar referencia (`TC2_ESCRIBIR_REFERENCIA=1 cargo test -p tc2 --test referencia`) y revisar que solo desaparecen las menciones. 4. `instalar.md`. 5. Tests, fmt y clippy.

## Plan de pruebas

- C1, `migracion_legado_no_sale_en_referencia_ni_guias`: `referencia*.md`, `guia*.md` y `distribucion/instalar.md` sin `--taskcode`, `actualizar --simular|--plan|--deshacer|--informe`; lo mismo en `referencia::lista` y `de_orden("actualizar"|"desinstalar")` en los dos idiomas; y `actualizar --cli` sigue apareciendo (contra falso verde).
- C1, `migracion_legado_sigue_en_el_binario`: `actualizar --simular` y `desinstalar --taskcode --proyecto --desde x --simular` no dan «orden desconocida»; `actualizar --simular --opcion-que-no-existe` da codigo 2 con el uso completo de la migracion.
- C1, comportamiento: los tests existentes de desinstalar y migrar pasan sin cambios.
- Deriva del texto duplicado: el texto completo de desinstalar empieza por el publico sin su cola.
- C2: `referencia_publicada_es_la_generada`, `cada_orden_de_la_referencia_existe_en_el_binario`, `help_h_y_ayuda_dan_la_referencia`, `guias_caben_en_el_tope_y_estan_enlazadas` y los tests de i18n (`usos_con_prefijo_y_sin_huecos`, traducciones completas, `i18n/guarda.rs`) en verde.
- Cada test nuevo, comprobado por mutacion.

## Riesgos aceptados y que los contiene

- Cambia el texto del error de uso de `actualizar` a secas y de `desinstalar` sin opciones de migracion: efecto buscado; motivo y codigo iguales; lo cubre el segundo test.
- Deriva entre texto publico y completo de desinstalar: test de prefijo.
- `--desde` suelto con `--cli` podria elegir el texto equivocado: solo afecta al mensaje.

## Alternativas descartadas

- Lista de «ocultas» en `referencia.rs`: segunda fuente de verdad; `ayuda` seguiria ensenandola.
- Quitar el texto de uso y dejar los errores sin ayuda: rompe «sigue funcionando igual».

## Decisiones (resueltas con la opcion mas segura; nada bloquea)

- `docs/distribucion/instalar.md`: se quita la mencion (documentacion publica).
- `docs/adr/*` y `docs/plan/*`: se dejan.
- Borrar la migracion del binario: fuera de esta tarea (cuando todos los proyectos de Carlos esten migrados).
