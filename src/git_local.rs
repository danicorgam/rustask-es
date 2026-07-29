use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::Command;

use crate::models::{EstadoSincronizacion, Etiqueta, MetodoPush, NuevaTarea, Tarea};

pub const CARPETA_TAREAS: &str = "tareas";
const ARCHIVO_ETIQUETAS: &str = "etiquetas.yaml";

// ============================================================
//  ERRORES
// ============================================================

#[derive(Debug)]
pub enum ErrorGit {
    Io(String),
    Git(String),
    Formato(String),
}

impl std::fmt::Display for ErrorGit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErrorGit::Io(msg) => write!(f, "Error de E/S: {msg}"),
            ErrorGit::Git(msg) => write!(f, "git: {msg}"),
            ErrorGit::Formato(msg) => write!(f, "Formato inválido: {msg}"),
        }
    }
}

impl From<std::io::Error> for ErrorGit {
    fn from(error: std::io::Error) -> Self {
        ErrorGit::Io(error.to_string())
    }
}

pub type Resultado<T> = Result<T, ErrorGit>;

// ============================================================
//  UTILIDADES DE REPOSITORIO
// ============================================================

pub fn es_repositorio_git(ruta: &Path) -> bool {
    ruta.join(".git").exists()
}

/// Ejecuta `git <args...>` con el directorio de trabajo puesto en `ruta_repo`.
/// Devuelve stdout si el comando terminó con éxito, o un ErrorGit::Git con el
/// stderr si no.
fn ejecutar_git(ruta_repo: &Path, args: &[&str]) -> Resultado<String> {
    let salida = Command::new("git")
        .args(args)
        .current_dir(ruta_repo)
        .output()
        .map_err(|e| ErrorGit::Io(format!("no se pudo ejecutar `git {}`: {e}", args.join(" "))))?;

    if salida.status.success() {
        Ok(String::from_utf8_lossy(&salida.stdout).to_string())
    } else {
        Err(ErrorGit::Git(
            String::from_utf8_lossy(&salida.stderr).trim().to_string(),
        ))
    }
}

/// Resumen de lo que pasó al intentar subir los cambios. El commit local
/// puede haber tenido éxito aunque el push falle (sin red, sin credenciales
/// configuradas, etc.); en ese caso no se pierde nada, solo falta el `git
/// push` que el usuario puede reintentar más tarde.
pub struct ResumenSync {
    pub hubo_commit: bool,
    pub push_ok: bool,
    pub error_push: Option<String>,
}

// ------------------------------------------------------------
//  SSH <-> HTTPS: no tocamos `.git/config`, solo calculamos la URL
//  equivalente para el método elegido y le pasamos esa URL a `git push`.
// ------------------------------------------------------------

/// URL configurada actualmente para el remoto `origin`.
fn url_remota_actual(ruta_repo: &Path) -> Resultado<String> {
    Ok(ejecutar_git(ruta_repo, &["remote", "get-url", "origin"])?
        .trim()
        .to_string())
}

/// Extrae `(owner, repo)` de una URL de GitHub en formato SSH o HTTPS.
/// Devuelve `None` si la URL no es reconocible (remoto que no es de GitHub,
/// alias definido en `~/.ssh/config`, etc.) para poder caer al `git push`
/// normal en ese caso.
fn owner_y_repo_github(url: &str) -> Option<(String, String)> {
    let sin_git = url.strip_suffix(".git").unwrap_or(url);
    let resto = sin_git
        .strip_prefix("git@github.com:")
        .or_else(|| sin_git.strip_prefix("https://github.com/"))
        .or_else(|| sin_git.strip_prefix("ssh://git@github.com/"))?;
    let mut partes = resto.splitn(2, '/');
    let owner = partes.next()?.to_string();
    let repo = partes.next()?.to_string();
    if owner.is_empty() || repo.is_empty() {
        return None;
    }
    Some((owner, repo))
}

/// Traduce la URL del remoto al método de push pedido, manteniendo la misma
/// cuenta y repositorio.
fn convertir_url_remota(url: &str, metodo: MetodoPush) -> Option<String> {
    let (owner, repo) = owner_y_repo_github(url)?;
    Some(match metodo {
        MetodoPush::Ssh => format!("git@github.com:{owner}/{repo}.git"),
        MetodoPush::Https => format!("https://github.com/{owner}/{repo}.git"),
    })
}

/// Adivina si el remoto `origin` está configurado en SSH o HTTPS, para
/// preseleccionar algo razonable la primera vez que se abre el popup de
/// sincronizar en un proyecto (antes de que el usuario haya elegido nunca).
pub fn detectar_metodo_remoto(ruta_repo: &Path) -> MetodoPush {
    match url_remota_actual(ruta_repo) {
        Ok(url) if url.starts_with("https://") => MetodoPush::Https,
        _ => MetodoPush::Ssh,
    }
}

