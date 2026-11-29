# Informe de revision — TASK-167 (ronda 2)

- Commit revisado: 3a12d7f9525023def463c176da9e5623d4341190 (HEAD de la rama, 681418f, cambia solo tareas/; instalar/ y xtask/ son identicos)
- Revisor: code-quality-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|

Sin hallazgos.

Verificacion de la ronda 1:

- MEN-1 (`destinos` dejaba ` [following]` y no reconocia `LOCATION:`): **corregido**. Con la funcion de `instalar/install.sh:50-52` ejecutada con `sh` sobre cabeceras de busybox, GNU, CRLF, GNU+CRLF, mayusculas, minusculas, `Location:` sin espacio, Location vacio y dos Location en una misma salida, `destinos` devuelve solo la URL (sin `\r`, sin ` [following]`) y `ultima_version` devuelve `2.0.0` limpio con `wget` simulado.
- `redirecciones_https` (`install.sh:56-58`) sigue rechazando `http://` y relativas (`/charliebk/...`), y rechaza tambien una salida con un salto http en cualquier posicion (`http://evil...` antes o despues de un https). `ultima_version` falla en esos casos con el mensaje de `redirige fuera de https`, sin usar la respuesta.
- Test nuevo `destinos_deja_solo_la_url` y ajuste de `las_dos_ramas_de_wget_miran_las_redirecciones`: **verificados por mutacion**. En un clon de scratch con la sed anterior (`s/^ *[Ll]ocation: *//p`), `destinos_deja_solo_la_url` falla con `left: "...v1.0 [following]"`. Nota: esa misma mutacion hizo fallar otros dos tests, pero fue porque mi sustitucion con sed dejo `install.sh` roto, no por la mutacion en si; no cuenta como evidencia.
- Suite: `cargo test -p xtask instaladores` sobre el clon de la rama (681418f): 9 de 9 pasan. Esto es solo el modulo `instaladores`, no la suite entera de xtask ni de tc2.
- `sh -n instalar/install.sh`: OK.

Nota no hallazgo (MENOR, no en la tabla): si la cabecera trae un tabulador antes de `[following]` (`Location: URL<TAB>[following]`), el `[^ ]*` se queda con el tabulador y `ultima_version` devuelve `2.0.0<TAB>[following]`. No ocurre con GNU wget (usa espacio), y falla cerrado: `main` rechaza la version con `version no valida`. No se propone correccion en esta ronda.

Alcance declarado: revision acotada al diff de la correccion, como pide la peticion. No se han repasado de nuevo las ramas de curl ni el resto de `install.sh`.

## Regla 4D

- Duplicacion: cumple (un solo lector de `Location` en `install.sh`; el test lo cuenta)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (el test nuevo compara la salida exacta, no solo que no sea vacia)

## Lecturas fuera del contexto permitido

ninguna
