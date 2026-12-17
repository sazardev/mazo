# Mazo — Roadmap de implementación

> Fecha: 2026-12-17 · Estado: **F0 completada**; siguiente: F1 (diseñada, lista para implementar).
> Binario: `mazo` · Repo: `sazardev/mazo` · Config de proyecto: `mazo.yaml` · Lock: `mazo.lock` (F2).
> Plan de ingeniería vivo: la tabla de §2 y los checklists de cada fase reflejan el avance real.

---

## 1. Producto y decisiones cerradas

**Mazo** es un CLI en Rust, offline-first, que lee `mazo.yaml` y le entrega a un agente (o a una persona) lo justo para trabajar con un stack: herramientas, comandos, reglas y documentación, con el mínimo de tokens. Cada stack es un **pack** (una carta); el proyecto elige qué cartas usa.

Decisiones ya tomadas con el usuario:

| Tema | Decisión |
|---|---|
| Nombre | `mazo` (libre en crates.io) → binario `mazo`, archivo `mazo.yaml`, lock `mazo.lock` |
| Primera entrega | Solo **F0 (núcleo)**; F1–F3 se implementan después |
| Entrega a agentes (rumbo) | AGENTS.md + skills + MCP |
| Herramientas faltantes (rumbo) | Detectar **e instalar** (`doctor` + `install`) |
| Actualización (rumbo) | Registry git + lockfile + `update`/`outdated` |
| Packs semilla F0 | `rust`, `flutter`, `typescript`, `postgres` (add-on) |

### 1.1 Principios de diseño

1. **Offline-first.** Solo `update`/`outdated` (F2) tocan la red. `brief`, `docs`, `validate`, `run`, `sync --check` funcionan sin red.
2. **Divulgación progresiva.** `brief` (índice) → `docs` (temas + summaries) → `docs <pack>/<tema>` (un tema). Nunca se imprime documentación que el agente no pidió.
3. **Salida determinista.** Mismo input → mismos bytes. Orden estable, sin timestamps ni rutas absolutas en la salida, sin colores nunca (TTY o no), sin tablas decorativas.
4. **Errores accionables.** Cada error: código estable, archivo + ruta del campo, mensaje en una línea y `help:` opcional cuando hay arreglo claro.
5. **Guardarraíles de tokens.** Límites de longitud/cantidad en packs (título, descripción, summary, reglas, nº de temas) validados como errores; presupuesto de líneas para el bloque AGENTS.md (F2).
6. **Un solo binario.** Sin daemon, sin runtime, sin base de datos. Packs embebidos con `include_dir!`.
7. **Sin secretos.** `mazo` no lee ni escribe secretos; los valores sensibles van por variables de entorno del shell (`${DATABASE_URL:?…}`), no en `mazo.yaml` ni en `brief`.
8. **Archivos del usuario intactos.** Solo se escriben archivos gestionados (bloque con marcadores en AGENTS.md, skills con manifiesto, `mazo.lock`, `mazo.yaml` en `init`) y siempre con escritura atómica (tmp + rename).
9. **Unix-first.** `sh -c` para recetas; Windows fuera de alcance (error claro).
10. **Dependencias mínimas y justificadas.** Cada crate nuevo se anota en §3.3.

### 1.2 Convenciones

- **Idioma:** todo lo que ve el agente y la CLI (packs, docs, `--help`, errores, salidas) va en **inglés**. La conversación con el usuario y este roadmap van en español. `agent.lang` existe en el esquema y en F0 solo acepta `en` (i18n en backlog).
- **Exit codes:** `0` ok · `1` error de validación/lógica/búsqueda · `2` error de uso (clap) · en `run` (F1) se propaga el del comando hijo.
- **Streams:** datos por stdout; errores, diagnósticos y notas por stderr. `BrokenPipe` (p. ej. `mazo brief | head`) → salida silenciosa con código 0.
- **Fin de línea:** todas las salidas humanas terminan en `\n`; sin espacios al final de línea; sin líneas en blanco decorativas (solo separadores necesarios).
- **Versionado:** crate `0.1.0` en F0, `0.2.0` en F1, `0.3.0` en F2, `0.4.0` en F3. Packs con semver `MAJOR.MINOR.PATCH`; romper el esquema de pack o el significado de un campo = bump de major.
- **IDs:** `^[a-z][a-z0-9]*(-[a-z0-9]+)*$`, máximo 32 caracteres. Aplica a packs, temas, comandos y nombres de tool.
- **Git:** no hacer commits ni push sin que el usuario lo pida. `git init` solo si lo pide.

---

## 2. Mapa de fases

| Fase | Objetivo | Comandos que añade | Estado |
|---|---|---|---|
| **F0** | Núcleo: leer stack, validar, entregar contexto terse | `init`, `list`, `show`, `brief`, `docs`, `validate` | ✅ Completada (2026-12-17) |
| **F1** | Ejecución y salud: correr recetas compactando salida; detectar e instalar tools | `run`, `doctor`, `install` | ⏳ Siguiente |
| **F2** | Agentes, registry y actualización: lock, AGENTS.md + skills, git registry | `sync`, `update`, `outdated` | Diseñada |
| **F3** | MCP por stdio + config para agentes | `mcp`, `mcp-config` | Diseñada |
| F4+ | Backlog (§9) | `add`/`remove`, `search`, `detect`, etc. | Ideas |

Regla de oro: **ninguna fase empieza hasta que la anterior cumpla su Definition of Done y `fmt` + `clippy -D warnings` + `test` estén en verde.**

**Avance:** 1 de 4 fases completada (F0) · 25 %.

## 2.1 Estado de implementación (2026-12-17)

**F0 — Núcleo: ✅ completada.** Entregado y verificado:

- Crate `mazo` 0.1.0 (edition 2024, `unsafe_code = "forbid"`, clippy pedantic) con lib + bin.
- Modelo y validación de `mazo.yaml` y `pack.yaml` (serde + `serde-saphyr`), 20 códigos de diagnóstico estables.
- Registry embebido con 4 packs semilla: `rust`, `flutter`, `typescript`, `postgres` (docs en `packs/*/docs/`).
- Resolver determinista (orden de packs, overrides en su sitio, comandos locales al final, interpolación `{{vars.x}}`, reglas deduplicadas, merge de tools).
- Renderers puros para `list`, `show`, `brief`, `docs`, `validate` (+ `--json` en `list`/`show`/`validate`).
- CLI: `init`, `list`, `show`, `brief`, `docs`, `validate`; `--file` global; descubrimiento cwd → ancestros; salida sin color; broken pipe silencioso; exit codes 0/1/2.
- Tests: 67 unitarios + 22 de integración, 48 snapshots `insta`; smoke manual y release build (~2 MB, `brief` ~1.4 ms).
- Documentación: `README.md`, `AGENTS.md`, `docs/packs.md`, `docs/decisions.md`, este roadmap; CI en `.github/workflows/ci.yml`; licencia MIT OR Apache-2.0.

**Desviaciones respecto al plan original** (detalle en `docs/decisions.md`):

- Las variables de proyecto admiten `snake_case` además de kebab-case (`is_valid_var_name`); el resto de IDs siguen en kebab-case.
- `resolve(project, project_label, registry)` recibe la etiqueta del proyecto y devuelve los warnings en `ResolvedStack.warnings`.
- Los tests de integración usan `std::process::Command` + `tempfile` + `insta`; se retiraron `assert_cmd` y `predicates`.
- `mazo init` exige `--stacks` explícito; no hay valores por defecto.
- Los docs semilla no mencionan `mazo run` (aún no existe); F1 los actualizará.
- `Cargo.toml` permite tres lints de estilo de clippy pedantic (`missing_errors_doc`, `format_push_string`, `too_many_lines`).

---

## 3. Arquitectura

### 3.1 Árbol del repo (F0 implementado; F1–F3 planificados)