/// `git add -A` + `git commit -m mensaje` + `git push`, en la carpeta del
/// proyecto. Esto es lo único que toca a GitHub: ocurre una sola vez, al
/// confirmar el popup de sincronización, nunca en cada tecla.
///
/// El push se hace al método elegido por el usuario (SSH o HTTPS) sin
/// reescribir el remoto `origin` guardado en `.git/config`: se calcula la
/// URL equivalente y se le pasa explícitamente a `git push <url> HEAD`. Si
/// el remoto no es una URL de GitHub reconocible, se cae al `git push` de
/// siempre (usando lo que ya esté configurado).
pub fn confirmar_y_subir(
    ruta_repo: &Path,
    mensaje: &str,
    metodo: MetodoPush,
) -> Resultado<ResumenSync> {
    ejecutar_git(ruta_repo, &["add", "-A"])?;

    let hubo_commit = match ejecutar_git(ruta_repo, &["commit", "-m", mensaje]) {
        Ok(_) => true,
        // Si no había nada nuevo que registrar (p. ej. un commit anterior ya
        // se hizo pero el push había fallado) no lo tratamos como un error.
        Err(ErrorGit::Git(msg)) if msg.to_lowercase().contains("nothing to commit") => false,
        Err(otro) => return Err(otro),
    };

    let url_objetivo = url_remota_actual(ruta_repo)
        .ok()
        .and_then(|actual| convertir_url_remota(&actual, metodo));

    let resultado_push = match &url_objetivo {
        Some(url) => ejecutar_git(ruta_repo, &["push", url, "HEAD"]),
        None => ejecutar_git(ruta_repo, &["push"]),
    };

    match resultado_push {
        Ok(_) => Ok(ResumenSync {
            hubo_commit,
            push_ok: true,
            error_push: None,
        }),
        Err(e) => Ok(ResumenSync {
            hubo_commit,
            push_ok: false,
            error_push: Some(e.to_string()),
        }),
    }
}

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
        sincronizacion: EstadoSincronizacion::Sincronizada,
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
        sincronizacion: EstadoSincronizacion::Sincronizada,
    }
}

/// Lee todas las tareas directamente de `<ruta_repo>/tareas/*.md`.
pub fn listar_tareas(ruta_repo: &Path) -> Resultado<Vec<Tarea>> {
    let carpeta = ruta_repo.join(CARPETA_TAREAS);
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
//  TAREAS: escritura (solo en disco; el commit lo hace confirmar_y_subir)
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

/// Crea o sobrescribe el .md de una tarea con su contenido actual. Al no
/// depender de ningún `sha` remoto, sirve tanto para "crear" como para
/// "actualizar": simplemente se escribe el archivo tal cual está en memoria.
pub fn escribir_tarea(ruta_repo: &Path, ruta_relativa: &str, datos: &NuevaTarea) -> Resultado<()> {
    let contenido = construir_markdown(
        &datos.titulo,
        &datos.prioridad,
        &datos.estado,
        datos.fecha_limite,
        &datos.etiquetas,
        datos.descripcion.as_deref(),
    );
    let ruta_absoluta = ruta_repo.join(ruta_relativa);
    if let Some(carpeta) = ruta_absoluta.parent() {
        std::fs::create_dir_all(carpeta)?;
    }
    std::fs::write(ruta_absoluta, contenido)?;
    Ok(())
}

pub fn borrar_tarea(ruta_repo: &Path, ruta_relativa: &str) -> Resultado<()> {
    let ruta_absoluta = ruta_repo.join(ruta_relativa);
    if ruta_absoluta.exists() {
        std::fs::remove_file(ruta_absoluta)?;
    }
    Ok(())
}

// ============================================================
//  ETIQUETAS: se guardan en <repo>/etiquetas.yaml
// ============================================================

#[derive(Debug, Serialize, Deserialize)]
struct EtiquetaGuardada {
    nombre: String,
    color: String,
}

pub fn listar_etiquetas(ruta_repo: &Path) -> Resultado<Vec<Etiqueta>> {
    let ruta_archivo = ruta_repo.join(ARCHIVO_ETIQUETAS);
    if !ruta_archivo.exists() {
        return Ok(Vec::new());
    }
    let contenido = std::fs::read_to_string(&ruta_archivo)?;
    let etiquetas: Vec<EtiquetaGuardada> = serde_yaml::from_str(&contenido)
        .map_err(|e| ErrorGit::Formato(format!("{ARCHIVO_ETIQUETAS} inválido: {e}")))?;

    Ok(etiquetas
        .into_iter()
        .map(|e| Etiqueta {
            id: e.nombre.clone(),
            nombre: e.nombre,
            color: e.color,
            sincronizacion: EstadoSincronizacion::Sincronizada,
        })
        .collect())
}

/// Sobrescribe `etiquetas.yaml` con la lista completa de etiquetas actuales.
/// Es más simple que ir aplicando altas una a una, y como es un archivo
/// pequeño no pasa nada por reescribirlo entero cada vez que se sincroniza.
pub fn escribir_etiquetas(ruta_repo: &Path, etiquetas: &[Etiqueta]) -> Resultado<()> {
    let guardadas: Vec<EtiquetaGuardada> = etiquetas
        .iter()
        .map(|e| EtiquetaGuardada {
            nombre: e.nombre.clone(),
            color: e.color.clone(),
        })
        .collect();
    let yaml = serde_yaml::to_string(&guardadas)
        .map_err(|e| ErrorGit::Formato(format!("no se pudo serializar etiquetas: {e}")))?;
    std::fs::write(ruta_repo.join(ARCHIVO_ETIQUETAS), yaml)?;
    Ok(())
}

// ============================================================
//  PROYECTOS: preparar una carpeta local como repo de rustask
// ============================================================

/// Se asegura de que `ruta` exista, sea un repositorio git (inicializándolo
/// si hace falta) y tenga la carpeta `tareas/`.
pub fn preparar_repositorio(ruta: &Path) -> Resultado<()> {
    std::fs::create_dir_all(ruta)?;
    if !es_repositorio_git(ruta) {
        ejecutar_git(ruta, &["init"])?;
    }
    std::fs::create_dir_all(ruta.join(CARPETA_TAREAS))?;
    Ok(())
}

// ============================================================
//  SLUG del nombre de archivo (igual que antes)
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
