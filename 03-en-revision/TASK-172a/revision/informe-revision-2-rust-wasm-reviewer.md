# Informe de revision — TASK-172a (ronda 2)

- Commit revisado: 49b987ac0a6fd668e7187850ab4f375618306dcd
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/git/guardar.rs:108 | implementacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/ciclo/mod.rs:392 | implementacion |
| IMP-3 | IMPORTANTE | corregido | crates/tc2/tests/ciclo.rs:1003 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/tarea/cuerpo.rs:259 | implementacion |
| IMP-4 | IMPORTANTE | corregido | crates/tc2/src/git/guardar.rs:112 | implementacion |
| IMP-5 | IMPORTANTE | aceptado | crates/tc2/src/ciclo/mod.rs:401 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Reproduccion de cada hallazgo:

**IMP-1 — corregido.** El filtro ahora casa por componentes de carpeta (`DIRECTORIOS_SECRETO`) y
por patrones con `*` en cualquier posicion. Los diez ficheros de la sonda de la ronda 1 (`.envrc`,
`.aws/credentials`, `terraform.tfvars`, `a.tfstate`, `.env/x`, `secrets/db.txt`,
`service-account.json`, `claves.gpg`, `.htpasswd`, `id_rsa.bak`) salen ahora como secreto en
`patrones_de_secreto` (verde). Mutante A (quitar la comprobacion de carpetas en `es_secreto`) lo
pone rojo en `guardar.rs:448`. Lo que queda abierto de este filtro es IMP-4.

**IMP-2 — corregido.** `con_push` pone `resultado` distinto de `ok` cuando el push falla, con
`publicado=no`, `push-motivo=` y el diagnostico de commit solo en este clon. Mutante B (quitar
`i.resultado = push.resultado`) pone rojo `c16_push_rechazado_no_sale_ok_y_dice_que_no_esta_publicado`
(`ciclo.rs:978`, se esperaba salida 3). Con la correccion, `pausa` y `reanudar` salen con 3,
`push=rechazada`, `publicado=no`, `push-motivo=no-fast-forward`. Cubre `rechazada`; `denegada` no
tiene test propio (ver nota). El efecto de este cambio en el codigo de salida, que se ha abierto
como IMP-5, no lo cubre c16.

**IMP-3 — corregido.** Los cuatro mutantes de la ronda 1 pasan a rojo, cada uno con su test:
- M6 (quitar el origen de un renombrado en `guardar_todo`, `guardar.rs:148`) → `c17` rojo.
- M8 (`rama-local-atrasada` sin efecto, `ciclo/mod.rs:571`) → `c18` rojo.
- M15 (sin `revision=desfasada`, `ciclo/mod.rs:375`) → `c19` rojo.
- M16 (sin pausa en seco, `ciclo/mod.rs:462`) → `c20` rojo.

**MEN-1 — corregido.** `Cuerpo::retomada` devuelve `Err` si el commit no es un SHA completo, y
`reanudar` falla cerrado con `retomada-ilegible`. `c21_reanudar_con_retomada_ilegible_falla_cerrado`
y `retomada_con_commit_que_no_es_sha_no_vale` pasan en verde. No se ha ejecutado mutante sobre este
cambio (es MENOR).

**IMP-4 — abierto (nuevo, lo introduce la correccion).** `DIRECTORIOS_SECRETO` incluye `secrets` y
`es_secreto` lo aplica a cualquier componente de la ruta (`guardar.rs:112`). Codigo legitimo con una
carpeta `secrets/` se marca como secreto: `guardar_todo` devuelve `rechazada motivo=secreto`
(`guardar.rs:157-166`) y `guardar_trabajo` corta con error, asi que `pausa` no escribe fila, no hace
commit ni push. Antes de la correccion esos ficheros se publicaban. Sonda en el clon (test temporal,
ya borrado): `es_secreto("src/secrets/mod.rs")` devuelve `true`; la aserción da
`FALSO POSITIVO: src/secrets/mod.rs`. Casos reales: un modulo Rust o Python `secrets`, o
`secrets/README.md`. Es fallo cerrado: no se pierde trabajo, pero una pausa legitima queda bloqueada
hasta quitar o ignorar la carpeta. Arreglo sugerido: quitar `secrets` de `DIRECTORIOS_SECRETO`
(dejar `.env`, `.aws`, `.ssh`, `.gnupg`) o limitarlo a ficheros con extension de secreto, y un test
que deje pasar `src/secrets/mod.rs`.

**IMP-5 — abierto (nuevo, lo introduce la correccion).** `con_push` (`ciclo/mod.rs:401`) cambia el
resultado de la linea a `rechazada` (o `denegada`, `error`) en `pausa` y en `reanudar` cuando la fila
ya se escribio y se publico en origin. `c16` lo demuestra: `pausa` sale con codigo 3 y el diagnostico
dice que el trabajo queda solo en este clon, pero el `tarea.md` publicado ya contiene el SHA de la
pausa (`ciclo.rs:995-996`). En `contrato.rs:22`, `Rechazada` es «la operacion no procede... No se
reintenta», y aqui la operacion sí procedió. No hay perdida de datos, pero quien lee el codigo de
salida cree que la pausa no se hizo. Ningun llamador automatico lo consume: `auto` y `lote` no
invocan `pausa` ni `reanudar` (grep vacio). Arreglo: un resultado propio para «pausa hecha, push
pendiente» con `publicado=no`, o documentar la excepcion en el contrato.

