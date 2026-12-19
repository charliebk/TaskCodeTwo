---
formato: 2
id: "TASK-123"
titulo: "Seguimiento de F3-4: menores aceptados de tc2 roadmap"
tipo: "fix"
sprint: 0
etiquetas: ["roadmap", "tests"]
complejidad: "simple"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-123-seguimiento-de-f3-4-menores-aceptados-de"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 728888
tokens_implementacion: 9989528
tokens_revision: null
creado: "2026-11-17"
actualizado: "2026-11-30"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Cerrar los MENORES aceptados en TASK-031.

## Criterios de aceptacion
- [x] restaurar_indice tiene un test que falla si se anula su llamada (crates/tc2/tests/roadmap.rs) — `tests/roadmap.rs::restaurar_indice_deja_el_indice_si_la_transaccion_se_rechaza` (sin remoto, zona y `## En curso` editadas: `motivo=tareas-con-cambios`, porcelain ` M ROADMAP.md`, edicion intacta); con la llamada anulada da `M  ROADMAP.md` (ROJO)
- [x] Una zona manual con CRLF puro o con CR sueltos se conserva byte a byte (test) — `tests/roadmap.rs::zona_con_crlf_puro_o_cr_sueltos_se_conserva` (variantes `crlf-puro` y `cr-sueltos`, tras `--escribir` y `new`, `autocrlf=false`) y el caso nuevo de `zona::tests::extrae_byte_a_byte_con_lf_y_crlf`
- [x] Dos clones con distinto origin/develop dan el mismo ROADMAP para un asignado_a heredado o --comparar lo explica (test) — rama «lo explica»: `tests/roadmap.rs::origin_develop_distinto_comparar_lo_explica` (B con el develop anterior: codigo 3, `motivo=desfasado`, stderr con «origin/develop» y «personas»; tras `git fetch origin`, `--comparar` ok)
- [x] Un ROADMAP de la 0.16 con texto dentro de la marca de fin se migra o se avisa con el arreglo (test) — rama «se avisa»: `tests/roadmap.rs::roadmap_016_con_texto_en_la_marca_de_fin_avisa_el_arreglo` (`next` con `roadmap-roto=sin-fin`; `--comparar` codigo 3 y stderr «cierre con «<!-- manual:fin -->»») y el caso nuevo de `zona::tests::zona_rota`

## Resultado

Un commit de codigo, `f1a3134`; D1 = a, D2 = a, D3 = a, D4 = a, sin trocear.

- **MENORES de TASK-031 y su test.**
  - `restaurar_indice` sin test (MEN-2 de la revision 1) →
    `restaurar_indice_deja_el_indice_si_la_transaccion_se_rechaza`. El
    disparador del plan (D1 = a) funciona tal cual: no hizo falta la reserva.
  - Zona con CRLF puro o `\r` sueltos (MEN-7 calidad) →
    `zona_con_crlf_puro_o_cr_sueltos_se_conserva` + caso unitario
    `"...### H1\rx\r\n\r\r\n..."`. Alcance `core.autocrlf=false` (D2 = a);
    con `autocrlf=true` sigue siendo comportamiento de git, sin probar.
  - Heredado distinto con `origin/develop` distinto (MEN-5 calidad) →
    `origin_develop_distinto_comparar_lo_explica`. `DESFASADO` (es/en) anade
    en condicional «si otro clon lo acaba de publicar, puede deberse a que
    vuestro origin/develop es distinto (de su lista de personas sale como se
    muestran los asignados heredados): trae antes develop con git fetch
    origin y vuelve a comparar».
  - Marca de fin con texto de la 0.16 (NOTA-2 de la revision 2 rust,
    consecuencia de MEN-2) →
    `roadmap_016_con_texto_en_la_marca_de_fin_avisa_el_arreglo` + caso
    unitario `Err(Rota::SinFin)`. `ZONA_ROTA` tal cual.
  - MEN-4 calidad (ventana de milisegundos al adelantar la carpeta tras
    publicar): fuera, sin criterio; sigue abierto.
