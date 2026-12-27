use crossterm::{
    cursor::{self, MoveLeft, MoveToColumn, MoveUp},
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    style::Print,
    terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode},
};
use sysinfo::{ProcessRefreshKind, RefreshKind, System};

use std::{
    env,
    io::{self, Stdout, stdout},
};

mod calculator;
mod test;

#[derive(PartialEq)]
enum InputType {
    Whitespace,
    Num,
    Letter,
    Other,
}

// Main function to handle user input and interfacing with calculator
fn main() -> io::Result<()> {
    // Detect if the user is running powershell and warn them
    // Powershell doesn't properly parse user input with things like commas if the user doesn't put the input in quotes
    if running_in_powershell() {
        println!(
            "Warning: running this program in Powershell might cause unexpected behavior due to its input handling. Press enter to continue."
        );
        let mut input = String::new();
        loop {
            io::stdin()
                .read_line(&mut input)
                .expect("Unable to read user input");
            if !input.is_empty() {
                break;
            }
        }
    }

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
        .map(|r| r.to_string()) // convert result to string
        .unwrap_or("".to_string()); // hide errors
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
        if let Event::Key(key_event) = event::read()? {
            if key_event.kind == KeyEventKind::Press {
                match key_event.code {
                    KeyCode::Esc => {
                        break;
                    }
                    KeyCode::Char(c) => {
                        // Detect ctrl+c to exit
                        if c == 'c' && key_event.modifiers == KeyModifiers::CONTROL {
                            break;
                        }

                        // Ctrl+w can be triggered if the user presses ctrl+backspace
                        if c == 'w' && key_event.modifiers == KeyModifiers::CONTROL {
                            backspace_word(&mut input, cursor::position()?.0, &mut stdout);
                            continue;
                        }

                        // if c == 'd' && key_event.modifiers == KeyModifiers::CONTROL {
                        //     delete_word(&mut input, cursor::position()?.0, &mut stdout);
                        //     continue;
                        // }

                        // Save user input
                        input.insert(cursor::position()?.0 as usize - 2, c);

                        print_output(&mut stdout, &input)?;
                    }
                    KeyCode::Backspace => {
                        let cursor_pos = cursor::position()?.0;

                        if key_event.modifiers == KeyModifiers::CONTROL {
                            backspace_word(&mut input, cursor_pos, &mut stdout);
                            continue;
                        }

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

                        // if key_event.modifiers == KeyModifiers::CONTROL {
                        //     delete_word(&mut input, cursor_pos, &mut stdout);
                        //     continue;
                        // }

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

                        // Ctrl+left arrow support
                        // Keep moving back until reach a different type of char then the current char
                        // Types of chars are: whitespace, nums, letters, and others
                        if key_event.modifiers == KeyModifiers::CONTROL {
                            let input_chars: Vec<char> = input.chars().collect();

                            // Prevent invalid indices
                            if current_pos < 3 {
                                continue;
                            }

                            let cursor_pos_char = input_chars
                                .get(current_pos as usize - 3)
                                .expect("Couldn't find current char in input");

                            let mut pos = current_pos as usize - 1;
                            while pos > 2 {
                                let new_char = input_chars
                                    .get(pos - 3)
                                    .expect("Couldn't find char in current pos");
                                // Type of char changed
                                if classify_user_input(new_char)
                                    != classify_user_input(cursor_pos_char)
                                {
                                    break;
                                }
                                pos -= 1;
                            }
                            execute!(stdout, MoveToColumn(pos as u16))?;
                            continue;
                        }

                        // Limit cursor movement to ensure it doesn't move too far left
                        execute!(stdout, MoveToColumn((current_pos - 1).max(2)))?
                    }
                    KeyCode::Right => {
                        let current_pos = cursor::position()?.0;

                        // Ctrl+right arrow support
                        // Keep moving back until reach a different type of char then the current char
                        // Types of chars are: whitespace, nums, letters, and others
                        if key_event.modifiers == KeyModifiers::CONTROL {
                            let input_chars: Vec<char> = input.chars().collect();

                            // Prevent invalid indices
                            if current_pos > input.len() as u16 + 1 {
                                continue;
                            }

                            let cursor_pos_char = input_chars
                                .get(current_pos as usize - 2)
                                .expect("Couldn't find current char in input");

                            let mut pos = current_pos as usize + 1;
                            while pos < input.len() + 2 {
                                let new_char = input_chars
                                    .get(pos - 2)
                                    .expect("Couldn't find char in current pos");
                                // Type of char changed
                                if classify_user_input(new_char)
                                    != classify_user_input(cursor_pos_char)
                                {
                                    break;
                                }
                                pos += 1;
                            }
                            execute!(stdout, MoveToColumn(pos as u16))?;
                            continue;
                        }

                        // Limit cursor movement to ensure it doesn't move too far left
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

    // Try to disable raw mode to ensure the terminal isn't stuck in raw mode
    let _ = disable_raw_mode();
    Ok(())
}

fn running_in_powershell() -> bool {
    let Ok(sys) = System::new_with_specifics(
        RefreshKind::nothing().with_processes(ProcessRefreshKind::nothing()),
    ) else {
        // Just return false if there is an error
        return false;
    };

    let mut current_pid = match sysinfo::get_current_pid() {
        Ok(pid) => pid,
        Err(_) => return false,
    };

    for _ in 0..5 {
        let Some(p) = sys.process(current_pid) else {
            return false;
        };

        let p_name = p.name().to_string_lossy().to_lowercase();
        if p_name == "powershell.exe" {
            return true;
        }

        // Couldn't find match, so try traversing up to parent process
        match p.parent() {
            Some(parent_pid) => current_pid = parent_pid,
            None => break,
        }
    }

    false
}

// Return the type of input that a user input is
// Used for raw mode ctrl+arrow or ctrl+delete/backspace support
fn classify_user_input(input: &char) -> InputType {
    match input {
        i if i.is_alphabetic() => InputType::Letter,
        i if i.is_numeric() => InputType::Num,
        i if i.is_whitespace() => InputType::Whitespace,
        _ => InputType::Other,
    }
}

fn backspace_word(input: &mut String, cursor_pos: u16, stdout: &mut Stdout) {
    // Reject invalid indices
    if cursor_pos < 3 {
        return;
    }

    // User input
    let input_chars: &Vec<char> = &input.chars().collect();

    // User input char at the cursor position
    let cursor_pos_char = input_chars
        .get(cursor_pos as usize - 3)
        .expect("Couldn't find current char in input");

    // New position to check
    let mut pos = cursor_pos as usize - 1;
    loop {
        println!("Pos: {pos}");
        println!("input: {input}");
        if pos < 2 {
            break;
        }

        // Get new char to compare input to
        let new_char = input_chars
            .get(pos - 2)
            .expect("Couldn't find char in current pos");
        println!("New char: {new_char}");

        // Type of char changed, so should stop
        if classify_user_input(new_char) != classify_user_input(cursor_pos_char) {
            break;
        }

        // Remove new char
        input.remove((pos as usize - 2).max(0).min(input.len() - 1));
        pos -= 1;
    }
    execute!(stdout, MoveToColumn(pos as u16)).expect("Couldn't move to column");
    print_output(stdout, &input).expect("Unable to print output");
}

// fn delete_word(input: &mut String, cursor_pos: u16, stdout: &mut Stdout) {
//     // Reject invalid indices
//     if cursor_pos as usize > 2 + input.len() {
//         return;
//     }

//     // User input
//     let input_chars: &Vec<char> = &input.chars().collect();

//     // User input char at the cursor position
//     let cursor_pos_char = input_chars.get(cursor_pos as usize - 3).expect("Couldn't find current char in input");

//     // New position to check
//     let mut pos = cursor_pos as usize + 1;
//     loop {
//         println!("Pos: {pos}");
//         println!("input: {input}");
//         if pos > input.len() + 1 {
//             break;
//         }

//         // Get new char to compare input to
//         let new_char = input_chars.get(pos - 1).expect("Couldn't find char in current pos");
//         println!("New char: {new_char}");

//         // Type of char changed, so should stop
//         if classify_user_input(new_char) != classify_user_input(cursor_pos_char) {
//             break;
//         }

//         // Remove new char
//         input.remove((pos as usize - 1).max(0).min(input.len() - 1));
//         pos += 1;
//     }
//     execute!(stdout, MoveToColumn(pos as u16)).expect("Couldn't move to column");
//     print_output(stdout, &input).expect("Unable to print output");
// }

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
