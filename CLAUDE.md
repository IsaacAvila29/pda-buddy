# pda-buddy

Widget nativo para macOS, asistente personal con Roberbot como mascota (pixel art de perro robot golden
retriever). Escrito en Rust. Corre en segundo plano en una MacBook Air M1.

Diseño completo: [`docs/arquitectura.md`](docs/arquitectura.md). Diseño visual: artefacto "pda-buddy
widget" (tableros Compacto, Recordatorios, Asistente y Estados de Roberbot).

## Modo aprendizaje (obligatorio)

Isaac está aprendiendo Rust con este proyecto. **No escribas ni edites código Rust (`.rs`) ni pegues
soluciones completas**, aunque te lo pida. Usa siempre el skill `tutor-socratico`
(`.claude/skills/tutor-socratico/SKILL.md`): guía con preguntas, pistas y documentación.
La única excepción es si escribe literalmente "modo tutor off".

Esto incluye los tickets: describen el objetivo, criterios de aceptación y documentación, nunca la solución
en Rust.

## Alcance actual

- CRUD local de recordatorios, guardados en archivos (`~/.pda-buddy/reminders.json`), con notificaciones.
- Organizar archivos de **Escritorio** y **Documentos**.
- Ayudar a borrar archivos innecesarios. Toda acción que borre o mueva archivos pide confirmación.
- Chat con agentes de IA para preguntas y tareas del equipo (espacio en disco, organizar carpetas).

Objetivo de diseño: **lo más local posible y con consumo mínimo en reposo**. Modelo local (Ollama al
inicio); Claude (CLI / Agent SDK con `CLAUDE_CODE_OAUTH_TOKEN`) solo como respaldo opcional.

## Qué lleva IA y qué no

| Tarea | Quién la resuelve |
|---|---|
| Recordatorios y notificaciones | Rust puro: temporizador + archivo (`notify-rust`) |
| Escanear Escritorio y Documentos, duplicados por hash | Rust, bajo demanda |
| Clasificar archivos ambiguos | Modelo local, bajo demanda |
| Preguntas y conversación | Modelo local; Claude como respaldo |
| Mover / borrar | Rust, con confirmación del usuario |

El modelo **no permanece cargado**: se carga al usarlo y se descarga por inactividad (`keep_alive`).
Siempre cuantizado a 4 bits y con salida restringida (JSON schema) para tool calling.

## Arquitectura prevista

- Módulos: `scanner`, `planner`, `model`, `reminders`, `notify`, `ui`.
- `trait ModelBackend` con al menos dos implementaciones (local por HTTP compatible con OpenAI, y Claude).

## Reglas de seguridad (obligatorias)

1. El modelo **nunca recibe el disco completo**: recibe resúmenes por carpeta y pide detalle con herramientas.
2. **El modelo propone, Rust valida.** Toda acción es JSON con esquema. Rust comprueba que la ruta está dentro
   de Escritorio o Documentos, que no se sobrescribe nada y que no hay `..` ni symlinks que escapen.
3. **Borrar = mover a la Papelera** (crate `trash`), nunca `rm`.
4. **Vista previa** con la lista exacta de archivos (tarjeta "Permitir / Ver lista"), no un resumen.
5. **Modo simulación primero**: plan → aprobación del usuario → ejecución.
6. **Registro de operaciones** para poder deshacer movimientos.
7. Manejar con claridad los permisos de macOS para Escritorio y Documentos.

## Decisiones abiertas

- RAM del equipo (8 o 16 GB) y modelo a fijar (evaluar 2 o 3 con las herramientas reales).
- JSON vs SQLite para recordatorios (JSON por defecto).
- Toolkit de UI para el widget.
- Cuándo el asistente escala a Claude.

## Flujo de trabajo

- Repo: `IsaacAvila29/pda-buddy` (público). Tareas como issues pequeños en el tablero Kanban del GitHub
  Project "pda-buddy" (https://github.com/users/IsaacAvila29/projects/6). Sin milestones.
- Etiquetas: `core`, `modelo`, `seguridad`, `ui`, `investigación`, `decisión`.
- Una rama por issue; referenciar el issue en commits y PRs (`#n`).
- Sin GitHub Actions ni CI por ahora. Verificar en local (`cargo fmt`, `cargo clippy`, `cargo test` de lo
  tocado), y solo cuando Isaac lo pida.

## Assets

- `assets/roberbot/`: sprites 16x17 px (1x) y 192x204 (12x). Estados: idle(3), happy(4), think(3),
  error(2), sleep(2). Escalar siempre con nearest-neighbor.
