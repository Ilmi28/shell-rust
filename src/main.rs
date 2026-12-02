use codecrafters_shell::{
    CommandRegistry,
    commands::ShellContext,
    completion::CompletionRegistry,
    history::{HistoryRegistry, storage},
    jobs::{JobRegistry, display},
    terminal::{pipeline, reader, termios},
    utils::{
        file, parser,
        writer::{self},
    },
    variables::{self, VariableRegistry},
};
use std::io::{self};

fn main() -> io::Result<()> {
    let command_registry = CommandRegistry::new();
    let mut completion_registry = CompletionRegistry::default();
    let mut job_registry = JobRegistry::default();
    let mut var_registry = VariableRegistry::default();
    let mut history = HistoryRegistry::default();
    storage::load_history_env(&mut history)?;
    let _terminal = termios::RawTerminal::enable_raw_mode();
    loop {
        display::write_done_jobs(&mut job_registry)?;
        let input = reader::read_input(&completion_registry, &command_registry, &mut history)?;

        if input.is_empty() {
            println!();
            continue;
        }

        history.add(&input);

        let (command, mut args) = parser::parse_command(&input);
        variables::resolver::resolve_variables_args(&mut args, &var_registry);
        let mut output_redirect = parser::parse_output_redirect(&mut args)?;

        let mut ctx = ShellContext {
            commands: &command_registry,
            completions: &mut completion_registry,
            jobs: &mut job_registry,
            history: &mut history,
            out: &mut output_redirect,
            variables: &mut var_registry,
            exit: false,
        };

        if args.iter().any(|arg| arg == "|") {
            let commands = pipeline::extract_commands(&command, &args);
            pipeline::run_pipeline(commands, &mut ctx)?;
            continue;
        }
        let background = parser::extract_background(&mut args);

        let result = command_registry.run(&command, &args, &mut ctx)?;
        if ctx.exit {
            break;
        }
        if result {
            continue;
        }

        if file::get_command_path(&command).is_some() {
            if background {
                file::execute_command_background(
                    &command,
                    &args,
                    &mut output_redirect,
                    &mut job_registry,
                )?;
            } else {
                file::execute_command(&command, &args, &mut output_redirect)?;
            }
            continue;
        }

        writer::write_stderr(&format!("{command}: command not found\n"), &output_redirect)?;
    }
    Ok(())
}
