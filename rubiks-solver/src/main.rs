mod cube_state;
mod solver;
mod solver2;
mod backwards_lookup;

use cube_state::{CubeState, Color, Move};

use std::env;


fn main(){
    real();
}

fn real(){
    let args: Vec<String> = env::args().collect();

    // Index 0 is the path/name of the executable
    // println!("Program path: {}", args[0]);

    // User-provided arguments start at index 1
    if args.len() > 1 {
        let colors: Vec<Color> = args[1].chars().map(|c| match c {
            'W' => Color::White,
            'G' => Color::Green,
            'R' => Color::Red,
            'B' => Color::Blue,
            'O' => Color::Orange,
            'Y' => Color::Yellow,
            _ => Color::White
        }).collect();
        let cube = CubeState::from_sides(&colors);
        let mut a = solver2::Solver::new(cube);

        for _i in 0..50{
            let res = a.get_next_move();
            // println!("{}: Making move {:#?} {:#?} {}", i, res.best_move, res.status, res.eval);
            println!("{:#?}", res.best_move);
            if a.cube_state.is_solved() { break; }

            // cube = a.cube_state;
        }
    } else {
        println!("Invalid!")
    }
}   

fn test() {
    let cube = CubeState::new()
        .apply_move(Move::F);
        // .make_move(Move::R)
        // .make_move(Move::U)
        // .make_move(Move::RP)
        // .make_move(Move::UP)
        // .make_move(Move::FP);
    // let cube = CubeState::new();
    println!("Hello, world!");
    println!("{}\n", cube.disp_face(Color::White));
    println!("{}\n", cube.disp_face(Color::Green));
    println!("{}\n", cube.disp_face(Color::Red));
    println!("{}\n", cube.disp_face(Color::Blue));
    println!("{}\n", cube.disp_face(Color::Orange));
    println!("{}\n", cube.disp_face(Color::Yellow));

    println!("{}", cube.diff(CubeState::SOLVED));
    // let temp: Vec<Color> = "WWWWWWWWWGGGGGGGGGRRRRRRRRRBBBBBBBBBOOOOOOOOOYYYYYYYYY".chars().map(|c| match c {
    //     'W' => Color::White,
    //     'G' => Color::Green,
    //     'R' => Color::Red,
    //     'B' => Color::Blue,
    //     'O' => Color::Orange,
    //     'Y' => Color::Yellow,
    //     _ => Color::White
    // }).collect();

    let temp: Vec<Color> = "WWRYWYWWWGGGGGGBGRRBGRRRWRRYBBBBBBRGOOOOOOYOYOYBWYYOWY".chars().map(|c| match c {
        'W' => Color::White,
        'G' => Color::Green,
        'R' => Color::Red,
        'B' => Color::Blue,
        'O' => Color::Orange,
        'Y' => Color::Yellow,
        _ => Color::White
    }).collect();

    let mut cube = CubeState::from_sides(&temp);

    // let mut cube = CubeState::shuffled();
    println!("{}\n", cube.disp_face(Color::White));
    println!("{}\n", cube.disp_face(Color::Green));
    println!("{}\n", cube.disp_face(Color::Red));
    println!("{}\n", cube.disp_face(Color::Blue));
    println!("{}\n", cube.disp_face(Color::Orange));
    println!("{}\n", cube.disp_face(Color::Yellow));

    // for i in 0..50{
    //     match solver::run_search(cube){
    //         Some(m) => { 
    //             println!("{}: Making move {:#?}", i, m);
    //             cube = cube.apply_move(m);
    //             println!("{}\n", cube.disp_face(Color::White));
    //             println!("{}\n", cube.disp_face(Color::Green));
    //             println!("{}\n", cube.disp_face(Color::Red));
    //             println!("{}\n", cube.disp_face(Color::Blue));
    //             println!("{}\n", cube.disp_face(Color::Orange));
    //             println!("{}\n", cube.disp_face(Color::Yellow));
    //             if cube.is_solved(){
    //                 println!("SOLVED!");
    //                 break;
    //             }
    //         },
    //         None => {
    //             println!("failed");
    //             break
    //         }
    //     }
    // }

    cube = CubeState::shuffled();
    let mut a = solver2::Solver::new(cube);

    for i in 0..50{
        let res = a.get_next_move();
        println!("{}: Making move {:#?} {:#?} {}", i, res.best_move, res.status, res.eval);

        cube = a.cube_state;
    }

    println!("{}\n", cube.disp_face(Color::White));
    println!("{}\n", cube.disp_face(Color::Green));
    println!("{}\n", cube.disp_face(Color::Red));
    println!("{}\n", cube.disp_face(Color::Blue));
    println!("{}\n", cube.disp_face(Color::Orange));
    println!("{}\n", cube.disp_face(Color::Yellow));
}


    