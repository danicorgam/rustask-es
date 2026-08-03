use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::models::{EstadoGuardado, Etiqueta, NuevaTarea, Tarea};

pub const CARPETA_TAREAS: &str = "tareas";
const ARCHIVO_ETIQUETAS: &str = "etiquetas.yaml";

// ============================================================
//  ERRORES
// ============================================================

#[derive(Debug)]
pub enum ErrorAlmacen {
    Io(String),
    Formato(String),
}

impl std::fmt::Display for ErrorAlmacen {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErrorAlmacen::Io(msg) => write!(f, "Error de E/S: {msg}"),
            ErrorAlmacen::Formato(msg) => write!(f, "Formato inválido: {msg}"),
        }
    }
}

impl From<std::io::Error> for ErrorAlmacen {
    fn from(error: std::io::Error) -> Self {
        ErrorAlmacen::Io(error.to_string())
    }
}

pub type Resultado<T> = Result<T, ErrorAlmacen>;

// ============================================================
//  TAREAS: lectura
// ============================================================

#[derive(Debug, Deserialize, Default)]
struct FrontMatter {
    titulo: Option<String>,
    estado: Option<String>,
    prioridad: Option<String>,
    etiquetas: Option<Vec<String>>,
    fecha_limite: Option<NaiveDate>,
}

fn separar_front_matter(contenido: &str) -> (Option<String>, String) {
    let contenido = contenido.trim_start();
    if let Some(resto) = contenido.strip_prefix("---") {
        let resto = resto.strip_prefix('\n').unwrap_or(resto);
        if let Some(fin) = resto.find("\n---") {
            let bloque = resto[..fin].to_string();
            let cuerpo = resto[fin + 4..].trim_start_matches('\n').to_string();
            return (Some(bloque), cuerpo);
        }
    }
    (None, contenido.to_string())
}

fn normalizar_estado(valor: Option<&str>) -> String {
    match valor.map(|v| v.trim().to_lowercase()).as_deref() {
        Some("en_progreso") => "En_progreso".to_string(),
        Some("completado") => "Completado".to_string(),
        _ => "Por_hacer".to_string(),
    }
}

fn normalizar_prioridad(valor: Option<&str>) -> String {
    match valor.map(|v| v.trim().to_lowercase()).as_deref() {
        Some("alta") => "Alta".to_string(),
        Some("baja") => "Baja".to_string(),
        _ => "Media".to_string(),
    }
}

fn parsear_tarea(ruta_relativa: &str, contenido: &str) -> Tarea {
    let nombre_archivo = ruta_relativa
        .rsplit('/')
        .next()
        .unwrap_or(ruta_relativa)
        .trim_end_matches(".md")
        .to_string();

    let (bloque_yaml, cuerpo) = separar_front_matter(contenido);

    let front_matter = match bloque_yaml {
        Some(bloque) => match serde_yaml::from_str::<FrontMatter>(&bloque) {
            Ok(fm) => Some(fm),
            Err(e) => {
                return tarea_degradada(
                    ruta_relativa,
                    &nombre_archivo,
                    contenido,
                    Some(format!("YAML inválido: {e}")),
                );
            }
        },
        None => None,
    };

    let fm = front_matter.unwrap_or_default();
    let descripcion = Some(cuerpo.trim().to_string()).filter(|s| !s.is_empty());

    Tarea {
        id: ruta_relativa.to_string(),
        titulo: fm.titulo.unwrap_or(nombre_archivo),
        descripcion,
        prioridad: normalizar_prioridad(fm.prioridad.as_deref()),
        estado: normalizar_estado(fm.estado.as_deref()),
        fecha_limite: fm.fecha_limite,
        etiquetas: fm.etiquetas.unwrap_or_default(),
        error_formato: None,
        sincronizacion: EstadoGuardado::Guardada,
    }
}

