use std::io::{self, IsTerminal};

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{Block, List, ListState};

/// Shows a list and returns the chosen indexes, or `None` if cancelled.
pub fn pick(title: &str, items: &[String], multi: bool) -> io::Result<Option<Vec<usize>>> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(io::Error::other(
            "this command needs an interactive terminal",
        ));
    }
    let mut terminal = ratatui::try_init()?;
    let result = run(&mut terminal, title, items, multi);
    ratatui::restore();
    result
}

fn run(
    terminal: &mut ratatui::DefaultTerminal,
    title: &str,
    items: &[String],
    multi: bool,
) -> io::Result<Option<Vec<usize>>> {
    let mut checked = vec![false; items.len()];
    let mut state = ListState::default().with_selected(Some(0));
    let help = if multi {
        "↑/↓ move · space toggle · enter confirm · q cancel"
    } else {
        "↑/↓ move · enter select · q cancel"
    };

    loop {
        terminal.draw(|frame| {
            let rows = items.iter().zip(&checked).map(|(item, on)| match multi {
                true => format!("[{}] {item}", if *on { 'x' } else { ' ' }),
                false => item.clone(),
            });
            let list = List::new(rows)
                .block(Block::bordered().title(title).title_bottom(help))
                .highlight_style(Style::new().add_modifier(Modifier::REVERSED));
            frame.render_stateful_widget(list, frame.area(), &mut state);
        })?;

        let Event::Key(key) = event::read()? else {
            continue;
        };
        if key.kind != KeyEventKind::Press {
            continue;
        }
        let current = state.selected().unwrap_or(0);
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => state.select_previous(),
            KeyCode::Down | KeyCode::Char('j') => state.select_next(),
            KeyCode::Char(' ') if multi => checked[current] = !checked[current],
            KeyCode::Enter if multi => {
                return Ok(Some((0..items.len()).filter(|&i| checked[i]).collect()));
            }
            KeyCode::Enter => return Ok(Some(vec![current])),
            KeyCode::Esc | KeyCode::Char('q') => return Ok(None),
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => return Ok(None),
            _ => {}
        }
    }
}
