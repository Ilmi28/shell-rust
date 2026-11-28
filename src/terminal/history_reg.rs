

#[derive(Default)]
pub struct HistoryRegistry {
    key: usize,
    history: Vec<HistoryRecord>
}

#[derive(Clone)]
pub struct HistoryRecord {
    pub command: String,
    pub number: u32
}

impl HistoryRegistry {
    pub fn add(&mut self, record: &str) {
        let next = self.get_next_num();
        let record = HistoryRecord {
            command: record.to_string(),
            number: next
        };
        self.history.push(record)
    }

    pub fn get_all(&self) -> Vec<HistoryRecord> {
        self.history.clone()
    }

    pub fn up(&mut self) -> Option<String> {
        let n = self.history.len();
        if n > 0 && self.key < n - 1 {
            self.key += 1;
        }
        if let Some(cmd) = self.history.get(n - self.key) {
            return Some(cmd.command.clone());
        }
        None
    }

    pub fn down(&mut self) -> Option<String> {
        let n = self.history.len();
        if self.key > 0 {
            self.key -= 1;
        }
        if let Some(cmd) = self.history.get(n - self.key) {
            return Some(cmd.command.clone());
        }
        None
    }

    fn get_next_num(&self) -> u32 {
        if let Some(max) = self.history.iter().map(|x| x.number).max() {
            max + 1
        } else {
            1
        }
    }
}