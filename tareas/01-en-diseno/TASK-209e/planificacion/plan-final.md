# Plan — TASK-209e: guias (parte e de TASK-209)

(Lo consolida el agente unificador a partir de 3 roles de brainstorm lanzados en paralelo: arquitectura, riesgos, testing. Se lanzaron 3 porque la complejidad declarada es alta y la heuristica da simple (2 puntos); se toma la mayor. Los desacuerdos se senalan, no se promedian.)

## Enfoque propuesto
Duracion estimada: 50 min (de la rama abierta al cierre con merge; senales: 0 ficheros de produccion, 1 de test (`crates/tc2/tests/referencia.rs`), 2 guias en dos idiomas ya en el tope de 100 lineas, 1 criterio, 4 ejecuciones de mutacion)
1. Aserciones nuevas dentro de `guias_dicen_lo_que_exige_a_la_persona`, con rojo observado contra las guias actuales (arquitectura).
2. Paso 5 de `docs/guia.md`: quitar «un merge a mano lo deja sin cerrar», anadir el modo sin puertas (`modo_revision: local`, `tc2 review TASK-001 --informe <dir>`, `finish` tras el merge de la persona) en prosa, sin encabezado nuevo, compactando hasta <=100 lineas (arquitectura, riesgos).
3. Lo mismo en `docs/guia.en.md`, linea a linea paralela, en el mismo commit; luego las mutaciones en las dos guias (arquitectura, riesgos, testing).

## Reutilizacion (Regla 4D)
- `guias_dicen_lo_que_exige_a_la_persona` — `crates/tc2/tests/referencia.rs:289` — se extiende con su cierre `pos`, el recorte por `\n#` (`:333`) y `GUIAS`; un `#[test]` aparte duplicaria ambos (arquitectura, testing).
- `ordenes_de_las_guias_pasan_el_parser` — `referencia.rs:207` — cubre cualquier orden `tc2 ...` nueva en un bloque de codigo sin test nuevo (arquitectura, testing).
- `guias_caben_en_el_tope_y_estan_enlazadas` — `referencia.rs:150` (`TOPE = 100`) — no se toca; vigila el tope (los tres roles).
- Nuevo: ninguna pieza. Hueco 4D: la frase vieja solo se busco literal en `plugin/skills/*` (riesgos) y nadie leyo `crates/tc2/src/regla4d/alcance.rs`, que cita `docs/guia.md` (testing); falta confirmar que no hay otros usos.

## Desacuerdos entre roles, y como se resuelven
- Sitio del texto — arquitectura: dentro del paso 5 o en un `###` justo despues, con el texto de CI antes del `###` / riesgos: dentro del paso 5, sin encabezado, porque 100/100 y corta los tramos comprobados — gana riesgos — el `###` gasta una linea que no hay y es la via que rompe el tramo de `finish` (riesgos y testing lo senalan).
- Condiciones del cierre en la guia — riesgos: escribir «con merge commit» y nombrar sin rodeos el `no-soportada` de GitLab con `ci`; testing: asertar `no-soportada` en el tramo de `finish` / arquitectura: solo camino feliz y remitir a `tc2 ayuda finish`, no cabe con el tope — sin decidir: es de dominio (rol no lanzado) y del presupuesto de lineas; sube a la persona.
- Orden en bloque de codigo — arquitectura: meter `tc2 review TASK-001 --informe ../informe` en un bloque para que lo cubra el parser / riesgos: solo si se comprueban antes sus dos salidas; si no, citarla en linea, nunca anadirla a `SIN_CONTROL` — gana riesgos como condicion previa — anadirla a `SIN_CONTROL` diluye la proteccion; si la comprobacion pasa, queda la propuesta de arquitectura.
- `tc2 hallazgos veredicto --salida` en la guia — testing y riesgos la contemplan / arquitectura: no se cita, lo hace el agente o `/auto` (`delegar=local`, TASK-209b) — gana arquitectura — no es algo que se exija a la persona y no hay lineas.
- Numero de mutaciones — arquitectura: dos (frase vieja en una guia, quitar el bloque local de la otra) / testing: cuatro ejecuciones (2 aserciones x 2 idiomas) — gana testing — con dos cruzadas no se demuestra que cada asercion recorra los dos idiomas; el coste es solo repetir `cargo test`.
- `TOPE`: los tres roles coinciden en compactar y no subirlo; no hay desacuerdo, pero la decision es de la persona (abajo).

