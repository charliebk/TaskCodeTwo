---
formato: 2
id: "TASK-167"
titulo: "Regla 4D: Scripts, workflows y xtask"
tipo: "fix"
sprint: 0
etiquetas: ["regla-4d"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-167-regla-4d-scripts-workflows-y-xtask"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 2981636
tokens_implementacion: 22144320
tokens_revision: 8001516
creado: "2026-11-26"
actualizado: "2026-11-29"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

oráculo independiente para ultima_estable, un script común para la release de ensayo, ayudantes de mutación y de bash en xtask, un lector del TSV y los menores de distribucion, plantillas y fixtures. 4D-86 (A10-05) sigue a decisión de la persona. (docs/auditoria-4d-2026-11-25.md, ola 17)

## Criterios de aceptacion
- [x] 4D-86 (Disfraz IMPORTANTE, instalar/install.sh:52) corregido y comprobado contra el informe: Caso A10-05, abierto por decisión de la persona (TASK-147). El comentario de :47 promete solo redirecciones a https y la rama wget no lo limita (tampoco :72 en ultima_version); lo acota el sha256
- [x] 4D-87 (Duplicacion IMPORTANTE, .github/scripts/probar-instalador.sh:286) corregido y comprobado contra el informe: ultima_estable (TASK-147) copia ultima_version de instalar/install.sh:63-89, y el oráculo de sin_version (:325-327) calcula lo esperado con el mismo algoritmo que el producto: un defecto común seguiría en verde
- [x] 4D-88 (Duplicacion IMPORTANTE, .github/workflows/release.yml:207) corregido y comprobado contra el informe: El montaje de la release de ensayo en 127.0.0.1 (SHA256SUMS, carpeta malo con el mismo awk, guarda cmp y http.server con espera) está otra vez en .github/scripts/probar-actualizar.sh:49-70
- [x] 4D-89 (Duplicacion IMPORTANTE, xtask/src/workflows.rs:1719) corregido y comprobado contra el informe: El bucle de mutaciones del lint está escrito siete veces: :1719, :1836, :2798, :2848, :2903, :2959 y :3005
- [x] 4D-90 (Duplicacion IMPORTANTE, xtask/src/workflows.rs:997) corregido y comprobado contra el informe: Lanzar bash con un run: y convertir su salida se repite en xtask/src/workflows.rs:1091-1105 (runner_propio)
- [x] 4D-91 (Duplicacion IMPORTANTE, crates/tc2/src/grafo.rs:616) corregido y comprobado contra el informe: Dos lectores del fixture toolsaweb tareas.tsv con el mismo contrato: el otro en crates/tc2/tests/roadmap.rs:527-549, ya distintos (unwrap_or(u32::MAX) frente a unwrap); los include_str! también se repiten (grafo.rs:611-613 y roadmap.rs:520-522)
- [x] 4D-92 (Diluvio MENOR, crates/distribucion/src/lib.rs:258) corregido y comprobado contra el informe: Caso A9-04, abierto. Predicado del sufijo y mensaje de error repetidos (frente a :170-174)
- [x] 4D-93 (Desviacion MENOR, plantillas/gitlab/verificacion.gitlab-ci.yml:103) corregido y comprobado contra el informe: Caso A10-03, abierto. La clave sigue con 4 campos y sin ordenes (frente a .github/workflows/verificacion.yml:242-243)
- [x] 4D-94 (Diluvio MENOR, crates/tc2/tests/fixtures/plataforma/github/observado.json:1) corregido y comprobado contra el informe: Caso A10-04, abierto. observado.json y gitlab/observado-e2e.json no los lee ningún test y los 6 de GitLab citan un observado.json que no está en su carpeta

## Resultado

Que se hizo, por ID, en el orden del plan (92, 90, 89, 91, 94, 93, 86, 88,
87), un commit por hallazgo:

- **4D-92 - `59bc090`.** `crates/distribucion/src/lib.rs`: nueva
  `fn sufijo_valido` (privada), usada por `version_valida` y por
  `clase_de_tag`; el mensaje de `clase_de_tag` sale de un solo cierre
  `error`. Test nuevo `los_dos_caminos_de_error_del_tag_dan_el_mismo_mensaje`.
- **4D-90 - `d5e96c9`.** `xtask/src/workflows.rs`: helper
  `pub(crate) fn bash(script, entorno) -> Result<String, String>` junto a
  `ruta_bash`; `runner_propio` queda en una linea y `perfiles_del_evento`
  lo llama y con `Ok` lee `GITHUB_OUTPUT`. Sin test nuevo (lo cubren
  `la_cola_de_merge_elige_los_perfiles_del_evento` y
  `el_runner_propio_solo_en_la_release_de_un_privado`).
- **4D-89 - `330fdec`.** `xtask/src/workflows.rs`: un solo bucle
  `mutaciones_dan_su_error(base, casos, errores)` junto a `BUENO` sustituye
  los 7; los validadores `Result<(), String>` entran con
  `|t| f(t).err().into_iter().collect()`. Tests nuevos
  `una_mutacion_sin_su_error_da_rojo` y `un_caso_que_no_casa_da_rojo`
  (`#[should_panic]`).
- **4D-91 - `b8899c3`.** Nuevo `crates/tc2/tests/comun/toolsaweb.rs`
  (`TW_TAREAS`, `TW_HITOS`, `TW_ESPERADO`, `FilaTw`, `filas()` y `leer(tsv)`,
  contrato estricto: sprint no numerico hace `panic!` con la linea).
  `grafo.rs` lo incluye con `#[path = "../../../tests/comun/toolsaweb.rs"]`
  dentro de `mod tests` y `nodos_tsv` solo traduce `FilaTw`; `roadmap.rs`
  usa `toolsaweb::filas()`. Test nuevo
  `tsv_con_sprint_no_numerico_es_fixture_roto`.
- **4D-94 - `96eaba6`.** `git mv` de `github/observado.json` a
  `tareas/04-terminadas/TASK-021/evidencia/` y de `gitlab/observado-e2e.json`
  a `tareas/04-terminadas/TASK-022/evidencia/`; el `"origen"` de los 12
  fixtures de casos cita esa ruta. Test nuevo en `plataforma_gitlab.rs`:
  `los_fixtures_de_plataforma_son_casos_y_su_origen_existe` (6 casos por
  plataforma, `caso` = nombre del fichero, `respuestas` objeto y el fichero
  citado existe).
- **4D-93 - `5134372`.** `plantillas/gitlab/verificacion.gitlab-ci.yml`:
  `TC2_COMANDO` en `.tc2-verificacion.variables`, `TC2_ARGUMENTOS` por job
  con su `argumentos-<perfil>`, `ordenes=sha256(comando\nargumentos\nhuella-local)`
  y clave de 5 campos. Divergencia 17 de `docs/ci/verificacion-reutilizable.md`
  ampliada. Test nuevo `la_clave_de_gitlab_lleva_las_ordenes` (ejecuta con
  `bash` las lineas reales `ordenes=` y `clave=`, y comprueba el enlace
  `TC2_ARGUMENTOS` de los 4 jobs).
- **4D-86 - `91cdb18`.** `instalar/install.sh`: funciones `destinos`
  (el unico `sed` de `Location`, sin `\r`) y `redirecciones_https` (falla si
  algun `Location` no empieza por `https://`). Rama wget de `descargar`:
  `wget -S -O` sin `-q`, y si hay una redireccion no https borra lo bajado y
  falla con «redirige fuera de https; no se ha usado lo bajado». Rama wget de
  `ultima_version`: la misma comprobacion antes de leer la version. El
  comentario dice lo que pasa en cada rama. Tests nuevos en
  `xtask/src/instaladores.rs`: `redirecciones_https_solo_acepta_https`
  (8 casos de cabeceras busybox/GNU, CRLF, relativa, `[following]`) y
  `las_dos_ramas_de_wget_miran_las_redirecciones`.
- **4D-88 - `6120048`.** Nuevo `.github/scripts/release-ensayo.sh`
  (`ensayo_montar`, `ensayo_malo`, `ensayo_servir` con `/a-http/` que da 302
  a http y falla si el servidor no levanta en 30 s). Lo usan
  `instaladores-ensayo` (artefacto en `bin/`, montaje en `srv/`; el script
  entra en `on.push.paths`) y `probar-actualizar.sh`. Caso nuevo
  `redireccion_http` en `probar-instalador.sh local` (solo Unix): codigo
  distinto de 0, el mensaje de la rama (curl: «no se pudo bajar
  .../a-http/SHA256SUMS»; wget: «redirige fuera de https») y nada instalado.
- **4D-87 - `486cd6d`.** Borrada `ultima_estable` de `probar-instalador.sh`.
  `verificar-instaladores` calcula en el host
  `gh api repos/$GITHUB_REPOSITORY/releases/latest --jq .tag_name` (404 ->
  vacia; otro error para el paso) y lo pasa como 5.o argumento a `publico`.
  `sin_version <esperada>` es estricta: vacia exige el error con
  `TC2_VERSION` y nada instalado; no vacia exige instalacion y
  `tc2 <esperada>`.

**Divergencias con el plan:**

1. 4D-86: el `sed` de `Location` no se metio dentro de
   `redirecciones_https` sino en `destinos`, que usan tambien
   `ultima_version` (asi hay un solo lector de `Location`, comprobado por
   `las_dos_ramas_de_wget_miran_las_redirecciones`). Con `grep -qv
   '^https://'` el `tr -d '\r'` no cambia el veredicto (un `\r` final no
   altera el prefijo), asi que el mutante «sin `tr`» del plan no aplica; se
   mutaron el prefijo y el `!`.
2. 4D-91: ademas de `filas()` hay `leer(tsv)` publico, para poder probar el
   contrato estricto con un TSV roto.
3. 4D-87: el uso de `probar-instalador.sh` exige 4 argumentos con `local` y
   5 con `publico`.
4. Los scripts Python de edicion en Windows comieron alguna barra invertida
   (`\n`, `\t`, `\r`); se detecto con `od -c`/`cat -A` y se corrigio antes
   de cada commit. Ningun fichero commiteado tiene CR.

**Visto fuera del plan (sin tocar):**

- Rama GNU wget de `ultima_version`: `tail -n 1` puede tomar la linea
  `Location: ... [following]` de GNU y dejar ` [following]` pegado a la
  version (en alpine, busybox no la escribe). Ya estaba antes; no hay arnes
  GNU (TASK-147 MEN-2).
- El ADR F1-13 (:49, :71) sigue citando `fixtures/observado.json` de la PoC
  Python; no se toca (plan).

**Evidencias locales (`CARGO_TARGET_DIR` fuera del repo):**

- `cargo fmt --all --check` sin cambios; `cargo clippy --workspace
  --all-targets --locked -- -D warnings` sin avisos; `cargo test --workspace
  --no-fail-fast --locked`: **943 pasados, 0 fallidos, 13 ignorados**
  (51 suites, incluido xtask con 40).
- `bash -n` y `sh -n` en verde para `instalar/install.sh` y los 5 scripts de
  `.github/scripts`. `shellcheck` no esta instalado: NO VERIFICADO en local.
- `release-ensayo.sh` en local (Git Bash, Python 3.12): `ensayo_montar` y
  `ensayo_malo` en verde; `ensayo_servir` levanta y `curl -I
  /a-http/SHA256SUMS` da `302` con `Location: http://127.0.0.1:8799/SHA256SUMS`;
  `curl --proto-redir =https` falla con `Protocol "http" is disabled (in
  redirect)`.
- `install.sh` real (con `uname` falso Linux/x86_64) contra
  `TC2_BASE_URL=.../a-http`: codigo 1, «no se pudo bajar
  .../a-http/SHA256SUMS», nada instalado; contra la URL buena pasa el sha256.
- 4D-87, demostracion local de `probar-instalador.sh publico` con un
  `install.sh` falso en 127.0.0.1: (ultima 1.0.0, esperada 1.0.0) VERDE;
  (sin estable, esperada vacia) VERDE; los tres mutantes del plan ROJO
  (ver Autorrevision, M13-M15). Con 4 argumentos en `publico`: uso y
  codigo 2.
- `gh api repos/charliebk/TaskCodeTwo/releases/latest` hoy: `gh: Not Found
  (HTTP 404)` -> «no hay estable» (rama vacia); con `cli/cli` da el tag.
- 4D-86 con el wget de busybox: docker no esta arrancado en esta maquina,
  NO VERIFICADO en local; lo verifica la pata alpine de
  `instaladores-ensayo` con el caso `redireccion_http`.
- 4D-87 rama `publico`: solo corre con tag de release; antes del merge solo
  la demostracion local.

**CI:** push de `486cd6d`: `ci` 46220182982 y `release` 46220183053 terminan en failure a los 50 s con 0 jobs («This run likely failed because of a workflow file issue»), sin check-runs ni anotaciones. `ci.yml` no se toca en esta rama y falla igual; los YAML cargan con `yaml.safe_load` y las Actions del repo estan habilitadas. Causa NO DIAGNOSTICADA; el ensayo de `release.yml` (instaladores-ensayo, actualizar-ensayo) NO se ha ejecutado: 4D-86 (busybox), 4D-87 y 4D-88 quedan sin verificar en CI.

Nota del orquestador (2026-11-29): 4D-86, 4D-87 y 4D-88 se marcan con la comprobacion local (tests de xtask, mutantes M12-M15, piezas de `release-ensayo.sh` reproducidas por los dos revisores). El ensayo de `release.yml` en GitHub Actions NO se ha ejecutado: los workflows del repo fallan sin arrancar jobs, tambien `ci.yml`, que la rama no toca; queda pendiente de verlo en verde cuando Actions vuelva a funcionar.

## Autorrevision

- 4D — 486cd6d: helper buscado (`ruta_bash`, `run_del_paso`, `plantilla`,
  `Nodo::escalares`, `tests/comun` con `#[path]` como 4D-29, `version_valida`,
  el `sed` de `Location`, el `awk`/`cmp`/`http.server` de los ensayos; nuevos
  solo `bash`, `mutaciones_dan_su_error`, `sufijo_valido`,
  `comun/toolsaweb.rs`, `destinos`/`redirecciones_https` y
  `release-ensayo.sh`, que no existian), usos buscados (los 2 `Command::new(ruta_bash())`,
  los 7 bucles «no salio», los 2 lectores del TSV, los 12 `"origen"`,
  `substr($1, 1, 1)` en `.github` = 1, `releases/latest|[Ll]ocation` en
  `probar-instalador.sh` = 0), criterios citados (4D-86 a 4D-94), 15
  mutantes sobre los tests nuevos o los que cubren el cambio
  - M1 (4D-92): `_ => Err(format!("tag {tag} malo"))` en `clase_de_tag`
    (`distribucion/src/lib.rs`). ROJO:
    `los_dos_caminos_de_error_del_tag_dan_el_mismo_mensaje`. Restaurado.
  - M2 (4D-90): `if true || proceso.status.success()` en `bash`. ROJO:
    `la_cola_de_merge_elige_los_perfiles_del_evento` y
    `el_runner_propio_solo_en_la_release_de_un_privado`. Restaurado.
  - M3 (4D-90): `.envs(entorno.iter().copied().take(0))` en `bash`. ROJO:
    los mismos dos. Restaurado.
  - M4 (4D-89): `true || errores.iter().any(..)` en
    `mutaciones_dan_su_error`. ROJO: `una_mutacion_sin_su_error_da_rojo`.
    Restaurado.
  - M5 (4D-89): quitar `assert!(base.contains(original))`. ROJO:
    `un_caso_que_no_casa_da_rojo`. Restaurado.
  - M6 (4D-91): `.unwrap_or(u32::MAX)` en `comun/toolsaweb.rs`. ROJO:
    `tsv_con_sprint_no_numerico_es_fixture_roto`. Restaurado.
  - M7 (4D-94): volver a copiar `observado.json` en
    `fixtures/plataforma/github/`. ROJO:
    `los_fixtures_de_plataforma_son_casos_y_su_origen_existe`. Restaurado
    (borrada la copia).
  - M8 (4D-94): `"origen"` de `gitlab/verde.json` con la cita antigua
    `(ver observado.json)`. ROJO: el mismo test. Restaurado.
  - M9 (4D-93): clave sin `"$ordenes"` en la plantilla. ROJO:
    `la_clave_de_gitlab_lleva_las_ordenes`. Restaurado.
  - M10 (4D-93): `ordenes` sin `$TC2_ARGUMENTOS`. ROJO: el mismo test.
    Restaurado.
  - M11 (4D-93): `verificacion-pesada` con `argumentos-completa`. ROJO: el
    mismo test. Restaurado.
  - M12 (4D-86): `grep -qv '^http'` en `redirecciones_https`. ROJO:
    `redirecciones_https_solo_acepta_https`. Restaurado. Tambien quitar el
    `!`: ROJO el mismo test; y `true ||` en lugar de la llamada de
    `ultima_version`: ROJO `las_dos_ramas_de_wget_miran_las_redirecciones`.
    Restaurados.
  - M13 (4D-87): instalador falso que instala 0.9.0 con esperada 1.0.0.
    ROJO: «se instalo 'tc2 0.9.0', se esperaba 'tc2 1.0.0'».
  - M14 (4D-87): esperada vacia con instalacion bien. ROJO: «sin release
    estable (segun la API) y sin TC2_VERSION el instalador salio con 0».
  - M15 (4D-87): esperada 1.0.0 con el error «no hay estable». ROJO: «salio
    con 1, y la ultima estable es 1.0.0».
  - 4D-88 local: `ensayo_malo` con un `awk` que no altera nada
    (copia mutada fuera del repo). ROJO: «ensayo: ROJO: el SHA256SUMS
    alterado es igual al bueno». Sin ejecucion extra de mutantes en CI (D5 = A).
  - Cada mutante se restauro con `git checkout` del fichero commiteado y
    `touch` para recompilar; `git status` limpio tras cada uno.
- 4D menores — MEN-1 de code-quality: usos buscados (`destinos` en `install.sh`, 2 llamadas; el patron del `sed` en `las_dos_ramas_de_wget_miran_las_redirecciones`), 1 test nuevo (`destinos_deja_solo_la_url`) mutado: `sed` sin cortar tras la URL -> ROJO; restaurado, xtask 41 ok, clippy limpio.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-29T02:32:33Z | plan | automatico | persona | 0.20.0 |
| 2026-11-29T02:41:56Z | approve | automatico | persona | 0.20.0 |
| 2026-11-29T02:42:00Z | start | automatico | persona | 0.20.0 |
| 2026-11-29T03:35:12Z | review | automatico | persona | 0.20.0 |
| 2026-11-29T04:00:08Z | review | automatico | persona | 0.20.0 |
| 2026-11-29T04:20:49Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-29T02:41:55Z | diseno | agente:af6f196100e3f980e | 70 | 132812 | 2810945 | 37809 | 55 | 2981636 | - | - |
| 2026-11-29T03:35:12Z | implementacion | sesion:a3bd0e5a-84a6-493e-88fc-1ee15fd41bce | 20 | 14327 | 1367568 | 5729 | 0 | 1387644 | - | - |
| 2026-11-29T03:35:12Z | implementacion | agente:ad3573545df41d233 | 266 | 461100 | 20221552 | 73758 | 46 | 20756676 | - | - |
| 2026-11-29T04:00:07Z | revision | agente:a6c37d7e4c4c2f2da | 76 | 116151 | 3370983 | 14675 | 4 | 3501885 | 1 | rust-wasm-reviewer |
| 2026-11-29T04:00:07Z | revision | agente:a676ae1216b8690ab | 46 | 127667 | 2205356 | 22378 | 4 | 2355447 | 1 | code-quality-reviewer |
| 2026-11-29T04:02:32Z | revision | agente:ac55fd50ffa548ef2 | 24 | 85435 | 807690 | 9386 | 2 | 902535 | 2 | rust-wasm-reviewer |
| 2026-11-29T04:02:32Z | revision | agente:aa839ae8f369fa1b5 | 30 | 70193 | 1158094 | 13332 | 5 | 1241649 | 2 | code-quality-reviewer |

## Duracion

- Estimada: 420 min
- Real (de la rama abierta al cierre con merge, sin pausas): 99 min
- Paso de la hora: 99 min reales frente a 420 estimados
- Cierre (finish): 1091 s, de 2026-11-29T04:02:38Z a 2026-11-29T04:20:49Z
