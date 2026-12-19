# Plan — TASK-217: Convivencia de tc2 y TaskCode 0.23 en la misma maquina

(Esta tarea no lanza brainstorm: su complejidad resuelve cero roles. El plan
lo investigo un agente Plan de solo lectura y se vuelca aqui.)

## Hallazgos de partida

- La 0.23 (otro producto, no se toca) declara 5 hooks (`taskcode-plugin\0.23.0\hooks\hooks.json:4-71`). En un proyecto migrado, el freno Stop y el coste por turno no actuan (miran `tareas/02-en-curso/` y la rama, `freno-stop.js:76-134`, `registro-coste.js:60-90`), pero **el guardian de merges bloquea**: la config de formato 2 empieza por `---` y el parser plano de la 0.23 falla (`frontmatter.js:60-62`, `config.js:388,440`); con config invalida, todo `git merge` hacia develop/main/master queda bloqueado (`guardia-merge.js:126-128,145-146,167-171`). La 0.23 no queda inerte sola.
- La documentacion de Claude Code: `enabledPlugins` vale en cualquier fichero de settings y el de proyecto gana al de usuario; los hooks de un plugin deshabilitado no corren.
- El plugin de tc2 no tiene hooks (solo `bin/` y `skills/`). Su status line `tc2 estado --stdin` (`crates/distribucion/src/lib.rs:45`) solo la propone `tc2 init` para el proyecto (`init/inventario.rs:408-434`), pero hoy imprime `tc2 · sin tarea en curso` en cualquier repo (`progreso/mod.rs:208-226`).
- `tc2 doctor` no detecta hoy nada de la 0.23 activa.

## Enfoque propuesto

En un proyecto migrado, la 0.23 se apaga desde Claude Code con `.claude/settings.json` del proyecto: `{"enabledPlugins": {"taskcode-plugin@taskcode-marketplace": false}}` (lo pone la tarea que migra cada proyecto, TASK-040 la primera). tc2 anade:

1. **`tc2 doctor` avisa de la 0.23 activa en un proyecto de formato 2** (solo si `entorno config` sale ok): `legado taskcode-plugin aviso motivo=habilitado clave=<nombre@mk>` si `inventario::leer(...).plugins()` contiene `taskcode-plugin` (misma precedencia usuario → proyecto → local que Claude Code), y `legado status-line aviso motivo=taskctl ruta=<fichero>` si la `statusLine` efectiva empieza por `taskctl`. El arreglo apunta a `enabledPlugins ... false` en `.claude/settings.json` o a la status line de tc2.
2. **Reconocedor de la status line `taskctl`** extraido de `desinstalar/maquina.rs:518` a `desinstalar/texto.rs`, junto a `nombra_tc2`, usado por desinstalar y doctor.
3. **La status line de tc2 queda vacia fuera del formato 2**: `linea_en` devuelve cadena vacia si `.taskcode/config.yml` del principal no existe o `config::leer` da `Motivo::Formato`; sale con 0 y sin subprocesos.

Duracion estimada: 45 min (parte a del troceo; la tarea entera estimaba 70 min)

## Troceo

### Parte a: tc2 doctor avisa de la 0.23 activa en un proyecto migrado
Entrega: `tc2 doctor` avisa en un proyecto de formato 2 si el plugin TaskCode 0.23 sigue habilitado o la status line efectiva es la de `taskctl`, con el arreglo (`enabledPlugins false` en `.claude/settings.json`), y el reconocedor de la status line `taskctl` compartido con desinstalar.

- [ ] En un proyecto de formato 2, si `taskcode-plugin` esta habilitado (usuario sin anulacion de proyecto o local), `tc2 doctor` da `legado taskcode-plugin aviso` con la clave y el arreglo `enabledPlugins false` en `.claude/settings.json`; con `false` en el proyecto no da el aviso (test)
- [ ] En un proyecto de formato 2 con `statusLine` efectiva `taskctl ...`, `tc2 doctor` da `legado status-line aviso`; si la de proyecto es la de tc2, no (test)
- [ ] En un proyecto 0.16, `tc2 doctor` no da hallazgos `legado` (test)
- [ ] El reconocedor de la status line `taskctl` es una sola funcion, usada por desinstalar y doctor (tests de `desinstalar` en verde)
Duracion estimada: 45 min

### Parte b: tc2 no actua en un proyecto sin migrar
Entrega: la status line de tc2 queda vacia fuera del formato 2 y un test fija que el plugin de tc2 no declara hooks, de modo que en un proyecto sin migrar solo actua la 0.23.

- [ ] `tc2 estado --stdin` imprime una linea vacia y sale con 0 en un repo cuya config no es de formato 2 o no existe; en uno de formato 2 sigue imprimiendo `tc2 · sin tarea en curso` (test)
- [ ] El plugin de tc2 no declara hooks: no existe `plugin/hooks/` y `plugin.json` no tiene la clave `hooks` (test)
Duracion estimada: 25 min

## Reutilizacion (Regla 4D)

