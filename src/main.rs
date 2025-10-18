mod grid;

use minifb::{Key, Window, WindowOptions};
use rand::{Rng, rng, rngs::ThreadRng};

use crate::grid::Grid;

const WIDTH: usize = 320;
const HEIGHT: usize = 200;
const PX_PER_CELL: usize = 4;

struct KawasakiSwap {
    x1: usize,
    y1: usize,
    x2: usize,
    y2: usize,
}

fn random_kawasaki_step(
    grid: &mut Grid,
    rng: &mut ThreadRng,
    temperature: f64,
) -> Option<KawasakiSwap> {
    let (x1, y1) = grid.random_point(rng);
    let (x2, y2) = grid.random_point(rng);

    let b1 = grid.is_occupied(x1, y1);
    let b2 = grid.is_occupied(x2, y2);

    if b1 == b2 {
        return None;
    }

    // consider a swap!

    // Boltzmann law: P[X] is proportional to exp(-E(X) / T)
    // P[X2] / P[X1] = exp(-(E(X2) - E(X1)) / T)
    let energy_diff = grid.energy_diff_if_toggled(x1, y1) + grid.energy_diff_if_toggled(x2, y2);
    let energy_diff: f64 = energy_diff.into();
    let q = (-energy_diff / temperature).exp();
    // if p / (1 - p) = q, then p = q / (1 + q)
    let transition_probability = q / (1.0 + q);
    if rng.random_bool(transition_probability) {
        grid.toggle(x1, y1);
        grid.toggle(x2, y2);
        Some(KawasakiSwap { x1, y1, x2, y2 })
    } else {
        None
    }
}

struct GlauberToggle {
    x: usize,
    y: usize,
}

fn random_glauber_step(
    grid: &mut Grid,
    rng: &mut ThreadRng,
    temperature: f64,
    chempot: f64,
) -> Option<GlauberToggle> {
    let (x, y) = grid.random_point(rng);
    glauber_step(grid, rng, temperature, chempot, x, y).map(|()| GlauberToggle { x, y })
}

fn glauber_step(
    grid: &mut Grid,
    rng: &mut ThreadRng,
    temperature: f64,
    chempot: f64,
    x: usize,
    y: usize,
) -> Option<()> {
    let is_occupied = grid.is_occupied(x, y);

    // consider toggling it!

    // Boltzmann law: P[X] is proportional to exp(-E(X) / T + C/T N(X)),
    // which is exp(-(E(X) - C N(X)) / T).
    let mut ec_diff: f64 = grid.energy_diff_if_toggled(x, y).into();
    if is_occupied {
        // if it was occupied, N goes down by 1, so E_C goes down by -C
        ec_diff += chempot;
    } else {
        // vice versa if we add a molecule
        ec_diff -= chempot;
    }

    // Same as above, P[X2] / P[X1] = exp(E_C(X1) - E_C(X2) / T)
    let q = (-ec_diff / temperature).exp();
    // if p / (1 - p) = q, then p = q / (1 + q)
    let transition_probability = q / (1.0 + q);
    if rng.random_bool(transition_probability) {
        grid.toggle(x, y);
        Some(())
    } else {
        None
    }
}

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
    let mut grid = Grid::new(WIDTH, HEIGHT);

    // CHECKERBOARD
    for x in 0..grid.width() {
        for y in 0..grid.height() {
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
    for x in 0..grid.width() {
        for y in 0..grid.height() {
            update_square(&grid, &mut buffer, x, y);
        }
    }

    let param_renderer =
        minifb_fonts::font6x8::new_renderer(WIDTH * PX_PER_CELL, HEIGHT * PX_PER_CELL, 0);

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
            if let Some(t) = random_glauber_step(&mut grid, &mut rng, temperature, chempot) {
                update_square(&grid, &mut buffer, t.x, t.y);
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

        // trial and error to get this to wrap the numbers nicely
        for i in 0..106 {
            for j in 0..16 {
                buffer[i + WIDTH * PX_PER_CELL * j] = 0xDDDDDD;
            }
        }

        let params = format!("T = {temperature}, C = {chempot:.2}");
        param_renderer.draw_text(&mut buffer, 4, 4, &params);

        // We unwrap here as we want this code to exit if it fails. Real applications may want to handle this in a different way
        window
            .update_with_buffer(&buffer, WIDTH * PX_PER_CELL, HEIGHT * PX_PER_CELL)
            .unwrap();
    }
}
