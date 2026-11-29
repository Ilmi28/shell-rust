use std::{fs::{self, File}, io::Read};
use std::io::Write;

use crate::{commands::Command, terminal::history_reg::HistoryRecord, utils::writer};

pub struct HistoryCommand;

impl Command for HistoryCommand {
    fn execute(&self, args: &[String], ctx: &mut super::ShellContext) -> std::io::Result<()> {
        let arg = args.first().map(|s| s.as_str());
        match arg {
            Some("-r") => {
                 if let Some(path) = args.get(1) && let Ok(content) = fs::read_to_string(path) {
                    for line in content.lines() {
                        ctx.history.add(line)
                    }
                } else {
                    writer::write_stderr("usage: history -r [path]\n", ctx.out)?;
                }
            },
            Some("-w") => {
                if let Some(path) = args.get(1) {
                    let history: Vec<String> = ctx.history.get_all().iter().map(|r| r.command.clone()).collect();
                    let mut content = history.join("\n");
                    content.push('\n');
                    fs::write(path, content)?;
                } else {
                    writer::write_stderr("usage: history -w [path]\n", ctx.out)?;
                }
            },
            Some("-a") => {
                if let Some(path) = args.get(1) && let Ok(mut file) = File::options().read(true).append(true).create(true).open(path) {
                    let mut content = String::new();
                    file.read_to_string(&mut content).unwrap();
                    let history = ctx.history.get_all();
                    let lines: Vec<&str> = content.lines().collect();
                    let file_cursor = find_file_cursor(&history, &lines);
                    for (i, rec) in history.iter().enumerate() {
                        let matches_existing = lines.get(file_cursor+i) == Some(&rec.command.as_str());
                        if !matches_existing {
                            writeln!(&mut file, "{}", rec.command)?;
                        }
                    }
                } else {
                    writer::write_stderr("usage: history -a [path]\n", ctx.out)?;
                }
            }
            Some(s) => {
                let mut history = ctx.history.get_all();
                if let Ok(num) = s.parse::<usize>() {
                    let n = history.len();
                history = history[n - num..n].to_vec();

                for rec in history {
                    writer::write_stdout(&format!("    {}  {}\n", rec.number, rec.command), ctx.out)?;
                }
                } else {
                    writer::write_stderr("usage: history [num]\n", ctx.out)?;
                }
            },
            None => {
                let history = ctx.history.get_all();

                for rec in history {
                    writer::write_stdout(&format!("    {}  {}\n", rec.number, rec.command), ctx.out)?;
                }
            }
        }
        Ok(())
    }
}

fn find_file_cursor(history: &[HistoryRecord], lines: &[&str]) -> usize {
    if lines.is_empty() || history.is_empty() {
        return lines.len();
    }
    let first_rec = history.first().unwrap();
    for (index, line) in lines.iter().enumerate() {
        if line.to_string() == first_rec.command {
            return index;
        }
    }
    return lines.len() - 1
}