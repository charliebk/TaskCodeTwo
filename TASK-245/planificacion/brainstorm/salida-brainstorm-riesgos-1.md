# Brainstorm de riesgos — TASK-245 (ronda 1)

Rol: `brainstorm-riesgos`. Pregunta: ¿por dónde se rompe que un botón del panel
lance `approve`/`finish` con la identidad de la persona?

Fuentes leídas: `tareas/TASK-245/tarea.md`, la petición de esta ronda,
`tareas/TASK-223/planificacion/plan-final.md` (Troceo, Parte b; riesgos
aceptados; decisiones humanas), `docs/adr/F11-1-panel-web.md` (Seguridad, modo
trabajo, Sección TASK-223, adenda TASK-244), `docs/adr/F1-8-...` (matriz, filas
A4 y A5) y el código citado abajo (develop `f797d8cd`). Comprobaciones
ejecutadas en esta máquina (solo lectura, sin cargo): marcadas **[medido]**.

## Hecho previo que condiciona todo (medido)

- **La clave de firma de la persona en esta máquina no tiene frase de paso.**
  `git config --global gpg.format` = `ssh`, `user.signingkey` definida, tipo
  `ssh-ed25519` (no `sk-`). `ssh-keygen -y -P <frase-incorrecta> -f <clave>`
  sale con código 0, igual que con frase vacía: la privada está en claro.
  **[medido]** `ssh-agent` está `Stopped/Disabled` **[medido]**, pero no hace
  falta: cualquier proceso del usuario (el agente incluido) ejecuta hoy
  `git commit-tree -S` y firma como Carlos sin tocar nada.
- Consecuencia: la decisión (a) del ADR F11-1 («la confirmación va en el camino
  de la firma», D4a/D4b de F1-6) **hoy no protege nada en esta máquina**, con
  panel o sin él. La fila A4 de F1-8 sigue abierta de hecho, no solo «no
  verificada». Ningún diseño de la 245 que se apoye en la firma cumple el
  criterio 3 hasta que la clave sea `-sk` o tenga frase sin caché.
- `TC2_TOKEN_PERSONA` no está en el entorno del agente ni en las variables de
  usuario (`HKCU\Environment`) **[medido]**: bien; si estuviera, cualquier
  proceso lanzado por la sesión lo heredaría.
- OpenSSH del sistema: `OpenSSH_for_Windows_9.5p2` en
  `C:\WINDOWS\System32\OpenSSH` **[medido]**. Que firme con claves `-sk` a
  través de `webauthn.dll` (diálogo «Seguridad de Windows») **no está
  verificado**: es la PoC mínima que pide la decisión 1.

## Modos de fallo, ordenados por gravedad

Gravedad con la escala de F1-8: CRÍTICA (salta RR-04 o filtra un secreto sin
vuelta atrás), ALTA, MEDIA.

### CRÍTICA

1. **La confirmación es un booleano en un proceso del mismo usuario (Disfraz).**
   Escenario: el panel llama a `UserConsentVerifier` (o un diálogo propio),
   recibe `Verified` y lanza `tc2 approve TASK-N`. El agente no necesita el
   diálogo: (a) firma directamente con la clave en claro (hecho previo); (b) en
   Windows abre el proceso del panel (mismo usuario e integridad media) y
   parchea el resultado o lanza él el subproceso; (c) sustituye `tc2.exe`, que
   vive en una ruta escribible por el usuario, por uno que se salta la
   comprobación. Ninguna confirmación que solo devuelva «sí» resiste a un
   agente con ejecución de código como la persona; solo resiste la que **libera
   un secreto** que el agente no tiene (toque de la llave FIDO por firma, frase
   no cacheada, o un secreto envuelto por Hello). El ADR F11-1 ya lo dice
   («protege el botón, no la firma»); el riesgo es que la 245 lo implemente
   igual porque el criterio 3 dice «la emite el SO».
