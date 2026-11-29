# Plan — TASK-167: Regla 4D: Scripts, workflows y xtask

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 420 min

Motivo: 9 criterios en 4 lenguajes (sh, YAML de GitHub y GitLab, Rust de xtask y de tc2), y un push que toque `instalar/**` o `.github/scripts/*` lanza el ensayo de `release.yml` (6 targets, 8 patas de instaladores y 6 de actualizar). Un commit por hallazgo, en este orden; cada paso deja la rama en verde.

1. **4D-92 (distribucion).** Se extrae `fn sufijo_valido(s: &str) -> bool` del predicado de `version_valida` (`crates/distribucion/src/lib.rs:172-176`); `clase_de_tag` (:272-293) lo usa y su mensaje (hoy en :276 y :289-291) pasa a un cierre `let error = || format!(...)`. Sin cambio de comportamiento.
2. **4D-90 (xtask).** Helper `pub(crate) fn bash(script, entorno) -> Result<String, String>` junto a `ruta_bash` (`xtask/src/workflows.rs:945`): lanza `bash -c` con el entorno; `Ok(stdout recortado)` o `Err("{code:?}: {stderr}")`. `runner_propio` (:1087-1104) queda en una linea; `perfiles_del_evento` (:979-1017) lo llama y con `Ok` lee `GITHUB_OUTPUT`.
3. **4D-89 (xtask).** Un solo bucle `fn mutaciones_dan_su_error(base, casos: &[(&str, &str, &str)], errores: impl Fn(&str) -> Vec<String>)` (assert de `base.contains(original)`, `replacen`, `any(contains(esperado))`, mismo mensaje «...no salio») sustituye los 7 bucles (:1717, :1834, :2800, :2850, :2905, :2961, :3007). Los validadores con `Result<(), String>` entran con `|t| f(t).err().into_iter().collect()`. Va junto a `BUENO` (:1620).
4. **4D-91 (tc2).** `crates/tc2/tests/comun/toolsaweb.rs` con las tres constantes `include_str!` del fixture `toolsaweb-1fc94425`, `pub struct FilaTw { id, sprint: u32, estado, descartada, dependencias }` y `pub fn filas() -> Vec<FilaTw>`. Contrato **estricto**: sprint no numerico es fixture roto y hace `panic!` con la linea (hoy `grafo.rs:621` usa `unwrap_or(u32::MAX)` y `roadmap.rs:548` `unwrap`). `pub mod toolsaweb;` en `comun/mod.rs`; `grafo.rs` lo incluye con `#[path = "../../../tests/comun/toolsaweb.rs"]` dentro de `mod tests` (precedente 4D-29: `plataforma/github.rs:994`, `plataforma/prueba.rs:5`). `nodos_tsv` y `toolsaweb()` solo traducen `FilaTw`.
5. **4D-94 (fixtures).** `git mv` de `fixtures/plataforma/github/observado.json` a `tareas/04-terminadas/TASK-021/evidencia/` y de `gitlab/observado-e2e.json` a `TASK-022/evidencia/` (donde ya estan `e2e.log` y `e2e-gitlab.log`). El campo `"origen"` de los 12 fixtures de casos cita la ruta real.
6. **4D-93 (plantilla GitLab).** `TC2_COMANDO: "$[[ inputs.comando ]]"` en `.tc2-verificacion.variables`; `TC2_ARGUMENTOS: "$[[ inputs.argumentos-<perfil> ]]"` en cada job (como `TC2_PERFIL`); en `after_script`, `ordenes=$(printf '%s\n%s\n%s' "$TC2_COMANDO" "$TC2_ARGUMENTOS" "$TC2_HUELLA_LOCAL" | sha256sum | cut -d' ' -f1)` y clave de 5 campos `'%s|%s|%s|%s|%s' ... "" "$ordenes"`. Sin `jq` ni `shell`. La divergencia 17 de `docs/ci/verificacion-reutilizable.md` (:688-692) recoge esta forma. El `script:` de cada job no se toca (cambiaria la interpolacion: desviacion).
7. **4D-86 (install.sh; decision de la persona: se corrige en el codigo).** `--https-only` no sirve (GNU wget: solo recursivo; busybox: no existe). Funcion `redirecciones_https <cabeceras>` en `instalar/install.sh`: reutiliza el `sed -n 's/^ *[Ll]ocation: *//p'` de :76, quita `\r` y falla si algun `Location` no empieza por `https://` (uno relativo tambien se rechaza). Rama wget de `descargar` (:52): `cabeceras=$(wget -S -O "$2" "$1" 2>&1) || return 1` y despues `redirecciones_https "$cabeceras" || { rm -f "$2"; fallo "... redirige fuera de https; no se ha usado lo bajado" "instala curl o comprueba la red/proxy"; }` (sin `-q`: en GNU calla `-S`). Rama wget de `ultima_version` (:72): la misma comprobacion antes de leer la version. El comentario de :47 dice la verdad de las dos ramas: curl no sigue redirecciones no https (`--proto-redir`); con wget se miran las cabeceras y lo bajado tras una redireccion no https se borra sin usarlo. Sigue siendo un fichero autocontenido.
8. **4D-88 (release de ensayo).** `.github/scripts/release-ensayo.sh`, biblioteca POSIX cargada con `.`, que falla con `ensayo: ROJO: ...` y `exit 1`: `ensayo_montar <origen> <destino>` (copia `tc2-*` sin `.sha256` y escribe `SHA256SUMS`), `ensayo_malo <release> <destino>` (el `awk` del primer caracter y la guarda `! cmp`), `ensayo_servir <dir> <puerto> <ruta-de-espera>` (servidor Python que ademas responde 302 en `/a-http/<resto>` hacia `http://127.0.0.1:<puerto>/<resto>`; espera 30 s y **falla** si no levanta; deja `ENSAYO_SERVIDOR=<pid>`). En `release.yml`, `instaladores-ensayo` (:201-234) baja el artefacto a `bin/`, monta en `srv/` y usa las tres funciones; el script entra en `on.push.paths` (:28-38). `probar-actualizar.sh` (:49-70) usa `ensayo_montar` dos veces, `ensayo_malo` y `ensayo_servir`. En `probar-instalador.sh local` entra el caso `redireccion_http` (solo Unix, `TC2_BASE_URL="$url/a-http"`): codigo distinto de 0 y nada instalado.
9. **4D-87 (oraculo independiente).** Se borra `ultima_estable` (`probar-instalador.sh:283-299`). En `verificar-instaladores` (`release.yml:426-441`) lo esperado se calcula en el host con la API: `gh api "repos/$GITHUB_REPOSITORY/releases/latest" --jq .tag_name` (404 → vacio, «no hay estable»; otro error → falla el paso) y se pasa como 5.º argumento a `publico`. `sin_version` (:301-329) se vuelve estricta: vacio exige el error «no hay ninguna release estable...TC2_VERSION»; no vacio exige instalacion y `tc2 <esperada>`. `gh` esta en los 6 runners (`verificar-release`, `release.yml:384-390`); en alpine se calcula fuera de `docker run`.

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

