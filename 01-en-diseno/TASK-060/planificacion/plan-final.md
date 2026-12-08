# Plan — TASK-060: F8-3 Ciclo de iteracion

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 105 min (de la rama abierta al cierre con merge). Señales: ninguna orden nueva; un módulo puro nuevo en `metricas/` y un campo nuevo en `Fila`; una comprobación nueva en `review` que copia el patrón de la 4D (TASK-170b); una clave de configuración. Pasa de 60 min, así que va troceada (ver `## Troceo`).

**Dónde encaja (leído en el código):**
- `version_cierre` de `Fila` (`crates/tc2/src/metricas/fila.rs:55`) es la versión de la herramienta que hizo el último `finish`, es decir, la **versión del método**, no el tag del proyecto. Por eso el informe "por versión frente a la anterior" sale de `tc2 metricas` y **no** de `release/`. `release/` publica el tag del proyecto del usuario y su `CHANGELOG.md` (`release/mod.rs`, `release/changelog.rs`). `ciclo/` tampoco toca esto: es `descartar`, `pausa`, `reanudar`, `liberar` y `reasignar` (`ciclo/mod.rs`).
- `metricas::agregado::por_version` (`agregado.rs:127`) ya da `Vec<GrupoVersion>` en orden semver, con el grupo sin versión al final. El informe es una **comparación entre dos `GrupoVersion` consecutivos** del mismo proyecto. No se recalcula nada.

**Qué se crea y qué se extiende, en orden:**
1. `crates/tc2/src/metricas/informe.rs` (nuevo, puro):
   - `fn frente_a_anterior(grupos: &[GrupoVersion], version: &str) -> Option<(&GrupoVersion, Option<&GrupoVersion>)>`: busca la versión pedida y la anterior en semver. El grupo `None` (sin versión) nunca hace de "anterior".
   - `struct InformeVersion { version, anterior, cifras: Vec<Cifra>, auditorias: Auditorias }`, con `Cifra { nombre: &'static str, anterior: Option<f64>, actual: Option<f64> }`. La diferencia se calcula al pintar; si falta un lado, sale `—`, nunca 0.
   - Extensible sin hacer el trabajo de F8-6 ni F8-7: las cifras salen de una tabla `&[(&str, fn(&GrupoVersion) -> Option<f64>)]` (mediana de plan a finish, rondas medias, % a la primera, hallazgos por severidad, media de tokens por fase). F8-7 añade filas; F8-6 añade un campo de sección a `InformeVersion`. Sin traits ni registros.
2. **Tiempo por carril** (P9): `Fila` gana `carril: Option<String>`, leído del frontmatter en `fila()` (`Tarea::carril` en `tarea/modelo.rs:388`). Las tareas de la 0.16 quedan en `None`. El informe llama a `por_version` sobre las filas de cada carril y toma `mediana_total_min`.
3. **Verificaciones repetidas por versión**: `orden` ya calcula `ci_tareas` (`metricas/mod.rs:194`). El informe recibe un mapa `(proyecto, id) -> Option<u64>` y suma por versión; una tarea sin leer deja la cifra de su versión en `None`.
4. **Auditorías** (RR-05):
   - `Auditorias { interna: Presente(ruta) | Pendiente, externa: Presente(ruta) | Pendiente | NoAplica }`.
   - Se buscan por nombre en `docs/auditoria/`: `AUDITORIA-vX.Y.Z*.md` y `AUDITORIA-EXTERNA-vX.Y.Z*.md`.
   - La externa solo aplica cuando la versión es **mayor** frente a la anterior (sube el primer componente semver; ver decisión 1).
   - Solo el mecanismo: no lanza nada ni bloquea; el informe lo dice como pendiente. Las auditorías existentes con fecha en el nombre quedan como histórico.
5. **Flag** `tc2 metricas --informe vX.Y.Z` (en `opciones`, `metricas/mod.rs:86`), incompatible con `--por-version`:
   - Línea: `metricas ok ... version=X anterior=Y|ninguna auditoria-interna=presente|pendiente auditoria-externa=presente|pendiente|no-aplica`.
   - Tabla markdown Cifra / anterior / actual / Δ, una por proyecto.
   - Con `--json`, el hermano `informe`, igual que `por_version` en `con_datos_y_ci`.
   - Textos nuevos en `i18n/catalogo/metricas.rs`.
