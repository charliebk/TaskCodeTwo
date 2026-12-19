# Plan — TASK-058c: minutos de CI repetidos por la API (parte c de TASK-058)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 60 min

Senales: heuristica simple (1 punto; una dependencia, TASK-058b, ya en `develop`); el objetivo de esta parte ya presupuesta ~60 min; un metodo con cuerpo por defecto en el puerto, un modulo puro y un bloque de salida. No hay orden nueva. `fila` y `por_version` no cambian (la paridad de TASK-058a compara esos campos). La rama `feature/task-058-f8-1-metricas-tiempo-por-fase-rondas-hal` se abre en `start`; el cierre es el merge `--no-ff` en `develop`.

La cifra que da `tc2 metricas` es el numero de pares `(arbol, perfil)` con mas de una linea `ejecutada`. No son minutos de reloj: la linea de F5-2 (`docs/ci/verificacion-reutilizable.md`, el bloque «La linea») no lleva duracion, y el publicador solo la escribe con el check en verde (`xtask/src/workflows.rs`, la cadena `arbol=$arbol ... $estado`). Llamar a ese conteo «minutos» seria la cifra de TASK-403 fingida.

Por tarea (PR): las lineas de los check-run verdes `verificacion` de la app `puertas::ID_ACTIONS` (15368) en los commits de ese PR. Por repo: las mismas lineas, reagrupadas por `(arbol, perfil)` en el repo entero. No es la suma de las tareas: una `ejecutada` en el PR A y otra en el PR B del mismo par cuenta en el repo y en ninguna de las dos tareas. `reutilizada` no suma. No se sigue `reutilizada de <commit>` a otro check: ese commit entra cuando se lee su propio PR.

`null` (en texto, «—») es «no se leyo»: sin credencial, sin PR para la `rama`, GitLab (`no-soportada`) o lectura fallida. `0` es «se leyo y no hay par repetido». El fallo de un repo no tumba la tabla local de los demas: la linea sigue `metricas ok` y la clave `ci-sin-leer` nombra el proyecto. Sin token, igual que hoy: las tablas de TASK-058a/b salen y el proceso acaba en 0. El conector es `identidad::conectar_produccion` por cada raiz de `--repo` (el `origin` de ese repo, no el del cwd); persona si hay token, si no agente, como `board`.

La nota va siempre, en texto y en JSON, lea o no la API. Cita la fuente y dice que no se reproduce. No imprime 15 ni 44 como medida.

Orden:

1. `metricas/ci.rs`, puro: parseo de la linea y `repetidas` sobre un saco de textos (por PR y, otra vez, por repo).
2. En `Plataforma`, `verificacion_de_rama(rol, rama) -> Paso<Option<(u64, Vec<String>)>>`, por defecto `rechazada motivo=no-soportada` (igual que `leer_revision`). GitHub: `pulls?head&state=all` del propio repo (el mas reciente), commits del PR y el `output.summary` de cada check-run verde `verificacion` de la app 15368. `ronda::CheckRun` ya trae `output.summary`. Tope `conexion::MAX_PAGINAS`; al pasarlo, ese PR queda `ci-sin-leer`, no un parcial callado. GitLab no se implementa: la linea vive en el artefacto `.tc2/cache-verificacion-<perfil>.txt` y F5-2 declara que nadie la lee.
3. `fuente::filas` devuelve tambien la `rama` (`TareaV1.rama: String`, `Tarea.rama: Option<String>`). No entra en `Fila`.
4. `metricas::orden` une por `rama`, escribe la tabla aparte (no se ensancha `CABECERA_FILAS` ni la de versiones: `orden_metricas_uso_y_json` afirma un trozo de esa fila) y el JSON hermano `ci` (`por_tarea`, `por_repo`, `nota_task_403`). `lib.rs::orden_metricas` pasa el conector. El comentario de `metricas/mod.rs` que deja la parte c fuera se actualiza.

Firma, dentro de `Plataforma`:

```rust
fn verificacion_de_rama(&self, rol: Rol, rama: &str) -> Paso<Option<(u64, Vec<String>)>> {
    let _ = (rol, rama);
    Err(no_soportada_verificacion())
}
```

## Reutilizacion (Regla 4D)

- `ronda::CheckRun` / `SalidaCheck.summary` y `Endpoint::CheckRuns`: el check-run ya se deserializa con el resumen. `CheckRunApi` de `github.rs` (solo nombre, estado, conclusion, app) no sirve; no se duplica el struct.
- `puertas::ID_ACTIONS` (15368): el mismo origen que F5-2 y que `checks_del_modelo`. No se copia el literal.
- `conexion::leer_paginas` y `MAX_PAGINAS`: el tope que ya usa `prs_abiertos` y `leer_revision`.
- `identidad::conectar_produccion`: el mismo cierre que `board` (`Consulta` no configurada / sin credenciales no es un error de la orden).
- `fuente::filas`, `fila`, `por_version`, `Informe` y el `--json` de `con_datos`: se extienden. La firma publica `metricas::{fila, por_version, Fila, GrupoVersion}` queda.
- Dobles de `Plataforma` en `tests/comun/plataforma.rs`, `tests/revision.rs`, `tests/lote.rs`, `tests/auto.rs`, `tests/tablero.rs`: el metodo nuevo tiene cuerpo por defecto, asi que no hay que tocarlos. El test de esta tarea usa un doble local.

No se reutiliza, y por que:

