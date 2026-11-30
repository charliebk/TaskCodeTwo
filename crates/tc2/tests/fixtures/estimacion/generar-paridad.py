"""Genera paridad-poc-f1-17.json (TASK-083, reconstruido en TASK-126).

Crea corpus de tareas terminadas en repos git temporales, los pasa por las
funciones de la PoC de F1-17 (`tareas/04-terminadas/TASK-075/poc/poc-f1-17.py`:
`git`, `Repo`, `leer_historico`, `muestras_agrupadas`, `estimar`, `real`) y
vuelca el corpus (textos de `tarea.md` y `git log`) con los valores
esperados. Cada commit lleva autor y fechas fijos: los SHA del `log` salen
siempre iguales y el fichero tambien, byte a byte.

Uso (desde cualquier carpeta; `cargo test` no necesita Python):
    python -I -B generar-paridad.py               # reescribe el fixture
    python -I -B generar-paridad.py --comprobar   # 0 si es igual, 1 si no

La carpeta de trabajo (`%LOCALAPPDATA%/pruebas-claude/TaskCodeTwo/
paridad-f1-17`, o la de temporales si no hay `LOCALAPPDATA`) se borra al
empezar y al terminar.
"""
import importlib.util
import json
import os
import shutil
import stat
import sys
import tempfile
from datetime import datetime, timezone
from pathlib import Path

AQUI = Path(__file__).resolve().parent
FIXTURE = AQUI / "paridad-poc-f1-17.json"
RAIZ = AQUI.parents[4]
POC = RAIZ / "tareas" / "04-terminadas" / "TASK-075" / "poc" / "poc-f1-17.py"
TRABAJO = Path(os.environ.get("LOCALAPPDATA") or tempfile.gettempdir()) / "pruebas-claude" / "TaskCodeTwo" / "paridad-f1-17"

if not POC.is_file():
    raise SystemExit(f"no esta la PoC de F1-17 en {POC}")
spec = importlib.util.spec_from_file_location("poc", POC)
poc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(poc)

# Autor y configuracion del fixture: con otros, otros SHA.
QUIEN = ("Prueba", "prueba@example.com")
ENV = {"GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": os.devnull, "LC_ALL": "C"}


def borrar(p):
    def quitar_ro(f, ruta, _):
        os.chmod(ruta, stat.S_IWRITE)
        f(ruta)
    if p.exists():
        shutil.rmtree(p, onerror=quitar_ro)


def git(repo, *args, ts=None):
    """`poc.git` con el autor del fixture y, si se da `ts`, esa fecha."""
    env = dict(ENV)
    if ts is not None:
        env["GIT_AUTHOR_DATE"] = env["GIT_COMMITTER_DATE"] = f"@{ts} +0000"
    return poc.git(str(repo), *args, quien=QUIEN, env=env)[1]


