use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use directories::ProjectDirs;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Stylize,
    text::Line,
    widgets::{Block, Borders, Clear, List, Paragraph},
};
use ratatui_textarea::TextArea;
use std::{fs, path::PathBuf};

use crate::backend::Store;
mod backend;

// ---------- app ----------
struct App<'a> {
    store: Store,
    show_add: bool,
    input: TextArea<'a>,
}

impl<'a> App<'a> {
    fn new(store: Store) -> Self {
        let mut input = TextArea::default();
        input.set_placeholder_text("List name + Enter");
        Self {
            store,
            show_add: false,
            input,
        }
    }
}

// ---------- theme (single place for styling) ----------
fn panel(title: &str) -> Block<'_> {
    Block::new()
        .borders(Borders::ALL)
        .title(format!(" {title} "))
}

// ---------- layout helpers ----------
fn centered_popup(area: Rect, width_pct: u16, height: u16) -> Rect {
    let [_, mid, _] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(height),
        Constraint::Fill(1),
    ])
    .areas(area);
    let [_, popup, _] = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Percentage(width_pct),
        Constraint::Fill(1),
    ])
    .areas(mid);
    popup
}

// ---------- render components ----------
fn render_title(frame: &mut Frame, area: Rect) {
    let title = Line::from(" TO DO Lists ".bold());
    frame.render_widget(Paragraph::new(title).centered(), area);
}

fn render_footer(frame: &mut Frame, area: Rect) {
    let instructions = Line::from(vec![
        " add ".into(),
        " <a> ".bold(),
        " quit ".into(),
        " <q> ".bold(),
    ]);
    frame.render_widget(Paragraph::new(instructions).centered(), area);
}

fn render_lists(app: &App, frame: &mut Frame, area: Rect) {
    let names = app.store.view_my_lists().unwrap_or_else(|e| vec![e]);
    frame.render_widget(List::new(names).block(panel("Lists")), area);
}

fn render_detail(frame: &mut Frame, area: Rect) {
    frame.render_widget(Paragraph::new("Select a list").block(panel("Items")), area);
}

fn render_add_popup(app: &App, frame: &mut Frame) {
    let popup = centered_popup(frame.area(), 60, 3);
    frame.render_widget(Clear, popup);
    frame.render_widget(&app.input, popup);
}

// view only does layout + calls components, no inline styling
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

    render_title(frame, title_area);
    render_lists(app, frame, left_area);
    render_detail(frame, right_area);
    render_footer(frame, instructions_area);

    if app.show_add {
        render_add_popup(app, frame);
    }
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

fn main() -> std::io::Result<()> {
    let path = get_path();
    let mut app = App::new(backend::load(&path));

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
