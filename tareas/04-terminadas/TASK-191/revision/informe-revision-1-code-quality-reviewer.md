# Informe de revision — TASK-191 (ronda 1)

- Commit revisado: d794be4415bcef3540e12a21dce220528b258058
- Revisor: code-quality-reviewer (agente independiente, pase generico)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/identidad.rs:554 (aviso en crates/tc2/src/tablero.rs:849 y catalogo/tablero.rs:48) | implementacion |
| MEN-1 | MENOR | aceptado | crates/tc2/tests/init.rs:62-76 | implementacion |
| MEN-2 | MENOR | aceptado | docs/referencia.md (sin mencion de TC2_API_HOSTS) | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### IMP-1 — `board` (y `espejo`, `metricas`) tragan el motivo y el aviso manda en la direccion equivocada

`identidad::conectar_produccion` hace `destino_de(...).map_err(|_| Consulta::NoConfigurada)?`: el
`Informe` con `API_OTRO_HOST` (el unico mensaje que dice que hacer, `TC2_API_HOSTS`) se descarta.
Lo que ve la persona con `tc2 board` es `plataforma=no-configurada` y el aviso
`AVISO_PLATAFORMA_NO_CONFIGURADA`: "no se reconoce la plataforma de origin; configura la clave
plataforma o usa --sin-plataforma". Tras N2 eso ya no es cierto en este caso: la clave `plataforma`
SI esta configurada (es justo lo que se rechaza) y el consejo la manda a tocar la clave, no a declarar
el host en la maquina. Es la orden mas usada, y quien tenga un GitHub Enterprise con la API en otro
subdominio (caso que la adenda de F1-13 cita) se queda sin pista.

Reproduccion: clon propio en la rama; `cargo test -p tc2 --test tablero board_con_la_plataforma` pasa
(1 passed) y su primer tramo afirma justo ese estado (`"plataforma":"no-configurada"`, mock sin
peticiones), es decir, el rechazo funciona pero el unico texto que llega a la persona es el aviso
generico (leido en `tablero.rs:849-851`; no he capturado la salida en texto de la CLI, solo el JSON del
test). `espejo.rs:83-86` hace lo mismo con `ESPEJO_SIN_PLATAFORMA`. Correccion sugerida: distinguir el
motivo (p. ej. `Consulta::NoConfigurada` con el diagnostico o un valor `api-otro-host`) o, como minimo,
que el aviso de board nombre `TC2_API_HOSTS`. No he verificado la salida de `doctor` (su camino pasa por
`Consulta::de_fallo`, `doctor/plataforma.rs:266`); `init` si conserva el motivo (`motivo_de_deteccion`
lo deriva de la clave del mensaje: `api-otro-host`).

### MEN-1 — Los tests de `init` ya no ejercitan el rechazo

`sin_token()` y `con_token()` declaran `127.0.0.1` para todos los tests de `init`. No es relajacion
indebida (los mocks viven en 127.0.0.1 y `origin` es un host inventado; el rechazo si se prueba en
SEG-11 e `identidad`/`tablero`), pero ningun test de `init` pone rojo un `&credenciales.hosts_api()`
mal cableado en `inventario.rs:773-778` que aceptase todo, ni cubre `motivo=api-otro-host` en la linea
`pendiente`. Un caso negativo en `init` (sin lista) lo cerraria. El criterio 1 pedia ademas el mock en
`tests/plataforma.rs`; esta en `identidad.rs`/`tablero.rs`, con el mismo efecto.

### MEN-2 — Documentacion para la persona

`TC2_API_HOSTS` solo aparece en las adendas de F1-13 y F1-8 y en el mensaje de error; `docs/referencia.md`
y `docs/guia.md` no mencionan ninguna variable de entorno (tampoco `TC2_TOKEN_*`), asi que no hay un
sitio de usuario donde buscarla. Aceptable si se asume que el mensaje la nombra, pero IMP-1 hace que en
`board` ni eso ocurra. Las adendas de los ADR son ciertas y coinciden con el codigo (host de origin
con cualquier puerto, lista `host` o `host:puerto`, sin excepcion para el bucle local; verificado en
`deteccion.rs`).

## Lo comprobado sin hallazgo

- Mensaje `API_OTRO_HOST`: cierto (`{api}` es `host:puerto` sin esquema, `{host}` el de origin) y dice
  que hacer, con un ejemplo valido (`TC2_API_HOSTS=127.0.0.1:18765`; `hosts_de` acepta ese formato).
- Elusion de la comparacion: `Base::nueva` solo admite `[A-Za-z0-9.-]` en el host, asi que `@`
  (`https://origin@evil/`), `[`IPv6`]` y esquemas raros ya se rechazan antes; `autoridad()` no es
  eludible por userinfo. Mayusculas: ambos lados en minusculas.
- Tests relajados: `identidad.rs` (`entorno()` con `.con_hosts_api("127.0.0.1")`) y `init.rs` solo
  declaran el host del mock; `tablero.rs` ademas anade un tramo negativo previo. Siguen probando lo
  mismo que antes. El test unitario `la_lista_local_admite_otro_host` cubre puerto distinto, host de
  origin en la lista y lista vacia.
- SEG-11: `casos.json` (superficie `credenciales`, activo A5), el test `la_api_en_otro_host_no_recibe_el_token`
  comprueba rechazo `identidad rechazada motivo=plataforma`, `s.recibidas().is_empty()`, cache sin crear
  y control positivo con la lista (1 peticion, `identidad ok ...`). `cargo test -p tc2 --test identidad`:
  8 passed; `--lib deteccion`: 3 passed (clon propio, commit 41b61d1a, que solo anade la peticion).
- `destino_de` de `identidad.rs` y el de `ciclo/mod.rs` comparten nombre pero hacen cosas distintas
  (destino de plataforma frente a persona asignada): no es duplicacion.

## Regla 4D

- Duplicacion: cumple (la lista local vive con las credenciales, un unico `hosts_de`/`autoridad`).
- Desviacion: cumple (todo el diff es N2 y su prueba; el cambio de `SUPERFICIES`/`ACTIVOS` del catalogo es necesario).
- Diluvio: cumple (un metodo de trait con valor por defecto y una funcion de parseo).
- Disfraz: cumple en el codigo; ver MEN-1 para la cobertura de `init`.

## Lecturas fuera del contexto permitido

- crates/tc2/src/plataforma/{deteccion,http,credenciales}.rs, identidad.rs, tablero.rs, espejo.rs, init/inventario.rs, doctor/plataforma.rs, i18n/catalogo/{plataforma,tablero}.rs y los tests identidad/tablero/init: necesarios para juzgar el mensaje, la eludibilidad y el motivo mostrado.
- docs/referencia.md y docs/guia.md: para comprobar la documentacion de usuario.
