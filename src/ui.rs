use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Gauge, Paragraph, Wrap},
};

use crate::app::{
    AccionConfirmable, App, COLORES_ETIQUETA, CampoProyecto, CampoTarea, Columna,
    FormularioEtiqueta, FormularioProyecto, FormularioSincronizar, FormularioTarea, Modo,
    Prioridad, SeleccionEtiquetas,
};
use crate::models::{EstadoSincronizacion, MetodoPush, Tarea};

// ============================================================
//  PALETA
// ============================================================

const COLOR_ACENTO: Color = Color::Rgb(124, 106, 247);
const COLOR_TEXTO_SEC: Color = Color::Rgb(138, 141, 163);
const COLOR_BORDE: Color = Color::Rgb(42, 44, 61);
const COLOR_ALTA: Color = Color::Rgb(212, 83, 126);
const COLOR_MEDIA: Color = Color::Rgb(224, 169, 74);
const COLOR_BAJA: Color = Color::Rgb(93, 202, 165);
const COLOR_POR_HACER: Color = Color::Rgb(224, 169, 74);
const COLOR_EN_PROGRESO: Color = Color::Rgb(95, 191, 143);
const COLOR_COMPLETADO: Color = Color::Rgb(90, 167, 196);
const COLOR_SOBRE_ACENTO: Color = Color::Rgb(20, 16, 40);
const COLOR_PENDIENTE: Color = Color::Rgb(224, 169, 74);

// ============================================================
//  PUNTO DE ENTRADA
// ============================================================

pub fn dibujar(f: &mut Frame, app: &App) {
    match &app.modo {
        Modo::SeleccionProyecto => {
            pintar_seleccion_proyecto(f, app);
            if let Some(msg) = &app.mensaje_error {
                pintar_error_global(f, msg);
            }
        }
        Modo::Navegacion => {
            pintar_tablero(f, app);
            if let Some(msg) = &app.mensaje_error {
                pintar_error_global(f, msg);
            }
        }
        Modo::FormularioNuevoProyecto(form) => {
            pintar_seleccion_proyecto(f, app);
            pintar_popup_proyecto(f, form, app.mensaje_error.as_deref());
        }
        Modo::FormularioNuevaTarea(form) => {
            pintar_tablero(f, app);
            pintar_popup_tarea(f, form, app, app.mensaje_error.as_deref());
        }
        Modo::FormularioNuevaEtiqueta(form) => {
            pintar_tablero(f, app);
            pintar_popup_etiqueta(f, form, app.mensaje_error.as_deref());
        }
        Modo::FormularioSincronizar(form) => {
            pintar_tablero(f, app);
            pintar_popup_sincronizar(f, form, app);
        }
        Modo::AsignarEtiquetas(sel) => {
            pintar_tablero(f, app);
            pintar_popup_asignar_etiquetas(f, sel, app);
        }
        Modo::FiltrarEtiquetas(cursor) => {
            pintar_tablero(f, app);
            pintar_popup_filtrar_etiquetas(f, *cursor, app);
        }
        Modo::Confirmacion(accion) => {
            if app.proyecto_actual.is_some() {
                pintar_tablero(f, app);
            } else {
                pintar_seleccion_proyecto(f, app);
            }
            pintar_popup_confirmacion(f, accion.clone(), app);
        }
        Modo::Ayuda => {
            pintar_tablero(f, app);
            pintar_popup_ayuda(f);
        }
    }

    // Se pinta el último, por encima de todo lo demás (incluidos los popups),
    // para que "Sincronizando…" sea siempre visible mientras dura la petición HTTP.
    if app.cargando {
        pintar_estado_cargando(f);
    }
}

// ============================================================
//  PANTALLA: SELECCIÓN DE PROYECTO
// ============================================================

fn pintar_seleccion_proyecto(f: &mut Frame, app: &App) {
    let area = f.area();
    let filas = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(2),
        ])
        .split(area);

    let mitad = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(filas[0]);
    f.render_widget(
        Paragraph::new(" PROYECTOS").style(
            Style::default()
                .bg(COLOR_ACENTO)
                .fg(COLOR_SOBRE_ACENTO)
                .add_modifier(Modifier::BOLD),
        ),
        mitad[0],
    );
    f.render_widget(
        Paragraph::new("Selecciona un proyecto ")
            .style(Style::default().bg(COLOR_ACENTO).fg(COLOR_SOBRE_ACENTO))
            .alignment(Alignment::Right),
        mitad[1],
    );

    if app.proyectos.is_empty() {
        let vacio = Paragraph::new("No hay proyectos todavía. Pulsa [N] para crear el primero.")
            .style(Style::default().fg(COLOR_TEXTO_SEC))
            .alignment(Alignment::Center);
        f.render_widget(vacio, filas[1]);
    } else {
        let mut restricciones: Vec<Constraint> = app
            .proyectos
            .iter()
            .map(|_| Constraint::Length(4))
            .collect();
        restricciones.push(Constraint::Min(0));
        let lista = Layout::default()
            .direction(Direction::Vertical)
            .constraints(restricciones)
            .margin(1)
            .split(filas[1]);

        for (i, proyecto) in app.proyectos.iter().enumerate() {
            let seleccionado = i == app.proyecto_seleccionado;
            let color_borde = if seleccionado {
                COLOR_ACENTO
            } else {
                COLOR_BORDE
            };
            let flecha = if seleccionado { "> " } else { "  " };
            let subtitulo = match &proyecto.descripcion_proyecto {
                Some(d) if !d.trim().is_empty() => format!("{d}  ·  {}", proyecto.id),
                _ => proyecto.id.clone(),
            };
            let caja = Paragraph::new(vec![
                Line::from(Span::styled(
                    format!("{flecha}{}", proyecto.nombre_proyecto),
                    Style::default().add_modifier(Modifier::BOLD),
                )),
                Line::from(Span::styled(
                    subtitulo,
                    Style::default().fg(COLOR_TEXTO_SEC),
                )),
            ])
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Thick)
                    .border_style(Style::default().fg(color_borde)),
            );
            if i < lista.len() {
                f.render_widget(caja, lista[i]);
            }
        }
    }

    let pie = linea_atajos(&[
        ("↑↓", "navegar"),
        ("Enter", "abrir"),
        ("N", "nuevo proyecto"),
        ("Q", "salir"),
    ]);
    f.render_widget(Paragraph::new(pie), filas[2]);
}

