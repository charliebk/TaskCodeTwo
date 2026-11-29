# Brainstorm — TASK-114, rol riesgos (ronda 1)

- Rol: `brainstorm-riesgos`
- Agente: brainstorm-riesgos (subagente de la sesion; salida volcada por quien orquesta)

## Riesgos, de mayor a menor dano

- **Binario truncado o sin verificar aceptado para siempre.** El proceso muere a mitad de la descarga, o se escribe directamente en `cli/<version>/tc2[.exe]`. Como la cache no se vuelve a verificar en cada llamada (ADR F1-14 p.4, lineas 461-486), el lanzador ejecuta basura o algo no comprobado hasta que alguien pase `doctor --recursos`. Contencion: descargar solo a `.tc2-<v>-<pid>.descarga` en la misma carpeta, comprobar el sha256 de `cli.lock` y solo entonces renombrar; «existe el nombre final» tiene que significar «verificado».
- **Bucle de lanzadores.** La via «sin red, usar un `tc2` instalado aparte» (ADR p.4, linea 497) busca `tc2` en PATH y encuentra `bin/tc2`/`tc2.cmd` del propio plugin: procesos sin fin en cada hook y refresco de la status line. Contencion: excluir el directorio del lanzador y aceptar solo binarios que respondan a `version --json`.
- **Comprobacion de hash que aparenta proteger y no protege (Disfraz 4D).** `.cmd` con `certutil` cuya salida cambia segun la version de Windows, `Get-FileHash` que falla y devuelve vacio, o `sha256sum` ausente en sh, y se compara vacio con vacio o se sigue: se ejecuta un binario sin comprobar, justo lo que el ADR prohibe. Contencion: si falla la herramienta de hash o no devuelve 64 hex, se aborta; comparar sin distinguir mayusculas.
- **Dos lanzadores a la vez en el primer uso.** Status line y hook SessionStart arrancan juntos: los dos descargan; en Windows el segundo renombrado falla porque el destino existe o se esta ejecutando, o uno ejecuta el fichero mientras el otro lo sustituye. Contencion: nombre temporal con pid y, si el renombrado falla porque el destino ya existe, comprobar el destino y darlo por bueno.
- **Red en el camino caliente.** El primer uso, o cualquiera sin red, ocurre dentro de un refresco de la status line o de un hook: se bloquea la interfaz hasta 30 s por intento (tiempos de `http.rs` de TASK-027) y se reintenta en cada refresco. O la status line no descarga nunca y falla rapido con el arreglo, o hay una marca de «fallo hace poco». Decision de diseno (persona y arquitectura).
- **`cli.lock` con CRLF o roto.** `autocrlf` deja `\r` en `version`/`sha256`; falta `cli.lock`, `formato` != 1, falta el target (win-arm64 con un `cmd` de 32 bits que dice `PROCESSOR_ARCHITECTURE=x86`) o `version` trae `../`: el hash nunca casa (falso «manipulado»), se crea `2.0.0\r` o la ruta escapa de la cache. Contencion: quitar `\r`, validar `version` con la regla de `version_valida` (`crates/distribucion/src/lib.rs:162`), comprobar `formato: 1`, usar `PROCESSOR_ARCHITEW6432`; si falta algo, precondicion con el arreglo.
- **`.cmd` en Windows: rutas y argumentos.** Perfil con espacios o no ASCII y pagina de codigos OEM; `%*` estropea `^ % ! "`; el codigo de salida se pierde sin `exit /b`; Ctrl+C pregunta «¿Desea terminar el trabajo por lotes (S/N)?» y cuelga un hook; `estado --stdin` tiene que conservar stdin. Contencion: en el camino caliente el `.cmd` solo busca en cache y ejecuta, todo entre comillas y con `exit /b %ERRORLEVEL%`; el camino frio (descarga y hash) lo delega en PowerShell.

## Puntos sin retorno

- Publicar el plugin con la estructura de cache (`taskcodetwo/cli/<version>/tc2[.exe]`) y `formato: 1`: los lanzadores instalados la leeran siempre asi, y `detectar_modo` (`crates/tc2/src/instalacion.rs:34-39`) depende de ella para negarse a `actualizar --cli`; si cambia, el `tc2` de la cache se cree «Instalador», se sobrescribe y deja de casar con `cli.lock`.
- Los binarios ya descargados a la cache no se pueden retirar: un `cli.lock` con hash equivocado corregido despues deja en uso lo ya descargado.

## Descartado a proposito

- Release y repo del marketplace comprometidos a la vez: riesgo aceptado en el ADR (p.4, linea 498) y por TASK-027.
- Un proceso del mismo usuario que reescribe la cache: fuera del modelo Z1 de F1-8 (ADR linea 483).
- Rosetta en macOS (darwin-x64 en arm64): funciona, mas lento.

## Desacuerdos previstos

- Con arquitectura (y con el ADR p.5), el arreglo de la incompatibilidad: `tc2 compatible` devuelve siempre `arreglo=tc2 actualizar --cli` (`crates/tc2/src/version.rs:133`), que esta mal si (a) el `tc2` del PATH es mas nuevo que el rango del plugin (hay que actualizar el plugin) o (b) el `tc2` esta en la cache del plugin, donde `actualizar --cli` se niega con `gestionado-por-plugin` (`actualizar_cli.rs:224-231`). Posicion: el lanzador compone el arreglo segun la direccion del desajuste. Necesita decision de una persona.
- Con arquitectura, si propone que `tc2.cmd` lo haga todo (descarga y hash con `certutil` o `curl.exe`): posicion, `.cmd` minimo en el camino caliente y camino frio en PowerShell (el ADR, lineas 716-718, admite que un `.cmd` que compruebe no se ha medido).
- Con arquitectura, si la status line puede descargar: posicion, no; falla rapido con el arreglo. Necesita decision de una persona.

## Suposiciones no verificadas

- Que Defender no bloquea el `.exe` recien bajado durante el renombrado o la primera ejecucion (pendiente en el ADR, linea 711).
- Que `~/.cache` (o `$XDG_CACHE_HOME`) no esta montado `noexec` y que el lanzador hace `chmod +x`.
- Que una variable de pruebas tipo `TC2_BASE_URL` (como en `install.ps1:147`) solo cambie la URL y nunca el hash ni la ruta de `cli.lock`; si permite cambiar el hash, es una puerta trasera.
- Que el orden del PATH entre `bin/` del plugin y `%LOCALAPPDATA%\taskcodetwo\bin` del instalador no deja a hooks y persona con `tc2` distintos.
- Que `tc2 desinstalar` (F2-14) conoce la ruta de la cache del lanzador y no deja versiones huerfanas.

Ficheros consultados por el rol: `docs/adr/F1-14-distribucion-e-instalacion.md`, `crates/tc2/src/version.rs`, `crates/tc2/src/instalacion.rs`, `crates/tc2/src/actualizar_cli.rs`, `crates/distribucion/src/lib.rs`, `instalar/install.ps1`, `instalar/install.sh`, `tareas/04-terminadas/TASK-027/planificacion/plan-final.md`.
