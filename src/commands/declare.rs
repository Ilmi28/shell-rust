use crate::commands::Command;
use crate::utils::writer;

pub struct DeclareCommand;

impl Command for DeclareCommand {
    fn execute(&self, args: &[String], ctx: &mut super::ShellContext) -> std::io::Result<()> {
        let arg = args.first().map(|s| s.as_str());
        match arg {
            Some("-p") => {
                if let Some(var) = args.get(1) {
                    writer::write_stderr(&format!("declare: {var}: not found\n"), ctx.out)?;
                }
            }
            Some(_) => {}
            None => {}
        }
        Ok(())
    }
}