// ============================================================
//  PANTALLA: TABLERO (KANBAN)
// ============================================================

fn pintar_tablero(f: &mut Frame, app: &App) {
    let area = f.area();
    let filas = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Min(10),
            Constraint::Length(6),
            Constraint::Length(2),
        ])
        .split(area);

    pintar_cabecera_tablero(f, filas[0], app);
    if app.hay_cambios_pendientes() {
        pintar_aviso_cambios_pendientes(f, app.contar_cambios_pendientes());
    }

    let columnas = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(27),
            Constraint::Percentage(27),
            Constraint::Percentage(27),
            Constraint::Percentage(19),
        ])
        .split(filas[1]);
    pintar_columna(
        f,
        columnas[0],
        app,
        Columna::PorHacer,
        COLOR_POR_HACER,
        "Por hacer",
    );
    pintar_columna(
        f,
        columnas[1],
        app,
        Columna::EnProgreso,
        COLOR_EN_PROGRESO,
        "En progreso",
    );
    pintar_columna(
        f,
        columnas[2],
        app,
        Columna::Completado,
        COLOR_COMPLETADO,
        "Completado",
    );
    pintar_estadisticas(f, columnas[3], app);

    pintar_detalle(f, filas[2], app);
    pintar_pie_tablero(f, filas[3], app);
}

fn pintar_cabecera_tablero(f: &mut Frame, area: Rect, app: &App) {
    let nombre = app
        .proyecto_actual
        .as_ref()
        .map(|p| p.nombre_proyecto.as_str())
        .unwrap_or("Sin proyecto");
    let total = app.tareas.len();
    let hechas = app.tareas_en_columna(Columna::Completado).len();
    let pct = if total > 0 { hechas * 100 / total } else { 0 };

    let mitad = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    let borde_inferior = Style::default().fg(COLOR_BORDE);
    f.render_widget(
        Paragraph::new(Span::styled(
            nombre,
            Style::default().add_modifier(Modifier::BOLD),
        ))
        .block(
            Block::default()
                .borders(Borders::BOTTOM)
                .border_style(borde_inferior),
        ),
        mitad[0],
    );
    let spans_derecha = match app
        .etiquetas
        .iter()
        .find(|e| Some(e.id.as_str()) == app.filtro_etiqueta.as_deref())
    {
        Some(etiqueta) => {
            let color = color_desde_hex(&etiqueta.color);
            vec![
                Span::styled(format!("🔖 {}", etiqueta.nombre), Style::default().fg(color)),
                Span::styled(format!("   {pct}%"), Style::default().fg(COLOR_TEXTO_SEC)),
            ]
        }
        None => vec![Span::styled(
            format!("{pct}%"),
            Style::default().fg(COLOR_TEXTO_SEC),
        )],
    };
    f.render_widget(
        Paragraph::new(Line::from(spans_derecha))
            .alignment(Alignment::Right)
            .block(
                Block::default()
                    .borders(Borders::BOTTOM)
                    .border_style(borde_inferior),
            ),
        mitad[1],
    );
}