- `Plataforma::leer_revision`: lee el check `revision-ia` de la cabeza, exige anotaciones que casen con el titulo y falla si no hay check. El resumen de `verificacion` no es un hallazgo. TASK-058b dejo escrito que `metricas` no llama a `leer_revision` (el JSON de la rama de estado ya es la anotacion).
- `prs_abiertos` y `Endpoint::PrsAbiertos` (`state=open`): una tarea terminada tiene el PR cerrado. La repeticion que hay que medir esta en ese historial.
- `Fila` y `fila()`: son la fila de `tarea.md`, pura, y la paridad con taskctl. Meter aqui textos de check obligaria a todo llamador (TASK-087, F8-7) a pasar la plataforma.
- Los minutos de `lote/informe.rs` y de `estimacion`: calendario del diario o plan→finish. Otro hecho con el mismo nombre.
- Ficheros `.estado/verificar-*.txt` y `.git/taskcode/puertas.log`: son la fuente de los 15 de 44 (EFECTO-016 y el plan de TASK-058a). Esta parte los nombra y no los lee.

## Lo que el rol no cubrio

- Criterio 1: la forma y el puerto, si. No se ha llamado a la API de un repo real: no hay evidencia de un `output.summary` con la linea, solo el contrato del doc y la cadena que escribe el publicador.
- Criterio 2: el porqué sale de `docs/auditoria/EFECTO-016-2026-11-13.md` (TASK-403, fuente `.estado/verificar-selectiva.txt` y `.estado/verificar-completa.txt`; «unos 15 min de 44») y de que la linea no tiene duracion. No se han abierto esos ficheros en ToolsaWeb.
- Por donde se rompe, no visto: resumen truncado por la plataforma, check rojo (el publicador no escribe linea), dos check-run verdes del mismo commit, paginacion al tope.
- Regla de negocio, no cerrada: si «mas de un `ejecutada`» es toda la definicion de «minutos de CI repetidos», o si alguien espera minutos de reloj del job.

## Riesgos aceptados y que los contiene

- **El conteo no son los 15 de 44** (arquitectura). Lo contiene la nota fija, el nombre `repetidas` y el criterio 2. No hay campo numerico con esos minutos.
- **Repo distinto de la suma de tareas** (arquitectura). Lo contiene un solo `repetidas` sobre el saco del repo, y el test que pone una `ejecutada` en cada PR.
- **Sin token, la orden sigue en 0** (arquitectura). Lo contiene el mismo trato que `Consulta` en `board`: la tabla local no depende de la red. Visible porque `ci` va en `null` y la nota sigue.
- **Un 403 o el tope de paginas** (arquitectura). Lo contiene `ci-sin-leer` de ese proyecto, sin recortar en silencio y sin borrar las filas locales.
- **GitLab no aporta lineas** (arquitectura). Lo contiene el cuerpo por defecto `no-soportada`. No se descarga el artefacto.
- **Contar cada check-run verde, no solo el mas nuevo** (arquitectura). Un re-run del mismo commit es otra `ejecutada`. Lo contiene no deduplicar por `origen`: el objetivo pide mas de una linea, y la linea no trae id de run.

## Plan de pruebas

Criterio 1 — `tc2 metricas` da las repeticiones por tarea (PR) y por repo desde las lineas leidas por el puerto.

- `repetidas_si_el_par_tiene_dos_ejecutadas`: dos `ejecutada` del mismo `(arbol, perfil)` → 1; una `ejecutada` y una `reutilizada` → 0. Mutacion: contar `reutilizada` como `ejecutada`.
- `el_repo_no_suma_las_tareas`: una `ejecutada` en el PR 1 y otra del mismo par en el PR 2 → la tarea no tiene repeticion y el repo tiene 1. Mutacion: sumar los conteos por tarea para el repo.
- `github_lee_el_resumen_de_verificacion`: con `Simulada`, un PR cerrado (`state=all`), dos commits, dos summaries verdes de `verificacion` y app 15368; un check `revision-ia` y uno rojo no entran. Mutacion: filtrar por `revision-ia` o quedarse solo con el check mas nuevo del PR.

Criterio 2 — la salida dice que 15 de 44 no es reproducible por la API, y por que.

- `la_nota_nombra_la_fuente_y_no_mide`: texto y JSON traen la nota con `.estado/verificar-selectiva.txt` (o la completa) y que la linea no lleva duracion; no hay clave numerica `15` ni `44`. Mutacion: quitar la nota, o escribir `minutos=15`.
- `sin_credencial_la_tabla_local_sigue`: el binario, como en `orden_metricas_uso_y_json`, acaba en 0, conserva `filas` y aun asi imprime la nota. Mutacion: exigir el puerto para devolver `ok`.

Ninguno pasa de 3 por criterio.

## Lo que necesita decision de una persona

Este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

Recomendado, para aceptar o rechazar:

- La cifra es el numero de pares `(arbol, perfil)` con mas de una `ejecutada`, no minutos del job de Actions. Sacar minutos de `started_at`/`completed_at` pide `actions:read`, no cabe en estos 60 min y sigue sin ser los 15 de 44 (esos son `cargo test` dentro de logs locales de la 0.16, anteriores a la linea).
- Sin credencial o con GitLab, `tc2 metricas` sigue mostrando la tabla local y la nota. La alternativa es fallar la orden entera, y rompe el uso sin red de TASK-058a/b.
- No leer el artefacto de GitLab. La degradacion ya esta declarada en F5-2.
