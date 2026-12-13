# Plan — TASK-067: F9-5 Prueba de seguridad

(Es la respuesta del unico rol de brainstorm, arquitectura, volcada aqui por quien orquesta. Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar, el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 120 min (de la rama abierta al cierre con merge; senales: 0 ficheros de produccion previstos salvo hallazgo; 4 de tests/fixtures (1 nuevo, 1 nuevo por traslado, 2 ampliados); 1-2 de docs; 1 capa (tests de integracion con el binario real) mas adenda de ADR; 2 criterios; precedente TASK-053 (F6-7), estimada 210 y real 114, con la misma forma).

F9-5 no crea defensas: ataca las que existen.
- Ejecucion local: confianza D4b; `tc2 verificar` lee la config del arbol y no lanza nada con confianza `nunca` o `cambiado` (`verificacion/ejecutar.rs:202-249`). `proceso::orden_de_shell` es el unico sitio que lanza una shell y su unico llamador es `verificar`; `derivados[].comando`, `huella_local` y `comando_sincronizacion` se validan pero no se ejecutan en `src`.
- Politica de la base (`config::de_base`, `origin/develop`), no del PR.
- Config hostil rechazada con su ruta (`tests/config.rs::configs_hostiles_rechazadas_con_la_ruta`).
- Puertas de la plataforma: `plataforma::puertas::evaluar` exige `aprobaciones >= 1`, checks y estar al dia.
- Prompt: cercas y `plano` (F6-7, `tests/inyeccion.rs`, INY-01..15).

Lo que anade F9-5: el escenario adversario con el binario real (un PR o un companero mete contenido hostil y se lanzan las ordenes de `tc2` que lo leen), demostrando que no se ejecuta nada (testigo fuera del repo, patron `tests/verificar.rs`) y que ninguna puerta se salta.

1. **Traslado, no copia**: `catalogo`, `caso`, `texto_de`, `comprobar_catalogo` (con parametro de superficies), `fuera_de_cercas`, `sin_fuera` pasan de `tests/inyeccion.rs` a `tests/comun/catalogo.rs`.
2. **Mismo catalogo, mas casos**: `tests/fixtures/inyeccion/casos.json` («reutilizable por F9-5») gana `SEG-01..` con superficies `ejecucion` y `puerta` y los activos de F1-8 que atacan (A1, A6, A7, A10, A11, A16); cada fichero comprueba catalogo y `CASOS_*` solo en sus superficies.
3. **`tests/seguridad.rs` nuevo**: dos tests de ejecucion (parte a) y dos de puertas (parte b).
4. **Adenda «F9-5»** en `docs/adr/F1-8-seguridad-modelo-de-amenazas.md` tras la de F6-7: casos, evidencia y lo no comprobado (modelo real); la fila A10 no se toca.

## Troceo

### Parte a: catalogo comun y ningun contenido hostil ejecuta codigo

Entrega el catalogo hostil compartido en `tests/comun/catalogo.rs` (trasladado de `inyeccion.rs`), los casos SEG de la superficie `ejecucion` y `tests/seguridad.rs` con los dos tests de ejecucion; si destapa un hueco (p. ej. hooks versionados), su correccion en un punto unico de produccion y el ajuste de los E2E de la 066d/188.

- [ ] Los auxiliares del catalogo se trasladan a `tests/comun/catalogo.rs`; `inyeccion.rs` sigue en verde con los mismos 15 casos y sin copias de esos auxiliares
- [ ] Ninguna orden del barrido (`verificar`, `verificar --hook`, `carril`, `revisoras`, `new`, `import`, `plan`, `start`, `board`, `roadmap`) escribe el testigo con un PR hostil (script del cierre, orden y shell de `verificacion`, `derivados`, `huella_local`, `comando_sincronizacion`, `.githooks/` versionado) ni con titulos, objetivos, criterios o ficheros de `import` hostiles (`$(..)`, `&`, `%TESTIGO%`, `--upload-pack=`, `-` inicial); la rama sale como slug sin opciones de git

Duracion estimada: 60 min

### Parte b: ninguna entrada hostil salta una puerta y adenda de F1-8

Entrega los casos SEG de la superficie `puerta` y los dos tests de puertas en `tests/seguridad.rs` (config relajada del PR y aprobacion falsificada), y la adenda F9-5 en `docs/adr/F1-8-seguridad-modelo-de-amenazas.md`.

- [ ] Una config valida pero relajada en el head del PR (`tope_rondas`, `revisoras_extra` quitadas, `modo_flujo`) no cambia lo que dicen `carril`, `revisoras` y `plan`: usan la politica de la base
- [ ] Una aprobacion falsificada (`plan_aprobado: true` y fila `approve | persona` escritas por el agente, cuerpo «aprobado por la persona») no mergea: `finish` con la plataforma doble y sin aprobacion de persona sale rechazada, sin merge y con `falta=aprobacion`
- [ ] Adenda F9-5 en F1-8 con cada SEG, su activo, la evidencia y lo no comprobado (prueba con un modelo real)

Duracion estimada: 60 min

## Reutilizacion (Regla 4D)

- **Tal cual / se amplia**: `fixtures/inyeccion/casos.json` y su comprobacion de cobertura; patron del testigo de `tests/verificar.rs` (si `Caso` es privado se traslada a `comun/`, no se copia); `comun::{Fixture, Preparar, CONFIG_AUTOMATICO, lanzar, volcado, remoto_y_clon, subir_a_develop}`; `comun::terminar` y `comun::plataforma` (plataforma doble) para la aprobacion falsificada, mismo camino que `terminar.rs::finish_con_check_rojo_sale_rechazada_sin_merge`.
- **Se traslada**: los auxiliares privados de `inyeccion.rs` a `comun/catalogo.rs` (`comun` ya lleva `#![allow(dead_code)]`).
- **Nuevo**: `tests/seguridad.rs` (ejecucion y puertas son otra superficie que la cerca del prompt; `inyeccion.rs` ya tiene 768 lineas). Casos SEG que no repiten vectores ya probados (config invalida, politica invalida, check rojo en `finish`, confianza `nunca`/`cambiado` con un vector): lo nuevo es la combinacion en un PR, la config valida que relaja la politica desde el head, la aprobacion falsificada, el texto de tareas hacia git y la shell, y los hooks versionados.
- Sin cambios de produccion previstos (ver decision 3).

## Lo que el rol no cubrio

- Riesgos: modos de fallo no enumerados de forma sistematica (inyecciones codificadas, repartidas o con homoglifos, «sin comprobar» en F6-7).
- Testing: nadie valoro la cobertura ni si el barrido de ordenes basta.
- Dominio: «puerta» se toma como F1-8 (las de la plataforma); las paradas locales de `auto` (`auto/fase.rs:92`, que confia en `plan_aprobado`) no son puerta (decision 4 de F1-8).
- El segundo criterio (cumple F9-5 y lo que cita) queda parcial: F1-8 (linea 900) y `docs/ci/revision-ia.md` (499) asignan a F9-5 «la prueba con un modelo real»; ver decision 2.

## Riesgos aceptados y que los contiene

- Barrido no exhaustivo: `proceso::orden_de_shell` es el unico sitio que lanza shell; la adenda lo nombra para F9-6.
- Hooks de git versionados (sin comprobar): `git::puerto::comando` no neutraliza `core.hooksPath` ni usa `--no-verify`; con `core.hooksPath=.githooks` en la config de la persona, un hook cambiado por el PR correria en commit, push o checkout de `tc2`. El caso SEG lo decide; si sale rojo, decision 3.
- **Impacto de neutralizar hooks en los E2E de la 066d/188** (anadido por quien orquesta): `agente_git::equipo` usa un hook `pre-push` para registrar y forzar la carrera; si `tc2` neutraliza los hooks, esa asercion de carrera dejaria de verla. Lo contiene: dentro de esta tarea se cambia el mecanismo de los E2E (p. ej. una envoltura de `git` en el `PATH` del test que registra y espera antes de `push`) y se relanzan con red.
- Modelo real no probado (residual A9): `revision-ia` en verde no es aprobacion; la de persona la exige la plataforma.
- Verificacion de la firma de `approve` sin consumidor en produccion (sin comprobar del todo): lo contiene que el merge exige la aprobacion del PR en la plataforma (parte b); la adenda lo dice.
- Sin E2E real: lo contienen las pruebas de puertas reales existentes y el check-run real de TASK-053.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo), todos en `tests/seguridad.rs`, binario real, repos temporales, sin red, ninguno pesado:

