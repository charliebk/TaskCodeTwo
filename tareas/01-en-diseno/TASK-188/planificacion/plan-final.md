# Plan — TASK-188: variantes reales GitLab y limite F2-13 (parte b de TASK-066d)

(Es la respuesta del unico rol de brainstorm, arquitectura, volcada aqui por quien orquesta. Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar, el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 60 min (de la rama abierta al cierre con merge; senales: 1 fichero de codigo, `crates/tc2/tests/plataforma_gitlab_e2e.rs`, sin produccion salvo que el E2E destape `es_contencion`; 1 capa (tests); 3 criterios (uno documental); 1 ejecucion real con red de 1-2 min, mas los E2E de GitLab refactorizados con red; la parte a llevo 77 min reales y esta es la mitad pequena: el recorrido ya existe).

Espejo en `plataforma_gitlab_e2e.rs` de lo que la 066d hizo en `plataforma_e2e.rs`; `agente_git/equipo.rs` (`EquipoReal`, `recorrido`) ya es agnostico del proveedor y no se toca.

1. **`Arnes::usuario()` pasa a `Arnes::persona() -> (u64, String)`** con `assert_eq!(e, 200)`; sus tres llamadores (`recorrido_contra_gitlab`, `puertas_reales_contra_gitlab`, `persona_aprueba_mr_del_agente`) toman `.0`.
2. **`Arnes::asegurar_personas((id, login))`**: `GET /repository/files/.taskcode%2Fpersonas.yml?ref=develop`; 200 sale, si no exige 404 y escribe el mismo YAML que en GitHub con `Arnes::commit` en `develop` (texto plano; GitLab no necesita base64). `Arnes::commit` recibe el mensaje como parametro (decision abajo; cinco llamadores, cambio mecanico).
3. **`agente_servicio(&Arnes) -> (Secreto, AutorGit)`** sale de `persona_aprueba_mr_del_agente` y `review_abre_el_mr_del_agente_contra_develop` (unicos usos de `TC2_E2E_GITLAB_TOKEN_AGENTE`): `GET /user` con el token del agente y `AutorGit { nombre: login, correo: commit_email | email | <login>@noreply.gitlab.com }`. `review_*` pasa del correo noreply fijo al de la API (cambio declarado, solo del test).
4. **Test `equipo_real_contra_gitlab`** (~20 lineas, calcado de `equipo_real_contra_github`): `agente_servicio`, `persona()`, `borrar_rama(tc2::estado::RAMA)`, `asegurar_personas`, `EquipoReal::nuevo(Proveedor::GitLab, ("https://gitlab.com/<proyecto>.git", "https://gitlab.com/"), ..)`, `recorrido`; despues `GET /repository/commits/{punta}` con `author_name == autor.nombre` y `assert_ne!(autor.nombre, login)` (sin eso la segunda senal no distinguiria al agente).
5. **Cabecera del fichero** con TASK-188 (F9-4): variables existentes, limpieza al arrancar, rama de estado que se queda, limite de F2-13 y orden de lanzamiento; `## Resultado` con el limite (C3).

Orden: 1 → 3 (refactor puro) → 2 → 4 → 5. Si 4 destapa el fallo de `es_contencion`, su correccion va al final en commit propio con test unitario.

Proteccion de `develop`: no es permanente (`Limpieza::proteger` la protege solo durante `puertas_reales_*` y `review_abre_*` y `Drop` la desprotege); `puertas_reales_contra_gitlab` ya escribe en `develop` por la API con la persona. El agente solo empuja a `taskcodetwo/tareas`, sin proteger.

`es_contencion` (`src/git/remoto.rs:282-322`): solo se consulta en `[remote rejected]`; un `[rejected]` local ya es `NoFastForward`. Sus patrones son los de `git receive-pack`, que Gitaly ejecuta, asi que probablemente cubre GitLab; si un pre-receive de GitLab rechaza con texto propio, saldria `new denegada` y se corrige aqui con el texto literal capturado y un test unitario.

## Reutilizacion (Regla 4D)

- **Tal cual**: `agente_git::equipo::{EquipoReal, recorrido}`, `agente_git::clonar`, `comun::{a_la_vez, correr, hasta_no_agotada, valor}`, `arnes_e2e::{Cliente, sufijo}`, `Arnes::{api, intentar_con, borrar_rama, commit}`, `cod()`, `API`, `tc2::estado::RAMA`, `Proveedor::GitLab`; variables `TC2_E2E_GITLAB_PROYECTO`, `TC2_E2E_GITLAB_TOKEN`, `TC2_E2E_GITLAB_TOKEN_AGENTE` (ninguna nueva).
- **Se extiende o unifica**: `Arnes::usuario` → `Arnes::persona`; la preparacion del agente (dos copias) → `agente_servicio`; `Arnes::commit` con mensaje.
- **Nuevo**: `Arnes::asegurar_personas` y `agente_servicio` de GitLab, equivalentes de los de GitHub; no se comparten porque cada `Arnes` habla una API distinta en su propio binario (abstraer las dos seria Diluvio para dos llamadas).
- **Duplicacion declarada**: el cableado de `equipo_real_contra_gitlab` (~12 lineas) tiene la forma del de GitHub; las aserciones comunes estan en `recorrido`.

## Lo que el rol no cubrio

- C1: casos limite del remoto real (texto exacto del rechazo, consistencia tras borrar la rama, limite de peticiones): rol de riesgos, no lanzado.
- C2: si el autor se comprueba tambien por `author_email` (el plan usa `author_name` + `assert_ne`): rol de dominio, no lanzado.
- C3: documental, lo verifica la revision. Cobertura a fondo: rol de testing, no lanzado.

## Riesgos aceptados y que los contiene

- `es_contencion` no reconoce el rechazo de GitLab: la asercion de carrera sale roja con `denegada`; se corrige aqui con test unitario (decision de Carlos en la 066).
- GitLab no deja ver la carrera: hook de 2 s y asercion `pushes > 3 && (reintentos || agotadas)`; decision abajo.
- Escrituras irreversibles (`personas.yml` en `develop` una vez; la rama de estado se queda): aceptado por Carlos; solo proyecto de pruebas.
- Borrar `taskcodetwo/tareas` al arrancar: ningun otro E2E de GitLab escribe en esa rama.
- Una sola persona real: F2-13 con tres usuarios reales no queda probado; se declara en `## Resultado`.
- Sin gasto extra.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- **C1** (1 test **pesado**, red y escritura real; `--ignored --nocapture --test-threads=1`): `plataforma_gitlab_e2e::equipo_real_contra_gitlab`, fase de altas. Mutaciones: la transaccion no reejecuta tras el rechazo (rojo con `denegada`); quitar el hook (rojo por «sin carrera observada»).
- **C2** (el mismo test, segunda fase): `asignado_a` con id y login de `GET /user`, `decidido_por` `agente`, `author_name` de la punta igual al login de la cuenta de servicio. Mutaciones: `quien_ejecuta` da `Persona` sin terminal; `AutorGit` del agente con el login de la persona.
- **C3**: sin test; revision del `## Resultado`.
- Si hay que corregir `es_contencion`: 1 test unitario en `remoto.rs` con el texto literal de GitLab.

Local: suite sin `--ignored` en verde y clippy `--all-targets -D warnings` limpio. Con red antes de cerrar: `persona_aprueba_mr_del_agente`, `review_abre_el_mr_del_agente_contra_develop`, `recorrido_contra_gitlab` y `puertas_reales_contra_gitlab` (tocan helpers refactorizados).

## Lo que necesita decision de una persona

Decisiones tomadas el 2026-12-13 con la opcion recomendada, por delegacion de Carlos («si necesita respuestas escoge la recomendada»):
1. Mensaje del commit de `personas.yml`: **parametro en `Arnes::commit`** (el fijo «e2e: commit de prueba de TASK-022» enganaria en un commit permanente).
2. Si GitLab no deja ver la carrera: **primero se sube la espera del hook** (de 2 s a 5 s); si aun asi no se ve, C1 queda en rojo declarado y se abre tarea aparte.

Las demas (limpieza al arrancar, corregir aqui `es_contencion`, las dos senales del agente, limite de F2-13) las tomo Carlos para toda la 066.

Suposiciones por confirmar al implementar: la cuenta de servicio (Developer) crea y empuja `taskcodetwo/tareas`; no hay proteccion comodin que la alcance; `GET /user` del agente da `commit_email` o `email` (si no, noreply); `detectar` reconoce `https://gitlab.com/<grupo>/<proyecto>.git` sin la clave `plataforma`; tras `borrar_rama` el primer `new` crea la rama sin lectura vieja.
