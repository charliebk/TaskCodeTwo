# Plan — TASK-124: Seguimiento de F3-5: menores aceptados de tc2 board y status

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 60 min (de la rama abierta al merge; senales: TASK-032, en la misma zona, estimo 240 y tardo 48; cinco arreglos acotados a `tablero.rs` y dos catalogos i18n; lo mas largo es C4, que cambia firmas y unas diez llamadas de tests). Trocear: no.

Hallazgos previos (leidos en el codigo):
- Parte de C1 ya esta hecha: `sanear` filtra U+00AD, U+061C y U+2060..2064 via `crate::dato::es_de_formato` (TASK-084 R1-02); lo afirma `sanear_quita_controles_y_formato_y_acota` (`tablero.rs:966-979`). Falta la linea `Ilegibles:` (`tablero.rs:390`).
- C5 tal como esta escrito ya no es cierto: desde F3-5b y F3-10 `status` tambien escribe avisos en stderr (`status_en`, `tablero.rs:580-609`; `orden_status`, `tablero.rs:551`); la adenda de TASK-079 en F1-4 (linea 12) lo documenta (D1).

Orden:
1. C5 (ADR): corregir la frase de la adenda de TASK-032 en `docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md:8` segun D1.
2. C1: en `texto_board`, `sanear(x, MAX_QUIEN)` en cada entrada de `ilegibles` antes del `join`.
3. C2 varios PR: en `cruzar` (`tablero.rs:495`), `min_by_key(|p| (p.borrador, p.numero))`; actualizar el comentario.
4. C2 texto propio: textos nuevos en `i18n/catalogo/plataforma.rs` (D2) usados en `github.rs:454` y `gitlab.rs:587` en vez de `RAMA_BASE_O_SHA`/`RAMA_DESTINO_O_SHA`, que quedan para `estado-puertas`.
5. C3: en `board_next_y_roadmap_dicen_lo_mismo`, partir de `estado_de_referencia()` e insertar una segunda tarea `planificada` sin dependencias (como `roadmap/mod.rs:756` y `773`).
6. C4 i18n: etiquetas fijas a `i18n/catalogo/tablero.rs` (titulos de grupos, cabecera `Tablero · commit {commit} · plataforma {plataforma}`, `sincronizado {hora}`, `ninguna`, `· sin actividad hace {dias} días`, `Terminadas/Descartadas`, `Ilegibles:`, `(borrador)`; en `status`: `nada en marcha…`, `commit`, `pendientes`, `sin actividad`). `Tablero::grupos()` devuelve `&'static Texto`; `linea_status`, `texto_board`, `board_de`, `status_en`, `board_en` reciben `idioma`. En `orden_board`: `let idioma_texto = if json { Idioma::Es } else { idioma };` para que el `texto=` del `--json` siga en espanol fijo (C1 de TASK-032).

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

- `tablero::sanear` y `MAX_QUIEN` para `Ilegibles:`; `crate::dato::es_de_formato` sigue siendo la unica lista de caracteres de formato.
- `conexion.invalida_por(op, &Texto)` y la macro `textos!`; `Mensaje::nuevo(..).con(..).texto(idioma)` y `Texto::en_idioma(idioma)` (`i18n/mod.rs:82`).
- Tests: `estado_de_referencia()` y `personas()` (`roadmap/mod.rs:621`, `713`); el helper `v2` (`roadmap/mod.rs:584`) pasa a `pub(crate)` dentro de `#[cfg(test)]`; `pr()`, `fila()`, `de_prueba()`, `Falsa` de `tablero.rs`; se amplia `sha_invalido_falla_y_rama_rara_se_salta` (`tests/prs_abiertos.rs:203`); `dos_clones_dan_lo_mismo` (`tests/tablero.rs:179-183`).
- Nuevo: ~13 `Texto` en el catalogo de tablero y 1-2 en plataforma (hoy son literales; ninguno equivalente en `i18n/`). Ningun modulo, tipo ni helper nuevo.

