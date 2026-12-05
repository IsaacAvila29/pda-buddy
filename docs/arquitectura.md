# pda-buddy: arquitectura local con modelo ligero

Documento de contexto para el agente del repo. Sirve como base para crear los tickets en GitHub.

## 1. Resumen

Widget asistente en Rust (mascota "Roberbot", pixel art de perro robot golden retriever) que corre en segundo plano en una MacBook Air M1. Debe:

- Organizar archivos de **Escritorio** y **Documentos**.
- Ayudar a borrar archivos innecesarios, siempre con confirmación.
- Responder preguntas.
- Guardar recordatorios en texto plano y lanzar notificaciones.

Objetivo de diseño: **lo más local posible y con consumo mínimo en reposo**. Claude (CLI / Agent SDK con `CLAUDE_CODE_OAUTH_TOKEN`, igual que InspiraReview) queda como respaldo opcional para tareas complejas.

El diseño visual está en el artefacto de diseño "pda-buddy widget" con cuatro tableros: Compacto, Recordatorios, Asistente y Estados de Roberbot (idle, happy, think, error, sleep).

## 2. Principio central: qué lleva IA y qué no

| Tarea | Quién la resuelve | Costo en reposo |
|---|---|---|
| Recordatorios y notificaciones | Rust puro: temporizador + archivo de texto | Casi cero |
| Escanear Escritorio y Documentos | Rust: recorrido de carpetas, tamaños, fechas, extensiones, duplicados por hash | Solo bajo demanda |
| Clasificar archivos ambiguos | Modelo local (nombre, extensión, primeras líneas) | Solo bajo demanda |
| Preguntas y conversación | Modelo local; Claude como respaldo | Solo bajo demanda |
| Mover / borrar | Rust, con confirmación del usuario | Nulo |

El modelo **no permanece cargado**: se carga al usarlo y se descarga tras unos minutos de inactividad (en Ollama, `keep_alive`).

## 3. Almacenamiento de recordatorios

- Por defecto: `~/.pda-buddy/reminders.json` (texto plano, como en el diseño).
- Alternativa válida: SQLite con `rusqlite`. No es un servicio, es una librería, y no consume nada en reposo.
- Decisión pendiente: JSON vs SQLite (para el volumen esperado, JSON basta).

## 4. Backend del modelo

Se habla con un servidor local por HTTP (API compatible con OpenAI) a través de un `trait` propio en Rust, para poder cambiar de motor sin tocar el resto.

Opciones evaluadas:

| Opción | Notas |
|---|---|
| **Ollama** | Daemon en puerto 11434, tool calls con streaming, SDK Rust, usa Metal en Apple Silicon. Opción inicial recomendada. |
| **llama.cpp (`llama-server`)** | Más control y velocidad, más configuración. |
| **LM Studio** | Backend MLX rápido en Apple Silicon, más orientado a GUI. |
| **Rust puro** (mistral.rs, candle, bindings llama.cpp) | Interesante para aprender; varios crates son jóvenes o experimentales. Evaluar más adelante. |

Requisito: implementar `trait ModelBackend` con al menos dos implementaciones (local y Claude).

## 5. Modelos candidatos (M1 Air)

La RAM exacta (8 o 16 GB) está por confirmar. Siempre en cuantización de 4 bits y con **salida restringida (JSON schema o gramática)** para tool calling.

- **8 GB:** Qwen3-4B-2507 o Phi-4-mini (~2.5 a 3 GB).
- **16 GB:** Qwen3.5-9B o Granite 4.2 8B (~5 a 6 GB).
- gpt-oss-20b cabría justo en 16 GB, pero no se recomienda dejarlo en un widget permanente.
- FunctionGemma (270M) es útil solo para enrutar comandos simples.

Advertencia: los benchmarks citados en la investigación son en su mayoría del fabricante o de blogs de calidad variable. En una prueba independiente, Gemma 4 E4B rindió mal en tareas de agente. **Hay que evaluar 2 o 3 modelos con las herramientas reales del proyecto antes de fijar uno.**

## 6. Reglas de seguridad (obligatorias)

1. **El modelo nunca recibe el disco completo.** Rust le envía resúmenes (por ejemplo `Descargas/ · 312 archivos · 31 GB · tipos: dmg, zip, pdf`) y el modelo pide más detalle por carpeta mediante herramientas.
2. **El modelo propone, Rust valida.** Toda acción se expresa como JSON con esquema. Rust comprueba que:
   - la ruta está dentro de Escritorio o Documentos;
   - no se sobrescribe ningún archivo existente;
   - no hay rutas con `..` ni enlaces simbólicos que escapen.
3. **Borrar = mover a la Papelera** (crate `trash`), nunca `rm`.
4. **Vista previa antes de ejecutar**: la tarjeta "Permitir / Ver lista" debe listar los archivos exactos, no un resumen.
5. **Modo simulación primero**: se genera el plan, el usuario lo aprueba y solo entonces se ejecuta.
6. **Registro de operaciones** para poder deshacer movimientos.
7. macOS pedirá permisos de acceso a Escritorio y Documentos la primera vez; la app debe manejarlo con claridad.

## 7. Flujo "organiza mi Escritorio"

1. Rust escanea y detecta duplicados, archivos viejos o pesados (sin IA).
2. Agrupa lo obvio por extensión y fecha.
3. Envía al modelo solo lo ambiguo, en lotes pequeños, para sugerir carpeta.
4. Muestra el plan con preguntas al usuario (por ejemplo "¿archivo estas 14 capturas en `Capturas/2026`?").
5. Ejecuta solo lo aprobado y guarda el log.

## 8. Notificaciones

Crate `notify-rust` (funciona en macOS). Las notificaciones de recordatorios las dispara el temporizador en Rust, sin pasar por el modelo.

## 9. Tickets

Los tickets viven como issues en GitHub y se siguen en el tablero Kanban del proyecto "pda-buddy"
(GitHub Projects). Etiquetas: `core`, `modelo`, `seguridad`, `ui`, `investigación`, `decisión`.