- `inventario::leer` e `Inventario::plugins()` (`inventario.rs:898,184`), que ya aplican `enabledPlugins` de tres niveles (`inventario.rs:546-578`) y `defaultEnabled` (`inventario.rs:596-609`); mismo cimiento que TASK-203. Sin lector nuevo de settings.
- La `statusLine` efectiva se recoge ampliando `Ajustes` (`inventario.rs:539-544`) en el mismo bucle que ya lee los tres ficheros.
- Formato 2: `config::leer` y `Motivo::Formato` (`config/mod.rs:379`), como `doctor/entorno.rs:99` e `init/inventario.rs:93`.
- Hallazgos de doctor: `Hallazgo::nuevo(...).motivo().con().arreglo()` (`doctor/mod.rs:74-105`) y `comprobar` (`doctor/mod.rs:355`).
- Reconocedor `taskctl`: se extrae de `desinstalar/maquina.rs:518` para no duplicarlo.
- Fixture de dos plugins: `tests/comun/mod.rs:501-557` (`claude_con_brainstorm`).
- Clave del plugin legado: nombre `taskcode-plugin`, como `desinstalar/maquina.rs:557`.

## Riesgos aceptados y que los contiene

- R1. La garantia del criterio 1 depende de Claude Code (que el `false` de proyecto gane y que los hooks de un plugin deshabilitado no corran); la suite no puede lanzar `claude`. Lo contienen la documentacion oficial, `doctor` (misma precedencia) y una comprobacion manual en TASK-040 (`/plugin` muestra `taskcode-plugin` deshabilitado).
- R2. Si nadie pone el `false`, la 0.23 bloquea merges en el proyecto migrado. Lo contiene el aviso de `doctor` y el paso en la lista de TASK-040.
- R3. En Windows, `.claude/settings.local.json` no se lee desde los worktrees de tarea: por eso se recomienda el `.claude/settings.json` commiteado.
- R4. Una `statusLine` de usuario `taskctl estado --stdin` se veria en un proyecto migrado sin status line propia; solo lee y la vigila el aviso `legado status-line`.
- R5. Las skills de tc2 siguen visibles en proyectos sin migrar; las revisoras duplicadas ya las resuelve TASK-203.
- R7. `tc2 estado` deja de dar siempre una linea fuera del formato 2 (`progreso/mod.rs:17-18`): se ajustan el comentario y los tests que esperan `SIN_TAREA` sin config.

## Plan de pruebas

- Criterio 1 (en un proyecto migrado la 0.23 no actua): `tests/doctor.rs` con formato 2, dos plugins y `.claude/settings.json` con `taskcode-plugin@tc: false` → sin aviso; unitario en `inventario.rs`: usuario `true` + proyecto `false` → `plugins()` sin `taskcode-plugin`.
- Criterio 2 (sin migrar, tc2 no actua): `tests/progreso.rs` con `tc2 estado --stdin` en un repo 0.16 → stdout vacio y 0, en formato 2 → `tc2 · sin tarea en curso`; test de que el plugin de tc2 no declara hooks; `tests/doctor.rs` en un repo 0.16 con la 0.23 habilitada → ningun `legado`.
- Criterio 3 (`tc2 doctor` avisa): `tests/doctor.rs` con `taskcode-plugin` habilitado solo en usuario → `legado taskcode-plugin aviso` con clave y arreglo; con `statusLine` de usuario `taskctl estado --stdin` → `legado status-line aviso`, y con la de proyecto de tc2 → sin aviso.

## Lo que necesita decision de una persona

1. Donde se desactiva la 0.23 en el proyecto migrado: A (recomendada) `.claude/settings.json` commiteado, vale en los worktrees tambien en Windows; B `.claude/settings.local.json`.
2. Quien escribe esa clave: A (recomendada) la tarea de migracion de cada proyecto, guiada por el arreglo de `doctor` (tc2 sigue sin escribir settings); B `tc2 actualizar` la anade; C `tc2 init` la propone para pegar a mano.
3. Status line de tc2 fuera del formato 2: A (recomendada) linea vacia; B dejarla como esta.
4. Status line de tc2 en el `.claude/settings.json` commiteado del proyecto migrado: A (recomendada) si; B no, se queda en `settings.local.json`.
5. Regla de una hora (70 min): trocear en 217a y 217b, o aprobar entera.

## Decidido por la persona

- Donde se desactiva la 0.23 en el proyecto migrado: `.claude/settings.json` commiteado (opcion A).
- Quien escribe la clave: la tarea de migracion de cada proyecto (TASK-040 la primera), guiada por el aviso de `tc2 doctor`; tc2 no escribe settings (opcion A).
- Status line de tc2: vacia fuera del formato 2, y en el proyecto migrado va tambien en el `.claude/settings.json` commiteado (opciones 3A y 4A).
- Regla de una hora: trocear en 217a y 217b.

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-18: TASK-217a, TASK-217b, todas en la misma rama. Este plan es el de TASK-217a; las demas partes se planifican al empezarlas.