fn pintar_columna(
    f: &mut Frame,
    area: Rect,
    app: &App,
    columna: Columna,
    color: Color,
    titulo: &str,
) {
    let tareas = app.tareas_en_columna(columna);
    let activa = app.columna_seleccionada == columna;
    let marca = if activa { "▸ " } else { "" };
    let color_borde_columna = if activa { COLOR_ACENTO } else { COLOR_BORDE };
    let bloque = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Thick)
        .border_style(Style::default().fg(color_borde_columna))
        .title(Span::styled(
            format!(" {marca}{titulo} · {} ", tareas.len()),
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        ));
    let interior = bloque.inner(area);
    f.render_widget(bloque, area);

    if tareas.is_empty() {
        return;
    }

    let mut restricciones: Vec<Constraint> = tareas.iter().map(|_| Constraint::Length(5)).collect();
    restricciones.push(Constraint::Min(0));
    let filas = Layout::default()
        .direction(Direction::Vertical)
        .constraints(restricciones)
        .margin(1)
        .split(interior);

    for (i, tarea) in tareas.iter().enumerate() {
        let seleccionada = activa && i == app.tarea_seleccionada;
        let pendiente = tarea.sincronizacion != EstadoSincronizacion::Sincronizada;
        let color_borde = if seleccionada {
            COLOR_ACENTO
        } else if pendiente {
            COLOR_PENDIENTE
        } else {
            COLOR_BORDE
        };
        let tipo_borde = if seleccionada {
            BorderType::Thick
        } else {
            BorderType::Plain
        };
        let mut estilo_titulo = Style::default().add_modifier(Modifier::BOLD);
        if columna == Columna::Completado {
            estilo_titulo = estilo_titulo.add_modifier(Modifier::CROSSED_OUT);
        }
        let (color_pr, texto_pr) = color_prioridad(&tarea.prioridad);
        let titulo_linea = if pendiente {
            format!("{} ●", tarea.titulo)
        } else {
            tarea.titulo.clone()
        };
        let mut lineas = vec![
            Line::from(Span::styled(titulo_linea, estilo_titulo)),
            Line::from(Span::styled(
                format!("● {texto_pr}"),
                Style::default().fg(color_pr),
            )),
        ];
        if !tarea.etiquetas.is_empty() {
            let mut spans = Vec::new();
            for nombre in &tarea.etiquetas {
                let color = app
                    .etiquetas
                    .iter()
                    .find(|e| &e.nombre == nombre)
                    .map(|e| color_desde_hex(&e.color))
                    .unwrap_or(COLOR_TEXTO_SEC);
                spans.push(Span::styled("● ", Style::default().fg(color)));
                spans.push(Span::styled(format!("{nombre} "), Style::default().fg(color)));
            }
            lineas.push(Line::from(spans));
        }
        let caja = Paragraph::new(lineas)
        .wrap(Wrap { trim: true })
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(tipo_borde)
                .border_style(Style::default().fg(color_borde)),
        );
        if i < filas.len() {
            f.render_widget(caja, filas[i]);
        }
    }
}

fn pintar_estadisticas(f: &mut Frame, area: Rect, app: &App) {
    let bloque = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(COLOR_BORDE))
        .title(Span::styled(
            " Estadísticas ",
            Style::default()
                .fg(COLOR_COMPLETADO)
                .add_modifier(Modifier::BOLD),
        ));
    let interior = bloque.inner(area);
    f.render_widget(bloque, area);

    let total = app.tareas.len();
    let hechas = app.tareas_en_columna(Columna::Completado).len();
    let progreso = if total > 0 {
        (hechas * 100 / total) as u16
    } else {
        0
    };

    let filas = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(2),
            Constraint::Length(1),
            Constraint::Min(0),
        ])
        .margin(1)
        .split(interior);

    let resumen = Paragraph::new(vec![
        Line::from(vec![
            Span::styled("Total   ", Style::default().fg(COLOR_TEXTO_SEC)),
            Span::styled(
                format!("{total}"),
                Style::default().add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("Hechas  ", Style::default().fg(COLOR_TEXTO_SEC)),
            Span::styled(
                format!("{hechas}"),
                Style::default()
                    .fg(COLOR_EN_PROGRESO)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
    ]);
    f.render_widget(resumen, filas[0]);

    let gauge = Gauge::default()
        .gauge_style(Style::default().fg(COLOR_ACENTO))
        .label(format!("{progreso}%"))
        .percent(progreso);
    f.render_widget(gauge, filas[1]);

    let hoy = chrono::Local::now().date_naive();
    let mut proximas: Vec<&Tarea> = app
        .tareas
        .iter()
        .filter(|t| t.estado != Columna::Completado.como_estado_bd())
        .filter(|t| t.fecha_limite.is_some())
        .collect();
    proximas.sort_by_key(|t| t.fecha_limite);

    if !proximas.is_empty() {
        let lineas: Vec<Line> = proximas
            .iter()
            .take(2)
            .map(|t| {
                let dias = (t.fecha_limite.unwrap() - hoy).num_days();
                Line::from(format!("{} · {} días", t.titulo, dias))
            })
            .collect();
        let aviso = Paragraph::new(lineas).wrap(Wrap { trim: true }).block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(COLOR_MEDIA))
                .title(Span::styled(
                    " Vence pronto ",
                    Style::default().fg(COLOR_MEDIA),
                )),
        );
        f.render_widget(aviso, filas[3]);
    }
}

fn pintar_detalle(f: &mut Frame, area: Rect, app: &App) {
    let tareas = app.tareas_en_columna(app.columna_seleccionada);
    let Some(tarea) = tareas.get(app.tarea_seleccionada) else {
        let vacio = Paragraph::new("No hay tareas en esta columna.")
            .style(Style::default().fg(COLOR_TEXTO_SEC))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(COLOR_BORDE)),
            );
        f.render_widget(vacio, area);
        return;
    };

    let (color_pr, texto_pr) = color_prioridad(&tarea.prioridad);
    let vence = tarea
        .fecha_limite
        .map(|d| format!("Vence: {}", d.format("%d/%m/%Y")))
        .unwrap_or_default();
    let mut spans_cabecera = vec![
        Span::styled(
            format!("{}   ", tarea.titulo),
            Style::default().add_modifier(Modifier::BOLD),
        ),
        Span::styled(format!("● {texto_pr}   "), Style::default().fg(color_pr)),
        Span::styled(vence, Style::default().fg(COLOR_TEXTO_SEC)),
    ];
    if tarea.sincronizacion != EstadoSincronizacion::Sincronizada {
        spans_cabecera.push(Span::styled(
            "   ● sin sincronizar",
            Style::default().fg(COLOR_PENDIENTE),
        ));
    }
    let cabecera = Line::from(spans_cabecera);
    let descripcion = tarea
        .descripcion
        .clone()
        .filter(|d| !d.trim().is_empty())
        .unwrap_or_else(|| "Sin descripción.".to_string());

    let linea_etiquetas = if tarea.etiquetas.is_empty() {
        Line::from(Span::styled(
            "Etiquetas: ninguna (pulsa [T] para asignar)",
            Style::default().fg(COLOR_TEXTO_SEC),
        ))
    } else {
        let mut spans = vec![Span::styled("Etiquetas: ", Style::default().fg(COLOR_TEXTO_SEC))];
        for nombre in &tarea.etiquetas {
            let color = app
                .etiquetas
                .iter()
                .find(|e| &e.nombre == nombre)
                .map(|e| color_desde_hex(&e.color))
                .unwrap_or(COLOR_TEXTO_SEC);
            spans.push(Span::styled("● ", Style::default().fg(color)));
            spans.push(Span::styled(format!("{nombre}  "), Style::default().fg(color)));
        }
        Line::from(spans)
    };

    let parrafo = Paragraph::new(vec![
        cabecera,
        Line::from(""),
        Line::from(descripcion),
        Line::from(""),
        linea_etiquetas,
    ])
        .wrap(Wrap { trim: true })
        .block(
            Block::default()
                .borders(Borders::LEFT)
                .border_style(Style::default().fg(COLOR_ACENTO)),
        );
    f.render_widget(parrafo, area);
}

