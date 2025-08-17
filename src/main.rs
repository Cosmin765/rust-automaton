mod finite_automaton;

use finite_automaton::{Automaton, State};


fn main() {
    let mut automaton = Automaton::new();

    let word = "aabb";

    automaton
        .add_transition(State::Start, 'a', State::Start)
        .add_transition(State::Start, 'b', State::Char('1'))
        .add_transition_and_mark_final(State::Char('1'), 'b', State::Char('1'))
        .add_transition(State::Char('1'), 'a', State::PitFall);

    automaton.consume_all(&mut word.chars());

    println!("{}", automaton.is_valid());
}
