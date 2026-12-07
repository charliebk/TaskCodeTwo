# Plan — TASK-058b: hallazgos por severidad y «a la primera» (parte b de TASK-058)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 45 min (de la rama abierta al cierre con merge; senales: dependencia unica TASK-058a ya cerrada; extension de `Fila`/`GrupoVersion`/`fuente` sin orden CLI nueva; parsers puros sobre textos ya en el `Estado`; evidencia `--hasta 2026-11-13` en los mismos dos repos de TASK-058a; sin origen ni lote)

**Objetivo.** Que `tc2 metricas` (tabla por tarea y `--por-version`) muestre hallazgos por severidad (CRITICO / IMPORTANTE / MENOR [/ desconocida]) y el porcentaje «a la primera» por version y repo, reproduciendo el 0 % (0.16) y el 4–5 % (0.14) de `docs/auditoria/EFECTO-016-2026-11-13.md`.

**Regla de negocio ya fijada en taskctl 0.16** (`grupos-metricas.ts` / `informe-revision.ts` / `versiones-metricas.ts`; comprobado en el plugin):
- «A la primera» = `rondas == 1` y veredicto de la ronda 1 `aprobada` (cubre `aprobada-con-correcciones` via `/^aprobada\b/`); % con un decimal sobre las tareas con revision (`conRevision`); sin revision no cuenta como no aprobada.
- Hallazgos: una vez por `(revisor, id)` sumando todas las rondas; severidad de la ultima ronda que lo reconoce; `porSeveridad = null` (sin dato, no cero) si falta tabla en algun informe; suma al grupo solo las tareas con tabla en todos.

**Que se crea / extiende y en que orden:**
1. `metricas/hallazgos.rs` (nuevo, puro): `leer_tabla_016(texto) -> Option<Vec<HallazgoLeido>>` (primera tabla bajo `## Hallazgos`, columnas por nombre ID/Estado/Severidad[/Origen], marcador «sin hallazgos», severidad = primera palabra normalizada); `veredicto_informe` / `veredicto_ronda` (mismas reglas fail-closed que taskctl); `resumir_016(informes)` y `resumir_20(informes_tarea)` → `ResumenHallazgos { por_severidad: Option<[u32;4]>, sin_tabla: bool }` + `aprobada_a_la_primera(rondas, veredicto_r1)`.
2. Extender `Fila` y `fila(...)`: campos `hallazgos`, `veredicto_ronda1`; la firma de `fila` pasa a recibir textos de informes (no solo nombres) o un segundo paso puro `con_hallazgos`.
3. Extender `fuente::filas`: leer blobs de `revision/informe-revision-*.md` (0.16) y `revision/revision-ia-*.json` (2.0, `InformeTarea` ya en `hallazgos`); para 2.0, `rondas = max(InformeTarea.ronda)` (TASK-058a dejo esto a la parte b) y «a la primera» = `rondas==1 && veredicto==Verde` del JSON de ronda 1; conteo 2.0 = unicos `(revisora, id)` sobre todos los JSON (abiertos y cerrados), severidad de la ronda mas alta.
4. Extender `GrupoVersion` / `por_version`: `aprobadas_primera`, `pct_aprobada_primera`, `con_hallazgos`, `sin_tabla_hallazgos`, `hallazgos_por_severidad`; tablas i18n y JSON (`fila_json` / `grupos_json`) con columnas `a la primera` y CRITICO/IMPORTANTE/MENOR.
5. Evidencia manual: `tc2 metricas --por-version --hasta 2026-11-13 --repo ToolsaWeb --repo OpenDockTrading` → 0 % en 0.16 y 4–5 % en 0.14; anotar diferencia si la hay.

API publica anadida: `metricas::{resumir_hallazgos…, ResumenHallazgos}` (o reexport minimo) para TASK-087 / F8-7; sin E/S.

## Reutilizacion (Regla 4D)

- `tabla_md::{celdas, tabla, celda}` (`tabla_md.rs`): unico lector de filas `|…|`; el parser 016 se apoya en `celdas` y anade localizacion de `## Hallazgos` (taskctl ignora bloques de codigo: hay que portar ese filtro o documentar la divergencia).
- `fila::ronda_de_informe` + `fuente::informes_de`: nombres de informes 0.16; se reutilizan y se lee el contenido con `Estado::leer_varios`.
- `hallazgos::{InformeTarea, AceptadoDe, Severidad, Dictamen}` y `revision::guardar` (ruta `revision-ia-<sha12>.json`): fuente 2.0 ya persistida por F6-5; no se llama a la API de la plataforma desde `metricas`.
- `agregado::por_version` / `redondeo` / `GrupoVersion`: se extiende el resumen; no se crea un segundo agrupador.
- Fixture `tests/fixtures/metricas/paridad-taskctl-metricas.json` (ya trae `aprobadasPrimera`, `pctAprobadaPrimera`, `hallazgosPorSeveridad`): ampliar corpus/generador para paridad de hallazgos y «a la primera»; test `paridad_con_taskctl_metricas` se ensancha.
- Catalogo `i18n/catalogo/metricas.rs` (`CABECERA_*`, `NOTA_VERSIONES`): se actualiza, no se duplica.
- Patron de orden / `--json` de TASK-058a: sin flags nuevos.

