# Instalar `tc2` con una línea

Lo construyó TASK-026 (F2-11). Aplica lo decidido en
[ADR F1-14](../adr/F1-14-distribucion-e-instalacion.md) (D4a y punto 6). Cómo
se publican y verifican las releases: [releases.md](releases.md).

## Las dos líneas

Windows (PowerShell 5.1 o 7, sin permisos de administrador):

```powershell
irm https://github.com/charliebk/TaskCodeTwo/releases/latest/download/install.ps1 | iex
```

macOS y Linux (cualquier `sh`, con `curl` o `wget`):

```bash
curl -fsSL https://github.com/charliebk/TaskCodeTwo/releases/latest/download/install.sh | sh
```

`latest` es la última release **estable**: mientras no haya ninguna (antes de
la 2.0.0), el instalador lo dice y pide fijar la versión. Una versión concreta,
o una prerelease, se instala con el instalador de esa release y `TC2_VERSION`:

```powershell
$env:TC2_VERSION = '0.0.0-prueba.1'; irm https://github.com/charliebk/TaskCodeTwo/releases/download/v0.0.0-prueba.1/install.ps1 | iex
```

```bash
curl -fsSL https://github.com/charliebk/TaskCodeTwo/releases/download/v0.0.0-prueba.1/install.sh | TC2_VERSION=0.0.0-prueba.1 sh
```

## Qué hace

1. Detecta el sistema y la arquitectura: uno de los 6 alias de P12. En macOS
   bajo Rosetta, y en una PowerShell x64 emulada en Windows ARM64, elige el
   binario nativo arm64.
2. Baja `SHA256SUMS` y el binario `tc2-<version>-<alias>[.exe]` de la release.
3. Exige que `SHA256SUMS` tenga exactamente una línea para ese fichero y que el
   sha256 case. Si no casa, sale con error y no instala nada.
4. Si hay `gh` con sesión, comprueba también la attestation de procedencia
   (`gh attestation verify --signer-workflow .../release.yml`). Sin `gh`, lo
   avisa en una línea y sigue: el hash solo prueba que el fichero llegó entero;
   que lo construyó este repositorio lo prueba la attestation.
5. Comprueba que el binario arranca (`tc2 --version`) antes de dejarlo en su
   sitio: nunca queda en el destino un binario sin comprobar.