fn tarea_degradada(
    ruta_relativa: &str,
    nombre_archivo: &str,
    contenido: &str,
    motivo: Option<String>,
) -> Tarea {
    Tarea {
        id: ruta_relativa.to_string(),
        titulo: nombre_archivo.to_string(),
        descripcion: Some(contenido.trim().to_string()).filter(|s| !s.is_empty()),
        prioridad: "Media".to_string(),
        estado: "Por_hacer".to_string(),
        fecha_limite: None,
        etiquetas: Vec::new(),
        error_formato: motivo,
        sincronizacion: EstadoGuardado::Guardada,
    }
}

/// Lee todas las tareas directamente de `<ruta_proyecto>/tareas/*.md`.
pub fn listar_tareas(ruta_proyecto: &Path) -> Resultado<Vec<Tarea>> {
    let carpeta = ruta_proyecto.join(CARPETA_TAREAS);
    if !carpeta.exists() {
        return Ok(Vec::new());
    }

    let mut tareas = Vec::new();
    for entrada in std::fs::read_dir(&carpeta)? {
        let entrada = entrada?;
        let ruta_archivo = entrada.path();
        if !ruta_archivo.is_file() {
            continue;
        }
        if ruta_archivo.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        let contenido = std::fs::read_to_string(&ruta_archivo)?;
        let ruta_relativa = format!("{CARPETA_TAREAS}/{}", entrada.file_name().to_string_lossy());
        tareas.push(parsear_tarea(&ruta_relativa, &contenido));
    }

    tareas.sort_by(|a, b| a.titulo.to_lowercase().cmp(&b.titulo.to_lowercase()));
    Ok(tareas)
}

// ============================================================
//  TAREAS: escritura en disco
// ============================================================

fn construir_markdown(
    titulo: &str,
    prioridad: &str,
    estado: &str,
    fecha_limite: Option<NaiveDate>,
    etiquetas: &[String],
    descripcion: Option<&str>,
) -> String {
    let mut yaml = String::new();
    yaml.push_str(&format!("titulo: {titulo}\n"));
    yaml.push_str(&format!("prioridad: {prioridad}\n"));
    yaml.push_str(&format!("estado: {estado}\n"));
    if let Some(fecha) = fecha_limite {
        yaml.push_str(&format!("fecha_limite: {}\n", fecha.format("%Y-%m-%d")));
    }
    if !etiquetas.is_empty() {
        yaml.push_str("etiquetas:\n");
        for etiqueta in etiquetas {
            yaml.push_str(&format!("  - {etiqueta}\n"));
        }
    }
    format!("---\n{yaml}---\n{}\n", descripcion.unwrap_or("").trim())
}

/// Crea o sobrescribe el .md de una tarea con su contenido actual: sirve
/// tanto para "crear" como para "actualizar", simplemente se escribe el
/// archivo tal cual está en memoria.
pub fn escribir_tarea(
    ruta_proyecto: &Path,
    ruta_relativa: &str,
    datos: &NuevaTarea,
) -> Resultado<()> {
    let contenido = construir_markdown(
        &datos.titulo,
        &datos.prioridad,
        &datos.estado,
        datos.fecha_limite,
        &datos.etiquetas,
        datos.descripcion.as_deref(),
    );
    let ruta_absoluta = ruta_proyecto.join(ruta_relativa);
    if let Some(carpeta) = ruta_absoluta.parent() {
        std::fs::create_dir_all(carpeta)?;
    }
    std::fs::write(ruta_absoluta, contenido)?;
    Ok(())
}

pub fn borrar_tarea(ruta_proyecto: &Path, ruta_relativa: &str) -> Resultado<()> {
    let ruta_absoluta = ruta_proyecto.join(ruta_relativa);
    if ruta_absoluta.exists() {
        std::fs::remove_file(ruta_absoluta)?;
    }
    Ok(())
}

// ============================================================
//  ETIQUETAS: se guardan en <proyecto>/etiquetas.yaml
// ============================================================

#[derive(Debug, Serialize, Deserialize)]
struct EtiquetaGuardada {
    nombre: String,
    color: String,
}

