## Enfoque propuesto
Duracion estimada: 50 min (de la rama abierta al cierre con merge; senales: ~8 ficheros de codigo (trait + 2 adaptadores + revision + auto + 2 catalogos + docs regenerados), 3 capas, 2 criterios, tarea simple con etiquetas extra)
1. Textos `QUE_IDENTIDAD` (i18n/catalogo/identidad.rs:95) y `QUE_PLAN` (catalogo/plan.rs:9), es y en, una linea, citando TC2_TOKEN_PERSONA y "en tu terminal, fuera del agente"; regenerar docs/referencia*.md con `referencia::markdown` (arquitectura, riesgos).
2. `Plataforma::url_pr(&self, pr) -> Option<String>` (plataforma/mod.rs:426) con impl en github.rs:405 y gitlab.rs:409, construida SOLO con la ruta del repo guardada en el adaptador, nunca desde `origin` (arquitectura; riesgos; orden de la persona).
3. `.con("url", ..)` al final de la linea en `review_en` (revision/mod.rs ~630) y "url" en la lista de auto/mod.rs:429; actualizar los comentarios de contrato (revision/mod.rs:44, auto/mod.rs:38-41).
Fuera de alcance: `finish` sin workflow de revision IA (pasa a TASK-209 segun el enunciado; arquitectura lo da por supuesto).

## Reutilizacion (Regla 4D)
- `NECESITA_TERMINAL` — i18n/catalogo/identidad.rs:99 — ya dice TC2_TOKEN_PERSONA y el terminal; se reutiliza su redaccion en los dos `QUE_` (arquitectura). Buscar todos sus usos antes de copiar la frase.
- `referencia::markdown` y test `cada_uso_tiene_su_que_y_nombre_unico` — referencia.rs:156 y tests/referencia.rs — regenera y valida la ayuda y los docs (arquitectura; riesgos).
- Lista de claves de `auto::review` — auto/mod.rs:429 — se extiende, no se crea otro parseo (arquitectura).
- Nuevo: `Plataforma::url_pr` — el trait solo devuelve el numero del PR y ningun adaptador lee `html_url`/`web_url` (verificado por grep del unificador: 0 resultados); `abrir_pr` y la rama `sin-cambios` (operaciones.rs:99-103) solo conocen el numero.
- Pendiente de buscar todos los `impl Plataforma` (github, gitlab, dobles de tests/plataforma*.rs): ningun rol los listo (hueco 4D).

## Desacuerdos entre roles, y como se resuelven
- Origen de la URL del PR — arquitectura: derivarla en un metodo del trait con lo que guarda cada adaptador / riesgos: pedirla a la API (`html_url`/`web_url`) o validarla con test en ambos adaptadores — gana arquitectura, con el test de riesgos — porque la API no cubre la rama `sin-cambios` (solo hay numero) y riesgos pide misma URL al repetir `review`; el miedo a URL mal formada (riesgos) se cubre con los tests por plataforma, no con la API.
- Ayuda en una linea — arquitectura: condensar en `QUE_` sin campo nuevo en `Entrada` / riesgos: el texto debe decir "en tu terminal, fuera del agente" (riesgo 4) y caber en una linea sin `{` ni `|` — gana la linea unica; el contenido obligatorio es el de riesgos — porque el test de referencia.rs:156 lo exige y no hay motivo para un mecanismo nuevo.
- Fallo al obtener la URL — arquitectura: `url_pr` devuelve `Option` / riesgos: nunca `error` ni deshacer tras abrir el PR — no hay choque: `None` emite `pr=N` sin `url=` (riesgos).
- Clave `url=` en errores con `con_pr` (revision/mod.rs:530) — arquitectura lo deja a decidir / riesgos no lo trata — recomendacion del unificador: solo en la linea de exito; los errores no llevan `url` (minimo, sin pieza nueva).
- Salida que falto: rol de rendimiento — no se lanzo (no hay etiquetas de rendimiento, WASM, workers ni 3D): no falta nada. Los dos roles del carril `fix` llegaron.
- Los dos roles no chocan en lo esencial: coinciden en la clave `url=` aditiva y al final. Aviso: ninguno miro el formato `--json` ni el tablero/lote como consumidores (solo lo nombra riesgos).