6. Lo deja en el PATH:
   - **Windows**: `%LOCALAPPDATA%\taskcodetwo\bin\tc2.exe` y ese directorio al
     final del PATH del usuario (registro, sin tocar las `%VARIABLES%` que ya
     tenga), además de en la sesión actual.
   - **macOS y Linux**: `~/.local/bin/tc2`. Si ese directorio no está en el
     PATH, añade este bloque a `~/.profile` y, según `$SHELL`, a `~/.zshrc` o
     a `~/.bashrc` (y a `~/.bash_profile` si existe):

     ```sh
     # >>> tc2 (TaskCodeTwo) >>>
     case ":$PATH:" in *":/home/ana/.local/bin:"*) ;; *) export PATH="/home/ana/.local/bin:$PATH" ;; esac
     # <<< tc2 (TaskCodeTwo) <<<
     ```

     Instalar otra vez no repite el bloque, y reinstalar en otro directorio lo
     sustituye por uno con el directorio nuevo. `tc2 desinstalar` (F2-14) lo
     quita por sus marcas. Con fish, el instalador dice qué ejecutar. Como el
     directorio se escribe en el perfil, se rechaza si lleva comillas, `$`,
     `` ` ``, `\`, `:` o un salto de línea.

   En Windows, reinstalar en otro directorio añade el nuevo al final del PATH
   del usuario, pero no quita el anterior: si el `tc2.exe` viejo sigue ahí,
   gana él. `tc2 desinstalar --maquina` (abajo) quita la del directorio por defecto
   y, con `TC2_INSTALL_DIR` apuntando a otro, también la de ese y su binario.
   Un directorio con `;` (el separador del PATH) se rechaza.

Volver a ejecutar la línea reinstala (o cambia de versión con `TC2_VERSION`).
Para actualizar sin reinstalar está `tc2 actualizar --cli` (abajo). No toca
`taskctl` ni nada de TaskCode 0.16.

## Actualizar y comprobar la versión

Lo construyó TASK-027 (F2-12; ADR F1-14, puntos 4 y 5).

```bash
tc2 actualizar --cli --comprobar   # ¿hay una versión nueva? No toca nada
tc2 actualizar --cli               # sustituye el tc2 instalado por la última estable
tc2 actualizar --cli --version 2.1.0-rc.1   # una versión concreta (también hacia atrás)
```

- **De dónde sale la versión disponible**: del `SHA256SUMS` de la última
  release estable (`releases/latest/download/SHA256SUMS`), o de la de
  `--version`. Una sola petición, la misma fuente que los instaladores.
- **`--comprobar`** escribe `actualizar ok actual=X disponible=Y` si hay una
  más nueva y `actualizar sin-cambios actual=X disponible=Y` si no; código 0
  en los dos casos. Con `--version` de una anterior a la instalada añade
  `cambio=anterior`, para que no se lea como una versión nueva. Es el aviso
  de versión nueva y es una orden explícita: nunca se consulta la red por sí
  solo. La llamará `doctor` cuando exista (F3-8) y, si se quiere, un hook de
  inicio de sesión.
- **Cómo sustituye**: baja el binario junto al actual
  (`.tc2-<versión>-<pid>.descarga`), calcula su sha256 (lo calcula el `tc2`
  viejo, nunca el binario nuevo sobre sí mismo) y lo compara con
  `SHA256SUMS`; si hay `gh` con sesión, comprueba la attestation de
  procedencia (abajo); le pide `version --json` (como mucho 30 s) y comprueba
  versión, sistema y hash; y solo entonces lo pone en su sitio. En Windows lo hace por renombrados
  (el actual pasa a `tc2.exe.old`, el nuevo a `tc2.exe`) con vuelta atrás si
  el segundo falla; el `tc2.exe.old` lo borra la siguiente ejecución de `tc2`.
  Sale `actualizar ok anterior=X version=Y sha256=... attestation=...`.
  Si la descarga del binario se corta a mitad, se repite una vez; los demás
  fallos de red no se reintentan.
- **Si algo falla, no se cambia nada** y no quedan ficheros a medias:
  - sin red: `actualizar sinred url=...` (código 4);
  - el sha256 no casa: `rechazada motivo=sha256-no-casa` (3);
  - sin permiso de escritura en la carpeta del binario: `rechazada
    motivo=sin-permiso ruta=...` (3), antes de bajar nada;
  - otro fallo al escribir la descarga (disco lleno): `error
    motivo=escritura ruta=...` (1);
  - `gh` rechaza la attestation: `rechazada motivo=attestation-no-valida` (3);
  - el binario nuevo no arranca o no dice lo esperado: `rechazada
    motivo=binario-no-arranca` (3);
  - no se pudo renombrar (otro `tc2` abierto, un antivirus):
    `error motivo=no-se-sustituye` (1), con el binario anterior en su sitio.
- **Lo que no actualiza**: el `tc2` de la caché del plugin
  (`.../taskcodetwo/cli/<versión>/`), que gestiona el plugin con su
  `cli.lock` (`rechazada motivo=gestionado-por-plugin`: se actualiza el
  plugin), ni uno instalado con un gestor de paquetes (npm, Homebrew, winget,
  Scoop, cargo: `rechazada motivo=gestionado-por-gestor`).
- Sin `--cli`, `tc2 actualizar` da `uso`: actualizar un proyecto es de F9-2.
- `TC2_BASE_URL` vale igual que en los instaladores (solo ensayos): la carpeta
  con los ficheros de una release; aquí, https o http a `127.0.0.1`.
- **Attestation**, como en los instaladores: el hash solo prueba que el
  fichero llegó entero. Si hay `gh` con sesión, `tc2 actualizar --cli` ejecuta
  `gh attestation verify <descarga> --repo charliebk/TaskCodeTwo
  --signer-workflow charliebk/TaskCodeTwo/.github/workflows/release.yml`
  antes de ejecutar nada del binario nuevo, y si no la da por buena no
  cambia nada. La línea dice cómo fue: `attestation=comprobada`,
  `attestation=sin-gh` (no hay `gh` o no tiene sesión: solo el sha256, como
  el instalador) o `attestation=ensayo` (con `TC2_BASE_URL`, cuyos binarios
  no tienen attestation). `TC2_GH` fija el `gh` que se usa; en un ensayo, solo
  se comprueba si `TC2_GH` está definida. Sin `gh` ni Authenticode (D4a),
  comprometer la release compromete binario y `SHA256SUMS` a la vez (ver
  [releases.md](releases.md)).

## Desinstalar

Lo construyó TASK-078 (F2-14, RR-16). Orden recomendado: `--proyecto` en
cada repo, luego `--maquina` y, al final, el plugin con la orden que imprime.

```bash
tc2 desinstalar --proyecto --simular   # el plan, sin tocar nada
tc2 desinstalar --proyecto             # worktrees, .git/taskcodetwo/, exclude
tc2 desinstalar --proyecto --config --borrar-tareas taskcodetwo/tareas
tc2 desinstalar --maquina --simular
tc2 desinstalar --maquina
tc2 desinstalar --taskcode --proyecto --desde <sha> --simular   # lo de TaskCode
```

- **Salida**: una línea por acción, `accion ruta=... clase=... dueno=...
  decision=borra|conserva|persona|pendiente [motivo=...] [orden=...]`, y al
  final `desinstalar <resultado> ambito=... borra=N conserva=N persona=N
  pendiente=N`. Con `--simular` la última lleva `simular=si` y no se toca
  nada. Una segunda ejecución da `sin-cambios`. Las órdenes que tiene que
  ejecutar la persona salen también, legibles, por stderr.
- **Qué quita `--maquina`** (solo lo que reconoce por su ruta, sus marcas o
  su `command` exactos): el binario de `TC2_INSTALL_DIR` y del directorio por
  defecto (si es este `tc2`, está en la carpeta propia de Windows o responde
  a `tc2 version --json`; otro `tc2` queda `dueno=ajeno`, con
  `motivo=no-arranca` si no se puede ejecutar y `motivo=no-es-tc2` en
  los demás casos: arranca y no responde como `tc2`, no contesta en 10 s o
  es un enlace simbólico, que no se ejecuta), su `tc2.exe.old` y los
  temporales `.tc2-*.descarga` y
  `.tc2.nuevo.*`; el bloque entre marcas de `~/.profile`, `~/.bashrc`,
  `~/.zshrc` y `~/.bash_profile` (el resto del perfil queda igual byte a
  byte, salvo el salto de línea final que `install.sh` añadió a un perfil que
  no lo tenía; si la línea entre las marcas no es exactamente la del
  instalador, no se toca y queda para la persona); en Windows, la entrada del PATH de usuario (la inversa de lo que
  añadió `install.ps1`; las demás entradas, intactas) y la carpeta
  `%LOCALAPPDATA%\taskcodetwo` si queda vacía; la caché del lanzador
  (`taskcodetwo/cli/`), y la `statusLine` de `~/.claude/settings.json` solo si
  su `command` es exactamente `tc2 estado --stdin`, sin contar los espacios
  de los extremos (sin tocar ningún otro byte del fichero). Los ficheros se
  reescriben de una vez (temporal y renombrado; un enlace simbólico, en su
  destino): hace falta poder escribir en
  su carpeta, y un fichero con enlaces duros (*hard links*) queda separado de
  los demás nombres, que conservan el contenido anterior.
- **`version --json` también con `--simular`**: para saber si un `tc2` de
  `TC2_INSTALL_DIR` o de `~/.local/bin` es nuestro, `desinstalar` lo ejecuta
  (`<binario> version --json`, como mucho 10 s) aunque sea una simulación; si
  no, el plan simulado no diría lo mismo que el real (plan como dato, F1-12).
  No se ejecuta el de la carpeta propia de Windows ni el que está en marcha.
- **En Windows, el `tc2.exe` en marcha** no se puede borrar: lo borra un
  proceso auxiliar en cuanto `tc2` sale (como mucho 10 s; `motivo=al-salir`).
  Si otro proceso está ejecutando ese binario, su grupo (binario, `.old`,
  carpeta y entrada del PATH) queda `pendiente motivo=en-uso` sin tocar, el
  resto se quita y la orden sale `rechazada` (3).
- **Qué no toca**: los hooks de un `settings.json` (si uno nombra `tc2`, lo
  avisa); el plugin y el marketplace, que son de Claude Code (imprime
  `claude plugin uninstall taskcodetwo@<marketplace> --scope <scope>`, sin
  comillas: vale igual en `cmd.exe`, PowerShell y `sh`); un
  `tc2` de la caché del plugin o de un gestor de paquetes (imprime la orden
  del gestor: `npm uninstall -g taskcodetwo`, `brew uninstall taskcodetwo`,
  `winget uninstall taskcodetwo`, `scoop uninstall taskcodetwo` o `cargo
  uninstall tc2`); y nada de la 0.16 (`taskctl`, `taskcode-plugin`, su status
  line, `.git/taskcode/`), que desinstala F9-10 con `--taskcode` (abajo).
- **Qué quita `--proyecto`**: el worktree de la rama de estado (`tareas/`) y
  los de tarea (`.taskcodetwo/worktrees/<id>`), con sus registros;
  `.git/taskcodetwo/` (cerrojo, caché de identidad, índices temporales) y las
  líneas `/.taskcodetwo/worktrees/` y `/tareas/` de `.git/info/exclude`. Si un
  worktree tiene cambios sin guardar o commits sin publicar, está bloqueado
  (`git worktree lock`) o contiene la carpeta desde la que se lanza, sale
  `rechazada` sin tocar nada. Nunca usa la red ni toca el remoto.
- **Con confirmación**: `.taskcode/config.yml` (solo la de formato 2, la que
  lee `tc2`) y `.taskcode/personas.yml` solo con `--config`; con la config de
  la 0.16, las dos se quedan, porque son compartidas; una de formato 2 que
  no cumple el esquema (quizá a medio editar) no se borra ni con `--config`:
  queda `decision=persona motivo=config-invalida` con la orden que la borra;
  la rama local
  `taskcodetwo/tareas` y las refs `refs/taskcodetwo/*` solo con
  `--borrar-tareas taskcodetwo/tareas` (el nombre exacto). La rama remota
  nunca: imprime `git push origin --delete taskcodetwo/tareas` para que lo
  decida la persona. Si la rama local tiene commits que el remoto no tiene,
  la línea lleva `motivo=adelantada-del-remoto sha=<sha>` y stderr dice cómo
  recuperarlos (`git branch taskcodetwo/tareas <sha>`).
- **Lo de TaskCode (0.16 a 0.2x) en un proyecto migrado** (F9-10,
  TASK-093a): `tc2 desinstalar --taskcode --proyecto --desde <sha>
  [--simular]`, con `<sha>` la base de la migración (la de `tc2 actualizar
  --informe --desde <sha>`). Con `--taskcode` el plan solo tiene lo de
  TaskCode. Solo procede con el informe sin pérdida en verde: si no
  (`perdidos`, `sin-migracion`, `sin-origen`, `desde`...), una sola línea
  `clase=informe ... motivo=<motivo>` y `rechazada` (3) sin tocar nada,
  también con `--simular`. En verde, cada línea dice el tipo de su dato
  (`dato=legado|regenerado|del-proyecto`) y, si está en el legado, dónde
  (`a=<commit de la migración>:<ruta en la rama de estado>`). Borra cada
  fichero de `.git/taskcode/` igual a su copia del legado, solo si sus
  bytes no han cambiado desde el plan, `cadena.lock` (`dato=regenerado`) y
  sus carpetas si quedan vacías; uno que cambió tras migrar se conserva y
  bloquea (`motivo=cambiado-tras-migrar`), y uno que nunca llegó al legado
  (el informe no lo comparó) también (`motivo=no-esta-en-el-legado`).
  `logs/` y `.claude/` son del proyecto y se quedan. Lo versionado de tipo
  legado del commit actual (`docs/BOARD.md`, `docs/INDEX.md`,
  `docs/METRICAS.md`, `docs/registro-puertas.md`, `docs/doctor-deploy/**`,
  `.taskcode/doctor-deploy.yml`) sale `decision=persona` con `orden=git rm
  -- '<ruta>'` si es igual a su copia del legado (si no,
  `conserva motivo=distinto-del-legado`): `tc2` no escribe en `develop`. No
  toca la rama de estado, `develop` ni la config de formato 2. La parte de
  la máquina (plugin, status line, PATH) es de TASK-093b: hasta entonces
  `--taskcode --maquina` da `uso`.
- **Uso**: `--config` y `--borrar-tareas` sin `--proyecto` dan `uso` (2), y
  otro nombre de rama en `--borrar-tareas`, también. Con `--maquina
  --proyecto` fuera de un repo sale `rechazada motivo=no-es-repo` sin hacer
  nada, tampoco en la máquina.

## La status line de Claude Code y `tc2 status --seguir`

Lo construyó TASK-084 (F3-12; ADR F1-17, adenda de TASK-084). Mientras se
trabaja en una tarea, la línea dice la fase, las fases que faltan y lo que
falta según las tareas parecidas, sin gastar tokens:

```text
TASK-007 · implementacion · fases que faltan: rondas, cierre · faltan ≈50 min (p80 65) · n=6 repo
```

`tc2 init` **no lee ni escribe** ningún `settings.json`: imprime la
propuesta como una línea `clase=status-line decision=pendiente
motivo=pegar-a-mano orden=tc2%20estado%20--stdin` (con `--json`, el bloque
entero en `propuesta`). Para usarla,
añade a mano a `.claude/settings.local.json` del proyecto (recomendado: no
sustituye la status line de la 0.16 de `~/.claude/settings.json`) o a tu
`~/.claude/settings.json`. Según la página oficial de ajustes de Claude Code
([Settings files and who they
affect](https://code.claude.com/docs/en/settings#settings-files-and-who-they-affect),
consultada el 2026-11-18), `.claude/settings.local.json` es el ámbito
«Project local»: solo te afecta a ti y solo en ese proyecto, Claude Code lo
deja fuera de git cuando lo crea él (si lo creas a mano, añádelo tú a
`.gitignore`), y en caso de choque gana a `.claude/settings.json` y a
`~/.claude/settings.json`; por eso la status line de ese proyecto no pisa la
de la 0.16 en los demás. Dónde lo lee lo dice otra sección de la misma página
([Where Claude Code keeps the local file in a git
repository](https://code.claude.com/docs/en/settings#where-claude-code-keeps-the-local-file-in-a-git-repository),
consultada el 2026-11-18): desde Claude Code v2.1.211, en un repo git lo lee
de la raíz del repo (en un worktree, de la del principal); antes de esa
versión, de la carpeta donde arranca. Se queda junto a `.claude/settings.json`
de la carpeta donde arranca fuera de un repo git, cuando la raíz del repo es tu
carpeta personal, **en Windows**, o cuando la raíz del repo o su `.git` o
`.claude` no son de tu usuario. En Windows, por tanto, ponlo en el
`.claude/` de la carpeta desde la que arrancas Claude Code:

```json
{
  "statusLine": {
    "type": "command",
    "command": "tc2 estado --stdin"
  }
}
```

- **Qué lee**: Claude Code le pasa por stdin un JSON con
  `workspace.current_dir` (y `cwd`, el mismo valor); `tc2 estado --stdin`
  sube desde esa carpeta hasta el `.git` y abre el fichero de progreso de la
  tarea en `.git/taskcodetwo/progreso/` (sin lanzar git ni abrir la red). Si
  el JSON no trae la carpeta, usa la del proceso. Dentro de
  `.taskcodetwo/worktrees/TASK-NNN` enseña esa tarea; en el principal, la
  última calculada y `+N en curso`. Sin tarea: `tc2 · sin tarea en curso`.
  Siempre una línea y código 0.
- **Cuándo cambia**: lo escriben `start`, `pausa` y `reanudar` (y lo borran
  `descartar`, `liberar` y `reasignar`); entre transiciones, la línea suma el
  reloj (con el tope de 45 min por hueco de F1-17) y, si pasan más de 45 min
  sin commits, dice `sin actividad registrada hace N min`. Pasadas 8 h
  activas en la fase (el último punto de la tabla de estimación), lo que
  falta es el de ese punto y la línea añade `estimacion saturada: mas de
  480 min en la fase`. Claude Code
  repinta la status line con sus eventos; para que corra el reloj aunque la
  sesión esté quieta, añade `"refreshInterval": 60` al bloque.
- **En Windows**, Claude Code la lanza con Git Bash si está instalado (si
  no, con PowerShell); `tc2` tiene que estar en el PATH de ese shell.
- **`tc2 status --seguir`** hace lo mismo en un terminal aparte: imprime la
  línea, y otra cada vez que cambia (mira cada 2 s); se para con Ctrl+C.
  Si su salida no va a un terminal (`tc2 status --seguir | head -1`, otro
  programa que lee), repite la misma línea cada 4 s sin cambios: es la única
  forma de enterarse, sin código `unsafe`, de que quien leía cerró la tubería,
  y entonces termina solo (código 0) en unos 4 s.
- `tc2 desinstalar --maquina` quita la `statusLine` de
  `~/.claude/settings.json` si su `command` es exactamente
  `tc2 estado --stdin`; la de `.claude/settings.local.json` del proyecto la
  quita la persona.

## Comprobar los recursos: skills, agentes y plugin

Lo construyó TASK-080 (F3-9; ADR F1-14, punto 8, y F1-15, decisión 2).
`tc2 doctor --recursos` hace el inventario de lo instalado y dice qué falta,
sin escribir nada:

```bash
tc2 doctor --recursos          # 5 líneas como mucho
tc2 doctor --recursos --json   # una línea con todos los hallazgos y el inventario
```

- **Inventario**: los plugins de `<claude>/plugins/installed_plugins.json`
  que estén habilitados (`enabledPlugins` de `<claude>/settings.json`,
  `.claude/settings.json` y `.claude/settings.local.json` del proyecto, el
  último que lo dice gana; un plugin en `false` no cuenta), con el prefijo
  `plugin:` en sus skills y agentes; los sincronizados desde claude.ai
  (`<claude>/plugins/synced/`, id `<name>@synced`: los del `manifest.json`
  de cuenta más reciente, salvo `"<name>@synced": false` o
  `syncClaudeAiPlugins: false`, y nunca los de `plugins/.trash/`);
  `<claude>/skills` y `<claude>/agents`;
  `.claude/skills` y `.claude/agents` del proyecto; y el agente integrado
  `general-purpose`. `<claude>` es `CLAUDE_CONFIG_DIR` o `~/.claude`. El id
  es el `name:` del frontmatter (con aviso `nombre-distinto` si no coincide
  con la carpeta o el fichero).
- **Primera línea**: `doctor <ok|rechazada> fallos=N avisos=N
  no-comprobado=N skills=N agentes=N inventario=<12 hex>`; la huella es la
  que anotará `roles.<rol>.inventario`. Detrás, los hallazgos que no son `ok`
  (`recursos <id> <estado> motivo=... tipo=... [tarea=...] [nivel=...]
  [version=...] arreglo=...`) y, si no caben, `y N mas: tc2 doctor
  --recursos --json`.
- **Valores codificados en la línea de texto**: cada `clave=valor` va sin
  espacios, así que los espacios, los saltos y el propio `%` de un valor se
  escriben como `%XX` (UTF-8 en hexadecimal: un espacio es `%20`, un `%` es
  `%25`). El arreglo del plugin sale, por ejemplo, así:

  ```text
  recursos taskcodetwo falla motivo=no-instalado tipo=plugin nivel=obligatorio arreglo=claude%20plugin%20install%20taskcodetwo
  recursos taskcode-plugin aviso motivo=taskcode-016-habilitado tipo=plugin nivel=estorba version=0.16.1 arreglo=claude%20plugin%20disable%20taskcode-plugin@taskcode
  ```

  Para ejecutarlo, se cambia `%20` por un espacio (y `%25` por `%`). En
  `--json` no hay codificación: cada valor va tal cual, como texto JSON
  (`"arreglo":"claude plugin install taskcodetwo"`); es la forma que
  conviene leer desde un script. `version=` sale cuando se conoce la
  versión instalada de un plugin.
- **Qué se comprueba**:
  - obligatorio: el plugin `taskcodetwo`. Mientras no esté, una sola `falla`
    con `arreglo=claude plugin install taskcodetwo` (código 3 en todas las
    máquinas hasta que se publique, D3a);
  - necesario: lo que nombran `recursos:` de `.taskcode/config.yml` (de
    `origin/develop`) y `roles.*.skills` y `roles.revision.agente` de las
    tareas no terminadas: si no está, `falla motivo=no-instalado` con su
    arreglo (y `tarea=` si viene de una tarea);
  - conveniente: engram, context7 (por el nombre del servidor MCP o del
    plugin) y `rtk` en el PATH: `aviso` y sigue;
  - estorba: la 0.16 (`taskcode-plugin`) habilitada a la vez: `aviso`.
- **Lo que no se puede leer** (`installed_plugins.json` corrupto o sin
  `version: 2`, una entrada de plugin que no es lista, un `installPath`
  relativo o que no existe, una carpeta `skills` o `agents` que no se puede
  listar, un nombre que no es UTF-8, un `name` de plugin sincronizado con
  `/`, `\`, `:` o `..`) sale `no-comprobado` con el motivo, y lo que
  dependía de eso también: nunca `ok`. Con el inventario incompleto, engram
  y context7 no encontrados también salen `no-comprobado`; un `tipo` de
  `recursos:` que este `tc2` no reconoce sale `no-comprobado
  motivo=tipo-desconocido`.
- El `tc2 doctor` normal lleva un hallazgo agregado, `recursos no-instalados
  falla ids=N arreglo=tc2 doctor --recursos`, si falta algo.
- **No se lee**: las rutas propias de `skills` o `agents` en `plugin.json`,
  los agentes en subcarpetas ni la skill única en la raíz de un plugin;
  hooks de terceros que estorban, aún no.

## Compatibilidad con el plugin

El plugin pregunta al `tc2` que encuentra (ADR F1-14, punto 5):

```bash
tc2 version --json
# {"version":"2.0.0","protocolo":1,"target":"win-x64","sha256":"<64 hex>"}
tc2 compatible --protocolo 1-1
# compatible ok protocolo=1 rango=1-1
```

Si el protocolo no cae en el rango, `compatible` sale con `rechazada` (3),
`motivo=protocolo-incompatible` y un arreglo que depende de hacia dónde va el
desajuste y de quién gestiona ese `tc2`: si el `tc2` es más nuevo que el
rango, o es el de la caché del plugin, `arreglo=actualizar-el-plugin`; si es
más viejo y lo puso el instalador, `arreglo=tc2 actualizar --cli`; si es más
viejo y lo puso un gestor de paquetes,
`arreglo=actualizar-con-el-gestor gestor=<g>`. El
`cli.lock` del plugin lo genera `cargo xtask cli-lock <SHA256SUMS> [--tag
<tag>]` desde el `SHA256SUMS` de la release, nunca desde un build local.

## Variables

| variable | qué hace |
|---|---|
| `TC2_VERSION` | versión que se instala (`2.0.0`, `2.0.0-rc.1`...); por defecto, la última estable. Con sufijo, instala `tc2-<versión>-*` si la release lo trae (`0.1.0-rc.1`) y si no `tc2-<versión sin sufijo>-*` |
| `TC2_INSTALL_DIR` | directorio del binario |
| `TC2_NO_MODIFY_PATH=1` | no toca el PATH del usuario ni los perfiles del shell |
| `TC2_BASE_URL` | solo para ensayos: URL con los ficheros de la release (https, o http a `127.0.0.1` o `localhost`); exige `TC2_VERSION` y no comprueba la attestation |

Código de salida: 0 instalado; distinto de 0 con una línea `ERROR` y otra
`arreglo`. El script de PowerShell nunca usa `exit` (con `irm | iex` cerraría
la ventana): lanza el error.

## Cómo se prueba

En cada cambio, el job `instaladores-ensayo` de `release.yml` sirve en
`127.0.0.1` los binarios recién compilados y ejecuta
`.github/scripts/probar-instalador.sh local` en los 6 runners nativos
(Windows con `powershell.exe` 5.1) y en alpine (sin curl ni bash):

- instalación medida: desde la línea hasta que una terminal nueva encuentra
  `tc2` y escribe `tc2 <version>`, en menos de 60 s. En Windows, el primer
  arranque de `powershell.exe` en un runner recién creado (unos 12 s en
  `windows-11-arm`) queda fuera: la persona escribe la línea en una ventana
  ya abierta. Se mide aparte y queda en el log. Sí entra en la medida lo que
  tarda PowerShell en un proceso nuevo en encontrar `irm`: en
  `windows-11-arm` son 42-50 s (en `windows-latest`, 0-1 s), con lo que la
  instalación allí mide unos 44 s, aunque el instalador en sí tarda menos de
  1 s. El log lo deja aparte para verlo;
- con un `SHA256SUMS` alterado, sale con error y no queda `tc2`;
- dos instalaciones dejan una sola entrada en el PATH, y
  `TC2_NO_MODIFY_PATH=1` no lo toca.

Al publicar, `verificar-instaladores` ejecuta la línea real contra la release
en los mismos sistemas, con la misma medida, y comprueba la attestation donde
hay `gh`.

`tc2 actualizar --cli` se prueba en dos sitios:

- `cargo test -p tc2` (`crates/tc2/tests/actualizar_cli.rs`): una copia del
  `tc2` compilado se actualiza a un doble de la versión 9.9.9
  (`examples/tc2_falso.rs`) servido en `127.0.0.1`; el hash alterado, sin red,
  `--comprobar` y la caché del plugin; la attestation con un `gh` simulado
  (`examples/gh_falso.rs`: ausente, válida y rechazada), y en Windows que la
  ejecución siguiente borra el `.old`. El fallo del segundo renombrado se
  prueba con un fallo inyectado.
- el job `actualizar-ensayo` de `release.yml`
  (`.github/scripts/probar-actualizar.sh`): en los 6 runners nativos, instala
  el binario del build con la línea de instalación y lo actualiza a otro
  compilado con la versión siguiente, con `--comprobar` y el hash alterado.
  Hasta el primer push con el job, **no verificado** en CI (TASK-027); su
  paso en Windows x64 se ensayó en local.

`tc2 desinstalar` se prueba en `cargo test -p tc2`
(`crates/tc2/tests/desinstalar.rs`) con un HOME falso y el PATH de usuario,
los procesos y el autoborrado en memoria (nunca los de la máquina), y en
`probar-instalador.sh local`: tras instalar con la línea, `desinstalar
--maquina` deja el perfil como antes y, en Windows, quita la entrada del PATH
de usuario y el `tc2.exe` en marcha. Hasta el primer push con ese paso, **no
verificado** en CI (TASK-078).

Los runners no son máquinas limpias (traen curl, gh y Node). El job
`primera-tarea` de `release.yml` (F9-9a, TASK-071a) se acerca todo lo que
puede, con `.github/scripts/primera-tarea.sh`:

- Antes de medir, quita `gh`, `node` y `npm` del PATH y falla si siguen. En
  `ubuntu-latest` borra sus binarios de `/usr/bin`, solo en el runner.
- Instala por los dos canales:
  - **Ejecutable**: lo baja, comprueba el hash con `SHA256SUMS` y lo arranca.
    Con un `SHA256SUMS` alterado no queda nada.
  - **Línea de una orden.**
- Recorre `doctor`, `init`, `new` y `plan` en un repo nuevo con un remoto
  bare. Tope: 15 minutos.

Verificado el 2026-12-13 (run 49107490333, release de ensayo servida en
127.0.0.1). En todos, `plan` para con `motivo=origin`: sin plataforma
(GitHub o GitLab) no hay `plan` ni `start`, el hallazgo N8 de
[la auditoría externa](../auditoria/AUDITORIA-EXTERNA-2026-12-13.md).

| Sistema | Runner | Ejecutable | Línea | Primera tarea hasta `new` |
|---|---|---|---|---|
| Windows | `windows-latest` | sí | sí | 6 s |
| macOS | `macos-latest` | sí | sí | 4 s |
| Linux | `ubuntu-latest` | sí | sí | 0 s |
| Linux | contenedor `ubuntu:24.04` con solo git, curl y certificados | sí | sí | 0 s |

**No verificado:**
- Máquinas físicas limpias de macOS y Linux: no las hay.
- La línea contra una release publicada: la primera es la prerelease
  `v0.1.0-rc.1` (TASK-193b); la comprueba `verificar-instaladores` en la CI
  de la release, no una máquina física.
- El ciclo completo hasta `finish` con PR y aprobación de una persona: lo
  mide el ensayo de la guía (TASK-071b).

## El plugin desde el marketplace

```bash
claude plugin marketplace add charliebk/TaskCodeTwo
claude plugin install taskcodetwo@taskcodetwo-marketplace
```

El marketplace (`.claude-plugin/marketplace.json`, en la rama por defecto)
instala `plugin/` en el tag `plugin-v<version>`, por HTTPS: no hace falta
clave SSH de GitHub. El primer `tc2` del plugin baja el binario de la release
que fija `plugin/cli.lock` y comprueba su sha256 (cómo se publica:
[releases.md](releases.md)).

Verificado el 2026-12-15 (TASK-193b, hallazgo N6 resuelto) en Windows 11 x64,
con Claude Code 2.1.347:

- `CLAUDE_CONFIG_DIR` aislado en una carpeta de pruebas, el marketplace
  añadido desde el clon local de la rama de la tarea (mismo
  `marketplace.json`) e `install` desde GitHub en `plugin-v0.1.0-rc.1`.
- Sin ningún `tc2` en el `PATH` y con la caché vacía (`LOCALAPPDATA`
  aislado), `bin/tc2.cmd version --json` del plugin instalado bajó
  `tc2-0.1.0-rc.1-win-x64.exe` a `cli/0.1.0-rc.1/` y dio
  `"version":"0.1.0-rc.1"` y el sha256 `431246c4…9cc5`, el mismo de
  `cli.lock` y de la attestation (`gh attestation verify`). Después, el
  lanzador `sh` con la caché ya llena dio `tc2 0.1.0-rc.1`.
- La configuración real de Claude Code no cambió: ni
  `~/.claude/plugins/*.json` ni `~/.claude.json` mencionan el plugin o el
  marketplace después de la prueba.

Con `develop` ya publicado, el camino de las dos órdenes de arriba
(`marketplace add charliebk/TaskCodeTwo` desde GitHub) también se probó con
otra configuración aislada: instala y el `tc2` del plugin dice
`tc2 0.1.0-rc.1`.

**No verificado:** macOS y Linux por el marketplace (los lanzadores sí, en
`lanzador-ensayo`), Windows ARM, `/plugin` dentro de una sesión interactiva
(se usó la orden `claude plugin`, que es la misma operación) y que las skills
del plugin se carguen en una sesión.
