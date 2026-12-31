# Plan — TASK-296: T-A confirmacion remota: detector de credenciales de persona y fallo cerrado de --confirmar github

(Consolidado de 2 roles, arquitectura [A] y riesgos [R], cubiertos por un solo agente de diseno: no hay salidas de brainstorm separadas. Los desacuerdos son reales entre los dos puntos de vista.)

## Enfoque propuesto

Duracion estimada: 140 min

Senales: dos modulos nuevos (~400 lineas con tests); generalizar el lector de `--confirmar` en `presencia.rs` sin tocar sus 7 llamadas; un campo nuevo en `doctor::Entorno` (8 construcciones en 5 ficheros); ramas de `approve` y `finish` en `lib.rs`; catalogo i18n es/en y `docs/referencia*.md` regenerados; nota en el ADR F11-3; medida manual de Carlos (M1-M4); `tc2 verificar --perfil rapida` ~42 min por ronda. Heuristica del repo: 98-152 min.

### Que hace T-A

1. **Detector de credenciales de persona.** Solo nombres, presencia y scopes; nunca valores. Lo usan `tc2 doctor` (hallazgo `entorno credenciales-persona`) y `tc2 approve|finish ... --confirmar github`, que falla cerrado con `rechazada motivo=credencial-de-persona-en-maquina` antes de cualquier llamada a la plataforma.
2. **`--confirmar github` existe desde T-A pero no pide nada.** Sin credencial sale `rechazada motivo=confirmacion-no-disponible` hasta que T-C (TASK-299) ponga el pedir. El detector va siempre primero: el «sin crear PR» queda fijado por la estructura.
3. **R295-N1.** El ADR F11-3 declara el limite del PAT fine-grained (sin scopes no se ve `Pull requests: write`). Carlos mide que `--confirmar so` sigue funcionando con un PAT fine-grained sin escritura en PR y que un commit por la API con ese PAT no cuenta como aprobacion.

### Decisiones

**D1 [A]. Modulos.**
- `crates/tc2/src/credenciales_persona.rs` (nuevo, raiz del crate; lo usan doctor y approve/finish).
- `crates/tc2/src/sistema.rs` (nuevo): ordenes de solo lectura con plazo. Se mueven aqui `salida_de` (`doctor/hello.rs:148`), `REG_SISTEMA`, `WHOAMI_SISTEMA` y `ESPERA`, y se anade `existe`. `doctor/hello.rs` pasa a usar `sistema`.
- `confirmacion_remota.rs` (TASK-297) no se toca: es puro y lo comparte la CI.

**D2 [A]. Interfaz con dobles.** `trait Sondas`, sin ningun metodo que devuelva el valor de un secreto: `gh(&self, host) -> Result<Option<String>, String>` (`None` sin gh), `en_proceso(&self, nombre) -> bool`, `en_registro(&self, clave, nombre) -> Result<bool, String>`, `perfiles_con(&self, nombres) -> Result<Vec<String>, String>` (solo nombres de fichero), `cmdkey(&self) -> Result<String, String>`. Parte pura: `deteccion(&dyn Sondas, host) -> Deteccion { bloquean, alcance_no_visible }`, `hallazgo(&Deteccion) -> doctor::Hallazgo`, `rechazo(op, ids, &Deteccion) -> Option<Informe>`, `confirmar_github(op, ids, &dyn Sondas, host, pedir: &mut dyn FnMut() -> Informe) -> Informe` (llama a `pedir` solo si `bloquean` esta vacio). Produccion: `SondasDelSistema { git, dir }`.

