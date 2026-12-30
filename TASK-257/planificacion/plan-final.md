# Plan final: TASK-257. Windows Hello con la cara: presencia sin intencion en `--confirmar so`

Ronda 1, en una sola pasada: arquitectura, riesgos y unificacion por un mismo agente (la falta de discrepancias de fondo no prueba nada). Origen: hallazgo de la parada 2 y los MENOR H3, H4 y M-R3-1 de la revision de la TASK-245.

**Aviso para la aprobacion:** en el equipo de la parada 2 (este) Windows Hello solo tiene PIN; no hay biometria. La aceptacion sin pulsar de la TASK-245 no la explica la cara. Ver D11 y R1.

## Enfoque propuesto

Base comprobada (solo lectura, 2026-12-30):

- **H3:** `con_confirmacion_en` (`crates/tc2/src/lib.rs:920-935`) monta el resolver con `resolver_quien_con((dir, g, ahora), c, true)` (`:927`); ningun test pasa por ahi. El `tty` solo se nota en `identidad::resolver_con` (`identidad.rs:656-663`): con terminal trae antes la rama base (`git fetch` visible en `Git::registro()`).
- **H4:** `GhAuthToken::token_persona` lanza `gh` por el `PATH` (`presencia.rs:1050`); los comentarios `lib.rs:908` y `presencia.rs:40-42` dicen lo contrario. El ADR ya reconoce A5 (`F11-1-panel-web.md:481`). El token se lee tras el gesto y pasa por `identidad::exigir_persona`.
- **M-R3-1:** `presencia.rs:16-20` y el ADR (`:482`) prometen que «con una clave `-sk` cada firma sigue pidiendo el gesto». Lo garantizado es que `veredicto_de_firma` verifica sin `no-touch-required`; que pide Hello para poner el bit lo decide Windows.
- **Doctor:** modulo puro con envoltorios; `doctor::Entorno` (`:342-353`) tiene el precedente `claude: Option<&Path>`. Tres construcciones de `Entorno` en tests (`tests/aprobar.rs:1049`, `tests/estimacion.rs:849`, `tests/frescura.rs:511`) y la de produccion en `lib.rs:1191`.
- **Sin dependencias ni FFI** (`unsafe_code = "forbid"`, sin `windows` ni `winreg`). Precedentes: `SSH_KEYGEN_SISTEMA` (ruta absoluta), `actualizar_cli::ejecutar_con_limite`, guarda `LANZAN_PROCESOS` (`tests/seguridad.rs:486-529`).
- **Senal de la cara sin privilegios:** `reg.exe query HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\WinBio /s` da `FaceBioUnitConfigured`, `SensorInfo\AvailableFactors` (mascara: `0x2` cara, `0x8` huella, `0x10` iris) y `AccountInfo\<SID>\EnrolledFactors` (legible por `BUILTIN\Usuarios`). Formato independiente del idioma; sin clave, codigo 1. SID con `whoami.exe /user /fo csv /nh`. El sensor virtual «Windows Hello Face Virtual Software Device» (`Bootstrap`) existe en todo Windows 11: no sirve como senal.
- **Equipo de la parada 2:** `FaceBioUnitConfigured = 0x0`, `AvailableFactors = 0x0`, sin `AccountInfo` del usuario, ningun dispositivo `Biometric`; evento 5702 de HelloForBusiness: «Protector de PIN = true, Protector biometrico = false»; aserciones WebAuthN de `ssh:tc2-firma` del 25-12 con marcas `0x5` (UP+UV). La aceptacion «en 1-2 s sin pulsar nada» no la explica la cara (D11).

Cambios, en este orden:

