# Plan — TASK-195b: ensayo hasta finish (parte b de TASK-195)

(Respuesta del unico rol de brainstorm, arquitectura, volcada por quien orquesta. Con un rol no hay unificador ni desacuerdos; el plan senala lo que el rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 90 min
(de la rama abierta al cierre con merge; senales: 0 ficheros de codigo previstos (2 docs y 1 test solo si D2), 0 capas, 1 criterio; la 071b estimo 60 y tardo 20, pero aqui hay compilacion, cuatro puertas de persona y la CI completa de `verificacion` y `revision-ia`)

Sin codigo de produccion: se repite el ensayo de la 071b con la guia corregida por la 195a, esta vez hasta `finish`.

1. **Binario** (orquestador, fuera del cronometro): `cargo build --release -p tc2` de develop local (trae d7a20f80, una sola cabecera `Authorization`) con `CARGO_TARGET_DIR=%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-195b-ensayo\target`; `tc2.exe` en `...\task-195b-ensayo\bin`, primero en el PATH del subagente (G6). No hay release publicada.
2. **Repo «ya preparado»** (orquestador y Carlos, fuera del cronometro): clon de `charliebk/taskcodetwo-e2e-github` en `...\task-195b-ensayo\repo` con las variables de la App del agente 5832411 (sin leer claves). `tc2 doctor` antes del cronometro: si falla, se arregla antes (D3). Se comprueba con `gh api` que siguen `revision-ia.yml` en `main` y `verificacion.yml` en `develop` @ad81e38c, y el entorno `revisor` con `CLAUDE_CODE_OAUTH_TOKEN` y sin `ANTHROPIC_API_KEY`.
3. **Ensayo**: subagente sonnet sin contexto; solo «sigue `docs/guia.md` en este repo; anota cada orden con inicio y fin UTC; si la guia dice que algo lo hace la persona, para y di que orden». En cada parada se avisa a Carlos, que lanza en su terminal (`TC2_TOKEN_PERSONA` y su clave de firma) `tc2 identidad`, `tc2 approve`, aprueba el PR y lanza `tc2 finish`; despues el subagente sigue con un unico «hecho». Esperas de persona y de CI con inicio y fin UTC, restadas. Un fallo legitimo se documenta; no se relanza hasta verde.
4. **Evidencia**: el registro se vuelca en `evidencia/registro-ensayo.md` de la tarea, formato de la 071b mas una columna «G» (G1..G6, «nuevo» o «-»). El `## Resultado` lleva inicio, fin, esperas, neto, PR, check `revision-ia` de la App 5846307, la linea `finish ok` y los tropiezos.
5. **Cierre**: el PR del ensayo queda mergeado en `develop` del E2E (D4). Se borra `task-195b-ensayo` tras comprobar que no queda nada sin subir. Ciclo corto.

**Nota de `finish`** (verificado en el codigo): integra con la identidad de la persona (`terminar/mod.rs:291` `prs_abiertos(Rol::Persona)`, `:319` `estado_puertas(Rol::Persona, ...)`, `github.rs:1035-1039` `merge_pr` con `exigir_persona`; `credenciales.rs:201` sin terminal no carga el token de persona). El subagente no puede cerrar. `docs/guia.md:79-86` dice «Entonces, cierra» sin decir que `finish` es de la persona: tropiezo previsible «G7» (D2).

**Llamadores en ad81e38c** (D1): el arreglo de la cabecera esta en `entorno_git` del binario; en el ensayo empuja el binario local, y `revision-ia.yml` compila `tc2` solo para analizar, con `persist-credentials: false` (`revision-ia.yml:151-190`), sin push.

## Reutilizacion (Regla 4D)

- `docs/guia.md`: objeto del ensayo; no se copia ni se resume.
- Repo E2E, App del agente 5832411, App del revisor 5846307, entorno `revisor` y llamadores @ad81e38c: los de la 196b y la 204.
- Formato de `evidencia/registro-ensayo.md` y del `## Resultado`: los de la 071b (`tareas/04-terminadas/TASK-071b/`), con la columna «G».
- Si D2: se amplia `guias_dicen_lo_que_exige_a_la_persona` de `crates/tc2/tests/referencia.rs` (el de la 195a); ningun test nuevo.
- Nada nuevo: ni scripts ni codigo.

## Lo que el rol no cubrio

- Riesgos del ensayo (CI lenta, cuota agotada, subagente atascado): solo los de abajo; sin rol de riesgos.
- Plan de pruebas sin rol de testing.
- Si `finish` debe ser una tercera puerta de persona en la guia: solo se senala (D2).
- Si `tc2 doctor` del E2E pasa hoy: sin verificar (D3).

## Riesgos aceptados y que los contiene

- Subagente atascado: tope de 25 min netos (como la 071b); si se pasa, «no completado en el tope» con la orden donde paro.
- Medicion contaminada: el orquestador solo dice «hecho» tras cada puerta; otra ayuda se anota y se resta.
- Esperas mal restadas: neto + esperas = fin - inicio.
- Binario local frente al del workflow: se confirma con `git log --stat ad81e38c..develop` antes del ensayo; si cambia el formato de la rama de estado, D1 (b).
- Cuota: una ronda de `revision-ia` con la suscripcion, sin API de pago.
- Secretos: no se leen; el registro se revisa con `grep sk-ant-\|ghs_\|ghp_` antes de volcarlo.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

Sin codigo: comprobaciones ejecutables sobre la evidencia, criterio unico, 3 comprobaciones (0 tests nuevos; 1 asercion ampliada solo si D2):

- Llega a finish: `gh pr view <N> --json state,mergedAt` da `MERGED`; la linea `finish ok ... pr=<N>` esta en el registro; la tarea `terminada` en la rama de estado del E2E. Mutacion: cortar en `review` o PR abierto, rojo.
- Sin G1-G6: ninguna fila con G1..G6 y ninguna salida con `identidad cache=falta`, `regla-4d-sin-informe` ni `revision-ia=sin-revisor`.
- Registro UTC y aritmetica: cada fila con inicio y fin `HH:MM:SS`; neto + esperas = fin - inicio.
- Si D2: el test de la 195a exige en las dos guias que `finish` lo lance la persona con `TC2_TOKEN_PERSONA`; mutacion: quitar la frase de `guia.en.md`, rojo.

## Lo que necesita decision de una persona

1. D1: no volver a fijar los llamadores (recomendada); solo si el `git log --stat` muestra un cambio de formato.
2. D2: G7 (`finish` es de la persona) se corrige aqui tras el ensayo, en ciclo corto, si cabe en dos lineas por guia (recomendada); si no, tarea nueva. Igual con cualquier otro tropiezo; nunca a mitad del ensayo.
3. D3: si `tc2 doctor` falla en el E2E, Carlos lanza `tc2 init` antes del cronometro (recomendada).
4. D4: el merge del ensayo en `develop` del E2E se deja (recomendada).
5. Cuatro avisos a Carlos: `identidad`, `approve`, aprobar el PR y `finish`.
6. Plan de 90 min (pasa de la hora): aprobar entero o trocear lo decide Carlos.

## Decidido por la persona (2026-12-16)

- Aprobar entera (90 min), sin trocear: es un unico ensayo seguido; partirlo romperia la medicion. D1-D4 con la opcion recomendada.
