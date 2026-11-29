# Plan — TASK-117: Seguimiento de F2-14: menores aceptados de tc2 desinstalar

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 130 min (de la rama abierta al cierre con merge; senales: 6 criterios pequenos en `crates/tc2/src/desinstalar/`, `plan_dato.rs`, `tests/comun/` y `docs/distribucion/instalar.md`; ningun contrato entre modulos cambia; lo caro es esperar al job `codigo (macos-latest)`). Trocear: no (todo cuelga de los mismos dos ficheros de test; separar lo de macOS dejaria develop en rojo).

Orden:

1. **Rojo de macOS (criterio 6), primero**: desbloquea la CI. En `crates/tc2/tests/comun/mod.rs:38` la constante `CONFIG` (gitconfig aislado de cada `Fixture`) gana `[maintenance] auto = false` y `[gc] auto = 0`: tras `git commit` git no lanza el mantenimiento en segundo plano que crea y borra `.git/objects/maintenance.lock`. `instantanea.rs` no se toca: ignorar `*.lock` tapa el sintoma pero un gc/maintenance en segundo plano podria empaquetar objetos entre las dos instantaneas y dar falsos «ha tocado algo».
2. **`es_tc2` con tres resultados (criterio 1)**: en `desinstalar/maquina.rs:360` pasa de `bool` a un enum privado `Veredicto { Tc2, Otro, NoArranca }`: `Err` de `ejecutar_con_limite` -> `NoArranca`; `Ok(None)` (plazo) o salida que no es de tc2 -> `Otro`. En `maquina.rs:92-96` el ajeno sale con `motivo=no-es-tc2` o `motivo=no-arranca`; en ambos `conserva` y `dueno=ajeno`. Sin cambio de firmas publicas.
3. **Ordenes de `claude plugin uninstall` (criterio 3b)**: en `maquina.rs:222`, `:426` y `:429` se quitan las comillas simples. `seguro()` (`maquina.rs:395`) ya garantiza `[A-Za-z0-9._@-]` en clave y scope, asi que la orden vale igual en cmd.exe, sh y PowerShell.
4. **Config `formato: 2` con esquema roto (criterio 4)**: en `desinstalar/proyecto.rs:265-280` se separa `Motivo::ConfigInvalida` de `Ok(_)`; con `--config` pasa a `Decision::Persona` con `motivo("config-invalida")` y `orden(orden_borrar(..))`. El aviso por stderr ya sale por la rama `(Persona, Some(orden))` de `Accion::aviso` (`mod.rs:238`); sin texto nuevo en el catalogo. Sin `--config` nada cambia.
5. **Un solo separador (criterio 5)**: `plan_dato::t` (`plan_dato.rs:193`) normaliza `/` a `\` con `cfg!(windows)` (en Unix `\` es valido en un nombre: no se toca). `orden_borrar` (`desinstalar/mod.rs:292`) usa `t()` en vez de `display()`. El separador depende del anfitrion.
6. **Documentacion (criterios 2 y 3a)** en `## Desinstalar` de `docs/distribucion/instalar.md` (160-174): `es_tc2` ejecuta `<bin> version --json` tambien con `--simular` (plan como dato, F1-12: no ejecutarlo haria mentir a la simulacion); el reescrito atomico rompe enlaces duros y exige escribir en la carpeta; motivos nuevos `no-arranca` y `config-invalida`.

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

- `crate::actualizar_cli::ejecutar_con_limite` (`actualizar_cli.rs:515`): su `io::Result<Option<Output>>` ya separa «no arranca» de «arranco».
- `seguro()` (`maquina.rs:395`): garantia que permite quitar las comillas. `Sistema::comillas` (`instalacion.rs:139`) se queda para rutas.
- `Accion::aviso` + `HAZ_TU` (`desinstalar/mod.rs:238`) y `orden_borrar` (`mod.rs:292`) para el aviso de config invalida.
- `crate::config::leer` y `Motivo::ConfigInvalida` (`config/mod.rs:357`).
- `plan_dato::t`, unica funcion ruta->texto de `desinstalar` e `init`; y el `fn t` identico de `inventario.rs:277` pasa a usarla (D4).
- `Fixture::CONFIG` (`tests/comun/mod.rs:38`); `gc.auto`, `maintenance.auto` no aparecen en otro sitio.
- Tests: `comun::BINARIO`, `Fixture::en_target` (fuera de `%TEMP%` por el antivirus), `entorno`, `correr`, `stdout`, `decisiones` de `tests/desinstalar.rs`.
- Nuevo: solo `enum Veredicto` privado en `maquina.rs`. Ningun helper de test nuevo.

