use crate::cube_state::OrientOptions::{FrontBack, LeftRight, TopBottom};
use rand;

#[derive(Clone, Copy, PartialEq)]
pub enum Color{
    White,
    Green,
    Red,
    Blue,
    Orange,
    Yellow
}
impl Color {
    pub const COLORS: [Color; 6] = [Color::White, Color::Green, Color::Red, Color::Blue, Color::Orange, Color::Yellow];

    pub const fn colored_hashtag(self) -> &'static str {
        match self {
            Self::White  => "\x1b[97m#\x1b[0m",
            Self::Green  => "\x1b[32m#\x1b[0m",
            Self::Red    => "\x1b[31m#\x1b[0m",
            Self::Blue   => "\x1b[34m#\x1b[0m",
            Self::Orange => "\x1b[38;5;208m#\x1b[0m",
            Self::Yellow => "\x1b[33m#\x1b[0m",
        }
    }

    const fn face_orientation(self) -> OrientOptions{
        match self {
            Self::White => OrientOptions::TopBottom,
            Self::Green  => OrientOptions::FrontBack,
            Self::Red    => OrientOptions::LeftRight,
            Self::Blue   => OrientOptions::FrontBack,
            Self::Orange => OrientOptions::LeftRight,
            Self::Yellow => OrientOptions::TopBottom,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct CubeState{
    pub (crate) edges: u64,
    pub (crate) corners: u64
}

impl CubeState {
    pub const SOLVED: Self = CubeState {
        // (flipped[1], edge_idx[4]) * 12
        edges: 0b01011_01010_01001_01000_00111_00110_00101_00100_00011_00010_00001_00000,
        // (white/yellow direction[2], corner_idx[3]) * 8 
        // directions: 0 = white-yellow face, 1 = green-blue face, 2 = red-orange face
        corners: 0b00111_00110_00101_00100_00011_00010_00001_00000
    };

    const EDGE_COLORS: [[Color; 2]; 12] = [
        [Color::White, Color::Green],
        [Color::White, Color::Red],
        [Color::White, Color::Blue],
        [Color::White, Color::Orange],
        [Color::Green, Color::Red],
        [Color::Blue, Color::Red],
        [Color::Blue, Color::Orange],
        [Color::Green, Color::Orange],
        [Color::Yellow, Color::Green],
        [Color::Yellow, Color::Red],
        [Color::Yellow, Color::Blue],
        [Color::Yellow, Color::Orange],
    ];

    const CORNER_COLORS: [[Color; 3]; 8] = [
        [Color::White, Color::Green, Color::Red],
        [Color::White, Color::Blue, Color::Red],
        [Color::White, Color::Blue, Color::Orange],
        [Color::White, Color::Green, Color::Orange],
        [Color::Yellow, Color::Green, Color::Red],
        [Color::Yellow, Color::Blue, Color::Red],
        [Color::Yellow, Color::Blue, Color::Orange],
        [Color::Yellow, Color::Green, Color::Orange],
    ];

    const FACE_EDGE_INDICIES: [u64; 6 * 4] = [
        2, 1, 0, 3,
        0, 4, 8, 7,
        1, 5, 9, 4,
        2, 6, 10, 5,
        3, 7, 11, 6,
        8, 9, 10, 11
    ];

    const FACE_FIRST_EDGE_COLOR: [usize; 6 * 4] = [
        0, 0, 0, 0,
        1, 0, 1, 0,
        1, 1, 1, 1,
        1, 0, 1, 0,
        1, 1, 1, 1,
        0, 0, 0, 0,
    ];

    const FACE_CORNER_INDICIES: [u64; 6 * 4] = [
        2, 1, 0, 3,
        3, 0, 4, 7,
        0, 1, 5, 4,
        1, 2, 6, 5,
        2, 3, 7, 6,
        7, 4, 5, 6
    ];

    // 3 orientations * 3 faces * 2 corners per face (swap orientation)
    const ORIENT_FACE_COLOR_MAP: [usize; 3 * 3 * 2] = [
        0, 0, 1, 2, 2, 1, 
        2, 1, 0, 0, 1, 2,
        1, 2, 2, 1, 0, 0
    ];

    pub fn new() -> Self {
        CubeState::SOLVED
    }

    pub fn shuffled() -> Self{
        let mut res = Self::SOLVED;
        for _ in 0..30{
            res = res.apply_move(unsafe { rand::random_range(0..(3 * 6)).try_into().unwrap_unchecked() } );
        }
        res
    }

    #[inline]
    pub fn is_solved(&self) -> bool {
        self == &Self::SOLVED
    }

    pub fn get_face(&self, face: Color) -> [Color; 9] {
        let mut res = [face; 9];
        for i in 0..4{
            let edge_idx = Self::FACE_EDGE_INDICIES[face as usize * 4 + i];
            let edge_data = (self.edges >> (edge_idx * 5)) & 0b11111;
            
            let res_edge_idx = [1, 5, 7, 3][i];
            res[res_edge_idx] = Self::EDGE_COLORS[(edge_data & 0xf) as usize][(Self::FACE_FIRST_EDGE_COLOR[face as usize * 4 + i] + ((edge_data & 0x10) >> 4) as usize) % 2];

            let corner_idx = Self::FACE_CORNER_INDICIES[face as usize * 4 + i];
            let corner_data = (self.corners >> (corner_idx * 5)) & 0b11111;
            let corner_id = corner_data & 0x7;
            let corner_orient = (corner_data & 0b11000) >> 3;
            
            let res_corner_idx = [0, 2, 8, 6][i];
            let orient_idx = (corner_orient * 6 + (face.face_orientation() as u64 * 2) + (corner_idx.abs_diff(corner_id) + (corner_idx / 4).abs_diff(corner_id / 4)) % 2) as usize;
            res[res_corner_idx] = Self::CORNER_COLORS[corner_id as usize][Self::ORIENT_FACE_COLOR_MAP[orient_idx]];

            // if face == Color::White && i==2{
            //     println!("{} {} {}", corner_orient, orient_idx, corner_idx);
            // }
        }
        res
    }

    pub fn disp_face(&self, face: Color) -> String {
        self.get_face(face)
            .iter()
            .enumerate()
            .map(|(i, c)| format!("{}{}", c.colored_hashtag(), if i == 2 || i == 5 {"\n"} else {""}))
            .collect()
    }

    pub fn apply_move(&self, m: Move) -> CubeState {
        let move_data = m.move_data();
        let mut new_edges: u64 = 0;
        let mut new_corners: u64 = 0;

        for i in 0..4 {
            new_edges |= self.edges.rotate_left(move_data.edge_shifts[i]) & move_data.edge_masks[i];
            new_corners |= self.corners.rotate_left(move_data.corner_shifts[i]) & move_data.corner_masks[i];
        }

        const FLIP_MASK: u64 = FIVE_GAP << 4;
        new_edges ^= FLIP_MASK * move_data.flip_edge as u64 & FULL_EDGE_END_MASKS[m as usize];
        new_edges |= self.edges & !FULL_EDGE_END_MASKS[m as usize];

        new_corners = move_data.corner_orient.transform(new_corners) & FULL_CORNER_END_MASKS[m as usize];
        new_corners |= self.corners & !FULL_CORNER_END_MASKS[m as usize];

        CubeState { edges: new_edges, corners: new_corners }
    }

    /// How many pieces are the same
    #[inline]
    pub const fn diff(&self, other: CubeState) -> u32{
        const FOUR_ONES: u64 = FIVE_GAP * 0xf;
        let edges_same = !(self.edges ^ (other.edges | 0xf000000000000000));
        let a1 = edges_same & FOUR_ONES;
        let b1 = (a1 >> 1) & a1;
        let c1 = (b1 >> 2) & b1;
        let d1 = c1 & ((edges_same & !FOUR_ONES) >> 4);

        let corners_same = !(self.corners ^ (other.corners | 0xffffff0000000000));
        let a2 = corners_same & FOUR_ONES;
        let b2 = (a2 >> 1) & a2;
        let c2 = (b2 >> 2) & b2;
        let d2 = c2 & ((corners_same & !FOUR_ONES) >> 4);

        return d1.count_ones() + d2.count_ones()
    }

    /// Generate a CubeState from side colors (ordered left -> right, top -> bottom)
    /// Expects white to be on top for sides, blue on top for white side, green on top for yellow side
    /// Expects sides to be of length 54
    pub fn from_sides(sides: &[Color]) -> Self{
        let mut sides_vec: Vec<&[Color]> = sides.chunks(9).collect::<Vec<&[Color]>>();
        sides_vec.sort_by(|a, b| (a[4] as u8).cmp(&(b[4] as u8)));

        const EDGE_TO_COLOR_LOC: [((Color, usize), (Color, usize)); 12] = [
            ((Color::White, 7), (Color::Green, 1)),
            ((Color::White, 5), (Color::Red, 1)),
            ((Color::White, 1), (Color::Blue, 1)),
            ((Color::White, 3), (Color::Orange, 1)),
            ((Color::Green, 5), (Color::Red, 3)),
            ((Color::Blue, 3), (Color::Red, 5)),
            ((Color::Blue, 5), (Color::Orange, 3)),
            ((Color::Green, 3), (Color::Orange, 5)),
            ((Color::Yellow, 1), (Color::Green, 7)),
            ((Color::Yellow, 5), (Color::Red, 7)),
            ((Color::Yellow, 7), (Color::Blue, 7)),
            ((Color::Yellow, 3), (Color::Orange, 7)),
        ];

        const COLOR_TO_EDGE_ID: fn(u8) -> u64 = |n| match n {
            0b000_001 => 0,
            0b000_010 => 1,
            0b000_011 => 2,
            0b000_100 => 3,
            0b001_010 => 4,
            0b010_011 => 5,
            0b011_100 => 6,
            0b001_100 => 7,
            0b001_101 => 8,
            0b010_101 => 9,
            0b011_101 => 10,
            0b100_101 => 11,
            _ => unreachable!()
        };

        const CORNER_TO_COLOR_LOC: [((Color, usize), (Color, usize), (Color, usize)); 8] = [
            ((Color::White, 8), (Color::Green, 2), (Color::Red, 0)),
            ((Color::White, 2), (Color::Blue, 0), (Color::Red, 2)),
            ((Color::White, 0), (Color::Blue, 2), (Color::Orange, 0)),
            ((Color::White, 6), (Color::Green, 0), (Color::Orange, 2)),
            ((Color::Yellow, 2), (Color::Green, 8), (Color::Red, 6)),
            ((Color::Yellow, 8), (Color::Blue, 6), (Color::Red, 8)),
            ((Color::Yellow, 6), (Color::Blue, 8), (Color::Orange, 6)),
            ((Color::Yellow, 0), (Color::Green, 6), (Color::Orange, 8))
        ];

        const COLOR_TO_CORNER_ID: fn(u16) -> u64 = |n| match n {
            0b000_001_010 => 0,
            0b000_010_011 => 1,
            0b000_011_100 => 2,
            0b000_001_100 => 3,
            0b001_010_101 => 4,
            0b010_011_101 => 5,
            0b011_100_101 => 6,
            0b001_100_101 => 7,
            _ => 0
        };

        let mut edges = 0;
        for e in (0..12).rev(){
            let (c1_loc, c2_loc) = EDGE_TO_COLOR_LOC[e];
            let (c1, c2) = (sides_vec[c1_loc.0 as usize][c1_loc.1], sides_vec[c2_loc.0 as usize][c2_loc.1]);
            let (c1_v, c2_v) = (c1 as u8, c2 as u8);
            let edge_id = COLOR_TO_EDGE_ID((c1_v.min(c2_v) << 3) | c1_v.max(c2_v));
            edges = (edges << 5) | edge_id | (((c1!=Self::EDGE_COLORS[edge_id as usize][0]) as u64) << 4);
        }

        let mut corners = 0;
        for c in (0..8).rev(){
            let (c1_loc, c2_loc, c3_loc) = CORNER_TO_COLOR_LOC[c];
            let (c1, c2, c3) = (sides_vec[c1_loc.0 as usize][c1_loc.1], sides_vec[c2_loc.0 as usize][c2_loc.1], sides_vec[c3_loc.0 as usize][c3_loc.1]);
            let orient_side = if c1.face_orientation() == OrientOptions::TopBottom { c1_loc.0 } else if c2.face_orientation() == OrientOptions::TopBottom { c2_loc.0 } else { c3_loc.0 };
            let mut v = [c1 as u16, c2 as u16, c3 as u16];
            v.sort();
            corners = (corners << 5) | ((orient_side.face_orientation() as u64) << 3) | COLOR_TO_CORNER_ID((v[0] << 6) | (v[1] << 3) | v[2]);
            // if c==0{
            //     println!("{} {:#?}", orient_side.colored_hashtag(), orient_side.face_orientation() as u64);
            // }
        }
        
        CubeState { edges, corners }
    }
}

// impl PartialEq for CubeState {
//     fn eq(&self, other: &Self) -> bool {
//         self.edges == other.edges && self.corners == other.corners
//     }
// }

pub (crate) const FIVE_GAP: u64 = 0b000010000100001000010000100001000010000100001000010000100001;

// impl Display for CubeState {
//     fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
//         write!(f, "CubeState {{ edges: {:012b}, corners: {:09b} }}", self.edges, self.corners)
//     }
// }

// (start edge, end edge), (start corner, end corner)
const MOVE_MAP: [u8; 8 * 2 * 3 * 6] = [
    1, 5, 5, 9, 9, 4, 4, 1, 0, 1, 1, 5, 5, 4, 4, 0,
    1, 4, 4, 9, 9, 5, 5, 1, 0, 4, 4, 5, 5, 1, 1, 0,
    1, 9, 4, 5, 9, 1, 5, 4, 0, 5, 4, 1, 5, 0, 1, 4,
    3, 7, 6, 3, 7, 11, 11, 6, 2, 3, 3, 7, 6, 2, 7, 6,
    3, 6, 6, 11, 7, 3, 11, 7, 2, 6, 3, 2, 6, 7, 7, 3,
    3, 11, 6, 7, 7, 6, 11, 3, 2, 7, 3, 6, 6, 3, 7, 2,
    0, 3, 1, 0, 2, 1, 3, 2, 0, 3, 1, 0, 2, 1, 3, 2,
    0, 1, 1, 2, 2, 3, 3, 0, 0, 1, 1, 2, 2, 3, 3, 0,
    0, 2, 1, 3, 2, 0, 3, 1, 0, 2, 1, 3, 2, 0, 3, 1,
    8, 9, 9, 10, 10, 11, 11, 8, 4, 5, 5, 6, 6, 7, 7, 4,
    8, 11, 9, 8, 10, 9, 11, 10, 4, 7, 5, 4, 6, 5, 7, 6,
    8, 10, 9, 11, 10, 8, 11, 9, 4, 6, 5, 7, 6, 4, 7, 5,
    0, 4, 4, 8, 7, 0, 8, 7, 0, 4, 3, 0, 4, 7, 7, 3,
    0, 7, 4, 0, 7, 8, 8, 4, 0, 3, 3, 7, 4, 0, 7, 4,
    0, 8, 4, 7, 7, 4, 8, 0, 0, 7, 3, 4, 4, 3, 7, 0,
    2, 5, 5, 10, 6, 2, 10, 6, 1, 5, 2, 1, 5, 6, 6, 2,
    2, 6, 5, 2, 6, 10, 10, 5, 1, 2, 2, 6, 5, 1, 6, 5,
    2, 10, 5, 6, 6, 5, 10, 2, 1, 6, 2, 5, 5, 2, 6, 1
];

// 1 = edge is flipped
const FLIP_EDGE: u32 = 0b011011000000000000;

// 0 = nothing, 1 = apply left/right orientation rule, 2 = top/bottom, 3 = front/back
// left/right turns transform orientations 0 -> 1, 1 -> 0, 2 -> 2
// top/bottom turns transform orientations 0 -> 0, 1 -> 2, 2 -> 1
// front/back turns transform orientations 0 -> 2, 1 -> 1, 2 -> 0
const CORNER_ORIENT: [OrientOptions; 6 * 3] = [
    OrientOptions::LeftRight, OrientOptions::LeftRight, OrientOptions::None,
    OrientOptions::LeftRight, OrientOptions::LeftRight, OrientOptions::None,
    OrientOptions::TopBottom, OrientOptions::TopBottom, OrientOptions::None,
    OrientOptions::TopBottom, OrientOptions::TopBottom, OrientOptions::None,
    OrientOptions::FrontBack, OrientOptions::FrontBack, OrientOptions::None,
    OrientOptions::FrontBack, OrientOptions::FrontBack, OrientOptions::None
];

// set_bits = 0b11111
const fn full_move_masks(select_edges: bool, set_bits: u64, select_start_pos: bool, select_end_pos: bool) -> [u64; 3 * 6]{
    let mut res = [0; 3 * 6];
    let start = if select_edges {0} else {8};
    let mut i = 0;
    while i < 6 * 3{
        let mut j = 0;
        while j < 8 {
            let idx = start + j;
            if j % 2 == 0 && select_start_pos || j % 2 == 1 && select_end_pos{
                res[i] |= set_bits << (MOVE_MAP[idx + i * 16] * 5);
            }
            j += 1
        }
        i += 1;
    }
    res
}

const FULL_EDGE_END_MASKS: [u64; 3 * 6] = full_move_masks(true, 0b11111, false, true);
const FULL_CORNER_END_MASKS: [u64; 3 * 6] = full_move_masks(false, 0b11111, false, true);

const fn move_masks(set_bits: u64) -> [u64; MOVE_MAP.len()]{
    let mut res = [0; MOVE_MAP.len()];

    let mut i = 0;
    while i < MOVE_MAP.len(){
        res[i] = set_bits << (MOVE_MAP[i] * 5);
        i += 1;
    }

    res
}

const MOVE_MASKS: [u64; MOVE_MAP.len()] = move_masks(0b11111);

const MOVE_SHIFTS: [u32; 6 * 3 * 4 * 2] = {
    let mut res = [0; 6 * 3 * 4 * 2];
    let mut i = 0;
    while i < MOVE_MAP.len(){
        let temp = (MOVE_MAP[i + 1] as i32 - MOVE_MAP[i] as i32) * 5;
        res[i / 2] = if temp >= 0 {
            temp as u32
        } else {
            (temp + 64) as u32
        };
        i += 2;
    }

    res
};

#[derive(Copy, Clone)]
pub struct MoveData{
    edge_shifts: [u32; 4],
    edge_masks: [u64; 4],
    corner_shifts: [u32; 4],
    corner_masks: [u64; 4],
    pub flip_edge: bool,
    pub corner_orient: OrientOptions
}
impl MoveData{
    const fn new() -> Self {
        Self {
            edge_shifts: [0; 4],
            edge_masks: [0; 4],
            corner_shifts: [0; 4],
            corner_masks: [0; 4],
            flip_edge: false,
            corner_orient: OrientOptions::None
        }
    }
}

const MOVE_DATA: [MoveData; 6 * 3] = {
    let mut res: [MoveData; 6 * 3] = [MoveData::new(); 6 * 3];
    let mut i = 0;

    while i < 6 * 3{
        let mut edge_shifts = [0; 4];
        let mut edge_masks = [0; 4];
        let mut corner_shifts = [0; 4];
        let mut corner_masks = [0; 4];
        
        let mut j = 0;
        while j < 4{
            edge_shifts[j] = MOVE_SHIFTS[i * 8 + j];
            corner_shifts[j] = MOVE_SHIFTS[i * 8 + j + 4];

            edge_masks[j] = MOVE_MASKS[i * 16 + j * 2 + 1];
            corner_masks[j] = MOVE_MASKS[i * 16 + j * 2 + 9];
            j += 1;
        }

        res[i] = MoveData { edge_shifts, edge_masks, corner_shifts, corner_masks, flip_edge: (FLIP_EDGE >> i) & 0b1 == 1, corner_orient: CORNER_ORIENT[i]};

        i += 1;
    }

    res
};

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Move{
    R,
    RP,
    R2,
    L, 
    LP, 
    L2, 
    U, 
    UP,
    U2,
    D,
    DP,
    D2,
    F,
    FP,
    F2,
    B,
    BP,
    B2
}

impl Move{
    pub const MOVES: [Move; 6 * 3] = [Move::R, Move::RP, Move::R2, Move::L, Move::LP, Move::L2, Move::U, Move::UP, Move::U2, Move::D, Move::DP, Move::D2, Move::F, Move::FP, Move::F2, Move::B, Move::BP, Move::B2];

    #[inline]
    pub const fn move_data(self) -> MoveData{
        return MOVE_DATA[self as usize];
    }

    #[inline]
    pub const fn face(self) -> Color {
        [Color::Red, Color::Orange, Color::White, Color::Yellow, Color::Green, Color::Blue][self as usize / 3]
    }

    #[inline]
    pub const fn opposite(self) -> Color {
        [Color::Orange, Color::Red, Color::Yellow, Color::White, Color::Blue, Color::Green][self as usize / 3]
    }
}

impl From<Move> for u8{
    fn from(value: Move) -> Self {
        value as u8
    }
}

impl From<Move> for usize{
    fn from(value: Move) -> Self {
        value as usize
    }
}

impl TryFrom<u8> for Move {
    type Error = &'static str;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Move::R),
            1 => Ok(Move::RP),
            2 => Ok(Move::R2),
            3 => Ok(Move::L),
            4 => Ok(Move::LP),
            5 => Ok(Move::L2),
            6 => Ok(Move::U),
            7 => Ok(Move::UP),
            8 => Ok(Move::U2),
            9 => Ok(Move::D),
            10 => Ok(Move::DP),
            11 => Ok(Move::D2),
            12 => Ok(Move::F),
            13 => Ok(Move::FP),
            14 => Ok(Move::F2),
            15 => Ok(Move::B),
            16 => Ok(Move::BP),
            17 => Ok(Move::B2),
            _ => Err("Invalid integer value for Move"),
        }
    }
}

impl TryFrom<i32> for Move {
    type Error = &'static str;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        (value as u8).try_into()
    }
}


#[derive(Clone, Copy, PartialEq, Debug)]
enum OrientOptions{
    TopBottom,
    FrontBack,
    LeftRight,
    None,
}
impl OrientOptions{
    #[inline]
    pub const fn transform(self, corners: u64) -> u64{
        const MASK: u64 = FIVE_GAP * 0b11000;
        let mut corner_orientations = corners & MASK;
        corner_orientations = match self{
            TopBottom => (corner_orientations << 1) | (corner_orientations >> 1),
            LeftRight => corner_orientations ^ ((!corner_orientations & MASK) >> 1),
            FrontBack => corner_orientations ^ ((!corner_orientations & MASK) << 1),
            OrientOptions::None => corner_orientations
        };
        (corner_orientations & MASK) | (corners & !MASK)
    }
}