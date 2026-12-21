use crossterm::{
    cursor::{self, MoveLeft, MoveToColumn, MoveUp},
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers, ModifierKeyCode},
    execute,
    style::Print,
    terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode},
};

use std::{
    env,
    io::{self, Cursor, Stdout, stdout},
};

mod calculator;
mod test;

// Main function to handle user input and interfacing with calculator
fn main() -> io::Result<()> {
    // First check if the user manually inputed a query
    // If they did so, the answer is just returned wtihout doing the live update thing
    let mut cmd_args: Vec<String> = env::args().collect();
    // First arg is file path
    cmd_args.remove(0);
    if cmd_args.len() > 0 {
        let input = cmd_args.join("");
        let output: String = calculator::evaluate::evaluate(
            calculator::infix_to_postfix::infix_to_postfix(
                calculator::tokenize::tokenize(&input)
                    .map_err(|_| std::io::Error::new(std::io::ErrorKind::Other, ""))?,
            )
            .map_err(|_| std::io::Error::new(std::io::ErrorKind::Other, ""))?,
        )
        .map(|r| r.to_string())
        .unwrap_or("".to_string());
        println!("{output}");

        return Ok(());
    }

    // Set terminal to raw to instantly process user input and display the result
    enable_raw_mode()?;

    let mut input = String::new();
    let mut stdout = stdout();

    execute!(stdout, Print("> "))?;

    loop {
        // Read user inputs
        // TODO: ADD SUPPORT FOR MOVING CURSOR LEFT AND RIGHT AND DEL
        if let Event::Key(key_event) = event::read()? {
            if key_event.kind == KeyEventKind::Press {
                // Detect ctrl+c to exit
                if key_event.code == KeyCode::Char('c')
                    && key_event.modifiers == KeyModifiers::CONTROL
                {
                    break;
                }
                match key_event.code {
                    KeyCode::Esc => {
                        break;
                    }
                    KeyCode::Char(c) => {
                        // Save user input
                        input.insert(cursor::position()?.0 as usize - 2, c);

                        print_output(&mut stdout, &input)?;
                    }
                    KeyCode::Backspace => {
                        let cursor_pos = cursor::position()?.0;
                        // Only backspace if not at the far left
                        if cursor_pos > 2 {
                            input.remove((cursor_pos as usize - 3).max(0).min(input.len() - 1));

                            // Need to move left 2 to offset for the print_output function already moving the cursor left for inserting
                            execute!(stdout, MoveLeft(2))?;

                            print_output(&mut stdout, &input)?;
                        }
                    }
                    KeyCode::Delete => {
                        let cursor_pos = cursor::position()?.0;
                        // Only backspace if not at the far left
                        if cursor_pos < input.len() as u16 + 2 {
                            input.remove((cursor_pos as usize - 2).max(0).min(input.len() - 1));

                            // Need to move left 1 to offset for the print_output function already moving the cursor left for inserting
                            execute!(stdout, MoveLeft(1))?;

                            print_output(&mut stdout, &input)?;
                        }
                    }
                    KeyCode::Left => {
                        let current_pos = cursor::position()?.0;

                        // Ctrl left arrow support
                        if key_event.modifiers == KeyModifiers::CONTROL {
                            // Keep moving back until reach a space or the end
                            let mut pos = current_pos as usize;
                            let mut prev_in_loop = false;
                            while pos > 2 {
                                // If first occurrence (!prev_in_loop), is currently at space char, so need to keep going until find another space char,
                                // so don't break if !prev_in_loop
                                if input
                                    .chars()
                                    .nth(pos - 3)
                                    .expect("Couldn't find char in input?")
                                    == ' '
                                    && prev_in_loop
                                {
                                    break;
                                }
                                pos -= 1;
                                prev_in_loop = true;
                            }
                            execute!(stdout, MoveToColumn(pos as u16))?;
                            continue;
                        }

                        // Limit cursor movement to ensure it doesn't move too far left
                        execute!(stdout, MoveToColumn((current_pos - 1).max(2)))?
                    }
                    KeyCode::Right => {
                        let current_pos = cursor::position()?.0;

                        // Ctrl right arrow support
                        if key_event.modifiers == KeyModifiers::CONTROL {
                            // Keep moving back until reach a space or the end
                            let mut pos = current_pos as usize;
                            let mut prev_in_loop = false;
                            while pos < 2 + input.len() {
                                // If first occurrence (!prev_in_loop), is currently at space char, so need to keep going until find another space char,
                                // so don't break if !prev_in_loop
                                if input
                                    .chars()
                                    .nth(pos - 2)
                                    .expect("Couldn't find char in input?")
                                    == ' '
                                    && prev_in_loop
                                {
                                    break;
                                }
                                pos += 1;
                                prev_in_loop = true;
                            }
                            execute!(
                                stdout,
                                MoveToColumn((pos as u16).min(input.len() as u16 + 2))
                            )?;
                            continue;
                        }

                        // Limit cursor movement to ensure it doesn't move too far right
                        execute!(
                            stdout,
                            MoveToColumn((current_pos + 1).min(input.len() as u16 + 2))
                        )?
                    }
                    _ => {}
                }
            }
        }
    }
    Ok(())
}

fn print_output(stdout: &mut Stdout, input: &str) -> io::Result<()> {
    // first save initial cursor position
    let cursor_pos = cursor::position()?.0;

    let output: String = calculator::tokenize::tokenize(input)
        .ok()
        .and_then(|tokens| calculator::infix_to_postfix::infix_to_postfix(tokens).ok())
        .and_then(|postfix| calculator::evaluate::evaluate(postfix).ok())
        .map(|r| r.to_string())
        // Return empty string if error
        .unwrap_or_default();

    // Print output
    execute!(
        // reprint first line
        stdout,
        Print("\r"), // reset cursor to start
        Clear(ClearType::CurrentLine),
        Print(format!("> {}", input)),
        // Print second line
        Print("\r\n"), // set cursor to start of next line
        Clear(ClearType::CurrentLine),
        Print(output),
        // Move cursor back to initial position
        MoveUp(1),
        MoveToColumn((cursor_pos + 1) as u16)
    )?;
    Ok(())
}
