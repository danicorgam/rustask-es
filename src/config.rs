use crate::models::Proyecto;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

// ------------------------------------------------------------
//  Registro local de proyectos
// ------------------------------------------------------------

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

pub fn listar_proyectos() -> Vec<Proyecto> {
    leer_config()
        .proyectos
        .into_iter()
        .map(|p| Proyecto {
            id: p.ruta,
            nombre_proyecto: p.nombre,
            descripcion_proyecto: p.descripcion,
            fecha_creacion: chrono::Local::now().naive_local(),
        })
        .collect()
}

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
    });
    guardar_config(&config)
}
