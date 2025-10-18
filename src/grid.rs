pub struct Grid {
    is_occupied: Vec<bool>, // row-major
    width: usize,
    height: usize,
}

impl Grid {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            is_occupied: vec![false; width * height],
            width,
            height,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn is_occupied(&self, x: usize, y: usize) -> bool {
        self.is_occupied[x + y * self.width]
    }

    pub fn toggle(&mut self, x: usize, y: usize) {
        let b = &mut self.is_occupied[x + y * self.width];
        *b = !*b;
    }

    pub fn energy_diff_if_toggled(&self, x: usize, y: usize) -> i8 {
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

    pub fn print_to_stdout(&self) {
        use std::io::Write;
        let mut lock = std::io::stdout().lock();
        write!(lock, "\x1B[2J\x1B[1;1H").ok();
        for y in 0..self.height {
            for x in 0..self.width {
                write!(lock, "{}", if self.is_occupied(x, y) { "X" } else { "-" }).ok();
            }
            writeln!(lock).ok();
        }
    }

    pub fn random_point(&self, rng: &mut rand::rngs::ThreadRng) -> (usize, usize) {
        use rand::Rng;
        let x = rng.random_range(0..self.width);
        let y = rng.random_range(0..self.height);
        (x, y)
    }
}