6. **"Ningún cambio del método sin dato"** (parte b), en `review`, con el patrón de la autorrevisión 4D (`revision/operacion.rs:185-198`, `tarea/cuerpo.rs:312`):
   - Clave nueva `rutas_metodo: [globs]`, vacía por defecto (vacía = no se comprueba; no afecta a proyectos de usuario). En este repo: `plugin/skills/**`, `crates/tc2/src/plan/plantillas.rs`, `crates/tc2/src/plan/roles.rs`.
   - Si una ruta del diff casa y la tarea se aprobó con versión ≥ `METODO_CON_DATO_DESDE`, `review` exige en `tarea.md` una sección `## Dato que lo motiva` con al menos una línea que cite `vX.Y.Z` y una cifra. Si falta: `rechazada motivo=metodo-sin-dato`.
   - `git::ficheros_de_rama` se sube de `seleccion_de` (`revision/mod.rs:491-505`) a `paso`: se calcula una vez y se pasa a la selección y a la comprobación.

## Reutilizacion (Regla 4D)

**Se usa lo que ya existe:**
- `metricas::agregado::por_version` y `GrupoVersion`: son las cifras del informe, también las de tiempo por carril (filtrando antes). No se duplica ninguna media ni mediana.
- `distribucion::comparar` (ya en `agregado.rs:133` y `release/mod.rs:102`) para "la anterior" y para detectar la versión mayor.
- `metricas::mod.rs`: `opciones`, `fuente::abrir/filas`, `hasta_con_ramas`, `ci_de_filas`, `con_datos_y_ci`, `celda`, `decimal`, `minutos`, `millones`. La tabla usa los formatos de `tabla_versiones`.
- `git::ficheros_de_rama` (`git/diff.rs:26`): se sube un nivel, no se duplica.
- `confianza::cierre::compilar_glob` (`confianza/cierre.rs:246`, ya usado por `carril::minimo`) para `rutas_metodo`. **No** se crea un tercer compilador de globs.
- `Cuerpo::seccion` y la puerta por versión de `exige_autorrevision_4d`.
- Validación de globs: `config/validar.rs::glob_malo` y `Regla::Glob` de `claves.rs`, como `rutas_carril`.
- Fixtures: `fila::tests::doc_016` y el constructor `f(...)` de `agregado.rs` (gana `carril`).

**Se crea nuevo, con motivo:**
- `metricas/informe.rs`: nada compara dos grupos; `tabla_versiones` los lista.
- `Fila::carril`: P9 pide tiempo por carril y `Fila` no lo lleva (`fila.rs:47-76`).
- Clave `rutas_metodo`: `rutas_carril` sube el carril mínimo, otro efecto; reutilizarla mezclaría dos reglas.

## Lo que el rol no cubrio

Solo ha mirado arquitectura. Sin revisar:
- **Riesgos**: una cifra inventada en `## Dato que lo motiva`, un renombrado que esquiva `rutas_metodo`.
- **Dominio**: qué cuenta como "método", qué es "versión mayor" en 0.x, si una prerelease puede ser "la anterior" (van a decisiones).
- **Pruebas** más allá de los mínimos de abajo.

Contra los criterios:
- "Cumple F8-3 y los requisitos que cita": cubre tokens, tiempo por carril, rondas, hallazgos y verificaciones repetidas (P9), más auditoría interna por versión y externa por mayor. Que sean "las" cifras de RR-05 no lo ha validado el dominio.
- "Ningún cambio del método sin dato": comprobación en `review` limitada a rutas declaradas; que sean todo "el método" es una suposición.

## Riesgos aceptados y que los contiene

- **Comprobación del dato sintáctica** (versión y número; no verifica la cifra). Arquitectura. La contiene la revisión por pares, con el informe a mano.
- **Tareas de la 0.16 sin carril**: salen en "sin carril (n=…)". Arquitectura. Lo contiene el propio informe, que no reparte.
- **Verificaciones repetidas sin red**: sin token, `—`. Arquitectura. Lo contiene `ci_de_proyecto` (parcial → `None`) y la línea `ci-sin-leer`.
- **Auditorías por nombre de fichero**: mal nombrado → "pendiente". Arquitectura. Falla del lado de avisar de más.

## Plan de pruebas

**Criterio 2 (F8-3 / P9 / RR-05)** — 3 tests:
1. `informe::frente_a_anterior` con 0.9.0, 0.10.0-dev, 0.10.0 y grupo sin versión: anterior correcta según decisión 2; la de 0.9.0 es `None`; el grupo sin versión nunca es anterior; `—` cuando falta un lado. *Mutación*: tomar `grupos[i+1]` o el grupo `None`; pintar 0 en vez de `—`.
2. Carril y CI por versión: dos carriles y un mapa de CI con una tarea sin leer → mediana por carril = `por_version` filtrada; CI de esa versión `None`. *Mutación*: tratar `None` como 0 al sumar.
3. Auditorías: 1.4.0→2.0.0 con `AUDITORIA-EXTERNA-v2.0.0.md` → `presente`; 2.0.0→2.1.0 → `no-aplica`; mayor sin fichero → `pendiente`. *Mutación*: comparar el segundo componente.

