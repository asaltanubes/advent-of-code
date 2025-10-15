use std::{collections::HashSet, fs::read_to_string, ops::Add};
fn main() {
    // println!("Hello, world!");
    println!("{}", solution_1(read_to_string("input.txt").unwrap()));
}

fn solution_1(input: String) -> i64{
    let grid: Vec<_> = input.split("\n")
                            .enumerate()
                            .map(|(j, x)| x.chars().enumerate().map(move |(i, c)| (i, j, c)))
                            .flatten()
                            .collect();
    let guard = grid.iter() 
                .filter_map(|(i, j, c)| if let Ok(direction) = Directions::try_from(*c) {Some(Guard{position: Vector2D(*i as i32, *j as i32), direction})} else{None})
                .next().expect("guard?");
    
    let obstacles: Vec<Vector2D> = grid.iter()
                                    .filter_map(|(i, j, c)| if *c == '#' { Some(Vector2D(*i as i32, *j as i32))} else {None})
                                    .collect();
    let borders = (grid.iter().map(|(i, _, _)| *i as i32).max().unwrap(), grid.iter().map(|(_, j, _)| *j as i32).max().unwrap());

    let mut state = State{guard, obstacles, borders};
    
    let mut positions = HashSet::new();
    positions.insert(state.guard.position);
    loop {
        if let Some(ns) = state.update(){
            state = ns;
            positions.insert(state.guard.position);
        }
        else {
            return positions.len() as i64;
        }
    }
}

struct State{
    guard: Guard,
    obstacles: Vec<Vector2D>,
    borders: (i32, i32),
}

impl State{
    fn update(mut self) -> Option<Self> {
        let mut guard = self.guard;
        
        let mut next_position = guard.position + guard.direction.into(); 
        while self.obstacles.contains(&next_position){
            guard.direction.rotate();
            next_position = guard.position + guard.direction.into();
        }

        if guard.position.0 == 0 && guard.direction == Directions::LEFT{
            return None
        }
        if guard.position.1 == 0 && guard.direction == Directions::UP{
            return None
        }
        if guard.position.0 == self.borders.0 && guard.direction == Directions::RIGHT{
            return None
        }
        if guard.position.1 == self.borders.1 && guard.direction == Directions::DOWN{
            return None
        }

        guard.position = next_position;

        self.guard = guard;

        Some(self)

    }
}

#[derive(Debug, Copy, Clone)]
struct Guard{
    position: Vector2D,
    direction: Directions
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Directions{
    UP,
    DOWN,
    LEFT,
    RIGHT
}

impl Directions{
    fn rotate(&mut self){
        use Directions::*;
        *self = match self{
            UP => RIGHT,
            RIGHT => DOWN,
            DOWN => LEFT,
            LEFT => UP
        }
    }
}

impl TryFrom<char> for Directions{
    type Error = ();
    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '^' => Ok(Directions::UP),
            '<' => Ok(Directions::LEFT),
            '>' => Ok(Directions::RIGHT),
            'v' => Ok(Directions::DOWN),
            _ => Err(())
        }
    }
}

impl From<Directions> for Vector2D{
    fn from(value: Directions) -> Self {
        use Directions::*;
        match value{
            UP => Vector2D(0, -1),
            DOWN => Vector2D(0, 1),
            LEFT => Vector2D(-1, 0),
            RIGHT => Vector2D(1, 0)
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
struct Vector2D(i32, i32);

impl Add for Vector2D{
    type Output = Vector2D;
    fn add(self, other: Vector2D) -> Self::Output{
        Self(self.0 + other.0, self.1+other.1)
    }
}