## Riesgos aceptados y que los contiene
- La guia promete mas que `finish` (squash/rebase no se detectan, `terminar.rs:57`; GitLab con `ci` da `no-soportada`, `tests/terminar.rs:1417`) — riesgos — lo contiene la decision de la persona sobre la frase nueva.
- Romper el tope de 100 lineas en cualquiera de las dos guias — riesgos, testing, arquitectura — compensar linea por linea; `guias_caben_en_el_tope_y_estan_enlazadas` en verde.
- Romper los tramos comprobados (`revision-ia`, `regla-4d-sin-informe`, `](ci/revision-ia.md`, `revision-ia=ok` tras `finish`; `TC2_TOKEN_PERSONA` antes) — riesgos, testing, arquitectura — sin encabezado entre medias; el test existente en verde.
- Segundo aviso `>` (`avisos <= 1`) o `git -C` (`referencia.rs:215`) — riesgos — escribir en prosa; `git merge --no-ff origin/<rama>` sin `-C`.
- Guias divergentes entre idiomas — riesgos — mismo commit y cada asercion recorre `GUIAS`.
- Mutacion disfrazada (palabra suelta como «local» que ya esta por otro motivo) — riesgos, testing — anclar a identificadores exclusivos del tramo (`modo_revision: local`, `--informe`) y ver cada rojo con el mensaje de su asercion.
- CRLF: `ordenes_de_las_guias_pasan_el_parser` lee sin normalizar `\r\n` — riesgos — las aserciones nuevas normalizan como las existentes.
- Sin cubrir: el punto de vista de dominio (que frase sustituye a la vieja, y si el «Atajo» «para solo en las dos puertas» sigue siendo cierto en `local`) — no se lanzo ese rol — va a la decision humana; si cambia el Atajo, la prueba va a la misma funcion (testing).
- Suposicion no verificada: `tc2 review TASK-001 --informe <dir>` en carpeta vacia no sale con 2 y con opcion inventada si — arquitectura, riesgos — ejecutarlo en fixture aislada antes de ponerlo en bloque.
- Suposicion no verificada: `modo_revision: local` se escribe asi en `.taskcode/config.yml`, y en GitHub con `ci` el merge a mano con merge commit ya cierra — arquitectura, riesgos — mirar el esquema de config y `finish_en_ci_tras_merge_a_mano_lee_el_check_del_pr_mergeado`.

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):
- Ninguna guia contiene «un merge a mano lo deja sin cerrar» ni «a manual merge leaves it unclosed» — `docs/guia{,.en}.md` via `GUIAS` en `guias_dicen_lo_que_exige_a_la_persona` — reintroducir la frase en `guia.md`, y aparte en `guia.en.md`: dos rojos — riesgos, testing, arquitectura.
- El tramo del paso 5 de cada guia contiene `modo_revision: local` y `--informe` — mismas guias y funcion — borrar el parrafo en `guia.en.md`, y aparte en `guia.md`: dos rojos — testing, arquitectura.
- Condicional: el tramo de `finish` contiene `no-soportada` — solo si la persona decide nombrar GitLab — quitar la mencion a GitLab — testing.
- Sin test nuevo: la orden en bloque pasa el parser real — `ordenes_de_las_guias_pasan_el_parser` contra el binario — escribir `--informes` y ver `uso` — testing.
- Las 4 (o 6) ejecuciones de `cargo test -p tc2 --test referencia`, con cerrojo o `target` propio, se anotan en el `## Resultado` — testing.

## Lo que necesita decision de una persona
- Compactar frente a subir `TOPE` (los tres roles: compactar; subir reabre la decision 1 del plan de TASK-062b) y, si se compacta, que se recorta (arquitectura propone la linea de `review` del paso 5 o la del «Atajo») — es una decision de producto ya tomada que ningun rol puede reabrir.
- Que frase sustituye a la vieja y si nombra «con merge commit» y el `no-soportada` de GitLab con `ci` (riesgos, testing) o solo el camino feliz (arquitectura) — es de dominio, rol no lanzado, y cuesta lineas.
- Lectura del criterio: `referencia.rs` es `crates/tc2/tests/referencia.rs` y no `src/referencia.rs` (suposicion de riesgos), y «dos mutaciones» son dos tipos en los dos idiomas (testing) — el enunciado no lo fija.
- Aprobar el plan entero con `taskctl approve`: sin esa aprobacion no se implementa nada.

## Decidido por la persona

Carlos, 2026-12-17:
- `TOPE` se queda en 100: se recorta texto de la misma guia, no se sube el tope.
- La guia promete el cierre tras un merge a mano con condiciones: «con merge commit» (squash o rebase no cierran) y en GitLab con modo `ci` se rechaza con `no-soportada`; se asevera `no-soportada` en el tramo de `finish`.
- Plan aprobado entero (50 min, sin troceo).
