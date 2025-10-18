use std::{io::Write, ops::ControlFlow};

use minifb::{Key, Window, WindowOptions};
use rand::{Rng, rng, rngs::ThreadRng};

struct Grid {
    is_occupied: Vec<bool>, // row-major
    width: usize,
    height: usize,
}

impl Grid {
    fn is_occupied(&self, x: usize, y: usize) -> bool {
        self.is_occupied[x + y * self.width]
    }

    fn toggle(&mut self, x: usize, y: usize) {
        let b = &mut self.is_occupied[x + y * self.width];
        *b = !*b;
    }

    fn energy_diff_if_toggled(&self, x: usize, y: usize) -> i8 {
        let mut occupied_neighbors = 0;
        if x > 0 && self.is_occupied(x - 1, y) {
            occupied_neighbors += 1;
        }
        if x + 1 < self.width && self.is_occupied(x + 1, y) {
            occupied_neighbors += 1;
        }
        if y > 0 && self.is_occupied(x, y - 1) {
            occupied_neighbors += 1;
        }
        if y + 1 < self.height && self.is_occupied(x, y + 1) {
            occupied_neighbors += 1;
        }

        if self.is_occupied(x, y) {
            // toggling this off will increase energy
            occupied_neighbors
        } else {
            // toggling this on will decrease energy
            -occupied_neighbors
        }
    }

    fn print_to_stdout(&self) {
        let mut lock = std::io::stdout().lock();
        write!(lock, "\x1B[2J\x1B[1;1H").ok();
        for y in 0..self.height {
            for x in 0..self.width {
                write!(lock, "{}", if self.is_occupied(x, y) { "X" } else { "-" }).ok();
            }
            writeln!(lock).ok();
        }
    }

    fn random_point(&self, rng: &mut ThreadRng) -> (usize, usize) {
        let x = rng.random_range(0..self.width);
        let y = rng.random_range(0..self.height);
        (x, y)
    }
}

// fn main() {
//     // Create a starting grid
//     let mut grid = Grid {
//         is_occupied: vec![],
//         width: 80,
//         height: 20,
//     };
//     grid.is_occupied = vec![false; grid.width * grid.height];

//     // // ICE_BLOCK
//     // for x in 0..(grid.width / 2) {
//     //     for y in 0..grid.height {
//     //         grid.toggle(x, y);
//     //     }
//     // }

//     // CHECKERBOARD
//     for x in 0..grid.width {
//         for y in 0..grid.height {
//             if (x + y) % 2 == 0 {
//                 grid.toggle(x, y);
//             }
//         }
//     }

//     let rng = rng();
//     // kawasaki(grid, rng);
//     glauber(grid, rng);
// }

fn kawasaki(mut grid: Grid, mut rng: ThreadRng) -> ! {
    let temperature = 1.1;

    loop {
        // Print the grid
        grid.print_to_stdout();
        println!("\nT = {temperature}");

        kawasaki_step(&mut grid, &mut rng, temperature);

        // temperature += 0.0001;
    }
}

fn kawasaki_step(
    grid: &mut Grid,
    rng: &mut ThreadRng,
    temperature: f64,
) -> Option<(usize, usize, usize, usize)> {
    let (x1, y1) = grid.random_point(rng);
    let (x2, y2) = grid.random_point(rng);

    let b1 = grid.is_occupied(x1, y1);
    let b2 = grid.is_occupied(x2, y2);

    if b1 == b2 {
        return None;
    }

    // consider a swap!

    // Boltzmann law: P[X] is proportional to exp(-E(X) / T)
    // P[X2] / P[X1] = exp(E(X1) - E(X2) / T)
    // since E(Xi) = -neighbors(Xi), we want to compute E(X1) - E(X2).
    let energy_diff = grid.energy_diff_if_toggled(x1, y1) + grid.energy_diff_if_toggled(x2, y2);
    let energy_diff: f64 = energy_diff.into();
    let q = (-energy_diff / temperature).exp();
    // if p / (1 - p) = q, then p = q / (1 + q)
    let transition_probability = q / (1.0 + q);
    if rng.random_bool(transition_probability) {
        grid.toggle(x1, y1);
        grid.toggle(x2, y2);
        Some((x1, y1, x2, y2))
    } else {
        None
    }
}