pub fn listar_etiquetas(ruta_proyecto: &Path) -> Resultado<Vec<Etiqueta>> {
    let ruta_archivo = ruta_proyecto.join(ARCHIVO_ETIQUETAS);
    if !ruta_archivo.exists() {
        return Ok(Vec::new());
    }
    let contenido = std::fs::read_to_string(&ruta_archivo)?;
    let etiquetas: Vec<EtiquetaGuardada> = serde_yaml::from_str(&contenido)
        .map_err(|e| ErrorAlmacen::Formato(format!("{ARCHIVO_ETIQUETAS} inválido: {e}")))?;

    Ok(etiquetas
        .into_iter()
        .map(|e| Etiqueta {
            id: e.nombre.clone(),
            nombre: e.nombre,
            color: e.color,
            sincronizacion: EstadoGuardado::Guardada,
        })
        .collect())
}

/// Sobrescribe `etiquetas.yaml` con la lista completa de etiquetas actuales.
/// Es más simple que ir aplicando altas una a una, y como es un archivo
/// pequeño no pasa nada por reescribirlo entero cada vez que se guarda.
pub fn escribir_etiquetas(ruta_proyecto: &Path, etiquetas: &[Etiqueta]) -> Resultado<()> {
    let guardadas: Vec<EtiquetaGuardada> = etiquetas
        .iter()
        .map(|e| EtiquetaGuardada {
            nombre: e.nombre.clone(),
            color: e.color.clone(),
        })
        .collect();
    let yaml = serde_yaml::to_string(&guardadas)
        .map_err(|e| ErrorAlmacen::Formato(format!("no se pudo serializar etiquetas: {e}")))?;
    std::fs::write(ruta_proyecto.join(ARCHIVO_ETIQUETAS), yaml)?;
    Ok(())
}

// ============================================================
//  PROYECTOS: preparar una carpeta local para Rustask
// ============================================================

/// Se asegura de que `ruta` exista y tenga la carpeta `tareas/`. No hace
/// nada relacionado con git: si el usuario quiere llevar sus tareas a un
/// repositorio, lo configura él mismo fuera de Rustask.
pub fn preparar_carpeta_proyecto(ruta: &Path) -> Resultado<()> {
    std::fs::create_dir_all(ruta)?;
    std::fs::create_dir_all(ruta.join(CARPETA_TAREAS))?;
    Ok(())
}

// ============================================================
//  SLUG del nombre de archivo
// ============================================================

pub fn generar_slug(titulo: &str, rutas_existentes: &[String]) -> String {
    let normalizado: String = titulo
        .trim()
        .to_lowercase()
        .chars()
        .map(quitar_acento)
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let base = colapsar_guiones(&normalizado);
    let base = if base.is_empty() {
        "tarea".to_string()
    } else {
        base
    };

    let ruta_de = |nombre: &str| format!("{CARPETA_TAREAS}/{nombre}.md");
    if !rutas_existentes.contains(&ruta_de(&base)) {
        return format!("{base}.md");
    }
    let mut sufijo = 2;
    loop {
        let candidato = format!("{base}-{sufijo}");
        if !rutas_existentes.contains(&ruta_de(&candidato)) {
            return format!("{candidato}.md");
        }
        sufijo += 1;
    }
}

fn quitar_acento(c: char) -> char {
    match c {
        'á' => 'a',
        'é' => 'e',
        'í' => 'i',
        'ó' => 'o',
        'ú' => 'u',
        'ñ' => 'n',
        'ü' => 'u',
        otro => otro,
    }
}

fn colapsar_guiones(texto: &str) -> String {
    let mut resultado = String::new();
    let mut anterior_fue_guion = false;
    for c in texto.chars() {
        if c == '-' {
            if !anterior_fue_guion && !resultado.is_empty() {
                resultado.push('-');
            }
            anterior_fue_guion = true;
        } else {
            resultado.push(c);
            anterior_fue_guion = false;
        }
    }
    resultado.trim_end_matches('-').to_string()
}
