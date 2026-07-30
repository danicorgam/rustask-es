# Rustask

Gestor de tareas en la terminal (TUI), donde cada tarea es un archivo
Markdown con metadatos YAML guardado en un repositorio git. No hay
base de datos ni servidor: el propio repositorio *es* la base de datos,
y sincronizar con GitHub es tan simple como hacer `git push`.

![estado](https://img.shields.io/badge/estado-en%20desarrollo-yellow)

## Índice

- [¿Qué es Rustask?](#qué-es-rustask)
- [Cómo se guardan los datos](#cómo-se-guardan-los-datos)
- [Instalación](#instalación)
- [Primeros pasos](#primeros-pasos)
- [Atajos de teclado](#atajos-de-teclado)
- [Sincronización con GitHub](#sincronización-con-github)
- [Estructura del proyecto](#estructura-del-proyecto)
- [Requisitos](#requisitos)

## ¿Qué es Rustask?

Rustask es una aplicación de terminal escrita en Rust para organizar tareas
en un tablero kanban con tres columnas: **Por hacer**, **En progreso** y
**Completado**. Está pensada para gente que ya vive en la terminal y en git,
y que prefiere no depender de un servicio en la nube propietario para algo
tan simple como una lista de tareas.

## Cómo se guardan los datos

Cada **proyecto** en Rustask es, literalmente, una carpeta con un
repositorio git. Dentro de esa carpeta:

```
mi-proyecto/
├── tareas/
│   ├── tarea1.md
│   ├── tarea2.md
│   └── tarea3.md
└── etiquetas.yaml
```

Cada tarea es un archivo `.md` con un bloque de metadatos YAML al principio
(front matter) y una descripción libre debajo, en Markdown normal:

```markdown
---
titulo: tarea1
prioridad: Alta
estado: En_progreso
fecha_limite: 2026-08-15
etiquetas:
  - Etiqueta_1
  - Etiqueta_2
---
El login falla cuando el usuario tiene el correo en mayúsculas.
Revisar la normalización antes de comparar contra la base de datos.
```

Como no hay más que archivos de texto, puedes leer, editar o buscar tus
tareas con cualquier editor, `grep`, o el propio explorador de archivos de
GitHub — Rustask es solo una forma cómoda de trabajar con ellos desde la
terminal.

## Instalación

### Arch Linux (AUR)

```bash
yay -S rustask-es-git
# o con paru:
paru -S rustask-es-git
```

Esto compila siempre desde la última versión de la rama principal del
repositorio (es un paquete `-git`, sin versiones fijas todavía).

### Compilar manualmente

Necesitas tener [Rust](https://www.rust-lang.org/tools/install) instalado
(vía `rustup`, para que coincida con la edición de Rust que usa el
proyecto).

```bash
git clone https://github.com/danicorgam/rustask-es.git
cd rustask-es
cargo build --release
./target/release/rustask
```

## Primeros pasos

1. Al abrir Rustask por primera vez verás una pantalla de **selección de
   proyecto**, vacía. Pulsa `N` para registrar uno nuevo.

   ![Pantalla de selección de proyecto](screenshots/seleccion-proyecto.png)

2. Rellena nombre, descripción (opcional) y **ruta**: una carpeta de tu
   disco donde vivirá el proyecto. Si esa carpeta no es todavía un
   repositorio git, Rustask lo inicializa automáticamente (`git init`) y le
   crea la carpeta `tareas/`.
3. Con `Enter` entras al tablero. Ya puedes crear tareas con `N`, moverlas
   entre columnas con `M`, y organizarías con etiquetas.

   ![Tablero kanban con tareas, etiquetas y estadísticas](screenshots/tablero.png)

4. Cuando quieras guardar tus cambios de verdad (en disco y en tu remoto de
   GitHub), pulsa `Enter` en el tablero — Rustask te enseña cuántos cambios
   tienes pendientes y te deja escribir el mensaje de commit antes de
   subirlo.

Mientras no pulses ese `Enter` de sincronizar, todo lo que haces (crear,
mover, borrar tareas) vive solo en memoria: nada se escribe en disco ni se
sube a git hasta que confirmas.

## Atajos de teclado

### Selección de proyecto

| Tecla | Acción |
|---|---|
| `↑` / `↓` | Moverse entre proyectos registrados |
| `Enter` | Abrir el proyecto seleccionado |
| `N` | Registrar un proyecto nuevo |
| `Q` | Salir |

### Tablero (modo normal)

| Tecla | Acción |
|---|---|
| `←` / `→` | Cambiar de columna |
| `↑` / `↓` | Moverse entre tareas de la columna actual |
| `N` | Crear una tarea nueva |
| `M` | Mover la tarea resaltada a la siguiente columna |
| `D` | Borrar la tarea resaltada (pide confirmación) |
| `E` | Crear una etiqueta nueva |
| `T` | Asignar o quitar etiquetas de la tarea resaltada |
| `F` | Filtrar el tablero por una etiqueta |
| `R` | Recargar las tareas desde disco |
| `P` | Volver a la selección de proyecto |
| `Enter` | Sincronizar cambios pendientes (commit + push) |
| `?` | Mostrar ayuda |
| `Q` | Salir (avisa si hay cambios sin sincronizar) |

### Popups de formulario (nueva tarea, nueva etiqueta, nuevo proyecto…)

| Tecla | Acción |
|---|---|
| `Tab` | Saltar al siguiente campo |
| `Enter` | Confirmar |
| `Esc` | Cancelar |

## Sincronización con GitHub

Rustask usa el `git` que ya tienes instalado en tu sistema,
exactamente como si lo escribieras tú a mano. Al confirmar el
popup de sincronización, por detrás se ejecuta el equivalente a:

```bash
git add -A
git commit -m "tu mensaje"
git push
```

![Popup de sincronización con selector de mensaje de commit y método SSH/HTTPS](screenshots/sincronizar.png)

En ese mismo popup puedes elegir si el `push` se hace por **SSH** o por
**HTTPS**, sin tener que tocar la configuración del remoto (`git remote`) de
tu repositorio — Rustask calcula la URL equivalente al vuelo. La elección se
recuerda por proyecto para la próxima vez.

Para que esto funcione necesitas tener configurado en tu sistema, para el
método que elijas:

- **SSH**: una clave añadida a tu cuenta de GitHub (`ssh -T git@github.com`
  debería saludarte por tu nombre).
- **HTTPS**: un *credential helper* de git configurado, o un token personal
  de acceso, ya que GitHub no acepta usuario/contraseña normales.

## Estructura del proyecto

```
src/
├── main.rs        
├── app.rs        
├── ui.rs          
├── models.rs       
├── config.rs      
└── git_local.rs    
```

## Requisitos

- `git` instalado y disponible en el `PATH`
- Una terminal que soporte los códigos ANSI habituales (cualquier terminal
  moderna vale)
- Para compilar desde código fuente: un toolchain de Rust reciente (vía
  `rustup`)

---

Proyecto personal en desarrollo activo — la arquitectura de almacenamiento y
algunos atajos de teclado pueden cambiar entre versiones.