Nota fuera de tabla: `denegada` no tiene test propio (c16 cubre solo `rechazada`).

## Regla 4D

- Duplicacion: cumple (`casa` es la unica logica de patrones de secreto).
- Desviacion: cumple (`DIRECTORIOS_SECRETO` solo se reexporta desde `git/mod.rs`; no cambia ninguna firma ajena a la tarea).
- Diluvio: cumple.
- Disfraz: cumple (c17-c20 se ponen rojos con mutantes; no descartan resultados).

## Alcance

Ficheros `.rs` del diff de la ronda 2: `git/guardar.rs`, `git/mod.rs`, `ciclo/mod.rs`,
`ciclo/operacion.rs`, `tarea/cuerpo.rs`, `i18n/catalogo/ciclo.rs`, `tests/ciclo.rs`. Sin
`#[wasm_bindgen]`, sin `unsafe`, sin cambios en `Cargo.toml` ni `Cargo.lock`: no hay limite JS-WASM
que revisar.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-172a-r2`, rama
  `feature/task-172-f3-14-parar-una-tarea-guardando-todos-su`, con `CARGO_TARGET_DIR` propio. El HEAD
  de la rama es `fb4657c1` (solo añade la peticion de revision); el codigo en `crates/` es el de
  `49b987ac`.
- `cargo test -p tc2 --lib -- ciclo git tarea`: 102 passed, 0 failed.
- `cargo test -p tc2 --test ciclo`: 25 passed, 0 failed.
- Mutantes (cada uno sobre el clon limpio y revertido con `git checkout`): A (quitar
  `DIRECTORIOS_SECRETO`) → `patrones_de_secreto` rojo; B (quitar `i.resultado = push.resultado`) →
  `c16` rojo; C (M6) → `c17` rojo; D (M8) → `c18` rojo; E (M15) → `c19` rojo; F (M16) → `c20` rojo.
  Seis de seis muertos.
- Sonda de IMP-4 (test temporal, borrado): `FALSO POSITIVO: src/secrets/mod.rs`.
- No ejecutado: `cargo fmt --check` y `cargo clippy` (la ronda verifica solo las correcciones);
  mutante sobre MEN-1; caso `denegada`.
- Clon borrado al terminar.

## Revisado sin hallazgos

- Llamadores: `auto` y `lote` no invocan `pausa` ni `reanudar` (grep vacio en `src/auto` y
  `src/lote`); `toma` llama a `git::reanudar` directamente. El cambio de resultado no les afecta.
- `Cuerpo::retomada` pasa a `Result`: sus tres llamadores (`ciclo/mod.rs:494` y `:527`,
  `ciclo/operacion.rs:264`) tratan el `Err`: `reanudar` falla cerrado y `pausa` reescribe la seccion.
- `pausa` con red caida sigue en ok con `push=pendiente` (exit 4, intencionado).
- Patrones de secreto: `casa` cubre `*` en cualquier posicion; las plantillas `.env.example`,
  `.env.sample`, `.env.template` y `*.pub` siguen excluidas; la comparacion es sin mayusculas.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/contrato.rs` (el contrato de `Resultado`: `rechazada` y `es_exito`), para IMP-5.
- `crates/tc2/src/ciclo/mod.rs` completo (`guardar_trabajo`, `paso_pausa`) y
  `crates/tc2/src/git/guardar.rs` (`guardar_todo`, lineas 123-187), para IMP-4 e IMP-5.
- Grep de llamadores en `crates/tc2/src/auto`, `crates/tc2/src/lote` y `crates/tc2/src/toma`.

## Estado tras la ronda 2 (orquestador)

- IMP-4 corregido en 32bf36c7: `secrets` pasa a `DIRECTORIOS_SECRETO_RAIZ` (solo cuenta en la raiz del repo); `src/secrets/mod.rs` ya no bloquea la pausa y `secrets/db.txt` en la raiz sigue parando (IMP-1 de la ronda 1). Test en `patrones_de_secreto`; mutante «raiz nunca» rojo.
- IMP-5 aceptado: que `pausa`/`reanudar` salgan con el resultado del push rechazado (3) aunque la fila se escriba es lo que pidio IMP-2 de la ronda 1: el trabajo no esta publicado y el codigo de salida tiene que decirlo; la linea lleva `publicado=no` y el diagnostico `TRABAJO_SIN_PUBLICAR` dice que hay que lanzar `actualizar-rama`. Ningun llamador (`auto`, `lote`) invoca pausa ni reanudar.
