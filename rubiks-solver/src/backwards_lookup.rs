use std::{collections::HashMap, sync::LazyLock, thread};

use crate::{cube_state::{Color, CubeState, Move}};

pub static BACKWARDS_CUBE_LOOKUP: LazyLock<HashMap<CubeState, u8>> = LazyLock::new(|| {
    let ct = CubeState::SOLVED;
    let mut res = HashMap::with_capacity(6000000);
    res.entry(CubeState::SOLVED).or_insert(0);

    let num_threads = thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);
    let chunk_size = Move::MOVES.len().div_ceil(num_threads);

    for i in 1..=5{
        let searchers: Vec<SearchMove> = thread::scope(|s| {
            let handles = Move::MOVES.chunks(chunk_size).map(|moves| {
                s.spawn(move || {
                    moves.iter().map(|&m| {
                        let mut s = SearchMove::new(m, i, &Move::MOVES);
                        s.search(ct.apply_move(m), 1, m);
                        s
                    }).collect::<Vec<_>>()
                })
            });

            handles.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });

        for s in searchers{
            for (state, dep) in s.states{
                res.entry(state).or_insert(dep);
            }
        }
    }

    res
});
struct SearchMove{
    eval: i32,
    start_move: Move,
    target_depth: u32,
    moves_searched: u32,
    allowed_moves: Vec<Move>,
    found_goal: bool,
    states: Vec<(CubeState, u8)>,
}

impl SearchMove{
    pub fn new(m: Move, target_depth: u32, allowed_moves: &[Move]) -> Self{
        Self { 
            start_move: m,
            eval: 0, 
            target_depth: target_depth, 
            moves_searched: 0, 
            allowed_moves: allowed_moves.to_vec(),
            found_goal: false,
            states: Vec::new()
        }
    }
    pub fn search(&mut self, state: CubeState, depth_searched: u32, prev_move: Move){
        if depth_searched == self.target_depth { 
            self.states.push((state, depth_searched as u8));
            return; 
        }

        for i in 0..self.allowed_moves.len() {
            let m = self.allowed_moves[i];
            if m.face() == prev_move.face() { continue; }
            if m.face() == prev_move.opposite() && m.face() as u8 > prev_move.opposite() as u8 { continue; }

            self.search(state.apply_move(m), depth_searched + 1, m);
        }
    }
}