```
~/Projects/mazo/
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── .gitignore
├── AGENTS.md                  # guía compacta para agentes que trabajan en mazo
├── README.md                  # producto, quickstart, referencia de mazo.yaml y packs
├── docs/
│   ├── packs.md               # cómo autorizar packs (F0)
│   ├── agent-targets.md       # mapeo target → rutas y convenciones verificadas (F2)
│   └── decisions.md           # ADRs cortos (parser YAML, SDK MCP, etc.)
├── packs/                     # packs embebidos (fuente de verdad)
│   ├── rust/{pack.yaml,docs/*.md}
│   ├── flutter/{pack.yaml,docs/*.md}
│   ├── typescript/{pack.yaml,docs/*.md}
│   └── postgres/{pack.yaml,docs/*.md}
├── src/
│   ├── main.rs                # parsea CLI, ejecuta, mapea errores → exit code
│   ├── lib.rs                 # re-exports de módulos (lib para tests de integración)
│   ├── cli.rs                 # definición clap + dispatch
│   ├── issue.rs               # Issue, Severity, Failure y render de diagnósticos
│   ├── yaml.rs                # wrapper del parser YAML (único punto de acoplamiento)
│   ├── model/
│   │   ├── mod.rs
│   │   ├── pack.rs            # PackManifest, ToolSpec, CommandSpec, DocSpec, Category
│   │   ├── project.rs         # ProjectFile, AgentConfig, Overrides
│   │   ├── resolved.rs        # ResolvedStack, ResolvedCommand, ResolvedDoc, ResolvedTool
│   │   └── ids.rs             # validación de IDs
│   ├── registry.rs            # carga de packs embebidos (F2: + registry externo)
│   ├── resolve.rs             # merge de packs + proyecto, vars, overrides, conflictos
│   ├── render/
│   │   ├── mod.rs
│   │   ├── brief.rs
│   │   ├── docs.rs
│   │   ├── list.rs
│   │   ├── show.rs
│   │   └── validate.rs
│   ├── project.rs             # descubrimiento de mazo.yaml (cwd → ancestros, --file)
│   ├── init.rs                # generación de mazo.yaml
│   ├── run/                   # F1: exec, compact, escape
│   ├── doctor.rs              # F1
│   ├── install.rs             # F1
│   ├── lock.rs                # F2
│   ├── sync/                  # F2: targets, agents_md, skills, manifest, report
│   └── mcp/                   # F3: server, protocol, tools
└── tests/
    ├── cli_f0.rs              # integración F0 (std::process + insta)
    ├── cli_f1.rs … cli_f3.rs
    ├── fixtures/
    │   ├── project/           # mazo.yaml válido (rust + postgres)
    │   └── ...
    └── snapshots/             # insta
```

### 3.2 Módulos y dirección de dependencias

```
cli → { init, project, registry, resolve, render, run, doctor, install, lock, sync, mcp }
resolve → { model, registry, issue }
render  → { model, issue }          # funciones puras &ResolvedStack → String
registry → { model, yaml, issue }   # única fuente de I/O de packs
model   → { yaml, issue, ids }      # sin I/O
```

- `resolve` y `render` no escriben archivos ni leen entorno (todo se les pasa).
- `registry` en F0 solo lee packs embebidos; en F2 añade fuentes externas sin cambiar su interfaz pública (`Registry::load(&ProjectFile)`).
- Las recetas se ejecutan en `run/` (F1); nada más lanza procesos salvo `doctor`/`install` y `git` en `registry` (F2).
- Los errores de usuario son siempre `Failure { issues: Vec<Issue> }`; `main` los imprime y sale con 1. Un solo formato de error en todo el programa.

### 3.3 Dependencias

| Crate | Versión | Fase | Para qué |
|---|---|---|---|
| `clap` | 4, feature `derive` | F0 | CLI |
| `serde` | 1, feature `derive` | F0 | Esquema |
| `serde-saphyr` | 3 | F0 | Parser YAML elegido en F0.0; encapsulado en `src/yaml.rs` |
| `serde_json` | 1 | F0 | `--json` de `list`/`show`/`validate` (y `run` en F1) |
| `semver` | 1 | F0 | Validar `version` de packs y `VersionReq` de tools |
| `indexmap` | 2, feature `serde` | F0 | Mapas ordenados (vars, commands, overrides, tools) → salida determinista |
| `include_dir` | 0.7 | F0 | Embeber `packs/` en el binario |
| `thiserror` | 2 | F0 | Errores internos (I/O) |
| `tempfile`, `insta` | últimas estables | F0 (dev) | Fixtures temporales y snapshots (sin `assert_cmd`/`predicates`; ver `docs/decisions.md`) |
| `regex` | 1 | F1 (solo si hace falta) | Extracción de versión en `doctor`; preferible extractor manual sin dependencia |

Regla: verificar la versión estable actual al añadir cada crate y anotar en `docs/decisions.md` cualquier elección no obvia.

### 3.4 Flujo de datos F0

```
mazo.yaml ──parse+validate──▶ ProjectFile ─┐
                                            ├─▶ resolve() ─▶ ResolvedStack ─▶ render::* ─▶ stdout
packs embebidos ─load──▶ Registry ──────────┘         │
                                                      └─ errores ─▶ Vec<Issue> ─▶ stderr (exit 1)
```

---

## 4. Contratos de F0

### 4.1 `mazo.yaml`

```yaml
version: 1                  # obligatorio, entero == 1
stacks:                     # obligatorio, lista no vacía, sin duplicados
  - rust
  - postgres
vars:                       # opcional; mapa nombre -> string (minúsculas, dígitos, - o _)
  api_crate: api
agent:                      # opcional; se usa en F2, se valida ya
  targets: [opencode, claude, codex]   # enum: opencode | claude | codex; default: los tres
  budget: 120               # entero 20..=500; líneas máx. del bloque AGENTS.md; default 120
  lang: en                  # F0 solo "en"; default "en"
commands:                   # opcional; recetas locales del proyecto
  dev:
    desc: Run the API locally
    run: cargo run -p {{vars.api_crate}}
overrides:                  # opcional; reemplaza recetas de packs
  commands:
    test:
      run: cargo nextest run --workspace   # desc opcional; run opcional; al menos uno
```

- `#[serde(deny_unknown_fields)]` en todos los structs: campo desconocido = error `schema`.
- Todo comando (pack, local u override) es un objeto; no hay forma abreviada de tipo string.
- `overrides.commands.<id>` solo puede apuntar a un comando definido por algún pack seleccionado.
- Restricción de forma: `commands` local no puede usar un id que ya exista en un pack (error `command-collision`; para reemplazar se usa `overrides`).

### 4.2 `pack.yaml`

```yaml
id: rust                    # == nombre del directorio; ID válido
version: 1.2.0              # semver MAJOR.MINOR.PATCH
title: Rust                 # 1..=48 chars
category: language          # enum: language|backend|frontend|mobile|cli|tui|database|infra|tooling
description: Rust toolchain, cargo, lints, and tests.   # 1..=140 chars, una línea
tags: [cargo, clippy]       # opcional, <= 8, cada uno <= 24 chars
tools:                      # opcional; mapa nombre -> spec
  cargo:
    bin: cargo              # opcional; default = nombre de la clave
    version: ">=1.85"       # opcional; semver::VersionReq
    why: Build, test, lint, and analyze.   # obligatorio, <= 120 chars
    install:                # opcional; mapa manager -> comando exacto
      rustup: rustup toolchain install stable --component rustfmt clippy
      mise: mise use -g rust@stable
commands:                   # opcional; mapa id -> spec
  build:
    desc: Build the whole workspace.       # obligatorio, <= 100 chars
    run: cargo build --workspace --all-targets   # obligatorio, no vacío
rules:                      # opcional; <= 12 reglas, cada una <= 200 chars
  - Errors use thiserror; no unwrap/expect in production code.
docs:                       # opcional; <= 12 temas; ids únicos dentro del pack
  - id: errors              # ID válido
    summary: Error conventions and Result usage.   # obligatorio, <= 120 chars
    file: docs/errors.md    # XOR body; ruta relativa al dir del pack, sin escapar
  - id: checklist
    summary: Release checklist.
    body: |                 # markdown inline, no vacío
      - cargo fmt --all -- --check
```

- Estructura en disco: `packs/<id>/pack.yaml` + `docs/*.md` (solo `pack.yaml`, no `pack.yml`).
- Límites por pack (errores `schema`): tools ≤ 20, commands ≤ 30. `doc-large`: warning si un body supera 12 KiB.
- `file` no puede ser absoluto ni contener `..`; si no existe, vacío o no es UTF-8 → `doc-io`.
- IDs de pack reservados: ninguno en F0.

### 4.3 Algoritmo de resolución (orden exacto)

Entrada: `ProjectFile` + `Registry`. Salida: `ResolvedStack` o `Vec<Issue>` (todos los errores posibles, no fail-fast).

1. **Proyecto:** `version == 1`; `stacks` no vacía; ids de stack válidos y sin duplicados (`duplicate-stack`); nombres de `vars` válidos (`[a-z][a-z0-9]*([_-][a-z0-9]+)*`); ids de `commands` y `overrides.commands` válidos.
2. **Packs:** para cada stack en orden, buscar en registry; si falta → `unknown-pack` (help con la lista ordenada de packs disponibles). Cargar manifiesto + docs (los docs de packs no seleccionados no se leen).
3. **Overrides:** para cada id en `overrides.commands`: debe existir como comando en al menos uno de los packs seleccionados (`override-unknown`); debe tener `run` o `desc` (`override-empty`).
4. **Comandos:**
   - Recorrer packs en orden de `stacks`; recorrer `commands` en orden de declaración (gracias a `IndexMap`).
   - Si el id tiene override → se omite la definición del pack (el override se aplica una sola vez al final).
   - Si el id ya fue definido por otro pack sin override → `command-conflict` (nombra ambos packs; help: `add overrides.commands.<id> or rename one`).
   - `commands` del proyecto: si el id ya existe (pack, override o local) → `command-collision`.
   - Aplicar overrides: `run` reemplaza si viene, `desc` reemplaza si viene; `origin = "override"`.
   - Orden final de comandos: orden de packs (y dentro de cada uno, orden de declaración), luego overrides en el lugar del comando original, luego `commands` locales al final. Sin reordenar alfabéticamente.