## Riesgos aceptados y que los contiene
- Filtrar credenciales de `origin` en la URL del PR (`https://usuario:token@host`, SSH) — riesgos (su riesgo 1, el unico daño irreversible) — la URL se construye con el host y la ruta guardados en el adaptador, jamas de `git::estado::url_origin` (revision/mod.rs:458); test que usa una `origin` con userinfo y exige que no aparezca en la salida.
- URL mal formada: `/pull/N` frente a `/-/merge_requests/N`, `.git`, GitHub Enterprise, GitLab con subgrupos — riesgos — test por plataforma; GitLab guarda el proyecto ya codificado (gitlab.rs:411): hay que decodificarlo, no pegarlo tal cual.
- Romper el parseo de la linea de `review` — riesgos — `url=` al final, claves existentes intactas, prueba de `auto` y de `--json`.
- Un `impl Plataforma` sin migrar rompe la compilacion — riesgos — `cargo build` y `cargo test` completos.
- Suposicion no verificada: GitHub y GitLab guardan lo bastante para la URL web; la `Base` de API (api.github.com) no es la web y GitHub Enterprise puede diferir — arquitectura — leer `Conexion` y los constructores; si falta el host web, es decision humana (abajo).
- Suposicion no verificada: `docs/referencia*.md` tienen test de deriva contra `referencia::markdown` — arquitectura; riesgos lo da por hecho (tests/referencia.rs) — ejecutar el test.
- Suposicion no verificada: nadie fuera de `auto` parsea la linea de `review` — riesgos — buscar el parseo en tablero y tests de `lote`.
- Suposicion no verificada: `origin` puede llevar credenciales — riesgos — solo importa si se usara; el diseño la evita.
- Sin cubrir: ayuda sobre CUANDO usar el terminal para otras ordenes (`aprobar`, `finish`) — ningun rol — se deja fuera; el criterio pide solo `ayuda identidad` y `ayuda plan`.

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; el segundo criterio usa 3 por el riesgo de credenciales):
- `tc2 ayuda identidad` y `tc2 ayuda plan`, en es y en, contienen "TC2_TOKEN_PERSONA" y "terminal" — contra el catalogo y `de_orden` — quitar la frase de un `QUE_` en un idioma lo pone rojo — arquitectura/riesgos.
- Docs de referencia en deriva con la ayuda — contra `referencia::markdown` y docs/referencia*.md — editar un `QUE_` sin regenerar lo pone rojo — riesgos.
- `url_pr` devuelve `https://<host>/<ruta>/pull/N` (GitHub) y `.../-/merge_requests/N` (GitLab con subgrupo y ruta decodificada) — contra los adaptadores con dobles — intercambiar el sufijo o dejar el `%2F` lo pone rojo — riesgos.
- `review` emite `pr=N url=...`, tambien en la rama `sin-cambios`, y `auto` sigue leyendo `pr` — contra `review_en` con la plataforma simulada — quitar `.con("url", ..)` o ponerlo antes de `pr` lo pone rojo — arquitectura/riesgos.
- Con `origin` = `https://usuario:token@host/org/repo.git` y con SSH, ninguna salida (texto ni `--json`) contiene `token`, `usuario:` ni `@` — contra un repo temporal con ese `origin` — derivar la URL de `url_origin` lo pone rojo — riesgos y orden de la persona.
- Si `url_pr` da `None`, `review` sigue en `ok` con `pr=N` y sin `url=` — contra un doble que devuelve `None` — convertirlo en `error` lo pone rojo — riesgos.

## Lo que necesita decision de una persona
- Aprobar el plan entero con `tc2 approve`: este plan no vale hasta entonces.
- Host web para la URL (GitHub Enterprise, GitLab propio) — arquitectura da por supuesto que lo guarda el adaptador. Recomendacion: si `Conexion` solo guarda la base de la API, derivar el host web quitando `api.`/`/api/v3`/`/api/v4` solo para los hosts conocidos (github.com, gitlab.com) y, para otros, devolver `None` (sin `url=`) antes que adivinar.
- Alcance de `finish` sin workflow — recomendacion: dejarlo en TASK-209 como dice el enunciado.

## Decisiones tomadas (modo automatico, con lo recomendado)

- url= solo en la linea de exito de review.
- Host web: solo github.com y gitlab.com; en otros hosts, None (sin url=) antes que adivinar.
- finish sin workflow queda en la TASK-209.