def iso(ts):
    return datetime.fromtimestamp(ts, timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def dia(n):
    return int(datetime(2026, 10, 1, 9, 0, 0, tzinfo=timezone.utc).timestamp()) + n * 86400


def tarea_md(t, s):
    """tarea.md de formato 2 (forma de Tarea::escribir) de la tarea terminada `t` que empieza en `s`."""
    m = lambda x: s + x * 60
    trans = [(m(-10), "plan"), (m(-1), "approve"), (m(t.get("start", 0)), "start")]
    for p, r in t.get("pausas", []):
        trans.append((m(p), "pausa"))
        if r is not None:
            trans.append((m(r), "reanudar"))
    trans += [(m(x), "review") for x in t["reviews"]] + [(m(t["finish"]), "finish")]
    trans.sort()
    filas = "".join(f"| {iso(ts)} | {f} | automatico | persona | 0.16.1 |\n" for ts, f in trans)
    coste = "".join(f"| {iso(m(x))} | implementacion | sesion:s | 1 | 1 | 1 | 1 | 0 | 1000 | - | - |\n"
                    for x in t.get("coste", []))
    crit = "".join(f"- [x] C{k + 1}: criterio {k + 1}\n" for k in range(t.get("criterios", 2)))
    compl = f"\"{t['complejidad']}\"" if t.get("complejidad") else "null"
    carril = f"\"{t['carril']}\"" if t.get("carril") else "null"
    fecha = iso(s)[:10]
    n = t["n"]
    return (
        "---\nformato: 2\n"
        f"id: \"TASK-{n:03d}\"\ntitulo: \"Tarea {n}\"\ntipo: \"feature\"\nsprint: 1\netiquetas: []\n"
        f"complejidad: {compl}\ncarril: {carril}\nestado: \"terminada\"\nmotivo: null\nplan_aprobado: true\n"
        f"rama: \"feature/task-{n:03d}-tarea-{n}\"\nasignado_a: {{id: 7, login: \"ana\"}}\n"
        "roles:\n  diseno: {modelo: null, skills: [], regla: null}\n"
        "  implementacion: {modelo: \"sonnet\", skills: [], regla: null}\n"
        "  revision: {agente: \"general-purpose\", modelo: null, skills: [], regla: null}\n"
        "estimacion: null\ntokens_diseno: null\ntokens_implementacion: null\ntokens_revision: null\n"
        f"creado: \"{fecha}\"\nactualizado: \"{fecha}\"\ndependencias: []\n---\n"
        f"## Objetivo\n\n{t.get('objetivo', f'Objetivo de la tarea {n}.')}\n\n"
        f"## Criterios de aceptacion\n\n{crit}\n"
        "## Transiciones\n\n| fecha | fase | modo | decidido_por | version |\n|---|---|---|---|---|\n"
        f"{filas}\n"
        "## Coste\n\n| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |\n"
        f"|---|---|---|---|---|---|---|---|---|---|---|\n{coste}"
    )


def anadir(repo, rel, linea):
    with open(repo / rel, "a", encoding="utf-8", newline="\n") as f:
        f.write(linea)
    git(repo, "add", rel)


def generar(nombre, primer_dia, tareas, objetivos):
    repo = TRABAJO / nombre
    repo.mkdir(parents=True)
    git(repo, "init", "-q", "-b", "develop")
    anadir(repo, "README.md", "corpus\n")
    git(repo, "commit", "-q", "-m", "inicial", ts=dia(primer_dia) - 86400)
    textos = {}
    for k, t in enumerate(tareas):
        s = dia(primer_dia + k)
        m = lambda x: s + x * 60
        n = t["n"]
        rama = f"feature/task-{n:03d}-tarea-{n}"
        git(repo, "checkout", "-q", "-b", rama, "develop")
        for j, (x, asunto) in enumerate(t.get("rama", [])):
            anadir(repo, f"src-{n}.txt", f"{j}\n")
            git(repo, "commit", "-q", "-m", asunto, ts=m(x))
        git(repo, "checkout", "-q", "develop")
        for j, (x, asunto) in enumerate(t.get("develop", [])):
            anadir(repo, "notas.txt", f"{n}-{j}\n")
            git(repo, "commit", "-q", "-m", asunto, ts=m(x))
        if t.get("rama"):
            git(repo, "merge", "-q", "--no-ff", rama, "-m", f"merge(feature): {rama} -> develop", ts=m(t["merge"]))
        clave = f"TASK-{n:03d}/tarea.md"
        textos[clave] = tarea_md(t, s)
        (repo / "tareas" / "04-terminadas" / f"TASK-{n:03d}").mkdir(parents=True)
        anadir(repo, f"tareas/04-terminadas/{clave}", textos[clave])
        git(repo, "commit", "-q", "-m", f"chore(TASK-{n:03d}): tarea terminada y artefactos de cierre",
            ts=m(t["finish"]) + 60)
    fijo = git(repo, "rev-parse", "HEAD").strip()
    log = git(repo, "log", "--format=%H%x1f%P%x1f%ct%x1f%s", "develop")
    r = poc.Repo(nombre, str(repo), fijo)
    try:
        muestras, descartes, filas_malas = poc.leer_historico(r)
    finally:
        r.cerrar()
    # D5a de TASK-083: el carril es el declarado (la PoC lo sacaba del diff).
    for mu in muestras:
        fm = poc.frontmatter(textos[f"{mu['id']}/tarea.md"])
        mu["carril"] = fm.get("carril") if fm.get("carril") not in (None, "", "null") else None
    agrupadas = poc.muestras_agrupadas(muestras)
    reales = {}
    for mu in muestras:
        rm = poc.real(mu)
        reales[mu["id"]] = {k: rm[k] for k in poc.FASES}
    grupos = [{"id": g["id"], "miembros": g["miembros"], **{k: g["real"][k] for k in poc.FASES + ["total"]}}
              for g in agrupadas]
    estimaciones = []
    for obj in objetivos:
        e = poc.estimar(obj, agrupadas, [], niveles=poc.NIVELES[:4])
        if e is None:
            estimaciones.append({"objetivo": obj, "nivel": "sin-datos", "n": len(agrupadas)})
        else:
            estimaciones.append({"objetivo": obj, "nivel": e["nivel"], "n": e["n"],
                                 **{k: list(e[k]) for k in poc.FASES + ["total"]}})
    return {"nombre": nombre, "log": log, "tareas": textos, "reales": reales, "grupos": grupos,
            "descartes": {k: sorted(v) for k, v in descartes.items()}, "filas_malas": filas_malas,
            "estimaciones": estimaciones}


FM = {"carril": "funcionalidad", "complejidad": "media", "criterios": 2}

C2 = [
    dict(n=1, **FM, rama=[(5, "feat: a"), (10, "feat(TASK-001): b")], reviews=[12], merge=18, finish=20, coste=[12, 15]),
    dict(n=2, **FM, rama=[(10, "x"), (20, "y")], reviews=[25, 40], merge=45, finish=48, coste=[25, 38]),
    dict(n=3, **FM, rama=[(15, "x")], develop=[(29, "docs(task-3): nota")], reviews=[33], merge=40, finish=45, coste=[33]),
    dict(n=4, **FM, rama=[(10, "x"), (65, "y")], reviews=[70], merge=75, finish=80),
    dict(n=5, **FM, pausas=[(5, 65)], rama=[(70, "x")], reviews=[80], merge=85, finish=90),
    dict(n=6, **FM, rama=[(20, "x"), (40, "y")], reviews=[50, 70, 75], merge=85, finish=90, coste=[50, 72]),
    # duracion negativa: la review antes del start
    dict(n=7, **FM, start=60, rama=[(70, "x")], reviews=[30], merge=85, finish=90),
]

CASCADA = [
    dict(n=1, **FM, rama=[(10, "x")], reviews=[20], merge=25, finish=30),
    dict(n=2, **FM, rama=[(15, "x")], reviews=[30, 50], merge=55, finish=60),
    dict(n=3, **FM, rama=[(25, "x"), (40, "y")], reviews=[45], merge=50, finish=55),
    dict(n=4, **FM, rama=[(30, "x")], reviews=[60], merge=65, finish=70),
    dict(n=5, carril="funcionalidad", complejidad="alta", criterios=2, rama=[(50, "x")], reviews=[90], merge=95, finish=99),
    dict(n=6, carril="fix", complejidad="media", criterios=2, rama=[(5, "x")], reviews=[8], merge=10, finish=12),
]

SIN_DATOS = [
    dict(n=1, **FM, rama=[(10, "x")], reviews=[20], merge=25, finish=30),
    dict(n=2, **FM, rama=[(15, "x")], reviews=[30], merge=35, finish=40),
    dict(n=3, **FM, rama=[(20, "x")], reviews=[40], merge=45, finish=50),
]

TROCEO = [
    dict(n=1, **FM, rama=[(10, "x")], reviews=[20], merge=25, finish=30),
    dict(n=2, **FM, rama=[(15, "x")], reviews=[30], merge=35, finish=40),
    dict(n=3, **dict(FM, criterios=5), rama=[(20, "x")], reviews=[40], merge=45, finish=50),
    dict(n=4, **FM, rama=[(25, "x")], reviews=[50], merge=55, finish=60),
    dict(n=5, **FM, rama=[(30, "x"), (100, "y")], reviews=[110], merge=115, finish=120),
    dict(n=6, **FM, objetivo="Segunda parte de TASK-005: lo que falto.", rama=[(12, "x")], reviews=[24], merge=28,
         finish=30),
]

OBJ = dict(carril="funcionalidad", complejidad="media", criterios=2)


def caso_c1():
    """C1: start 10:00, commit 10:20, pausa 10:30, reanudar 11:30, commit 11:40, review 13:00 y 13:30,
    finish 13:40; y la misma sin el commit de las 11:40."""
    b = int(datetime(2026, 11, 17, 0, 0, 0, tzinfo=timezone.utc).timestamp())
    h = lambda hh, mm: b + hh * 3600 + mm * 60
    trans = [(h(10, 0), "start"), (h(10, 30), "pausa"), (h(11, 30), "reanudar"), (h(13, 0), "review"),
             (h(13, 30), "review"), (h(13, 40), "finish")]
    out = []
    for nombre, commits in [("con-commit-1140", [h(10, 20), h(11, 40)]), ("sin-commit-1140", [h(10, 20)])]:
        m = {"trans": trans, "commits": commits, "coste": [], "start": h(10, 0), "finish": h(13, 40),
             "reviews": [h(13, 0), h(13, 30)]}
        out.append({"nombre": nombre, "transiciones": [[iso(t), f] for t, f in trans],
                    "commits": [iso(c) for c in commits], **poc.real(m)})
    return out


def contenido():
    """Los bytes del fixture: JSON con indentacion 1, claves ordenadas y LF."""
    borrar(TRABAJO)
    TRABAJO.mkdir(parents=True)
    try:
        datos = {
            "umbral": poc.UMBRAL, "n_min": poc.N_MIN, "pct": poc.PCT,
            "corpus": [
                generar("c2", 0, C2, [OBJ]),
                generar("cascada", 20, CASCADA, [OBJ, dict(OBJ, carril="fix"), dict(OBJ, carril=None)]),
                generar("sin-datos", 40, SIN_DATOS, [OBJ]),
                generar("troceo", 60, TROCEO, [OBJ]),
            ],
            "c1": caso_c1(),
        }
    finally:
        borrar(TRABAJO)
    return (json.dumps(datos, ensure_ascii=False, indent=1, sort_keys=True) + "\n").encode("utf-8")


def main(args):
    if args not in ([], ["--comprobar"]):
        raise SystemExit("uso: python -I -B generar-paridad.py [--comprobar]")
    nuevo = contenido()
    if args:
        igual = FIXTURE.read_bytes() == nuevo
        print(f"{FIXTURE.name}: {'igual' if igual else 'DISTINTO'}")
        return 0 if igual else 1
    FIXTURE.write_bytes(nuevo)
    print(f"{FIXTURE.name}: escrito")
    return 0


sys.exit(main(sys.argv[1:]))
