# Plan — TASK-055c: finish exige Regla 4D en el ultimo informe de revision (parte c de TASK-055)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 80 min

Senales: 2 ficheros de produccion y el catalogo; adaptar las fixtures de `tests/terminar.rs` y dos unitarios de `Terminar` (el camino verde pasa a necesitar informe); verificacion rapida ~30 min.

**Cuando existe el informe guardado (verificado).** Solo lo escribe `tc2 review`: antes del push el del head anterior (`revision/mod.rs:281-293`) y despues del push (`revision/mod.rs:323-331`), con `plataforma.revisor_id` y el check `revision-ia` terminado. La CI no escribe en la rama de estado (`revision/guardar.rs:9-10`). `finish` ya depende del revisor IA (sin `revisor_id`, `puertas-sin-origen`; solo mergea con `revision-ia` en verde): ese bloqueo es previo a esta parte. Lo que esta parte anade es de orden: con una sola ronda no hay informe guardado y `finish` sale `regla-4d-sin-informe`; se arregla relanzando `tc2 review TASK-NNN` (el push sale `sin-cambios`, lee el check terminado y lo guarda). El rechazo lleva `arreglo=tc2 review TASK-NNN` (precedente `revision/mod.rs:256`).

**Forma:**
1. `revision/guardar.rs` (dueno de `CARPETA` y de las rutas): `ruta_json` y `ruta_md` (:60-66) pasan por una sola `fn ruta(id, sha12, ext)` privada. Nueva `pub(crate) fn informes_de_ultima_ronda(estado: &dyn Estado, id: &str) -> Result<Vec<String>, Fallo>`: filtra `Estado::rutas()` por `{id}/{CARPETA}/revision-ia-*.json`, los lee con `leer_varios` (`estado/lectura.rs:24`), los deserializa como `InformeTarea` (campo `ronda`, `hallazgos/mod.rs:1909`) y devuelve los `.md` hermanos de la ronda mas alta (un `.md` ausente cuenta como `""`). Empate de ronda (una ronda `ligera` no sube la ronda, :1926-1928): se devuelven y exigen todos. Un JSON ilegible no cuenta.
2. `ciclo/operacion.rs`, `Terminar::aplicar` (:249-266), tras el control de `## Resultado`: vector vacio -> `Fallo::de_tarea("regla-4d-sin-informe", ...)`; algun `.md` con `!hallazgos::regla_4d_completa(md)` -> `Fallo::de_tarea("regla-4d-sin-seccion", ...)`. `terminada` sigue en `Ok(vec![])` antes de leer nada.
3. `i18n/catalogo/ciclo.rs`: `REGLA_4D_SIN_INFORME` y `REGLA_4D_SIN_SECCION` (es/en, con `{id}`, «vuelve a lanzar tc2 review {id}»). `finish` anade `arreglo=` con `estado::con_arreglo` solo para esos dos motivos.
4. `terminar/mod.rs`: sin otro cambio (ya ejecuta `Terminar` en seco antes de conectar, :75-78).
5. Criterio 3: `GuardarRevision::aplicar` ya compara cada ruta (`guardar.rs:103-107`); solo se anade el test.

**Dependencias:** `ciclo::operacion` -> `revision::guardar` -> `estado`, `hallazgos`, `tarea`; ni `revision` ni `hallazgos` importan `ciclo` (sin ciclo entre funciones). A nivel de modulo el grafo ya tiene ciclos (`revision` -> `toma` -> `tablero` -> `ciclo`); se anade la arista `ciclo` -> `revision`, aceptada (ubicacion fijada por el plan de 055a; evita duplicar rutas).

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

- `Estado::rutas()`, `leer()`, `leer_varios()` (`estado/lectura.rs:17-27`); `InformeTarea` (`hallazgos/mod.rs:1899-1922`); `regla_4d_completa` (:2031), que localiza el titulo en el `.md` entero; `Fallo::de_tarea`, catalogo `ciclo`, `estado::con_arreglo`, `CARPETA` y el formato de ruta de `guardar.rs`.
- Tests: `EnMemoria::de_rutas`, `estado`, `md`, `motivo` (`estado/prueba.rs:76-114`), `InformeTarea::nuevo(...).markdown()` para fabricar `.md` validos, y `en_revision`, `en_revision_con_hueco`, `Nada`, `Fixture::cambiar_estado` de `tests/terminar.rs`.
- No se usa `Cuerpo::leer`/`seccion` a proposito: `regla_4d_completa` ya corta por el titulo (pasar por `Cuerpo` seria diluvio).

**Se crea nuevo:** `informes_de_ultima_ronda` (no hay lector de informes guardados: `revision-ia-` solo aparece en `guardar.rs`); `fn ruta` (unifica las dos rutas en vez de copiarlas en el lector); dos textos de catalogo.

## Lo que el rol no cubrio

