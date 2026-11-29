use std::{env, fs};

use crate::{consts::ENV_HISTFILE, terminal::history_reg::{HistoryRecord, HistoryRegistry}};

pub fn load_history(path: &str, his_reg: &mut HistoryRegistry) {
    if let Ok(content) = fs::read_to_string(path) {
        for line in content.lines() {
            his_reg.add(line)
        }
    }
}

pub fn load_history_env(his_reg: &mut HistoryRegistry) {
    if let Ok(his_env) = env::var(ENV_HISTFILE) {
        load_history(&his_env, his_reg);
    }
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