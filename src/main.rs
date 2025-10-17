use std::io::Write;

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
}

fn main() {
    // Create a starting grid
    let mut grid = Grid {
        is_occupied: vec![],
        width: 80,
        height: 20,
    };
    grid.is_occupied = vec![false; grid.width * grid.height];

    // // ICE_BLOCK
    // for x in 0..(grid.width / 2) {
    //     for y in 0..grid.height {
    //         grid.toggle(x, y);
    //     }
    // }

    // CHECKERBOARD
    for x in 0..grid.width {
        for y in 0..grid.height {
            if (x + y) % 2 == 0 {
                grid.toggle(x, y);
            }
        }
    }

    let rng = rng();
    // kawasaki(grid, rng);
    glauber(grid, rng);
}

fn kawasaki(mut grid: Grid, mut rng: ThreadRng) -> ! {
    let temperature = 1.1;

    loop {
        // Print the grid
        grid.print_to_stdout();
        println!("\nT = {temperature}");

        let x1 = rng.random_range(0..grid.width);
        let y1 = rng.random_range(0..grid.height);
        let x2 = rng.random_range(0..grid.width);
        let y2 = rng.random_range(0..grid.height);

        let b1 = grid.is_occupied(x1, y1);
        let b2 = grid.is_occupied(x2, y2);

        if b1 == b2 {
            continue;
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
        }

        // temperature += 0.0001;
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
            }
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
