//! A* visualization: build a maze, solve it, print the route as ASCII.

use nova3d_demo::{astar, grid_to_ascii, Grid};

fn main() {
    let mut g = Grid::new(24, 12);
    // A few walls / obstacles.
    for y in 0..12 {
        g.set_blocked(5, y, true);
        g.set_blocked(6, y, true);
    }
    for y in 4..12 {
        g.set_blocked(12, y, true);
    }
    for y in 0..8 {
        g.set_blocked(18, y, true);
    }
    // Doorways.
    g.set_blocked(5, 2, false);
    g.set_blocked(6, 2, false);
    g.set_blocked(12, 9, false);
    g.set_blocked(18, 9, false);

    let start = (0, 0);
    let goal = (23, 11);
    match astar(&g, start, goal) {
        Some(path) => {
            println!("A* found a path of {} cells:", path.len());
            println!("{}", grid_to_ascii(&g, &path));
        }
        None => println!("No path found."),
    }
}
