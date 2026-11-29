use std::{
    env,
    io::{self, Read, Write},
};

use crate::{
    CommandRegistry,
    completion::{CompletionRegistry, autocomplete},
    consts,
    history::HistoryRegistry,
    utils::parser,
};

const NEW_LINE: u8 = b'\n';
const ENTER: u8 = b'\r';
const BACKSPACE: u8 = 127;
const TAB: u8 = b'\t';
const ESC: u8 = 0x1b;
const UP_ARROW: &[u8; 2] = b"[A";
const DOWN_ARROW: &[u8; 2] = b"[B";

const CLEAR_LINE: &str = "\x1b[2K\r";
const BELL: &str = "\x07";

pub const PROMPT: &str = "$ ";

#[derive(PartialEq, Eq, Clone, Copy)]
enum Key {
    None,
    Tab,
    Char,
}

pub fn read_input(
    cmpl_reg: &CompletionRegistry,
    cmd_reg: &CommandRegistry,
    his_reg: &mut HistoryRegistry,
) -> io::Result<String> {
    print!("{PROMPT}");
    io::stdout().flush()?;
    let mut input = String::new();
    let mut prev_key: Key = Key::None;

    let mut nav_history: Vec<String> = his_reg.get_all().into_iter().map(|x| x.command).collect();
    nav_history.push(String::new());
    let mut nav_cursor = nav_history.len() - 1;
    loop {
        let mut chr = [0u8; 1];
        io::stdin().read_exact(&mut chr)?;
        let mut curr_key = Key::Char;
        match chr[0] {
            NEW_LINE | ENTER => {
                break;
            }
            ESC => {
                let mut buf = [0u8; 2];
                io::stdin().read_exact(&mut buf)?;
                match &buf {
                    UP_ARROW => {
                        clear_line();
                        nav_history[nav_cursor] = input;
                        nav_cursor = nav_cursor.saturating_sub(1);
                        let nav_rec = &nav_history[nav_cursor];
                        input = nav_rec.to_string();
                        print!("{PROMPT}{input}");
                    }
                    DOWN_ARROW => {
                        clear_line();
                        nav_history[nav_cursor] = input;
                        if nav_cursor < nav_history.len() - 1 {
                            nav_cursor += 1;
                        }
                        let nav_rec = &nav_history[nav_cursor];
                        input = nav_rec.to_string();
                        print!("{PROMPT}{input}");
                    }
                    _ => {}
                }
                io::stdout().flush()?;
            }
            TAB => {
                curr_key = Key::Tab;
                let (command, args) = parser::parse_command(&input);
                if cmpl_reg.is_completer(&command) {
                    unsafe {
                        env::set_var(consts::ENV_COMP_LINE, &input);
                        env::set_var(consts::ENV_COMP_POINT, input.len().to_string());
                    }
                }

                let mut trailing_space = true;
                let mut autocomplete = if args.is_empty() {
                    autocomplete::get_command_autocomplete(&command, cmd_reg)?
                } else {
                    autocomplete::get_arg_autocomplete(
                        &command,
                        &args,
                        &mut trailing_space,
                        cmpl_reg,
                    )?
                };
                autocomplete.sort();
                autocomplete.dedup();

                if args.is_empty() {
                    command_autocomplete(&autocomplete, &mut input, &prev_key, &mut curr_key)?;
                } else {
                    let prev_input = build_prev_input(&command, &args);
                    arg_autocomplete(
                        &autocomplete,
                        &mut input,
                        &trailing_space,
                        &prev_key,
                        &mut curr_key,
                        &prev_input,
                    )?;
                }

                io::stdout().flush()?;
            }
            BACKSPACE => {
                clear_line();
                input.pop();
                print!("{PROMPT}{input}");
                io::stdout().flush()?;
            }
            _ => {
                input.push(chr[0] as char);
                print!("{}", chr[0] as char);
                io::stdout().flush()?
            }
        }
        prev_key = curr_key;
    }
    if !input.is_empty() {
        println!();
    }
    io::stdout().flush()?;
    Ok(input)
}

fn command_autocomplete(
    autocomplete: &[String],
    input: &mut String,
    prev_key: &Key,
    curr_key: &mut Key,
) -> io::Result<()> {
    if autocomplete.is_empty() {
        print!("{}", BELL);
    } else if autocomplete.len() == 1 {
        clear_line();
        let suggestion = autocomplete.first().unwrap();
        *input = format!("{suggestion} ");
        print!("{PROMPT}{suggestion} ");
        *curr_key = Key::None;
    } else {
        if *prev_key == Key::Tab {
            let suggestions = autocomplete.join("  ");
            print!("\n{suggestions}");
            print!("\n{PROMPT}{input}");
            *curr_key = Key::None;
            io::stdout().flush()?;
        } else {
            print!("{}", BELL);
            clear_line();
            let prefix = autocomplete::extract_common_prefix(autocomplete)?;
            *input = prefix.to_string();
            print!("{PROMPT}{prefix}");
        }
    }
    Ok(())
}

fn arg_autocomplete(
    autocomplete: &[String],
    input: &mut String,
    trailing_space: &bool,
    prev_key: &Key,
    curr_key: &mut Key,
    prev_input: &str,
) -> io::Result<()> {
    if autocomplete.is_empty() {
        print!("{}", BELL);
    } else if autocomplete.len() == 1 {
        clear_line();
        let suggestion = autocomplete.first().unwrap();
        *input = format!("{prev_input} {suggestion}");
        print!("{PROMPT}{prev_input} {suggestion}");
        if *trailing_space {
            input.push(' ');
            print!(" ");
        }
    } else {
        if *prev_key == Key::Tab {
            let suggestions = autocomplete.join("  ");
            print!("\n{suggestions}");
            print!("\n{PROMPT}{input}");
            *curr_key = Key::None;
            io::stdout().flush()?;
        } else {
            print!("{}", BELL);
            clear_line();
            let prefix = autocomplete::extract_common_prefix(autocomplete)?;
            *input = format!("{prev_input} {prefix}");
            print!("{PROMPT}{prev_input} {prefix}");
        }
    }
    Ok(())
}

fn build_prev_input(command: &str, args: &[String]) -> String {
    if args.is_empty() {
        return String::new();
    }
    let prev_args = &args[..args.len() - 1];
    if prev_args.is_empty() {
        command.to_string()
    } else {
        let prev_args = prev_args.join(" ");
        format!("{command} {prev_args}")
    }
}

fn clear_line() {
    print!("{}", CLEAR_LINE);
}
