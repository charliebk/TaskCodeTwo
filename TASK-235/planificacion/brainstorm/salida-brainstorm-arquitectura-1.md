## Enfoque propuesto, con rutas y nombres concretos

La parte a es solo tc2: `tc2 carril` aprende a evaluar la puerta del plan y a decir qué commit hay que leer de la plataforma, pero no llama a la API (el token nunca entra en tc2, precedente de «Ronda anterior» en `revision-ia.yml`). El workflow que la usa es de la parte b (TASK-236); esta parte no toca `.github/` ni el lint.

1. **Argumentos nuevos** en `crates/tc2/src/seleccion/carril.rs` (`args`, l. 59-77): `--base <rama>`, `--rama <rama>` y `--firma <fichero>`. Sin `--base`, la orden se comporta como hoy (informativa, para uso local; los tests de `tests/carril.rs` siguen valiendo) y saca `puertas=sin-evaluar`. Con `--base`, evalúa las puertas.
2. **Política** con `carril::politica(efectivo, tipo, (base, rama), &config)` (`crates/tc2/src/carril.rs:335`), con el `config` que ya carga `paso` (`de_base_o_suelo`, `seleccion/carril.rs:92`). El `tipo` sale de `tarea.md` (`tarea_de_estado`, `seleccion/orden.rs:460`); sin tarea y con `base=main`, `rama=develop`, `release`; si no, vacío. `Err("sin-fila")` o `Err("carril-no-admitido")` dan `rechazada` (falla cerrado, como dice el propio doc de `politica`).
3. **Puerta del plan** (`Politica.plan`, `carril.rs:238-239`): para cada tarea de la rama (la tarea, o sus partes `TASK-NNNa..` si está troceada, como `declarado_de`, `seleccion/carril.rs:129-145`) se busca el commit de aprobación vigente:
   - blob actual de `TASK-NNN/planificacion/plan-final.md` (ruta de `plan::plantillas::ruta_plan_final`, `plan/plantillas.rs:124`) en la misma referencia que lee `estado::leer` (`estado/lectura.rs:168`, `referencia_de_lectura`);
   - el último commit de esa referencia cuyo mensaje lleve `Plan-Blob: <ese blob>` (`PLAN_BLOB`, `plan/aprobar.rs:47`) y cuya anotación (`estado::anotacion_de`, `estado/pendientes.rs:60`, leída con `AnotacionConDueno::leer`, `estado/dueno.rs:100`) tenga orden `approve` con ese id, o `approve-hito` (`NOMBRE_HITO`, `plan/aprobar.rs:279`).
   Sin `--firma`, la orden sale `rechazada motivo=puerta` con `puertas=falta:firma-sin-leer` y la lista `aprobaciones=<sha,...>` para que el workflow pida esos commits. Con `--firma`, cruza cada SHA con su objeto y exige `Firma::cuenta_como_aprobacion(&personas)` (`plataforma/mod.rs:124`) con `identidad::personas_de_base` (`identidad.rs:352`, de `origin/develop`, sin red).
4. **Puertas aún no impuestas** (decisión de Carlos del 2026-12-19, fallo cerrado hasta la parte c): fila `hotfix` contra `main` → `puertas=falta:revision-ia-sin-imponer`; carril efectivo `riesgo-alto` con 2 o más personas en la lista → `puertas=falta:d6a-sin-imponer` (D6a de F1-10, `docs/adr/F1-10-carriles-y-modo-automatico.md:538-541`: con una persona no aplica D6a).
5. **Salida**: con todo cumplido, `carril ok ... puertas=ok`; con una puerta que falta, `carril rechazada motivo=puerta puertas=falta:<motivo>` con las claves del carril, para que el resumen del check siga diciendo el carril.

## Qué se extiende y qué se crea

- Se extiende `seleccion/carril.rs` (args, `paso`, claves `puertas` y `aprobaciones`) y su catálogo (`i18n::catalogo::seleccion`, `USO_CARRIL` y diagnósticos nuevos, es/en).
- Se extiende `plataforma/github.rs`: el mapeo `CommitApi` → `Firma` (l. 308-324 y 1162-1167) pasa a una función `firma_de_commit_api(&str) -> Result<(String, Firma), _>` (o `impl From`) que usan `firma_commit` (l. 1152) y `tc2 carril`. `CommitApi` gana el campo `sha` para cruzar el JSON con el commit pedido. No se escribe un segundo deserializador.
- Se crea **una** función en `git/estado.rs`, junto a `Sello` (l. 558-572) y `mensaje_de` (l. 280): `aprobacion_vigente(git, dir, referencia, id) -> Paso<Option<String>>`, con `git log --fixed-strings --grep="Plan-Blob: <blob>" --format=%H` sobre la referencia y el filtro de la anotación. No vale `revision::operacion::aprobada_desde` (`revision/operacion.rs:197`): lee la tabla de Transiciones de `tarea.md`, que es el qué (texto editable), no el quién.
- Se reutiliza tal cual `Firma::cuenta_como_aprobacion` (hoy solo la usan tests: `tests/plataforma.rs`, `plataforma_e2e.rs:364`, `plataforma_gitlab*.rs`).

## Límites que cruza

- **Contrato de la orden `carril`** (línea y JSON): claves nuevas `puertas` y `aprobaciones`, motivo nuevo `puerta`. Es contrato público de tc2: se documenta en `docs/referencia.md` (y su versión en inglés si la hay) y el uso en `USO_CARRIL`.
- **Formato del fichero de `--firma`**: un array JSON de objetos de `GET repos/{r}/commits/{sha}` tal cual (lo que dará `gh api ... | jq -s` en la parte b). tc2 solo lee `sha`, `commit.verification.{verified,reason}` y `committer`.
- **Rama de estado**: solo lectura (log y blobs), sin `fetch` (en CI la trae el paso «Head del PR como dato», `carril.yml:136`).
- No cruza: `.github/workflows/`, `xtask/src/workflows.rs`, ajustes de GitHub.

## La decisión de diseño que más me preocupa

Dos pasadas de `tc2 carril` (sin firma, que da los SHA; con firma, que decide) frente a una sola. La alternativa de una pasada obliga al workflow a buscar el commit de aprobación en bash, que es justo reimplementar la puerta fuera de tc2. Con dos pasadas, la primera nunca puede dar verde (sale `rechazada` con `firma-sin-leer`), así que un workflow que se quede en la primera falla cerrado; el coste es que la segunda pasada vuelve a buscar el commit y tiene que cruzar el `sha` del JSON con el que encuentra, o un JSON de otro commit firmado valdría.
