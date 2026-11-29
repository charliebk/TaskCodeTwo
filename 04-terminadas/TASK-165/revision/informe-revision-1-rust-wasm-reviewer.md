# Informe de revision — TASK-165 (ronda 1)

- Commit revisado: 1f8e2b84a1319003e5274ccd5dace6c358284383
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|

Sin hallazgos. Ninguna duplicacion ni disfraz real; los 35 candidatos 4D del aviso
son falsos positivos o ya estan unificados (ver `## Regla 4D`).

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Nota: la peticion nombra 6fecc2a como HEAD; el HEAD real de la rama es 1f8e2b8, que solo
anade la peticion de revision sobre 6fecc2a (sin cambios de codigo).

## Regla 4D

- Duplicacion: cumple. Candidatos del aviso: `crea`/`borra` ~ `con_efecto` (100 %) es falso positivo: `Accion::crea` y `Accion::borra` ya no existen (`grep` en `crates`: sin resultados), solo queda `plan_dato::Accion::con_efecto`; `motivo`/`orden` (100 %) son los dos builders de una sola definicion comun, no copias; `Accion`/`comun`/`aplicable`/`aplazar` de `init` y `desinstalar` que se listan como "parecidos" son ya los alias `type Accion = plan_dato::Accion<..>` y la unica `impl Paso` generica; `texto` de `Decision` (init, desinstalar, plan_dato::Decision) es el trait que delega, y `Estado::texto` esta en un solo sitio (`recursos.rs`); `Extra` de init y de desinstalar tienen campos distintos (propuesta/diagnostico/faltan frente a sha/bloquea), no se solapan; `Efecto` son dos enums de efectos distintos; `Extra` de `estado/prueba.rs` y `aviso_de_hook` de `verificacion/ejecutar.rs` son de otro dominio. Residuo fuera de las tareas 4D-75..80 y sin cambio de comportamiento: `Hecho::salida_en` y `Accion::linea/json` siguen escritos en `init` y en `desinstalar`, pero con textos y claves propios.
- Desviacion: cumple. El unico cambio de visibilidad es `init::Efecto` de `pub(crate)` a `pub`, necesario para el `pub type Accion` (lint de tipo privado en interfaz publica); sin cambios de contrato en las lineas `accion` (el orden de claves `motivo, orden, sha` se conserva y lo cubren los tests).
- Diluvio: cumple. Un trait (`plan_dato::Decision`) con dos constantes y un metodo, un struct generico y un `Extra` por orden sustituyen a dos structs duplicados; no se anade capa nueva.
- Disfraz: cumple. Cada test nuevo o tocado se pone en rojo con su mutante (ver `## Reproduccion`).

## Alcance

Ficheros del diff que casaron con `**/*.rs`: `crates/tc2/src/desinstalar/{maquina,mod,proyecto}.rs`, `crates/tc2/src/doctor/{mod,plataforma,recursos}.rs`, `crates/tc2/src/init/{aplicar,inventario,mod}.rs`, `crates/tc2/src/plan_dato.rs`, `crates/tc2/src/recursos.rs`, `crates/tc2/tests/init.rs`.

Limite JS-WASM: sin cambios. El proyecto es un CLI nativo (`tc2`); el diff no toca firmas `#[wasm_bindgen]` ni tipos que crucen el limite, y no hay objetivo `wasm32` que construir.

## Reproduccion

