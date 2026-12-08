# Plan — TASK-061: F8-4 Espejo opcional en issues de GitHub o GitLab

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 55 min (parte a del troceo; la tarea entera estimaba 150 min)

Señales: una operación nueva en el puerto cerrado `Plataforma`, con su adenda en F1-13; dos adaptadores (GitHub y GitLab) con su batería contra `http_mock`; una orden nueva en `lib.rs` con textos i18n; una prueba de integración con repos git reales. Pasa de 60 min, así que va troceada (ver `## Troceo`).

**Qué forma tiene.** Una orden explícita `tc2 espejo [--json]` que lanza a mano la persona, con su token y con terminal. Escribe un único issue, «Tablero de TaskCode», cuyo cuerpo es el texto de `board` calculado desde la rama de estado. «Opcional» significa que solo lo ve quien lanza la orden: no hay clave de configuración, ni hook, ni llamada desde las transiciones.

**Dónde vive:**
1. **Puerto.** Método nuevo del trait `Plataforma` en `crates/tc2/src/plataforma/mod.rs`:
   `fn espejo_tablero(&self, titulo: &str, cuerpo: &str) -> Informe`
   Por defecto devuelve `rechazada motivo=no-soportada`, como hacen ya `leer_revision`, `verificacion_de_rama` e `integrar_en_lote` en el mismo trait. Solo lo usa la persona, igual que `merge_pr`, que tampoco recibe `rol`.
2. **Flujo neutral.** En `crates/tc2/src/plataforma/operaciones.rs`, la constante `ESPEJO_TABLERO = "espejo-tablero"`, un trait `pub(crate) EscribeEspejo` y una función `pub(crate) fn espejo(a: &impl EscribeEspejo, titulo, cuerpo) -> Informe`. El trait tiene tres métodos:
   - `abierto() -> Paso<Option<(u64, String)>>`: el issue abierto con la marca `<!-- tc2:espejo-tablero -->` y autor de la lista de personas.
   - `crear(titulo, cuerpo) -> Paso<u64>`.
   - `actualizar(n, cuerpo) -> Paso<()>`.

   La función valida el título como hace `abrir_pr` (`operaciones.rs:89`). Con el mismo cuerpo devuelve `sin-cambios issue=N`; si el cuerpo es distinto, `ok issue=N actualizado=si`; si no hay issue, `ok issue=N`. Así las dos plataformas dan la misma línea byte a byte (RR-15; patrón TASK-139 de la cabecera de `operaciones.rs`).
