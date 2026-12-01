use crate::commands::Command;
use crate::utils::writer;

pub struct DeclareCommand;

impl Command for DeclareCommand {
    fn execute(&self, args: &[String], ctx: &mut super::ShellContext) -> std::io::Result<()> {
        let arg = args.first().map(|s| s.as_str());
        match arg {
            Some("-p") => {
                if let Some(key) = args.get(1) {
                    if let Some(value) = ctx.variables.get(key) {
                        writer::write_stdout(&format!("declare -- {key}=\"{value}\"\n"), ctx.out)?;
                    } else {
                        writer::write_stderr(&format!("declare: {key}: not found\n"), ctx.out)?;
                    }
                } else {
                    writer::write_stderr("usage: declare -p [variable]\n", ctx.out)?;
                }
            }
            Some(arg) => {
                let parsed: Vec<&str> = arg.split("=").collect();
                if parsed.len() >= 2 {
                    let key = parsed.first().unwrap();
                    let value = parsed[1..].join("");
                    ctx.variables.add(key.to_string(), value);
                } else {
                    writer::write_stderr("usage: declare [variable]=[value]\n", ctx.out)?;
                }
            }
            None => {}
        }
        Ok(())
    }
}
