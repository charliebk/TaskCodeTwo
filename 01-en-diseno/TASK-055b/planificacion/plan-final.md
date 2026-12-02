# Plan — TASK-055b: Regla 4D en las instrucciones de la revisora y en el informe (parte b de TASK-055)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 100 min

Senales: un solo modulo de produccion (`crates/tc2/src/hallazgos/mod.rs`) y su esquema, con cinco puntos del contrato (tipo nuevo, `Cabecera`, `Aceptado`, `instrucciones()`, `markdown()`), mas EJEMPLO, doc de CI y ~5 tests: ~40 min de implementacion, verificacion rapida (~30 min) y una ronda de revision.

**Donde encaja.** Todo en `hallazgos/mod.rs`, dueno del contrato: tipos, instrucciones «con las mismas constantes que validar» (:1044-1046) e informe de la tarea (`InformeTarea::markdown`, :1855). Sin modulos ni dependencias nuevas. `prompt::componer` (`prompt.rs:119`) y `tc2 hallazgos instrucciones` (`orden.rs:235`) ya llaman a `instrucciones()`.

**Se crea y se extiende, en orden:**
1. `Regla4d` (enum de 4 variantes, `#[serde(rename_all = "lowercase")]`) junto a `Clase` (:176-223) con su molde: `TODAS: [Regla4d; 4]`, `texto()` (`duplicacion|desviacion|diluvio|disfraz`) y una ficha por D en un solo `match`: nombre para el informe, definicion, ejemplo y `severidad_minima() -> Severidad` (IMPORTANTE duplicacion y disfraz; MENOR desviacion y diluvio).
2. Campo `#[serde(default, skip_serializing_if = "Option::is_none")] regla_4d: Option<Regla4d>` en `Cabecera` (:290-299; corrige el plan de TASK-055: `validar_uno` deserializa por `Cabecera`, con `deny_unknown_fields`, :749) y en `Aceptado` (:305-313), pasado en el unico sitio que construye un `Aceptado` (:820). Un valor desconocido lo rechaza serde con el motivo existente `hallazgo-invalido`.
3. `instrucciones()`: vineta `regla_4d` (opcional) en la lista de claves (:1053-1073) y una subvineta por D desde `Regla4d::TODAS` (como el bucle de `Clase`, :1061-1063) con definicion, ejemplo y «si es real, severidad minima X». EJEMPLO (:1013) gana un `H3` IMPORTANTE con `"regla_4d": "duplicacion"` anclado a una linea nueva de `tests/fixtures/hallazgos/diff.txt` con evidencia `reproduccion`.
4. `InformeTarea::markdown()` termina con `## Regla 4D`, una linea por D en el orden de `TODAS`: `- <Nombre>: <id>, <id>` (ids por `plano(.., 64)`) de los aceptados `abierto()` con esa D, o `cumple` (un cerrado cuenta como `cumple`). Al lado, `regla_4d_completa(seccion: &str) -> bool` con las mismas `TODAS` y nombres, para la parte c.
5. `crates/tc2/esquemas/hallazgos.schema.json`: `regla_4d` en `$defs/hallazgo/properties` con `enum` de los cuatro valores, fuera de `required`. `docs/ci/revision-ia.md:250-258`: fila `regla_4d` en la tabla de claves (y la version 3, hoy desfasada en :248).

**VERSION del contrato: se queda en 3.** `VERSION` solo se comprueba al leer `Validados` (`orden.rs:331`) y `ronda.json` (`orden.rs:709`), que escribe y lee el mismo binario en una ejecucion (los dos jobs de `revision-ia.yml` compilan el mismo `tc2-sha`, :182, :591). Lo que cruza versiones es el `raw_details`, leido como `AceptadoDe` sin mirar la version (`orden.rs:569`, `plataforma/github.rs:683`); con el campo opcional y `default`, lo antiguo se sigue leyendo (precedente v2, :1330-1343). Subir a 4 no protegeria a un tc2 antiguo y obligaria a tocar `const 3` en el esquema (:11, :234, :260) y a que la parte c acepte v3 y v4. Sin cambios en los workflows.

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

- `Clase::TODAS`/`texto()`/`cuando()` (:188-223) como molde; el bucle de `instrucciones()` (:1061-1063) para las D: sin texto 4D a mano aparte.
- `Severidad` y `Severidad::texto()` (:170) para la severidad minima.
- `#[serde(default, skip_serializing_if)]` como en `Evidencia` (:269-286) y la tolerancia de `AceptadoDe` (:1339-1342).
- Motivo `hallazgo-invalido` y deserializacion de `Cabecera` (:749-750).
- `plano` (de `crate::dato`, :46) y `AceptadoDe::abierto()` (:1347).
- Tests y fixtures: `las_instrucciones_salen_del_validador` (:2079), `el_esquema_y_el_codigo_dicen_lo_mismo` (:2118), helper `abierto()` (:2355), `diff()`/`tests/fixtures/hallazgos/diff.txt`, `ESQUEMA`/`EJEMPLO`.

**Se crea nuevo:** `Regla4d` (`Clase` es la lista cerrada de F1-15 con precedencia; la D es otro eje); el campo `regla_4d`; el validador de la seccion (nadie lee hoy una seccion del informe).

**Se evita:** una columna «4D» en la tabla de `markdown()` (`celdas()`, :1177, la comparten el check y `ronda::abiertos_markdown`); un renderizador nuevo; un motivo de rechazo nuevo; imponer la severidad minima en `validar` (TASK-170).

