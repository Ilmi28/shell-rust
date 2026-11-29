use std::fs::File;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;
use std::{env, path::Path};
use std::{fs, io};

use crate::consts;
use crate::jobs::{Job, JobRegistry, JobStatus};
use crate::utils::writer::OutputRedirect;
use crate::utils::{file, writer};

pub fn is_executable(path: &str) -> bool {
    let metadata = match fs::metadata(path) {
        Ok(data) => data,
        Err(_) => return false,
    };
    let permissions = metadata.permissions();
    let mode = permissions.mode();

    metadata.is_file() && mode & 0o111 != 0
}

pub fn get_command_path(command_name: &str) -> Option<String> {
    let path_env = env::var(consts::ENV_PATH).unwrap();
    let paths: Vec<&str> = path_env.split([':', ';']).collect();
    for path in paths {
        let full_path = &format!("{path}/{command_name}");
        let path = Path::new(full_path);
        if path.exists() && file::is_executable(full_path) {
            return Some(full_path.to_string());
        }
    }
    None
}

pub fn get_external_commands_autocomplete(input: &str) -> io::Result<Vec<String>> {
    let mut commands: Vec<String> = Vec::new();
    let path_env = env::var(consts::ENV_PATH).unwrap();
    let paths: Vec<&str> = path_env.split([':', ';']).collect();
    for path in paths {
        let command_paths = fs::read_dir(path)?;
        for command_path_result in command_paths {
            let command_path = match command_path_result {
                Ok(entry) => entry,
                Err(_) => continue,
            };
            let path = command_path.path();
            let path_str = path.to_str().unwrap();
            let file_name = path.file_name().unwrap().to_str().unwrap();
            if file_name.starts_with(input) && is_executable(path_str) {
                commands.push(file_name.trim().to_string());
            }
        }
    }
    Ok(commands)
}

pub fn execute_command_background(
    command: &str,
    args: &Vec<String>,
    output_redirect: &mut OutputRedirect,
    job_reg: &mut JobRegistry,
) -> io::Result<()> {
    let mut ext_command = Command::new(command);
    let ext_command = ext_command.args(args);

    let child = ext_command.spawn()?;
    let number = job_reg.get_next_number();
    let pid = child.id();
    let full_cmd = format!("{command} {}", args.join(" "));
    let job = Job {
        number,
        cmd: full_cmd,
        child,
        status: JobStatus::Running,
    };
    job_reg.register(job);
    writer::write_stdout(&format!("[{number}] {pid}\n"), output_redirect)?;

    Ok(())
}

pub fn execute_command(
    command: &str,
    args: &Vec<String>,
    output_redirect: &mut OutputRedirect,
) -> io::Result<()> {
    let mut ext_command = Command::new(command);
    let ext_command = ext_command.args(args);

    let result = ext_command.output();
    match result {
        Ok(output) => {
            if !output.stdout.is_empty() {
                writer::write_stdout(&String::from_utf8_lossy(&output.stdout), output_redirect)?
            }

            if !output.stderr.is_empty() {
                writer::write_stderr(&String::from_utf8_lossy(&output.stderr), output_redirect)?
            }
        }
        Err(_) => {
            writer::write_stderr(
                &format!("{}: command not found\n", command),
                output_redirect,
            )?;
        }
    }
    Ok(())
}

pub fn execute_completer_script(path: &str, argv: &[&str; 3]) -> String {
    let mut cmd = Command::new(path);
    let result = cmd.args(argv).output();
    match result {
        Ok(output) => String::from_utf8_lossy(&output.stdout).to_string(),
        Err(_) => String::new(),
    }
}

pub fn create_file_if_not_exists(path: &str) -> io::Result<File> {
    let path = Path::new(path);
    if Path::exists(path) {
        let file = File::open(path)?;
        return Ok(file);
    }
    fs::create_dir_all(path.parent().unwrap())?;
    let file = File::create(path)?;
    Ok(file)
}

pub fn get_files_autocomplete(arg: &str, space: &mut bool) -> io::Result<Vec<String>> {
    let path = Path::new(arg);

    let parent_dir = if let Some(stripped) = arg.strip_suffix("/") {
        stripped
    } else if arg.is_empty() {
        ""
    } else {
        path.parent().unwrap().to_str().unwrap()
    };

    let dir = if parent_dir.is_empty() {
        "."
    } else {
        parent_dir
    };
    let command_paths_result = fs::read_dir(dir);
    match command_paths_result {
        Ok(command_paths) => {
            let mut entries: Vec<String> = Vec::new();
            for command_path_result in command_paths {
                let command_path = match command_path_result {
                    Ok(entry) => entry,
                    Err(_) => continue,
                };
                let path = command_path.path();
                let item_name = path.file_name().unwrap().to_str().unwrap();
                let mut final_path = if parent_dir.is_empty() {
                    item_name.to_string()
                } else {
                    format!("{parent_dir}/{item_name}")
                };
                if !final_path.starts_with(arg) {
                    continue;
                }
                if path.is_dir() {
                    *space = false;
                    final_path.push('/');
                }
                entries.push(final_path);
            }
            if entries.len() > 1 {
                *space = false;
            }
            Ok(entries)
        }
        Err(_) => Ok(Vec::new()),
    }
}
