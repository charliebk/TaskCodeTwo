# Brainstorm de arquitectura — TASK-245 (F11-9b), ronda 1

Rol: `brainstorm-arquitectura`. Base: develop `f797d8cd`. Solo lectura; sin cargo.

## Hechos medidos antes de proponer (evidencia)

Leído en el código y comprobado en la máquina de Carlos (PowerShell, solo lectura):

1. **La persona hoy depende de tener terminal, no de una prueba criptográfica.**
   `credenciales::de_entorno_con` descarta `TC2_TOKEN_PERSONA` si `stdin` no es
   terminal (`crates/tc2/src/plataforma/credenciales.rs:201`), y
   `identidad::quien_ejecuta` devuelve `Quien::Persona` solo con `tty`
   (`crates/tc2/src/identidad.rs:300-307`); sin `tty`, `Quien::Agente`
   (`:308-332`). `exigir_persona` (`identidad.rs:706`) rechaza al agente. El
   `tty` sale de `std::io::stdin().is_terminal()` (`crates/tc2/src/lib.rs:649`, `:764`).
2. **Un subproceso del panel hereda `stdin` por defecto** (`std::process::Command`).
   Si `tc2 panel` se arrancó desde una consola, un `tc2 approve` hijo con `stdin`
   heredado vería terminal; si lo arrancó el agente o con `Stdio::null()` (como
   hace `panel/navegador.rs:22`), no. Es decir: hoy la identidad del hijo
   dependería de **quién arrancó el panel**, no de quién pulsó el botón.
3. **La clave de firma de Carlos no tiene frase de paso.** `git config`:
   `gpg.format=ssh`, `user.signingkey=C:\Users\nullcad2025\.ssh\id_ed25519.pub`;
   `ssh-keygen -y -P "" -f id_ed25519` sale con 0. `ssh-agent` está
   `Stopped/Disabled`. Consecuencia: **ni D4a (FIDO) ni D4b (frase sin caché) de
   F1-6 se cumplen hoy** (`docs/adr/F1-6-identidades-agente-revisor-persona.md:55-56`);
   cualquier proceso del usuario, el agente incluido, puede ejecutar
   `git commit-tree -S` y firmar como Carlos.
4. **El token de persona sale de `gh auth token`**, que cualquier proceso del
   mismo usuario puede invocar: es el activo `A5` abierto de F1-8
   (`docs/adr/F1-8-seguridad-modelo-de-amenazas.md:74`, y `:1182-1197`, que
   nombra al vigilante como «excepción temporal conocida»).
5. **`finish` no firma**: el único `Sello::Firmado` está en `plan/aprobar.rs`
   (`:171`, `:379`); `finish` hace merge con el token. La decisión (a) del ADR
   F11-1 («la confirmación va en el camino de la firma y del merge»,
   `docs/adr/F11-1-panel-web.md:222-227`) solo tiene camino de firma en `approve`.
6. **Dependencias**: `crates/tc2/Cargo.toml` no tiene `windows` ni `windows-sys`
   directos; `Cargo.lock` ya trae `windows-sys` 0.52 y 0.61 transitivos (sin
   WinRT). El OpenSSH del sistema es `OpenSSH_for_Windows_9.5p2` y es el
   `ssh-keygen` del `PATH` (`C:\WINDOWS\System32\OpenSSH\ssh-keygen.exe`);
   `webauthn.dll` existe.
7. **API real de Windows Hello en Rust** (docs de `windows-rs`, Context7):
   `Windows::Security::Credentials::UI::UserConsentVerifier::RequestVerificationAsync(&HSTRING)`
   → `IAsyncOperation<UserConsentVerificationResult>`, y para colgar el diálogo
   de una ventana `Win32::System::WinRT::IUserConsentVerifierInterop::RequestVerificationForWindowAsync(hwnd, &HSTRING)`.

Lectura honesta: con 3 y 4, **cualquier confirmación que ponga el panel protege
el botón, no la firma ni el merge** (lo que ya dice F11-1:212-221). El agente
puede saltarse el panel. Lo que esta tarea puede conseguir de verdad es: (i)
que el camino del panel no escriba nada sin un gesto del SO que el agente no
sabe producir, y (ii) cerrar el camino de la firma de `approve` con Hello en la
propia clave. El merge de `finish` sigue expuesto a `A5` mientras `gh` guarde
el token en el llavero del usuario.

## Enfoque propuesto, con rutas y nombres concretos

