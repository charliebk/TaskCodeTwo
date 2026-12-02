# Informe de revision — TASK-057a (ronda 1)

- Commit revisado: d4ad2f952b7d66fb7ce6f657a532c230edb4e8f7
- Revisor: rust-wasm-reviewer (agente independiente, sonnet)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | crates/tc2/src/release/mod.rs:88 | implementacion |
| MEN-2 | MENOR | aceptado | crates/tc2/src/release/changelog.rs:177 | implementacion |
| MEN-3 | MENOR | aceptado | crates/tc2/src/release/changelog.rs:285 | implementacion |
| MEN-4 | MENOR | aceptado | crates/tc2/src/release/changelog.rs:277 | plan |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Verificacion en un clon propio de dfb4f5a0: `cargo build -p tc2 --examples` en verde; `--lib -- release:: estado:: config::` 48 pasan; `--test release` 11, `--test terminar` 6, `--test config` 11, todas en verde. Sin CRITICO ni IMPORTANTE.

**MEN-1.** La convergencia del paso 2 de `release` (tag ya puesto sin seccion en el CHANGELOG, `changelog=escrito` por esa via) no tiene test: solo se recorre con la seccion ya escrita (`sin-cambios`). Mutante: en `crates/tc2/src/release/mod.rs:88-90` sustituir las notas del paso 2 por `Vec::new()`; `cargo test -p tc2 --test terminar ciclo_release` sigue en verde (1 passed). El plan lo preveia (prueba 9); la autorrevision movio el codigo del paso 2 a esta parte pero no su test. Es justo el camino de recuperacion si la transaccion falla tras el tag.

**MEN-2.** `es_de` compara por igualdad exacta del primer token (`t == tag`), asi que v0.1.1 frente a v0.1.10 y los prefijos se distinguen bien (probado con un test temporal: con `## v0.1.10` presente, `v0.1.1` se inserta; CRLF, `## v0.1.0` sin fecha y `###` se tratan bien). Pero el test `seccion_presente_no_cambia_nada` solo prueba el sentido tag-nuevo-mas-largo (`v0.1.0-rc`); el mutante `t.starts_with(tag)` en `changelog.rs:177` sobrevive (4 passed). Falta el caso inverso (existente `v0.1.10`, nuevo `v0.1.1`).

**MEN-3.** Duplicacion (candidato 4D «notas ~ hallazgos/ronda.rs `rutas`, plan/roles.rs `etiquetas`»): real, es el helper de test `fn(&[&str]) -> Vec<String>` de tres lineas sin logica; ya hay mas de diez copias (alta.rs:757, ronda.rs:411, roles.rs:223, heuristica.rs:335, dominios.rs:136, lote.rs:322, grafo.rs:378, metricas/mod.rs:333...), sin helper comun. Esta tarea anade una mas en `changelog.rs:285`. Lo clasifico MENOR y no IMPORTANTE porque no introduce el patron, es de tests y unificar toca ~11 ficheros ajenos; si se prefiere la lectura estricta de la Regla 4D, subirlo a IMPORTANTE y abrir tarea de limpieza con un helper comun de tests. Los demas candidatos por nombre (`nueva`, `nombre`, `anotacion`, `exige_red`, `aplicar`, `publicar`) son implementaciones del trait `Operacion` o homonimos de otro dominio, no duplicacion.

**MEN-4.** `publicar` usa `Contexto::nuevo(.., None)` (sin generador de `ROADMAP.md`, como `estimacion`). Si hay operaciones pendientes de otras ordenes, la transaccion las reaplica y publica (`estado/transaccion.rs`, bucle de `pendientes`) pero no regenera `ROADMAP.md`, que queda desfasado hasta la siguiente transaccion que si lo regenere. Leido en el codigo, sin reproducir de extremo a extremo; tiene precedente en `estimacion/mod.rs:224` y se corrige solo en la siguiente escritura. El plan lo decidio asi («sin regenerar `ROADMAP.md`»), de ahi el origen `plan`.

Preguntas del encargo, resueltas: (1) deteccion de seccion presente, ver MEN-2, sin confusion real; (2) transaccion de estado fallida tras el tag: `con_changelog` devuelve el informe de la transaccion (sin red, `exige_red`, nunca pendiente), el tag y el merge ya estan, y repetir cae en el paso 2 que escribe la seccion; no queda nada incoherente (ver MEN-1 por el test que falta); (3) operacion sin TASK-NNN: la transaccion la acepta (la release de extremo a extremo pasa), `CHANGELOG.md` no esta en el catalogo, el lector de tareas lo ignora (test anadido en `estado/tareas.rs`) y `ruta_valida` de la rama de estado lo admite; (4) reserva en config: correcta y con test (`tareas/Changelog.md` sin distinguir mayusculas), solo para `tareas/CHANGELOG.md`, no toca el de la raiz; texto y schema coherentes.

## Regla 4D

- Duplicacion: MEN-3 (helper de test; el resto cumple, reutiliza `estado::transaccion`, `Operacion`, `notas_release`, `fecha::hoy`)
- Desviacion: cumple (la convergencia del paso 2 adelantada esta declarada en la autorrevision; su test falta, MEN-1)
- Diluvio: cumple
- Disfraz: cumple (el acceso denegado no se dio; ningun `unwrap` ni `panic` en codigo nuevo)

## Lecturas fuera del contexto permitido

ninguna

Veredicto propuesto: aprobada-con-correcciones (solo MENOR; ninguno bloquea).

## Decisiones (orquestador)

- MEN-1: aceptado aqui; es el criterio 3 de TASK-057b (tag puesto a mano y sin seccion, release la escribe), que lo cubre.
- MEN-2: aceptado: la deteccion es correcta (igualdad exacta del token); falta el caso inverso v0.1.10 frente a v0.1.1 en el test. Ciclo corto.
- MEN-3: aceptado: el helper de test &[&str] -> Vec<String> ya tiene mas de diez copias en el repo; unificarlo es una tarea de limpieza aparte.
- MEN-4: aceptado: publicar no regenera ROADMAP.md, igual que estimacion; el ROADMAP se pone al dia en la siguiente escritura que lo regenere.