5. **Interpolación de variables** en cada `run` final (también en overrides y comandos locales):
   - Sintaxis: `{{` ws `vars.` NOMBRE ws `}}` (ws opcional; `NOMBRE` es un nombre de variable válido). Se sustituye una sola pasada; el valor no se re-expande.
   - Variable no definida en `vars` → `unknown-var` (indica comando y variable; help: `define vars.<x> in mazo.yaml`).
   - Cualquier `{{` que no forme un placeholder válido → `bad-placeholder`.
   - `vars` definidas y no usadas por ningún `run` → warning `unused-var`.
6. **Docs:** índice con refs `pack/topic`, en orden de packs y de declaración. Alias corto = id de tema sin `pack/`; puede haber alias repetidos entre packs (el error de ambigüedad se produce al resolver `mazo docs <alias>`, no en `validate`). Duplicados dentro de un mismo pack → error de schema del pack.
7. **Reglas:** recorrer packs en orden; `trim`; deduplicar por igualdad exacta tras trim; preservar orden.
8. **Tools:** deduplicar por nombre; primera definición gana. Si otra difiere en cualquier campo → warning `tool-redeclared` (indica packs). Orden = primera aparición.
9. **Resultado:**

```rust
struct ResolvedStack {
    packs: Vec<ResolvedPack>,          // id, version, title, category, description
    vars: IndexMap<String, String>,    // aunque no se imprimen en brief
    tools: Vec<ResolvedTool>,          // name, bin, version: Option<VersionReq>, why, install, packs: Vec<String>
    commands: Vec<ResolvedCommand>,    // id, desc, run, origin: Origin (Pack(id) | Override | Project)
    rules: Vec<String>,
    docs: Vec<ResolvedDoc>,            // pack, topic, summary, body
}
```

`validate` corre exactamente este algoritmo y reporta todos los issues. `brief`, `docs`, etc. lo corren y, si hay errores, imprimen los issues y salen con 1.

### 4.4 Diagnósticos

```rust
struct Issue {
    severity: Severity,       // Error | Warning
    code: &'static str,       // tabla siguiente
    file: Option<String>,     // "mazo.yaml" | "builtin/rust/pack.yaml" | null
    path: Option<String>,     // "stacks[1]" | "commands.test" | "tools.cargo.version"
    message: String,          // una línea, inglés
    help: Option<String>,     // una línea opcional
}
```

Formato humano (stderr):

```
error[unknown-pack]: pack `rustx` is not one of the available packs (mazo.yaml: stacks[1])
  help: available packs: flutter, postgres, rust, typescript
```

- `file`/`path` entre paréntesis si existen. La línea/columna del parser YAML se añade a `message` como `mazo.yaml:12:3: …` cuando el parser la aporte (especialmente en `yaml-syntax`).
- Códigos F0:

| Código | Sev. | Cuándo |
|---|---|---|
| `yaml-syntax` | error | YAML inválido |
| `schema` | error | Tipo/forma inválida, campo desconocido, límite superado, ID/semver inválido, tema duplicado en un pack |
| `doc-io` | error | `file` de doc ausente, vacío, no UTF-8 o fuera del pack |
| `doc-large` | warning | Body de doc > 12 KiB |
| `unknown-pack` | error | Stack no existe en el registry |
| `duplicate-stack` | error | Stack repetido en `stacks` |
| `command-conflict` | error | Dos packs definen el mismo comando sin override |
| `override-unknown` | error | Override de comando inexistente |
| `override-empty` | error | Override sin `run` ni `desc` |
| `command-collision` | error | Comando local con id ya existente |
| `unknown-var` | error | `{{vars.x}}` no definida |
| `bad-placeholder` | error | `{{…}}` malformado en un `run` |
| `unused-var` | warning | Var definida y no usada |
| `tool-redeclared` | warning | Mismo tool con definición distinta en dos packs |
| `io` | error | No se pudo leer un archivo indicado |
| `project-not-found` | error | No hay `mazo.yaml` en cwd ni ancestros y no se pasó `--file` |
| `unknown-topic` / `ambiguous-topic` | error | Lookup de `docs` (no salen de `validate`) |
| `unknown-command` | error | Lookup de `run` (F1) |
| `lock-stale` | error | Lock no coincide con la resolución (F2) |

- Los códigos son API estable: tests los afirman; renombrar uno es breaking.

### 4.5 Formatos de salida F0

Sin ANSI, sin colores, sin blank lines decorativas. Alineación por columna con espacios (ancho = máximo del bloque, mínimo el del encabezado cuando exista).

**`mazo list [--installed] [--json]`** (packs embebidos, orden alfabético por `id`)

```
id         version  category  description
flutter    1.0.0    mobile    Flutter app conventions, analysis, and tests.
postgres   1.0.0    database  PostgreSQL schema, migrations, and query conventions.
rust       1.2.0    language  Rust toolchain, cargo, lints, and tests.
typescript 1.0.0    language  TypeScript strict mode, linting, and tests.
```

`--installed` exige proyecto y filtra a `stacks`. Sin `--installed`, `list` no necesita proyecto.

**`mazo show <pack> [--json]`** (no necesita proyecto; no imprime cuerpos de docs)

```
rust 1.2.0 · language · Rust
Rust toolchain, cargo, lints, and tests.
tags: cargo, clippy

tools (3):
  cargo         >=1.85  Build, test, lint, and analyze.
  rustfmt       -       Format Rust code.
  cargo-clippy  -       Lint with Clippy.

commands (5):
  build  Build the whole workspace.
  test   Run all workspace tests.
  ...

rules (4):
  - Errors use thiserror; no unwrap/expect in production code.
  ...

docs (3):
  errors    Error conventions and Result usage.
  testing   Where and how to write tests.
  ...
```

Secciones vacías se omiten. `-` cuando no hay requisito de versión. Blank lines solo entre secciones.

**`mazo brief`** (requiere proyecto; salida pensada para el agente; F0 muestra el comando real porque `run` aún no existe)

```
stack: rust, postgres
tools: cargo (>=1.85), rustfmt, cargo-clippy, psql (>=15)
commands:
  build      Build the whole workspace.  ->  cargo build --workspace --all-targets
  test       Run all workspace tests.  ->  cargo test --workspace
rules:
  - Errors use thiserror; no unwrap/expect in production code.
docs (mazo docs <pack>/<topic>):
  rust/errors      Error conventions and Result usage.
  postgres/migrations  Migration workflow and naming.
```

- Secciones `tools`, `commands`, `rules`, `docs` se omiten si están vacías.
- No se imprime la sección `vars` (los valores ya aparecen donde se usan; evita duplicar tokens y evita exponer valores no usados).
- `->` es ASCII literal.
- Presupuesto blando: el fixture de `tests/fixtures/project` debe caber en ≤ 30 líneas; un test lo fija.
- En F1, cuando exista `run`, las líneas de comando pasan a `  <id>  <desc>` bajo `commands (mazo run <id>):` y se elimina el `->` + comando (ver §6).

**`mazo docs [<ref>]`** (requiere proyecto)

- Sin `ref`: índice de temas de los packs seleccionados, orden de packs y declaración:

```
rust/errors          Error conventions and Result usage.
rust/testing         Where and how to write tests.
postgres/migrations  Migration workflow and naming.
```

- Con `ref` que contiene `/`: `pack/topic` exacto. Pack desconocido → `unknown-pack`; tema desconocido → `unknown-topic` con help `available topics: rust/errors, rust/testing, …`.
- Con `ref` sin `/`: alias. 0 coincidencias → `unknown-topic` con candidatos; 1 → se imprime; >1 → `ambiguous-topic` con help `use one of: rust/testing, postgres/testing`.
- Al imprimir: cuerpo del doc tal cual, con `trim_end` y un `\n` final; sin encabezados ni decoración añadida.
- Si el stack no tiene temas: stdout vacío y exit 0.

**`mazo validate [--json]`** (requiere proyecto salvo `--file`; usa descubrimiento)

- Sin issues: `ok: mazo.yaml (2 packs, 9 commands, 5 topics)` → exit 0.
- Con issues: primero cada warning/error formateado (§4.4), luego línea resumen:
  `1 error, 2 warnings (mazo.yaml)` → exit 1 si hay errores; exit 0 si solo warnings.
- El resumen final va a stderr junto con los issues (stdout vacío en modo humano con errores); en modo OK va a stdout.

### 4.6 Salidas `--json` F0

Siempre un único objeto JSON compacto (una línea) con `\n` final; sin pretty-print. `validate --json` sale con 1 si `ok: false`.

- `list --json`:
  `{"packs":[{"id":"rust","version":"1.2.0","title":"Rust","category":"language","description":"…","tags":["cargo"]}]}`