- Riesgos y dominio sin rol propio.
- Sin revisar si «informe de la ronda mas alta», sin comprobar que sea del head que se mergea, es la semantica correcta del criterio 2 (suposicion; la puerta `revision-ia` del head sigue en `finish`).
- Criterios 1 a 3 cubiertos por la forma y las pruebas; el 4 se ejecuta.

## Riesgos aceptados y que los contiene

- Tarea con una sola ronda rechazada aunque este en verde (arquitectura): `arreglo=tc2 review TASK-NNN` en el rechazo (decision 1).
- La ronda mas alta guardada puede no ser la del head que se mergea (arquitectura): la puerta `revision-ia` en verde del head sigue en `finish`; esta parte exige que exista la seccion.
- `InformeTarea` con `deny_unknown_fields`: un JSON de version futura no cuenta (arquitectura): falla en cerrado y relanzar `review` lo reescribe.
- Ciclo nuevo a nivel de modulo `ciclo` <-> `revision` (arquitectura): sin ciclo entre funciones.
- Los tests de `finish` dejarian de llegar a la puerta (arquitectura): `en_revision` gana un informe valido; `en_revision_con_hueco` sigue sin el.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- Criterio 1: unitario `terminar_exige_regla_4d` en `ciclo/operacion.rs` (Resultado relleno y sin informes: `regla-4d-sin-informe`; mutacion: `Ok` con vector vacio) e integracion `finish_sin_informe_rechaza_sin_merge` en `tests/terminar.rs` (plataforma `Nada`; `motivo=regla-4d-sin-informe`, `arreglo=tc2 review TASK-001`, rama de estado intacta; mutacion: quitar el control).
- Criterio 2: unitario `ultima_ronda_por_ronda_no_por_nombre` en `revision/guardar.rs` (dos JSON con sha12 en orden contrario a sus rondas y un empate; mutaciones: elegir por nombre, el primero o el ultimo, comparar con `<`); en `terminar_exige_regla_4d`, ronda vieja sin seccion y la ultima con ella pasa, y la ultima sin seccion o sin `- Diluvio:` da `regla-4d-sin-seccion` (mutaciones: solo el titulo, solo el primer `.md`).
- Criterio 3: unitario `aplicar_republica_md_antiguo` en `revision/guardar.rs` (JSON igual y `.md` sin la seccion dan un `Cambio`, el del `.md`; mutacion: comparar solo el `.json`).
- Adaptacion: `en_revision` gana un informe valido; `terminar_solo_desde_en_revision` y el caso relleno de `terminar_exige_resultado` usan `EnMemoria::de_rutas` con informe.

## Lo que necesita decision de una persona

El checkpoint humano es obligatorio: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

1. Tarea con una sola ronda: recomendado fallar en cerrado con `arreglo=tc2 review TASK-NNN`. Alternativas descartadas: exigir la seccion solo si hay informe (vacia el criterio 1); que `finish` guarde el informe antes de mergear (mas grande; tarea aparte si se quiere).
2. Repo sin API de Anthropic: `finish` ya esta bloqueado por la puerta `revision-ia` desde antes; no es alcance de 055c, a tener en cuenta en el piloto.

Respuestas (2026-12-02): 1) opcion recomendada, por la consigna de Carlos para la cadena del H7 en automatico; 2) se anota en el `## Resultado` para Carlos.

## Motivo para no trocear

Ya es la parte c de un troceo. El lector, el control en `Terminar` y la adaptacion de las fixtures entran juntos (sin adaptar `en_revision` los tests de `finish` se ponen rojos). De los 80 min, ~30 son la verificacion rapida.

## Criterios de aceptacion de la parte

- [ ] Sin `TASK-NNN/revision/revision-ia-*.json` en la rama de estado, `tc2 finish` sale `rechazada motivo=regla-4d-sin-informe` con `arreglo=tc2 review TASK-NNN`, sin conectar ni mergear (unitario `terminar_exige_regla_4d` en `crates/tc2/src/ciclo/operacion.rs` e integracion `finish_sin_informe_rechaza_sin_merge` en `crates/tc2/tests/terminar.rs`)
- [ ] Si el informe de la ronda mas alta (o cualquiera empatado en ella) no tiene `## Regla 4D` o le falta alguna D, sale `rechazada motivo=regla-4d-sin-seccion`; si una ronda anterior no la tiene y la ultima si, pasa (test con dos informes cuyos sha12 van en orden contrario a sus rondas)
- [ ] Una tarea ya `terminada` sigue dando `Ok(vec![])` sin leer informes, y `resultado-sin-rellenar` no cambia
- [ ] Las rutas `revision-ia-<sha12>.{json,md}` salen de una sola funcion en `crates/tc2/src/revision/guardar.rs`, usada por quien escribe y quien lee
- [ ] Repetir `tc2 review` republica el `.md` con la seccion (test `aplicar_republica_md_antiguo` sobre `GuardarRevision::aplicar`)
- [ ] `cargo xtask verificar --perfil rapida` en verde
