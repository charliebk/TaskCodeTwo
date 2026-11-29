# Informe de revision — TASK-117 (ronda 1)

- Commit revisado: f2096f0457de8f5abe273ddf56e0d748b7d2db62
- Revisor: code-quality-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | crates/tc2/src/desinstalar/proyecto.rs:288 | implementacion |
| MEN-2 | MENOR | abierto | docs/distribucion/instalar.md:160 | implementacion |

### MEN-1: con config de formato 2 invalida y `--config`, `personas.yml` se borra y la config queda

Reproduccion (binario compilado en el clon, repo temporal con
`.taskcode/config.yml` = `formato: 2` + `clave_que_no_existe: 1` y un
`.taskcode/personas.yml`):

`tc2 desinstalar --proyecto --config --simular` ->
`config.yml ... decision=persona motivo=config-invalida orden=Remove-Item...`
y `personas.yml ... decision=borra`, resultado `ok`.

El motivo de no borrar la config es que puede estar a medio editar y la
persona debe verla; `personas.yml` (que va con ella) si se borra sin aviso,
y el proyecto queda con la config y sin personas. No pierde nada que no
pidiera `--config`, por eso MENOR. Opciones: tratar `personas.yml` igual
(persona con la orden) o dejar dicho en `instalar.md` que solo la config se
reserva.

### MEN-2: el texto de `no-es-tc2` dice «arranca y no responde como tc2», pero cubre mas casos

`es_tc2` devuelve `Otro` (-> `no-es-tc2`) tambien para un enlace simbolico
(no se ejecuta) y para un binario que pasa el plazo de 10 s. Un enlace
simbolico `~/.local/bin/tc2 -> tc2 real` saldra `no-es-tc2`. El comportamiento
(conservar) es el mismo que antes; solo el motivo y la doc son imprecisos.
Verificado por lectura de `maquina.rs` (`es_tc2`, enum `Veredicto`), no
ejecutado el caso del enlace (en Windows requiere privilegios). Sin test del
camino `Ok(None)` (plazo).

## Verificacion empirica

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-117-r1-calidad`,
  `CARGO_TARGET_DIR` dentro del clon, Windows.
- `cargo test -p tc2 --locked --test desinstalar`: 24 pasados, 0 fallidos.
- `--test init`: 26 pasados, 0 fallidos. `--lib desinstalar`: 10 pasados.
  No corri la suite completa (la peticion no trae la verificacion de la
  ronda; me limite a los tests afectados, como pedia el foco).
- A mano, con `tc2 desinstalar --maquina --simular` y `TC2_INSTALL_DIR`:
  - fichero de texto llamado `tc2.exe` -> `dueno=ajeno motivo=no-arranca`;
  - `whoami.exe` copiado como `tc2.exe` -> `motivo=no-es-tc2`;
  - copia del `tc2` real -> `dueno=taskcodetwo decision=borra` (no borra con
    `--simular`; el fichero sigue).
  - Todas las rutas y ordenes de la salida con un solo separador (`\`),
    incluida la orden `Remove-Item -LiteralPath '...'`.
- Config rota: con `--config`, queda `persona`/`config-invalida` con su
  orden, y el fichero intacto; sin `--config`, `conserva motivo=sin-config`.
- Ordenes de plugin: por lectura, `seguro()` limita clave y scope a
  `[A-Za-z0-9._@-]`, asi que sin comillas valen en cmd, PowerShell y sh;
  el test unitario cubre `;`, `'` y la clave ajena.
- Doc de `instalar.md` contrastada con el codigo: coincide (no se ejecuta el
  de la carpeta propia de Windows ni el en marcha; plazo de 10 s; enlaces
  duros y simbolicos segun `escritura::atomica_con`: simbolico canonicalizado,
  temporal + rename que separa los duros).
- Gitconfig de fixtures: `maintenance.auto=false`, `gc.auto=0`; el test
  `la_fixture_desactiva_el_mantenimiento_automatico` lo comprueba. La
  carrera de macOS no la he podido reproducir (solo CI).
- Mutantes propios: no ejecutados; me apoyo en M1..M8 de la autorrevision de
  la tarea (no reverificados).

## Regla 4D

- Duplicacion: cumple (el `fn t` de `inventario.rs` se elimina; los candidatos
  `Veredicto` y `ruta` son homonimos de otros dominios, sin la misma decision
  escrita dos veces).
- Desviacion: cumple (los cambios de `init/aplicar.rs` e `inventario.rs`
  son la misma conversion ruta->texto del criterio 5).
- Diluvio: cumple (un enum privado de tres variantes y un helper de test).
- Disfraz: cumple (los tests nuevos comprueban lineas concretas; sin
  `assert!(resultado)` vacios).

## Lecturas fuera del contexto permitido

Para revisar el diff de la ficha: `crates/tc2/src/desinstalar/maquina.rs`,
`proyecto.rs`, `crates/tc2/src/escritura.rs` y `actualizar_cli.rs`
(`ejecutar_con_limite`), para contrastar lo que dice `instalar.md` con el
codigo (motivo: el foco pide revisar el comportamiento y la doc).

## Estado de los hallazgos (ronda 1)

- MEN-1: aceptado: es la decision D3 (A) del plan aprobado (personas.yml sigue como ahora; el criterio solo habla de la config). Si se quiere cambiar, tarea aparte.
- MEN-2: corregido: instalar.md dice que no-es-tc2 cubre tambien el plazo de 10 s y el enlace simbolico (comprobado en maquina.rs:388-395).
