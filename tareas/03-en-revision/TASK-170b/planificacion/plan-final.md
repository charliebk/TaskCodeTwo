# Plan — TASK-170b: autorrevision 4D exigida en review y Disfraz mas estricto (parte b de TASK-170)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 80 min

Senales: 6 ficheros de codigo (tarea/cuerpo.rs, revision/operacion.rs, revision/mod.rs, ciclo/mod.rs, git/mod.rs, hallazgos/mod.rs), esquemas/hallazgos.schema.json, catalogo i18n de revision y ADR F1-9; 3 capas (lector puro, puerta en la operacion, comprobacion con git en la orden); 5 criterios; +5 min sobre 75 por sacar el helper de git copiado en `ciclo`.

`Revisar::aplicar` es pura (revision/operacion.rs:2-4) y no tiene git, asi que la exigencia se parte en dos mitades:
1. **Lector puro** `Cuerpo::autorrevision_4d()` en tarea/cuerpo.rs junto a `retomada()` (:287): la ultima linea `- 4D — <sha>: ...` o `- 4D ronda K — <sha>: ...` de `## Autorrevision`, con el sha (hex minusculas, 7 a 64) y el N de `N tests mutados` (0 vale); una linea `- 4D` mal formada da `Err(linea)`.
2. **Puerta en `Revisar::aplicar`**, pura, antes del `match` de estado (:133), en `en-curso` y `en-revision`: si se exige y falta o no se lee, `Fallo::de_tarea("sin-autorrevision-4d", ...)` (como `resultado-sin-rellenar`); el sondeo de revision/mod.rs:235-239 ya la aplica antes de empujar.
3. **Cuando se exige**: `exige_autorrevision_4d(&cuerpo)` toma la ultima fila `approve` de `cuerpo.transiciones()` (:255) y la compara con `AUTORREVISION_4D_DESDE` con `distribucion::comparar` (unica comparacion de versiones); `Greater` o `Equal` exige; sin fila `approve` o version no semver, no.
4. **El sha es de la rama**: en `paso` (revision/mod.rs) tras el paso 3 (:243-260), antes de la seleccion y del push: `contiene(sha, refs/heads/<rama>)` y no `contiene(sha, origin/<base>)`; si no, `rechazada motivo=autorrevision-4d-fuera-de-rama` con `commit=` y `rama=`. Local (ya hubo `git::traer` en :231). Ancestro y no igual a HEAD: en tc2 `tarea.md` vive en la rama de estado (sin circularidad) y en proyectos 0.16 la anotacion crea un commit pero el sha citado sigue siendo ancestro.
5. **Hallazgos**: la ficha Disfraz (hallazgos/mod.rs:286-291) suma tests que no comprueban, comentarios que prometen y stubs; `validar_uno` (:805) rechaza con `severidad-bajo-minimo-4d` un hallazgo con `regla_4d` por debajo de la `severidad_minima` de su ficha, tras `id-repetido` (:844-852); el motivo entra en `MOTIVOS` (:95) en ese orden y en el `enum` de `rechazo.motivo` del esquema.
6. **Adenda a F1-9** (docs/adr/F1-9-formato-de-tarea-plan-y-especificacion.md): linea en la cabecera (:8-10) y seccion final: `## Autorrevision` pasa de opcional (tabla :277; RF-22 :444) a exigida en `review` para tareas con ultima fila `approve` >= `AUTORREVISION_4D_DESDE`; formato de la linea, regla del sha y N=0.

Orden: `git::contiene` (sacado de ciclo) -> lector -> puerta -> sha en `paso` -> hallazgos -> adenda.

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

- `Cuerpo::seccion` (:182) y `Cuerpo::transiciones()` (:255, unico lector de filas, con `fase` y `version`).
- `distribucion::comparar` y `version_valida` (unica comparacion de versiones).
- `Cuerpo::retomada()` como precedente de contrato (`Result<Option<_>, String>`, falla cerrado), no de codigo.
- `git::commit_de` + `git::es_ancestro`: hoy combinados solo en la closure `contiene` de `commit_disponible` (ciclo/mod.rs:660-664); **se saca a `git::contiene(g, dir, op, sha, referencia) -> Paso<bool>`** y la usan `ciclo` y `review` (sin segunda copia).
- `git::en_origin`, `rama_y_base`, `Fallo::de_tarea`, catalogo `revision`.
- `Regla4d::ficha().severidad_minima` como fuente de la severidad minima (sin lista fija).
- Tests: `md()` y `estado::prueba::{AHORA, ana, estado, motivo}`; `las_instrucciones_salen_del_validador` y `el_esquema_y_el_codigo_dicen_lo_mismo`; test de fichas (:2346).

**Se crea nuevo:** `Cuerpo::autorrevision_4d` y `Autorrevision4d { sha, mutados, ronda }` (nadie lee hoy la linea 4D en tc2); validador de sha corto haciendo publico `hex_minuscula` de `distribucion` (`git::es_sha` exige 40/64 y taskctl escribe 8); la constante `AUTORREVISION_4D_DESDE` y los motivos `sin-autorrevision-4d`, `autorrevision-4d-fuera-de-rama`, `severidad-bajo-minimo-4d`.