- Se usan: `ruta_bash` y `run_del_paso` (`xtask/src/workflows.rs:924`, :945) como base del helper `bash` (4 usos; `instaladores.rs` lo importa por `crate::workflows::bash`); `plantilla()` y `Nodo::escalares` (:810, :1609, :2059) para el test de 4D-93; `tests/comun/` con `#[path]` desde `src` (precedente 4D-29); el predicado de `version_valida` se extrae, no se copia; el `sed` de `Location` de `install.sh:76` se mueve al helper; el `awk`, `cmp`, `http.server` y la espera se mueven, no se reescriben; `gh` en los runners; `evidencia/` de TASK-021 y TASK-022.
- Nuevo: `release-ensayo.sh` (no hay script comun en `.github/scripts`); `comun/toolsaweb.rs` (ningun lector del TSV en `tests/comun`); `mutaciones_dan_su_error` y `bash` (sin helper parecido).
- Fuera de alcance a proposito: el bucle parecido de `crates/tc2/src/verificacion/informe.rs:306` (otro crate, no esta en el informe), `bajar()` de `probar-instalador.sh:46` (arnes, no producto), `install.ps1`.

## Lo que el rol no cubrio

- Riesgos: sin revision dedicada de modos de fallo; solo los de la seccion siguiente.
- Dominio: si la formula de `ordenes` en GitLab es la que quiere el contrato F1-7/F5-2 para F8-1 (resuelto abajo como divergencia declarada).
- 4D-86: el comportamiento real del wget de busybox de `alpine:3.22` (si `-S` da los `Location` sin `-q` y si sigue un 302 a http) no esta verificado en local; lo verifica la pata alpine de `instaladores-ensayo` con el caso nuevo.
- 4D-87: la rama `publico` solo corre con tag de release; antes del merge solo hay demostracion local con un instalador falso.
- 4D-94: el ADR F1-13 (:49, :71) cita `fixtures/observado.json` (parece la PoC de Python); el ADR no se toca.

## Riesgos aceptados y que los contiene