0. **Medir otra vez** con las mismas consultas de solo lectura y anotarlo en el Resultado.
1. **H3:** extraer en `lib.rs` `fn resolver_tras_el_gesto((dir, g, ahora))` que llama a `resolver_quien_con(.., true)` (doc con el porque); `con_confirmacion_en` la usa. Test T3.1.
2. **Aviso de doctor:** modulo nuevo `crates/tc2/src/doctor/hello.rs` con `REG_SISTEMA` y `WHOAMI_SISTEMA` (System32, ruta absoluta), `CLAVE_WINBIO`, `CARA: u32 = 0x2`, `ESPERA` 10 s; `Factores { configurada, disponibles, inscritos: Option<u32> }`; trait `Biometria`; `factores_de(reg, sid)` puro (`EnrolledFactors` solo de `AccountInfo\<sid>`, nunca `.DEFAULT` ni otro SID); `sid_de(whoami)` puro; `hallazgo(r)` puro; `BiometriaDelSistema` con `ejecutar_con_limite` (codigo 1 y stdout vacio = sin cara; no poder lanzar = `Err`). Regla: `aviso` si `configurada || disponibles & CARA != 0 || inscritos & CARA != 0` con `entorno hello aviso motivo=cara-es-presencia inscrita=<si|no|desconocido> arreglo=ver-adenda-TASK-245-F11-1`; sin cara `entorno hello ok`; error `entorno hello no-comprobado motivo=hello-ilegible`. `doctor::Entorno` gana `hello: Option<&dyn hello::Biometria>`; `comprobar` lo anade tras los de plataforma y despues del corte de «sin git». `lib.rs`: `lector_hello(es_windows)`; `orden_doctor` pasa `lector_hello(presencia::disponible(cfg!(windows)))`. `hello: None` en las tres construcciones de tests. `LANZAN_PROCESOS` pasa a 13 con `doctor/hello.rs`. Tests T2.1-T2.3.
3. **H4 (descartado con motivo; se corrige la doc):** `lib.rs:908`, `presencia.rs:40-42` y la doc de `GhAuthToken` dicen que `gh` sale del `PATH` y por que no da nada (tras el gesto, A5, `exigir_persona`).
4. **M-R3-1 (descartado el cambio de codigo; se corrige la doc):** `presencia.rs:16-20` y `F11-1-panel-web.md:482` dejan de prometer «cada firma pide el gesto» y dicen que la firma se verifica sin `no-touch-required`; que exige Hello es cosa de Windows.
5. **ADR (criterio 1)** en `docs/adr/F11-1-panel-web.md`: (a) `:474` «el PIN o la huella» anade «o la cara; con la cara basta estar delante (nota TASK-257)»; (b) `:482` como en el punto 4; (c) `:559` el seguimiento «Rechazo de un lote...» pasa a «Descartado en la TASK-257 (D9)»; (d) «### Nota TASK-257 (2026-12-30): con la cara, presencia y no intencion» al final de la adenda TASK-245: lo visto en la parada 2; con la cara el gesto es presencia, no intencion; la decision de Carlos del 2026-12-25 de no quitar el reconocimiento facial (riesgo aceptado); lo que lo contiene (desafio atado a verbo, ID, version y nonce; `MAX_LOTE`; approve reversible; `confirmacion.lock`; aviso `entorno hello`); la medida del 2026-12-30 (D11); H4 y M-R3-1 descartados con motivo; tests `t257_*`.

Duracion estimada: 140 min

(Implementacion ~70 min: ~120 lineas de codigo y ~130 de tests, ADR y medida. Verificacion rapida completa ~50 min. Revision y cierre ~20 min.)

### Decisiones

