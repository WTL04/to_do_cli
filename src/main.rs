use crossterm::event::{
    self,
    Event::{self, Key},
    KeyCode::{self},
    KeyEvent, KeyEventKind,
};
use directories::ProjectDirs;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout},
    style::{Color, Modifier, Style, Stylize},
    text::Line,
    widgets::{Block, Borders, Clear, List, ListState, Paragraph},
};
use ratatui_textarea::TextArea;
use std::{fs, path::PathBuf};

use crate::backend::Store;
mod backend;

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

fn view(app: &mut App, frame: &mut Frame) {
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
    frame.render_widget(instructions_component(), instructions_area);

    // --- main list view ---
    frame.render_stateful_widget(main_list_component(app), main_area, &mut app.list_state);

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
            Constraint::Percentage(20),
            Constraint::Fill(1),
        ])
        .areas(mid);

        frame.render_widget(Clear, popup);
        frame.render_widget(&app.input, popup);
    }

    // --- list item layout ---
    if app.show_list {
        // clear main layout
        frame.render_widget(Clear, main_area);
        frame.render_widget(Clear, title_area);
        frame.render_widget(Clear, instructions_area);

        // list name -> title
        let list_name: String = app.current_list.to_string();
        frame.render_widget(
            Paragraph::new(list_name.clone().bold()).centered(),
            title_area,
        );

        // main list -> list items
        frame.render_stateful_widget(
            list_item_component(&list_name, app),
            main_area,
            &mut app.list_state,
        );
    }
}

// --- components ---
fn new_input_component() -> TextArea<'static> {
    // reset input and toggle
    let mut input = TextArea::default();
    input.set_placeholder_text("List name + Enter");
    input.set_placeholder_style(Style::default().fg(Color::Cyan));
    input.set_alignment(Alignment::Center);
    input.set_block(
        Block::new()
            .borders(Borders::ALL)
            .border_style(Style::default()),
    );
    input
}
fn instructions_component() -> Paragraph<'static> {
    let instructions_text = Line::from(vec![
        " add ".into(),
        " <a> ".bold().blue(),
        " quit ".into(),
        " <q> ".bold().blue(),
    ]);
    Paragraph::new(instructions_text).centered()
}
fn main_list_component(app: &mut App) -> List<'static> {
    let names = app.store.view_my_lists().unwrap_or_else(|e| vec![e]);
    List::new(names)
        .block(Block::new().borders(Borders::ALL).title(" Lists "))
        .highlight_symbol("> ")
        .highlight_style(Modifier::REVERSED)
}

fn list_item_component(list_name: &String, app: &mut App) -> List<'static> {
    let names = app
        .store
        .view_items_in_list(list_name)
        .unwrap_or_else(|e| vec![e]);
    List::new(names)
        .block(Block::new().borders(Borders::ALL).title(" Lists "))
        .highlight_symbol("> ")
        .highlight_style(Modifier::REVERSED)
}

// --- app state handling ---

// returns current selected list as String
fn get_current_list_name(app: &mut App) -> String {
    let names = app.store.view_my_lists().unwrap_or_else(|e| vec![e]);
    app.list_state
        .selected()
        .and_then(|i| names.get(i))
        .cloned()
        .unwrap_or_default()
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
            app.input = new_input_component();
            app.show_add = false;
        }

        // track typed keys and store into TextArea
        _ => {
            app.input.input(key);
        }
    }
}

// TODO: call a function that shows list items
fn handle_show_list(app: &mut App, key: KeyEvent) {}

struct App<'a> {
    store: Store,
    list_state: ListState,
    show_add: bool,
    show_list: bool,
    current_list: String,
    input: TextArea<'a>,
}

fn main() -> std::io::Result<()> {
    // get path and load existing Store
    let path = get_path();
    let loaded_store = backend::load(&path);

    // initialize textarea for inputting text
    let input = new_input_component();

    // --- initialize list selection state ---
    let mut state = ListState::default();
    state.select_first();

    // initialize app
    let mut app = App {
        store: loaded_store,
        list_state: state,
        show_add: false,
        show_list: false,
        current_list: String::new(),
        input,
    };

    ratatui::run(|terminal| -> std::io::Result<()> {
        loop {
            terminal.draw(|frame| view(&mut app, frame))?;

            match event::read()? {
                // wait for key events
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    // specified key events
                    if app.show_add {
                        handle_add_popup(&mut app, key);
                    } else if app.show_list {
                        // TODO: call a function that shows list items
                        app.current_list = get_current_list_name(&mut app);
                    } else {
                        match key.code {
                            KeyCode::Char('q') => return Ok(()),
                            KeyCode::Char('a') => app.show_add = true,
                            KeyCode::Enter => app.show_list = true,
                            KeyCode::Down | KeyCode::Char('j') => app.list_state.select_next(),
                            KeyCode::Up | KeyCode::Char('k') => app.list_state.select_previous(),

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