3. **Adaptadores.** En `github.rs` y `gitlab.rs`, endpoints nuevos dentro de la lista cerrada `Endpoint` (`github.rs:59`): listar issues abiertos (paginado con `Conexion::leer_paginas`), crear y editar el cuerpo. El token se pide con `conexion.token(op, Rol::Persona)` y la persona se exige con `Conexion::exigir_persona`, como en `merge_pr`.
4. **Cuerpo.** En `crates/tc2/src/tablero.rs`, una función pura `pub fn cuerpo_espejo(t: &Tablero, consulta: &Consulta) -> String`. Lleva la marca, la línea «fuente: rama de estado, commit X; no editar aquí» y el texto de `board_de` en un bloque ```` ```text ````. Sobre un clon del tablero con `sincronizado = None` e `inactivas` vacías, para que el cuerpo dependa solo del estado (y de los PR) y no de la hora.
5. **Orden.** Módulo nuevo `crates/tc2/src/espejo.rs` con `pub const NOMBRE = "espejo"` y `pub fn orden(args, json, idioma, e: &tablero::Entorno) -> Salida`. Hace la misma lectura fresca que `board` (`tablero_en`, hoy privada: pasa a `pub(crate)` junto con `Leido`), conecta con `(e.conectar)`, exige `c.rol == Rol::Persona` y, si no, devuelve `espejo rechazada motivo=identidad` sin llamar a nada. Después lee `prs_abiertos`, construye el cuerpo y llama a `espejo_tablero`. En `lib.rs`, `orden_tablero` (`lib.rs:784`) también despacha `espejo::NOMBRE`, con el mismo `Entorno` y el mismo `conectar_produccion`.
6. **Textos y ADR.** Textos en `crates/tc2/src/i18n/catalogo/espejo.rs` (o en `tablero.rs` del catálogo). Adenda «F8-4, TASK-061: operación `espejo-tablero`» en `docs/adr/F1-13-adaptador-de-plataforma.md`, con la fila de llamadas por plataforma como la de `prs-abiertos` (`F1-13:382`).

**Orden de construcción:** puerto, flujo neutral, doble y adaptador GitHub (a), luego la orden (c), que ya se puede usar en GitHub, y al final el adaptador GitLab (b).

**Coherencia con los ADR (leído):**
- F1-1 descarta los issues como fuente («RR-10 deja los issues como espejo opcional», alternativa C, línea 32). Se respeta: no se lee nada del issue hacia el estado.
- F1-6, tabla 2 (línea 461): el agente va «Sin: … `issues`». Se respeta: escribe la persona, «su rol en el repo», con token solo con terminal (`credenciales.rs:369-373`).
- F1-11, decisiones 3 y 10: no es un derivado ni un hook, y no hace falta clave nueva (`TOPE_CLAVES` no cambia).
- F1-13: lista cerrada de operaciones; la operación nueva entra por adenda, como las de TASK-032 y TASK-051.

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (buscado antes de proponer):
- **El tablero:** `tablero::tablero_en` (lectura fresca F3-5b, `tablero.rs:446`), `Tablero`, `board_de` y `texto_board` (`tablero.rs:723` y `:345`), `cruzar` y `sanear`. El cuerpo es el texto de `board`; no hay un segundo formateador.
- **La conexión:** `identidad::conectar_produccion`, `Conectada`, `Consulta::de_fallo`, `destino_de` y `adaptador` (`identidad.rs:442-560`), los mismos que `board` y `doctor`.
- **El transporte:** `plataforma::conexion::Conexion::{token, pedir, leer, leer_paginas, exigir_persona}`, `uso`, `MAX_PAGINAS`, y `contrato::Informe` para la línea.
- **El patrón «buscar, crear o devolver el que hay»** de `operaciones::abrir_pr` y `AbrePr` (`operaciones.rs:59-113`) se sigue como forma, pero no se generaliza: los issues no tienen el «ya existe» 422/409 de los PR (`Creado::YaExiste`) y sí un paso «actualizar» que el PR no tiene. Un genérico con dos casos que solo comparten nombre sería Disfraz.
- **Tests:** `tests/comun/plataforma.rs` (`Parcial` y `Doble`; se añade `espejo_tablero` con `inesperada("espejo-tablero")`, así cualquier test con `Doble` que la llame sin esperarla cae en rojo), `tests/comun/http_mock.rs` (`Mock`, `serie`), `tests/comun/adaptadores.rs` (`github()` y `gitlab()`), `tests/comun/mod.rs::Fixture` y `tests/revision.rs` como precedente de doble que apunta lo que se le pide.

Lo que se crea nuevo:
- `espejo.rs`: es una orden que escribe en la plataforma; `board` está documentada como «solo lee» (`tablero.rs:4`), y un modo `--espejo` en `tablero::Modo` rompería ese contrato.
- `EscribeEspejo` / `espejo` en `operaciones.rs`: no existe ninguna operación sobre issues (grep de `issue` y `espejo` en `crates/tc2`: solo un enlace en `actualizar.rs:106` y la exclusión de permisos en `app_github.rs:466`).
- `cuerpo_espejo`: envoltorio de `board_de`, no un formateador nuevo.

Descartado por Diluvio: etiquetas, un issue por tarea, sincronización de cierres y una clave `espejo` en la configuración.

## Lo que el rol no cubrio

Planificado con un solo rol (arquitectura). No se ha revisado:
- **Riesgos y modos de fallo** en detalle: suplantación del issue, issue cerrado a mano, límite de tamaño del cuerpo, carreras entre dos personas.
- **Reglas de dominio:** si «tablero» debe ser `board` o `ROADMAP.md`, y qué grupos se publican.
- **Cobertura** más allá del plan de pruebas de abajo.

Contra los criterios:
- **C1 («quien quiera ve el tablero»):** cubierto por la forma (orden explícita, un issue). Que el contenido sea «el tablero» que espera la persona es decisión de dominio (D2).
- **C2 («la fuente siguen siendo las tareas y el roadmap»):** cubierto estructuralmente (no escribe en la rama de estado y nada del issue vuelve al estado).
- **C3 (F8-4 y requisitos):** RR-10 (`REQUISITOS-FUNCIONALES.md:27` y nota `:105-108`) y F1-1 alternativa C. F8-4 no cita más RF ni RR (`PLAN-TASKCODE-2.md:417`).

Suposiciones no verificadas:
- Los endpoints concretos de issues y el límite de tamaño del cuerpo (GitHub `GET/POST/PATCH /repos/{o}/{r}/issues`, con los PR mezclados y filtrados por `pull_request`; GitLab `GET/POST/PUT /projects/:id/issues`): se miran en la documentación al implementar la parte a.
- Que pasar `tablero_en` y `Leido` a `pub(crate)` no choque con guardas de API pública, si existen.
- Que no haya una referencia de órdenes (manual o generada, o `uso_de_tc2` en `lib.rs`) que deba listar `espejo`.

## Riesgos aceptados y que los contiene

- **Alguien crea a mano un issue con la marca** (arquitectura). Lo contiene que `abierto()` solo acepte autores de `.taskcode/personas.yml` por `id` (`Usuario::es_persona`, `mod.rs:89`).
- **Dos personas lanzan `espejo` a la vez y quedan dos issues** (arquitectura). Se acepta: los issues no dan «ya existe». La siguiente ejecución actualiza el de número menor; si `abierto()` ve más de uno, avisa (`espejo ok issue=N duplicados=M`).
- **El espejo se queda viejo porque nadie lo lanza** (arquitectura). Se acepta por diseño (opcional y sin hooks). El cuerpo dice el commit de la rama de estado, comparable con `tc2 board --json commit=`.
- **Cuerpo enorme con muchas «listas»** (arquitectura; límite no verificado). `board` ya publica solo los grupos activos más recuentos; si cruza el límite, falla cerrada con el `error` de la plataforma. Truncar queda fuera.
- **Consumo de la API** (arquitectura): O(1) issues por ejecución (una lista paginada y como mucho una escritura) frente a O(N tareas) con un issue por tarea. Es el motivo principal de la forma elegida.

## Plan de pruebas

Criterios comprobables que sustituyen a los vagos:
- **C1a.** Con persona y doble, `tc2 espejo --json` da `espejo ok issue=N commit=<12>` y el doble recibe un único `crear` cuyo cuerpo contiene la marca y cada ID de `board --json` (`en-diseno`, `en-curso`, `en-revision`, `listas`). Test `tests/espejo.rs::c1a_crea_el_issue_con_el_tablero`. *Mutación*: quitar un grupo de `cuerpo_espejo`, o llamar a `texto_board` con otro tablero.
- **C1b.** Repetirlo sin cambios da `espejo sin-cambios issue=N` y cero escrituras; tras un cambio de estado, `ok issue=N actualizado=si` y nunca un segundo `crear`. Unitario `operaciones.rs::espejo_idempotente` (*mutación*: comparar siempre como distinto, o crear cuando `abierto()` da `Some`) y `tests/espejo.rs::c1b_cambio_de_estado_actualiza_el_mismo` (*mutación*: `actualizar` sobre `n+1`).
- **C1c.** GitHub y GitLab dan la misma línea byte a byte contra `Mock` y el token no aparece en la salida; sin token de persona, `espejo rechazada motivo=identidad` y el `Mock` no registra llamadas. Tests `tests/plataforma_espejo.rs::misma_linea_en_las_dos` (*mutación*: una clave distinta en un adaptador) y `::sin_persona_no_llama` (*mutación*: aceptar `Rol::Agente`).
- **C1d (opcional).** Ninguna otra orden llama a `espejo-tablero`: `Parcial::espejo_tablero` hace `panic!`. *Mutación*: llamarla desde `board_en` rompe los tests de `tablero`.
- **C2a.** Tras `tc2 espejo`, el commit de `origin/taskcodetwo/tareas` y el de la rama local de estado no cambian, ni `tareas/`. Test `tests/espejo.rs::c2a_no_escribe_en_la_rama_de_estado`. *Mutación*: pasar por una `transaccion`.
- **C2b.** Un issue editado en la plataforma se sobrescribe con el cuerpo generado (`actualizado=si`) y lo leído no aparece en ninguna salida ni en el estado. Test `tests/espejo.rs::c2b_edicion_en_la_plataforma_se_sobrescribe`. *Mutación*: conservar el cuerpo leído si es distinto.
- **C2c.** El cuerpo es función pura del tablero: con y sin `sincronizado`/`inactivas`, los mismos bytes. Unitario `tablero.rs::cuerpo_espejo_no_depende_de_la_hora`. *Mutación*: no vaciar `sincronizado`.

Ninguno es pesado: todo contra dobles y `http_mock`, sin red.

## Lo que necesita decision de una persona

**El checkpoint humano es obligatorio**: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

- **D1. Quién escribe.** (a) La persona, con su token y terminal (recomendada: no toca F1-6). (b) Dar `issues:write` a la App del agente (reabre F1-6 tabla 2 con adenda). (c) Un workflow de CI con `GITHUB_TOKEN` al empujar a la rama de estado (consume minutos de Actions en repos privados, choca con «sin gasto extra», y pide su equivalente en GitLab).
- **D2. Qué se publica.** (a) El texto de `board` (recomendada: acotado y con PR). (b) El `ROADMAP.md` generado (Mermaid que la plataforma pinta, pero crece con todas las tareas).
- **D3. Forma.** (a) Un único issue (recomendada: O(1) llamadas, sin mapa TASK↔#n). (b) Un issue por tarea (O(N), exige guardar el mapa y se acerca a convertir los issues en fuente, contra RR-10).
- **D4.** Quitar del espejo la hora de sincronización y las marcas «sin actividad hace N días» para que el cuerpo no cambie cada día (recomendado: sí).
- **D5.** Aceptar la adenda a F1-13 (operación nueva `espejo-tablero` en la lista cerrada).
- **D6. Troceo** (150 min > 60): en tres partes, ver abajo.

**Respuestas de la persona (2026-12-08):**
- D1: escribe la persona, con su token y terminal (`tc2 espejo`); el agente sigue sin permiso de issues.
- D2, D3 y D4: el texto de `board` en un único issue, sin hora de sincronización ni marcas de inactividad.
- D5 y D6: se acepta la adenda a F1-13 y se trocea en las partes a, b y c, en la misma rama.

## Troceo

### Parte a: operación espejo-tablero en el puerto y adaptador GitHub
Método del trait con defecto `no-soportada`; `EscribeEspejo` y `espejo` en `operaciones.rs`; endpoints en `github.rs`; `Parcial`/`Doble` con `espejo_tablero`; adenda F1-13.
Duracion estimada: 55 min
- [ ] `operaciones::espejo` crea el issue si no hay, da `sin-cambios issue=N` con el mismo cuerpo y `ok issue=N actualizado=si` si cambia, sin un segundo `crear` (test `espejo_idempotente`)
- [ ] El adaptador GitHub contra `Mock` da esa línea, sin el token en la salida, y sin persona no hace ninguna llamada (test `sin_persona_no_llama`)
- [ ] `Parcial::espejo_tablero` es `inesperada`: ninguna otra orden la llama; adenda «F8-4, TASK-061» en F1-13; `cargo test` y `cargo clippy -- -D warnings` en verde

### Parte b: adaptador GitLab
Endpoints en `gitlab.rs` y la batería compartida.
Duracion estimada: 40 min
- [ ] GitHub y GitLab dan la misma línea byte a byte contra `Mock` en crear, sin cambios y actualizar (test `misma_linea_en_las_dos`)
- [ ] Sin persona, GitLab tampoco hace ninguna llamada; `cargo test` y `cargo clippy -- -D warnings` en verde

### Parte c: orden tc2 espejo
`espejo.rs`, `cuerpo_espejo` en `tablero.rs`, `tablero_en` y `Leido` a `pub(crate)`, despacho en `lib.rs::orden_tablero`, textos i18n. Depende solo de la parte a.
Duracion estimada: 55 min
- [ ] `tc2 espejo --json` con persona da `espejo ok issue=N commit=<12>` y un único `crear` con la marca y cada ID de `board --json`; repetir sin cambios da `sin-cambios` y tras un cambio de estado `actualizado=si` (tests `c1a_crea_el_issue_con_el_tablero`, `c1b_cambio_de_estado_actualiza_el_mismo`)
- [ ] `tc2 espejo` no cambia la rama de estado (local ni `origin`) ni `tareas/`, y sobrescribe un issue editado en la plataforma sin llevar lo leído al estado (tests `c2a_no_escribe_en_la_rama_de_estado`, `c2b_edicion_en_la_plataforma_se_sobrescribe`)
- [ ] `cuerpo_espejo` da los mismos bytes con y sin hora de sincronización e inactivas (test `cuerpo_espejo_no_depende_de_la_hora`); `cargo test` y `cargo clippy -- -D warnings` en verde

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-08: TASK-061a, TASK-061b, TASK-061c, todas en la misma rama. Este plan es el de TASK-061a; las demas partes se planifican al empezarlas.
