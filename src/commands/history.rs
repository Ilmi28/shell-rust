use std::fs;

use crate::{commands::Command, utils::writer};

pub struct HistoryCommand;

impl Command for HistoryCommand {
    fn execute(&self, args: &[String], ctx: &mut super::ShellContext) -> std::io::Result<()> {
        let mut history = ctx.history.get_all();
        if args.is_empty() {
            for rec in history {
                writer::write_stdout(&format!("    {}  {}\n", rec.number, rec.command), ctx.out)?;
            }
        } else if let Ok(last) = args[0].parse::<usize>() {
            let n = history.len();
            history = history[n - last..n].to_vec();

            for rec in history {
                writer::write_stdout(&format!("    {}  {}\n", rec.number, rec.command), ctx.out)?;
            }
        } else if args.len() > 1 && args[0] == "-r" && let Ok(content) = fs::read_to_string(args[1].clone()) {
            for line in content.lines() {
                ctx.history.add(line)
            }
        }
        Ok(())
    }
}