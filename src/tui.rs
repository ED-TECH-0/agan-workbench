use agan::{display, provider::Client};
use anyhow::{Result, ensure};
use crossterm::{
    cursor::MoveTo,
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io::{self, IsTerminal, Write};
use unicode_width::UnicodeWidthChar;

struct Screen;
impl Drop for Screen {
    fn drop(&mut self) {
        let _ = execute!(io::stdout(), LeaveAlternateScreen);
        let _ = terminal::disable_raw_mode();
    }
}
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut rows = Vec::new();
    let mut row = String::new();
    let mut used = 0;
    for c in text.chars() {
        let n = c.width().unwrap_or(0);
        if c == '\n' || used + n > width {
            rows.push(std::mem::take(&mut row));
            used = 0;
        }
        if c != '\n' {
            row.push(c);
            used += n
        }
    }
    rows.push(row);
    rows
}
pub fn run(client: &Client, model: &str) -> Result<()> {
    ensure!(
        io::stdin().is_terminal() && io::stdout().is_terminal(),
        "tui needs a terminal"
    );
    let mut out = io::stdout();
    terminal::enable_raw_mode()?;
    let _screen = Screen;
    execute!(out, EnterAlternateScreen)?;
    let mut input = String::new();
    let mut log = String::new();
    let mut offset: usize = 0;
    let mut turns = vec![];
    loop {
        let (w, h) = terminal::size()?;
        ensure!(w >= 34 && h >= 7, "enlarge terminal to at least 34 × 7");
        let width = usize::from(w - 1);
        let height = usize::from(h - 4);
        execute!(out, MoveTo(0, 0), Clear(ClearType::All))?;
        let title = format!(
            "AGAN   {}   ·   Esc exits   PgUp / PgDn",
            display(model).replace(['\n', '\t'], " ")
        );
        write!(out, "{}", wrap(&title, width)[0])?;
        let rows = wrap(&log, width);
        offset = offset.min(rows.len().saturating_sub(height));
        for (i, line) in rows
            .iter()
            .skip(rows.len().saturating_sub(height + offset))
            .take(height)
            .enumerate()
        {
            execute!(out, MoveTo(0, i as u16 + 2))?;
            write!(out, "{line}")?;
        }
        execute!(out, MoveTo(0, h - 1))?;
        write!(out, "> {}", wrap(&input, width - 2).last().unwrap())?;
        out.flush()?;
        let Event::Key(key) = event::read()? else {
            continue;
        };
        if key.kind == KeyEventKind::Release {
            continue;
        }
        match key.code {
            KeyCode::Esc => break,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => break,
            KeyCode::PageUp => offset += height,
            KeyCode::PageDown => offset = offset.saturating_sub(height),
            KeyCode::Backspace => {
                input.pop();
            }
            KeyCode::Char(c) if !c.is_control() && input.len() < 4096 => input.push(c),
            KeyCode::Enter if !input.trim().is_empty() => {
                if input == "/clear" {
                    turns.clear();
                    log.clear();
                    input.clear();
                    continue;
                }
                execute!(out, MoveTo(0, h - 1), Clear(ClearType::CurrentLine))?;
                write!(out, "Waiting for model…")?;
                out.flush()?;
                turns.push(serde_json::json!({"role":"user","content":input}));
                if serde_json::to_vec(&turns)?.len() > 32768 {
                    turns.pop();
                    log.push_str("\nContext full. Type /clear.\n");
                    input.clear();
                    continue;
                }
                log.push_str(&format!("You   {}\n", display(&input)));
                match client.complete(model, &turns) {
                    Ok(answer) => {
                        log.push_str(&format!(
                            "Agan  {}\n\n",
                            display(&answer).replace('\t', "    ")
                        ));
                        turns.push(serde_json::json!({"role":"assistant","content":answer}));
                    }
                    Err(e) => {
                        turns.pop();
                        log.push_str(&format!("Error  {e}\n"));
                    }
                }
                input.clear();
                offset = 0;
            }
            _ => {}
        }
    }
    Ok(())
}