**D3 [A+R]. Que bloquea** (en `--confirmar github`; aviso en doctor):
1. **gh**: `gh auth status --hostname <host de origin> --json hosts --jq '.hosts[][] | [.state, .tokenSource, (.scopes // "")] | join("\t")'`. Bloquea cualquier cuenta del host, tambien inactiva, con `repo` o `public_repo`. `state` distinto de `success` es `gh-ilegible` y bloquea (sin red gh no da scopes). gh no instalado no bloquea. El JSON no tiene campo de token (medido 2026-12-31, gh 2.95.0).
2. **`TC2_TOKEN_PERSONA`** (`Rol::Persona.variable()`) en el entorno del proceso, `HKCU\Environment`, `HKLM\...\Session Manager\Environment` o un perfil de shell.
3. **`GH_TOKEN` y `GITHUB_TOKEN`** persistentes (registro HKCU/HKLM o perfil). Solo en el proceso no bloquean por nombre: gh los usa y el punto 1 los juzga por scopes.
4. **Administrador de credenciales**: toda entrada de `cmdkey /list` cuyo destino (tras `target=`, independiente del idioma) contiene `github` sin distinguir mayusculas, salvo las que empiezan por `gh:` (llavero de gh, juzgado por el punto 1). `cmdkey` ilegible: `administrador-ilegible`, bloquea.

No bloquea: gh en `success` sin scopes (PAT fine-grained o token de App; configuracion de D7.1), que doctor da como `ok alcance=no-visible`. Las cookies de navegador no se detectan (limite del ADR).

