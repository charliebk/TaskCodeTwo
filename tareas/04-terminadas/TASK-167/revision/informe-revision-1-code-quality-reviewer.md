# Informe de revision — TASK-167 (ronda 1)

- Commit revisado: dac4dd3c9cca8b12225baa8732763b4631f32ff0 (el HEAD afeb201 solo añade la peticion)
- Revisor: code-quality-reviewer (dominio generico: scripts sh, workflows YAML, plantilla GitLab, docs y fixtures; sin Rust)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | instalar/install.sh:99 | implementacion |

### MEN-1 (MENOR, preexistente): con GNU wget, `ultima_version` toma la linea `Location: ... [following]` como destino final

- Reproduccion con cabeceras de ejemplo de `wget -S --spider` de GNU (imprime la cabecera con dos espacios y despues el log `Location: <url> [following]`): `destinos "$cabeceras" | tail -n 1` devuelve `https://github.com/o/r/releases/tag/v1.0 [following]`, y `${final##*/releases/tag/v}` daria la version `1.0 [following]`.
- No lo introduce el diff (el `sed ... | tail -n 1` ya existia y solo se movio a `destinos`) y no afecta a alpine/busybox, que es lo que ensaya el CI. Se anota porque 4D-86 toco justo esa funcion. Arreglo barato: en `destinos`, cortar en el primer espacio tras la URL (`sed 's/ .*//'`).
- Del mismo tipo y sin consecuencia real: la cabecera `LOCATION:` en mayusculas no se reconoce (`[Ll]ocation`); GitHub la manda en minusculas o `Location`.

## Lo reproducido (clon en %LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-167-r1-cq, borrado al terminar)

- `sh -n` de `instalar/install.sh` y de los 5 `.github/scripts/*.sh`: todos bien.
- `redirecciones_https` con cabeceras de ejemplo: https pasa; http rechaza; relativa (`/y`) rechaza; CRLF https pasa; `Location: https://x [following]` pasa; sin Location pasa; mezcla https + http rechaza; `HTTPS://` rechaza (conservador); `Location:` vacio rechaza; `LOCATION:` pasa (ver MEN-1).
- `descargar` con un `wget` de imitacion (sigue redirecciones e imprime las cabeceras con dos espacios; sin curl): descarga directa rc 0 con fichero; `/a-http/` (302 a http) da `ERROR: ... redirige fuera de https; no se ha usado lo bajado`, rc 1 y el fichero borrado. Es un doble, no busybox real.
- `release-ensayo.sh`: `ensayo_montar` deja los `tc2-*` sin `.sha256` y un `SHA256SUMS` correcto; `ensayo_malo` cambia el primer caracter del hash (resultado distinto del bueno, comprobado) y copia los binarios; `ensayo_servir` arranca, `/SHA256SUMS` sirve, `/malo/SHA256SUMS` sirve el alterado, `/a-http/SHA256SUMS` da `302 Location: http://127.0.0.1:<puerto>/SHA256SUMS`, y `curl -fsSL --proto-redir '=https'` falla con `Protocol "http" is disabled (in redirect)`, rc 1. Los caminos de error (sin `tc2-*`, sin `.sha256`, servidor que no sirve la ruta de espera en 30 s) salen con `ensayo: ROJO: ...` y rc 1.
- YAML: `release.yml` (1 documento) y `plantillas/gitlab/verificacion.gitlab-ci.yml` (2 documentos, spec y cuerpo) cargan con PyYAML. Los 14 JSON de fixtures y los dos movidos a `tareas/04-terminadas/TASK-021|022/evidencia/` son JSON valido y existen; los 12 `origen` apuntan a esas rutas.
- Oraculo de 4D-87: `gh api repos/charliebk/TaskCodeTwo/releases/latest --jq .tag_name` sin release da, real, `gh: Not Found (HTTP 404)` en stderr y rc 1, asi que `grep -q 'HTTP 404'` lo clasifica bien como «no hay estable» (`ultima=""`); cualquier otro fallo imprime el error y para el paso. Un 5.º argumento vacio sigue contando en `$#`, y `case "$#/${1:-}"` acepta `4/local` y `5/publico`. `sin_version` cubre los dos lados (vacia: debe fallar diciendo TC2_VERSION y no instalar; con version: debe instalar exactamente `tc2 <esperada>`).
- Clave de GitLab: la formula (`perfil|runner|huella|""|ordenes`, con `ordenes` = sha256 de comando, argumentos y huella-local separados por `\n`, sin `shell` ni JSON) esta documentada en `docs/ci/verificacion-reutilizable.md` y es coherente con la del workflow (`verificacion.yml:242-243`). `TC2_COMANDO` y las cuatro `TC2_ARGUMENTOS` por perfil estan definidas con inputs que existen en el spec. Ningun codigo Rust lee la clave (grep).

## Lo que no pude reproducir

- Docker Desktop esta parado: no probe el `wget` de busybox real en `alpine:3.22`. NO VERIFICADO que `wget -S -O f url` de busybox imprima `  Location:` con dos espacios en cada redireccion (lo que `destinos` asume); lo cubre el ensayo `instaladores-ensayo (... alpine)` de CI, que ahora comprueba `redirige fuera de https` con `/a-http/`.
- `probar-instalador.sh local` y `probar-actualizar.sh` enteros: necesitan binarios tc2 reales y Linux/macOS (aqui `uname` da MINGW). Probe las piezas por separado.
- `actionlint` no esta instalado y no instale nada.
- La suite de Rust y la prueba de xtask de la clave de GitLab quedan para el otro revisor (no compile).

## Sobre el fallo de CI de GitHub (0 jobs, «workflow file issue»)

El diff de `release.yml` no toca ninguna expresion `${{ }}`: solo añade una linea a `paths`, sustituye el montaje por `. .github/scripts/release-ensayo.sh` y añade la consulta `gh api` dentro de un `run: |` (con `defaults.run.shell: bash`). El fichero carga como YAML valido y no veo error de sintaxis ni de expresion en el diff. Como `ci.yml`, que la rama no toca, falla igual con 0 jobs, y en `develop` ya fallaba antes, el motivo parece ajeno a esta rama; no puedo afirmarlo sin ver el mensaje del workflow en GitHub.

## Regla 4D

- Duplicacion: cumple (el montaje de la release de ensayo vive solo en `release-ensayo.sh`; `destinos`/`redirecciones_https` son un solo comprobador para `descargar` y `ultima_version`; `redireccion_http` del ensayo y `redirecciones_https` del producto no son la misma decision)
- Desviacion: cumple (fixtures, docs y `paths` pertenecen a 4D-86/87/88/93/94)
- Diluvio: cumple (una biblioteca de tres funciones y un servidor de unas 30 lineas)
- Disfraz: cumple (el ensayo de redireccion exige rc distinto de 0, el mensaje exacto segun curl o wget y que no quede `tc2` instalado; el oraculo ya no repite el algoritmo del producto). Salvedad: la rama wget de ese ensayo solo corre en alpine y no la vi con busybox real.

## Lecturas fuera del contexto permitido

- `.github/workflows/verificacion.yml` (lineas 240-243), para comparar la formula de la clave de GitLab con la del workflow, y `grep` de `ordenes` en `crates/`, `xtask/`, `docs/` y `.github/` para ver si algo mas consume la clave.
- `docs/auditoria-4d.md` (solo grep), para confirmar el origen de 4D-94.
