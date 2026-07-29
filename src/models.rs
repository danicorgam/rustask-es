use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Proyecto {
    pub id: String,
    pub nombre_proyecto: String,
    pub descripcion_proyecto: Option<String>,
    pub fecha_creacion: NaiveDateTime,
    /// Método de push que el usuario eligió la última vez para este
    /// proyecto (recordado entre sesiones). `None` significa que aún no se
    /// ha elegido nunca: en ese caso se detecta a partir de la URL del
    /// remoto `origin` la primera vez que se abre el popup de sincronizar.
    pub metodo_push: Option<MetodoPush>,
}

// ------------------------------------------------------------
//  Método de subida (push) a GitHub
// ------------------------------------------------------------
//
// El repo local puede tener su remoto `origin` configurado en SSH o en
// HTTPS. En vez de reescribir esa configuración, cuando el usuario elige
// un método distinto al del remoto simplemente se hace push a la URL
// equivalente (misma cuenta/repo, otro protocolo) sin tocar `.git/config`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MetodoPush {
    Ssh,
    Https,
}

impl MetodoPush {
    pub fn como_texto(&self) -> &'static str {
        match self {
            MetodoPush::Ssh => "SSH",
            MetodoPush::Https => "HTTPS",
        }
    }

    pub fn siguiente(&self) -> Self {
        match self {
            MetodoPush::Ssh => MetodoPush::Https,
            MetodoPush::Https => MetodoPush::Ssh,
        }
    }
}

impl Default for MetodoPush {
    fn default() -> Self {
        MetodoPush::Ssh
    }
}

// ------------------------------------------------------------
//  Estado de sincronización con el repositorio git
// ------------------------------------------------------------
//
// Las tareas y etiquetas viven primero en memoria (local) y solo se
// escriben en disco (y se hace commit + push) cuando el usuario pulsa
// Enter en el tablero. Este enum indica si un elemento ya está
// reflejado en el repositorio o si tiene cambios pendientes de guardar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EstadoSincronizacion {
    Sincronizada,
    PendienteCrear,
    PendienteActualizar,
    PendienteEliminar,
}

impl Default for EstadoSincronizacion {
    fn default() -> Self {
        EstadoSincronizacion::Sincronizada
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tarea {
    pub id: String,
    pub titulo: String,
    pub descripcion: Option<String>,
    pub prioridad: String,
    pub estado: String,
    pub fecha_limite: Option<NaiveDate>,
    pub etiquetas: Vec<String>,
    pub error_formato: Option<String>,
    #[serde(default)]
    pub sincronizacion: EstadoSincronizacion,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Etiqueta {
    pub id: String,
    pub nombre: String,
    pub color: String,
    #[serde(default)]
    pub sincronizacion: EstadoSincronizacion,
}

// ------------------------------------------------------------
//  Auxiliares
// ------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct NuevaTarea {
    pub titulo: String,
    pub descripcion: Option<String>,
    pub prioridad: String,
    pub estado: String,
    pub fecha_limite: Option<NaiveDate>,
    pub etiquetas: Vec<String>,
}