**No se reutiliza, y por que:**
- `hallazgos::veredicto` / `validar`: validan JSON de respuesta de revisora, no tablas Markdown 0.16 → otra forma, otro contrato (Disfraz si se forzan).
- Origen (impl/plan/especif.): lo tiene taskctl en la segunda tabla; los criterios de TASK-058b y EFECTO no lo piden → fuera de este trozo (Diluvio).
- Llamar a `Plataforma::leer_revision` en `metricas`: rompe el modelo solo-lectura local de TASK-058a; el JSON en la rama de estado ya es la anotacion materializada.
- Reescribir `lote::informe` («Hallazgos sin corregir: no disponible (TASK-058b)»): el criterio es la orden `metricas`, no el informe de lote.

## Lo que el rol no cubrio

- Criterio 1 (salida + fuentes): la forma y el acoplamiento si; no se ha vuelto a ejecutar `taskctl metricas --por-version` sobre ToolsaWeb/OpenDockTrading en este brainstorm para citar el % exacto actual (la evidencia de cierre lo medira; EFECTO fija 0 % / 4–5 %).
- Criterio 2 (reproducir % EFECTO): se propone el metodo; no se ha recalculado aqui fila a fila el 4–5 % de 0.14.
- Casos limite (riesgos): informes solo-prosa, tablas dentro de fences, JSON `revision-ia` ilegible, tareas 2.0 sin JSON guardado, ronda `ligera`.
- Reglas de dominio no reabiertas: equivalencia exacta Verde ↔ `aprobada` (+ MENOR), y si «desconocida» debe salir en la tabla de `--por-version` aunque EFECTO no la cite.
- Estrategia de pruebas exhaustiva / cobertura: solo el presupuesto de tests por criterio abajo.

## Riesgos aceptados y que los contiene

- **Lectura de todos los blobs de `revision/`** (arquitectura): coste O(informes) por repo; contenido tipico pequeno; misma lectura en bloque que `estado::tareas`. Contiene: `leer_varios` por carpeta, sin red.
- **Sin detector de fences en Rust hoy** (arquitectura): un `## Hallazgos` citado en un bloque de codigo podria contar. Contiene: portar el filtro minimo de taskctl (`dentroDeBloque`) en el parser 016, o anotar divergencia en Resultado si se descarta por tiempo.
- **Grupo 0.16 crecio desde el 13-11** (heredado TASK-058a): `--hasta 2026-11-13`; OpenDockTrading puede seguir mostrando 3 tareas 0.16 (TASK-069) — el % «a la primera» de esas tres sigue siendo 0 si ninguna aprobo en ronda 1.
- **Repos**: evidencia solo cifras agregadas; fixtures sinteticos.

## Plan de pruebas

Tests nuevos por criterio (1–3; mutacion que los pone en rojo):

**Criterio 1 — `tc2 metricas` da hallazgos por severidad y % «a la primera» (0.16 tablas + 2.0 revision-ia).**
- `resumir_016_cuenta_una_vez_por_revisor_id`: dos informes (ronda 1 y 2, mismo revisor+ID, severidad que cambia) → un hallazgo con la severidad de la ronda 2; sin tabla en uno → `por_severidad = None`. Mutacion: sumar filas de todas las tablas sin clave revisor+ID.
- `a_la_primera_solo_ronda_1_aprobada`: `rondas=1` + veredicto aprobada → true; `rondas=1` + cambios-solicitados → false; `rondas=2` + ronda1 aprobada → false. Mutacion: usar solo `rondas==1` sin mirar veredicto.
- `fuente_20_desde_informe_tarea`: JSON `revision-ia-*.json` con `ronda=1`, `veredicto=verde`, un `AceptadoDe` MENOR → `rondas=Some(1)`, `aprobada_a_la_primera`, conteo MENOR=1; sin JSON → sin revision / sin hallazgos medidos. Mutacion: seguir derivando rondas solo de `informe-revision-N.md`.

**Criterio 2 — Reproduce 0 % (0.16) y 4–5 % (0.14) de EFECTO.**
- `paridad_por_version_incluye_primera_y_severidad`: el fixture de paridad (regenerado o ampliado) compara `pctAprobadaPrimera` / `aprobadasPrimera` / `hallazgosPorSeveridad` con `por_version`. Mutacion: redondear el % a entero o contar sobre `n` en vez de `conRevision`.
- Evidencia manual (no test automatizado de repos privados): comando de TASK-058a con `--hasta 2026-11-13`; anotar % por fila 0.14 y 0.16 frente a EFECTO. Motivo de no tercer test unitario: el corpus real no vive en el repo.

Ninguno pesado.

## Lo que necesita decision de una persona

El checkpoint humano es obligatorio: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

Decididas con opcion recomendada (cadena 058a → 058b; consigna Carlos / paridad taskctl):
- Definicion «a la primera» = la de taskctl (`rondas==1` y ronda 1 aprobada / Verde en 2.0).
- Fuente 2.0 = JSON `revision-ia-*` en la rama de estado (anotaciones materializadas), no la API en vivo.
- Origen de hallazgos: **fuera** de TASK-058b (F8-6 / ampliacion si hace falta).
- Datos de evidencia: mismos repos locales ToolsaWeb y OpenDockTrading, solo lectura, `--hasta 2026-11-13`.

Pendiente de la persona: aceptar este plan (45 min, sin troceo adicional) y la omision de origen / informe de lote.