fn pintar_pie_tablero(f: &mut Frame, area: Rect, app: &App) {
    let total_columna = app.tareas_en_columna(app.columna_seleccionada).len();
    let posicion = if total_columna > 0 {
        app.tarea_seleccionada + 1
    } else {
        0
    };

    let mitad = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(78), Constraint::Percentage(22)])
        .split(area);

    let atajos = linea_atajos(&[
        ("↑↓", "navegar"),
        ("←→", "columna"),
        ("N", "nueva"),
        ("E", "etiqueta"),
        ("T", "etiquetar"),
        ("F", "filtrar"),
        ("M", "mover"),
        ("D", "eliminar"),
        ("Enter", "sincronizar"),
        ("R", "refrescar"),
        ("P", "proyectos"),
        ("?", "ayuda"),
        ("Q", "salir"),
    ]);
    f.render_widget(Paragraph::new(atajos), mitad[0]);

    let contador = Paragraph::new(format!("Tarea {posicion} de {total_columna}"))
        .alignment(Alignment::Right)
        .style(Style::default().fg(COLOR_TEXTO_SEC));
    f.render_widget(contador, mitad[1]);
}

// ============================================================
//  POPUPS (formularios, confirmación, ayuda)
// ============================================================

fn marco_popup(f: &mut Frame, area: Rect, titulo: &str, subtitulo: Option<&str>) -> Rect {
    f.render_widget(Clear, area);

    let alto_cabecera = if subtitulo.is_some() { 3 } else { 2 };
    let filas = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(alto_cabecera), Constraint::Min(0)])
        .split(area);

    let mut lineas = vec![Line::from(Span::styled(
        titulo,
        Style::default().add_modifier(Modifier::BOLD),
    ))];
    if let Some(s) = subtitulo {
        lineas.push(Line::from(s));
    }
    f.render_widget(
        Paragraph::new(lineas).style(Style::default().bg(COLOR_ACENTO).fg(COLOR_SOBRE_ACENTO)),
        filas[0],
    );

    let cuerpo = Block::default()
        .borders(Borders::LEFT | Borders::RIGHT | Borders::BOTTOM)
        .border_style(Style::default().fg(COLOR_ACENTO));
    let interior = cuerpo.inner(filas[1]);
    f.render_widget(cuerpo, filas[1]);
    interior
}

fn pintar_campo_texto(f: &mut Frame, area: Rect, etiqueta: &str, valor: &str, activo: bool) {
    let filas = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(3)])
        .split(area);

    f.render_widget(
        Paragraph::new(etiqueta).style(Style::default().fg(COLOR_TEXTO_SEC)),
        filas[0],
    );

    let color_borde = if activo { COLOR_ACENTO } else { COLOR_BORDE };
    let texto = if activo {
        format!("{valor}▏")
    } else {
        valor.to_string()
    };

    // El área interior (sin los bordes) determina cuántos caracteres caben.
    // Si el texto es más largo, desplazamos hacia la derecha para que el
    // cursor (el final del texto) siempre quede visible en vez de cortarse.
    let ancho_interior = filas[1].width.saturating_sub(2);
    let longitud = texto.chars().count() as u16;
    let desplazamiento = longitud.saturating_sub(ancho_interior);

    f.render_widget(
        Paragraph::new(texto)
            .scroll((0, desplazamiento))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(color_borde)),
            ),
        filas[1],
    );
}

fn pintar_popup_proyecto(f: &mut Frame, form: &FormularioProyecto, mensaje_error: Option<&str>) {
    let area = area_centrada(50, 62, f.area());
    let interior = marco_popup(
        f,
        area,
        "Nuevo proyecto",
        Some("La ruta debe ser una carpeta local; si no es aún un repo git, se inicializa"),
    );

    let filas = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(4),
            Constraint::Length(4),
            Constraint::Length(4),
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .margin(1)
        .split(interior);

    pintar_campo_texto(
        f,
        filas[0],
        "NOMBRE *",
        &form.nombre,
        form.campo_activo == CampoProyecto::Nombre,
    );
    pintar_campo_texto(
        f,
        filas[1],
        "DESCRIPCIÓN",
        &form.descripcion,
        form.campo_activo == CampoProyecto::Descripcion,
    );
    pintar_campo_texto(
        f,
        filas[2],
        "RUTA LOCAL DEL REPOSITORIO *",
        &form.ruta,
        form.campo_activo == CampoProyecto::Ruta,
    );

    if let Some(err) = mensaje_error {
        f.render_widget(
            Paragraph::new(err).style(Style::default().fg(COLOR_ALTA)),
            filas[3],
        );
    }

    let pie = linea_atajos(&[
        ("Tab", "siguiente"),
        ("Enter", "crear"),
        ("Esc", "cancelar"),
    ]);
    f.render_widget(Paragraph::new(pie), filas[5]);
}

