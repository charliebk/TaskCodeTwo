# Salida del brainstorm: TASK-255, rol testing, ronda 2

> ¿Cómo se demuestra que esto funciona, y cómo envejece?

Fuentes (worktree TASK-255, bfadc918): `.github/workflows/carril.yml`, `docs/ci/carril.md`, `xtask/src/workflows.rs` (perfiles :417-500, `lint_con` :673-873, `run_del_paso`/`bash` :1108-1183, tests :3497-3634 y :3643-3770), `crates/tc2/src/plataforma/github.rs:1240-1290`, `crates/tc2/src/init/inventario.rs:339-344`, `crates/tc2/src/i18n/catalogo/init.rs`, `docs/referencia.md`, `docs/ci/revision-ia.md:135-168`, `docs/ci/verificacion-reutilizable.md:98-121`. Sin cargo ni API: lo del E2E son comprobaciones a hacer.

## 1. Qué es observable

En el E2E (`gh api` como persona):
- Origen: `commits/<head PR 52>/check-runs?check_name=carril&filter=all` → exactamente 1 `carril`, `app.id=15368`, success, `details_url` al run.
- Disparador: `actions/runs/<id>` → `event == "workflow_run"`, `path == ".github/workflows/carril.yml"`, `head_sha` = head del PR.
- Política: `GET .../actions/policies/33943` → 404 y lista vacía, con hora.
- Orden temporal: el run que vale para C1 se creó después del borrado; hacen falta dos ids (antes y después).
- Merge commit: `commits/628038b` con 2 padres; el segundo es el head del run; `develop` apunta a 628038b al lanzar `init`.
- C2 sin escribir: `tc2 init --simular --aplicar-puertas --json` (persona) → ok sin `puertas-sin-origen` ni `faltan`. `inventario.rs:344` llama a `preparar_puertas`, que hace la comprobación D2 sin escribir: `--simular` ejercita el criterio.
- Llamador desplegado = bloque del doc (salvo `@<sha>`) en `main` y `develop`; sin `pull_request_target`.

En local: `cargo test -p xtask` (perfil, lint y `run:` ejecutados con el `bash` de Git, patrón de `el_check_carril_falla_cerrado`, :3716).

## 2. Plan de pruebas con su mutación

Existentes (bfadc918):
- T1 `llamador_de_carril_de_la_guia_pasa_el_perfil` (:3576) — mutación: `escritura_solo = Some("contents")` o quitar `workflow_run`. Correcta.
- T2a negativo `secrets: inherit` — `herencia_admitida: Some(carril.yml)`. Correcta.
- T2b negativo `contents: write` — `escritura_solo: None`. Correcta.
- T2c negativo checkout del head — `sin_head = false`. Correcta.
- T2d negativo `head_branch` en `run:` — ninguna mutación del perfil la pone roja; solo quitar `github.event.` de `DATOS_DEL_EVENTO` (regla global). Red de regresión, no prueba del perfil: decirlo así.
- T2e negativo `pull_request_target` — añadir el evento. Correcta.

Nuevas propuestas (sin red):
- **N1 (IMPORTANTE)**: ejecutar el `run:` de «Una sola base» con `run_del_paso` + `bash` y `PRS` = `[]`, una base, dos PR a la misma base (pasa) y bases distintas (código ≠ 0 y `::error::`). Mutaciones hoy no detectadas: quitar `| unique`, `!= "1"` → `-gt 1`, quitar `exit 1`. Sin saltarse si falta jq (patrón `bash()` :1173).
- N2: estructura leída del árbol YAML: `jobs.carril.needs == "base-unica"`; el `if` de `base-unica` con `pull_requests[0] != null` y `event == 'pull_request'`; ningún `if` con `conclusion`.
- N3: claves `with:` del llamador ⊆ `on.workflow_call.inputs` de `carril.yml` y todas las `required` presentes.
- N4: mismo `workflows: [verificacion]` en `carril.md`, `revision-ia.md` y el `name:` de `verificacion-reutilizable.md` (:100).
- N5: el bloque `name: carril` aparece una sola vez en el doc.

E2E (evidencia): C1 con dos ids de run (antes y después del borrado) y `filter=all`; C2 con la salida completa de `init --simular`, los padres de 628038b y el `ls-remote` (revertir TASK-254 daría `puertas-sin-origen`). Varias bases en real: opcional si se hace N1. Forks: límite documentado no demostrado (solo N2).

## 3. Aserciones trampa

1. `app.id == 15368` no distingue llamador nuevo de viejo; lo hace `event == "workflow_run"`.
2. «Check en verde» sin `filter=all` puede ocultar un segundo `carril`.
3. Un solo id de run para antes y después.
4. `init ... ok` sin `faltan` ni el commit leído.
5. Contar T2d como prueba del perfil.
6. `contains("needs: base-unica")` (:3586) pasa aunque esté en un comentario.
7. Test de jq que se salta en silencio.
8. Afirmar forks o `pull_requests[0] != null` desde un test local.

## 4. Pruebas existentes que cambian de expectativa

- `workflows.rs`: ninguna; `el_workflow_del_carril_pasa_el_lint` (:3643) y `el_check_carril_falla_cerrado` (:3716) siguen; negativos de `VERIFICACION` (:1884, :1889) también.
- `crates/tc2/tests/referencia.rs` sí: cambian `QUE_INIT` y `QUE_CARRIL`; comprobar que `.en` también se regeneró.

## 5. Cómo envejece

1. El llamador real vive fuera del repo; `LLAMADOR_CARRIL` solo mira el doc. Comparar el desplegado con el doc en cada E2E.
2. La cabecera de `carril.yml` (:28-40) duplica el llamador incompleto (sin `base-unica`): reducirla a un puntero a `docs/ci/carril.md` o cubrirla con test.
3. Si el reutilizable renombra una entrada, sin N3 el doc publica un llamador que GitHub rechaza.
4. Renombrar `verificacion` o `paths:`: N4 cubre el renombrado entre docs.
5. Un perfil nuevo copiado con `escritura_solo: None` y `sin_escritura: false` admitiría cualquier escritura: test de tabla sobre perfiles `workflow_run`.
6. Extracción por literal: un segundo bloque es el riesgo silencioso (N5).
7. La evidencia E2E caduca (90 días): ids, SHAs y salida de `init` copiados en el `## Resultado`.