- **D1.** La lectura del sistema vive en `doctor/hello.rs`, declarado en `LANZAN_PROCESOS` (no escondido en `presencia.rs`).
- **D2.** Senal: `FaceBioUnitConfigured`, `AvailableFactors` y `EnrolledFactors` del SID propio, en una llamada a `reg.exe`. Descartados `Bootstrap`, el registro de eventos (dependen del idioma o existen siempre) y WinRT/PowerShell (lento, por `PATH`).
- **D3.** «Sensor facial activo» = configurado o disponible; `inscrita=si` si ademas esta inscrita; sin SID, `inscrita=desconocido`.
- **D4.** Solo la cara (`0x2`); el iris queda como hallazgo no corregido.
- **D5.** Fuera de Windows no hay hallazgo (`lector_hello(false)` = `None`).
- **D6.** `aviso`, no `falla`: riesgo aceptado; el codigo de salida no cambia.
- **D7.** H3 se corrige con la extraccion y un test que observa el `git fetch`.
- **D8.** H4 se descarta: `gh` por ruta absoluta romperia instalaciones legitimas (scoop, choco) sin ganar nada (A5). Se corrige la doc.
- **D9.** No se hace el seguimiento «rechazar lotes si doctor ve la cara»: fuera de criterios, riesgo aceptado y detector sin validar en un equipo con cara.
- **D10.** M-R3-1: solo doc; fijar `SSH_AUTH_SOCK` no mejora la propiedad y obligaria a repetir la prueba manual de Hello.
- **D11.** La medida del 2026-12-30 (solo PIN en el equipo de la parada 2) entra tal cual en la nota del ADR; la aceptacion sin pulsar se trata como presencia sin intencion sea cual sea el factor; el aviso de doctor no la cubre en ese equipo. Al cerrar se da de alta con `tc2 new` la tarea de seguimiento «Hello acepto la firma `-sk` sin gesto en un equipo solo con PIN: reproducir y explicar» (etiqueta `seguridad`), y va al Resultado como hallazgo no corregido.
- **D12.** No se trocea.

## Reutilizacion (Regla 4D)

| Pieza | Donde | Papel aqui |
|---|---|---|
| `Hallazgo`, `Estado`, patron de `hallazgo_git` | `doctor/mod.rs:58-157`, `doctor/entorno.rs:31` | forma del hallazgo `entorno hello` |
| Puerto opcional `claude: Option<&Path>` | `doctor/mod.rs:352`, `:393` | modelo de `hello` |
| `SSH_KEYGEN_SISTEMA` | `presencia.rs:74` | modelo de las rutas absolutas |
| `ejecutar_con_limite` | `actualizar_cli.rs:462` | plazo de `reg.exe` y `whoami.exe` |
| `presencia::disponible` | `presencia.rs:374` | decide si hay lector |
| `resolver_quien_con` | `lib.rs:889` | lo llama `resolver_tras_el_gesto` |
| `Git::registro`, `git::prueba` | `git/puerto.rs:450`, `git/prueba.rs` | T3.1 |
| `LANZAN_PROCESOS` | `tests/seguridad.rs:486` | se declara el modulo nuevo |

Nuevo: el trait `Biometria`, `Factores` y el parser de `reg query` (no hay lector de HKLM en el crate; `desinstalar/puertos.rs` usa PowerShell por `PATH` para otro dato).

## Desacuerdos entre roles, y como se resuelven

(Mismo agente: son alternativas comparadas.)

1. Donde se lee el registro: gana riesgos (D1).
2. Senal: gana riesgos (D2, D3).
3. H4: gana riesgos (D8), descartar.
4. M-R3-1: gana arquitectura (D10), solo doc.
5. Rechazar lotes con la cara: gana arquitectura (D9).
6. Fuera de Windows: gana arquitectura (D5).

## Riesgos aceptados y que los contiene

| # | Riesgo | Contencion |
|---|---|---|
| R1 | La premisa no se cumple en el equipo de la parada 2 (solo PIN): el aviso no salta alli y la aceptacion sin pulsar sigue sin explicar | D11: nota del ADR con la medida, tarea de seguimiento y hallazgo en el Resultado |
| R2 | Senal de `WinBio` no vista en un equipo con cara | Tres senales en OR, T2.1 con el formato medido, hallazgo «sin validar en un equipo con cara» |
| R3 | Falso positivo por `Bootstrap` o `.DEFAULT` | No se leen; T2.1 con `.DEFAULT` y otro SID con `0x2` que no avisan |
| R4 | `reg.exe`/`whoami.exe` sustituidos por el `PATH` | Ruta absoluta de System32 |
| R5 | `doctor` lento o colgado | `ejecutar_con_limite` 10 s; al agotarse, `no-comprobado` |
| R6 | Tests de binario con cuentas fijas de `doctor` | Hallazgo tras el corte de «sin git»; `salida_acotada` aguanta uno mas |
| R7 | H3 cambia el camino confirmado | Misma llamada extraida; regresiones de `--confirmar so` |
| R8 | La doc corregida rompe una guarda de texto | `ninguna_variable_elige_el_confirmador` mira lecturas de entorno |
| R9 | clippy por trait-objeto o `impl Fn` | `struct` unidad `static`; clippy y fmt |

