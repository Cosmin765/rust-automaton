# Rust Automaton

A simple **deterministic finite automaton (DFA)** implementation in Rust. It supports adding transitions, marking final states, consuming input strings or iterators, and checking acceptance.

---

## Features

- Define states using a custom `State` enum.
- Add transitions between states.
- Mark states as final (accepting) states.
- Consume input character by character or via iterators.
- Detect "pitfall" states when an invalid transition occurs.
- Check if the automaton is currently in a valid (final) state.

---

## Usage

### 1. Create an Automaton

```rust
use finite_automaton::{Automaton, State};

let mut automaton = Automaton::new();
```

### 2. Add transitions

```rust
automaton
    .add_transition(State::Start, 'a', State::Char('a'))
    .add_transition(State::Char('a'), 'b', State::Char('b'));
```

### 3. Mark final states

```rust
automaton.mark_final(State::Char('b'));
```

### 4. Consume input

#### Single character

```rust
automaton.consume('a');
```

#### Multiple characters

```rust
let mut word = "ab".chars();
automaton.consume_all(&mut word);
```

### 5. Check state

```rust
if automaton.is_pitfall() {
    println!("Invalid input!");
}

if automaton.is_valid() {
    println!("Input accepted!");
}
```

---

## Example: Recognizing `"aabb"`

```rust
use finite_automaton::{Automaton, State};

let mut a = Automaton::new();

a.add_transition(State::Start, 'a', State::Char('a'))
 .add_transition(State::Char('a'), 'a', State::Char('a'))
 .add_transition(State::Char('a'), 'b', State::Char('b'))
 .add_transition(State::Char('b'), 'b', State::Char('b'))
 .mark_final(State::Char('b'));

let mut input = "aabb".chars();
a.consume_all(&mut input);

assert!(a.is_valid());
```

---

## API

### `Automaton`

- `new() -> Self` – Create a new automaton in the start state.  
- `add_transition(from: State, with: char, to: State) -> &mut Self` – Add a transition.  
- `mark_final(state: State) -> &mut Self` – Mark a state as final.  
- `consume(c: char) -> &mut Self` – Move to the next state based on the character.  
- `consume_all(word: &mut dyn Iterator<Item = char>) -> &mut Self` – Consume multiple characters.  
- `is_pitfall() -> bool` – Returns true if the automaton reached an invalid state.  
- `is_valid() -> bool` – Returns true if the automaton is in a final state.  

---

### `State`

```rust
#[derive(Hash, Eq, PartialEq, Debug, Clone, Copy)]
pub enum State {
    Start,
    Char(char),
    PitFall
}
```

- `Start` – Initial state.  
- `Char(c)` – Intermediate state for character `c`.  
- `PitFall` – Invalid state reached on a bad transition.  