## Lo que el rol no cubrio

- Riesgos: que ningun camino salte `seguro()` al quitar comillas; efecto de `t()` en `expandir`/`quitar_del_path` (suponer que `texto::normal` compara sin separador: leer `desinstalar/texto.rs`) y en la salida de `init` en Windows.
- Dominio: config rota a cargo de la persona o borrada con aviso; `personas.yml` junto a ella; tc2 que se pasa del plazo.
- Testing: plan de pruebas no contrastado por un rol de testing.
- Criterio 6 no se reproduce en Windows; solo lo cierra la CI de macOS y la carrera es intermitente.

## Riesgos aceptados y que los contiene

- Carrera de macOS intermitente (un verde no la descarta): se elimina la causa y se anade el test determinista C6-a.
- `t()` cambia la salida de `init`/`inventario` en Windows con separadores mezclados: suite completa en Windows y tests de `init` que comparan rutas.
- C1-a depende de como responde libtest a `version --json`: el test exige `motivo=no-es-tc2`; si no arrancara saldria `no-arranca` y quedaria rojo.
- Documentar en vez de arreglar enlaces duros y `--simular` (consigna: lo mas barato y honesto): `instalar.md` lo dice explicito.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo), en `crates/tc2/tests/desinstalar.rs` salvo indicacion:

- C1-a `un_tc2_ajeno_que_arranca_no_se_borra`: copia de `std::env::current_exe()` en `install_dir/tc2[.exe]` (en `Fixture::en_target`): `dueno=ajeno decision=conserva motivo=no-es-tc2`. Mutante: `Err` y `Otro` con el mismo motivo.
- C1-b: `un_tc2_ajeno_no_se_borra` exige `motivo=no-arranca`. Mutante: invertir motivos.
- C1-c `un_tc2_de_verdad_en_install_dir_se_borra`: copia de `comun::BINARIO`, `--maquina --simular`: `clase=binario dueno=taskcodetwo decision=borra`. Mutante: `es_tc2` siempre `Otro`.
- Criterio 2: solo documentacion.
- Criterio 3: ajustar `plugin_y_gestor_no_borran_el_binario` (orden sin `'`); C3-a unitario en `maquina.rs` `ordenes_de_plugin_sin_comillas_ni_metacaracteres` (sin `' " % ^ & | ; $`, tambien sin scope). Mutante: volver a poner comillas. Enlaces duros: documentacion.
- C4-a `config_formato_2_rota_queda_para_la_persona`: `"---\nformato: 2\nclave_que_no_existe: 1\n"` con `--proyecto --config`: config sigue, `decision=persona motivo=config-invalida`, orden en stderr. Mutante: `ConfigInvalida` como `Ok`.
- C5-a `rutas_con_un_solo_separador`: en Windows `home.join("AppData/Local")`; ninguna `ruta=`/`orden=` con `/` (Windows) ni `\` (Unix), salvo el sufijo `#hooks`. Mutante: quitar la normalizacion o dejar `display()`.
- C6-a `la_fixture_desactiva_el_mantenimiento_automatico`: `git config --get maintenance.auto` = `false`, `gc.auto` = `0`. Mutante: quitar las lineas. Mas el job `codigo (macos-latest)` en verde.

## Lo que necesita decision de una persona

- D1 rojo de macOS: (a) desactivar `maintenance.auto` y `gc.auto` en `Fixture` [recomendada]; (b) `instantanea` ignora `*.lock`; (c) las dos.
- D2 tc2 que pasa del plazo de 10 s: (a) `motivo=no-es-tc2` [recomendada]; (b) motivo `no-responde`.
- D3 `personas.yml` junto a config rota con `--config`: (a) sigue como ahora [recomendada]; (b) tambien a cargo de la persona.
- D4 `fn t` duplicado en `inventario.rs:277`: (a) usa `plan_dato::t` [recomendada]; (b) dejarlo como hallazgo 4D.
- D5 criterios 2 y 3a se cumplen documentando en `instalar.md` [recomendada].

## Respuestas de la persona (consigna 2026-11-28: «terminamos todas las de H0», opcion recomendada; 2026-11-29: ciclo corto)

- D1: A. D2: A. D3: A. D4: A. D5: si.
- Trocear: no.
- Ciclo corto: los MENOR de revision se aceptan o pasan a tarea nueva salvo correccion trivial; se espera solo a la CI que toca lo cambiado (ci; release no, no se tocan lanzadores ni instaladores).