Vuelta atras: revertir el commit.

## Plan de pruebas

**Criterio 1** (0 tests): documentacion; la revision comprueba las cuatro ediciones del ADR con la medida y la decision de Carlos con su fecha.

**Criterio 2** (3 nuevos):
- **T2.1** `doctor::hello::tests::t257_factores_y_hallazgo_de_hello`: todo `0x0` -> ok; `AvailableFactors 0x2` -> aviso `inscrita=no`; `FaceBioUnitConfigured 0x1` -> aviso; `EnrolledFactors 0xa` en el SID propio -> aviso `inscrita=si`; `0x8` solo -> ok; `0x2` solo en `.DEFAULT` y otro SID -> ok; SID `None` con `0x2` -> `inscrita=desconocido`; stdout vacio -> ok; `Err` -> `no-comprobado motivo=hello-ilegible`. `sid_de` con la linea CSV medida y con basura.
- **T2.2** `tests/doctor.rs::t257_doctor_avisa_de_la_cara_con_el_lector`: `comprobar` con un `Biometria` falso `0x2` da el aviso; con `None`, ningun hallazgo `hello`.
- **T2.3** `lib.rs` `tests::t257_doctor_mira_hello_solo_en_windows`.
- Mutantes: (a) `!= 0` -> `== 0`; (b) `CARA` -> `0x8`; (c) quitar `configurada`; (d) `EnrolledFactors` de cualquier `AccountInfo\*`; (e) quitar el `push`; (f) `lector_hello` siempre `None`; (g) `inscrita` fijo a `no`.

**Criterio 3** (1 nuevo; H4 y M-R3-1 son doc, motivo en D8 y D10):
- **T3.1** `lib.rs` `tests::t257_resolver_tras_el_gesto_va_con_terminal`: repo `git::prueba` con `origin` a un desnudo local; alguna linea de `g.registro()` empieza por `git fetch`.
- Mutante: `true` -> `false` en `resolver_tras_el_gesto`.

Regresiones: `doctor` (unitarios, `tests/doctor.rs`, `tests/recursos.rs`, `tests/frescura.rs`), `solo_los_modulos_declarados_lanzan_procesos`, `ninguna_variable_elige_el_confirmador`, `--confirmar so` de `tests/aprobar.rs` y `tests/terminar.rs`, `tests/presencia.rs`.

Verificacion: `tc2 verificar --perfil rapida`, clippy y fmt; mutantes con `cargo test -p tc2 t257_`; en esta maquina `tc2 doctor --json` da `entorno hello ok`.

## Lo que necesita decision de una persona

Nada abierto: D1-D12 toman lo recomendado. Carlos deberia leer D11 y R1 antes de aprobar: en el equipo de la parada 2 Hello solo tiene PIN; la aceptacion sin pulsar de la TASK-245 no la explica la cara y podria ser mas grave (un gesto que no se pidio). El plan sigue con el alcance de los criterios, deja la medida en el ADR y abre una tarea de seguridad aparte para reproducirlo.

## Troceo

### Parte a: criterios 1 y 3

Nota y ediciones del ADR, H3 (extraccion y T3.1), H4 y M-R3-1 como correccion de doc.

### Parte b: criterio 2

`doctor/hello.rs`, puerto en `doctor::Entorno`, `lector_hello`, `LANZAN_PROCESOS` y T2.1-T2.3.

Motivo para no trocear: se pasa de 60 min sobre todo por la verificacion completa (~50 min) y el cierre, fijos por entrega. Partir anadiria otra verificacion y revision sin reducir riesgo: la nota del ADR cita el aviso y los tests de la parte b, y las dos salen del mismo seguimiento de la TASK-245. Se aplica lo recomendado (no trocear), segun la instruccion vigente de Carlos de seguir en automatico con lo recomendado.
