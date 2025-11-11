use std::collections::VecDeque;
use crate::Process::Process;

struct BankersAlgorithm {
    available: Process,
    max: Vec<Process>,
    allocated: Vec<Process>,
    need: Vec<Process>,
    safePath: VecDeque<Process>
}

impl BankersAlgorithm {
    //
    pub fn Execute(&mut self) -> String {
        let added_processes:usize = 0;
        while self.safePath.len() != added_processes {
            for process in &self.need {
                if process <= &self.available {
                    self.available
                }
            }
        }

        self.toString()
    }

    fn toString(&self) -> String {
        "".to_string()
    }
}