## Lo que el rol no cubrio

Unico rol (arquitectura).
- Criterio 1: el texto de cada D y su ejemplo es cuestion de dominio; se toma de la regla de Carlos (memoria `regla-4d`, `docs/auditoria-4d.md`) sin reinterpretar.
- Criterio 2: casos limite del rechazo (null, mayusculas, vacio) confiados a serde.
- Criterio 3: ids repetidos entre revisoras en una D: se escriben tal cual (decision 3).
- Criterio 4: coste lineal en los aceptados (tope 100).

## Riesgos aceptados y que los contiene

- Un tc2 local anterior no lee un `raw_details` con `regla_4d` (`deny_unknown_fields` en `Aceptado`) (arquitectura): `skip_serializing_if` solo lo escribe si la revisora lo pone, y `tc2 actualizar`; subir `VERSION` no lo evitaria.
- La severidad minima solo se pide en el texto, no se impone (arquitectura): imponerla es el criterio 6 de TASK-170, que reutilizara `Regla4d::severidad_minima()`.
- `cumple` sin hallazgos no prueba que se mirara (dominio): lo contienen las instrucciones; obligar a mirarlo es TASK-170.
- El EJEMPLO pasa de 2 a 3 hallazgos y el prompt crece ~15 lineas (arquitectura): es el texto pedido.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

Todos en el modulo de tests de `crates/tc2/src/hallazgos/mod.rs`.
- Criterio 1: `las_instrucciones_describen_la_regla_4d` recorre `Regla4d::TODAS` (texto, nombre y ejemplo de cada D; IMPORTANTE en duplicacion y disfraz) y comprueba que `prompt::componer` contiene la seccion. Mutaciones: quitar una variante de `TODAS`; MENOR en `Disfraz`; vaciar un ejemplo.
- Criterio 2: se extiende `las_instrucciones_salen_del_validador` (EJEMPLO con 3 aceptados y 0 rechazados, `H3` con `Some(Duplicacion)`; mutaciones: no pasar `c.regla_4d` en :820, quitar el campo de `Cabecera`); nuevo `regla_4d_desconocida_se_rechaza` (`"otra"` da `hallazgo-invalido`, sin el campo sigue aceptado; mutaciones: `Option<String>`, sin `default` en `Cabecera`); se extiende `el_esquema_y_el_codigo_dicen_lo_mismo` (enum = `TODAS.map(texto)`; claves de los aceptados del EJEMPLO = `properties` de `$defs/hallazgo`; mutacion: quitar `regla_4d` del esquema o del enum).
- Criterio 3: `el_informe_escribe_la_regla_4d` con un abierto D1 de duplicacion y un D2 de disfraz cerrado: exactamente `- Duplicacion: D1`, `- Desviacion: cumple`, `- Diluvio: cumple`, `- Disfraz: cumple`; `regla_4d_completa(md)` verdadero y falso sin una linea. Mutaciones: contar cerrados; saltar una D; `regla_4d_completa` siempre verdadero.
- Criterio 4: `cargo xtask verificar --perfil rapida`.

## Lo que necesita decision de una persona

El checkpoint humano es obligatorio: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

1. VERSION se queda en 3 con el campo aditivo y opcional (recomendado).
2. Severidad minima de desviacion y diluvio: MENOR (recomendado).
3. Ids en la seccion tal cual (recomendado), no `revisora/id`.
4. `regla_4d_completa` se entrega en esta parte con su test (recomendado).
5. EJEMPLO con un tercer hallazgo con `regla_4d` (recomendado).

Respuestas (2026-12-02): opcion recomendada en las cinco, por la consigna de Carlos para la cadena del H7 en automatico.

## Motivo para no trocear

TASK-055b ya es una parte del troceo de TASK-055 aceptado por Carlos. De sus 100 min, ~30 son la verificacion rapida y 30-60 la revision. El cambio de produccion esta en un fichero y su esquema, y las cinco piezas forman un unico contrato: el campo sin instrucciones, o el informe sin el campo, no tienen valor por separado. Partirla duplicaria verificacion y revision.

## Criterios de aceptacion de la parte

- [ ] `tc2 hallazgos instrucciones` (y `prompt::componer`) describe las cuatro D con un ejemplo cada una y la severidad IMPORTANTE para duplicacion y disfraz reales (test `las_instrucciones_describen_la_regla_4d` en `crates/tc2/src/hallazgos/mod.rs`, que recorre `Regla4d::TODAS`)
- [ ] `Cabecera` y `Aceptado` admiten `regla_4d` opcional con los cuatro valores; `"otra"` sale `hallazgo-invalido` y un hallazgo sin el campo sigue aceptado (test `regla_4d_desconocida_se_rechaza`)
- [ ] `crates/tc2/esquemas/hallazgos.schema.json` y `EJEMPLO` recogen `regla_4d`; `las_instrucciones_salen_del_validador` (3 aceptados, 0 rechazados) y `el_esquema_y_el_codigo_dicen_lo_mismo` (enum igual a `TODAS`) en verde; `VERSION` sigue en 3
- [ ] `InformeTarea::markdown()` escribe `## Regla 4D` con una linea por D (`- Duplicacion: <ids abiertos>` o `cumple`) y `regla_4d_completa` la valida (test `el_informe_escribe_la_regla_4d`)
- [ ] `docs/ci/revision-ia.md` documenta la clave `regla_4d` y la version 3 del contrato
- [ ] `cargo xtask verificar --perfil rapida` en verde