- Clon: `git clone --branch fix/task-165-regla-4d-init-desinstalar-y-doctor` en `C:\Users\nullcad2025\AppData\Local\pruebas-claude\TaskCodeTwo\task-165-r1\clon`, `CARGO_TARGET_DIR=...\task-165-r1\target`; HEAD 1f8e2b8. Los mutantes se aplicaron solo en el clon y se revirtieron con `git checkout`; el repo original solo recibe este informe.
- `cargo fmt --all --check`: limpio (exit 0).
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: sin avisos (exit 0).
- Suite, una vez: `cargo test --workspace --no-fail-fast --locked`: **934 pasados, 0 fallidos, 13 ignorados, 51 suites** (exit 0).
- Mutantes propios (cada uno contra los tests que cubren la linea; todos ROJO salvo indicacion):
  - 4D-78, M1: `externo(format!("refs/heads/{r}"))` (se pierde la causa de git): ROJO `init::fallo_al_publicar_un_solo_envoltorio`.
  - 4D-78, M1b: se restituye el doble envoltorio `FALLO_AL_APLICAR` en `ramas_raiz`: ROJO el mismo test (cuenta `no se pudo crear` = 1).
  - 4D-80, M3: `de_roles` sin `.chain(&r.revision.agente)`: ROJO `doctor::recursos::tests::de_roles_ordena_skills_agentes_y_lanzador`.
  - 4D-77, M5: `avisos_de_hooks` devuelve vacio: ROJO `desinstalar::tests::avisos_de_hooks_uno_por_hook_que_nombra_tc2` y `--test desinstalar hooks_nunca_se_editan_y_se_avisa`.
  - 4D-79, M4: `develop = None` en `doctor/plataforma.rs`: ROJO `--test doctor` (`capacidades_por_plan_en_las_dos_plataformas`, `nulos_y_403_parciales_no_dan_nada_por_bueno`). M4b: `de_checks` descartado en el `if let`: ROJO (`checks_sin_publicar_o_no_obligatorios`, `nulos_y_403_...`).
  - 4D-75/76, M2: `comun` sin las claves `mas` (se pierde `sha=`): ROJO `plan_dato::tests::comun_lleva_motivo_orden_y_las_claves_de_la_orden` y `--test desinstalar rama_de_estado_adelantada_avisa_con_el_sha`.
  - 4D-75, M6: `aplazar` sin fijar `motivo`: ROJO `plan_dato::tests::rechazar_aplaza_las_aplicables` y `corta_en_el_primer_fallo`.
  - 4D-80, M7: `Estado::texto` con `Aviso => "no-comprobado"`: ROJO `doctor::recursos::tests::la_linea_de_un_recurso` y `--test doctor` (3 tests).
- Un intento de mutante M5 (`.iter().take(0)`) no compilo; se rehizo como `[..0]` (arriba).

## Revisado sin hallazgos

- `plan_dato::Accion<D, E, X>`: `nueva`/`con_efecto`/`motivo`/`orden`, `comun` (el `concat` de motivo, orden y claves de la orden conserva el orden de claves anterior de ambas ordenes), `impl Paso` generico (`APLICA`/`PENDIENTE`) y `Hecho<A>` equivalen a las copias que sustituyen; `Default` en `Efecto::Ninguno` mantiene el valor inicial de `nueva`.
- `init::Extra` y `desinstalar::Extra` (`pub(crate)`): todos los usos (`a.extra.diagnostico`, `faltan`, `propuesta`, `sha`, `bloquea`) se actualizaron y el bloqueo de `desinstalar` (`extra.bloquea` + `rechazar`) sigue cubierto por la suite.
- `ramas_raiz` (4D-78): `FALLO_AL_APLICAR` lo pone una sola vez `init`; la causa de git (`pre-receive hook declined`) llega a stderr y lo que sigue queda `pendiente motivo=no-aplicada`; el test crea el rechazo con un gancho `pre-receive` real en un remoto bare.
- `doctor/recursos.rs::de_roles`: orden skills (diseno, implementacion, revision), agentes de las tres fases y lanzador de revision, igual al anterior; sin asignaciones nuevas en un camino caliente.
- `doctor::Estado` reexportado de `recursos::Estado`: mismo orden de variantes (`Falla < Aviso < NoComprobado < Ok`) y mismos textos; la conversion manual de `hallazgo` desaparece sin cambiar la salida.
- Sin `unwrap`/`expect`/`panic!` nuevos fuera de tests; sin `unsafe`; sin dependencias nuevas; sin `#[allow]` nuevos.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/desinstalar/texto.rs` (`hooks_con_tc2`): para confirmar que el ayudante nuevo consume la misma funcion que antes y que su test ejercita ambos formatos de comando.
- `crates/tc2/src/plan_dato.rs` (`externo`) y `crates/tc2/src/init/aplicar.rs:185-265`: para ver donde envuelve `FALLO_AL_APLICAR` y comprobar que no queda un segundo envoltorio.
- `crates/tc2/tests/desinstalar.rs`, `crates/tc2/tests/doctor.rs`, `crates/tc2/tests/plataforma.rs`: solo para elegir y ejecutar los tests que cubren cada mutante.
