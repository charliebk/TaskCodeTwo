# Plan — TASK-169: Regla 4D: Textos, tests y fixtures

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 90 min

Senales: 10 criterios en unos 12 ficheros y tres capas: textos (`ci.yml`, CHANGELOG y titulo de TASK-027, catalogo i18n), codigo (`tarea/modelo.rs`, `roadmap/mod.rs`) y tests y fixtures (ciclo, config, revision, hallazgos, roadmap, seleccion, estimacion). Sin modulos nuevos; sin trocear; un commit por bloque, en este orden:

1. **Textos (105, 106, 107).**
   - `ci.yml:1-4`: la cabecera dice que F5-1 (TASK-041) entrego el reutilizable `verificacion.yml` para los proyectos y que este repo no lo usa para si mismo: sigue con `cargo xtask verificar` en la matriz hasta el relevo (arreglo de A11-06).
   - 106 (D1a): el titulo de `tareas/04-terminadas/TASK-027/tarea.md:3` y su linea de `CHANGELOG.md` (hoy :85) pasan a «F2-12 tc2 actualizar --cli y aviso de version nueva». BOARD e INDEX los regenera el siguiente `finish`.
   - `i18n/catalogo/plataforma.rs:208-209`: «(taskctl setup lo propone)» → «(tc2 init --aplicar-puertas la protege)» y su version inglesa (comprobado: `gitlab.rs:943-980`, `aplicar_puertas`, crea la rama protegida con `allow_force_push: false`).
2. **Codigo (111, 112).**
   - `Tarea::escribir` (`tarea/modelo.rs:700`, `:736`): un solo `fn linea(s: &mut String, clave: &str, valor: &str)` anidado en el metodo en lugar de las dos clausuras (hacian falta dos porque los `push_str` de `roles` y `estimacion` cortan el prestamo). Salida identica byte a byte.
   - `roadmap/mod.rs:449-461`: el `match` devuelve el motivo (`Ok(None)` → `"sin-zona"`, `Err(r)` → `r.motivo()`) y hay un solo `return Err(...)`. La cadena `roto(..).informe(NOMBRE).con("roto", motivo)` tambien esta en `zona_rota` (`:363-369`): helper privado `informe_roto(donde, motivo) -> Informe` para los tres sitios; `zona_rota` le anade su `commit`.
3. **Tests (108, 109, 110).**
   - 108: `config_de_la_base_o_suelo_a_nombre_de_la_orden` sale de `ciclo/mod.rs:484-524` a `tests/config.rs`, junto a `de_base_o_suelo_con_aviso_...` (`:371`), usando `Fixture::remoto_y_clon`, `Fixture::subir_a_develop` y el `fetch` como en `:406`, sin publicacion a mano. En `ciclo` queda la clausura `publicar` del test del umbral, ya sin copia.
   - 109: la mitad de config ya la resolvio TASK-160 (`CONFIG_REVISOR`, `revision.rs:51`). Los informes en linea de `revision.rs:330-333` y `:346-350` usan `pendiente()` y `rojo()` (`:430`, `:436`).
   - 110: `fn esquema() -> Value` local en `tests/hallazgos.rs` sustituye las cuatro cargas (`:96`, `:475`, `:737`, `:762`; la auditoria contaba tres). Precedente: `tests/config.rs:20-26`.
4. **Fixtures (113, 114).**
   - 113 (D3a): cada uno de los 10 `tarea.md` de `seleccion-taskcodetwo` conserva frontmatter completo, `## Objetivo` y `## Criterios de aceptacion`, byte a byte; se borra el resto. `tabla.md`, `rutas.txt` y `estratos.txt` no se tocan. La cabecera de `tests/seleccion.rs:4` dice que se conserva y que los originales estan en `tareas/04-terminadas/`.
   - 114 (D2a): los 21 `tarea.md` se quedan. `"pct"` se comprueba contra `estimacion::P80` (como `n_min` contra `N_MIN`, `estimacion.rs:53`); `"fuente"` se borra del JSON y su texto («poc-f1-17.py (TASK-075) ejecutada con python -I -B por t083-paridad.py») pasa al comentario de cabecera de `tests/estimacion.rs`.

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

- Se usan: `Fixture::remoto_y_clon` y `Fixture::subir_a_develop` (`tests/comun/mod.rs:97`, `:118`); `rojo()`, `pendiente()` y `CONFIG_REVISOR` (`tests/revision.rs`); `roto()` (`roadmap/mod.rs:143`), que el helper nuevo envuelve; `catalogo::todos()` y `catalogo_completo` (`i18n/mod.rs:336`); `estimacion::P80` (`estimacion/estimar.rs:23`); `tests/tarea.rs` y las suites que llaman a `.escribir(&` como red de 4D-111; `tabla.md` (oraculo dorado de TASK-085) como red de 4D-113.
- Nuevo: `esquema()` en `tests/hallazgos.rs` (el de `tests/config.rs` lee el esquema generado por codigo, no un fichero; solo un fichero carga `hallazgos.schema.json`, asi que no va a `comun`); `linea()` en `modelo.rs` (no hay otro emisor `clave: valor`: `git/estado.rs:394` es otro formato); `informe_roto()` en `roadmap` (unifica `:365-367`, `:452-454`, `:457-459`).

## Lo que el rol no cubrio

