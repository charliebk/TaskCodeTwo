# Plan — TASK-123: Seguimiento de F3-4: menores aceptados de tc2 roadmap

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 95 min (de la rama abierta al merge; senales: cuatro criterios que se cierran con tests; solo C3 anade texto de produccion, una cadena i18n; tests en ficheros con fixtures; un test de dos clones). Trocear: no.

1. **C1 `restaurar_indice`**: hoy no lo ejercita ningun test (`escribir_en` solo prepara el indice sin remoto, `roadmap/mod.rs:521`; `escribir_que_falla_deja_el_indice_como_estaba`, `tests/roadmap.rs:258`, tiene remoto). Test nuevo en `tests/roadmap.rs`: repo sin remoto, `new`, editar la zona y una linea de fuera; el `merge --ff-only` de `adelantar` (`estado/transaccion.rs:611-621`) choca con el indice preparado y sale `rechazada motivo=tareas-con-cambios` (`transaccion.rs:430-432`), que es cuando se llama a `restaurar_indice`. Con la llamada, `status --porcelain` da ` M ROADMAP.md`; sin ella, `M  ROADMAP.md`.
2. **C2 CRLF puro y `\r` sueltos**: test de binario (patron de `zona_manual_editada_sobrevive_a_new_import_y_escribir`) con (a) fichero entero CRLF y (b) zona con `\r` en mitad de linea; la zona publicada coincide byte a byte tras `--escribir` y `new`. Caso unitario en `zona.rs`.
3. **C3 origin/develop distinto**: se amplia `DESFASADO` (`i18n/catalogo/roadmap.rs`) para explicar la causa posible. Test con dos clones: A sube `comun::remoto::PERSONAS` a develop y publica una tarea heredada (0.16, `asignado_a: ana`) con `--escribir`; B con `origin/develop` anterior: `--comparar` da `rechazada motivo=desfasado` con la explicacion en stderr.
4. **C4 marca de fin con texto**: test de que ya se avisa con el arreglo: ROADMAP 0.16 con `<!-- manual:fin (texto) -->` da `roadmap-roto=sin-fin` en `next` y `--comparar`; `ZONA_ROTA` ya dice «cierre con «<!-- manual:fin -->»» (`catalogo/roadmap.rs:28-31`). Caso unitario en `zona.rs`.
5. `## Resultado`: cada MENOR de TASK-031 con su test. MEN-4 (ventana de ms) no tiene criterio y queda fuera.

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

- `tests/roadmap.rs`: `con_codigo`, `roadmap_publicado`, `con_estado_montado`, `anotar_zona`; patron de dos clones de `zona_rota_no_bloquea_y_se_avisa`.
- `comun::Fixture`: `repo_sin_remoto`, `remoto_y_clon`, `otro_clon`, `subir_a_develop`, `crudo`, `huella`, `entorno`; `comun::remoto::PERSONAS`.
- Tarea 0.16 con `asignado_a`: mirar primero si `comun::tareas` ya la ofrece; si no, helper en `tests/` (no se hace publica `v1` de `src`).
- `zona::extraer`; se amplia `extrae_byte_a_byte_con_lf_y_crlf` con `\r` suelto.
- Mensajes `DESFASADO` (se amplia) y `ZONA_ROTA` (tal cual).
- Nuevo: 4 tests de integracion y 2 casos unitarios, sin helpers de produccion.

## Lo que el rol no cubrio

- Riesgos: git con `core.autocrlf=true` sobre CRLF puro (C2); si el texto ampliado de `DESFASADO` confunde con otra causa (C3).
- Dominio: si `rechazada motivo=tareas-con-cambios` es lo correcto al editar dentro y fuera sin remoto (C1); si una marca de fin con texto deberia aceptarse (C4).
- Testing: plan de pruebas sin contraste.
- C3 y C4 se cumplen por la rama «lo explica» / «se avisa».

## Riesgos aceptados y que los contiene

- C1 depende de un disparador no ejecutado: reserva, una tarea ilegible commiteada a mano sin remoto para que el generador falle.
- C2 con `autocrlf=true`: alcance declarado `autocrlf=false` (fixtures, `tests/comun/mod.rs:42`); lo demas se anota como comportamiento de git.
- C3: la explicacion sale ante cualquier `desfasado`: redaccion en condicional («puede deberse a…»).
- MEN-4 de TASK-031 sigue abierto (carrera de milisegundos).

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- C1 `restaurar_indice_deja_el_indice_si_la_transaccion_se_rechaza`: codigo distinto de 0, `motivo=tareas-con-cambios`, porcelain ` M ROADMAP.md\n`, edicion intacta. Mutante: la llamada de `mod.rs:539` por `Ok(())`.
- C2 `zona_con_crlf_puro_o_cr_sueltos_se_conserva` (dos variantes) + caso unitario en `zona.rs` con `"### H1\rx\r\n"`. Mutantes: `extraer` con `lines()` y LF; `trim_end_matches('\r')`.
- C3 `origin_develop_distinto_comparar_lo_explica`: codigo 3, `motivo=desfasado`, stderr con «origin/develop» y «personas». Mutante: texto anterior de `DESFASADO`.
- C4 `roadmap_016_con_texto_en_la_marca_de_fin_avisa_el_arreglo` + unitario `extraer("<!-- manual:inicio -->\nx\n<!-- manual:fin (x) -->\n") == Err(Rota::SinFin)`. Mutantes: quitar el arreglo de `ZONA_ROTA`; `es_fin` con `starts_with`.

## Lo que necesita decision de una persona

- D1 disparador de C1: (a) edicion dentro y fuera sin remoto [recomendada]; (b) tarea ilegible a mano; (c) unitario de `restaurar_indice`.
- D2 alcance de «byte a byte» en C2: (a) con `autocrlf=false` y nota en `editado_en` [recomendada]; (b) ademas `autocrlf=true` con `ROADMAP.md -text`.
- D3 C3: (a) ampliar `DESFASADO`, solo texto [recomendada]; (b) generar tambien con `Personas::default()` y `causa=personas`; (c) lista de personas en la rama de estado.
- D4 C4: (a) solo test del aviso existente [recomendada]; (b) aceptar `<!-- manual:fin <texto> -->` con `es_marca` comun; (c) motivo nuevo `fin-con-texto`.

## Respuestas de la persona (consigna 2026-11-28: «terminamos todas las de H0», opcion recomendada; 2026-11-29: ciclo corto)

- D1: a. D2: a. D3: a. D4: a.
- Trocear: no.
- Ciclo corto: los MENOR de revision se aceptan o pasan a tarea nueva salvo correccion trivial; solo la CI `ci`.