**D4 [R]. Leer sin tocar secretos.**
- Registro: `reg.exe query <clave> /v <nombre>` con stdout y stderr a `Stdio::null()`; solo el codigo de salida (0 presente, 1 ausente, otro o plazo agotado = ilegible, falla cerrado). Por `proceso::grupo_propio` + `esperar_con_plazo`; no `ejecutar_con_limite` (fuerza tuberia y metería el valor en memoria).
- Perfiles: `findstr.exe /M /L /C:TC2_TOKEN_PERSONA /C:GH_TOKEN /C:GITHUB_TOKEN <ficheros existentes>`; `/M` da solo nombres. Lista fija: `~/.bashrc`, `~/.bash_profile`, `~/.profile`, `~/.zshrc`, y `Microsoft.PowerShell_profile.ps1` y `profile.ps1` en `WindowsPowerShell\` y `PowerShell\` bajo la carpeta Documentos real (leida de `Shell Folders`/`Personal`, cubre OneDrive).
- Entorno del proceso: solo `var_os(nombre).is_some()`.
- `reg.exe`, `findstr.exe` y `cmdkey.exe` por ruta absoluta de System32; `gh` del PATH como `GhAuthToken`.

**D5 [A]. Salida.**
- `--confirmar github`: `<op> rechazada motivo=credencial-de-persona-en-maquina credenciales=<lista>`, codigo 3, diagnostico de catalogo `CREDENCIAL_EN_MAQUINA` (es/en) que apunta a D7. Vocabulario cerrado: `gh-escritura`, `gh-ilegible`, `TC2_TOKEN_PERSONA@proceso`, `TC2_TOKEN_PERSONA@hkcu`, `GH_TOKEN@hklm`, `perfil:<fichero>`, `cmdkey:gcm` (destinos `git:`), `cmdkey:otra`, `administrador-ilegible`. Nunca valores.
- doctor: `entorno credenciales-persona aviso motivo=credencial-de-persona-en-maquina credenciales=<lista> cmdkey=<n> arreglo=ver-adr-F11-3-D7`; sin nada, `ok` (mas `alcance=no-visible` cuando toca). Fuera de Windows no hay hallazgo, como `lector_hello`.

**D6 [A]. Lector de `--confirmar` sin duplicar.** En `presencia.rs`, `enum Via { So, Github }` y `sacar_confirmar_con(args, admite: &[Via])`. `sacar_confirmar` queda como envoltorio con `&[Via::So]`; las otras 5 ordenes no cambian (con `github` siguen dando `confirmar-invalido`). `approve` y `finish` usan `&[Via::So, Via::Github]`. Se actualizan `CONFIRMAR_INVALIDO` y los `USO` de approve y finish, y se regenera `docs/referencia*.md`.

**D7 [A]. Orden en `--confirmar github`:** fuera de Windows `confirmacion-no-disponible` sin lanzar nada; host de origin (`presencia::host_de_origin`); detector; `pedir` (en T-A, `confirmacion-no-disponible` con el mensaje nuevo `CONFIRMACION_REMOTA_NO_DISPONIBLE`). El detector va antes de validar argumentos de la tarea.

**D8 [R]. Alcance honesto.** T-A comprueba la configuracion de la maquina para D7; no es una barrera contra un agente malicioso (que no necesita tc2). La garantia es D7 cumplida por Carlos. Se escribe asi en el ADR.

**D9 [A]. Nota TASK-296 en el ADR F11-3 (criterio 2):** que ve el detector y como (D3, D4), perfiles por nombre con `findstr /M`, HKLM, divergencia con cmdkey (Desacuerdo 1); R295-N1 (fine-grained con `Pull requests: write` pasa sin aviso, lo contiene la disciplina al crear el PAT; se descarta sondear escritura); tabla M1-M4; procedimiento para cumplir D7 sin perder `--confirmar so` (`gh auth login --with-token`, `gh auth setup-git`, `cmdkey /delete:` de las entradas de GitHub no `gh:`).

**D10 [A]. `tests/seguridad.rs`:** en `LANZAN_PROCESOS` la entrada de `doctor/hello.rs` pasa a `sistema.rs` con motivo «reg.exe, whoami.exe, findstr.exe y cmdkey.exe de System32, y gh auth status: solo lectura, sin recoger valores del registro ni de los perfiles». Total sigue en 13.

### Medida de Carlos (criterio 2)

El agente no toca el token de Carlos (P5 del ADR); solo lee sin autenticar lo que devuelve la API.
- **M1.** Carlos crea un PAT fine-grained: dueno charliebk, solo TaskCodeTwo, `Contents: Read and write`, `Metadata: Read`, `Pull requests: Read`, caducidad corta.
- **M2.** Carlos hace `gh auth login --with-token` y `gh auth setup-git`. El agente comprueba `gh auth status --json` (success sin scopes) y `tc2 doctor` (`ok alcance=no-visible`, o el aviso con `cmdkey:gcm` si quedan entradas).
- **M3.** Carlos lanza `tc2 approve <tarea> --confirmar so`; se espera `ok`.
- **M4.** Carlos crea dos commits por la API con ese PAT en `tc2/medida-296` (`PUT /contents` y `POST /git/commits` sin firma). El agente lee sin autenticar `committer.login` y `commit.verification`: se espera `web-flow` (excluido por `Usuario::es_persona`) y `verified=false` (excluido por `Firma::cuenta_como_aprobacion`). Carlos borra la rama. Si M4 da charliebk verificado, es bloqueante de D7.1: se para y decide Carlos.

### Ficheros previstos

Nuevos: `crates/tc2/src/credenciales_persona.rs`, `crates/tc2/src/sistema.rs`. Cambian: `doctor/hello.rs`, `doctor/mod.rs` (campo `credenciales: Option<&dyn credenciales_persona::Sondas>` en `Entorno` y hallazgo junto al de hello), `presencia.rs`, `lib.rs` (mod, ramas approve/finish, `lector_credenciales`), `i18n/catalogo/presencia.rs`, `plan.rs`, `terminar.rs`, `docs/referencia.md` y `docs/referencia.en.md` (regenerados), `tests/seguridad.rs`, `tests/doctor.rs`, `aprobar.rs`, `estimacion.rs`, `frescura.rs` (campo nuevo a `None`), `docs/adr/F11-3-confirmacion-remota.md`.

### Orden de construccion

1. `sistema.rs` moviendo lo de hello (tests de hello verdes). 2. `credenciales_persona.rs` puro y T1. 3. Lectores reales (D4). 4. doctor y T3. 5. `sacar_confirmar_con` y ramas de `lib.rs`, T2. 6. Catalogo y referencia. 7. `seguridad.rs`. 8. Nota del ADR. 9. Medida M1-M4 con Carlos. 10. `verificar`.

## Reutilizacion (Regla 4D)

Se reutiliza: `presencia::host_de_origin`; `presencia::sacar_confirmar` (generalizado, queda como envoltorio; solo cambian approve y finish); `presencia::TOKENS_GH` (nombres GH_TOKEN/GITHUB_TOKEN, sin lista paralela); `Rol::Persona.variable()`; `presencia::disponible` y el patron `lector_hello`; `doctor::hello::salida_de` y sus constantes (se mueven a `sistema.rs`); `proceso::grupo_propio` y `esperar_con_plazo`; `doctor::Hallazgo`, `Estado`, `Entorno`; el patron de `presencia::rechazo`.

Se crea: `sistema::existe` (porque `ejecutar_con_limite` fuerza tuberia y meteria el valor en tc2); `credenciales_persona.rs` (no hay detector; `confirmacion_remota` es puro y de la CI; hello es biometria). No se duplica nada de TASK-297.

## Desacuerdos entre roles, y como se resuelven

1. **Entradas de GitHub del administrador de credenciales: aviso o rechazo.** Gana [R]: tambien rechazan (salvo `gh:`), porque D7.3 las nombra y su alcance no se ve; falla cerrado. Divergencia con el texto del ADR anotada en la nota TASK-296. Decision tomada por lo recomendado (Carlos: seguir en automatico con lo recomendado).
2. **gh sin scopes.** Gana [A]: pasa (es la configuracion de D7.1), solo con `state=success`, y visible como `alcance=no-visible`. Se descarta sondear escritura con el token de Carlos (P5).
3. **Perfiles de shell.** Se miran con `findstr /M`: tc2 solo recibe nombres de fichero; lista fija declarada como limite.
4. **Aviso de doctor para todos con gh `repo`.** Gana [A] por ahora; se anota en la TASK-299 que el aviso dependa de `confirmacion.remota: github`.
5. **Detalle de cmdkey en la linea.** Gana [R]: numero (`cmdkey=<n>`) y tipos (`cmdkey:gcm`, `cmdkey:otra`); el ADR remite a `cmdkey /list`.

## Riesgos aceptados y que los contiene

| Riesgo | Gravedad | Contencion |
|---|---|---|
| Agente con credencial que no pasa por tc2, o gh falso en el PATH | Alta | Fuera de alcance (D8); la garantia es D7 |
| PAT fine-grained con `Pull requests: write` (N1) | Alta | Declarado en el ADR; M1 fija permisos; `alcance=no-visible` |
| gh sin red da scopes vacios | Alta | Solo vale `state=success`; si no, `gh-ilegible` bloquea (T1) |
| Cuenta inactiva de gh con `repo` | Media | Se miran todas las cuentas del host (T1) |
| El valor del token entra en tc2 | Alta | reg con stdout descartado, `findstr /M`, `Sondas` sin metodos de valor |
| Etiqueta de cmdkey traducida | Media | Se mira tras `target=`; T1 prueba es y en |
| Falsos positivos | Baja | Falla cerrado; la linea nombra fichero o tipo y el ADR da el arreglo |
| reg, cmdkey o findstr cuelgan | Media | Plazo `ESPERA` (10 s); ilegible bloquea y doctor da `no-comprobado` |
| Coste (~10 procesos) | Baja | 1-2 s, solo Windows y solo esas ordenes |
| M4 sale mal | Alta si pasa | Se para y decide Carlos |
| Vuelta atras | — | No escribe estado; basta revertir el commit |

## Plan de pruebas

**Criterio 1 — doctor avisa y `--confirmar github` rechaza sin crear PR con cada credencial de D7 (3 tests).**
- **T1 `t296_cada_credencial_de_d7_bloquea_y_la_configuracion_de_d7_no`** (unitario, tabla sobre doble `Sondas`; en cada fila `deteccion`, `hallazgo().linea()` y `rechazo()`). Bloquean: gh `repo`, gh `public_repo`, cuenta inactiva con `repo`, gh `timeout`/`error` sin scopes, `TC2_TOKEN_PERSONA` en proceso/HKCU/HKLM/perfil, `GH_TOKEN` en HKCU, `GITHUB_TOKEN` en perfil, cmdkey `git:https://github.com` y `GitHub for Visual Studio - https://...`, cmdkey ilegible. No bloquean: gh success sin scopes (`ok alcance=no-visible`), entrada `gh:github.com:charliebk`, `GH_TOKEN` solo en proceso con gh sin scopes, cmdkey sin GitHub, gh no instalado. Parsers con lo medido (linea de gh y cmdkey en espanol `Destino:` e ingles `Target:`). Ninguna linea contiene el valor `ghp_SECRETO` del doble.
- **T2 `t296_confirmar_github_rechaza_antes_de_pedir`**: con credencial, `approve rechazada motivo=credencial-de-persona-en-maquina credenciales=...`, codigo 3 y contador de `pedir` en 0; limpio, `pedir` una vez (`confirmacion-no-disponible`); `sacar_confirmar_con`: approve y finish admiten github, `liberar --confirmar github` da `uso motivo=confirmar-invalido`, `--confirmar so` igual.
- **T3 `t296_doctor_avisa_de_credenciales_de_persona`** (integracion en `tests/doctor.rs`): con gh `repo` y una entrada GCM, la linea `entorno credenciales-persona aviso motivo=credencial-de-persona-en-maquina credenciales=gh-escritura,cmdkey:gcm cmdkey=1 arreglo=ver-adr-F11-3-D7`; sin lector, sin hallazgo.