La confirmación **no va en el servidor del panel, va en la operación**: el panel
lanza `tc2 approve|finish TASK-NNN --presencia so` como subproceso con
`Stdio::null()` en `stdin` y **sin ningún secreto en el entorno**; es el hijo
quien pide la confirmación al SO, y solo si se concede obtiene el token y
firma. Así el panel no guarda ni hereda identidad (lo que ganó riesgos en la
TASK-223) y da igual quién arrancó el panel.

Piezas (orden de construcción):

1. `crates/tc2/src/presencia.rs` (nuevo, fuera de `panel/`, porque lo usan
   `approve` y `finish`): trait `Confirmador { fn pedir(&self, texto: &str) -> Veredicto }`
   con `Veredicto::{Concedida, Denegada, NoDisponible}`; implementación
   `#[cfg(windows)] Hello` sobre `UserConsentVerifier`; `NoDisponible` en el
   resto de SO (falla cerrado); doble de prueba inyectable igual que
   `credenciales::de_entorno_con` (sin variable de entorno de escape, por
   F1-8:1151 «una variable de escape sería otra vía para el agente»).
2. `identidad::Entorno.tty: bool` pasa a `presencia: Presencia` con
   `Presencia::{Terminal, ConfirmadaSo, Ninguna}`; `quien_ejecuta` (`identidad.rs:292`)
   y `de_entorno_con` (`credenciales.rs:196`) aceptan `ConfirmadaSo` donde hoy
   aceptan `tty`. `Ninguna` sigue siendo el agente. Es una adenda a F1-6 D5
   («token de persona solo con terminal»).
3. `plan::aprobar_en` y la función pública de `finish` reciben `--presencia so`:
   construyen el texto del aviso **desde la rama de estado** (id, título,
   `Plan-Blob` corto; regla 4 de la sección TASK-223 de F11-1:292-294), llaman
   a `Confirmador::pedir` antes de resolver identidad; con `Denegada` o
   `NoDisponible`, `rechazada motivo=presencia` sin `fetch` ni transacción
   (criterio 1). Con `Concedida`, el token se obtiene en el propio hijo
   (decisión 2) y el resto del camino es el actual (`exigir_persona` sigue
   rechazando `Quien::Agente`: criterio 2 sin código nuevo).
4. `crates/tc2/src/panel/accion.rs` (nuevo): construye la orden del hijo
   (`std::env::current_exe()`, no `tc2` del `PATH`), `stdin` nulo, entorno
   limpio de `TC2_TOKEN_*`, recoge la línea de contrato y la devuelve. Sin
   POST todavía: eso es la parte c (TASK-246).
5. Adenda «TASK-245» al ADR `docs/adr/F11-1-panel-web.md` (criterio 3) y adenda
   corta a F1-6 (D5 ampliada) y a F1-8 (A5: qué cierra y qué no).

## Que se extiende y que se crea

- **Se extiende**: `identidad.rs` (`Entorno`, `quien_ejecuta`, `resolver`),
  `plataforma/credenciales.rs` (`de_entorno_con` con `Presencia`),
  `plan/aprobar.rs` y la entrada de `finish` (flag `--presencia`),
  `lib.rs:638-649` y `:759-764` (donde hoy se calcula `tty`),
  `i18n/catalogo/identidad.rs` (mensajes de presencia), ADR F11-1, F1-6, F1-8.
- **Se crea**: `presencia.rs` (trait + Hello + no disponible),
  `panel/accion.rs` (ejecutor de una tarea). En `panel/` no se crea
  `confirmacion.rs` como decía el plan de la 223: la confirmación sale del panel
  porque vive en la operación (motivo: F11-1:212-221).
- **Se reutiliza sin tocar**: `exigir_persona`/`sin_persona` (`identidad.rs:689-709`),
  `Sello::Firmado` y `construir_commit_sellado` (`git/estado.rs:633-715`),
  `auto::puerta_de` de la TASK-244 para saber si la tarea está en `approve` o `merge-pr`.

## Limites que cruza

- **Contrato de identidad (F1-6 D5)**: «persona solo con terminal» pasa a
  «persona con terminal o con presencia confirmada por el SO». Es el límite más
  sensible; requiere adenda.
- **Línea de contrato de `approve`/`finish`**: nuevo flag `--presencia so` y
  nuevo motivo `rechazada motivo=presencia` (aditivo).
- **Dependencia nueva** (decisión 1) solo bajo `[target.'cfg(windows)'.dependencies]`.
- **Fuera del repo**: configuración de firma de la persona (`gpg.ssh.program`,
  tipo de clave) si se elige la alternativa 1C/2C; no la toca tc2.
- **No cruza todavía** el servidor HTTP (`servidor.rs::responder` sigue con 405
  en `:419`): el POST es la parte c.