## Lo que el rol no cubrio

Solo arquitectura.
- C1: formatos raros de la linea (varias lineas desordenadas, sha en mayusculas, «1 test mutado», guion distinto) sin enumerar.
- C2: versiones reales en las filas `approve` de los pilotos sin medir.
- C3: si cambia el contrato (`hallazgos::VERSION = 3`) es suposicion (decision).
- C4: si RF-22 de REQUISITOS-FUNCIONALES.md necesita nota, sin mirar.
- Suposicion: en tc2 no hay orden que escriba `## Autorrevision` en la rama de estado; con la puerta activa, un proyecto sin la skill no podria cumplirla (dormida hasta 2.0.0; seguimiento aparte).

## Riesgos aceptados y que los contiene

- La columna `version` mezcla productos: taskctl escribe 0.16.x/0.20.0 y tc2 `crate::VERSION` (hoy 0.0.0). Con un umbral 0.x todas las tareas de taskctl quedarian bloqueadas. Lo contiene el umbral `2.0.0` (TASK-072); consecuencia aceptada: la puerta no se activa hasta publicar la 2.0.0 (las `2.0.0-rc.N` quedan por debajo).
- Comprobar solo presencia seria disfraz (riesgos de TASK-170): sha y N legibles, sha de la rama y no de la base, motivo propio por caso.
- Anotar la linea cambia el sha (riesgos de TASK-170): ancestro, no igualdad.
- Un sha de una ronda vieja sigue valiendo: es lo que piden los criterios.
- Partes de la misma rama: un sha ya fusionado en `develop` se rechaza por «no es de la base».
- El motivo nuevo cambia el prompt de CI: lo atan los dos tests de prompt, esquema y codigo.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- C1: `review_exige_la_autorrevision_4d` (revision/operacion.rs; fila `approve` 2.0.0: sin linea y sin `N tests mutados` dan `sin-autorrevision-4d`; con `0 tests mutados` pasa; mutaciones: sin puerta, exigir N>0); `autorrevision_4d_toma_la_ultima_linea` (cuerpo.rs; ronda 2 sobre ronda 1; `develop` como sha da `Err`; mutaciones: primera linea, sha no hex); `contiene_el_sha_de_la_rama_y_no_el_de_la_base` (repo temporal; commit de la base y sha inexistente dan `autorrevision-4d-fuera-de-rama`; mutacion: sin `!contiene(sha, origin/<base>)`).
- C2: `aprobada_antes_del_umbral_no_se_bloquea` (fila `approve` 0.20.0, 0.0.0 y sin fila: pasa; mutaciones: invertir la comparacion, exigir con `None`).
- C3: `severidad_bajo_minimo_4d_se_rechaza` (duplicacion MENOR rechazada; duplicacion IMPORTANTE y desviacion MENOR aceptadas; mutaciones: `==`, lista fija); test de fichas ampliado para Disfraz.
- C4: sin test (lo comprueba la revision).

## Lo que necesita decision de una persona

El checkpoint humano es obligatorio: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

- Umbral `AUTORREVISION_4D_DESDE` = `2.0.0` (recomendado).
- Sha ancestro de la rama (recomendado), no igual al ultimo commit.
- `severidad-bajo-minimo-4d` no sube `hallazgos::VERSION` (recomendado; valor nuevo en un enum de salida).
- Descartado: meter la comprobacion del sha dentro de `Revisar` (romperia su frontera pura).

Respuestas (2026-12-02): opcion recomendada en las tres, por la consigna de Carlos para la cadena del H7.

## Motivo para no trocear

Ya es la parte b del troceo aceptado por Carlos el 2026-12-02. Las dos mitades (puerta pura y comprobacion con git) dan un solo comportamiento en `review`; separarlas dejaria una puerta que solo mira presencia (el disfraz que la tarea evita). Hallazgos y adenda son pequenos.

## Criterios de aceptacion de la parte

- [ ] `review` sin la linea `- 4D — <sha>: ... N tests mutados` da `sin-autorrevision-4d`, y con un sha que no es de la rama da `autorrevision-4d-fuera-de-rama`, los dos antes del push (tests en `crates/tc2/src/revision/operacion.rs` y en git)
- [ ] la linea con N=0 se acepta, y quitar la puerta o exigir N>0 pone su test en rojo
- [ ] una tarea con la ultima fila `approve` anterior al umbral `2.0.0`, o sin version semver, no se bloquea
- [ ] una duplicacion declarada MENOR se rechaza con `severidad-bajo-minimo-4d`, que esta en `MOTIVOS`, en `crates/tc2/esquemas/hallazgos.schema.json` y en el prompt
- [ ] la ficha Disfraz nombra los tests que no comprueban, los comentarios que prometen y los stubs
- [ ] `git::contiene` es el unico sitio que combina `commit_de` con `es_ancestro` para validar un sha que viene de texto (lo usan `ciclo` y `review`)
- [ ] adenda a la ADR F1-9 escrita
- [ ] `cargo xtask verificar --perfil rapida` en verde