fn pintar_popup_tarea(
    f: &mut Frame,
    form: &FormularioTarea,
    app: &App,
    mensaje_error: Option<&str>,
) {
    let area = area_centrada(50, 65, f.area());
    let subtitulo = app
        .proyecto_actual
        .as_ref()
        .map(|p| format!("Proyecto: {}", p.nombre_proyecto));
    let interior = marco_popup(f, area, "Nueva tarea", subtitulo.as_deref());

    let filas = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(4),
            Constraint::Length(4),
            Constraint::Length(1),
            Constraint::Length(3),
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .margin(1)
        .split(interior);

    pintar_campo_texto(
        f,
        filas[0],
        "TÍTULO *",
        &form.titulo,
        form.campo_activo == CampoTarea::Titulo,
    );
    pintar_campo_texto(
        f,
        filas[1],
        "DESCRIPCIÓN",
        &form.descripcion,
        form.campo_activo == CampoTarea::Descripcion,
    );

    f.render_widget(
        Paragraph::new("PRIORIDAD").style(Style::default().fg(COLOR_TEXTO_SEC)),
        filas[2],
    );

    let opciones = [
        ("Alta", Prioridad::Alta, COLOR_ALTA),
        ("Media", Prioridad::Media, COLOR_MEDIA),
        ("Baja", Prioridad::Baja, COLOR_BAJA),
    ];
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Ratio(1, 3),
            Constraint::Ratio(1, 3),
            Constraint::Ratio(1, 3),
        ])
        .split(filas[3]);
    for (i, (texto, valor, color)) in opciones.iter().enumerate() {
        let activa = form.prioridad == *valor;
        let color_borde = if activa { *color } else { COLOR_BORDE };
        let color_texto = if activa { *color } else { COLOR_TEXTO_SEC };
        f.render_widget(
            Paragraph::new(*texto)
                .alignment(Alignment::Center)
                .style(Style::default().fg(color_texto))
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(color_borde)),
                ),
            cols[i],
        );
    }

    if let Some(err) = mensaje_error {
        f.render_widget(
            Paragraph::new(err).style(Style::default().fg(COLOR_ALTA)),
            filas[4],
        );
    } else {
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(
                    "Se creará en la columna ",
                    Style::default().fg(COLOR_TEXTO_SEC),
                ),
                Span::styled("Por hacer", Style::default().fg(COLOR_POR_HACER)),
            ]))
            .wrap(Wrap { trim: true }),
            filas[4],
        );
    }

    let pie = linea_atajos(&[
        ("Tab", "siguiente"),
        ("Enter", "crear"),
        ("Esc", "cancelar"),
    ]);
    f.render_widget(Paragraph::new(pie), filas[6]);
}

fn pintar_popup_etiqueta(f: &mut Frame, form: &FormularioEtiqueta, mensaje_error: Option<&str>) {
    let area = area_centrada(44, 55, f.area());
    let interior = marco_popup(f, area, "Nueva etiqueta", None);

    let filas = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(4),
            Constraint::Length(1),
            Constraint::Length(3),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .margin(1)
        .split(interior);

    pintar_campo_texto(f, filas[0], "NOMBRE *", &form.nombre, true);

    f.render_widget(
        Paragraph::new("COLOR").style(Style::default().fg(COLOR_TEXTO_SEC)),
        filas[1],
    );

    let restricciones: Vec<Constraint> = COLORES_ETIQUETA
        .iter()
        .map(|_| Constraint::Ratio(1, COLORES_ETIQUETA.len() as u32))
        .collect();
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(restricciones)
        .split(filas[2]);
    for (i, hex) in COLORES_ETIQUETA.iter().enumerate() {
        let color = color_desde_hex(hex);
        let activo = i == form.color_indice;
        let borde = if activo { Color::White } else { color };
        f.render_widget(
            Paragraph::new("").style(Style::default().bg(color)).block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(borde)),
            ),
            cols[i],
        );
    }
    f.render_widget(
        Paragraph::new("[← →] seleccionar color").style(Style::default().fg(COLOR_TEXTO_SEC)),
        filas[3],
    );

    if let Some(err) = mensaje_error {
        f.render_widget(
            Paragraph::new(err).style(Style::default().fg(COLOR_ALTA)),
            filas[4],
        );
    } else {
        f.render_widget(
            Paragraph::new("VISTA PREVIA").style(Style::default().fg(COLOR_TEXTO_SEC)),
            filas[4],
        );
    }

    let color_actual = color_desde_hex(form.color_actual());
    let nombre_previsto = if form.nombre.trim().is_empty() {
        "etiqueta"
    } else {
        form.nombre.trim()
    };
    f.render_widget(
        Paragraph::new(format!("#{nombre_previsto}"))
            .style(Style::default().fg(color_actual))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(color_actual)),
            ),
        filas[5],
    );

    let pie = linea_atajos(&[("← →", "color"), ("Enter", "crear"), ("Esc", "cancelar")]);
    f.render_widget(Paragraph::new(pie), filas[7]);
}