- Con wget la descarga ocurre por http antes de rechazarla: lo bajado se borra sin ejecutar, el comentario lo dice tal cual y el sha256 sigue mandando.
- Un `Location` relativo se rechaza aunque fuera https: GitHub da redirecciones absolutas y el arreglo dice «instala curl».
- GNU wget sin `-q` mete la barra de progreso: el `sed` solo toma lineas `Location`; `Location: x [following]` se cubre en el test unitario.
- La API falla con algo que no es 404: el paso falla en vez de dar un falso «no hay estable».
- Un input de GitLab con `"` rompe el YAML: ya pasaba con `TC2_HUELLA_LOCAL` (:88).
- `ensayo_servir` deja el servidor en segundo plano dentro del paso, como hoy.
- Cargo: un solo lote de verificacion a la vez con `CARGO_TARGET_DIR` propio.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- 4D-86: (a) test en `xtask/src/instaladores.rs` que saca `redirecciones_https` de `install.sh` y la ejecuta con cabeceras de busybox y GNU (https; http; `http://x [following]`; sin Location; CRLF); mutante `https://*` → `http*` o sin `tr -d '\r'`. (b) test de texto: las dos ramas wget llaman a `redirecciones_https`; mutante: quitarla en `ultima_version`. (c) E2E `redireccion_http` en la CI (verde de la rama; sin ejecucion extra del mutante).
- 4D-87: (a) demostracion local con `install.sh` falso en 127.0.0.1; mutantes: version distinta, esperada vacia con instalacion bien, esperada X con error «no hay estable» (los tres rojo). (b) `grep -c 'releases/latest\|[Ll]ocation' .github/scripts/probar-instalador.sh` = 0.
- 4D-88: (a) verde de `instaladores-ensayo` (8) y `actualizar-ensayo` (6). (b) local: `ensayo_malo` con `awk` que no altera nada → rojo por `cmp`. (c) `grep -rc 'substr($1, 1, 1)' .github` = 1.
- 4D-89: dos `#[should_panic]`: validador sin errores (mutante: quitar el assert del `any`) y `original` ausente (mutante: quitar `assert!(base.contains)`).
- 4D-90: sin test nuevo; lo cubren `la_cola_de_merge_elige_los_perfiles_del_evento` y los de «Runner propio». Mutantes: `Ok` sin mirar `status`, o sin `entorno`.
- 4D-91: `#[should_panic]` de `filas` con sprint no numerico (mutante: `unwrap_or(u32::MAX)`); los `toolsaweb_*` siguen en verde.
- 4D-92: los dos caminos de error de `clase_de_tag` dan el mismo mensaje (mutante: cambiar uno); `tag_y_version_tienen_que_casar` cubre el predicado.
- 4D-93: (a) test xtask que ejecuta `ordenes=` y `clave=` del `after_script`: cambiar comando, argumentos o huella cambia la clave (mutante: sin `"$ordenes"` o sin `$TC2_ARGUMENTOS`). (b) cada job enlaza `TC2_ARGUMENTOS` con su `argumentos-<perfil>`.
- 4D-94: test en `plataforma_gitlab.rs`: cada `.json` de `fixtures/plataforma/{github,gitlab}` se lee como caso y su `"origen"` existe (mutante: volver a meter `observado.json` o la cita antigua).

## Lo que necesita decision de una persona

- D1 (4D-86): A) comprobar cabeceras `-S` y borrar lo bajado tras redireccion no https (recomendada); B) exigir curl (rompe alpine y `docs/distribucion/instalar.md:15`); C) `--spider` previo (ventana entre comprobar y usar).
- D2 (4D-87): A) oraculo por la API `releases/latest` (recomendada); B) `${TAG#v}` con `clase=estable` (no sirve en prereleases).
- D3 (4D-93): A) aceptar `ordenes` de 3 campos sin `shell` ni JSON, declarada en la divergencia 17 (recomendada); B) igualar byte a byte la de GitHub.
- D4 (4D-94): A) mover a `evidencia/` (recomendada); B) borrar.
- D5 (mutante de 4D-86 en CI): A) basta el test unitario mas el verde de la rama (recomendada; sin gasto extra); B) ejecucion extra del ensayo con el mutante.
- Trocear (9 criterios): no.

## Respuestas de la persona (consigna 2026-11-26, reanudada 2026-11-28)

Carlos: «si necesitas respuestas usa la opcion recomendada» (2026-11-26), «arrancamos todas consecutivamente hasta terminar» (2026-11-28) y, sobre 4D-86, «Corregir el codigo» (AskUserQuestion, 2026-11-28).

- D1: A. D2: A. D3: A. D4: A. D5: A. Trocear: no.
