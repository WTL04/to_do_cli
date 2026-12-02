use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use directories::ProjectDirs;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, Borders, Clear, List, Paragraph},
};
use ratatui_textarea::TextArea;
use std::{fs, path::PathBuf};

use crate::backend::Store;
mod backend;

struct App<'a> {
    store: Store,
    show_add: bool,
    input: TextArea<'a>,
}

fn get_path() -> PathBuf {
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

fn view(app: &App, frame: &mut Frame) {
    // --- layout setup ---
    let [title_area, main_area, instructions_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .horizontal_margin(50)
    .areas(frame.area());

    // --- title ---
    let title = Line::from(" TO DO Lists ".bold());
    frame.render_widget(Paragraph::new(title).centered(), title_area);

    // --- instructions ---
    let instructions = Line::from(vec![
        " add ".into(),
        " <a> ".bold().blue(),
        " quit ".into(),
        " <q> ".bold().blue(),
    ]);
    frame.render_widget(Paragraph::new(instructions).centered(), instructions_area);

    // --- left area, list view ---
    let names = app.store.view_my_lists().unwrap_or_else(|e| vec![e]);
    frame.render_widget(
        List::new(names).block(Block::new().borders(Borders::ALL).title(" Lists ")),
        main_area,
    );

    // --- add popup layout---
    if app.show_add {
        let [_, mid, _] = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Length(4),
            Constraint::Fill(1),
        ])
        .areas(frame.area());
        let [_, popup, _] = Layout::horizontal([
            Constraint::Fill(1),
            Constraint::Percentage(40),
            Constraint::Fill(1),
        ])
        .areas(mid);

        frame.render_widget(Clear, popup);
        frame.render_widget(&app.input, popup);
    }
}

fn new_input() -> TextArea<'static> {
    // reset input and toggle
    let mut input = TextArea::default();
    input.set_placeholder_text("List name + Enter");
    input.set_placeholder_style(Style::default().fg(Color::Cyan));
    input.set_alignment(Alignment::Center);
    input.set_block(
        Block::new()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Cyan)),
    );
    input
}

fn handle_add_popup(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc => app.show_add = false,
        KeyCode::Enter => {
            // parse input into string
            let name = app.input.lines().join(" ").trim().to_string();

            // create list into backend store
            if !name.is_empty() {
                let _ = app.store.create_list(name);
            }

            // reset input and toggle
            app.input = new_input();
            app.show_add = false;
        }

        // track typed keys and store into TextArea
        _ => {
            app.input.input(key);
        }
    }
}

fn main() -> std::io::Result<()> {
    // get path and load existing Store
    let path = get_path();
    let loaded_store = backend::load(&path);

    // initialize textarea for inputting text
    let input = new_input();

    // initialize app
    let mut app = App {
        store: loaded_store,
        show_add: false,
        input,
    };

    ratatui::run(|terminal| -> std::io::Result<()> {
        loop {
            terminal.draw(|frame| view(&app, frame))?;

            match event::read()? {
                // wait for key events
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    // specified key events
                    if app.show_add {
                        handle_add_popup(&mut app, key);
                    } else {
                        match key.code {
                            KeyCode::Char('q') => return Ok(()),
                            KeyCode::Char('a') => app.show_add = true,
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }
    })?;

    backend::save(&app.store, &path)?;
    Ok(())
}
