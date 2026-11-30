use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use directories::ProjectDirs;
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::Stylize,
    text::Line,
    widgets::{Block, Borders, List, Paragraph},
};
use std::{fs, path::PathBuf};

use crate::backend::Store;
mod backend;

struct App {
    store: Store,
}

// TODO: implement create/delete list
impl App {}

fn get_path() -> PathBuf {
    // resolve app data dir and build the path to data.json for persistant data
    if let Some(proj) = ProjectDirs::from("", "", "to_do_cli") {
        let dir = proj.data_dir();
        if let Err(e) = fs::create_dir_all(dir) {
            eprintln!("could not create dir: {e}");
        }
        dir.join("data.json")
    } else {
        eprintln!("could not resolve data dir, using current dir");
        PathBuf::from("data.json")
    }
}

// view takes in current app state and current frame, and changes the TUI layout
fn view(app: &App, frame: &mut Frame) {
    // setting up parent area layouts
    let [title_area, main_area, instructions_area] = Layout::vertical([
        Constraint::Length(2), // how many lines tall
        Constraint::Fill(1),   // takes up whatever space left
        Constraint::Length(2), // how many lines tall
    ])
    .vertical_margin(2)
    .horizontal_margin(50)
    .areas(frame.area());

    // two main panels split inside the parent middle area
    let [left_area, right_area] =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
            .areas(main_area);

    // setup title
    let title = Line::from(" TO DO Lists ".bold());
    frame.render_widget(Paragraph::new(title).centered(), title_area);

    // setup footer instructions
    let instructions = Line::from(vec![" add new list ".into(), " <a> ".bold()]);
    frame.render_widget(Paragraph::new(instructions).centered(), instructions_area);

    // setup widgets - view all lists
    let names = app.store.view_my_lists().unwrap_or_else(|e| vec![e]);
    frame.render_widget(
        List::new(names).block(Block::new().borders(Borders::ALL)),
        left_area,
    );

    frame.render_widget(
        Paragraph::new("Bottom").block(Block::new().borders(Borders::ALL)),
        right_area,
    );
}

fn main() -> std::io::Result<()> {
    // load existing save
    let path = get_path();
    let loaded_store = backend::load(&path);

    let app = App {
        store: loaded_store,
    };

    // runs the terminal, drawing a frame at a time
    ratatui::run(|terminal| -> std::io::Result<()> {
        loop {
            // call view(app, frame) to render widgets
            terminal.draw(|frame| view(&app, frame))?;

            // terminal records key events
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
                    KeyCode::Char('q') => return Ok(()), // pressing q exits and returns Ok(())
                    _ => {}
                },
                _ => {}
            }
        }
    })?;

    // save on close
    backend::save(&app.store, &path)?;
    Ok(())
}
