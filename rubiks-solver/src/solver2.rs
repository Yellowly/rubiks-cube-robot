use std::thread;

use crate::{backwards_lookup::BACKWARDS_CUBE_LOOKUP, cube_state::{Color, CubeState, Move}, solver2::SolverStage::{Domino, Sandwich}};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SolveStatus{
    Solved,
    Unsolved, 
    Failed
}

pub struct SearchResult{
    pub status: SolveStatus,
    pub best_move: Move,
    pub eval: i32
}

impl SearchResult{
    fn new(status: SolveStatus, best_move: Move, eval: i32) -> Self{
        Self { status, best_move, eval }
    }

    fn failed() -> Self{
        Self { status: SolveStatus::Failed, best_move: Move::R, eval: i32::MIN }
    }
}

fn evaluate_domino(state: CubeState, move_count: u32, max_depth: u32, prune: &mut bool, is_domino: &mut bool) -> i32{
    let mut domino_edge_count = 0;
    let mut domino_corner_count = 0;
    // let mut equator_key = 0;

    // iterate edges
    for i in 0..12{
        let edge: u64 = state.edges >> (i * 5);
        let edge_belongs_in_middle = 4 <= (edge & 0xf) && (edge & 0xf) <= 7;
        let is_middle = 4 <= i && i <= 7;
        let is_oriented = (edge & 0x10) == 0;

        if is_oriented && edge_belongs_in_middle == is_middle { domino_edge_count += 1; }
        // if edge_belongs_in_middle { equator_key |= 1 << i; }
    }

    for i in 0..8 {
        let corner: u64 = state.corners >> (i * 5);
        if corner & 0b11000 == 0 { domino_corner_count += 1; }
    }

    let heuristic = (12 - domino_edge_count + 3) / 4;

    *prune = heuristic > max_depth - move_count;
    *is_domino = domino_edge_count == 12 && domino_corner_count == 8;
    (domino_edge_count + domino_corner_count) as i32 * 100 - move_count as i32
}

pub struct Solver{
    pub cube_state: CubeState,
    prev_eval: i32,
}

impl Solver{
    pub fn new(state: CubeState) -> Self{
        Self { cube_state: state, prev_eval: i32::MIN}
    }

    pub fn get_next_move(&mut self) -> SearchResult{
        let mut is_domino = false;
        evaluate_domino(self.cube_state, 0, 0, &mut false, &mut is_domino);

        let allowed_moves = if is_domino {
            [Move::D, Move::DP, Move::D2, Move::U, Move::UP, Move::U2, Move::L2, Move::R2, Move::F2, Move::B2].to_vec()
        } else {
            Move::MOVES.to_vec()
        };

        if is_domino{
            let mut best_move = Move::R;
            let mut shortest = u8::MAX;
            for &m in allowed_moves.iter(){
                let next = self.cube_state.apply_move(m);

                if let Some(v) = BACKWARDS_CUBE_LOOKUP.get(&next){
                    if *v < shortest{
                        shortest = *v;
                        best_move = m;
                    }
                }
            }

            if shortest != u8::MAX{
                self.cube_state = self.cube_state.apply_move(best_move);
                return SearchResult::new(SolveStatus::Solved, best_move, shortest as i32);
            }
        }

        let depth = if is_domino { 7 } else { 7 };

        let num_threads = thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(8);
        let chunk_size = Move::MOVES.len().div_ceil(num_threads);

        for i in 1..=depth{
            let ct = self.cube_state;
            let searchers: Vec<SearchMove> = thread::scope(|s| {
                let handles = allowed_moves.chunks(chunk_size).map(|moves| {
                    let temp = allowed_moves.clone();
                    s.spawn(move || {
                        moves.iter().map(|&m|{
                            let mut s = SearchMove::new(m, i, &temp, is_domino);
                            s.search(ct.apply_move(m), 1, m);
                            s
                        }).collect::<Vec<_>>()
                    })
                });

                handles.into_iter().flat_map(|h| h.join().unwrap()).collect()
            });

            let best = searchers.iter().max_by(|s1, s2| s1.eval.cmp(&s2.eval));
            match best{
                Some(s) => {
                    if i == depth && s.eval < self.prev_eval { return SearchResult::failed() };
                    self.prev_eval = s.eval;
                    if s.found_goal {
                        self.cube_state = self.cube_state.apply_move(s.start_move);
                        return SearchResult::new(if self.cube_state.is_solved() { SolveStatus::Solved } else {SolveStatus::Unsolved}, s.start_move, s.eval);
                    }

                    if i == depth{
                        self.cube_state = self.cube_state.apply_move(s.start_move);
                        return SearchResult::new(if self.cube_state.is_solved() { SolveStatus::Solved } else {SolveStatus::Unsolved}, s.start_move, s.eval);
                    }
                },
                None => { return SearchResult::failed(); }
            }
        }
        SearchResult::failed()
    }

}

enum SolverStage{
    Domino,
    Sandwich
}

struct SearchMove{
    eval: i32,
    start_move: Move,
    target_depth: u32,
    moves_searched: u32,
    allowed_moves: Vec<Move>,
    stop_search: bool,
    found_goal: bool,
    goal_depth: u32,
    stage: SolverStage
}

impl SearchMove{
    pub fn new(m: Move, target_depth: u32, allowed_moves: &[Move], is_domino: bool) -> Self{
        Self { 
            start_move: m,
            eval: 0, 
            target_depth: target_depth, 
            moves_searched: 0, 
            allowed_moves: allowed_moves.to_vec(),
            stop_search: false,
            stage: if is_domino { Sandwich } else { Domino },
            found_goal: false,
            goal_depth: u32::MAX
        }
    }

    #[inline]
    const fn evaluate(state: CubeState, move_count: i32) -> i32{
        10000 + state.diff(CubeState::SOLVED) as i32 * 1000 - move_count
    }

    pub fn search(&mut self, state: CubeState, depth_searched: u32, prev_move: Move){
        if self.found_goal && depth_searched >= self.goal_depth { return; }

        let mut prune = false;

        match self.stage{
            Domino => {
                let mut is_domino = false;
                let eval = evaluate_domino(state, depth_searched, self.target_depth, &mut prune, &mut is_domino);
                self.eval = self.eval.max(eval);

                if is_domino {
                    self.goal_depth = depth_searched;
                    self.found_goal = true;
                    return;
                }
            },
            Sandwich => {
                if let Some(v) = BACKWARDS_CUBE_LOOKUP.get(&state){
                    self.found_goal = true;
                    self.goal_depth = depth_searched + *v as u32;
                    self.eval = i32::MAX - depth_searched as i32;
                }
                self.eval = Self::evaluate(state, depth_searched as i32).max(self.eval);
            },
        }

        self.moves_searched += 1;

        if depth_searched == self.target_depth || self.stop_search || prune { return; }

        for i in 0..self.allowed_moves.len() {
            let m = self.allowed_moves[i];
            if m.face() == prev_move.face() { continue; }
            if m.face() == prev_move.opposite() && m.face() as u8 > prev_move.opposite() as u8 { continue; }

            self.search(state.apply_move(m), depth_searched + 1, m);
        }
    }
}