- `show <pack> --json`:
  `{"id":"rust","version":"1.2.0","title":"Rust","category":"language","description":"…","tags":[],"tools":[{"name":"cargo","bin":"cargo","version":">=1.85","why":"…","install":{"rustup":"…"}}],"commands":[{"id":"build","desc":"…","run":"…"}],"rules":["…"],"docs":[{"id":"errors","summary":"…"}]}`
- `validate --json`:
  `{"ok":true,"project":"mazo.yaml","packs":["rust","postgres"],"issues":[{"severity":"error","code":"unknown-pack","file":"mazo.yaml","path":"stacks[1]","message":"…","help":"…"}]}`
  (campos `file`/`path`/`help` se omiten si son `null`; en error de YAML, `packs: []`).

### 4.7 `mazo init`

```
mazo init --stacks rust,postgres [--file <path>] [--force]
```

- `--stacks` obligatorio (lista separada por comas; sin vacíos; sin duplicados; todos deben existir en el registry → si no, `unknown-pack` con disponibles). En F2+ puede omitirse si se añade detección (backlog).
- Destino: `--file` o `./mazo.yaml`. Si existe y no hay `--force` → `io` con help `use --force to overwrite`.
- Contenido (YAML canónico, 2 espacios, sin comentarios):

```yaml
version: 1
stacks:
  - rust
  - postgres
```

- También puede escribirse a mano un `agent:` o `vars:` etc.; `init` no los inventa.
- Salida (stdout): `created mazo.yaml (2 packs). Next: mazo validate && mazo brief`

### 4.8 Flags globales y descubrimiento de proyecto

- Flag global `--file <PATH>` (antes o después del subcomando): ruta explícita a `mazo.yaml`. Aplica a todo comando que necesite proyecto; en `init` es la ruta de salida.
- Sin `--file`: buscar `mazo.yaml` en cwd y luego en cada directorio padre hasta la raíz del sistema de archivos. Si no aparece → `project-not-found` con help `run 'mazo init --stacks <ids>' or pass --file <path>`.
- El directorio del proyecto es el directorio que contiene el `mazo.yaml` resuelto; en F1 será el cwd por defecto de `run`.
- Los paths que se imprimen (issues, `--check`, etc.) son relativos al cwd del usuario cuando sea posible; nunca absolutos en snapshots.

---

## 5. F0 — Núcleo, paso a paso (✅ completada)

> Objetivo: `mazo` instala, arranca un proyecto, valida y sirve contexto terse desde 4 packs embebidos. Sin red, sin ejecución de comandos, sin archivos generados.

**Progreso F0:** ✅ F0.0 · ✅ F0.1 · ✅ F0.2 · ✅ F0.3 · ✅ F0.4 · ✅ F0.5 · ✅ F0.6 · ✅ F0.7 · ✅ F0.8 · ✅ F0.9

### F0.0 — Spike: parser YAML (S) — ✅
**Objetivo:** eliminar el único riesgo técnico del núcleo antes de construir encima.
- En un scratch temporal (o en el repo tras F0.1, en `examples/spike_yaml.rs` que se borra al terminar): probar `serde-saphyr` y `serde_yaml_ng` con: structs `deny_unknown_fields`, `IndexMap`, error de campo desconocido (¿incluye ruta/línea?), YAML con `on:`/`no:` como claves y strings entre comillas, `|` multiline, `>=1.85` como string (¡debe ir entre comillas en los packs!), `1.0.0` como string (semver debe ser string).
- Elegir uno, justificar en `docs/decisions.md` (formato de error, mantenimiento, YAML 1.2 real).
- **DoD:** decisión escrita y reflejada en `Cargo.toml`; `src/yaml.rs` encapsula el parser con `pub fn from_str<T: DeserializeOwned>(s: &str) -> Result<T, …>` para poder cambiarlo sin tocar el resto.

### F0.1 — Scaffold del repo (S) — ✅
**Entregables:** `Cargo.toml`, `rust-toolchain.toml`, `.gitignore`, `src/main.rs`, `src/lib.rs`, `src/cli.rs` (solo `--version`/`--help`), `AGENTS.md` inicial, `README.md` esqueleto.
- `Cargo.toml`: `name = "mazo"`, `version = "0.1.0"`, `edition = "2024"`, `publish = false`, `license = "MIT OR Apache-2.0"` (ajustable si el usuario prefiere otra), `[lints.rust] unsafe_code = "forbid"`, `[lints.clippy] all = "warn"`, `pedantic = "warn"`, perfil release con `lto = true`, `codegen-units = 1`, `strip = true`, `panic = "abort"`.
- `rust-toolchain.toml`: `channel = "stable"`, components `rustfmt`, `clippy`.
- `AGENTS.md`: comandos de build/test/lint, mapa de módulos, invariantes (§1.1 resumidos), cómo añadir un pack.
- **Tests:** `cargo run -- --help` snapshot (insta o `assert_cmd`); `--version` imprime `mazo 0.1.0`.
- **DoD:** `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` en verde.

### F0.2 — `issue.rs`, `yaml.rs`, modelo y validación de esquema (M) — ✅
**Entregables:** `src/issue.rs`, `src/model/{mod,ids,project,pack,resolved}.rs`, `src/yaml.rs`.
- Implementar `Issue`, `Severity`, `Failure`, `type Result<T> = std::result::Result<T, Failure>` y helpers (`Issue::error(code, message)`, `.at(file, path)`, `.with_help(…)`).
- Structs de §4.1 y §4.2 con `deny_unknown_fields` (donde el parser lo permita con buenos mensajes) y `IndexMap` para todos los mapas. `Category`, `AgentTarget`, `Lang` como enums con `#[serde(rename_all = "kebab-case")]`.
- Validación semántica de esquema en `model::validate_project(&ProjectFile) -> Vec<Issue>` y `model::validate_manifest(&PackManifest) -> Vec<Issue>`: versión del proyecto, IDs, longitudes, límites, `semver::Version` / `VersionReq`, `agent.budget` 20..=500, `agent.lang == en`, reglas no vacías, docs con `file` XOR `body`, etc. (recolectar todos los issues, no parar en el primero).
- Resolución de `file` de docs: `pub fn resolve_doc_path(pack_dir, rel) -> Result<PathBuf, Issue>` que rechace absolutos y `..` (normalizar componentes).
- **Tests unitarios:** IDs válidos/inválidos; YAML mínimo válido; cada límite (tabla de casos); campo desconocido produce `schema` con path; `>=1.85` sin comillas falla como tipo (documentar en `docs/packs.md` que las versiones van entre comillas); multiline body; doc con `file` y `body` a la vez → error.
- **DoD:** `cargo test` con ≥ 15 casos de validación; `cargo clippy -D warnings` limpio.

### F0.3 — Registry embebido (S) — ✅
**Entregables:** `src/registry.rs`, `packs/` conectado con `include_dir!`.
- `static PACKS: Dir = include_dir!("$CARGO_MANIFEST_DIR/packs");`
- `Registry::builtin() -> Result<Registry, Failure>`: recorrer subdirectorios de `packs/` en orden alfabético; exigir `pack.yaml`; parsear y validar manifiesto (`file = "builtin/<id>/pack.yaml"`); exigir `manifest.id == dir name`; cargar cada doc (`file`) o `body` inline → `LoadedPack { manifest, docs: IndexMap<topic_id, String>, label }`.
- API: `Registry::builtin()`, `get(id) -> Option<&LoadedPack>`, `ids_sorted() -> Vec<&str>`, `iter_sorted()`.
- Errores de un pack embebido roto deben fallar con mensaje claro (no panic); test que carga el registry completo.
- **Tests:** registry carga 4 packs; ids == directorios; todo `file` referenciado existe; `ids_sorted()` ordenado.
- **DoD:** `cargo test` incluye el test `builtin_packs_are_valid` (se mantiene en todas las fases).