## Decisión 1 — Confirmación personal en Windows que el agente no pueda imitar

| | Alternativa | Coste | Riesgo | Cómo se prueba |
|---|---|---|---|---|
| **1A** | Crate `windows` (Microsoft, MIT/Apache), features `Security_Credentials_UI`, `Foundation` y `Win32_System_WinRT` (para `IUserConsentVerifierInterop` con el `HWND` de la consola o `GetForegroundWindow`). `UserConsentVerifier::RequestVerificationAsync(mensaje).get()` síncrono, encaja en un tc2 sin runtime. | Una dependencia directa nueva solo en Windows (más `windows-core`, `-result`, `-strings`, macros); compilación algo más larga (no medido). Gratis. | El diálogo puede salir detrás de otra ventana si no se pasa `HWND`; si Hello no está configurado devuelve `DeviceNotPresent`/`NotConfiguredForUser` → falla cerrado. | Unitarios con el doble del trait; la llamada real solo a mano (PIN/huella de Carlos): un test `#[ignore]` documentado. |
| **1B** | Sin crate nuevo: lanzar `%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe` con un script que llama a la misma API WinRT y espera con `AsTask` por reflexión; tc2 lee el resultado por la tubería. | Cero dependencias. ~1 s de arranque de PowerShell. | Frágil (reflexión WinRT en PS 5.1, política de ejecución, AMSI); **un PowerShell lanzado por un binario con script en línea es un disparador típico del antivirus** (ya hubo bloqueos de `tc2.exe`); la respuesta viaja por texto. | Igual que 1A más un test del parseo de la salida. |
| **1C** | Hello **en la firma**, no en tc2: clave `ecdsa-sk` creada con `ssh-keygen -t ecdsa-sk` del OpenSSH 9.5 del sistema usando Windows Hello como autenticador FIDO (webauthn.dll), `gpg.ssh.program` fijado a `C:/Windows/System32/OpenSSH/ssh-keygen.exe`. Cada `commit-tree -S` pide Hello. Es exactamente la decisión (a) de F11-1 y D4a de F1-6, sin llave física. | Cero código y cero dinero; Carlos registra la clave nueva como signing key en GitHub y en `allowed_signers`. | **Solo cubre `approve`** (`finish` no firma, hecho 5). No verificado: que Hello acepte `ecdsa-sk` sin llave externa, que el diálogo salga cuando firma un proceso sin consola y que GitHub marque «Verified» las firmas `sk-ecdsa`. | PoC manual de 15 min: crear la clave, `git commit-tree -S` desde un proceso con `stdin` nulo, `git verify-commit`. |

**Recomendación: 1A + 1C juntas.** 1A da la confirmación del SO en las dos
operaciones (criterio 3) en proceso, tipada y sin el riesgo de antivirus de 1B;
1C cierra de verdad el camino de la firma de `approve`, que hoy está abierto
porque la clave no tiene frase (hecho 3) y que ningún botón puede cerrar. 1B
solo si Carlos veta la dependencia. CredUI (`CredUIPromptForWindowsCredentialsW`
de `windows-sys`) lo descarto: con PIN de Hello el búfer no se valida con
`LogonUser` y obligaría a tc2 a manejar la contraseña.

Por qué el agente no lo imita: el diálogo lo pinta el broker de credenciales
del SO y exige PIN o biometría que el agente no conoce. Lo que **no** impide: que
el agente se salte el panel y use la clave sin frase o el token de `gh` (de ahí
1C y la decisión 2), ni un `tc2` compilado por él sin la llamada (vía 1 de
F1-8:1185, residuo declarado).

## Decisión 2 — Fuente del token de persona y de la clave de firma del subproceso

La clave no se transporta: el hijo usa `user.signingkey` de la configuración git
de Carlos (`commit-tree -S`, F1-6 adenda F4-2). Lo que hay que decidir es el
token y cómo el hijo prueba presencia sin terminal.