- Riesgos: si quitar secciones de un `tarea.md` de formato 1 hace que `tarea::leer` lo rechace (lo detectaria el test), y si `doctor`/`comprobar-repo` se quejan de que el titulo de TASK-027 ya no casa con el slug de su rama.
- Testing: la estrategia de abajo es la minima de este rol.
- Dominio: `PLAN-TASKCODE-2.md:191` sigue diciendo `taskctl actualizar --cli`; fuera de los 10 criterios.
- Fuera de alcance y sin tocar: `ci.yml:8` («con la 0.16 ...») y el JSON de `aceptado` en linea de `revision.rs:351` (necesita `"falta | algo"` para comprobar el escape del Markdown).

## Riesgos aceptados y que los contiene

- 4D-113, el fixture recortado deja de ser instantanea completa: hoy `seleccion` solo lee frontmatter, Objetivo y Criterios (`seleccion/orden.rs:535-547`, `:592-604`, `plan/heuristica.rs:92-126`); `tabla.md` no cambia y se compara entera (`seleccion.rs:207`); los originales siguen en `tareas/04-terminadas/`.
- 4D-114, el diluvio de ~44 KB no se reduce: esos 21 `tarea.md` son el unico registro de lo que leyo la PoC (el generador `t083-paridad.py` quedo fuera del repo, `tareas/04-terminadas/TASK-083/tarea.md:75`) y la estimacion los lee casi enteros (frontmatter, criterios, `## Transiciones`, `## Coste`, `estimacion.rs:446-448`). Sustituirlos romperia la cadena comprobable con la PoC.
- 4D-106 reescribe el titulo de una tarea terminada: no hay version publicada (todo el CHANGELOG esta bajo «## Sin publicar», `CHANGELOG.md:6`) y la linea sigue siendo el render del frontmatter. La rama de TASK-027 conserva su nombre.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- 4D-105: 0 tests (texto); grep de «llega con F5-1» vacio.
- 4D-106: 0 tests; `grep -rn "taskctl actualizar --cli" CHANGELOG.md tareas/04-terminadas/TASK-027` vacio y la linea del CHANGELOG igual al render del titulo.
- 4D-107: 1 test en `i18n/mod.rs`: ningun texto de `catalogo::todos()` contiene «taskctl» y `ARREGLO_RAMA_PROTEGIDA_GITLAB` contiene «tc2 init --aplicar-puertas». Mutante: volver a «taskctl setup lo propone».
- 4D-108: 0 tests nuevos (se traslada). Mutante: `config::de_base_o_suelo` devuelve el suelo con config que no vale → rojo en `tests/config.rs`. Grep de `de_base_o_suelo(` en `ciclo/mod.rs`: solo la llamada de produccion.
- 4D-109: 0 tests. Mutante: cambiar en el codigo la lectura de `falta=revision-ia`; `review_guarda_el_informe_de_la_revision_ia` sigue rojo con los helpers.
- 4D-110: 0 tests. Mutante: un cambio en `hallazgos.schema.json` que rompa la validacion (p. ej. exigir un campo nuevo en un hallazgo) pone rojos los tests que validan contra el esquema. (Nota del orquestador: el `required` de `$defs/respuesta` ya lo quito TASK-168; elegir otro.)
- 4D-111: 0 tests; mutante `": "` → `":"` en el helper pone roja la red existente.
- 4D-112: 1 test en `tests/roadmap.rs` junto a `zona_rota_no_bloquea_y_se_avisa` (`:122`): un ROADMAP sin marcas de zona da `roadmap rechazada motivo=roadmap-roto roto=sin-zona` (hoy nada comprueba `Ok(None)`). Mutante: esa rama con otro motivo.
- 4D-113: 0 tests; el test sigue verde y `git diff` de `tabla.md` vacio; mutante: quitar un criterio de un `tarea.md` recortado (TASK-046) → rojo; el test del tope (`seleccion.rs:213`) sigue verde.
- 4D-114: 1 asercion `assert_eq!(f64_de(&v["pct"]), estimacion::P80)`; mutante `pct` = 0.9 → rojo. `git diff` del JSON solo muestra `"fuente"`.

## Lo que necesita decision de una persona

- D1 (4D-106): A) corregir el titulo de TASK-027 y su linea del CHANGELOG a la vez (recomendada); B) no reescribir y cerrar como no corregido con motivo; C) solo el CHANGELOG (descartada: rompe la invariante).
- D2 (4D-114): A) los 21 `tarea.md` se quedan, `pct` contra `P80`, `fuente` al comentario (recomendada); B) especificaciones compactas con huella sha256 de cada original (mas codigo que el diluvio que quita); C) no tocar nada y documentarlo.
- D3 (4D-113): A) recortar a frontmatter, Objetivo y Criterios byte a byte, `tabla.md` sin cambios (recomendada); B) no recortar.
- Trocear (10 criterios): no.

## Respuestas de la persona (consigna 2026-11-26, reanudada 2026-11-28)

Carlos: «si necesitas respuestas usa la opcion recomendada» (2026-11-26), «arrancamos todas consecutivamente hasta terminar» (2026-11-28) y «terminando todas las tareas de ajuste 4d, terminamos todas las de H0» (2026-11-28).

- D1: A. D2: A. D3: A. Trocear: no.