### F0.4 — Packs semilla (M, contenido) — ✅
**Entregables:** `packs/{rust,flutter,typescript,postgres}/{pack.yaml,docs/*.md}`, `docs/packs.md`.
- **Rust** (`language`): tools `cargo` (`>=1.85`, install `rustup`/`mise`), `rustfmt`, `cargo-clippy`; commands `build`, `check`, `test`, `lint`, `fmt` (check), `fmt-write`; docs `errors.md`, `testing.md`, `layout.md`; 4–5 reglas (thiserror, sin unwrap/expect en producción, orden fmt→clippy→test, edition 2024, tests unitarios junto al código).
- **Flutter** (`mobile`): tools `flutter` (`>=3.24`), install hints (`fvm`, `mise` si existe de verdad); commands `pub-get`, `analyze`, `test`, `format`; docs `testing.md`, `layout.md`; reglas (widgets pequeños, `const` donde aplique, `dart format` en CI, sin lógica en `build`).
- **TypeScript** (`language`): tools `node` (`>=22`), `pnpm` (`>=9`); commands `install`, `typecheck` (`pnpm exec tsc --noEmit`), `lint`, `format`, `test` (`pnpm exec vitest run`); docs `strict.md`, `testing.md`; reglas (`strict: true`, sin `any` injustificado, validar en bordes, etc.).
- **PostgreSQL** (`database`, add-on): tools `psql` (`>=15`, hints `apt`, `brew`, `mise`); commands `db-shell`, `db-tables`, `db-describe` usando `${DATABASE_URL:?DATABASE_URL is not set}` (sin vars de mazo: secretos por entorno); docs `migrations.md`, `query-review.md`; reglas (migraciones inmutables, índices para FKs, `EXPLAIN` antes de merges de queries calientes, etc.).
- **Procedimiento obligatorio:** verificar cada comando de tool/install y cada flag contra la documentación oficial o `--help` real antes de escribirlo; no inventar flags. Los comandos de los packs deben ser correctos para proyectos típicos; los proyectos ajustan con `overrides`.
- Estilo de docs: inglés, orientado a agentes, imperativo, sin relleno, 30–80 líneas, snippets bienvenidos, sin tutoriales largos. Empiezan con `# Título`.
- `docs/packs.md`: anatomía de un pack, límites, reglas de estilo, cómo se referencia `{{vars.x}}`, que las versiones semver van entre comillas, que los docs se cargan solo bajo demanda.
- **Tests:** `builtin_packs_are_valid`; test de presupuesto de líneas del `brief` del fixture; comprobar que `docs` de cada pack son UTF-8 y no vacíos.
- **DoD:** ningún pack viola límites; docs revisados contra fuentes reales.

### F0.5 — Resolver (M) — ✅
**Entregables:** `src/resolve.rs`.
- Implementar §4.3 exactamente, con `IndexMap` para preservar orden de declaración.
- Firma: `pub fn resolve(project: &ProjectFile, registry: &Registry) -> Result<ResolvedStack, Failure>` (devuelve todos los issues en `Failure.issues`; orden de issues: primero los de proyecto en orden de campo, luego por stack en orden).
- Helper de interpolación público y testeable: `pub fn interpolate(run: &str, vars: &IndexMap<String, String>) -> Result<String, InterpolateError>` con `UnknownVar(String)` / `BadPlaceholder`.
- **Tests unitarios (tabla):**
  - selección de packs en orden y docs refs `pack/topic`.
  - `unknown-pack` incluye help con disponibles.
  - conflicto de comandos entre dos packs; el mismo caso resuelto con override (queda 1 comando, origin override, `desc` del pack se conserva si el override no trae `desc`).
  - `override-unknown`, `override-empty`, `command-collision`.
  - interpolación: `{{vars.x}}`, `{{ vars.x }}`, dos placeholders en un run, valor con `$`/comillas se inserta literal, variable desconocida, `{{x}}` → `bad-placeholder`, `{{vars.}}` → `bad-placeholder`, `}}` suelto es literal, sin re-expansión.
  - `unused-var`; `tool-redeclared` (primera definición gana, orden preservado).
  - reglas deduplicadas; alias repetido no es error de resolución (lo es de lookup en `docs`).
- **DoD:** cobertura de todos los códigos de §4.4 que salen de `resolve`; ningún `HashMap` en estructuras que afecten la salida.

### F0.6 — Renderers puros (S/M) — ✅
**Entregables:** `src/render/{mod,brief,docs,list,show,validate}.rs`.
- Funciones puras que devuelven `String` (terminado en `\n` o vacío) a partir de `ResolvedStack` / `Registry` / `Issue`s; toda la alineación con espacios se calcula aquí. Prohibido `println!` en `render`.
- Implementar §4.5 y las serializaciones JSON de §4.6 (`#[derive(Serialize)]` en structs auxiliares de salida; cuidado de no filtrar `body` en `show --json`).
- `render_issue(&Issue) -> String` y `render_issues(&[Issue]) -> String` (bloque completo con resumen).
- **Tests unitarios/insta:** espacios con ids de distinta longitud; secciones vacías omitidas; `-` de versión; docs index con dos packs; JSON con `serde_json::from_str` y assert de claves; `brief` fixture ≤ 30 líneas; determinismo (llamar dos veces, comparar bytes).
- **DoD:** `render` no depende de `cli`, `project` ni de `std::env`.

### F0.7 — CLI y cableado (M) — ✅
**Entregables:** `src/cli.rs` completo, `src/project.rs`, `src/init.rs`, `src/main.rs`, `src/lib.rs`.
- `clap` derive: `#[command(name = "mazo", version, about = "Stack context and tools for coding agents.")]`; global `--file <PATH>`; subcomandos `init`, `list`, `show`, `brief`, `docs`, `validate` con sus flags (`init: --stacks <IDS> --force`; `list: --installed --json`; `show: <PACK> --json`; `docs: [REF]`; `validate: --json`).
- `project.rs`: `find_project(explicit: Option<&Path>, cwd: &Path) -> Result<PathBuf, Failure>` con la búsqueda hacia ancestros de §4.8.
- `main.rs`: `fn main() -> ExitCode`; llama a `mazo::run()`, imprime issues a stderr (o JSON según comando), mapea `Failure` → 1; `BrokenPipe` → 0 silencioso (chequear `ErrorKind::BrokenPipe` al escribir stdout). Clap gestiona `--help`/`--version` y errores de uso (2).
- `init.rs`: §4.7; escritura atómica (archivo temporal en el mismo directorio + `rename`); formateo manual controlado o serialización (test snapshot del contenido exacto).
- `show`/`list` sin proyecto funcionan sin tocar el disco; `brief`/`docs`/`validate` descubren proyecto.
- **Tests de integración `tests/cli_f0.rs`** (assert_cmd + tempfile + insta):
  - `init` → `validate` → `brief` → `docs rust/errors` → `show rust` → `list` (flujo completo en tempdir).
  - fixture `tests/fixtures/project/mazo.yaml` (rust + postgres, un override, un comando local con `{{vars.api_crate}}`): snapshots de `brief`, `docs` (índice), `docs rust/errors`, `docs errors` (alias único), `show rust`, `list`, `validate`.
  - errores: sin `mazo.yaml` (desde subdir vacío), `docs testing` ambiguo, `docs nope`, `show nope`, `list --installed` sin proyecto, `--file` explícito desde otro cwd.
  - JSON: `list --json`, `show rust --json`, `validate --json` ok y con errores (parsear con serde_json y snapshot).
  - `init` sobre archivo existente (sin/con `--force`), `--stacks` con desconocido/duplicado/vacío.
  - descubrimiento desde subdirectorio del fixture.
  - exit codes 0/1/2; stdout vs stderr (assert_cmd `.stdout`/`.stderr`).
- **DoD:** todos los comandos F0 usables a mano en un tempdir; snapshots revisados y guardados como archivos `.snap`.

### F0.8 — Endurecimiento y casos borde (S) — ✅
- `BrokenPipe` real: test tipo `sh -c 'mazo brief | head -1'` sale 0 sin panic ni mensaje.
- YAML vacío, `stacks: []`, `stacks:` con null, YAML con tabs → issues claros (no panic).
- `mazo.yaml` con BOM UTF-8 y CRLF → se acepta (normalizar al parsear; test).
- Ruta de proyecto con espacios y Unicode en `--file` y docs → funciona (test).
- Performance sanity: `brief` < 20 ms en release (no es gate, solo comprobar que no hay I/O raro).
- Revisar que ningún mensaje de error incluya rutas absolutas del entorno de test (snapshots estables).

### F0.9 — Documentación, smoke manual y cierre (S) — ✅
- `README.md`: qué es, quickstart (`init`, `validate`, `brief`, `docs`, `show`, `list`), referencia de `mazo.yaml`, tabla de packs semilla, hoja de ruta breve (F1–F3), nota de idioma y de secretos (usar env vars).
- `AGENTS.md`: actualizar con módulos reales, comandos de verificación y reglas (tests snapshot, códigos estables, render puro, determinismo, salida en inglés).
- Smoke manual en `/tmp/mazo-smoke`: `mazo init --stacks rust,postgres` → `validate` → `brief` → `docs rust/errors` → romper el YAML y ver el error → `validate --json`.
- **Definition of Done F0:**
  - [x] `cargo fmt --all -- --check` ✓
  - [x] `cargo clippy --all-targets -- -D warnings` ✓
  - [x] `cargo test` ✓ (unit + integración + snapshots)
  - [x] Los 6 subcomandos cumplen §4; `--json` en `list`/`show`/`validate`.
  - [x] Todos los códigos de §4.4 con test; `builtin_packs_are_valid` ✓.
  - [x] `brief` del fixture ≤ 30 líneas y determinista entre procesos.
  - [x] Cero red, cero escrituras fuera de `init`/`--force`, cero colores.
  - [x] README + AGENTS.md + docs/packs.md + decisions.md al día.
  - [x] Sin commits/push hechos sin pedir.
  - [x] Roadmap en `docs/roadmap.md`, badges de estado en `README.md` y CI en `.github/workflows/ci.yml`.
  - [x] Repo público en GitHub (`sazardev/mazo`) con licencia MIT OR Apache-2.0 y topics.

---

## 6. F1 — Ejecución y salud (diseño detallado)

