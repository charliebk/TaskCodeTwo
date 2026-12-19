# Peticion de revision — TASK-202a (ronda 2)

- Tarea: TASK-202a — skills en el plugin y prefijo taskcodetwo (parte a de TASK-202)
- Rama revisada: fix/task-202-skills-revisoras-en-el-plugin-de-taskcod
- Rama base: develop
- Commit revisado (HEAD): ef022b24824374154228144f7f77c4332416b91c
- Fecha: 2026-12-15
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-202a (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde ad8bcf96147a2b97c78be30e3c20d034fd7826ce (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (10 hallazgo(s)))

## Instrucciones para el agente revisor (verificacion acotada)

Eres un revisor INDEPENDIENTE del agente que implemento. La rama ya paso una
revision completa: esta ronda verifica las correcciones de la ronda anterior,
no vuelve a revisar la rama entera ni los MENORES de la ronda anterior (tu
tabla solo trae CRITICOS e IMPORTANTES). Haz esto, y nada mas:

1. Comprueba, uno por uno, que cada hallazgo pendiente de tu tabla de abajo
   queda resuelto por el diff de esta ronda (los marcados `corregido` tambien:
   verificalo, no lo des por bueno). Para un CRITICO o IMPORTANTE, reproduce el
   fallo original y comprueba que ya no ocurre; puedes leer el repo entero si la
   causa no esta en el diff.
2. Ejecuta la suite (o el comando de verificacion del proyecto) sobre el commit
   revisado y di el resultado: verificar sin ejecutar no vale. Si esta peticion
   ya trae la verificacion de la ronda en verde para ese mismo commit, no la
   repitas: cita ese resultado y corre solo los tests de lo que verificas.
3. Busca en el diff de esta ronda el fallo que la correccion abre: es justo
   donde se cuelan los fallos nuevos. Si encuentras uno, construye el caso que
   lo rompe antes de reportarlo.

Solo abre un hallazgo NUEVO si es CRITICO o si lo introduce la propia correccion
(algo que el diff de esta ronda rompe). Lo demas que veas fuera de eso va como
nota al final del informe, no en la tabla: no abre otra ronda.

Clasifica cada hallazgo como
CRITICO (perdida de datos, corrupcion de estado, el comando hace lo
contrario de lo que dice), IMPORTANTE (comportamiento incorrecto en un
caso real, no de borde) o MENOR (todo lo demas). Un "sin hallazgos"
explicito tambien vale; inventar hallazgos, no. En la tabla, cada hallazgo pendiente que ya este
resuelto va como `corregido`; el que no, `abierto`. Vuelca tu salida en el
informe de esta ronda (informe-revision-2-code-quality-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-202a/tarea.md
- tareas/03-en-revision/TASK-202a/planificacion/
- .gitattributes
- plugin/skills/angular-vue-reviewer/SKILL.md
- plugin/skills/code-quality-reviewer/SKILL.md
- plugin/skills/csharp-autocad-ifc-reviewer/SKILL.md
- plugin/skills/java-spring-reviewer/SKILL.md
- plugin/skills/rust-wasm-reviewer/SKILL.md

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 3 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | .gitattributes; plugin/skills/*-reviewer/SKILL.md | informe-revision-1-code-quality-reviewer.md |

## Commits a revisar (git log ad8bcf96147a2b97c78be30e3c20d034fd7826ce..HEAD)

````
ef022b24 chore(TASK-202a): autorrevision ronda 2
fc5e3bfc fix(TASK-202a): skills en LF y prosa adaptada sin referencias rotas
d817719e chore(TASK-202a): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff ad8bcf96147a2b97c78be30e3c20d034fd7826ce..HEAD)

````diff
diff --git a/.gitattributes b/.gitattributes
index 0fde906b..b2366d72 100644
--- a/.gitattributes
+++ b/.gitattributes
@@ -30,3 +30,6 @@ plugin/bin/*.cmd text eol=crlf
 # Paridad con la PoC de F1-17 (TASK-126): generar-paridad.py --comprobar
 # compara el fixture byte a byte con lo que genera.
 crates/tc2/tests/fixtures/estimacion/* text eol=lf
+# Skills del plugin (TASK-202a): tests/plugin.rs y la seleccion leen su
+# cabecera y su bloque yaml por lineas; sin CRLF de core.autocrlf.
+plugin/skills/** text eol=lf
diff --git a/plugin/skills/angular-vue-reviewer/SKILL.md b/plugin/skills/angular-vue-reviewer/SKILL.md
index 854cfe65..c1753fe9 100644
--- a/plugin/skills/angular-vue-reviewer/SKILL.md
+++ b/plugin/skills/angular-vue-reviewer/SKILL.md
@@ -9,9 +9,11 @@ Revisa el diff de una tarea que toca la capa de interfaz en Angular o Vue.
 **Lo revisa un agente que no implemento la tarea**: la independencia es el
 punto, no un formalismo.
 
-Lo comun a toda revision (la plantilla de cada hallazgo, las severidades,
-las rondas, el veredicto y lo que un revisor no hace) llega en
-las instrucciones de la peticion (en la CI de TaskCode 2, `tc2 hallazgos instrucciones`). Aqui queda lo propio de
+Lo comun a toda revision llega con la peticion. En la CI de TaskCode 2 es
+el prompt que arma `tc2 hallazgos`: el contexto de la revision, el informe
+de verificacion, los hallazgos abiertos de la ronda anterior, el diff de
+tus rutas y como devolver los hallazgos (forma, severidades, Regla 4D y
+rondas, en `tc2 hallazgos instrucciones`). Aqui queda lo propio de
 Angular y Vue.
 
 ## Que recibe este revisor y que no
@@ -23,7 +25,7 @@ la base de datos van a su propio revisor, en paralelo. Este revisor no
 opina sobre el endpoint, solo sobre como el frontend lo consume.
 
 Si para juzgar un cambio hace falta mas contexto (el componente padre, el store que se lee, el tipo de la respuesta), leelo y
-anotalo como dicen las instrucciones de la peticion sobre lo que se lee, en vez de dar por hecho lo que
+anotalo en el informe, en vez de dar por hecho lo que
 no se ve. Leer el proyecto entero "por si acaso" no es revisar mejor.
 
 Si el diff toca tantos dominios distintos que fragmentarlo deja de tener
@@ -75,8 +77,7 @@ ejercita la vista.
    solo el servidor de desarrollo. Muchos errores de tipado solo salen ahi.
    Si no compila, ahi acaba la revision.
 4. **Correr la suite entera antes de tocar nada**, para tener la linea base.
-   Una sola vez por ronda, sin repetir la que ya trae la peticion
-   (las instrucciones de la peticion).
+   Una sola vez por ronda, sin repetir la que ya trae la peticion.
 5. **Levantar la aplicacion y ejercitar la vista de verdad**, con el
    navegador, entrando y saliendo de la ruta y con datos que se parezcan a
    los reales en volumen.
@@ -200,8 +201,7 @@ se revierte el cambio.
 
 ### Regla 4D en Angular y Vue
 
-La definicion y la severidad, en la Regla 4D de las instrucciones de la peticion; los patrones de
-duplicacion, en duplicacion.md. Aqui:
+La definicion y la severidad, en la Regla 4D de la peticion. Aqui:
 
 - Duplicacion: un composable `useFetchUsuarios` copiado de `useFetchPedidos`
   cambiando la URL, en vez de un `useFetch(url)`.
@@ -256,8 +256,8 @@ contrario de lo que dice:
 
 ## Estructura del informe
 
-Se rellena el formato que piden las instrucciones de la peticion (cabecera, tabla de
-hallazgos, Regla 4D y lecturas fuera del contexto), como dicen las instrucciones de la peticion, con `angular-vue-reviewer` en `- Revisor:`. Este revisor anade, despues
+Se rellena el formato que pide la peticion (cabecera, tabla de
+hallazgos, Regla 4D y lecturas fuera del contexto), con `angular-vue-reviewer` en `- Revisor:`. Este revisor anade, despues
 de `## Hallazgos`:
 
 - `## Alcance`: los ficheros del diff que casaron con los patrones.
@@ -269,7 +269,7 @@ de `## Hallazgos`:
 
 ## Lo que esta skill no hace
 
-Ademas de lo que ningun revisor hace (ver las instrucciones de la peticion):
+Ademas de lo que ningun revisor hace (ver la peticion):
 
 - **No es una revision de estetica.** Se revisa comportamiento,
   accesibilidad y contratos, no si el color gusta ni si el espaciado
diff --git a/plugin/skills/code-quality-reviewer/SKILL.md b/plugin/skills/code-quality-reviewer/SKILL.md
index 0d72c111..f74c1ac9 100644
--- a/plugin/skills/code-quality-reviewer/SKILL.md
+++ b/plugin/skills/code-quality-reviewer/SKILL.md
@@ -13,12 +13,13 @@ minimo que **todo** cambio tiene que superar.
 El objetivo no es opinar sobre el diff: es **encontrar el caso que lo rompe y
 demostrarlo**.
 
-Lee solo lo que la seccion `## Contexto permitido` de tu peticion lista (ver
-"Lo que lees" en las instrucciones de la peticion).
+Lee solo lo que la seccion `## Contexto permitido` de tu peticion lista.
 
-Lo comun a toda revision (la plantilla de cada hallazgo, las severidades,
-las rondas, el veredicto y lo que un revisor no hace) llega en
-las instrucciones de la peticion (en la CI de TaskCode 2, `tc2 hallazgos instrucciones`). Aqui queda lo propio del
+Lo comun a toda revision llega con la peticion. En la CI de TaskCode 2 es
+el prompt que arma `tc2 hallazgos`: el contexto de la revision, el informe
+de verificacion, los hallazgos abiertos de la ronda anterior, el diff de
+tus rutas y como devolver los hallazgos (forma, severidades, Regla 4D y
+rondas, en `tc2 hallazgos instrucciones`). Aqui queda lo propio del
 pase generico.
 
 ## Cuando aplica
@@ -61,7 +62,7 @@ informe que llegaste por exceso de dominios.
 ## Antes de revisar: la puerta determinista
 
 Build, linter y la suite entera, con los comandos que use el proyecto, en el
-orden y con las reglas de las instrucciones de la peticion. Si la puerta esta en rojo, la revision
+orden y con las reglas de la peticion. Si la puerta esta en rojo, la revision
 no empieza.
 
 ## Como se revisa: reproducir, no leer
@@ -77,8 +78,7 @@ ejecutando:
 2. **Correr la suite entera uno mismo** y anotar el resultado real: cuantos
    tests, cuantos fallan, cuales. "Los tests pasan" sin haberlos corrido no
    vale, y `exit 0` no prueba que ocurriera nada — hay que comprobar el hecho.
-   Una sola vez por ronda, sin repetir la que ya trae la peticion
-   (las instrucciones de la peticion); corre solo
+   Una sola vez por ronda, sin repetir la que ya trae la peticion; corre solo
    los tests de lo que revisas.
 3. **Mutar**: romper a proposito la linea que el diff dice proteger y
    comprobar que algun test se pone rojo. Si sigue verde, no hay red de
@@ -221,8 +221,7 @@ salida de otro proceso.
 
 ### 8. Regla 4D
 
-La definicion y la severidad, en la Regla 4D de las instrucciones de la peticion; los patrones de
-duplicacion, en duplicacion.md. En un pase
+La definicion y la severidad, en la Regla 4D de la peticion. En un pase
 generico:
 
 - Duplicacion: una funcion de parseo de argumentos nueva junto a la que ya
@@ -281,10 +280,10 @@ funciones.
 
 ## El informe
 
-Se rellena el formato que piden las instrucciones de la peticion (cabecera, tabla de
-hallazgos, Regla 4D y lecturas fuera del contexto), como dicen las instrucciones de la peticion, con `code-quality-reviewer` en `- Revisor:`.
+Se rellena el formato que pide la peticion (cabecera, tabla de
+hallazgos, Regla 4D y lecturas fuera del contexto), con `code-quality-reviewer` en `- Revisor:`.
 
 ## Lo que esta skill NO hace
 
-Lo que ningun revisor hace esta en las instrucciones de la peticion; el pase generico no anade nada
+Lo que ningun revisor hace esta en la peticion; el pase generico no anade nada
 propio.
diff --git a/plugin/skills/csharp-autocad-ifc-reviewer/SKILL.md b/plugin/skills/csharp-autocad-ifc-reviewer/SKILL.md
index d86e4d03..9e55bb89 100644
--- a/plugin/skills/csharp-autocad-ifc-reviewer/SKILL.md
+++ b/plugin/skills/csharp-autocad-ifc-reviewer/SKILL.md
@@ -9,9 +9,11 @@ Revisa el trabajo de **otro** agente sobre codigo C# que habla con la API de
 AutoCAD, con un modelo IFC, o con los dos. El objetivo no es opinar sobre el
 diff: es **encontrar el caso que lo rompe y demostrarlo**.
 
-Lo comun a toda revision (la plantilla de cada hallazgo, las severidades,
-las rondas, el veredicto y lo que un revisor no hace) llega en
-las instrucciones de la peticion (en la CI de TaskCode 2, `tc2 hallazgos instrucciones`). Aqui queda lo propio de
+Lo comun a toda revision llega con la peticion. En la CI de TaskCode 2 es
+el prompt que arma `tc2 hallazgos`: el contexto de la revision, el informe
+de verificacion, los hallazgos abiertos de la ronda anterior, el diff de
+tus rutas y como devolver los hallazgos (forma, severidades, Regla 4D y
+rondas, en `tc2 hallazgos instrucciones`). Aqui queda lo propio de
 C# sobre AutoCAD e IFC.
 
 ## Cuando aplica
@@ -51,13 +53,12 @@ va a tener. La regla en ese caso:
 
 Si el diff toca ademas otros dominios, cada revisor recibe **solo la parte que
 casa con su patron**. No leas el resto del diff por comodidad; solo si un
-hallazgo concreto lo necesita para sostenerse, y anotalo como dicen las instrucciones de la
-peticion sobre lo que se lee.
+hallazgo concreto lo necesita para sostenerse, y anotalo en el informe.
 
 ## Antes de revisar: la puerta determinista
 
 La revision **no empieza** hasta que pasan, en este orden (las reglas de la
-puerta estan en las instrucciones de la peticion):
+puerta estan en la peticion):
 
 1. **Build** (`dotnet build` / la solucion completa, en Release si el proyecto
    lo usa).
@@ -81,8 +82,7 @@ ejecutando:
    siempre, **y otra vez tras cada cambio de rama dentro del mismo clon**.
 2. **Correr la suite entera uno mismo**, y anotar el resultado real (numero de
    tests, fallos, tiempo). "Los tests pasan" sin haberlos corrido no vale.
-   Una sola vez por ronda, sin repetir la que ya trae la peticion
-   (las instrucciones de la peticion).
+   Una sola vez por ronda, sin repetir la que ya trae la peticion.
 3. **Mutar las protecciones**: romper a proposito la linea que el diff dice
    proteger (el `Commit()`, la comprobacion de `IsErased`, el
    `CultureInfo.InvariantCulture`, el factor de unidades) y comprobar que
@@ -208,8 +208,7 @@ Reproducciones baratas que este dominio agradece:
 
 ### Regla 4D en C#, AutoCAD e IFC
 
-La definicion y la severidad, en la Regla 4D de las instrucciones de la peticion; los patrones de
-duplicacion, en duplicacion.md. Aqui:
+La definicion y la severidad, en la Regla 4D de la peticion. Aqui:
 
 - Duplicacion: dos metodos que abren la `Transaction` y recorren el
   `BlockTableRecord` igual, cambiando solo el filtro de entidad.
@@ -270,9 +269,9 @@ decirlo.
 
 ## El informe
 
-Se rellena el formato que piden las instrucciones de la peticion (cabecera, tabla de
-hallazgos, Regla 4D y lecturas fuera del contexto), como dicen las instrucciones de la peticion, con `csharp-autocad-ifc-reviewer` en `- Revisor:`.
+Se rellena el formato que pide la peticion (cabecera, tabla de
+hallazgos, Regla 4D y lecturas fuera del contexto), con `csharp-autocad-ifc-reviewer` en `- Revisor:`.
 
 ## Lo que esta skill NO hace
 
-Lo que ningun revisor hace esta en las instrucciones de la peticion; este no anade nada propio.
+Lo que ningun revisor hace esta en la peticion; este no anade nada propio.
diff --git a/plugin/skills/java-spring-reviewer/SKILL.md b/plugin/skills/java-spring-reviewer/SKILL.md
index c78a5d5b..f2793538 100644
--- a/plugin/skills/java-spring-reviewer/SKILL.md
+++ b/plugin/skills/java-spring-reviewer/SKILL.md
@@ -9,9 +9,11 @@ Revisa el diff de una tarea que toca codigo Java o Spring Boot. **Lo revisa
 un agente que no implemento la tarea**: la independencia es el punto, no un
 formalismo.
 
-Lo comun a toda revision (la plantilla de cada hallazgo, las severidades,
-las rondas, el veredicto y lo que un revisor no hace) llega en
-las instrucciones de la peticion (en la CI de TaskCode 2, `tc2 hallazgos instrucciones`). Aqui queda lo propio de
+Lo comun a toda revision llega con la peticion. En la CI de TaskCode 2 es
+el prompt que arma `tc2 hallazgos`: el contexto de la revision, el informe
+de verificacion, los hallazgos abiertos de la ronda anterior, el diff de
+tus rutas y como devolver los hallazgos (forma, severidades, Regla 4D y
+rondas, en `tc2 hallazgos instrucciones`). Aqui queda lo propio de
 Java y Spring.
 
 ## Que recibe este revisor y que no
@@ -22,7 +24,7 @@ que casa con los patrones de mas abajo**: los ficheros de frontend, de
 infraestructura o de otro lenguaje van a su propio revisor, en paralelo.
 
 Si para juzgar un cambio hace falta mas contexto (el fichero completo, la entidad que la consulta toca, el `pom.xml`), leelo y
-anotalo como dicen las instrucciones de la peticion sobre lo que se lee, en vez de dar por hecho lo que
+anotalo en el informe, en vez de dar por hecho lo que
 no se ve. Leer el proyecto entero "por si acaso" no es revisar mejor.
 
 Si el diff toca tantos dominios distintos que fragmentarlo deja de tener
@@ -58,8 +60,7 @@ caso que lo demuestra**, no cuando parece que podria pasar.
    revision: se reporta eso y nada mas.
 3. **Correr la suite entera antes de tocar nada**, para tener la linea base.
    Un test que ya estaba rojo antes del diff no es un hallazgo de esta
-   tarea, pero si es un dato que va en el informe. Una sola vez por ronda, sin repetir la que ya trae la peticion
-   (las instrucciones de la peticion).
+   tarea, pero si es un dato que va en el informe. Una sola vez por ronda, sin repetir la que ya trae la peticion.
 4. **Construir el caso que rompe.** Un test nuevo que falla contra la rama,
    o una llamada real contra la aplicacion levantada. Lo que no se ha
    ejecutado no se afirma.
@@ -149,8 +150,7 @@ revierte el cambio.
 
 ### Regla 4D en Java y Spring
 
-La definicion y la severidad, en la Regla 4D de las instrucciones de la peticion; los patrones de
-duplicacion, en duplicacion.md. Aqui:
+La definicion y la severidad, en la Regla 4D de la peticion. Aqui:
 
 - Duplicacion: dos `@Service` con el mismo mapeo DTO a entidad escrito a
   mano, en vez de un mapper comun.
@@ -196,8 +196,8 @@ contrario de lo que dice:
 
 ## Estructura del informe
 
-Se rellena el formato que piden las instrucciones de la peticion (cabecera, tabla de
-hallazgos, Regla 4D y lecturas fuera del contexto), como dicen las instrucciones de la peticion, con `java-spring-reviewer` en `- Revisor:`. Este revisor anade, despues
+Se rellena el formato que pide la peticion (cabecera, tabla de
+hallazgos, Regla 4D y lecturas fuera del contexto), con `java-spring-reviewer` en `- Revisor:`. Este revisor anade, despues
 de `## Hallazgos`:
 
 - `## Alcance`: los ficheros del diff que casaron con los patrones.
@@ -208,4 +208,4 @@ de `## Hallazgos`:
 
 ## Lo que esta skill no hace
 
-Lo que ningun revisor hace esta en las instrucciones de la peticion; este no anade nada propio.
+Lo que ningun revisor hace esta en la peticion; este no anade nada propio.
diff --git a/plugin/skills/rust-wasm-reviewer/SKILL.md b/plugin/skills/rust-wasm-reviewer/SKILL.md
index 3ea9ea21..c8983675 100644
--- a/plugin/skills/rust-wasm-reviewer/SKILL.md
+++ b/plugin/skills/rust-wasm-reviewer/SKILL.md
@@ -9,9 +9,11 @@ Revisa el diff de una tarea que toca codigo Rust, compilado a nativo, a
 WebAssembly o a los dos. **Lo revisa un agente que no implemento la
 tarea**: la independencia es el punto, no un formalismo.
 
-Lo comun a toda revision (la plantilla de cada hallazgo, las severidades,
-las rondas, el veredicto y lo que un revisor no hace) llega en
-las instrucciones de la peticion (en la CI de TaskCode 2, `tc2 hallazgos instrucciones`). Aqui queda lo propio de
+Lo comun a toda revision llega con la peticion. En la CI de TaskCode 2 es
+el prompt que arma `tc2 hallazgos`: el contexto de la revision, el informe
+de verificacion, los hallazgos abiertos de la ronda anterior, el diff de
+tus rutas y como devolver los hallazgos (forma, severidades, Regla 4D y
+rondas, en `tc2 hallazgos instrucciones`). Aqui queda lo propio de
 Rust y de WebAssembly.
 
 ## Que recibe este revisor y que no
@@ -26,7 +28,7 @@ que cuesta cruzarlo. No opina sobre como la vista pinta el resultado.
 
 Si para juzgar un cambio hace falta mas contexto (el `lib.rs` que reexporta el modulo, el tipo que cruza el limite, el
 llamador de JavaScript que lo usa, el `Cargo.toml` del workspace), leelo y
-anotalo como dicen las instrucciones de la peticion sobre lo que se lee, en vez de dar por hecho lo que
+anotalo en el informe, en vez de dar por hecho lo que
 no se ve. Leer el proyecto entero "por si acaso" no es revisar mejor.
 
 **Regla obligatoria del limite JS-WASM.** Si el diff cambia una firma
@@ -38,7 +40,7 @@ que el proyecto versione), y revisa los dos lados del contrato: que el
 llamador pasa lo que la firma espera, trata el error nuevo y libera lo que
 recibe. No es opcional: con el diff partido por dominios, nadie mas ve los
 dos lados a la vez. Anotalo en `## Lecturas fuera del contexto permitido`
-(que leiste y que encontraste, ver lo que dicen las instrucciones de la peticion sobre lo que se lee); si el llamador no existe en el repo (un paquete que
+(que leiste y que encontraste, anotalo en el informe); si el llamador no existe en el repo (un paquete que
 consume un tercero), dilo tambien ahi.
 
 Si el diff toca tantos dominios distintos que fragmentarlo deja de tener
@@ -98,8 +100,7 @@ cada llamada) casi nunca se ve leyendo: se ve ejecutando.
 4. **Correr la suite entera antes de tocar nada**, para tener la linea base:
    `cargo test --locked --workspace` (y los tests de WebAssembly con
    `wasm-pack test` o `wasm-bindgen-test-runner` si el proyecto los tiene).
-   Una sola vez por ronda, sin repetir la que ya trae la peticion
-   (las instrucciones de la peticion).
+   Una sola vez por ronda, sin repetir la que ya trae la peticion.
 5. **Construir el caso que rompe**, con datos que se parezcan a los reales:
    el fichero de entrada real del proyecto si lo hay, valores extremos
    (vacio, un elemento, NaN, infinito, coordenadas grandes, longitudes casi
@@ -240,8 +241,7 @@ mutacion.
 
 ### Regla 4D en Rust y WebAssembly
 
-La definicion y la severidad, en la Regla 4D de las instrucciones de la peticion; los patrones de
-duplicacion, en duplicacion.md. Aqui:
+La definicion y la severidad, en la Regla 4D de la peticion. Aqui:
 
 - Duplicacion: `area_f32` y `area_f64` copiadas, en vez de una generica sobre
   un trait numerico.
@@ -292,8 +292,8 @@ contrario de lo que dice:
 
 ## Estructura del informe
 
-Se rellena el formato que piden las instrucciones de la peticion (cabecera, tabla de
-hallazgos, Regla 4D y lecturas fuera del contexto), como dicen las instrucciones de la peticion, con `rust-wasm-reviewer` en `- Revisor:`. Este revisor anade, despues
+Se rellena el formato que pide la peticion (cabecera, tabla de
+hallazgos, Regla 4D y lecturas fuera del contexto), con `rust-wasm-reviewer` en `- Revisor:`. Este revisor anade, despues
 de `## Hallazgos`:
 
 - `## Alcance`: los ficheros del diff que casaron con los patrones, y el limite JS-WASM
@@ -308,7 +308,7 @@ de `## Hallazgos`:
 
 ## Lo que esta skill no hace
 
-Ademas de lo que ningun revisor hace (ver las instrucciones de la peticion):
+Ademas de lo que ningun revisor hace (ver la peticion):
 
 - **No es una revision de estilo.** Lo que `cargo fmt` arregla solo, o una
   preferencia entre dos formas idiomaticas equivalentes, no es un hallazgo.
````

## Excluido del diff (13 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff ad8bcf96147a2b97c78be30e3c20d034fd7826ce..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-202a/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-202a/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-202a/planificacion/brainstorm/peticion-brainstorm-testing-1.md      |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-202a/planificacion/brainstorm/peticion-unificador-1.md              |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-202a/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-202a/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-202a/planificacion/brainstorm/salida-brainstorm-testing-1.md        |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-202a/planificacion/plan-final.md                                    |    0
 tareas/03-en-revision/TASK-202a/revision/informe-revision-1-code-quality-reviewer.md                            |   28 ++
 tareas/03-en-revision/TASK-202a/revision/informe-revision-1-rust-wasm-reviewer.md                               |   28 ++
 tareas/03-en-revision/TASK-202a/revision/peticion-revision-1-code-quality-reviewer.md                           | 1892 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-202a/revision/peticion-revision-1-rust-wasm-reviewer.md                              |  236 ++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-202a/tarea.md                                                       |   13 +-
 13 files changed, 2194 insertions(+), 3 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