fn glauber(mut grid: Grid, mut rng: ThreadRng) {
    let temperature = 0.4;
    let mut chempot = -2.0;
    let mut ascending = false;

    loop {
        // Print the grid
        grid.print_to_stdout();
        println!("\nT = {temperature}, C = {chempot:.2}");

        for _ in 0..100 {
            glauber_step(&mut grid, &mut rng, temperature, chempot);
        }

        // temperature += 0.0001;
        if chempot > -1.0 {
            ascending = false;
        }
        if chempot < -3.0 {
            ascending = true;
        }
        if ascending {
            chempot += 0.0005;
        } else {
            chempot -= 0.0005;
        }
    }
}

fn glauber_step(
    grid: &mut Grid,
    rng: &mut ThreadRng,
    temperature: f64,
    chempot: f64,
) -> Option<(usize, usize)> {
    let x = rng.random_range(0..grid.width);
    let y = rng.random_range(0..grid.height);
    let b = grid.is_occupied(x, y);

    // consider toggling it!

    // Boltzmann law: P[X] is proportional to exp(-E(X) / T + C/T N(X)),
    // which is exp(-(E(X) - C N(X)) / T).
    let mut ec_diff: f64 = grid.energy_diff_if_toggled(x, y).into();
    if b {
        ec_diff += chempot; // a molecule will be removed
    } else {
        ec_diff -= chempot;
    }

    // Same as above, P[X2] / P[X1] = exp(E_C(X1) - E_C(X2) / T)
    let q = (-ec_diff / temperature).exp();
    // if p / (1 - p) = q, then p = q / (1 + q)
    let transition_probability = q / (1.0 + q);
    if rng.random_bool(transition_probability) {
        grid.toggle(x, y);
        Some((x, y))
    } else {
        None
    }
}

const WIDTH: usize = 320;
const HEIGHT: usize = 200;
const PX_PER_CELL: usize = 4;

fn main() {
    let mut window = Window::new(
        "Phase Transition Simulation",
        WIDTH * PX_PER_CELL,
        HEIGHT * PX_PER_CELL,
        WindowOptions::default(),
    )
    .unwrap();

    // // Limit to max ~60 fps update rate
    // window.set_target_fps(60);

    // Create a starting grid
    let mut grid = Grid {
        is_occupied: vec![],
        width: WIDTH,
        height: HEIGHT,
    };
    grid.is_occupied = vec![false; grid.width * grid.height];

    // CHECKERBOARD
    for x in 0..grid.width {
        for y in 0..grid.height {
            if (x + y) % 2 == 0 {
                grid.toggle(x, y);
            }
        }
    }

    // Set up the buffer
    let mut buffer: Vec<u32> = vec![0; WIDTH * HEIGHT * PX_PER_CELL * PX_PER_CELL];
    let update_square = |grid: &Grid, buffer: &mut Vec<u32>, x, y| {
        let color = if grid.is_occupied(x, y) {
            0x00FFFF
        } else {
            0xFFFFFF
        };

        for i in 0..PX_PER_CELL {
            for j in 0..PX_PER_CELL {
                buffer[x * PX_PER_CELL + i + WIDTH * PX_PER_CELL * (y * PX_PER_CELL + j)] = color;
            }
        }
    };
    for x in 0..grid.width {
        for y in 0..grid.height {
            update_square(&grid, &mut buffer, x, y);
        }
    }

    let temperature = 0.4;
    let mut chempot = -2.0;
    let mut ascending = false;

    let mut rng = rng();
    while window.is_open() && !window.is_key_down(Key::Escape) {
        for _ in 0..100 {
            // if let Some((x1, y1, x2, y2)) = kawasaki_step(&mut grid, &mut rng, 1.1) {
            //     update_square(&grid, &mut buffer, x1, y1);
            //     update_square(&grid, &mut buffer, x2, y2);
            // }
            if let Some((x, y)) = glauber_step(&mut grid, &mut rng, temperature, chempot) {
                update_square(&grid, &mut buffer, x, y);
            }
        }

        if chempot > -1.0 {
            ascending = false;
        }
        if chempot < -3.0 {
            ascending = true;
        }
        if ascending {
            chempot += 0.0005;
        } else {
            chempot -= 0.0005;
        }

        println!("\nT = {temperature}, C = {chempot:.2}");

        // We unwrap here as we want this code to exit if it fails. Real applications may want to handle this in a different way
        window
            .update_with_buffer(&buffer, WIDTH * PX_PER_CELL, HEIGHT * PX_PER_CELL)
            .unwrap();
    }
}