2. **`finish` no exige a la persona en el código: el criterio 2 no se cumple
   solo con reutilizar la orden.** `terminar::paso` (`terminar/mod.rs:257`)
   toma `(e.base.quien)()` y lo pasa a `Terminar::nueva`
   (`ciclo/operacion.rs:279`), que solo lo usa para `decidido_por`; no hay
   `exigir_persona` (sí lo hay en `approve`, `plan/mod.rs:312`). La persona solo
   se exige en el adaptador al mergear (`github.rs:1127`, `gitlab.rs:1047`). En
   `modo_revision: local` (el de este repo) `finish` no mergea: comprueba el
   merge que ya hizo la persona (`integrar`, `terminar/mod.rs:366-369`). Así que
   un `finish` lanzado sin terminal **pasa** y escribe `decidido_por: agente`.
   Escenario: el panel lanza `finish` con identidad de agente y la confirmación
   concedida → commit de cierre en la rama de estado. El test del criterio 2
   tiene que fallar contra el código de hoy; la 245 debe añadir el rechazo
   explícito (en el camino del panel o en `finish`), no suponerlo.
3. **Token de la persona en el entorno de un proceso que vive horas.**
   Escenario: Carlos arranca `tc2 panel --trabajo` con `TC2_TOKEN_PERSONA` en
   su terminal. (a) Todos los hilos usan `Git::nuevo()` con el entorno del
   proceso (`servidor.rs:280-282`); (b) `abrir_navegador` lanza `cmd /c start`
   con ese entorno (`navegador.rs:35-39`), y el navegador y todo lo que abra lo
   heredan; (c) en Windows cualquier proceso del usuario lee el bloque de
   entorno de otro (PEB) y en Linux `/proc/<pid>/environ` es legible por el
   mismo uid; (d) `git` recibe el token: `ENTORNO_QUITADO`
   (`git/puerto.rs:269`) solo quita las `GIT_*`, no `TC2_TOKEN_*`, y con
   `hooks` activos en `Commit|Push` (`puerto.rs:639`) un `pre-push` del repo
   (zona Z2, la escribe el agente) lo recibe. Es lo que la ronda de la 223 ya
   rechazó («gana riesgos»); aquí se concreta por dónde se escapa.
4. **`panel.json` falsificado: la persona confirma en un panel del agente.**
   `vivo::confirmado` (`vivo.rs:116-119`) reutiliza el panel si `GET
   /api/v1/salud` devuelve el `id` y el `nonce` que dice el propio fichero. El
   agente escribe `panel.json` apuntando a un servidor suyo que contesta esos
   mismos valores; Carlos lanza `tc2 panel`, se reutiliza «el vivo» y su
   navegador abre la página del agente. Esa página enseña la tarea A y, cuando
   Carlos toca la llave o mete la frase, lo que se firma es la B (o un `approve`
   que el agente lanzó a la vez). Además `confirmado` no mira `modo`: un panel
   de lectura se reutiliza al pedir trabajo y al revés.
5. **Secuestro del toque o de la frase (carrera).** Con clave `-sk`, el toque
   autoriza la primera petición de firma que llegue a la llave, y el aviso del
   SO no dice qué se firma. El agente, viendo el panel esperando (o un
   `ssh-keygen` vivo), lanza su propio `ssh-keygen -Y sign`/`commit-tree -S`;
   Carlos toca una vez y la firma puede ser la del agente. Con frase (D4b) la
   variante es el teclado: la frase se escribe en la consola del panel, y un
   proceso del mismo usuario puede leer esa consola (`AttachConsole`) o la
   memoria de `ssh-keygen`. Riesgo residual de la decisión (a): se mitiga, no se
   cierra (ver «Vuelta atrás»: lo firmado queda en la rama de estado).

### ALTA

6. **El agente pulsa el botón de verdad.** En esta sesión hay herramientas de
   navegador (`claude-in-chrome`, `playwright`) y de UI nativa (`computer-use`,
   `rea` con captura de UI). Con ellas el agente usa la cookie
   `SameSite=Strict` del Chrome de Carlos, pasa `Origin` y `Host` porque es el
   navegador real, y pulsa «Aceptar» en cualquier diálogo que solo pida un clic.
   Defiende solo un gesto que exija biometría, toque físico o un secreto que el
   agente no ve (PIN o frase en un escritorio seguro). Un diálogo «Continuar /
   Cancelar» no.
7. **`Origin` obligatorio como prueba de que no es el agente.** El plan de la
   223 propone el test «POST como curl, sin `Origin`, 403». `curl -H "Origin:
   http://127.0.0.1:<puerto>"` con el token de `panel.json` pasa. El `Origin`
   cierra CSRF desde otra web (para eso sí vale y hay que exigirlo en POST: hoy
   es opcional, `servidor.rs:413`, `is_some_and`), no al agente. Si el test se
   presenta como prueba de RR-04 es un Disfraz (Regla 4D).