- **Desviacion del plan (C3).** `comun::remoto::PERSONAS` no lleva
  `correos` y `convertir_heredado` convierte por correo
  (`Personas::por_correo`): con esa lista tal cual los dos clones dan el
  mismo ROADMAP y no hay desfase. El test usa `PERSONAS` con
  `correos: ["ana@x.com"]` anadido a `ana` (`replacen` sobre la constante) y
  la tarea heredada como en `liberar.rs::c12_heredado_queda_como_objeto`
  (`tarea()` con `asignado_a: "ana@x.com"`); no hace falta helper de 0.16.
- **Reutilizacion.** Helpers nuevos solo en `tests/roadmap.rs`, extraidos de
  codigo que ya se repetia: `sin_remoto_montado` (lo usa tambien
  `zona_editada_sin_remoto`) y `editar_fuera_de_la_zona` (lo usa tambien
  `cambio_fuera_de_la_zona_se_avisa`). Sin cambios de produccion salvo el
  texto de `DESFASADO`.
- **Verificacion.** `cargo fmt --all --check` ok; `cargo clippy --workspace
  --all-targets --locked -- -D warnings` ok; `cargo test --workspace --locked
  --no-fail-fast`: 1003 pasan, 0 fallan, 13 ignorados, 51 resultados (con
  doc-tests).
- **No verificado.** `core.autocrlf=true` sobre CRLF puro (fuera de alcance,
  D2 = a); que la redaccion de `DESFASADO` se entienda bien ante otras causas
  de desfase (se muestra ante cualquier `desfasado`).

## Autorrevision

- 4D — f1a3134: helper buscado, usos buscados, criterios citados, 6 tests mutados
- **Detalle 4D:** helper buscado (`con_codigo`, `roadmap_publicado`,
  `con_estado_montado`, `anotar_zona`, `comun::Fixture` con
  `repo_sin_remoto`/`remoto_y_clon`/`otro_clon`/`subir_a_develop`/
  `publicar_estado`/`crudo`, `comun::tareas::tarea`,
  `comun::remoto::PERSONAS`; no habia helper de tarea 0.16 con `asignado_a`
  y no hizo falta), usos buscados (`DESFASADO` solo en `comparar`; ningun
  test fijaba su texto; `ZONA_ROTA` sin tocar), criterios citados (C1-C4,
  D1-D4).
- **Mutantes** (aplicar, test concreto, restaurar reescribiendo el fichero
  desde copia y `cmp`/`git diff` sin restos; 6, todos ROJO): llamada a
  `restaurar_indice` por `Ok(())` → `restaurar_indice_deja_...` (`M  `);
  `extraer` con `lines()` y `+1` → `zona_con_crlf_...` (`crlf-puro`) y el
  unitario de CRLF; `generar` quitando los `\r` sueltos de la zona →
  `zona_con_crlf_...` (`cr-sueltos`; el test CRLF existente sigue verde);
  `DESFASADO` con el texto anterior → `origin_develop_distinto_...`;
  `ZONA_ROTA` sin el arreglo → `roadmap_016_...`; `es_fin` con
  `starts_with` → `roadmap_016_...` y `zona::tests::zona_rota`.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-29T18:18:42Z | plan | automatico | persona | 0.20.0 |
| 2026-11-30T03:01:57Z | approve | automatico | persona | 0.20.0 |
| 2026-11-30T03:01:59Z | start | automatico | persona | 0.20.0 |
| 2026-11-30T03:54:37Z | review | automatico | persona | 0.20.0 |
| 2026-11-30T04:20:41Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-29T18:31:03Z | diseno | agente:a5338c68e63629331 | 32 | 74344 | 637502 | 17010 | 23 | 728888 | - | - |
| 2026-11-30T03:54:37Z | implementacion | sesion:a3bd0e5a-84a6-493e-88fc-1ee15fd41bce | 12 | 6059 | 749838 | 1742 | 0 | 757651 | - | - |
| 2026-11-30T03:54:37Z | implementacion | agente:a849b77674f16ef71 | 146 | 478598 | 8716754 | 36379 | 13 | 9231877 | - | - |

## Duracion

- Estimada: — (no se entiende: 95 min (de la rama abierta al merge; senales: cuatro criterios que se cierran con tests; solo C3 anade texto de produccion, una cadena i18n; tests en ficheros con fixtures; un test de dos clones). Trocear: no.)
- Real (de la rama abierta al cierre con merge, sin pausas): 79 min
- Cierre (finish): 1333 s, de 2026-11-30T03:58:28Z a 2026-11-30T04:20:41Z
