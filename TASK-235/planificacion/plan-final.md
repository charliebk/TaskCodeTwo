# Plan — TASK-235: check carril parte a: puerta del plan aprobado en tc2 carril (troceo de TASK-180b)

(Lo consolida el unificador a partir de 2 roles: arquitectura, riesgos; los desacuerdos se señalan, no se promedian. Reaprovecha el plan de TASK-180b, sección Troceo, parte a, con las rutas y líneas comprobadas en `develop` dfa8b4df.)

## Enfoque propuesto

Duracion estimada: 120 min (de la rama abierta al cierre con merge; señales: 4 ficheros de código (`seleccion/carril.rs`, `git/estado.rs`, `plataforma/github.rs`, catálogo `i18n/catalogo/seleccion.rs`), `docs/referencia.md` y `.en.md`, `tests/carril.rs` con firma SSH de fixture, 2 criterios, sin E2E ni CI de workflows; la estimación de la tarea da 95-144)

Solo tc2; ni `.github/` ni el lint (eso es TASK-236). Quien decide el rojo es `tc2 carril` (arquitectura), y la puerta lee el quién, nunca el qué (riesgos). Orden:

1. **Mapeo de firma compartido** (arquitectura): en `crates/tc2/src/plataforma/github.rs`, el paso `CommitApi` → `Firma` (l. 308-324, 1162-1167) pasa a una función que usan `firma_commit` (l. 1152) y `tc2 carril`; `CommitApi` gana `sha` para cruzar el JSON con el commit pedido (riesgos, modo 2).
2. **Búsqueda del approve** (arquitectura): una función nueva en `crates/tc2/src/git/estado.rs`, junto a `Sello` (l. 558) y `mensaje_de` (l. 280): `aprobacion_vigente(git, dir, referencia, id)`. Lee el blob actual de `ruta_plan_final(id)` (`plan/plantillas.rs:124`) en la referencia de `estado::leer` (`estado/lectura.rs:168`), busca con `git log --fixed-strings --grep="Plan-Blob: <blob>"` y se queda con el último commit cuya anotación (`estado::anotacion_de`, `estado/pendientes.rs:60`, leída con `AnotacionConDueno::leer`, `estado/dueno.rs:100`) sea exactamente `approve` con ese id o `approve-hito` (riesgos, modo 4: nunca `approve-pedir-cambios`).
3. **`tc2 carril --base <rama> --rama <rama> [--firma <fichero>]`** (`crates/tc2/src/seleccion/carril.rs`, `args` l. 59-77, `paso` l. 86-123):
   - sin `--base`: igual que hoy más `puertas=sin-evaluar` (uso local; los tests de `tests/carril.rs` no cambian);
   - con `--base`: `carril::politica(efectivo, tipo, (base, rama), &config)` (`carril.rs:335`); `tipo` de `tarea.md`, o `release` sin tarea con `base=main` y `rama=develop`; `sin-fila` o `carril-no-admitido` dan rojo;
   - si `Politica.plan`, la puerta del plan en cada tarea de la rama (la tarea o sus partes, como `declarado_de`, l. 129-145): sin `--firma`, `rechazada motivo=puerta puertas=falta:firma-sin-leer aprobaciones=<sha,...>`; con `--firma` (array JSON de `GET repos/{r}/commits/{sha}`), cada SHA tiene que estar en el fichero con su `sha` y pasar `Firma::cuenta_como_aprobacion` (`plataforma/mod.rs:124`) contra `identidad::personas_de_base` (`identidad.rs:352`, `origin/develop`, sin red);
   - puertas aún sin imponer, en rojo con motivo literal (decisión de Carlos del 2026-12-19): fila `hotfix` → `falta:revision-ia-sin-imponer`; carril `riesgo-alto` con 2 o más personas → `falta:d6a-sin-imponer` (D6a, ADR F1-10 l. 538-541);
   - con todo cumplido, `carril ok ... puertas=ok`; si falta algo, `rechazada motivo=puerta` conservando las claves del carril para el resumen del check.
4. **Contrato y ayuda**: `USO_CARRIL` y diagnósticos nuevos (es/en) en `i18n/catalogo/seleccion.rs`; `docs/referencia.md` y `docs/referencia.en.md`; cabecera del módulo (`seleccion/carril.rs:1-21`, que hoy dice «Imponer las puertas del carril es de TASK-180b»).