fn pintar_popup_sincronizar(f: &mut Frame, form: &FormularioSincronizar, app: &App) {
    let area = area_centrada(52, 52, f.area());
    let interior = marco_popup(
        f,
        area,
        "Sincronizar con GitHub",
        Some("Este texto se usará como mensaje de commit"),
    );

    let cantidad = app.contar_cambios_pendientes();
    let plural = if cantidad == 1 { "cambio" } else { "cambios" };

    let filas = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(4),
            Constraint::Length(1),
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .margin(1)
        .split(interior);

    f.render_widget(
        Paragraph::new(format!("{cantidad} {plural} listos para subir a GitHub"))
            .style(Style::default().fg(COLOR_TEXTO_SEC)),
        filas[0],
    );

    pintar_campo_texto(f, filas[1], "MENSAJE DE COMMIT", &form.mensaje, true);

    f.render_widget(
        Paragraph::new("SUBIR POR").style(Style::default().fg(COLOR_TEXTO_SEC)),
        filas[2],
    );

    let opciones = [MetodoPush::Ssh, MetodoPush::Https];
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Ratio(1, 2), Constraint::Ratio(1, 2)])
        .split(filas[3]);
    for (i, valor) in opciones.iter().enumerate() {
        let activa = form.metodo == *valor;
        let color = if activa { COLOR_ACENTO } else { COLOR_BORDE };
        let color_texto = if activa { COLOR_ACENTO } else { COLOR_TEXTO_SEC };
        f.render_widget(
            Paragraph::new(valor.como_texto())
                .alignment(Alignment::Center)
                .style(Style::default().fg(color_texto))
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(color)),
                ),
            cols[i],
        );
    }

    if let Some(err) = &app.mensaje_error {
        f.render_widget(
            Paragraph::new(err.as_str())
                .wrap(Wrap { trim: false })
                .style(Style::default().fg(COLOR_ALTA)),
            filas[4],
        );
    }

    let pie = linea_atajos(&[
        ("←/→", "método"),
        ("Enter", "confirmar y sincronizar"),
        ("Esc", "cancelar"),
    ]);
    f.render_widget(Paragraph::new(pie), filas[5]);
}

fn pintar_popup_asignar_etiquetas(f: &mut Frame, sel: &SeleccionEtiquetas, app: &App) {
    let area = area_centrada(46, 60, f.area());
    let subtitulo = app
        .tareas
        .iter()
        .find(|t| t.id == sel.id_tarea)
        .map(|t| format!("Tarea: {}", t.titulo));
    let interior = marco_popup(f, area, "Etiquetas de la tarea", subtitulo.as_deref());

    if app.etiquetas.is_empty() {
        let vacio = Paragraph::new("No hay etiquetas todavía. Créalas con [E] desde el tablero.")
            .style(Style::default().fg(COLOR_TEXTO_SEC))
            .alignment(Alignment::Center);
        f.render_widget(vacio, interior);
        return;
    }

    let mut restricciones: Vec<Constraint> = app
        .etiquetas
        .iter()
        .map(|_| Constraint::Length(2))
        .collect();
    restricciones.push(Constraint::Min(0));
    restricciones.push(Constraint::Length(1));
    let filas = Layout::default()
        .direction(Direction::Vertical)
        .constraints(restricciones)
        .margin(1)
        .split(interior);

    for (i, etiqueta) in app.etiquetas.iter().enumerate() {
        let resaltada = i == sel.cursor;
        let asignada = app.etiqueta_asignada(&sel.id_tarea, &etiqueta.nombre);
        let color = color_desde_hex(&etiqueta.color);
        let marca = if asignada { "[x]" } else { "[ ]" };
        let flecha = if resaltada { "> " } else { "  " };
        let estilo_texto = if resaltada {
            Style::default().fg(Color::White).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(COLOR_TEXTO_SEC)
        };
        let linea = Line::from(vec![
            Span::styled(flecha, estilo_texto),
            Span::styled(format!("{marca} "), Style::default().fg(color)),
            Span::styled("● ", Style::default().fg(color)),
            Span::styled(etiqueta.nombre.clone(), estilo_texto),
        ]);
        if i < filas.len() {
            f.render_widget(Paragraph::new(linea), filas[i]);
        }
    }

    let pie_idx = filas.len() - 1;
    let pie = linea_atajos(&[
        ("↑↓/jk", "navegar"),
        ("Enter/Espacio", "marcar"),
        ("Esc / T", "cerrar"),
    ]);
    f.render_widget(Paragraph::new(pie), filas[pie_idx]);
}

