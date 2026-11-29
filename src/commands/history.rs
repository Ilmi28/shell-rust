use crate::{commands::Command, history::history_helper, utils::writer};

pub struct HistoryCommand;

impl Command for HistoryCommand {
    fn execute(&self, args: &[String], ctx: &mut super::ShellContext) -> std::io::Result<()> {
        let arg = args.first().map(|s| s.as_str());
        match arg {
            Some("-r") => {
                if let Some(path) = args.get(1) {
                    history_helper::load_history(path, ctx.history)?;
                } else {
                    writer::write_stderr("usage: history -r [path]\n", ctx.out)?;
                }
            }
            Some("-w") => {
                if let Some(path) = args.get(1) {
                    history_helper::save_history(path, ctx.history, false)?;
                } else {
                    writer::write_stderr("usage: history -w [path]\n", ctx.out)?;
                }
            }
            Some("-a") => {
                if let Some(path) = args.get(1) {
                    history_helper::save_history(path, ctx.history, true)?;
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
                        writer::write_stdout(
                            &format!("    {}  {}\n", rec.number, rec.command),
                            ctx.out,
                        )?;
                    }
                } else {
                    writer::write_stderr("usage: history [num]\n", ctx.out)?;
                }
            }
            None => {
                let history = ctx.history.get_all();

                for rec in history {
                    writer::write_stdout(
                        &format!("    {}  {}\n", rec.number, rec.command),
                        ctx.out,
                    )?;
                }
            }
        }
        Ok(())
    }
}
