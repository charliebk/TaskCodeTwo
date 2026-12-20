## Modos de fallo, ordenados por gravedad, con el escenario concreto de cada uno

1. **Rama `chore/...` invisible para la CI.** Los workflows extraen la tarea con `sed -nE 's#^(feature|fix|hotfix)/task-...'` (`.github/workflows/carril.yml:151`, `.github/workflows/revision-ia.yml:328` y `:365`). Una rama `chore/task-240-x` deja `id` vacío: `carril` se calcula sin `--tarea` (sin el declarado de la tarea, `carril.yml:150-152`) y `revision-ia` no pasa `--tarea` a `hallazgos ronda` (pierde las rondas extra de la tarea). No falla en rojo: pasa en silencio con menos datos. Mitigación: añadir `chore` a los tres regex en el mismo cambio y un test (fixture o lint) que compare el regex con `TIPOS` salvo `release`.
2. **Tokens contados dos veces.** Si `tc2 pausa --sesion` ya midió la sesión principal en `implementacion` y el agente pasa a `finish` el total de la sesión (no solo el de los subagentes), `tokens_implementacion` suma lo mismo dos veces. No se puede detectar (fuentes distintas: `sesion:<id>` frente a `finish`). Mitigación: documentar en el uso y en la skill que `--tokens` son los de los subagentes por fase (la semántica de la 0.16, fuente `agente:`), y que el resumen enseñe el desglose por fase para que se vea.
3. **`finish` que se cae por un `--tokens` mal escrito.** Escenario: la persona pega `--tokens diseno=1.2M` en `cerrar.ps1` tras mergear el PR. Si eso rechaza a mitad, la tarea queda mergeada y sin cerrar. Mitigación: el parseo va antes de leer nada (código 2, `uso motivo=tokens-invalidos`, sin escribir); repetir `finish` sin la opción o bien escrita converge. Lo que no es de forma (un total que pasaría de 2^53-1, `ENTERO_SEGURO`, `crates/tc2/src/tarea/coste.rs:45`) no rechaza: `tokens=omitido:fuera-de-rango` y el cierre sigue.
4. **Tokens perdidos en un `finish` repetido.** El primer `finish` cerró sin tokens; el segundo con `--tokens` no escribe (`Terminar::aplicar` devuelve sin cambios en `terminada`, `crates/tc2/src/ciclo/operacion.rs:351`). Mitigación: la línea lo dice (`tokens=omitido:ya-terminada`); nunca se escribe un `tarea.md` de una tarea terminada fuera del cierre.
5. **El total del resumen mezcla bytes con tokens.** `Fila::tokens_total` suma las cinco fases, y `operaciones_git` son bytes de stdout, no tokens (`crates/tc2/src/metricas/fila.rs:37-46`, `:91-96`). Con `--tokens` el total del resumen sigue mezclándolos. No lo introduce esta tarea, pero el desglose por fase lo hace visible; no se corrige aquí (cambiaría las métricas F8-2).

## Estados intermedios y fallos parciales

- `finish` con tokens escribe en el mismo commit que el cierre (`escribir_con`, `operacion.rs:388`): o entra todo (terminada, `## Duracion`, `## Coste` y `tokens_<fase>`) o nada. No hay estado mixto si el push falla: la transacción reintenta desde el estado fresco.
- `new --tipo chore` no tiene estado intermedio: una tarea o se crea con `chore` o no.

## Compatibilidad hacia atras

- Tareas existentes: ningún campo nuevo en el frontmatter; `tokens_<fase>` `null` sigue siendo «sin registrar».
- `## Coste` con filas `finish`: la 0.16 (`leerCostes`) acepta fuente libre y `-` como sin dato; la tabla no cambia de columnas.
- `tipo: chore` en un `tarea.md`: un tc2 anterior a este cambio lo rechaza al leerlo (`uno_de("tipo", ...)`, `crates/tc2/src/tarea/modelo.rs:870`). Si una persona del equipo aún tiene un binario viejo, `board`/`status` le darán esa tarea ilegible. Es un riesgo de versión mixta; se contiene con el aviso de versión de `doctor` y no se puede evitar sin no añadir el tipo.
- `resumen` JSON gana `tokens_por_fase`; `tokens` no cambia.

## Vuelta atras

- `chore`: quitarlo de `TIPOS` deja ilegibles las tareas ya creadas con ese tipo; habría que cambiarlas a `fix` a mano en la rama de estado. Punto sin retorno blando: antes de quitarlo, migrarlas.
- `--tokens`: revertir el código deja las filas `finish` en `## Coste` y los `tokens_<fase>` sumados; siguen siendo datos válidos.

## El riesgo que mas me preocupa (UNO solo)

El de la CI (1): una rama `chore/...` pasa los checks con menos información sin que nada se ponga en rojo. Es el único que degrada una puerta en silencio; los demás se ven en la línea o en el resumen.