## Lo que el rol no cubrio

- C1/C2: otras entradas ajenas sin sanear fuera de `Ilegibles:` (p. ej. `ilegibles=` del JSON) — riesgos.
- C2: si el que no es borrador debe ganar tambien frente a un PR mas antiguo contra otra base — dominio (se sigue MEN-2 de TASK-032).
- C4: redaccion inglesa y si `plataforma ok/no-consultada` se traduce; `status --seguir` fuera.
- Modos de fallo y rendimiento no revisados (un solo calculo del texto por ejecucion).

## Riesgos aceptados y que los contiene

- Cambio de firma de `texto_board`/`linea_status` en ~10 llamadas de tests: el compilador, con `Idioma::Es`.
- Romper el `--json` identico entre idiomas: costura `idioma_texto` y `dos_clones_dan_lo_mismo`.
- Un `Texto` nuevo con huecos distintos en es/en: comprobacion de la macro o tests que imprimen en `En`.
- `v2` a `pub(crate)`: solo en `#[cfg(test)]`.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- C1: ampliar `el_texto_ajeno_se_sanea` con `ilegibles: vec!["TASK-0\u{1b}[31m1\u{2060}0".into()]` (sin ESC ni U+2060; contiene `Ilegibles: TASK-0 [31m10`). Mutante: quitar el `sanear` de `ilegibles`.
- C2: `cruzar_prefiere_el_pr_que_no_es_borrador` (`#3` borrador y `#8` listo en `feature/c` -> `(8, false)`; dos listos `#3` y `#11` -> `#3`). Mutantes: `min_by_key(|p| p.numero)`; `(!p.borrador, p.numero)`. Ampliar `sha_invalido_falla_y_rama_rara_se_salta` con el diagnostico nuevo en las dos plataformas. Mutante: devolver `RAMA_BASE_O_SHA` en `github.rs`.
- C3: con la segunda lista, `assert!(lista(&board, "listas").len() >= 2)`. Mutante: `s.listas.iter().rev()` en `tablero()`.
- C4: `texto_en_el_idioma_de_la_persona` (unitario, `En` sin `En diseño` ni `ninguna`; `Es` como hoy); en `tests/tablero.rs`, `orden_board(.., false, Idioma::En, ..)` en ingles y con `--json` el `texto=` en espanol. Mutantes: ignorar `idioma`; `idioma_texto = idioma` con `--json`.
- C5: sin test (documentacion); se comprueba en la revision contra `orden_status` (`tablero.rs:551`).

## Lo que necesita decision de una persona

- D1 redaccion de C5: (a) corregir criterio y adenda: «solo `board` escribe avisos de plataforma en stderr; `status` no consulta la plataforma y solo escribe los avisos locales de la adenda de TASK-079 y de F3-10» [recomendada]; (b) tal cual (frase falsa); (c) quitar la frase y remitir a TASK-079.
- D2 texto de la respuesta invalida de `prs_abiertos`: (a) dos textos, PR y MR [recomendada]; (b) uno neutro.
- D3 que se traduce en C4: (a) solo etiquetas; `texto=` del JSON en espanol fijo [recomendada]; (b) tambien `texto=`; (c) quitar `texto=`.
- D4 fixture de C3: (a) `v2` a `pub(crate)` e insertar en el test [recomendada]; (b) anadir a `estado_de_referencia()` (cambia el golden).

## Respuestas de la persona (consigna 2026-11-28: «terminamos todas las de H0», opcion recomendada; 2026-11-29: ciclo corto)

- D1: a (el criterio 5 se lee como «solo board escribe avisos de plataforma en stderr»). D2: a. D3: a. D4: a.
- Trocear: no.
- Ciclo corto: los MENOR de revision se aceptan o pasan a tarea nueva salvo correccion trivial; solo la CI `ci`.