8. **La identidad «persona» se decide por `stdin` terminal.** `tty =
   stdin().is_terminal()` (`lib.rs:649`, `:764`); con terminal es `Persona` si
   hay token (`identidad.rs:300`). El subproceso del panel hereda la consola del
   panel: si el panel lo arrancó Carlos, el hijo es `Persona` aunque la petición
   la haya hecho el agente. Y el agente puede abrir una consola real (`start
   cmd /c ...`, en Linux `script`). La terminal es una convención, no una
   frontera: no puede ser la barrera que exige el criterio 2.
9. **Confirmación reutilizada o ligada a otra cosa.** (a) Una confirmación
   cacheada en el panel («vale 5 min») la consume la siguiente petición, sea de
   quien sea. (b) Ligada solo al id: entre la bandeja y el clic se empuja un
   plan v2 y se aprueba lo que no se vio (TOCTOU; el plan de la 223 lo cubre en
   la parte c con `Plan-Blob`, pero la parte b debe dejar la confirmación ya
   atada a `(verbo, id, Plan-Blob o sha del head, nonce de un solo uso)`). (c) El
   id viaja en el cuerpo y se pasa como argumento: un id como `--algo` o
   `TASK-1 TASK-2` cambia la orden si no se valida con un patrón estricto y se
   pasa tras `--`.
10. **Secretos en la salida que vuelve al navegador o al log.** El panel
    devolverá la línea y el stderr del subproceso. `git` y `ssh-keygen` pueden
    incluir la URL del remoto (con credenciales si `origin` las lleva), rutas de
    clave o variables. El ADR F11-1 prohíbe que salgan «tokens, rutas de clave,
    variables de entorno»; el subproceso es una fuente nueva de todo eso. Y el
    token nunca por argumento: la línea de órdenes la lee cualquiera (WMI
    `Win32_Process.CommandLine`; `/proc/<pid>/cmdline` en Linux, legible por
    todos los usuarios).

### MEDIA

11. **Windows Hello sin configurar o sin hardware.** `UserConsentVerifier`
    devuelve `DeviceNotPresent`/`NotConfiguredForUser`/`DisabledByPolicy`. Si la
    implementación cae a «pedir un clic» o a «sin confirmación», se pierde la
    garantía en silencio. Debe fallar cerrado con una línea propia
    (`rechazada motivo=confirmacion-no-disponible`).
12. **macOS/Linux sin la API de Windows.** Si la parte b compila el camino de
    acción en todos los SO con un `Confirmador` que en Unix «no hace nada» o
    pregunta por la terminal, el panel de trabajo existe sin garantía. Ver la
    decisión 3.
13. **Dos acciones a la vez.** Dos pestañas, doble clic o el agente y Carlos a
    la vez: dos `tc2 approve TASK-N` sobre `estado.lock`. El cerrojo existe
    (ADR F1-2), pero el segundo puede salir con un error de cerrojo que el panel
    enseña como fallo de la aprobación, o pedir un segundo toque que Carlos da
    sin saber por qué (y ese toque puede ser el del agente, punto 5).

## Estados intermedios y fallos parciales

- **El panel muere con un `ssh-keygen` esperando el toque o la frase.** El hijo
  queda huérfano con la petición de firma viva. Un toque posterior (de Carlos
  para otra cosa) firma ese `approve` sin panel que lo enseñe. Hay que matar el
  árbol del subproceso al salir (en Windows, un Job Object con
  `KILL_ON_JOB_CLOSE`; en Unix, grupo de procesos) y poner un tope de espera a
  la firma.
- **`approve` firmado y no empujado.** `commit-tree -S` se hace, la
  transacción falla al empujar (red, cerrojo, rechazo del remoto): el commit
  queda en local. Que `approve` repetido converja **no está verificado** (el
  plan de la 223 lo dejó como suposición; `tests/aprobar.rs` sin mirar). Si no
  converge, el reintento desde el panel pide otro toque y deja dos firmas.
