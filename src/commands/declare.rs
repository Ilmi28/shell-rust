use crate::commands::Command;

pub struct DeclareCommand;

impl Command for DeclareCommand {
    fn execute(&self, _args: &[String], _ctx: &mut super::ShellContext) -> std::io::Result<()> {
        todo!()
    }
}
