use crate::commands::ShellContext;
use std::io;

use super::Command;

pub struct ExitCommand;

impl Command for ExitCommand {
    fn execute(&self, _args: &[String], ctx: &mut ShellContext) -> io::Result<()> {
        ctx.exit = true;
        Ok(())
    }
}