- **`finish` con el merge hecho y el estado sin escribir.** En `Ci`, `finish`
  mergea y luego escribe `terminada`; si muere en medio, el merge no tiene vuelta
  atrás y la tarea sigue `en-revision`. Los tests de converger existen
  (`terminar.rs:354`, `:581` según el plan de la 223); el panel debe enseñar
  «mergeada, sin cerrar» y ofrecer repetir, no «falló».
- **El estado del trabajo vive en memoria.** El plan elige id de trabajo con
  estado consultable en memoria. Si el panel se reinicia, Carlos pierde qué se
  hizo; la fuente de verdad es la rama de estado y la bandeja debe releerla
  tras cualquier reinicio, no fiarse del trabajo.
- **Esperas largas.** `finish` espera CI y cola de merge (decenas de minutos);
  una petición HTTP bloqueante choca con `ESPERA_ESCRITURA` del servidor y el
  navegador reintenta: segunda ejecución. Trabajo asíncrono (como decidió la
  223) y un solo trabajo vivo por tarea.

## Compatibilidad hacia atrás

- **`panel.json`**: `Vivo` no tiene `deny_unknown_fields` (`vivo.rs:27`), así
  que añadir campos no rompe a un `tc2` viejo. Pero un `tc2` viejo no mira
  `modo` y reutiliza un panel de trabajo creyéndolo de lectura (y uno nuevo
  hace lo mismo hoy). En trabajo: no reutilizar nunca; siempre panel nuevo.
- **Proyectos 0.16** (este repo y CivilBoots, según el ADR F11-1): solo
  lectura, sin bandeja ni acciones. La 245 no debe montar acciones si
  `proyecto.formato == "0.16"`.
- **Claves de firma existentes**: si la 245 exige clave `-sk` o con frase para
  arrancar el modo trabajo, la clave actual de Carlos (`ssh-ed25519` sin frase,
  medido) lo deja sin modo trabajo hasta rotarla. Rotar la clave cambia la
  lista de firmantes que verifica las aprobaciones (F1-6): las aprobaciones
  viejas firmadas con la clave vieja tienen que seguir verificando (clave vieja
  en la lista con fecha de baja, no borrada).
- **Contrato JSON v1**: lo que añada la 245 (`bandeja[]` con hash) es aditivo;
  el test `contrato_v1_solo_crece_de_forma_aditiva` lo vigila.

## Vuelta atrás

- **No hay vuelta atrás de lo que importa**: un `approve` firmado y empujado a
  la rama de estado no se borra (F1-8, A4: «la rama no admite borrado»); un
  merge en `develop` tampoco. Lo único reversible es el panel: quitar el modo
  trabajo deja el de lectura intacto si las acciones van en módulos aparte
  (`panel/confirmacion.rs`, `panel/accion.rs`) y una orden distinta.
- **Qué hacer si se firmó algo no querido**: un `approve` falso se neutraliza
  con un plan nuevo (v2) que invalida el `Plan-Blob` aprobado y con revocar la
  clave (rotación, decisión 8 de F1-8). Debe quedar escrito en la adenda como
  procedimiento, porque es el único remedio.
- **Detección**: cada `approve` y `finish` lanzado desde el panel debería
  dejar en su transición o anotación que vino del panel (y el nonce de la
  confirmación). Sin eso, un `approve` del agente con la clave en claro es
  indistinguible de uno de Carlos.
- **Interruptor**: el modo trabajo debe poder apagarse sin desinstalar (no
  arrancarlo es suficiente si es una orden aparte; no debe quedar activo por
  configuración del repo, que escribe el agente).

## El riesgo que más me preocupa

**Implementar la confirmación del SO como un «sí» delante del subproceso
mientras la clave de firma de Carlos sigue en claro.** Los tres criterios
pasarían en verde (un `Confirmador` de prueba que niega no deja commit, un
agente sin terminal se rechaza, hay un diálogo del SO) y el resultado sería una
garantía que no existe: hoy el agente firma `approve` como Carlos sin panel, sin
diálogo y sin terminal. Es el Disfraz que el ADR F11-1 ya advirtió, con la
agravante medida de que ni siquiera la decisión (a) está en vigor en esta
máquina.

## Las tres decisiones de Carlos, vistas desde el riesgo

### 1. Windows Hello u otro

