use crossterm::event::{KeyCode, KeyEvent};
use std::path::PathBuf;

use crate::almacen;
use crate::config;
use crate::models::{EstadoGuardado, Etiqueta, NuevaTarea, Proyecto, Tarea};

pub const COLORES_ETIQUETA: [&str; 6] = [
    "#e24b4a", // rojo
    "#ef9f27", // ámbar
    "#5dcaa5", // verde
    "#378add", // azul
    "#7f77dd", // morado
    "#d4537e", // rosa
];

// ============================================================
//  MODOS DE LA APLICACIÓN
// ============================================================

#[derive(Debug, Clone, PartialEq)]
pub enum Modo {
    SeleccionProyecto,
    Navegacion,
    FormularioNuevoProyecto(FormularioProyecto),
    FormularioNuevaTarea(FormularioTarea),
    FormularioNuevaEtiqueta(FormularioEtiqueta),
    // Confirmación simple antes de escribir los cambios pendientes en
    // disco (sin nada de git de por medio).
    ConfirmarGuardado,
    // Marcar/desmarcar las etiquetas de la tarea resaltada.
    AsignarEtiquetas(SeleccionEtiquetas),
    // Elegir una etiqueta (o "todas") para filtrar el tablero. El valor es
    // el cursor dentro de la lista (0 = "todas", 1..N = etiquetas).
    FiltrarEtiquetas(usize),
    Confirmacion(AccionConfirmable),
    Ayuda,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccionConfirmable {
    EliminarTarea(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeleccionEtiquetas {
    pub id_tarea: String,
    pub cursor: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CampoProyecto {
    Nombre,
    Descripcion,
    Ruta,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormularioProyecto {
    pub nombre: String,
    pub descripcion: String,
    /// Carpeta local donde está (o se creará) este proyecto.
    pub ruta: String,
    pub campo_activo: CampoProyecto,
}

impl FormularioProyecto {
    pub fn nuevo() -> Self {
        Self {
            nombre: String::new(),
            descripcion: String::new(),
            ruta: String::new(),
            campo_activo: CampoProyecto::Nombre,
        }
    }

    fn texto_campo_activo_mut(&mut self) -> &mut String {
        match self.campo_activo {
            CampoProyecto::Nombre => &mut self.nombre,
            CampoProyecto::Descripcion => &mut self.descripcion,
            CampoProyecto::Ruta => &mut self.ruta,
        }
    }
}

// ---------- Formulario: nueva tarea ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CampoTarea {
    Titulo,
    Descripcion,
    Prioridad,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prioridad {
    Alta,
    Media,
    Baja,
}

impl Prioridad {
    pub fn como_estado_bd(&self) -> &'static str {
        match self {
            Prioridad::Alta => "Alta",
            Prioridad::Media => "Media",
            Prioridad::Baja => "Baja",
        }
    }

    pub fn siguiente(&self) -> Self {
        match self {
            Prioridad::Alta => Prioridad::Media,
            Prioridad::Media => Prioridad::Baja,
            Prioridad::Baja => Prioridad::Alta,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormularioTarea {
    pub titulo: String,
    pub descripcion: String,
    pub prioridad: Prioridad,
    pub campo_activo: CampoTarea,
}

impl FormularioTarea {
    pub fn nuevo() -> Self {
        Self {
            titulo: String::new(),
            descripcion: String::new(),
            prioridad: Prioridad::Media,
            campo_activo: CampoTarea::Titulo,
        }
    }

    fn texto_campo_activo_mut(&mut self) -> Option<&mut String> {
        match self.campo_activo {
            CampoTarea::Titulo => Some(&mut self.titulo),
            CampoTarea::Descripcion => Some(&mut self.descripcion),
            CampoTarea::Prioridad => None, // la prioridad no se escribe, se alterna
        }
    }
}

// ---------- Formulario: nueva etiqueta ----------

#[derive(Debug, Clone, PartialEq)]
pub struct FormularioEtiqueta {
    pub nombre: String,
    pub color_indice: usize,
}

impl FormularioEtiqueta {
    pub fn nuevo() -> Self {
        Self {
            nombre: String::new(),
            color_indice: 0,
        }
    }

    pub fn color_actual(&self) -> &'static str {
        COLORES_ETIQUETA[self.color_indice]
    }
}

// ============================================================
//  COLUMNAS DEL TABLERO
// ============================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Columna {
    PorHacer,
    EnProgreso,
    Completado,
}

impl Columna {
    pub fn como_estado_bd(&self) -> &'static str {
        match self {
            Columna::PorHacer => "Por_hacer",
            Columna::EnProgreso => "En_progreso",
            Columna::Completado => "Completado",
        }
    }

    pub fn siguiente(&self) -> Self {
        match self {
            Columna::PorHacer => Columna::EnProgreso,
            Columna::EnProgreso => Columna::Completado,
            Columna::Completado => Columna::PorHacer,
        }
    }

    pub fn anterior(&self) -> Self {
        match self {
            Columna::PorHacer => Columna::Completado,
            Columna::EnProgreso => Columna::PorHacer,
            Columna::Completado => Columna::EnProgreso,
        }
    }
}

// ============================================================
//  ESTADO GLOBAL DE LA APLICACIÓN
// ============================================================

pub struct App {
    // -- Datos cargados desde el repo local --
    pub proyectos: Vec<Proyecto>,
    pub proyecto_actual: Option<Proyecto>,
    pub tareas: Vec<Tarea>,
    pub etiquetas: Vec<Etiqueta>,
    /// Si hay una etiqueta activa, el tablero solo muestra tareas que la tengan.
    pub filtro_etiqueta: Option<String>,

    pub proyecto_seleccionado: usize,
    pub columna_seleccionada: Columna,
    pub tarea_seleccionada: usize,

    // -- Control de la aplicación --
    pub modo: Modo,
    pub mensaje_error: Option<String>,
    pub debe_salir: bool,
    pub cargando: bool,
}

impl App {
    pub fn new() -> Self {
        Self {
            proyectos: Vec::new(),
            proyecto_actual: None,
            tareas: Vec::new(),
            etiquetas: Vec::new(),
            filtro_etiqueta: None,
            proyecto_seleccionado: 0,
            columna_seleccionada: Columna::PorHacer,
            tarea_seleccionada: 0,
            modo: Modo::SeleccionProyecto,
            mensaje_error: None,
            debe_salir: false,
            cargando: false,
        }
    }

    // ========================================================
    //  LECTURAS (todas locales: disco + el config.yaml de rustask)
    // ========================================================

    pub fn cargar_proyectos(&mut self) {
        self.proyectos = config::listar_proyectos();
        if self.proyecto_seleccionado >= self.proyectos.len() {
            self.proyecto_seleccionado = self.proyectos.len().saturating_sub(1);
        }
    }

    pub fn cargar_etiquetas(&mut self) {
        let Some(proyecto) = &self.proyecto_actual else {
            self.etiquetas = Vec::new();
            return;
        };
        let ruta_proyecto = PathBuf::from(&proyecto.id);
        match almacen::listar_etiquetas(&ruta_proyecto) {
            Ok(etiquetas) => self.etiquetas = etiquetas,
            Err(e) => self.mensaje_error = Some(format!("Error al cargar etiquetas: {e}")),
        }
    }

    fn abrir_proyecto(&mut self, proyecto: Proyecto) {
        let ruta_proyecto = PathBuf::from(&proyecto.id);
        if !ruta_proyecto.exists() {
            self.mensaje_error = Some(format!("La carpeta '{}' no existe.", proyecto.id));
            return;
        }
        self.proyecto_actual = Some(proyecto);
        self.columna_seleccionada = Columna::PorHacer;
        self.tarea_seleccionada = 0;
        self.filtro_etiqueta = None;
        self.modo = Modo::Navegacion;
        self.recargar_tareas();
        self.cargar_etiquetas();
    }

    fn recargar_tareas(&mut self) {
        let Some(proyecto) = &self.proyecto_actual else {
            return;
        };
        let ruta_proyecto = PathBuf::from(&proyecto.id);
        match almacen::listar_tareas(&ruta_proyecto) {
            Ok(tareas) => {
                self.tareas = tareas;
                self.mensaje_error = None;
                let total = self.tareas_en_columna(self.columna_seleccionada).len();
                if self.tarea_seleccionada >= total {
                    self.tarea_seleccionada = total.saturating_sub(1);
                }
            }
            Err(e) => {
                self.mensaje_error = Some(format!("Error al leer las tareas del repositorio: {e}"))
            }
        }
    }

    pub fn tareas_en_columna(&self, columna: Columna) -> Vec<&Tarea> {
        self.tareas
            .iter()
            .filter(|t| {
                t.estado == columna.como_estado_bd()
                    && t.sincronizacion != EstadoGuardado::PendienteEliminar
            })
            .filter(|t| match &self.filtro_etiqueta {
                Some(id) => t.etiquetas.iter().any(|n| n == id),
                None => true,
            })
            .collect()
    }

    /// Usado por la UI para pintar los checkboxes de "etiquetas de la tarea".
    pub fn etiqueta_asignada(&self, id_tarea: &str, nombre_etiqueta: &str) -> bool {
        self.tareas
            .iter()
            .find(|t| t.id == id_tarea)
            .map(|t| t.etiquetas.iter().any(|n| n == nombre_etiqueta))
            .unwrap_or(false)
    }

    // ========================================================
    //  CAMBIOS PENDIENTES / GUARDADO
    // ========================================================
    //
    // Las acciones que modifican tareas o etiquetas (crear, mover, borrar,
    // asignar etiquetas, crear etiqueta) NO tocan el disco en el momento:
    // solo actualizan el estado local en memoria y marcan el elemento como
    // pendiente. La escritura real (los .md / etiquetas.yaml) ocurre cuando
    // el usuario pulsa Enter en el tablero y confirma, mediante
    // `guardar_cambios`.

    pub fn hay_cambios_pendientes(&self) -> bool {
        self.tareas
            .iter()
            .any(|t| t.sincronizacion != EstadoGuardado::Guardada)
            || self
                .etiquetas
                .iter()
                .any(|e| e.sincronizacion != EstadoGuardado::Guardada)
    }

    pub fn contar_cambios_pendientes(&self) -> usize {
        let tareas = self
            .tareas
            .iter()
            .filter(|t| t.sincronizacion != EstadoGuardado::Guardada)
            .count();
        let etiquetas = self
            .etiquetas
            .iter()
            .filter(|e| e.sincronizacion != EstadoGuardado::Guardada)
            .count();
        tareas + etiquetas
    }

    /// Escribe en disco todos los cambios pendientes (tareas y etiquetas),
    /// como archivos de texto normales. No toca git ni ningún remoto: lo
    /// que el usuario haga después con esos archivos es cosa suya.
    pub fn guardar_cambios(&mut self) {
        let Some(proyecto) = self.proyecto_actual.clone() else {
            return;
        };
        if !self.hay_cambios_pendientes() {
            return;
        }
        let ruta_proyecto = PathBuf::from(&proyecto.id);

        self.cargando = true;
        let mut errores: Vec<String> = Vec::new();

        // 1) Etiquetas: si hay alguna nueva, reescribimos etiquetas.yaml entero.
        let hay_etiquetas_pendientes = self
            .etiquetas
            .iter()
            .any(|e| e.sincronizacion != EstadoGuardado::Guardada);
        if hay_etiquetas_pendientes {
            match almacen::escribir_etiquetas(&ruta_proyecto, &self.etiquetas) {
                Ok(_) => {
                    for etiqueta in self.etiquetas.iter_mut() {
                        etiqueta.sincronizacion = EstadoGuardado::Guardada;
                    }
                }
                Err(e) => errores.push(format!("etiquetas: {e}")),
            }
        }

        // 2) Tareas eliminadas.
        let tareas_a_eliminar: Vec<Tarea> = self
            .tareas
            .iter()
            .filter(|t| t.sincronizacion == EstadoGuardado::PendienteEliminar)
            .cloned()
            .collect();
        for tarea in tareas_a_eliminar {
            match almacen::borrar_tarea(&ruta_proyecto, &tarea.id) {
                Ok(_) => self.tareas.retain(|t| t.id != tarea.id),
                Err(e) => errores.push(format!("eliminar «{}»: {e}", tarea.titulo)),
            }
        }

        // 3) Tareas nuevas o modificadas (mover de columna, asignar
        //    etiquetas...): en ambos casos basta con (re)escribir el archivo.
        let tareas_a_escribir: Vec<Tarea> = self
            .tareas
            .iter()
            .filter(|t| {
                matches!(
                    t.sincronizacion,
                    EstadoGuardado::PendienteCrear | EstadoGuardado::PendienteActualizar
                )
            })
            .cloned()
            .collect();
        for tarea in tareas_a_escribir {
            let datos = NuevaTarea {
                titulo: tarea.titulo.clone(),
                descripcion: tarea.descripcion.clone(),
                prioridad: tarea.prioridad.clone(),
                estado: tarea.estado.clone(),
                fecha_limite: tarea.fecha_limite,
                etiquetas: tarea.etiquetas.clone(),
            };
            match almacen::escribir_tarea(&ruta_proyecto, &tarea.id, &datos) {
                Ok(_) => {
                    if let Some(t) = self.tareas.iter_mut().find(|t| t.id == tarea.id) {
                        t.sincronizacion = EstadoGuardado::Guardada;
                    }
                }
                Err(e) => errores.push(format!("escribir «{}»: {e}", tarea.titulo)),
            }
        }

        self.mensaje_error = if errores.is_empty() {
            None
        } else {
            Some(format!(
                "Hubo errores al escribir algunos cambios: {}",
                errores.join("; ")
            ))
        };

        self.cargando = false;
    }

    fn tarea_resaltada(&self) -> Option<Tarea> {
        self.tareas_en_columna(self.columna_seleccionada)
            .get(self.tarea_seleccionada)
            .map(|t| (*t).clone())
    }

    // ========================================================
    //  BUCLE PRINCIPAL DE EVENTOS
    // ========================================================

    pub async fn manejar_tecla(&mut self, tecla: KeyEvent) {
        if tecla.code == KeyCode::Esc && self.mensaje_error.is_some() {
            self.mensaje_error = None;
            return;
        }

        match self.modo.clone() {
            Modo::SeleccionProyecto => self.tecla_seleccion_proyecto(tecla),
            Modo::Navegacion => self.tecla_navegacion(tecla),
            Modo::FormularioNuevoProyecto(form) => self.tecla_formulario_proyecto(tecla, form),
            Modo::FormularioNuevaTarea(form) => self.tecla_formulario_tarea(tecla, form),
            Modo::FormularioNuevaEtiqueta(form) => self.tecla_formulario_etiqueta(tecla, form),
            Modo::ConfirmarGuardado => self.tecla_confirmar_guardado(tecla),
            Modo::AsignarEtiquetas(sel) => self.tecla_asignar_etiquetas(tecla, sel),
            Modo::FiltrarEtiquetas(cursor) => self.tecla_filtrar_etiquetas(tecla, cursor),
            Modo::Confirmacion(accion) => self.tecla_confirmacion(tecla, accion),
            Modo::Ayuda => self.tecla_ayuda(tecla),
        }
    }

    // -- Modo: selección de proyecto --

    fn tecla_seleccion_proyecto(&mut self, tecla: KeyEvent) {
        match tecla.code {
            KeyCode::Char('q') => self.debe_salir = true,
            KeyCode::Char('n') => {
                self.modo = Modo::FormularioNuevoProyecto(FormularioProyecto::nuevo())
            }
            KeyCode::Down => {
                if !self.proyectos.is_empty() {
                    self.proyecto_seleccionado =
                        (self.proyecto_seleccionado + 1) % self.proyectos.len();
                }
            }
            KeyCode::Up => {
                if !self.proyectos.is_empty() {
                    self.proyecto_seleccionado =
                        (self.proyecto_seleccionado + self.proyectos.len() - 1)
                            % self.proyectos.len();
                }
            }
            KeyCode::Enter => {
                if let Some(proyecto) = self.proyectos.get(self.proyecto_seleccionado).cloned() {
                    self.abrir_proyecto(proyecto);
                }
            }
            _ => {}
        }
    }

    // ---- Modo: navegación por el tablero (el modo "normal") ----------------------------------------------------------------------------------------
    fn tecla_navegacion(&mut self, tecla: KeyEvent) {
        match tecla.code {
            KeyCode::Char('q') => {
                if self.hay_cambios_pendientes() && self.mensaje_error.is_none() {
                    self.mensaje_error = Some(
                        "Tienes cambios sin guardar. Pulsa Enter para guardarlos, o vuelve a pulsar Q para salir sin guardar."
                            .into(),
                    );
                } else {
                    self.debe_salir = true;
                }
            }
            KeyCode::Char('?') => self.modo = Modo::Ayuda,
            KeyCode::Char('p') => {
                if self.hay_cambios_pendientes() {
                    self.mensaje_error = Some(
                        "Tienes cambios sin guardar. Pulsa Enter para guardarlos antes de cambiar de proyecto.".into(),
                    );
                } else {
                    self.proyecto_actual = None;
                    self.modo = Modo::SeleccionProyecto;
                }
            }
            KeyCode::Char('n') => self.modo = Modo::FormularioNuevaTarea(FormularioTarea::nuevo()),
            KeyCode::Char('e') => {
                self.modo = Modo::FormularioNuevaEtiqueta(FormularioEtiqueta::nuevo())
            }

            // T: asignar/quitar etiquetas de la tarea resaltada.
            KeyCode::Char('t') => {
                if self.etiquetas.is_empty() {
                    self.mensaje_error =
                        Some("Todavía no hay etiquetas. Crea una primero con [E].".into());
                } else if let Some(tarea) = self.tarea_resaltada() {
                    self.modo = Modo::AsignarEtiquetas(SeleccionEtiquetas {
                        id_tarea: tarea.id,
                        cursor: 0,
                    });
                }
            }

            // F: filtrar el tablero por una etiqueta (o quitar el filtro).
            KeyCode::Char('f') => {
                let cursor_inicial = match &self.filtro_etiqueta {
                    Some(id) => self
                        .etiquetas
                        .iter()
                        .position(|e| &e.id == id)
                        .map(|i| i + 1)
                        .unwrap_or(0),
                    None => 0,
                };
                self.modo = Modo::FiltrarEtiquetas(cursor_inicial);
            }

            // Enter abre una confirmación sencilla antes de escribir los
            // cambios pendientes en disco. No hay ningún git de por medio.
            KeyCode::Enter => {
                if !self.hay_cambios_pendientes() {
                    self.mensaje_error = Some("No hay cambios pendientes que guardar.".into());
                } else {
                    self.modo = Modo::ConfirmarGuardado;
                }
            }

            KeyCode::Down => {
                let total = self.tareas_en_columna(self.columna_seleccionada).len();
                if total > 0 {
                    self.tarea_seleccionada = (self.tarea_seleccionada + 1) % total;
                }
            }
            KeyCode::Up => {
                let total = self.tareas_en_columna(self.columna_seleccionada).len();
                if total > 0 {
                    self.tarea_seleccionada = (self.tarea_seleccionada + total - 1) % total;
                }
            }

            KeyCode::Left => {
                self.columna_seleccionada = self.columna_seleccionada.anterior();
                self.tarea_seleccionada = 0;
            }
            KeyCode::Right => {
                self.columna_seleccionada = self.columna_seleccionada.siguiente();
                self.tarea_seleccionada = 0;
            }

            KeyCode::Char('m') => {
                if self.proyecto_actual.is_none() {
                    return;
                }
                let columna_destino = self.columna_seleccionada.siguiente();
                let nuevo_estado = columna_destino.como_estado_bd().to_string();
                if let Some(tarea) = self.tarea_resaltada() {
                    if let Some(t) = self.tareas.iter_mut().find(|t| t.id == tarea.id) {
                        t.estado = nuevo_estado;
                        if t.sincronizacion == EstadoGuardado::Guardada {
                            t.sincronizacion = EstadoGuardado::PendienteActualizar;
                        }
                    }
                    // El foco sigue a la tarea: nos movemos a la columna de
                    // destino y la dejamos resaltada allí (normalmente al final).
                    self.columna_seleccionada = columna_destino;
                    let posicion = self
                        .tareas_en_columna(columna_destino)
                        .iter()
                        .position(|t| t.id == tarea.id)
                        .unwrap_or(0);
                    self.tarea_seleccionada = posicion;
                } else {
                    let total = self.tareas_en_columna(self.columna_seleccionada).len();
                    if self.tarea_seleccionada >= total {
                        self.tarea_seleccionada = total.saturating_sub(1);
                    }
                }
            }

            KeyCode::Char('d') => {
                if let Some(tarea) = self.tarea_resaltada() {
                    self.modo = Modo::Confirmacion(AccionConfirmable::EliminarTarea(tarea.id));
                }
            }

            KeyCode::Char('r') => {
                if self.hay_cambios_pendientes() {
                    self.mensaje_error = Some(
                        "Tienes cambios sin guardar. Pulsa Enter para guardarlos antes de refrescar.".into(),
                    );
                } else {
                    self.recargar_tareas();
                }
            }

            _ => {}
        }
    }

    // ---- Modo: formulario de nuevo proyecto ------------------------------------------------------------------------------------------------------
    fn tecla_formulario_proyecto(&mut self, tecla: KeyEvent, mut form: FormularioProyecto) {
        match tecla.code {
            KeyCode::Esc => self.modo = Modo::SeleccionProyecto,
            KeyCode::Tab => {
                form.campo_activo = match form.campo_activo {
                    CampoProyecto::Nombre => CampoProyecto::Descripcion,
                    CampoProyecto::Descripcion => CampoProyecto::Ruta,
                    CampoProyecto::Ruta => CampoProyecto::Nombre,
                };
                self.modo = Modo::FormularioNuevoProyecto(form);
            }
            KeyCode::Char(c) => {
                form.texto_campo_activo_mut().push(c);
                self.modo = Modo::FormularioNuevoProyecto(form);
            }
            KeyCode::Backspace => {
                form.texto_campo_activo_mut().pop();
                self.modo = Modo::FormularioNuevoProyecto(form);
            }
            KeyCode::Enter => {
                if form.nombre.trim().is_empty() {
                    self.mensaje_error = Some("El nombre del proyecto no puede estar vacío".into());
                    self.modo = Modo::FormularioNuevoProyecto(form);
                    return;
                }
                if form.ruta.trim().is_empty() {
                    self.mensaje_error =
                        Some("La ruta local del repositorio no puede estar vacía".into());
                    self.modo = Modo::FormularioNuevoProyecto(form);
                    return;
                }

                let nombre = form.nombre.trim().to_string();
                let descripcion = (!form.descripcion.trim().is_empty())
                    .then(|| form.descripcion.trim().to_string());
                let ruta = form.ruta.trim().to_string();
                let ruta_path = PathBuf::from(&ruta);

                if let Err(e) = almacen::preparar_carpeta_proyecto(&ruta_path) {
                    self.mensaje_error =
                        Some(format!("No se pudo preparar la carpeta en '{ruta}': {e}"));
                    self.modo = Modo::FormularioNuevoProyecto(form);
                    return;
                }
                if let Err(e) = config::registrar_proyecto(&nombre, descripcion.as_deref(), &ruta)
                {
                    self.mensaje_error = Some(format!("No se pudo guardar el proyecto: {e}"));
                    self.modo = Modo::FormularioNuevoProyecto(form);
                    return;
                }

                self.cargar_proyectos();
                let proyecto = Proyecto {
                    id: ruta,
                    nombre_proyecto: nombre,
                    descripcion_proyecto: descripcion,
                    fecha_creacion: chrono::Local::now().naive_local(),
                };
                self.abrir_proyecto(proyecto);
            }
            _ => self.modo = Modo::FormularioNuevoProyecto(form),
        }
    }

    // ---- Modo: formulario de nueva tarea ----------------------------------------------------------------------------------------------------------
    fn tecla_formulario_tarea(&mut self, tecla: KeyEvent, mut form: FormularioTarea) {
        match tecla.code {
            KeyCode::Esc => self.modo = Modo::Navegacion,
            KeyCode::Tab => {
                form.campo_activo = match form.campo_activo {
                    CampoTarea::Titulo => CampoTarea::Descripcion,
                    CampoTarea::Descripcion => CampoTarea::Prioridad,
                    CampoTarea::Prioridad => CampoTarea::Titulo,
                };
                self.modo = Modo::FormularioNuevaTarea(form);
            }
            KeyCode::Left | KeyCode::Right if form.campo_activo == CampoTarea::Prioridad => {
                form.prioridad = form.prioridad.siguiente();
                self.modo = Modo::FormularioNuevaTarea(form);
            }
            KeyCode::Char(c) => {
                if let Some(texto) = form.texto_campo_activo_mut() {
                    texto.push(c);
                }
                self.modo = Modo::FormularioNuevaTarea(form);
            }
            KeyCode::Backspace => {
                if let Some(texto) = form.texto_campo_activo_mut() {
                    texto.pop();
                }
                self.modo = Modo::FormularioNuevaTarea(form);
            }
            KeyCode::Enter => {
                if self.proyecto_actual.is_none() {
                    self.modo = Modo::Navegacion;
                    return;
                }
                if form.titulo.trim().is_empty() {
                    self.mensaje_error = Some("El título de la tarea no puede estar vacío".into());
                    self.modo = Modo::FormularioNuevaTarea(form);
                    return;
                }
                let titulo = form.titulo.trim().to_string();
                let descripcion = (!form.descripcion.trim().is_empty())
                    .then(|| form.descripcion.trim().to_string());
                let rutas_existentes: Vec<String> =
                    self.tareas.iter().map(|t| t.id.clone()).collect();
                let nombre_archivo = almacen::generar_slug(&titulo, &rutas_existentes);
                let ruta = format!("{}/{}", almacen::CARPETA_TAREAS, nombre_archivo);

                // La tarea se guarda solo en memoria; no se escribe en disco
                // hasta que el usuario pulse Enter en el tablero para guardar.
                self.tareas.push(Tarea {
                    id: ruta,
                    titulo,
                    descripcion,
                    prioridad: form.prioridad.como_estado_bd().to_string(),
                    estado: Columna::PorHacer.como_estado_bd().to_string(),
                    fecha_limite: None, // se podrá añadir más adelante con un selector de fecha
                    etiquetas: Vec::new(),
                    error_formato: None,
                    sincronizacion: EstadoGuardado::PendienteCrear,
                });

                self.modo = Modo::Navegacion;
                self.columna_seleccionada = Columna::PorHacer;
                self.tarea_seleccionada = 0;
                self.mensaje_error = None;
            }
            _ => self.modo = Modo::FormularioNuevaTarea(form),
        }
    }

    // ---- Modo: formulario de nueva etiqueta -------------------------------------------------------------------------------------------------------
    fn tecla_formulario_etiqueta(&mut self, tecla: KeyEvent, mut form: FormularioEtiqueta) {
        match tecla.code {
            KeyCode::Esc => self.modo = Modo::Navegacion,
            KeyCode::Left => {
                form.color_indice =
                    (form.color_indice + COLORES_ETIQUETA.len() - 1) % COLORES_ETIQUETA.len();
                self.modo = Modo::FormularioNuevaEtiqueta(form);
            }
            KeyCode::Right => {
                form.color_indice = (form.color_indice + 1) % COLORES_ETIQUETA.len();
                self.modo = Modo::FormularioNuevaEtiqueta(form);
            }
            KeyCode::Char(c) => {
                form.nombre.push(c);
                self.modo = Modo::FormularioNuevaEtiqueta(form);
            }
            KeyCode::Backspace => {
                form.nombre.pop();
                self.modo = Modo::FormularioNuevaEtiqueta(form);
            }
            KeyCode::Enter => {
                if self.proyecto_actual.is_none() {
                    self.modo = Modo::Navegacion;
                    return;
                }
                if form.nombre.trim().is_empty() {
                    self.mensaje_error =
                        Some("El nombre de la etiqueta no puede estar vacío".into());
                    self.modo = Modo::FormularioNuevaEtiqueta(form);
                    return;
                }
                let nombre = form.nombre.trim().to_string();
                if self
                    .etiquetas
                    .iter()
                    .any(|e| e.nombre.eq_ignore_ascii_case(&nombre))
                {
                    self.mensaje_error = Some("Ya existe una etiqueta con ese nombre".into());
                    self.modo = Modo::FormularioNuevaEtiqueta(form);
                    return;
                }
                let color = form.color_actual().to_string();

                // La etiqueta se guarda solo en memoria; se escribe en
                // etiquetas.yaml al guardar (Enter en el tablero).
                self.etiquetas.push(Etiqueta {
                    id: nombre.clone(),
                    nombre,
                    color,
                    sincronizacion: EstadoGuardado::PendienteCrear,
                });

                self.modo = Modo::Navegacion;
                self.mensaje_error = None;
            }
            _ => self.modo = Modo::FormularioNuevaEtiqueta(form),
        }
    }

    /// Confirmación que se abre al pulsar Enter en el tablero cuando hay
    /// cambios pendientes: solo pregunta si se escriben en disco, ya.
    fn tecla_confirmar_guardado(&mut self, tecla: KeyEvent) {
        match tecla.code {
            KeyCode::Esc | KeyCode::Char('n') => self.modo = Modo::Navegacion,
            KeyCode::Enter | KeyCode::Char('y') | KeyCode::Char('s') => {
                self.modo = Modo::Navegacion;
                self.guardar_cambios();
            }
            _ => {}
        }
    }

    // ---- Modo: asignar etiquetas a la tarea resaltada ---------------------------------------------------------------------------------------------
    fn tecla_asignar_etiquetas(&mut self, tecla: KeyEvent, mut sel: SeleccionEtiquetas) {
        match tecla.code {
            KeyCode::Esc | KeyCode::Char('t') => self.modo = Modo::Navegacion,
            KeyCode::Up | KeyCode::Char('k') => {
                if !self.etiquetas.is_empty() {
                    sel.cursor = (sel.cursor + self.etiquetas.len() - 1) % self.etiquetas.len();
                }
                self.modo = Modo::AsignarEtiquetas(sel);
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if !self.etiquetas.is_empty() {
                    sel.cursor = (sel.cursor + 1) % self.etiquetas.len();
                }
                self.modo = Modo::AsignarEtiquetas(sel);
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                if let Some(etiqueta) = self.etiquetas.get(sel.cursor).cloned() {
                    if let Some(t) = self.tareas.iter_mut().find(|t| t.id == sel.id_tarea) {
                        if let Some(pos) =
                            t.etiquetas.iter().position(|n| n == &etiqueta.nombre)
                        {
                            t.etiquetas.remove(pos);
                        } else {
                            t.etiquetas.push(etiqueta.nombre.clone());
                        }
                        if t.sincronizacion == EstadoGuardado::Guardada {
                            t.sincronizacion = EstadoGuardado::PendienteActualizar;
                        }
                    }
                }
                self.modo = Modo::AsignarEtiquetas(sel);
            }
            _ => self.modo = Modo::AsignarEtiquetas(sel),
        }
    }

    // ---- Modo: filtrar el tablero por etiqueta -----------------------------------------------------------------------------------------------------
    fn tecla_filtrar_etiquetas(&mut self, tecla: KeyEvent, mut cursor: usize) {
        let total_opciones = self.etiquetas.len() + 1; // 0 = "todas (sin filtro)"
        match tecla.code {
            KeyCode::Esc | KeyCode::Char('f') => self.modo = Modo::Navegacion,
            KeyCode::Up | KeyCode::Char('k') => {
                cursor = (cursor + total_opciones - 1) % total_opciones;
                self.modo = Modo::FiltrarEtiquetas(cursor);
            }
            KeyCode::Down | KeyCode::Char('j') => {
                cursor = (cursor + 1) % total_opciones;
                self.modo = Modo::FiltrarEtiquetas(cursor);
            }
            KeyCode::Enter => {
                self.filtro_etiqueta = if cursor == 0 {
                    None
                } else {
                    self.etiquetas.get(cursor - 1).map(|e| e.id.clone())
                };
                let total = self.tareas_en_columna(self.columna_seleccionada).len();
                self.tarea_seleccionada = self.tarea_seleccionada.min(total.saturating_sub(1));
                self.modo = Modo::Navegacion;
            }
            _ => self.modo = Modo::FiltrarEtiquetas(cursor),
        }
    }

    // ---- Modo: confirmación antes de una acción destructiva ----------------------------------------------------------------------------------------
    fn tecla_confirmacion(&mut self, tecla: KeyEvent, accion: AccionConfirmable) {
        match tecla.code {
            KeyCode::Char('y') | KeyCode::Char('s') => {
                let AccionConfirmable::EliminarTarea(id) = accion;
                let era_pendiente_crear = self
                    .tareas
                    .iter()
                    .find(|t| t.id == id)
                    .map(|t| t.sincronizacion == EstadoGuardado::PendienteCrear);
                match era_pendiente_crear {
                    Some(true) => {
                        // Nunca llegó a existir en disco: se puede quitar sin más.
                        self.tareas.retain(|t| t.id != id);
                    }
                    Some(false) => {
                        // Se marca para borrar del disco en el próximo guardado.
                        if let Some(t) = self.tareas.iter_mut().find(|t| t.id == id) {
                            t.sincronizacion = EstadoGuardado::PendienteEliminar;
                        }
                    }
                    None => {}
                }
                self.modo = Modo::Navegacion;
                let total = self.tareas_en_columna(self.columna_seleccionada).len();
                if self.tarea_seleccionada >= total {
                    self.tarea_seleccionada = total.saturating_sub(1);
                }
            }
            // 'n' (no) o Esc cancelan: se vuelve al tablero sin borrar nada.
            KeyCode::Char('n') | KeyCode::Esc => self.modo = Modo::Navegacion,
            _ => {}
        }
    }

    // ---- Modo: ayuda ----------------------------------------------------------------------------------------------------------------------------
    fn tecla_ayuda(&mut self, tecla: KeyEvent) {
        if matches!(tecla.code, KeyCode::Esc | KeyCode::Char('?')) {
            self.modo = Modo::Navegacion;
        }
    }
}
