# Salida — brainstorm-riesgos (ronda 1)

(Escrita sobre la premisa de TaskCodeTwo privado, ya descartada; se conserva lo que sigue valiendo para el E2E.)

## Riesgos que siguen valiendo
- `validar` (revision-ia.yml:589-594) y `carril.yml` (104-109) tambien sacan `charliebk/TaskCodeTwo`: la asercion del E2E debe exigir el check `revision-ia` publicado, no solo `preparar` en verde.
- GitHub Free: en privado se pierden rulesets, proteccion de ramas y secretos de entorno (`revisor`), y `publicar` saldria en verde sin check (yml:728-730): disfraz. Comprobado por el orquestador con la API (403 «Upgrade to GitHub Pro») y causa de volver a publico.
- Settings > Actions > Access sin configurar: el llamador falla al resolver `uses:` sin publicar nada (solo aplica en privado).
- Lo que ya fue publico sigue fuera; pasar a privado no lo retira.
- La App 5846307 emite tokens con todos sus permisos: nunca en un job «ejecuta».

## Descartado
- Credencial para `tc2-src`: innecesaria con el repo publico.

## Suposiciones
- Minutos de Actions: en publico no consumen cuota.
- Topoplanet es privado y sin entornos: su revision IA no tiene el entorno `revisor` (fuera de esta tarea; anotar).
