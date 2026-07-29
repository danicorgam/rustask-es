use crate::models::{MetodoPush, Proyecto};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

// ------------------------------------------------------------
//  Registro local de proyectos
// ------------------------------------------------------------
//
// Rustask ya no habla con la API de GitHub para nada: las tareas y
// etiquetas se leen y escriben directamente en un repositorio git que
// el usuario ya tiene clonado en su disco. Lo único que necesitamos
// recordar entre sesiones es qué carpetas locales corresponden a qué
// proyectos, y eso se guarda aquí.

#[derive(Debug, Serialize, Deserialize, Default)]
struct ConfigArchivo {
    #[serde(default)]
    proyectos: Vec<ProyectoGuardado>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ProyectoGuardado {
    nombre: String,
    descripcion: Option<String>,
    ruta: String,
    /// Recordado entre sesiones para no tener que elegir SSH/HTTPS cada vez
    /// que se sincroniza. Los proyectos guardados antes de que existiera
    /// esta opción simplemente no traen el campo (de ahí el `default`).
    #[serde(default)]
    metodo_push: Option<MetodoPush>,
}

fn ruta_config() -> Option<PathBuf> {
    dirs::config_dir().map(|base| base.join("rustask").join("config.yaml"))
}

fn leer_config() -> ConfigArchivo {
    ruta_config()
        .and_then(|ruta| std::fs::read_to_string(ruta).ok())
        .and_then(|contenido| serde_yaml::from_str(&contenido).ok())
        .unwrap_or_default()
}

fn guardar_config(config: &ConfigArchivo) -> std::io::Result<()> {
    let ruta = ruta_config().ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "No se pudo determinar el directorio de configuración del sistema",
        )
    })?;
    if let Some(carpeta) = ruta.parent() {
        std::fs::create_dir_all(carpeta)?;
    }
    let yaml = serde_yaml::to_string(config)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    std::fs::write(&ruta, yaml)
}

/// Proyectos que el usuario ya ha registrado en sesiones anteriores.
pub fn listar_proyectos() -> Vec<Proyecto> {
    leer_config()
        .proyectos
        .into_iter()
        .map(|p| Proyecto {
            id: p.ruta,
            nombre_proyecto: p.nombre,
            descripcion_proyecto: p.descripcion,
            // No tenemos una fecha de creación real (no viene de ninguna API);
            // usamos el momento en que se lista solo para poder mostrar algo.
            fecha_creacion: chrono::Local::now().naive_local(),
            metodo_push: p.metodo_push,
        })
        .collect()
}

/// Registra un nuevo proyecto local (carpeta + repo git) para que aparezca
/// en la lista la próxima vez que se abra Rustask.
pub fn registrar_proyecto(
    nombre: &str,
    descripcion: Option<&str>,
    ruta: &str,
) -> std::io::Result<()> {
    let mut config = leer_config();
    config.proyectos.push(ProyectoGuardado {
        nombre: nombre.to_string(),
        descripcion: descripcion.map(|s| s.to_string()),
        ruta: ruta.to_string(),
        metodo_push: None,
    });
    guardar_config(&config)
}

/// Recuerda, para la próxima vez, qué método de push (SSH/HTTPS) eligió el
/// usuario para este proyecto. Se llama justo después de un push exitoso
/// desde el popup de sincronización. Si el proyecto no está en el config
/// por alguna razón, no hace nada (no es un error grave: simplemente se
/// volverá a preguntar/detectar la próxima vez).
pub fn actualizar_metodo_push(ruta: &str, metodo: MetodoPush) -> std::io::Result<()> {
    let mut config = leer_config();
    if let Some(proyecto) = config.proyectos.iter_mut().find(|p| p.ruta == ruta) {
        proyecto.metodo_push = Some(metodo);
        guardar_config(&config)?;
    }
    Ok(())
}