**Criterio 1 (ningún cambio del método sin dato)** — 2 tests:
1. `metodo_con_dato(rutas, globs, cuerpo, version_approve)`: ruta que casa sin sección → `Err("metodo-sin-dato")`; con sección que cita `v0.20.0` y una cifra → `Ok`. *Mutación*: quitar la comprobación o aceptar sección vacía.
2. `rutas_metodo` vacía, aprobada antes de `METODO_CON_DATO_DESDE`, o ruta que no casa → no se exige. *Mutación*: quitar la puerta por versión.

Ninguno es pesado (todo puro, sin red ni escala).

## Lo que necesita decision de una persona

**El checkpoint humano es obligatorio**: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

1. **"Versión mayor" en 0.x**: ¿solo el primer componente (0.x → 2.0) o también el segundo en 0.x? Propuesta: solo el primero.
2. **¿Una prerelease puede ser "la anterior"?** Propuesta: sí, como ordena hoy `por_version`.
3. **¿Dónde se publica el informe?** Propuesta: stdout, sin escribir. Alternativa: `docs/auditoria/INFORME-vX.Y.Z.md`.
4. **¿La auditoría pendiente bloquea?** Propuesta: solo avisa.
5. **Rutas de "el método"** en este repo: `plugin/skills/**`, `crates/tc2/src/plan/plantillas.rs`, `crates/tc2/src/plan/roles.rs`.
6. **`METODO_CON_DATO_DESDE`**: la versión en que se publique esta tarea.

**Respuestas de la persona (2026-12-07):**
- Troceo: sí, en parte a y parte b.
- Decisión 1: versión mayor = solo sube el primer número.
- Decisión 3: el informe solo por stdout, sin fichero.
- Decisión 4: la auditoría pendiente solo avisa (exit 0).
- Decisiones 2, 5 y 6: no preguntadas; se aplica la propuesta del plan (prerelease puede ser la anterior; las tres rutas propuestas; `METODO_CON_DATO_DESDE` = versión en que se publique la parte b).

## Troceo

### Parte a: informe por versión frente a la anterior y auditorías
`Fila::carril`, `metricas/informe.rs`, flag `--informe vX.Y.Z` (texto y JSON), catálogo i18n y los tests 1 a 3 del criterio 2. Entregable sola.
Duracion estimada: 60 min
- [ ] `tc2 metricas --informe vX.Y.Z` da la línea `version=X anterior=Y|ninguna auditoria-interna=... auditoria-externa=...` y una tabla Cifra / anterior / actual / Δ con tokens por fase, mediana de tiempo total y por carril, rondas, % a la primera, hallazgos por severidad y verificaciones repetidas; con `--json`, el hermano `informe`
- [ ] Una cifra sin dato en un lado sale `—`, nunca 0; el grupo sin versión nunca es la anterior (test de `informe::frente_a_anterior`)
- [ ] La auditoría externa solo aplica si sube el primer número semver; sin fichero en `docs/auditoria/` sale `pendiente` y el exit sigue siendo 0 (test)
- [ ] Reutiliza `por_version`, `distribucion::comparar` y los formatos de `tabla_versiones`; `cargo test` y `cargo clippy -- -D warnings` en verde

### Parte b: ningún cambio del método sin dato
Clave `rutas_metodo` (claves, validación, config), subir `ficheros_de_rama` de `seleccion_de` a `paso`, la comprobación pura junto a `exige_autorrevision_4d`, el motivo `metodo-sin-dato` y los tests 1 y 2 del criterio 1. Depende de la parte a solo para que el dato citado tenga de dónde salir.
Duracion estimada: 45 min
- [ ] Con `rutas_metodo` declarada y un diff que casa, `tc2 review` sin sección `## Dato que lo motiva` (versión `vX.Y.Z` y una cifra) sale `rechazada motivo=metodo-sin-dato` (test de `metodo_con_dato`)
- [ ] Con `rutas_metodo` vacía, ruta que no casa o tarea aprobada antes de `METODO_CON_DATO_DESDE`, no se exige nada (test)
- [ ] `ficheros_de_rama` se calcula una sola vez en `paso` y se usa `confianza::cierre::compilar_glob`, sin un tercer compilador de globs; `cargo test` y `cargo clippy -- -D warnings` en verde

**Alternativas descartadas:**
- Informe dentro de `tc2 release`: confunde versión del proyecto con versión del método y acopla red y plataforma a `metricas`.
- Orden nueva `tc2 informe`: duplicaría `opciones`, `fuente` y `ci_de_filas`; un flag respeta P8.
- Exigir la cifra en `approve`: en diseño aún no se saben las rutas; en `review` el diff existe.
