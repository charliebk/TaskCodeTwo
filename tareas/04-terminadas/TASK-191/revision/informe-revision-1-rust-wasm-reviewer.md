# Informe de revision — TASK-191 (ronda 1)

- Commit revisado: d794be4415bcef3540e12a21dce220528b258058
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | crates/tc2/src/plataforma/deteccion.rs:105 | plan |
| MEN-2 | MENOR | corregido | crates/tc2/src/identidad.rs:554 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### MEN-1 — Mismo host de origin, cualquier puerto, sin lista

`host_api != host` compara solo el host: una `plataforma.api` en `git.empresa.com:<otro puerto>` se admite sin
lista local. Reproducido con el test propio (`detectar` con origin `https://git.empresa.com/o/r.git` y
api `https://GIT.empresa.com:8443/api/v4`, lista vacia: `Ok`; el propio test del diff lo fija). Es coherente
con "el host de origin", pero en un host compartido con otros servicios quien escribe en `develop` puede
apuntar a otro servicio del mismo host. Riesgo bajo y decision documentada; se deja constancia.

### MEN-2 — `conectar_produccion` traga el motivo del rechazo

`destino_de(...).map_err(|_| Consulta::NoConfigurada)`: con una api en otro host el usuario ve
"no configurada" y no el diagnostico `API_OTRO_HOST` con la variable `TC2_API_HOSTS`. Es el patron que ya
existia para los demas rechazos de deteccion (no es regresion); no hay fuga de token.

## Alcance

Ficheros del diff que casan: `plataforma/deteccion.rs`, `plataforma/credenciales.rs`, `plataforma/http.rs`,
`identidad.rs`, `init/inventario.rs`, `lib.rs`, `i18n/catalogo/plataforma.rs` y los tests. Sin cambios de firma
`#[wasm_bindgen]` ni de tipos que crucen un limite JS-WASM (el crate es nativo).

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-191-rev-rust\repo`, rama de la tarea, `CARGO_TARGET_DIR` propio
  dentro de esa carpeta.
- `cargo test -p tc2 --locked --lib deteccion`: 3 passed.
- `cargo test -p tc2 --locked --test identidad --test tablero`: 8 + 11 passed (incluye
  `la_api_en_otro_host_no_recibe_el_token`).
- No se ejecutaron fmt, clippy, wasm32 ni la suite entera (indicado por quien orquesta).
- Mutaciones sobre `deteccion.rs` (cada una restaurada despues):
  - M1: sustituir `*p == host_api || *p == autoridad` por `true` (lista que acepta todo): `la_lista_local_admite_otro_host` rojo.
  - M2: dejar solo `*p == host_api` (ignorar `host:puerto`): `la_lista_local_admite_otro_host` rojo.
  - M3: quitar la comprobacion `host_api != host`: `la_lista_local_admite_otro_host` y `falla_cerrado` rojos.
- Bordes (test temporal, descartado): api con `usuario@`, `https://git.empresa.com@evil.com/x`,
  `git.empresa.com.evil.com`, `evil.com:443/git.empresa.com`, IPv6 `[::1]`: todas rechazadas (`Base::nueva` ya
  rechaza `@` y `[`; la autoridad se mide tras el `//`). Mayusculas: se normalizan a minusculas en `autoridad()`
  y en `hosts_de`. Origin con puerto ssh (`ssh://git@git.empresa.com:2222/o/r.git`), scp con host en mayusculas
  y https con puerto 8443 con api en el mismo host: aceptados, correcto.
- Caminos sin `detectar`: `GitHub::nuevo`/`GitLab::nuevo` fuera de tests solo en `identidad.rs:468-474` y
  `init/inventario.rs:791-793`, ambos alimentados por un `Destino` de `detectar`; `Base::nueva` con la api de la
  config solo en `deteccion.rs` y `config/validar.rs` (validacion, sin red); `descarga.rs` usa `TC2_BASE_URL`, otra
  superficie. Los tres llamadores de `detectar` (`identidad::destino_de_url`, `inventario::plataforma`, y via
  `destino_de` board/review/lib) pasan la lista. Un trait `Credenciales` ajeno devuelve lista vacia (falla cerrado).
- `url.insteadOf`: `git ls-remote --get-url origin` lo aplica desde la config local/global de la maquina, no desde
  `origin/develop`; el repo no puede inyectarlo, asi que no abre el vector.

## Revisado sin hallazgos

Parseo de `TC2_API_HOSTS` (`hosts_de`), la propagacion por `Credenciales::hosts_api`, el orden en
`conectar_produccion` (credenciales antes que destino), `inventario::plataforma` (credenciales movidas antes de
`detectar`), mensaje i18n (es/en con las mismas variables) y la ausencia de peticiones antes del rechazo.

## Regla 4D

- Duplicacion: cumple (el `destino_de` de `ciclo/mod.rs:325` es otra funcion, sin relacion)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (los tests mutados se ponen rojos)

## Lecturas fuera del contexto permitido

- `crates/tc2/src/git/estado.rs` (url_origin, `--get-url`) y `crates/tc2/src/descarga.rs`: para comprobar el borde de
  `url.insteadOf` y los usos de `Base::nueva`.