## Reutilizacion (Regla 4D)

- `Firma::cuenta_como_aprobacion` — `crates/tc2/src/plataforma/mod.rs:124` — reglas 1-4 de F1-6 D3; hoy sin uso en producción (solo tests: `tests/plataforma.rs`, `tests/plataforma_e2e.rs:364`, `tests/plataforma_gitlab.rs`, `tests/plataforma_gitlab_e2e.rs`). Se usa tal cual; la regla 5 (`Plan-Blob`) la añade la búsqueda nueva (arquitectura).
- `CommitApi`/`VerificacionApi` y el mapeo de `firma_commit` — `crates/tc2/src/plataforma/github.rs:308-324` y `1152-1168` — se extrae a una función y la usan los dos; no se escribe otro deserializador (arquitectura).
- `identidad::personas_de_base` — `crates/tc2/src/identidad.rs:352` — lista de `origin/develop`, nunca del worktree (arquitectura y riesgos).
- `carril::politica` — `crates/tc2/src/carril.rs:335` — da `plan` y la fila; no se añade un `if tipo == "hotfix"` suelto (arquitectura).
- `config::de_base_o_suelo` — `crates/tc2/src/config/mod.rs:598` — ya lo llama `paso` (`seleccion/carril.rs:92`).
- `seleccion::orden::tarea_de_estado` — `crates/tc2/src/seleccion/orden.rs:460` — y el recorrido de partes de `declarado_de` (`seleccion/carril.rs:129-145`), que se generaliza para devolver las tareas leídas en vez de copiarlo.
- `PLAN_BLOB` (`plan/aprobar.rs:47`), `NOMBRE` (l. 41), `NOMBRE_HITO` (l. 279), `ruta_plan_final` (`plan/plantillas.rs:124`), `estado::anotacion_de` (`estado/pendientes.rs:60`), `AnotacionConDueno::leer` (`estado/dueno.rs:100`), `git::estado::mensaje_de` (`git/estado.rs:280`).
- Nuevo: `aprobacion_vigente` en `git/estado.rs`. No sirve `revision::operacion::aprobada_desde` (`revision/operacion.rs:197`, usada por la revisión): lee la tabla de Transiciones de `tarea.md`, que se edita como texto (el qué, no el quién; riesgos, modo 1).

## Desacuerdos entre roles, y como se resuelven

- **Comportamiento sin `--base`** — arquitectura: sin `--base` la orden es informativa (`puertas=sin-evaluar`) para no romper el uso local ni los tests de la 180a / riesgos: acepta, pero avisa de que un yml que no mire `puertas` daría verde con un tc2 nuevo — gana arquitectura en esta parte, con la condición de riesgos trasladada a TASK-236: el workflow solo da verde con `resultado=ok` **y** `puertas=ok`. Motivo: sin `--base` no hay base ni rama reales para elegir fila, y exigirlo rompe la orden local sin ganar seguridad (el check solo lo publica el workflow).
- **Dónde se cruza el JSON con el commit** — arquitectura lo ve como coste de las dos pasadas / riesgos lo pone como el riesgo que más le preocupa — no es desacuerdo de fondo; gana la forma estricta de riesgos: `sha` obligatorio en cada objeto y coincidente, o rojo `firma-de-otro-commit`.
- **Riesgo alto con una sola persona** — el objetivo de la tarea resume «riesgo alto en rojo hasta la parte c» / el plan de TASK-180b (que Carlos aprobó como «lo recomendado») y el ADR F1-10 D6a limitan el rojo a 2 o más personas — gana el plan de la 180b: con una persona D6a no existe (rige D4a de F1-5) y no hay puerta sin imponer; un rojo ahí bloquearía sin motivo. Queda anotado en Decisiones de la persona.
- **Release sin tarea** (riesgos, modo 6) — arquitectura no lo trata — rojo `sin-tarea` (fallo cerrado). Solo afecta al repo E2E; se anota.
- Salida que faltó: dominio y testing — no se lanzaron (2 roles por complejidad). El plan de pruebas lo redacta el unificador con los modos de fallo de riesgos.

## Riesgos aceptados y que los contiene

