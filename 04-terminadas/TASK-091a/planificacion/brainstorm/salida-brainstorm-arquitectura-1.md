# Brainstorm — TASK-091, rol arquitectura (ronda 1)

- Rol: `brainstorm-arquitectura`
- Agente: affaea9b33fd812e3 (sonnet)

## Enfoque

No se construye nada en el CLI: `tc2 lote` ya cubre lo que pide F9-4b.

- rama `lote/<nombre>`;
- integración solo en verde;
- apartar con dependientes;
- `--reanudar`;
- presupuestos;
- informe;
- PR final.

La tarea es un ensayo, no una funcionalidad. Un bucle de arnés (la skill `auto` o un script) repite `tc2 lote` y lanza al agente cuando sale `delegar=`.

Hoy solo es realizable un lote corto (3 o 4 tareas) sobre el repo E2E, y sin revisión IA real. El lote de 10 nocturno queda como no verificado, salvo que Carlos autorice la revisión IA (gasto) o se cree una vía local. Si el ensayo destapa huecos (N4, revisión IA), se abren tareas aparte sin tocar `lote/` en esta.

## Piezas y limites

- **Arnés de bucle:** se reutiliza la skill `auto`, que repite mientras diga `accion=continuar`. No se crea un orquestador: `lote/mod.rs` es un adaptador sin estado propio.
- **`tc2 lote`** (`crates/tc2/src/lote/mod.rs`, `paso.rs`): no se toca. Es determinista y su diario `lotes/<nombre>.yml` permite reanudar sin repetir.
- **Repo E2E `charliebk/taskcodetwo-e2e-github`:** le falta el workflow `revision-ia` (N4: `init` no lo instala). Instalarlo a mano sería un parche del ensayo; la corrección real es otra tarea.
- **Lote de ensayo:** tareas reales de documentación o código trivial, en carril permitido y con `plan_aprobado: true`. Las aprobaciones se hacen antes, con la persona presente: `planificar` deja fuera las que tienen `plan-sin-firmar`.
- **Informe de la mañana:** `tc2 lote --informe` (`informe::informe`), que también es el cuerpo del PR final.
- **Evidencia:** en `evidencia/`, como en la TASK-071b.

## Orden de construccion

1. **Lo que bloquea desatendido**, ya leído:
   - `approve` es solo de la persona (`plan/aprobar.rs`, RR-04), y `--decidido-por automatico` no existe.
   - `lib.rs:668` rechaza el lote si hay `TC2_TOKEN_PERSONA` o App de persona en el entorno (D2a): las aprobaciones se hacen en otra sesión.
2. **Revisión IA sin gasto:**
   - `tc2 review` y `auto` solo leen el check `revision-ia` de la plataforma (`revision/mod.rs`, `guardar.rs`). No hay revisión local por subagente.
   - Sin ese check, `Terminar` para con `regla-4d-sin-informe` y el lote no cierra las integradas.
3. **Ensayo corto** (3 o 4 tareas, `--presupuesto-tiempo`). Necesita el check `revision-ia` en el PR; si el workflow llama a la API de Anthropic, es gasto y queda fuera.
4. **Rojo a propósito**, para ver el apartado con dependientes. Después `--reanudar` y `--informe`.
5. **Evidencia** de lo verificado y lo no verificado en `evidencia/`, y tareas nuevas para N4 y para la revisión local.

## Alternativa descartada

- **Un modo nocturno que apruebe solo:** contradice RR-04.
- **Simular las 10 tareas con mocks:** daría un número sin las puertas reales.

## Desacuerdos previstos

- **Con riesgos:** el criterio se puede verificar con 3 o 4 tareas. El «10» y lo «nocturno» quedan como no verificados, con su motivo.
- **Con testing o dominio:** una revisión IA local por subagente exigiría un camino nuevo en `revision/`. Sería desviación 4D: va en una tarea aparte.
- **Con dominio:** instalar el workflow a mano en el E2E vale si no gasta.

## Suposiciones no verificadas

- Que el workflow `revision-ia` no llama a la API. Comprobado después por quien orquesta: sí la llama (`.github/workflows/revision-ia.yml:506`, `ANTHROPIC_API_KEY`) y necesita los secretos `TC2_APP_REVISOR_ID` y `TC2_APP_REVISOR_CLAVE`.
- La duración de una tarea del lote.
- Que `integrar_en_lote` y el merge final funcionan con la App del agente.
- Que el modo `automatico` del lote acepta las recomendaciones en todas las fases.
- Que existen 10 tareas reales y baratas en carril permitido.