Mutantes que deben morir: quitar `public_repo`; quitar o invertir `state == "success"`; mirar solo la cuenta activa; quitar o invertir la excepcion `gh:`; quitar el paso a minusculas; quitar HKCU, HKLM, proceso o perfiles (cada uno); que los ilegibles no bloqueen; que gh sin scopes bloquee; `pedir` antes del detector o siempre; `rechazo` siempre `None`; `sacar_confirmar` admite github en todas; hallazgo `aviso` a `ok` o no anadido.

**Criterio 2 — limite del PAT fine-grained en el ADR y medida de `--confirmar so` con PAT de lectura (0 tests automaticos).** Documental y medida real de Carlos; un test que buscase texto en el ADR seria disfraz. Evidencia: nota TASK-296 con M2, M3 y M4. Lo probable del limite ya lo cubre T1.

Regresion: `tc2 verificar --perfil rapida` (incluye la guarda de literales, `solo_los_modulos_declarados_lanzan_procesos`, referencia sincronizada y tests de hello), clippy y fmt.

## Lo que necesita decision de una persona

1. Aprobar este plan (`tc2 approve`).
2. Desacuerdo 1 (cmdkey bloquea) y 4 (aviso para todos hasta T-C): resueltos con lo recomendado, segun la instruccion vigente de Carlos de seguir en automatico; los puede revertir al aprobar.
3. Medida M1-M4: la hace Carlos. Si al llegar a finish no esta hecha, la medida sale a una tarea propia y se anota como dependencia de la TASK-299, sin bloquear el detector.

## Troceo

Pasa de 60 min (140). Se aprueba entera: la nota del ADR describe exactamente lo que ve el codigo (unos 15 min), y otra tarea costaria otro ciclo de diseno, revision y cierre. Unica salida prevista: la medida M1-M4 a tarea propia si Carlos no ha podido hacerla al llegar a finish.
