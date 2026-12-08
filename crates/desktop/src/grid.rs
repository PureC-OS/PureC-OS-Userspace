use alloc::vec::Vec;
use gfx::Rect;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Cell {
    pub col: i32,
    pub row: i32,
}

#[derive(Clone, Copy)]
pub struct Grid {
    pub area: Rect,
    pub cell_w: i32,
    pub cell_h: i32,
    pub cols: i32,
    pub rows: i32,
}

impl Grid {
    pub fn new(area: Rect, cell_w: i32, cell_h: i32) -> Grid {
        let cell_w = cell_w.max(16);
        let cell_h = cell_h.max(16);
        Grid { area, cell_w, cell_h, cols: (area.w / cell_w).max(1), rows: (area.h / cell_h).max(1) }
    }

    pub fn capacity(&self) -> usize {
        (self.cols * self.rows) as usize
    }

    pub fn valid(&self, c: Cell) -> bool {
        c.col >= 0 && c.row >= 0 && c.col < self.cols && c.row < self.rows
    }

    pub fn index(&self, c: Cell) -> usize {
        (c.col * self.rows + c.row) as usize
    }

    pub fn cell_at_index(&self, i: usize) -> Cell {
        Cell { col: i as i32 / self.rows, row: i as i32 % self.rows }
    }

    pub fn rect(&self, c: Cell) -> Rect {
        Rect::new(self.area.x + c.col * self.cell_w, self.area.y + c.row * self.cell_h, self.cell_w, self.cell_h)
    }

    pub fn nearest(&self, x: i32, y: i32) -> Cell {
        let col = ((x - self.area.x).div_euclid(self.cell_w)).clamp(0, self.cols - 1);
        let row = ((y - self.area.y).div_euclid(self.cell_h)).clamp(0, self.rows - 1);
        Cell { col, row }
    }
}

pub struct Layout {
    pub grid: Grid,
    pub cells: Vec<Option<Cell>>,
}

impl Layout {
    pub fn place(grid: Grid, wanted: &[Option<Cell>]) -> Layout {
        let mut taken: Vec<Option<usize>> = alloc::vec![None; grid.capacity()];
        let mut cells: Vec<Option<Cell>> = alloc::vec![None; wanted.len()];
        for (i, w) in wanted.iter().enumerate() {
            if let Some(c) = w {
                if grid.valid(*c) && taken[grid.index(*c)].is_none() {
                    taken[grid.index(*c)] = Some(i);
                    cells[i] = Some(*c);
                }
            }
        }
        let mut next = 0usize;
        for i in 0..wanted.len() {
            if cells[i].is_some() {
                continue;
            }
            while next < taken.len() && taken[next].is_some() {
                next += 1;
            }
            if next >= taken.len() {
                break;
            }
            let c = grid.cell_at_index(next);
            taken[next] = Some(i);
            cells[i] = Some(c);
        }
        Layout { grid, cells }
    }

    pub fn occupant(&self, c: Cell) -> Option<usize> {
        self.cells.iter().position(|x| *x == Some(c))
    }

    pub fn move_icon(&mut self, i: usize, target: Cell) -> bool {
        let target = Cell { col: target.col.clamp(0, self.grid.cols - 1), row: target.row.clamp(0, self.grid.rows - 1) };
        let Some(from) = self.cells[i] else {
            return false;
        };
        if from == target {
            return false;
        }
        match self.occupant(target) {
            None => self.cells[i] = Some(target),
            Some(j) => {
                self.cells[j] = Some(from);
                self.cells[i] = Some(target);
            }
        }
        true
    }

    pub fn neighbor(&self, from: Cell, dc: i32, dr: i32) -> Option<usize> {
        let mut best: Option<(i32, usize)> = None;
        for (i, c) in self.cells.iter().enumerate() {
            let Some(c) = c else {
                continue;
            };
            let (vc, vr) = (c.col - from.col, c.row - from.row);
            let along = vc * dc + vr * dr;
            if along <= 0 {
                continue;
            }
            let across = (vc * dr).abs() + (vr * dc).abs();
            let score = along + across * 4;
            if best.is_none_or(|(s, _)| score < s) {
                best = Some((score, i));
            }
        }
        best.map(|(_, i)| i)
    }
}
