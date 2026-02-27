use anyhow::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io::{self, Stdout};

mod actions;
mod app;
mod config;
mod ui;

use app::{App, Screen};

type Term = Terminal<CrosstermBackend<Stdout>>;

fn main() -> Result<()> {
    let config = config::load_config()?;
    let mut app = App::new(config);

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let result = run_app(&mut terminal, &mut app);

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(e) = result {
        eprintln!("Error: {e}");
    }

    Ok(())
}

fn run_app(terminal: &mut Term, app: &mut App) -> Result<()> {
    loop {
        terminal.draw(|f| ui::render(f, app))?;

        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }

            match &app.screen {
                Screen::VmList => match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                    KeyCode::Up | KeyCode::Char('k') => app.previous(),
                    KeyCode::Down | KeyCode::Char('j') => app.next(),
                    KeyCode::Enter => app.open_connection_menu(),
                    _ => {}
                },
                Screen::ConnectionMenu(_) => match key.code {
                    KeyCode::Esc | KeyCode::Char('q') => app.close_connection_menu(),
                    KeyCode::Up | KeyCode::Char('k') => app.menu_previous(),
                    KeyCode::Down | KeyCode::Char('j') => app.menu_next(),
                    KeyCode::Enter => {
                        let menu_sel = app.menu_selected;
                        if let Some(vm) = app.selected_vm() {
                            let vm = vm.clone();
                            let ssh_key = app.ssh_key.clone();

                            match menu_sel {
                                0 => {
                                    restore_terminal(terminal)?;
                                    actions::connect_ssh(&vm, &ssh_key);
                                }
                                1 => {
                                    restore_terminal(terminal)?;
                                    actions::connect_virsh(&vm);
                                }
                                2 => {
                                    actions::connect_virt_viewer(&vm)?;
                                    app.close_connection_menu();
                                }
                                _ => {}
                            }
                        }
                    }
                    KeyCode::Char('1') => {
                        if let Some(vm) = app.selected_vm() {
                            let vm = vm.clone();
                            let ssh_key = app.ssh_key.clone();
                            restore_terminal(terminal)?;
                            actions::connect_ssh(&vm, &ssh_key);
                        }
                    }
                    KeyCode::Char('2') => {
                        if let Some(vm) = app.selected_vm() {
                            let vm = vm.clone();
                            restore_terminal(terminal)?;
                            actions::connect_virsh(&vm);
                        }
                    }
                    KeyCode::Char('3') => {
                        if let Some(vm) = app.selected_vm() {
                            let vm = vm.clone();
                            actions::connect_virt_viewer(&vm)?;
                            app.close_connection_menu();
                        }
                    }
                    _ => {}
                },
            }
        }
    }
}

fn restore_terminal(terminal: &mut Term) -> Result<()> {
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;
    Ok(())
}