fn pintar_popup_filtrar_etiquetas(f: &mut Frame, cursor: usize, app: &App) {
    let area = area_centrada(46, 55, f.area());
    let interior = marco_popup(f, area, "Filtrar por etiqueta", None);

    let total_opciones = app.etiquetas.len() + 1;
    let mut restricciones: Vec<Constraint> = (0..total_opciones)
        .map(|_| Constraint::Length(2))
        .collect();
    restricciones.push(Constraint::Min(0));
    restricciones.push(Constraint::Length(1));
    let filas = Layout::default()
        .direction(Direction::Vertical)
        .constraints(restricciones)
        .margin(1)
        .split(interior);

    // Opción 0: "Todas" (quita el filtro).
    {
        let resaltada = cursor == 0;
        let activa = app.filtro_etiqueta.is_none();
        let flecha = if resaltada { "> " } else { "  " };
        let marca = if activa { "[x]" } else { "[ ]" };
        let estilo = if resaltada {
            Style::default().fg(Color::White).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(COLOR_TEXTO_SEC)
        };
        let linea = Line::from(vec![
            Span::styled(flecha, estilo),
            Span::styled(format!("{marca} "), estilo),
            Span::styled("Todas (sin filtro)", estilo),
        ]);
        f.render_widget(Paragraph::new(linea), filas[0]);
    }

    for (i, etiqueta) in app.etiquetas.iter().enumerate() {
        let idx = i + 1;
        let resaltada = cursor == idx;
        let activa = app.filtro_etiqueta.as_deref() == Some(etiqueta.id.as_str());
        let color = color_desde_hex(&etiqueta.color);
        let marca = if activa { "[x]" } else { "[ ]" };
        let flecha = if resaltada { "> " } else { "  " };
        let estilo_texto = if resaltada {
            Style::default().fg(Color::White).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(COLOR_TEXTO_SEC)
        };
        let linea = Line::from(vec![
            Span::styled(flecha, estilo_texto),
            Span::styled(format!("{marca} "), Style::default().fg(color)),
            Span::styled("● ", Style::default().fg(color)),
            Span::styled(etiqueta.nombre.clone(), estilo_texto),
        ]);
        if idx < filas.len() {
            f.render_widget(Paragraph::new(linea), filas[idx]);
        }
    }

    let pie_idx = filas.len() - 1;
    let pie = linea_atajos(&[
        ("↑↓/jk", "navegar"),
        ("Enter", "aplicar filtro"),
        ("Esc / F", "cerrar"),
    ]);
    f.render_widget(Paragraph::new(pie), filas[pie_idx]);
}

fn pintar_popup_confirmacion(f: &mut Frame, accion: AccionConfirmable, app: &App) {
    let area = area_centrada(44, 32, f.area());
    f.render_widget(Clear, area);

    let (titulo, nombre) = match accion {
        AccionConfirmable::EliminarTarea(id) => (
            "Eliminar tarea",
            app.tareas
                .iter()
                .find(|t| t.id == id)
                .map(|t| t.titulo.clone())
                .unwrap_or_else(|| "esta tarea".to_string()),
        ),
    };

    let filas = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(2), Constraint::Min(0)])
        .split(area);

    f.render_widget(
        Paragraph::new(format!(" ⚠ {titulo}")).style(
            Style::default()
                .bg(Color::Rgb(80, 20, 30))
                .fg(COLOR_ALTA)
                .add_modifier(Modifier::BOLD),
        ),
        filas[0],
    );

    let cuerpo = Block::default()
        .borders(Borders::LEFT | Borders::RIGHT | Borders::BOTTOM)
        .border_type(BorderType::Thick)
        .border_style(Style::default().fg(COLOR_ALTA));
    let interior = cuerpo.inner(filas[1]);
    f.render_widget(cuerpo, filas[1]);

    let contenido = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .margin(1)
        .split(interior);

    f.render_widget(
        Paragraph::new(vec![
            Line::from(format!("¿Eliminar «{nombre}»?")),
            Line::from(Span::styled(
                "Esta acción no se puede deshacer.",
                Style::default().fg(COLOR_TEXTO_SEC),
            )),
        ])
        .wrap(Wrap { trim: true }),
        contenido[0],
    );

    let pie = linea_atajos(&[("Y", "sí, eliminar"), ("N / Esc", "cancelar")]);
    f.render_widget(Paragraph::new(pie), contenido[2]);
}