> Objetivo: que el agente ejecute las recetas y sepa qué tools faltan, gastando pocos tokens. Añade `run`, `doctor`, `install`. `brief` deja de mostrar comandos crudos.

### F1.1 — Esquema ampliado (S)
- `CommandSpec` añade: `args: bool` (default `false`; si `true`, los argumentos extra del usuario se añaden al final, escapados para POSIX), `cwd: Option<String>` (relativo al dir del proyecto; prohibido absoluto o `..` que escape), `env: IndexMap<String, String>` (opcional; admite `{{vars.x}}` con la misma interpolación y validación).
- `ToolSpec` añade: `version_cmd: Option<String>` (default `<bin> --version`; p. ej. `go version`).
- Overrides siguen aceptando solo `run` y `desc`; si un comando tiene override, `args`/`cwd`/`env` del pack se conservan.
- Actualizar docs de packs + packs semilla si hace falta.

### F1.2 — `mazo run` + compactador (L)
CLI: `mazo run <COMMAND> [--raw] [--json] [--print] [--max-lines <N>] [-- <ARGS>...]` (usar `trailing_var_arg`/`allow_hyphen_values` para los args tras `--`; documentar la forma recomendada `mazo run test -- --nocapture`).
- **Resolución:** cargar proyecto + resolver (verificación de lock en F2); comando inexistente → `unknown-command` con help `commands: build, test, …`.
- **Args:** si el comando no tiene `args: true` y se pasan argumentos → error con help `command 'build' does not accept extra arguments`; si los acepta, construir `run + " " + args.map(posix_quote).join(" ")`. `posix_quote(s)` = `'…'` con `'` → `'\''`. Test unitario con args con espacios, comillas, `$()`, `;`, saltos de línea.
- **Ejecución:** `cwd = project_dir / command.cwd.unwrap_or(".")`; env = heredado + `command.env`; shell `/bin/sh -c <line>`. `--raw`: hereda stdio, espera, devuelve el código del hijo (señal → 128+señal). Default/`--json`: captura stdout y stderr por separado (`Command::output()`), stdin nulo (documentar: para comandos interactivos usar `--raw`).
- **`--print`:** imprime `cwd: <rel>` y la línea de shell resuelta (con args) y sale 0 sin ejecutar.
- **Compactador (`run/compact.rs`), pipeline por stream:**
  1. UTF-8 lossy; CRLF → LF.
  2. Progreso con `\r`: en cada línea, quedarse con el segmento tras el último `\r` (si queda vacío, descartar la línea).
  3. Quitar ANSI: CSI (`ESC [ … final 0x40–0x7E`), OSC (`ESC ] … BEL` o `ESC \`), escapes de 2 bytes; state machine testeada con secuencias reales (colores, hyperlinks OSC 8, spinner `\r`).
  4. `trim_end` por línea; quitar líneas en blanco al inicio y al final; colapsar 2+ blank lines consecutivas a 1.
  5. Duplicados consecutivos: N≥2 líneas idénticas → una sola con sufijo `  [xN]`.
  6. Cap de líneas (`--max-lines`, default 120): si `total > max`, conservar `head = max / 3` y `tail = max - head - 1`, en medio `… <omitidas> lines omitted (use --raw)`; `total_lines` y `omitted` se reportan al footer/JSON.
- **Salida humana:** por defecto, stdout compactado a stdout y stderr compactado a stderr; footer (solo a stdout, solo si `exit != 0 || truncated`):
  `[mazo] exit 101 · stdout 850->120 lines · stderr 14 lines · --raw for full output` (usar `->` ASCII; omitir métricas de un stream si no hubo cambios).
  Si exit == 0 y no truncado: salida compactada tal cual, sin footer.
- **`--json`:** `{"command":"test","exit_code":101,"stdout":"…","stderr":"…","truncated":true,"omitted_lines":730}` (una línea; `stdout`/`stderr` compactados; con `--raw --json`, texto completo sin compactar y `truncated:false`). Sin footer en JSON.
- **Código de salida de `mazo run`:** el del hijo; si el hijo no pudo lanzarse (shell ausente) → `io` exit 1. `--raw` con señal → 128+N.
- **Tests (con scripts fake en tempdir):** eco básico; ANSI; OSC 8; progreso `\r`; duplicados consecutivos; blank lines; cap exacto (head/tail/marcador); `--max-lines`; exit code 101 propagado; comando que no existe en shell (127); args permitidos con quoting seguro (`printf '%s\n' "$@"`), args rechazados; `cwd`; `env`; `--print`; `--raw` (sin compactar); `--json` (parsear y snapshot); stdout vs stderr separados.

### F1.3 — `mazo doctor` (M)
CLI: `mazo doctor [--json]`.
- Para cada tool de `ResolvedStack.tools` (en orden): localizar `bin` en `PATH` (comprobar archivo ejecutable; no lanzar shell para esto). Ausente → `missing`.
- Presente: ejecutar `version_cmd.unwrap_or("<bin> --version")` con `sh -c` (cwd proyecto, captura, sin heredar stdin). Extraer la primera versión con forma `N.N` o `N.N.N` del output combinado (helper manual `extract_version(&str) -> Option<semver::Version>`; rellenar `.0` si faltan componentes). Sin versión y hay requisito → `version-unknown`; sin requisito → `ok` (versión best-effort). Con versión y requisito: `VersionReq::matches` → `ok` / `version-mismatch`. Si el comando de versión sale != 0 → `error`.
- Estados: `ok | missing | version-mismatch | version-unknown | error`. Exit 0 si todos `ok`; 1 si alguno no.
- Salida humana:
  ```
  cargo  ok       1.99.1  (>=1.85)
  psql   missing  -       (>=15)
    help: apt-get: sudo apt-get install -y postgresql-client
    help: brew: brew install libpq
  ```
  Solo se listan `help:` de los tools que fallan (una línea por manager). Al final, si hay fallos: `1 of 2 tools need attention; run 'mazo install'.`; si todo ok: `ok: 2 tools`.
- `--json`: `{"ok":false,"tools":[{"name":"psql","bin":"psql","status":"missing","found_version":null,"required":">=15","message":null,"install":{"apt-get":"…"}}]}`.
- **Tests:** PATH con scripts fake (versiones normales, con prefijo tipo `go version go1.24.1 linux/amd64`, `psql (PostgreSQL) 16.3`, salida sin versión, exit 1); requisito cumplido/no cumplido; tool sin requisito; `--json`; exit codes; tool deduplicado.

### F1.4 — `mazo install` (M)
CLI: `mazo install [<TOOL>...] [--manager <MGR>] [--dry-run] [--yes]`.
- Objetivo: tools explícitos (deben existir; si no, error con lista) o, sin args, todos los que `doctor` reporte distinto de `ok`.
- **Selección de manager:** si `--manager`, debe ser clave del mapa `install` del tool y su binario debe existir en PATH (mapeo conocido: `apt`→`apt-get`, `dnf`, `pacman`, `brew`, `mise`, `rustup`, `fvm`, `uv`, `npm`, `pnpm`, `bun`, `cargo`, `go`, `pipx`; desconocido → el binario se llama igual que la clave). Si no, auto: primera clave del mapa `install` cuyo binario exista en PATH según orden de prioridad `mise, rustup, fvm, uv, pnpm, npm, bun, cargo, go, pipx, brew, apt, dnf, pacman`, luego el resto alfabético. Sin manager disponible → error con help listando los comandos de instalación declarados.
- **Plan:** lista `tool -> manager -> comando exacto`. `--dry-run` imprime el plan y sale 0.
- **Confirmación:** sin `--yes`, pedir `Proceed with N command(s)? [y/N]` por stdin; si stdin no es TTY y no hay `--yes` → error `confirmation required: pass --yes or use --dry-run`. Respuesta distinta de `y`/`yes` → cancelar sin ejecutar (exit 1).
- **Ejecución:** secuencial con `sh -c <comando>` heredando stdio (los instaladores necesitan TTY/sudo). No añadir `sudo` automáticamente; el comando del pack ya lo incluye si hace falta. Si un comando falla: parar, imprimir `failed: <tool> via <manager> (exit N)` y resumen; exit 1. Al terminar, re-evaluar los tools instalados y mostrar resultado compacto; exit 0 solo si todos quedan `ok` (si no, exit 1 con `run 'mazo doctor'`).
- **Seguridad:** los comandos de `install` no interpolan vars ni argumentos del usuario; se muestran literalmente antes de ejecutar. Documentar en README que instalar un pack de un registry externo (F2) ejecuta comandos declarados por ese pack.
- **Tests (nunca instalar de verdad):** PATH con managers fake que registran invocación; auto-selección y prioridad; `--manager`; `--dry-run` no ejecuta; `--yes` ejecuta; sin TTY y sin `--yes` rechaza; fallo de manager propaga exit 1; tool ya ok no se reinstala; tool sin `install` → error claro.

### F1.5 — Integración, brief actualizado y cierre F1 (S)
- `brief` pasa a:
  ```
  stack: rust, postgres
  tools: cargo (>=1.85), rustfmt, cargo-clippy, psql (>=15)
  commands (mazo run <id>):
    build  Build the whole workspace.
    test   Run all workspace tests.
  rules:
    - …
  docs (mazo docs <pack>/<topic>):
    rust/errors  Error conventions and Result usage.
  ```
  (actualizar snapshots; el presupuesto baja de 30 líneas si es posible).
- README: secciones `run`, `doctor`, `install`, compactación, `--print`/`--raw`/`--json`, ejemplos; AGENTS.md actualizado.
- **DoD F1:** fmt/clippy/test verdes; tests de compactación, doctor e install completos; `mazo run test` con `cargo` real (o script fake) devuelve el exit code correcto; `brief` actualizado; docs al día.

---

## 7. F2 — Agentes, registry y actualización (diseño detallado)

> Objetivo: `mazo sync` entrega el contexto vía AGENTS.md + skills (divulgación progresiva real), con lock reproducible y registry git actualizable.

### F2.1 — Spike: targets de agentes (S)
- Verificar en esta máquina y en docs oficiales dónde lee cada agente skills y AGENTS.md a nivel de proyecto: OpenCode V2 (`.opencode/skills/` plural; `AGENTS.md`), Claude Code (`.claude/skills/`, `CLAUDE.md`), Codex (`AGENTS.md`, skills; comprobar si existe directorio de proyecto o solo global). Revisar `~/.config/opencode/README.md` y `opencode --help` antes de asumir.
- Decidir tabla `target -> {instructions_file, skills_dir, mcp_config}` y escribirla en `docs/agent-targets.md` + `src/sync/targets.rs`. Si dos targets comparten directorio físico (p. ej. `.agents/skills/`), escribir una sola vez y deduplicar.
- **DoD:** tabla documentada con fuentes; ningún path hardcodeado fuera de `targets.rs`.

### F2.2 — Registry externo y config (M)
- `mazo.yaml` gana (additive):
  ```yaml
  registry:
    git: https://github.com/<user>/mazo-packs   # XOR path
    ref: main        # opcional (branch, tag o commit); default: rama por defecto
  ```
  o `registry: { path: ../mazo-packs }`.
- Layout del registry: directorio con subdirectorios `<pack-id>/pack.yaml` (mismo formato que `packs/` embebido). Precedencia: registry externo > builtin para el mismo id; el resto de builtins siguen disponibles.
- Git vía binario `git` del sistema, con `Command` y args en array (sin shell): caché en `$XDG_DATA_HOME/mazo/registries/<sha256(url)>` (default `~/.local/share/mazo/…`). `mazo update` / `outdated` refrescan (clone si falta; si no `git fetch --depth 1 origin <ref>` + checkout detached del commit); validar que `ref` no empiece por `-`. Errores claros si `git` no está o falla la red. Local `path` se lee tal cual (sin copiar).
- `validate`/`brief`/`docs`/`show`/`run` usan la caché existente sin tocar la red; si el registry configurado no está cacheado → error `registry-not-cached` con help `run 'mazo update'`.
- `list` añade columna `source` (`builtin`/`registry`) y `--json` añade `"source"` (actualizar snapshots).
- **Tests:** registry local en tempdir (pack propio, override de builtin, pack inválido); git con repo local `file://` en tempdir (clone/fetch/ref) si `git` está; error sin caché; args sin shell.

### F2.3 — Lockfile `mazo.lock` (M)
- Formato:
  ```yaml
  version: 1
  packs:
    - id: rust
      version: 1.2.0
      source: builtin
      hash: sha256:<hex>
    - id: postgres
      version: 1.3.0
      source: registry
      registry: <url o path>
      hash: sha256:<hex>
  ```
- Hash: `sha256( pack.yaml bytes + "\0" + para cada doc file ordenado por ruta relativa POSIX: ruta + "\0" + bytes + "\0" )`. Los `body` inline ya están en `pack.yaml`. Documentar en `docs/packs.md`; vector de prueba fijo.
- Verificación al cargar proyecto (todas las fases desde F2): si existe `mazo.lock`, cada pack seleccionado debe tener entrada con mismo `id`, `version`, `source` y `hash`; si no → `lock-stale` (help `run 'mazo update'`). Entradas extra en el lock se ignoran al leer; `update` las poda. Sin lock → se opera igual (modo rápido), pero `update --check` falla.
- Escritura atómica; orden de packs = orden de `stacks`.
- **Tests:** hash estable; lock ok; versión distinta/hash distinto/pack ausente → `lock-stale`; sin lock funciona; escritura y relectura idempotente.

### F2.4 — `mazo sync` (L)
CLI: `mazo sync [--check] [--dry-run] [--report] [--force]`.
- **Salida 1 — bloque gestionado** en el archivo de instrucciones de cada target (`AGENTS.md` para opencode/codex, `CLAUDE.md` para claude según F2.1):
  ```
  <!-- mazo:begin (generated; do not edit) -->
  <contenido>
  <!-- mazo:end -->
  ```
  Contenido: stack, tools, `commands (mazo run <id>)`, rules, docs index, skills (`skills: mazo-rust, mazo-postgres`). Si el archivo no existe → se crea conteniendo solo el bloque (+ `\n`). Si existe sin marcadores → se añade el bloque al final precedido de una línea en blanco (contenido del usuario intacto). Si hay marcadores → se reemplaza solo lo de dentro. Marcadores mal formados (begin sin end, end sin begin, varios) → error, no tocar el archivo.
  **Presupuesto (`agent.budget`, líneas del bloque):** si el contenido completo excede el presupuesto, recortar en este orden hasta caber: (1) summaries de docs → solo ids; (2) descripciones de comandos truncadas a 60 chars (`…`); (3) docs index en una sola línea compacta; (4) reglas truncadas a las primeras que quepan + `- …`. Si ni así cabe → warning `budget-tight` y bloque con el mínimo posible; nunca partir una línea a la mitad ni dejar HTML roto. Test de cada nivel.
- **Salida 2 — skills** (una por pack seleccionado) en el directorio de skills de cada target:
  ```
  <skills_dir>/mazo-<pack>/SKILL.md
  <skills_dir>/mazo-<pack>/references/<topic>.md
  ```
  - `SKILL.md`: frontmatter YAML con `name: mazo-<pack>` y `description:` en inglés (una o dos frases: qué cubre el pack + cuándo usarlo, generada de title/category/description + ids de temas; ≤ 1024 chars). Después `<!-- generated by mazo; do not edit -->`, título, descripción, `## Commands` (`mazo run <id> — desc`), `## Rules`, `## Tools` (nombres + requisito), `## References` (enlaces `references/<topic>.md` con summary; "load only when needed"). Terse, sin duplicar los cuerpos.
  - `references/<topic>.md`: cuerpo del doc tal cual, precedido por `<!-- generated by mazo; do not edit -->`.
  - Deduplicar directorios físicos compartidos (F2.1).
- **Manifiesto `.mazo/manifest.yaml`** (en el dir del proyecto):
  ```yaml
  version: 1
  files:
    - path: .opencode/skills/mazo-rust/SKILL.md
      sha256: <hex>
  ```
  (paths relativos POSIX ordenados). Los archivos generados se commitean; el manifiesto también.
- **Reglas de conflicto:** archivo esperado ausente en disco → crear. Existe y está en manifiesto: si el hash en disco == hash del manifiesto → actualizar si hace falta; si difiere (editado a mano) → error `generated-modified` (help `use --force to overwrite`) y no escribir. Existe sin estar en manifiesto: si es una skill/ref con marca generada → error `generated-conflict` (`--force` lo adopta); sin marca generada → error siempre (no se sobrescribe). Archivos del manifiesto que ya no se esperan (pack eliminado) → borrar y podar directorios vacíos solo dentro de `<skills_dir>/mazo-*`. `--force`: sobrescribe archivos modificados/generados huérfanos, nunca archivos sin marca.
- **Escritura:** todas las escrituras atómicas y al final (planificar → validar conflictos → escribir); si hay error, no se modifica nada.
- **`--check`:** sin escrituras; calcula lo esperado y compara con disco+manifiesto; imprime una línea por diferencia (`M <path>`, `A <path>`, `D <path>`, `! <path>` para conflictos) y `out of sync (N changes); run 'mazo sync'`; exit 1 si hay diferencias, 0 si `up to date (N files)`. `--dry-run`: igual pero exit 0 y sin escribir.
- **`--report`:** tras sincronizar (o con `--check`), tabla por archivo con bytes y tokens estimados (`round(bytes/4)`, etiquetado `estimated`), totales, y líneas del bloque vs `budget`.
- **Salida normal:** `synced 9 files (3 created, 5 updated, 1 removed)` + lista de paths con prefijo `A/M/D` (compacto).
- **Tests:** snapshots de AGENTS.md y SKILL.md/refs; idempotencia (segundo sync = "up to date" y bytes idénticos); `--check` antes/después; marcadores conservando texto del usuario alrededor; archivo nuevo creado; marcadores rotos → no toca nada; cada nivel de recorte por budget; `--force`; archivo editado a mano → error sin escribir; huérfanos borrados; directorios compartidos deduplicados; `--report` con totales; lock stale bloquea sync (error).

### F2.5 — `mazo update` y `mazo outdated` (M)
- `mazo update [--check] [--no-sync] [--offline]`: refresca registry git (salvo `--offline`, que usa caché), re-resuelve, escribe `mazo.lock` (atómico), y ejecuta `sync` (salvo `--no-sync`). Salida: `updated lock: rust 1.2.0 -> 1.3.0, postgres 1.0.0 (new)` (o `lock up to date`), luego la salida de `sync`. `--check`: no escribe nada; si el lock cambiaría o falta → imprime diff y sale 1; si está al día → `lock up to date` exit 0. Con errores de validación → issues y exit 1.
- `mazo outdated [--offline]`: refresca registry (salvo offline), compara versión en lock (o la resuelta si no hay lock) contra la disponible; tabla `id  current  latest`; exit 0 salvo error (informativo).
- **Tests:** repo git local con dos commits (pack v1.0.0 → v1.1.0) como registry: `update` actualiza lock y versión; `update --check` sale 1 antes y 0 después; `outdated` lista; `--offline` sin red; `--no-sync`; lock stale se arregla con update.

### F2.6 — Docs, seguridad y cierre F2 (S)
- README: registry, lock, `sync`, `update`, `outdated`, qué se commitea (skills + manifiesto + AGENTS.md + lock), modelo de confianza (los packs declaran comandos que `run`/`install` ejecutan; registry = código de confianza; hashes en lock detectan cambios, no firman), `--check` para CI.
- `AGENTS.md` actualizado; `docs/agent-targets.md` con fuentes.
- **DoD F2:** fmt/clippy/test verdes; sync idempotente y con snapshots; lock verificado en todas las rutas; update/outdated probados contra git local; `sync --check` en CI documentado; seguridad documentada.

---

## 8. F3 — MCP (diseño detallado)

> Objetivo: exponer mazo como servidor MCP por stdio para que los agentes consulten contexto sin ni siquiera llamar al shell.

### F3.1 — Spike: SDK vs implementación mínima (S)
- Evaluar el SDK oficial de Rust para MCP (mantenimiento, tamaño de dependencias, transporte stdio, versión del protocolo que soporta) frente a un servidor JSON-RPC 2.0 mínimo propio (~250 líneas): `initialize`, `notifications/initialized`, `ping`, `tools/list`, `tools/call`. Verificar el framing exacto del transporte stdio en la especificación MCP vigente (newline-delimited JSON) y la versión de protocolo a anunciar.
- Decidir y registrar en `docs/decisions.md`. Criterio: si el SDK añade > 20 crates o no está maduro, implementación propia con tests.

### F3.2 — `mazo mcp` (M/L)
CLI: `mazo mcp [--file <path>]` (stdio; nada más se imprime por stdout; logs solo a stderr).
- Proyecto resuelto al arrancar (o por llamada; si `mazo.yaml` es inválido, el servidor arranca y cada tool devuelve error MCP con los issues). Sin proyecto → tools que necesitan proyecto devuelven error con help.
- Tools (nombres = subcomandos; input schema JSON):
  - `brief` (sin args) → mismo render que `mazo brief`.
  - `docs` (`{ "ref"?: string }`) → índice o cuerpo de un tema.
  - `list` (`{ "installed"?: bool }`) → catálogo.
  - `show` (`{ "pack": string }`) → resumen.
  - `validate` (sin args) → resumen ok o issues formateados.
  - `run` (`{ "command": string, "args"?: string[] }`) → ejecuta como F1 en modo compacto; resultado con exit code y texto; error si el comando no existe.
  - `doctor` (sin args) → estado de tools.
- Resultados: `content: [{type:"text", text: …}]` con las mismas salidas tersas; `isError: true` en fallos; sin prompts/resources en la primera versión.
- **Tests:** spawner del binario en tests, escribir/leer líneas JSON-RPC: initialize (versión, capabilities.tools), tools/list (7 tools), tools/call de cada una (ok y error), notificación initialized, método desconocido → error JSON-RPC, stdout contiene solo JSON-RPC válido, cierre limpio al EOF.

### F3.3 — `mazo mcp-config` (S)
CLI: `mazo mcp-config --target <opencode|claude|codex> [--file <path>]` → imprime el fragmento exacto que el usuario debe añadir/pegar, sin editar archivos ajenos:
- OpenCode V2: entrada en `mcp.servers` de `opencode.json` con `command`/args y `disabled: false`; recordar que la activación requiere la excepción `mcp.use` `allow` en `policies` del config global; `mazo` no toca la config global.
- Claude: fragmento `.mcp.json`.
- Codex: fragmento acorde a su config (verificar en F2.1/F3.1).
- Verificar formato contra la config real instalada antes de fijarlo; tests snapshot del texto.
- `mazo sync` no modifica configs de agentes; opcionalmente `sync --mcp` añade una línea en el bloque AGENTS.md indicando que el servidor MCP `mazo` está disponible (solo si se pasa el flag).
- **DoD F3:** fmt/clippy/test verdes; servidor responde a un cliente MCP real (opencode/claude) en una prueba manual documentada; README con secciones MCP por agente; sin dependencias innecesarias.

---

## 9. Backlog F4+ (ideas, no diseñadas)

- `mazo add <pack>` / `mazo remove <pack>` preservando comentarios del YAML (editor comment-preserving o edición quirúrgica del bloque `stacks:`).
- `mazo init` sin `--stacks`: detección por archivos (`Cargo.toml` → rust, `pubspec.yaml` → flutter, `package.json` → typescript, compose/`.sql` → postgres).
- `mazo search <query>` en registry; `mazo info`.
- Variables declaradas por packs (`vars: {desc, example}`) + siembra en `init` + validación de requeridas.
- i18n de packs y docs (`agent.lang: es`) y de la CLI.
- Filtros especializados por pack para `run` (p. ej. resumen de errores de `tsc`, `flutter test --reporter compact`).
- Firma/verificación de packs del registry (más allá del hash del lock).
- `sync` para más agentes; plantillas de targets configurables.
- Shell completions (`clap_complete`) y man pages.
- Soporte Windows (PowerShell/cmd).
- `mazo mcp` con resources/prompts; tools de `outdated`/`sync` si tiene sentido.
- Métricas de ahorro de tokens (`mazo stats`: bytes de contexto vs salida cruda).

---

## 10. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| Parser YAML sin buenos errores o sin mantenimiento | Spike F0.0; todo el acoplamiento en `src/yaml.rs`; tests de errores |
| Salida no determinista (HashMap, orden de mapas) | `IndexMap` en todo lo que se imprime; tests de determinismo entre procesos |
| Snapshots frágiles por rutas absolutas o entorno | Nunca imprimir rutas absolutas; normalizar en tests; PATH fake en `doctor`/`install` |
| Extracción de versión falsa (`go1.24`, `psql (PostgreSQL) 16.3`) | Extractor propio testeado con salidas reales + `version_cmd` por tool |
| `install` con efectos reales o sudo colgado | `--dry-run` en tests, confirmación explícita, sin auto-sudo, tests solo con managers fake |
| Skills/AGENTS.md pisan trabajo del usuario | Marcadores, manifiesto con hashes, `--check`, escritura atómica, `--force` acotado, tests de conflicto |
| Convenciones de agentes cambian (rutas de skills/config MCP) | Tabla única en `targets.rs` + `docs/agent-targets.md` verificada al inicio de F2/F3; OpenCode V2: `.opencode/skills/` plural, `mcp.servers`, `disabled`, `policies` |
| Lock ruidoso por cambios de formato triviales | Hash de bytes crudos (documentado); `update` muestra diff de versiones; CI usa `sync --check`/`update --check` |
| Scope creep en F0 | DoD estricto: sin `run`, sin red, sin archivos generados; backlog separado |
| Windows / shells no POSIX | Declarado fuera de alcance; error claro en `run` si no es Unix |

---

## 11. Cómo ejecutar este roadmap (para el agente implementador)

1. Leer §1–§4 completos antes de escribir código; son contratos, no sugerencias. Si algo es ambiguo o contradictorio, preguntar al usuario antes de inventar.
2. Implementar **un paso a la vez** en orden (F0.0 → F0.9). Al terminar cada paso: correr `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, y verificar el DoD del paso antes de avanzar.
3. No empezar F1 hasta cerrar el checklist de F0. No adelantar features de fases futuras (ni campos "por si acaso").
4. Cada cambio de contrato (formato de salida, código de error, campo de YAML, ruta generada) se refleja en `README.md`/`docs/` del repo y en los snapshots en el mismo paso.
5. Nada de commits ni push sin pedirlo el usuario; nada de tocar lockfiles a mano; sin secretos.
6. Al reportar avance: qué pasos quedaron verdes, qué comandos se ejecutaron, qué snapshots cambiaron y cualquier decisión tomada en el paso.
