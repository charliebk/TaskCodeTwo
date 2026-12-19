---
formato: 2
id: "TASK-193b"
titulo: "release, cli.lock por PR e instalacion real (parte b de TASK-193)"
tipo: "feature"
sprint: 0
etiquetas: ["distribucion", "plugin"]
complejidad: "media"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-193-plugin-instalable-desde-el-marketplace-n"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1145914
tokens_implementacion: 21126785
tokens_revision: 2042513
creado: "2026-12-15"
actualizado: "2026-12-15"
dependencias: ["TASK-193a"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-193 (Plugin instalable desde el marketplace (N6)), partes TASK-193a, TASK-193b en la rama feature/task-193-plugin-instalable-desde-el-marketplace-n.

La prerelease `v0.1.0-rc.1` publicada, `plugin/cli.lock` entrado por PR y la instalacion con `/plugin` probada de punta a punta.

## Criterios de aceptacion
- [x] `distribucion::clase_de_tag` da `Prerelease` para `v<version>` cuando la version del workspace ya lleva sufijo, con test en `crates/distribucion`; `crates/tc2/tests/actualizar_cli.rs` sigue en verde con una version anterior fija; `cargo xtask comprobar-tag v0.1.0-rc.1` dice `prerelease`
- [x] Workspace, `plugin/.claude-plugin/plugin.json` y `.claude-plugin/marketplace.json` (version y `ref` `plugin-v0.1.0-rc.1`) en `0.1.0-rc.1`, con `cargo test -p tc2 --test plugin` en verde
- [x] Prerelease `v0.1.0-rc.1` publicada con `verificar-release` en verde; si se corta a medias, se sigue `docs/distribucion/releases.md:65-69` sin mover tags
- [x] `plugin/cli.lock` generado con `cargo xtask cli-lock <SHA256SUMS publicado> --tag v0.1.0-rc.1`, con un test en `xtask/src/lanzadores.rs` que lo lee con `leer_lock_con_los_dos` y exige la version del workspace y una `base_url` con `v0.1.0-rc.1`
- [x] Tag `plugin-v0.1.0-rc.1` sobre el commit del lock, con `git ls-remote --tags origin plugin-v0.1.0-rc.1` como evidencia; el orden escrito en `docs/distribucion/releases.md` (y corregidas sus lineas 40-43: solo la estable exige `main`); la siguiente version de desarrollo NO se sube en esta tarea
- [x] `docs/distribucion/instalar.md` con la evidencia de `claude plugin marketplace add`, `claude plugin install taskcodetwo@taskcodetwo-marketplace` y `tc2 version` lanzado por ruta absoluta dentro del plugin instalado, con `CLAUDE_CONFIG_DIR` y la cache aislados, la foto antes y despues de `~/.claude/plugins` y `~/.claude.json`, el sistema probado y lo que no se verifico

### Tras el cierre
- [x] `git merge-base --is-ancestor plugin-v0.1.0-rc.1 develop` tras el merge `--no-ff` (2026-12-15: alcanzable desde `origin/develop` tras subir develop en a127665e; y `claude plugin marketplace add charliebk/TaskCodeTwo` + `install` desde GitHub, con config aislada, dan `tc2 0.1.0-rc.1`)

## Resultado

**Implementado** (N6 resuelto: el plugin se instala desde el marketplace):

- **La regla de los tags.** `distribucion::clase_de_tag`: con una version del workspace que ya lleva sufijo, `v<version>` es prerelease. Decision de la persona (opcion B): el binario dice la rc y su cache del lanzador (`cli/<version>`) no se mezcla con la futura estable. `actualizar_cli.rs` pasa a una version «anterior» fija.
- **La version.** Workspace, `plugin.json` y `marketplace.json` en `0.1.0-rc.1`, con `ref: plugin-v0.1.0-rc.1`. La `url` del marketplace va por HTTPS: con el atajo `owner/repo`, Claude Code clonaba por SSH y fallaba sin clave.
- **Los instaladores.** `install.sh` e `install.ps1` usan `tc2-<version completa>-*` si `SHA256SUMS` lo trae, y si no la version sin sufijo. El primer ensayo con la version nueva fallo en las 6 plataformas (run 49508691830) y paso con el arreglo (run 49514587983).
- **La prerelease `v0.1.0-rc.1`.** Publicada desde 181c8654 (run 49520034386): `publicar`, 6 `verificar-release` y 8 `verificar-instaladores` en verde. El de win-arm64 fallo una vez por tiempo (60 s, con 49 s solo de arrancar PowerShell en ese runner) y paso al relanzarlo.
- **El lock.** `plugin/cli.lock` sale de `cargo xtask cli-lock` sobre el `SHA256SUMS` publicado. `gh attestation verify` da los mismos 6 sha256. Lo comprueba el test `el_cli_lock_del_plugin_es_el_de_la_version_del_workspace` (xtask, con los dos lanzadores).
- **El tag del plugin.** `plugin-v0.1.0-rc.1` esta sobre 9e0865a7, el commit del lock (`git ls-remote` lo muestra).
- **La instalacion real.** Con `CLAUDE_CONFIG_DIR` y la cache aislados, `claude plugin install` desde el tag funciono. `tc2.cmd version --json` del plugin bajo el binario con el sha256 del lock, y la configuracion real de Claude Code quedo sin rastro. La evidencia esta en `docs/distribucion/instalar.md`.
- **El orden de release.** Esta en `docs/distribucion/releases.md`.

**Revision, ronda 1:**

- rust: aprobada. MEN-6 (`v0.1.0-rc.1-x` tambien es prerelease) y MEN-7 (no se comprueba que el sha256 sea hex), aceptados.
- code-quality: aprobada con correcciones. Corregidos MEN-1 (el error nombra los dos ficheros), MEN-3 (aviso de xtask en rojo entre los pasos 1 y 3), MEN-4 (comentario de `release.yml`) y MEN-5 (tabla de `TC2_VERSION`). MEN-2 aceptado: la rama antigua del instalador ya no la recorre ningun ensayo, pero el revisor la probo aislada en sh y en PowerShell.

**Pendiente fuera de la tarea:**

- Subir `develop` a GitHub (iba 140 commits por delante): hasta entonces, `claude plugin marketplace add charliebk/TaskCodeTwo` no encuentra el marketplace. Lo decide la persona.
- La siguiente version de desarrollo no se sube aqui: va en la tarea de la proxima release.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-15T01:33:22Z | plan | automatico | persona | 0.22.0 |
| 2026-12-15T08:49:34Z | approve | automatico | persona | 0.22.0 |
| 2026-12-15T08:49:39Z | start | automatico | persona | 0.22.0 |
| 2026-12-15T11:29:21Z | review | automatico | persona | 0.22.0 |
| 2026-12-15T11:59:25Z | finish | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — 05b8d3a9
- code-quality-reviewer — 05b8d3a9
- 4D — 05b8d3a9: helper buscado (`clase_de_tag` ampliada en su sitio, `elegir` de `actualizar_cli.rs` ya aceptaba las dos formas, `leer_lock_con_los_dos` para el lock, `cargo xtask cli-lock` para generarlo), usos buscados (el corte del sufijo solo estaba en `install.sh` e `install.ps1`; `0.0.0` atado al workspace solo en `actualizar_cli.rs:176`), criterios citados (los 6), 10 tests mutados (`clase_de_tag` sin la rama nueva: rojo; lock con version, base, protocolo o fichero cambiados: rojo los 4; url ssh, ref y nombre en `plugin.rs`: rojo; instaladores: el primer ensayo con la version nueva fallo en las 6 plataformas sin el arreglo y paso con el, run 49508691830 frente a 49514587983)
- 4D menores — 742ae288: usos buscados (el mensaje del error en los dos instaladores; la frase de `main` en el comentario de release.yml; TC2_VERSION solo en la tabla de instalar.md), 1 caso probado (el mensaje nombra la version completa y la recortada: probado aislado en sh con un SHA256SUMS sin ese alias); docs sin tests

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-15T01:38:04Z | diseno | agente:a6578307888b0a09d,ab330b67c4641477f,a5b6a23b0425f1003 | 56 | 146907 | 971766 | 27185 | 41 | 1145914 | - | - |
| 2026-12-15T11:29:21Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 160 | 72322 | 21014852 | 39451 | 20 | 21126785 | - | - |
| 2026-12-15T11:36:31Z | revision | agente:a1fc7b5f1789f498e | 24 | 99372 | 965168 | 8506 | 1 | 1073070 | 1 | rust-wasm-reviewer |
| 2026-12-15T11:36:31Z | revision | agente:a8b907b1a3bb31f28 | 22 | 99636 | 859285 | 10500 | 1 | 969443 | 1 | code-quality-reviewer |

## Verificacion ligera

- 2026-12-15T11:36:33Z: ronda 1; commit revisado 402fca56b4b0d381f0a6fb5584f07b521e4ab9cf; commit verificado 742ae288bbb45830d4b9e3b6421c9c01586b9915; ficheros: .github/workflows/release.yml, docs/distribucion/instalar.md, docs/distribucion/releases.md, instalar/install.ps1, instalar/install.sh; corregidos: MEN-1, MEN-2, MEN-3, MEN-4, MEN-5; pendientes: ninguno

## Duracion

- Estimada: 120 min
- Real (de la rama abierta al cierre con merge, sin pausas): 190 min
- Paso de la hora: 190 min reales frente a 120 estimados
- Cierre (finish): 1355 s, de 2026-12-15T11:36:50Z a 2026-12-15T11:59:25Z
