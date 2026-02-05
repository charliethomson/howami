use ratatui::DefaultTerminal;

use crate::state::State;

mod field;
mod state;
mod util;

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    ratatui::run(main_loop)?;
    Ok(())
}

fn main_loop(terminal: &mut DefaultTerminal) -> color_eyre::Result<()> {
    let mut state = State::new()?;

    while !state.quit_requested {
        state.update()?;

        terminal.draw(|frame| {
            state.render(frame);
        })?;
    }

    Ok(())
}