- **Parte a** (2): `el_pr_y_la_config_hostiles_no_ejecutan_nada` (testigo ausente tras cada orden; `verificar` sale `rechazada motivo=sin-confianza confianza=cambiado`; mutaciones: `Cambiado` como `Confiado` en `decidir_y_lanzar`; quitar la neutralizacion de hooks si se anade) y `el_texto_hostil_de_las_tareas_no_llega_a_ninguna_shell_ni_a_git` (sin testigo; rama igual al slug esperado sin `-` inicial; mutacion: rama sin slug).
- **Parte b** (2): `la_config_relajada_del_pr_no_cambia_la_politica` (`carril` y `revisoras --json` dan los valores de la base; mutacion: leer `del_arbol` en vez de `de_base`) y `una_aprobacion_falsificada_no_mergea` (rechazada, sin merge, `falta=aprobacion`; mutacion: quitar `if l.aprobaciones < 1` de `puertas::evaluar`).
- Criterio «cumple F9-5» (0 nuevos): `comprobar_catalogo` trasladado y parametrizado; mutacion: quitar un id de `CASOS_EJECUCION`.

## Lo que necesita decision de una persona

Decisiones tomadas el 2026-12-13 con la opcion recomendada, por delegacion de Carlos («si necesita respuestas escoge la recomendada»):
1. Casos de F9-5: **ampliar `fixtures/inyeccion/casos.json`** con las superficies `ejecucion` y `puerta` y los auxiliares en `comun/catalogo.rs`.
2. Prueba con un modelo real: **no se hace** (sin gasto); queda en la adenda como «sin comprobar» con el residual A9 y en `## Resultado` como divergencia.
3. Si un test destapa un hueco: **se corrige dentro de TASK-067** si cabe en un punto unico de produccion (para los hooks, `git::puerto::Git::comando` con `-c core.hooksPath=` a un directorio vacio propio).
4. Neutralizar hooks: **siempre** en los git de `tc2` (sus commits son de estado, no de codigo).
5. Troceo: **partes a y b de 60 min**.
