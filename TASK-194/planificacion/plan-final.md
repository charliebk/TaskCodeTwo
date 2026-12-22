# Plan final — TASK-194: primera-tarea.sh, MENORES de la revision de TASK-071a

Duracion estimada: 45 min
Senales: 3 ficheros (`primera-tarea.sh`, `release.yml` solo si hiciera falta, `instalar.md`). Sin codigo de producto ni Rust. Script POSIX sh de unas 170 lineas. Verificacion local con un `tc2` falso y una release de ensayo; la real, el job de CI. Complejidad simple.

## Enfoque

Se edita lo que existe; no se crean ficheros ni helpers. Todo cae en `.github/scripts/primera-tarea.sh` y `docs/distribucion/instalar.md`; `release.yml` no cambia. Orden: MEN-1, MEN-4, MEN-2, documentacion (MEN-5 y MEN-2).

- **MEN-1** (`primera-tarea.sh`, lineas 166-170): tras la comprobacion de `alcanzado`, si `tope=plan` se exige `motivo=origin`; si no, `rojo "plan fallo por otra causa (motivo=$motivo)"`. `motivo` vacio es rojo. Si `alcanzado=plan`, el plan paso y no se exige nada.
- **MEN-4a** (linea 91): sustituir `head -n 1` por seleccion por sufijo. Alias derivado con `uname -s`/`uname -m` (`win-x64` si `$so=windows`, `darwin-arm64`, `darwin-x64`, `linux-x64`, `linux-arm64`), `.exe` en Windows; `awk` elige la linea de `SHA256SUMS` cuyo nombre termina en `-<alias>[.exe]`; si no hay exactamente una, `rojo` (mismo criterio que `install.sh:318`). El script no recibe el alias por argumento.
- **MEN-4b**: tras `tmp=$(mktemp -d)` (linea 37), `trap 'rm -rf "$tmp"' EXIT` y `trap 'rm -rf "$tmp"; exit 1' INT TERM` (patron de `install.sh:303-304`).
- **MEN-4c**: aviso en la cabecera (lineas 1-26) de que en Windows la linea instala en el `%LOCALAPPDATA%\taskcodetwo\bin` real y, sin `TC2_NO_MODIFY_PATH=1`, cambia el PATH de usuario.
- **MEN-2a** (lineas 93-114): `ejecutable` devuelve 2 si falla la descarga y 1 si el hash no casa. El caso bueno trata 2 como `rojo "no se pudo bajar el binario"` y 1 como `rojo "el hash no casa"`; la prueba negativa exige exactamente 1 y con 2 sale rojo (cierra la mutacion M2 del informe).
- **MEN-2b** (`instalar.md`, lineas 459-461): el canal ejecutable comprueba que el binario arranca sin Node y que su hash casa con `SHA256SUMS`: comprueba el script, no el producto.
- **MEN-5** (`instalar.md`, bloque "No verificado", lineas 478-484): vineta con `win-arm64`, `darwin-x64` y `linux-arm64`, que `install.sh` detecta y ningun job prueba.

## Reutilizacion (Regla 4D)

- `rojo()` y `paso()` para MEN-1: una comprobacion al final, sin funcion nueva.
- `ejecutable()` y sus dos unicos usos (lineas 104 y 111) se actualizan juntos.
- `hash_de` y `bajar` sin cambios.
- Patrones `trap` (`install.sh:303-304`) y "una sola linea" (`install.sh:317-322`).
- Derivacion del alias: duplicacion minima y consciente de `install.sh:detectar_alias` (125-144), acotada a pocas lineas y comentada con su origen: el script debe poder ir suelto con `curl | sh`.
- Alternativa descartada: pasar el alias por argumento desde `release.yml` (cambia el contrato `Uso:` y el workflow).

## Fuera de alcance

MEN-3 y el cuarto punto de MEN-4 (`init`, `new` y `plan` con el HOME real): no estan en los criterios; se anotan como no cerrados en el `## Resultado`.

## Riesgos aceptados

- Duplicacion corta de la tabla de alias de `install.sh` (comentada).
- `trap` en Git sh, dash y sh de macOS: solo construcciones ya presentes en `install.sh`.
- La seleccion por sufijo no se ejerce contra seis binarios en CI hasta la release publicada: prueba local con un `SHA256SUMS` de varias lineas y nota de no verificado.

## Plan de pruebas

Todo en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-194`, borrado al terminar.

- Criterio 1 (MEN-1), 3 casos: `plan` falso con `motivo=origin` y salida 1 → ok; con `panic` sin `motivo=` → ROJO; con `motivo=otro` → ROJO. Mutacion: quitar la comprobacion y ver que los rojos pasan a verde.
- Criterio 2 (MEN-4), 3 casos: `SHA256SUMS` de 6 lineas con el binario del sistema fuera de la primera posicion, servido con `release-ensayo.sh` en 127.0.0.1 → binario correcto; sin linea o con dos → rojo; `$tmp` borrado en rojo y en exito. `grep` del aviso en la cabecera.
- Criterio 3 (MEN-2), 2 casos: `bajar` falla solo para `exe-malo/` → rojo (mutacion M2 del informe); descarga fallida en el caso bueno → mensaje "no se pudo bajar". `grep` de la frase en `instalar.md`.
- Criterio 4 (MEN-5), 1 caso: `grep` de los tres alias en el bloque "No verificado".
- Comunes: ejecutar con bash y dash si hay; sin `local`, `[[`, arrays ni `pipefail`. El job `primera-tarea` de CI queda no verificado hasta el push y se dice en el `## Resultado`.

## Decisiones (tomadas con lo recomendado, modo automatico)

1. MEN-3 y el cuarto punto de MEN-4 quedan fuera y se anotan en el `## Resultado`.
2. Con `tope=plan`, `motivo` vacio es rojo y solo `origin` vale.
3. El alias se deriva con `uname` en el script; `release.yml` no cambia.
