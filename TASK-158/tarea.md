---
formato: 2
id: "TASK-158"
titulo: "Regla 4D: Soporte de tests unitarios"
tipo: "fix"
sprint: 0
etiquetas: ["regla-4d"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-158-regla-4d-soporte-de-tests-unitarios"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: 26530926
tokens_revision: 10920040
creado: "2026-11-26"
actualizado: "2026-11-27"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

un solo Doble de plataforma, carpeta temporal y AHORA/ana en git::prueba o estado::prueba. (docs/auditoria-4d-2026-11-25.md, ola 8)

## Criterios de aceptacion
- [ ] 4D-29 (Duplicacion IMPORTANTE, crates/tc2/src/plataforma/prueba.rs:18) corregido y comprobado contra el informe: Parcial, inesperada y Doble (unas 70 líneas) son copia casi literal de crates/tc2/tests/comun/plataforma.rs:15-89, introducida por TASK-148f. Ya hay precedente de compartir con #[path] (github.rs:1006) o con una feature de pruebas
- [ ] 4D-30 (Duplicacion IMPORTANTE, crates/tc2/src/estado/montaje.rs:326) corregido y comprobado contra el informe: El helper de carpeta temporal de tests unitarios (temp_dir/tc2-tests/x-nombre-pid y borrarla) está copiado en unos 19 ficheros de src (estado/frescura.rs:330, estado/cerrojo.rs:69, git/prueba.rs:54 y :69, git/estado.rs:505, lectura.rs:137...), y struct...
- [ ] 4D-31 (Duplicacion IMPORTANTE, crates/tc2/src/ciclo/prueba.rs:11) corregido y comprobado contra el informe: AHORA y ana() de test siguen copiados en plan/operacion.rs:522-531, crates/tc2/src/revision/operacion.rs:197-206, toma/operacion.rs:275 y :281-287 y plan/guardar.rs:155-161; estado/dueno.rs:107 importa ciclo::prueba. Corrección de A7-04 y A8-18 a medias

## Resultado

Que se hizo, por ID:

- **4D-29 — `26e28e3`.** `Parcial`, `inesperada` y `Doble` quedan en una sola
  copia, `tests/comun/plataforma.rs`. `src/plataforma/prueba.rs` la incluye con
  `#[path = "../../tests/comun/plataforma.rs"] mod comun;` y reexporta
  `Doble` y `Parcial`; conserva su test `un_doble_vacio_no_admite_merge_pr`.
  - **Forma elegida para compartir el doble:** `#[path]`, como el precedente
    de `github.rs` con `http_mock.rs`, más una linea en `lib.rs`:
    `#[cfg(test)] extern crate self as tc2;`. Con ese alias, el `use tc2::...`
    del fichero comun resuelve igual en el crate de integracion y en la
    biblioteca. Es la forma con menos maquinaria: no hace falta feature de
    pruebas, ni un `mod raiz` en cada lado, ni tocar `tests/comun/mod.rs`.
  - **Codigo de produccion tocado:** solo esa linea de `lib.rs`, y solo se
    compila en `cfg(test)`. No llega al binario.
- **4D-30 — `3ead7d1`.** Nuevo `git::prueba::carpeta(nombre) -> io::Result<Carpeta>`:
  crea vacia `temp_dir/tc2-tests/{nombre}-{pid}`. `Carpeta` es `Deref<Target = Path>`
  y `AsRef<Path>`, y la borra en `Drop`.
  - La usan config, desinstalar (mod y puertos), escritura, estado (cerrojo,
    frescura, montaje), git (mod y prueba), huella, identidad, init/aplicar,
    inventario (su `Tmp` envuelve ahora una `Carpeta`), lectura, plan/mod,
    progreso (fichero y mod), seleccion/orden y ciclo/mod.
  - Tambien git/estado.rs y actualizar_cli.rs: el informe los cita, aunque no
    usaban `tc2-tests`.
  - Se borran las dos `struct Carpeta` locales (ciclo/mod.rs y plan/mod.rs).
    `sin_catalogo` queda solo en `estado::prueba`.
  - Los `remove_dir_all` del final de cada test sobran: el `Drop` limpia
    tambien cuando un test falla a medias.
  - Test nuevo: `git::prueba::tests::carpeta_nace_vacia_y_se_borra_al_soltarla`.
- **4D-31 — `735489d`.** `AHORA`, `cuenta`, `ana`, `Extra`, `md` y `fila`
  pasan de `ciclo::prueba` (fichero borrado) a `estado::prueba`, con su test
  `md_de_partida`.
  - Fuera las copias de `AHORA` y `ana` de plan/operacion.rs, plan/guardar.rs,
    revision/operacion.rs y toma/operacion.rs.
  - estado/dueno.rs deja de importar `ciclo::prueba`.
  - Los `AHORA` con otro valor (identidad.rs, plan/aprobar.rs) siguen como
    estaban.

Divergencias del plan:

1. **4D-31, se mueve todo `ciclo::prueba` y no solo `AHORA` y `ana`.**
   Tambien pasan `Extra`, `md`, `fila` y `cuenta`, y `ciclo/prueba.rs` se
   borra. Era la unica forma de que estado/dueno.rs dejara de importar
   `ciclo::prueba`, como pide el plan, porque usa `md` y `Extra`.
2. **4D-31, dos copias mas de `ana` sustituidas, fuera de la lista del plan.**
   - plan/mod.rs tenia dos closures con el mismo `Quien::Agente(Cuenta{7, "ana"})`.
   - plan/aprobar.rs tenia un `fn cuenta()` que es `cuenta(7, "ana")`.
3. **4D-30, dos ficheros mas que no usaban `tc2-tests`.** git/estado.rs
   (`tc2-estado-*`) y actualizar_cli.rs (`tc2-sustituir-*`) tenian el mismo
   patron y el informe cita git/estado.rs:505.
4. **4D-30, `carpeta` es falible.** Devuelve `io::Result<Carpeta>`, no
   `Carpeta` como dice el plan: un fallo al crearla sale con `?` en vez de
   callarse. Por eso unos 20 tests pasan a devolver `io::Result<()>`.
   - `cache_vigencia_y_rechazos` (identidad) pasa a devolver `R<()>`.
   - inventario: `Tmp::nueva` devuelve `io::Result`.

Lo que se deja, anotado:

- **importar/mod.rs:445** usa `temp_dir/tc2-tests/no\nexiste...` solo como
  ruta que no existe. No crea ni borra nada, asi que no es el patron.
- **git/estado.rs, modulo `tests_stdin`:** `repo()` sigue con `.unwrap()`. El
  modulo ya tenia `#[allow(clippy::unwrap_used)]`; se cambio un unwrap por
  otro, sin añadir ninguno.
- **Otro crate, fuera del alcance (unitarios):** `tests/actualizar_cli.rs:29`
  (`struct Carpeta`), `tests/comun/ops.rs:191` (`sin_catalogo`) y
  `tests/revision.rs:119` (un `ana()` con otra firma).

Verificacion:

- Comprobaciones:
  - `cargo fmt --all --check`: limpio.
  - `cargo clippy -p tc2 --all-targets -- -D warnings`: sin avisos.
  - `cargo test -p tc2 --lib`: 453 en verde y 2 ignorados (antes, 452 y 2;
    +1 test nuevo).
- **Suite completa** (`cargo test --workspace --no-fail-fast`, target propio
  en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-158`): 51 binarios,
  **895 en verde, 0 fallos, 13 ignorados**, exit 0. No hubo fallos
  intermitentes.
- **`git grep` final:**
  - `trait Parcial` y `struct Doble`: solo en tests/comun/plataforma.rs.
  - `tc2-tests` en src: solo en git/prueba.rs, un comentario de ciclo/mod.rs
    e importar (lo anotado arriba).
  - `struct Carpeta` en src: solo en git/prueba.rs.
  - `fn sin_catalogo` en src: solo en estado/prueba.rs.
  - `const AHORA: u64 = 1_794_910_830` y `fn ana()` en src: solo en
    estado/prueba.rs.
  - `ciclo::prueba`: ningun uso.

## Autorrevision

- 4D — 735489d: helper buscado, usos buscados, criterios citados, 4 tests mutados
  - M1 (4D-29, `26e28e3`): `inesperada` hace `panic!` sin el nombre de la
    operacion. Resultado: ROJO, falla `plataforma::prueba::tests::un_doble_vacio_no_admite_merge_pr`
    (falta la subcadena `merge-pr`). Restaurado.
  - M2 (4D-30, `3ead7d1`): `Drop` de `Carpeta` no borra. Resultado: ROJO,
    falla `git::prueba::tests::carpeta_nace_vacia_y_se_borra_al_soltarla`
    (la ruta sigue tras soltarla). Restaurado.
  - M3 (4D-30): `carpeta` no limpia lo que quedaba antes de crear. Resultado:
    ROJO, falla el mismo test (la carpeta no nace vacia: 1 frente a 0).
    Restaurado.
  - M4 (4D-31, `735489d`): `estado::prueba::ana` devuelve `Quien::Persona`
    en vez de `Agente`. Resultado: ROJO, fallan 14 tests unitarios de plan,
    aprobar, toma, revision y ciclo (439 en verde y 14 en rojo). Restaurado.
- rust-wasm-reviewer — 343f76e
- rust-wasm-reviewer — 8565895
- 4D ronda 1 — 8565895: usos buscados (`Cuenta {` en crates/tc2/src: 5 de test sustituidas, 2 de produccion se quedan), 0 tests mutados (sustitucion en tests; los tests de identidad y ciclo siguen en verde, 453 ok)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-26T21:37:41Z | plan | automatico | persona | 0.19.0 |
| 2026-11-26T21:38:04Z | approve | automatico | persona | 0.19.0 |
| 2026-11-26T21:38:07Z | start | automatico | persona | 0.19.0 |
| 2026-11-26T22:52:00Z | review | automatico | persona | 0.19.0 |
| 2026-11-26T23:57:32Z | review | automatico | persona | 0.19.0 |
| 2026-11-27T02:02:06Z | finish | automatico | persona | 0.19.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-26T22:52:00Z | implementacion | sesion:6d586b4b-ce56-4c3e-946e-1fba162b4dca | 24 | 11415 | 7270119 | 6567 | 0 | 7288125 | - | - |
| 2026-11-26T22:52:00Z | implementacion | agente:a56371676ba28ddb4 | 212 | 795925 | 18369056 | 77608 | 54 | 19242801 | - | - |
| 2026-11-26T23:53:20Z | revision | agente:a06ae759dde400ce2 | 100 | 587606 | 8038119 | 25247 | 7 | 8651072 | 1 | rust-wasm-reviewer |
| 2026-11-27T01:15:38Z | revision | agente:a709233a1e2980df1 | 44 | 505092 | 1749215 | 14617 | 6 | 2268968 | 2 | rust-wasm-reviewer |

## Duracion

- Estimada: 60 min
- Real (de la rama abierta al cierre con merge, sin pausas): 264 min
- Paso de la hora: 264 min reales frente a 60 estimados
- Cierre (finish): 2785 s, de 2026-11-27T01:15:41Z a 2026-11-27T02:02:06Z
