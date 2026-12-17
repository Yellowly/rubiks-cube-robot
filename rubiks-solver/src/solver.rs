use std::thread;

use crate::cube_state::{CubeState, Color, Move};



pub fn run_search(cube_state: CubeState) -> Option<Move>{
    let mut prev_eval = 0;
    let mut curr_cube = cube_state;

    for i in 6..8{
        let searchers = thread::scope(|s| {
            let handles = Move::MOVES.map(|m| {
                s.spawn(move || {
                    let mut s = SearchState::new(i, &Move::MOVES);
                    s.search(curr_cube.apply_move(m), 1, m);
                    (m, s)
                })
            });

            handles.map(|h| h.join().unwrap())
        });
        
        let mut best = &searchers[0];
        for searcher in &searchers{
            if searcher.1.eval > best.1.eval {best = searcher};
        }

        if best.1.eval <= prev_eval { continue; }
        prev_eval = best.1.eval;

        curr_cube = curr_cube.apply_move(best.0);

        return Some(best.0)
    }
    None
}

struct SearchState{
    eval: i32,
    target_depth: u32,
    moves_searched: u32,
    moves: Vec<Move>,
    stop_search: bool
}

impl SearchState{
    pub fn new(target_depth: u32, moves: &[Move]) -> Self{
        Self { eval: 0, 
            target_depth: target_depth, 
            moves_searched: 0, 
            moves: moves.to_vec(),
            stop_search: false
        }
    }

    #[inline]
    const fn evaluate(state: CubeState, move_count: i32) -> i32{
        state.diff(CubeState::SOLVED) as i32 * 1000 - move_count
    }

    pub fn search(&mut self, state: CubeState, depth_searched: u32, prev_move: Move){
        self.eval = Self::evaluate(state, depth_searched as i32).max(self.eval);
        self.moves_searched += 1;

        if depth_searched == self.target_depth || self.stop_search { return; }

        for i in 0..self.moves.len() {
            let m = self.moves[i];
            if m.face() == prev_move.face() { continue; }
            if m.face() == prev_move.opposite() && m.face() as u8 > prev_move.opposite() as u8 { continue; }

            self.search(state.apply_move(m), depth_searched + 1, m);
        }
    }
}