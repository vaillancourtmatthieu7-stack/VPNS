use std::collections::VecDeque;

const WINDOW: usize = 1024;

pub struct ReplayWindow {
    highest: u64,
    seen: VecDeque<u64>,
}

impl ReplayWindow {
    pub fn new() -> Self {
        Self {
            highest: 0,
            seen: VecDeque::new(),
        }
    }

    pub fn accept(&mut self, sequence: u64) -> bool {
        if self.seen.contains(&sequence) {
            return false;
        }

        if sequence < self.highest.saturating_sub(WINDOW as u64) {
            return false;
        }

        if sequence > self.highest {
            self.highest = sequence;
        }

        self.seen.push_back(sequence);

        while self.seen.len() > WINDOW {
            self.seen.pop_front();
        }

        true
    }
}