| Opción | Qué resiste | Qué no | Riesgo |
|---|---|---|---|
| `UserConsentVerifier` (crate `windows`) como booleano delante del subproceso | un clic de `computer-use` (pide PIN o biometría) | parchear el proceso del panel, sustituir `tc2.exe`, firmar sin el panel con la clave en claro | **CRÍTICO** (Disfraz). Dependencia nueva para una garantía falsa |
| Hello que **libera un secreto** (clave NGC/Passport con UI forzada que envuelve el token o firma) | lo anterior, porque sin gesto no hay secreto | carrera del gesto (punto 5); el agente puede pedirlo a la vez | MEDIO. Dependencia nueva y PoC no hecha; no cubre la clave de firma de git |
| **Clave de firma `ed25519-sk`/`ecdsa-sk` (D4a)**: el toque lo pide `ssh-keygen` por `webauthn.dll` y el aviso lo pinta Windows | todo lo que no sea físico: el agente no puede firmar sin el toque, ni con el panel ni sin él | carrera del toque (punto 5); no dice qué se firma | BAJO-MEDIO. Sin dependencia en `tc2`; necesita la llave y la PoC de OpenSSH 9.5 con `-sk` |
| Frase sin caché (D4b) | firma sin la persona | lectura de consola/memoria de un proceso del mismo usuario | MEDIO |
| Diálogo propio, consola nueva o tty | nada frente al agente | todo | CRÍTICO |

**Recomiendo**: ninguna dependencia nueva en la 245. La confirmación es el
toque de la clave `-sk` (D4a), que el SO pinta en Windows; el panel **se niega
a arrancar en modo trabajo** si la clave de firma no está protegida (la misma
comprobación que hice: `ssh-keygen -y -P <aleatoria>` abre la clave → `rechazada
motivo=clave-sin-proteger`). Si no hay llave física, D4b como mínimo. Hello
solo si se ata a un secreto, en otra tarea y con PoC.

### 2. De dónde salen el token y la clave del subproceso

| Opción | Exposición | Riesgo |
|---|---|---|
| Heredados del entorno del panel | horas, a todo hijo (git, hooks, navegador), legible por PEB o `/proc` | CRÍTICO (punto 3) |
| Por argumento | línea de órdenes visible por cualquiera | CRÍTICO |
| Pegados por la persona en cada acción | portapapeles legible por el agente; impracticable | ALTO |
| Leídos por el **subproceso** del almacén del SO justo antes de usarlos (Credential Manager / Keychain / libsecret) | segundos, solo en ese hijo; pero en Windows y libsecret cualquier proceso del usuario los lee sin aviso (= A5, ya abierto) | MEDIO, y honesto si se dice que el token no es la puerta |
| Clave: la de `git config` de la persona, protegida (`-sk` o frase) | el secreto no sale nunca del hardware o del fichero cifrado | BAJO |

**Recomiendo**: clave de `git config` como hoy, pero exigida protegida (decisión
1); token leído por el subproceso del almacén del SO justo antes de usarlo,
nunca en el entorno del panel ni en argumentos, y quitado del entorno de los
hijos de git (`ENTORNO_QUITADO` hoy no quita `TC2_TOKEN_*`). La adenda debe
decir en claro que **el token no es la confirmación** (A5 sigue abierto): la
confirmación es la firma. Para `finish`, que no firma, el panel solo cierra en
`modo_revision: local` tras el merge que la persona hizo en la plataforma, y
rechaza explícitamente la identidad de agente (punto 2); en `Ci`, donde el merge
lo hace `tc2` con el token, el botón de `finish` queda fuera de la 245 mientras
A5 siga abierto.

### 3. macOS y Linux

| Opción | Riesgo |
|---|---|
| Modo trabajo con un `Confirmador` vacío o por terminal | CRÍTICO (punto 12) |
| Modo trabajo con clave `-sk` (el toque lo pide `ssh-keygen`/libfido2, no el SO; en macOS el `ssh` del sistema puede no traer FIDO, **no verificado**) | MEDIO, y no cumple «la emite el SO» al pie de la letra |
| **Solo lectura** fuera de Windows, con `rechazada motivo=confirmacion-no-disponible` al pedir trabajo | BAJO; pierde función, no garantía |

**Recomiendo**: solo lectura en macOS y Linux en la 245, con fallo cerrado y
el motivo en la línea; el equivalente (Touch ID con LocalAuthentication,
polkit, `-sk` con libfido2) en una tarea aparte con su PoC en esa máquina.
