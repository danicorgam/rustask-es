use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Proyecto {
    pub id: String,
    pub nombre_proyecto: String,
    pub descripcion_proyecto: Option<String>,
    pub fecha_creacion: NaiveDateTime,
}

// ------------------------------------------------------------
//  Estado de guardado en disco
// ------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EstadoGuardado {
    Guardada,
    PendienteCrear,
    PendienteActualizar,
    PendienteEliminar,
}

impl Default for EstadoGuardado {
    fn default() -> Self {
        EstadoGuardado::Guardada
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
    pub sincronizacion: EstadoGuardado,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Etiqueta {
    pub id: String,
    pub nombre: String,
    pub color: String,
    #[serde(default)]
    pub sincronizacion: EstadoGuardado,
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