| | Alternativa | Coste | Riesgo | Cómo se prueba |
|---|---|---|---|---|
| **2A** | El hijo, **después** de `Concedida`, ejecuta `gh auth token` (ruta resuelta, salida capturada, nunca a disco ni a log) y construye `Credenciales` con ese token y `Presencia::ConfirmadaSo`. El panel nunca ve el token. | Pequeño: una fuente nueva en `credenciales.rs` («orden que da el token», solo con presencia). Gratis. | No cierra A5: el agente también puede ejecutar `gh auth token` y mergear fuera de tc2. Depende de que `gh` esté instalado y autenticado (hoy lo está: `gh 2.95.0`). | Doble del trait + `de_entorno_con` con un lector inyectado; test de que sin `Concedida` no se invoca `gh`. |
| **2B** | Token propio de tc2 cifrado en reposo con una clave derivada de una firma de `KeyCredentialManager` (Windows Hello, clave en TPM; la firma RSA es determinista, patrón conocido de desbloqueo con Hello). Carlos hace `gh auth logout` para que `gh` deje de guardar el token en el llavero. | Más código y la misma crate `windows` (feature `Security_Credentials`). Gratis. Cambia el hábito de Carlos (sin `gh` autenticado de forma permanente). | Es la única que **cierra A5** en la misma sesión de usuario: sin Hello no hay token. Riesgo de bloquearse si se reinstala Windows o cambia el TPM (hay que volver a guardar el token). Más superficie criptográfica propia. | Unitarios del cifrado con clave de prueba; desbloqueo real a mano. |
| **2C** | Mantener el vigilante: el hijo se lanza en una consola nueva (`CREATE_NEW_CONSOLE`) con `TC2_TOKEN_PERSONA` puesto por Carlos al abrirla, o el panel encola y el vigilante ejecuta. Sin tocar `identidad`. | Mínimo. | Es lo que Carlos quiere quitar; el `tty` de una consola nueva lo puede fabricar el agente igual (`start cmd`), así que la «presencia» seguiría sin probar nada. | Lo que ya hay. |

**Recomendación: 2A ahora, 2B como tarea siguiente si Carlos acepta dejar `gh`
sin token guardado.** 2A da exactamente «identidad resuelta por acción, nada
heredado ni cacheado» (lo que ganó riesgos en la 223) con coste bajo, y el
token solo existe en el hijo tras el gesto del SO. Hay que escribir en la
adenda que **2A no cierra A5** para el merge de `finish`; lo honesto es no
venderlo como cierre. 2C se descarta: el `tty` no es prueba de persona.

## Decisión 3 — macOS y Linux

| | Alternativa | Coste | Riesgo | Cómo se prueba |
|---|---|---|---|---|
| **3A** | Modo trabajo **no disponible**: `Confirmador` devuelve `NoDisponible`, `--presencia so` rechaza (`motivo=presencia`, `so=no-soportado`), el panel no pinta botones (el contrato ya lleva `modo`). Siguen valiendo `approve`/`finish` desde terminal. | Cero. | Ninguno de seguridad (falla cerrado). Limitación de producto para quien no use Windows (hoy nadie). | Un test unitario de `NoDisponible` que corre en la CI de Linux. |
| **3B** | Equivalentes nativos: macOS `LAContext.evaluatePolicy(.deviceOwnerAuthentication)` con `objc2-local-authentication`; Linux polkit (`pkcheck` con una acción `auth_self` que hay que instalar como root) o `fprintd-verify`. | Dos dependencias más y un fichero de política en Linux; sin máquina para probarlo. | Sin verificar en ninguna máquina del proyecto; polkit varía por distribución. | Solo a mano en cada SO; no hay quien lo haga hoy. |
| **3C** | Solo la vía de la firma (1C) en todos los SO: clave `ed25519-sk`/`ecdsa-sk` o frase con `SSH_ASKPASS` gráfico. | Cero código. | Solo `approve`; `finish` quedaría sin confirmación → no cumple el criterio 1 para `finish`. | PoC manual. |

**Recomendación: 3A.** Carlos solo usa Windows 11, no hay máquina con la que
verificar 3B y prometerlo sin probar sería Disfraz. El trait deja el hueco para
3B el día que haya una persona en esos SO.

## La decisión de diseño que más me preocupa

**Cambiar la presencia de «terminal» a «terminal o confirmación del SO» en
`identidad`.** Es un contrato de F1-6 (D5) del que cuelgan `approve`, `finish`,
`confiar`, `dependencias`, `identidad` y `espejo`; si `Presencia::ConfirmadaSo`
se acepta en un sitio que no pidió el gesto en ese mismo proceso (por ejemplo,
una bandera que se propaga por entorno a un nieto, o un `Concedida` reutilizado
para una segunda operación), se abre una vía nueva para el agente peor que la
de hoy. El diseño tiene que garantizar que `ConfirmadaSo` solo nace dentro del
proceso que llamó a `Confirmador::pedir` para **esa** operación y **esa** tarea,
y que ninguna orden la lee del entorno. Si eso no se puede garantizar de forma
estructural, la alternativa segura es dejar `tty` como está y añadir la
confirmación como requisito adicional solo en `approve`/`finish`, a costa de
que el panel tenga que abrir una consola visible por acción.
