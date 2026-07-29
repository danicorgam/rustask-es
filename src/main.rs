mod app;
mod config;
mod git_local;
mod models;
mod ui;

use app::App;
use crossterm::event::{self, Event};

#[tokio::main]
async fn main() {
    let mut app = App::new();
    app.cargar_proyectos();

    let mut terminal = ratatui::init();
    loop {
        terminal
            .draw(|f| ui::dibujar(f, &app))
            .expect("Error al dibujar");
        if let Event::Key(tecla) = event::read().expect("Error al leer el teclado") {
            app.manejar_tecla(tecla).await;
        }
        if app.debe_salir {
            break;
        }
    }
    ratatui::restore();
}
