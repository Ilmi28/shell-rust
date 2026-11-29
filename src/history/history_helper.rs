use std::{
    env,
    fs::{self, File},
    io::{self, Read, Write},
};

use crate::{
    consts::ENV_HISTFILE,
    history::{HistoryRecord, HistoryRegistry, history_helper},
};

pub fn load_history(path: &str, his_reg: &mut HistoryRegistry) -> io::Result<()> {
    if let Ok(content) = fs::read_to_string(path) {
        for line in content.lines() {
            his_reg.add(line)
        }
    }
    Ok(())
}

pub fn save_history(path: &str, his_reg: &HistoryRegistry, append: bool) -> io::Result<()> {
    let history = his_reg.get_all();

    if !append {
        let mut file = File::create(path)?;
        for rec in history {
            writeln!(&mut file, "{}", rec.command)?;
        }
        return Ok(());
    }

    if let Ok(mut file) = File::options()
        .read(true)
        .append(true)
        .create(true)
        .open(path)
    {
        let mut content = String::new();
        file.read_to_string(&mut content).unwrap();
        let lines: Vec<&str> = content.lines().collect();
        let file_cursor = if append {
            history_helper::find_file_cursor(&history, &lines)
        } else {
            0
        };

        for (i, rec) in history.iter().enumerate() {
            let matches_existing = lines.get(file_cursor + i) == Some(&rec.command.as_str());
            if !matches_existing {
                writeln!(&mut file, "{}", rec.command)?;
            }
        }
    }
    Ok(())
}

pub fn load_history_env(his_reg: &mut HistoryRegistry) -> io::Result<()> {
    if let Ok(his_env) = env::var(ENV_HISTFILE) {
        load_history(&his_env, his_reg)?;
    }
    Ok(())
}

pub fn save_history_env(his_reg: &HistoryRegistry) -> io::Result<()> {
    if let Ok(his_env) = env::var(ENV_HISTFILE) {
        save_history(&his_env, his_reg, true)?;
    }
    Ok(())
}

pub fn find_file_cursor(history: &[HistoryRecord], lines: &[&str]) -> usize {
    if lines.is_empty() || history.is_empty() {
        return lines.len();
    }
    let first_rec = history.first().unwrap();
    for (index, line) in lines.iter().enumerate() {
        if *line == first_rec.command {
            return index;
        }
    }
    lines.len() - 1
}
