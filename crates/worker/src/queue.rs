use crate::JsonAnswer;

const QUEUE_MAX_LENGTH: usize = 2500; // arbitrary value but we want it to be able to remember everything back from 1hr

pub struct History {
    values: [Option<JsonAnswer>; QUEUE_MAX_LENGTH],
    index: usize,
}

impl History {
    pub fn new() -> Self {
        History {
            // `[None; N]` needs Copy, which Option<JsonAnswer> isn't
            // `const { None }` creates a new None for each slot instead of copying one
            values: [const { None }; QUEUE_MAX_LENGTH],
            index: 0,
        }
    }

    pub fn push(&mut self, element: JsonAnswer) {
        self.index %= QUEUE_MAX_LENGTH;

        self.values[self.index] = Some(element);

        self.index += 1;
    }

    pub fn clear(&mut self) {
        *self = History::new();
    }

    pub fn get_all(&self) -> Vec<&JsonAnswer> {
        let mut res: Vec<&JsonAnswer> = Vec::new();

        for element in &self.values {
            match element {
                Some(json) => res.push(json),
                None => break, // meaning that element was the last value of the array so we can break safely
            }
        }

        res
    }
}
