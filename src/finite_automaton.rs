use std::collections::{HashMap, HashSet};

#[derive(Hash, Eq, PartialEq, Debug, Clone, Copy)]
pub enum State {
    Start,
    Char(char),
    PitFall
}


pub struct Automaton {
    state: State,
    transitions: HashMap<(State, char), State>,
    final_states: HashSet<State>
}


impl Automaton {
    pub fn consume(&mut self, c: char) -> &mut Self {
        if self.state == State::PitFall {
            return self;
        }
        let next_state = self.transitions.get(&(self.state, c));
        if let Some(next_state) = next_state {
            self.state = *next_state;
        } else {
            self.state = State::PitFall;
        }
        self
    }

    pub fn is_pitfall(&self) -> bool {
        self.state == State::PitFall
    }

    pub fn is_valid(&self) -> bool {
        self.final_states.contains(&self.state)
    }

    pub fn consume_all(&mut self, word: &mut dyn Iterator<Item = char>) -> &mut Self {
        for c in word {
            self.consume(c);
            if self.is_pitfall() {
                break;
            }
        }
        self
    }

    pub fn new() -> Self {
        Automaton { state: State::Start, transitions: HashMap::new(), final_states: HashSet::new() }
    }

    pub fn add_transition(&mut self, from: State, with: char, to: State) -> &mut Self {
        self.transitions.insert((from, with), to);
        self
    }

    pub fn mark_final(&mut self, state: State) -> &mut Self {
        self.final_states.insert(state);
        self
    }

    pub fn add_transition_and_mark_final(&mut self, from: State, with: char, to: State) -> &mut Self {
        self.add_transition(from, with, to);
        self.mark_final(to);
        self
    }
}