fn pintar_popup_ayuda(f: &mut Frame) {
    let area = area_centrada(56, 75, f.area());
    let interior = marco_popup(f, area, "Ayuda", None);

    let atajos: [(&str, &str); 15] = [
        ("↑ ↓", "Moverse entre tareas o proyectos"),
        ("← →", "Cambiar de columna"),
        ("Enter", "En el tablero: escribir mensaje y sincronizar (commit + push). En formularios/proyectos: confirmar/abrir"),
        ("N", "Nuevo proyecto o nueva tarea"),
        ("E", "Nueva etiqueta"),
        ("T", "Asignar/quitar etiquetas de la tarea resaltada"),
        ("F", "Filtrar el tablero por una etiqueta"),
        ("M", "Mover la tarea a la siguiente columna (local, hasta sincronizar)"),
        ("D", "Eliminar (pide confirmación, local hasta sincronizar)"),
        ("R", "Releer las tareas del repositorio local (bloqueado si hay cambios sin guardar)"),
        ("P", "Volver a la selección de proyecto"),
        ("Tab", "Siguiente campo en un formulario"),
        ("Esc", "Cancelar / cerrar"),
        ("Q", "Salir de Rustask"),
        ("●", "Marca una tarea o etiqueta con cambios aún no sincronizados"),
    ];
    let lineas: Vec<Line> = atajos
        .iter()
        .map(|(tecla, desc)| {
            Line::from(vec![
                Span::styled(
                    format!("{tecla:<8}"),
                    Style::default()
                        .fg(COLOR_ACENTO)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(*desc, Style::default().fg(COLOR_TEXTO_SEC)),
            ])
        })
        .collect();

    let relleno = Layout::default()
        .margin(1)
        .constraints([Constraint::Min(0)])
        .split(interior)[0];
    f.render_widget(Paragraph::new(lineas).wrap(Wrap { trim: true }), relleno);
}

fn pintar_aviso_cambios_pendientes(f: &mut Frame, cantidad: usize) {
    let area = f.area();
    let plural = if cantidad == 1 { "cambio" } else { "cambios" };
    let texto = format!(" ● {cantidad} {plural} sin sincronizar · [Enter] guardar en GitHub ");
    let ancho = (texto.len() as u16).min(area.width);
    if ancho == 0 {
        return;
    }
    let franja = Rect {
        x: area.x,
        y: area.y,
        width: ancho,
        height: 1,
    };
    f.render_widget(Clear, franja);
    f.render_widget(
        Paragraph::new(texto).style(
            Style::default()
                .bg(COLOR_PENDIENTE)
                .fg(COLOR_SOBRE_ACENTO)
                .add_modifier(Modifier::BOLD),
        ),
        franja,
    );
}

fn pintar_estado_cargando(f: &mut Frame) {
    let area = f.area();
    let texto = " ⏳ Sincronizando con GitHub… ";
    let ancho = texto.len() as u16;
    if area.width <= ancho {
        return;
    }
    let franja = Rect {
        x: area.x + area.width - ancho,
        y: area.y,
        width: ancho,
        height: 1,
    };
    f.render_widget(Clear, franja);
    f.render_widget(
        Paragraph::new(texto).style(
            Style::default()
                .bg(COLOR_ACENTO)
                .fg(COLOR_SOBRE_ACENTO)
                .add_modifier(Modifier::BOLD),
        ),
        franja,
    );
}

/// Antes esto era una franja de una sola línea en la parte de arriba de la
/// terminal, así que un mensaje de varias líneas (típico de un `git push`
/// rechazado: "To <url>" + "! [rejected]" + "error: ..." + varios "hint:")
/// se veía cortado tras la primera línea. Ahora es un popup con borde que
/// envuelve el texto y crece verticalmente según haga falta, hasta un
/// límite razonable en pantallas pequeñas.
fn pintar_error_global(f: &mut Frame, mensaje: &str) {
    let area_total = f.area();
    let color_texto_alerta = Color::Rgb(20, 10, 10);

    let ancho = area_total.width.min(90).max(30);
    let x = area_total.x + (area_total.width.saturating_sub(ancho)) / 2;
    let ancho_texto = ancho.saturating_sub(4).max(1);

    // Cuántas filas ocupará el mensaje ya envuelto a `ancho_texto`, para
    // dimensionar el popup en vez de dejarlo fijo en una línea.
    let lineas_envueltas: u16 = mensaje
        .lines()
        .map(|linea| {
            let longitud = (linea.chars().count() as u16).max(1);
            (longitud + ancho_texto - 1) / ancho_texto
        })
        .sum::<u16>()
        .max(1);

    let alto_maximo = area_total.height.saturating_sub(4).max(3);
    let alto_contenido = lineas_envueltas.min(alto_maximo);
    // +2 cabecera (título) + 2 líneas de borde + 1 pie de atajo
    let alto = (alto_contenido + 5).min(area_total.height.saturating_sub(1));
    let y = area_total.y + 1;

    let area = Rect {
        x,
        y,
        width: ancho,
        height: alto,
    };
    f.render_widget(Clear, area);

    let bloque = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(COLOR_ALTA))
        .title(Span::styled(
            " ⚠ Aviso ",
            Style::default()
                .fg(color_texto_alerta)
                .bg(COLOR_ALTA)
                .add_modifier(Modifier::BOLD),
        ));
    let interior = bloque.inner(area);
    f.render_widget(bloque, area);

    let filas = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(interior);

    f.render_widget(
        Paragraph::new(mensaje)
            .wrap(Wrap { trim: false })
            .style(Style::default().fg(Color::White)),
        filas[0],
    );
    f.render_widget(
        Paragraph::new("[Esc] cerrar").style(Style::default().fg(COLOR_TEXTO_SEC)),
        filas[1],
    );
}

// ============================================================
//  UTILIDADES
// ============================================================

fn color_prioridad(prioridad: &str) -> (Color, &'static str) {
    match prioridad {
        "Alta" => (COLOR_ALTA, "Alta"),
        "Baja" => (COLOR_BAJA, "Baja"),
        _ => (COLOR_MEDIA, "Media"),
    }
}

fn color_desde_hex(hex: &str) -> Color {
    let hex = hex.trim_start_matches('#');
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
    Color::Rgb(r, g, b)
}

fn linea_atajos(pares: &[(&str, &str)]) -> Line<'static> {
    let mut spans = Vec::new();
    for (i, (tecla, texto)) in pares.iter().enumerate() {
        if i > 0 {
            spans.push(Span::raw("  "));
        }
        spans.push(Span::styled(
            format!("[{tecla}]"),
            Style::default()
                .fg(COLOR_ACENTO)
                .add_modifier(Modifier::BOLD),
        ));
        spans.push(Span::raw(" "));
        spans.push(Span::styled(
            texto.to_string(),
            Style::default().fg(COLOR_TEXTO_SEC),
        ));
    }
    Line::from(spans)
}

fn area_centrada(pct_x: u16, pct_y: u16, area: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - pct_y) / 2),
            Constraint::Percentage(pct_y),
            Constraint::Percentage((100 - pct_y) / 2),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - pct_x) / 2),
            Constraint::Percentage(pct_x),
            Constraint::Percentage((100 - pct_x) / 2),
        ])
        .split(vertical[1])[1]
}