- Un commit sin firmar posterior con el mismo `Plan-Blob` deja el check en rojo (denegación, no falso verde) — riesgos — se arregla con otro `tc2 approve`.
- Tareas aprobadas con la 0.16, sin approve firmado, quedan en rojo — riesgos — salida: volver a aprobar.
- Release `develop`→`main` con diff de funcionalidad o más queda en rojo `sin-tarea` — riesgos — hoy solo la usa el repo E2E; decide la persona.
- El verde se queda viejo si se desaprueba o se replanifica sin commit nuevo en el PR — plan de la 180b — se documenta en `docs/ci/carril.md` en TASK-236; relanzar se reabre en la parte c.
- Suposición no verificada: el GITHUB_TOKEN con `contents: read` devuelve `commit.verification` y `committer` de un commit de la rama de estado — se comprueba en el primer run E2E de TASK-236.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; se respeta). Todos en `crates/tc2/tests/carril.rs`, con repo git real, rama de estado de fixture y approve firmado con clave SSH y `allowed_signers` (patrón de `tests/aprobar.rs:112-168`); la firma de plataforma, como JSON de fixture con la forma de `GET commits/{sha}`.

- C1 (rojo sin aprobación del plan):
  1. Funcionalidad con `plan_aprobado: true` en `tarea.md` y sin commit approve → `rechazada motivo=puerta puertas=falta:sin-aprobacion`; y riesgo alto con 2 personas y approve válido → `falta:d6a-sin-imponer`. Mutación que lo detecta: leer el campo del yaml o la tabla de Transiciones.
  2. Approve firmado pero con `Plan-Blob` distinto del `plan-final.md` actual (replanificado), y JSON cuyo `committer` no está en la lista o es `web-flow` → rojo. Mutación: quitar la regla 5 o `cuenta_como_aprobacion`.
  3. JSON de otro commit (o sin `sha`) y JSON que no se parsea → rojo `firma-de-otro-commit` / `no-se-pudo-comprobar`; sin `--firma` → `falta:firma-sin-leer` con `aprobaciones=<sha>`. Mutación: no cruzar el SHA o tratar el error como aprobado.
- C2 (verde con las puertas cumplidas):
  1. Funcionalidad con approve firmado vigente y JSON verificado de una persona de la lista → `carril ok puertas=ok`; el mismo caso con un approve de hito con varios `Plan-Blob` (la tarea no es la primera) → verde. Mutación: leer solo el primer trailer.
  2. Errata/fix contra `develop` sin approve → `puertas=ok` (el carril no exige plan), y sin `--base` → `puertas=sin-evaluar` como hoy. Mutación: exigir plan en todo carril o romper la compatibilidad de la 180a.

## Lo que necesita decision de una persona

- Aprobar este plan con `tc2 approve TASK-235` (RR-04): no vale hasta entonces y no se implementa nada antes.
- Las demás decisiones abiertas se han resuelto con la opción más segura (ver la última sección).

## Troceo

No se trocea aunque pase de 60 min: es un único cambio de comportamiento de una orden (búsqueda, cruce de firma y puerta) cuyas piezas no tienen efecto por separado. Una búsqueda sin puerta o una puerta sin cruce de SHA serían código muerto o una puerta falsificable publicada a medias, y cada parte pagaría otra vez revisión, CI y cierre (unos 60-90 min por vuelta).

## Decisiones de la persona

- **Riesgo alto con una sola persona en la lista**: se evalúa como funcionalidad (solo plan aprobado), sin rojo de D6a, según ADR F1-10 D6a y el plan de la 180b. Si Carlos prefiere rojo siempre en riesgo alto hasta la parte c, es una condición más en la misma función.
- **Release `develop`→`main` sin tarea y con diff que exige plan**: rojo `sin-tarea` (fallo cerrado). Afecta solo al repo E2E; se reabre en la parte c o en una tarea propia si Carlos lo pide.
- **Tarea troceada con letras**: se exige approve vigente en todas sus partes (la opción más estricta).
- **Tareas aprobadas con la 0.16**: rojo; la salida es volver a aprobar con `tc2 approve`.
- **Hotfix**: rojo `revision-ia-sin-imponer` hasta la parte c (TASK-237), como decidió Carlos el 2026-12-19.
