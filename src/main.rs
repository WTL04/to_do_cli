use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use directories::ProjectDirs;
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::Stylize,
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
    let [title_area, main_area, instructions_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    let [left_area, right_area] =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
            .spacing(1)
            .areas(main_area);

    let title = Line::from(" TO DO Lists ".bold());
    frame.render_widget(Paragraph::new(title).centered(), title_area);

    let instructions = Line::from(vec![
        " add ".into(),
        " <a> ".bold(),
        " quit ".into(),
        " <q> ".bold(),
    ]);
    frame.render_widget(Paragraph::new(instructions).centered(), instructions_area);

    let names = app.store.view_my_lists().unwrap_or_else(|e| vec![e]);
    frame.render_widget(
        List::new(names).block(Block::new().borders(Borders::ALL).title(" Lists ")),
        left_area,
    );

    frame.render_widget(
        Paragraph::new("Select a list").block(Block::new().borders(Borders::ALL).title(" Items ")),
        right_area,
    );

    if app.show_add {
        let [_, mid, _] = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Length(3),
            Constraint::Fill(1),
        ])
        .areas(frame.area());
        let [_, popup, _] = Layout::horizontal([
            Constraint::Fill(1),
            Constraint::Percentage(60),
            Constraint::Fill(1),
        ])
        .areas(mid);
        frame.render_widget(Clear, popup);
        frame.render_widget(&app.input, popup);
    }
}

fn main() -> std::io::Result<()> {
    let path = get_path();
    let loaded_store = backend::load(&path);

    let mut input = TextArea::default();
    input.set_placeholder_text("List name + Enter");
    let mut app = App {
        store: loaded_store,
        show_add: false,
        input,
    };

    ratatui::run(|terminal| -> std::io::Result<()> {
        loop {
            terminal.draw(|frame| view(&app, frame))?;

            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    if app.show_add {
                        match key.code {
                            KeyCode::Esc => app.show_add = false,
                            KeyCode::Enter => {
                                let name = app.input.lines().join(" ").trim().to_string();
                                if !name.is_empty() {
                                    let _ = app.store.create_list(name);
                                }
                                app.input = TextArea::default();
                                app.show_add = false;
                            }
                            _ => {
                                app.input.input(key);
                            }
                        }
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
