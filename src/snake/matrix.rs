use core::fmt;

#[derive(Debug)]
pub struct Matrix {
    pub rows: [[u8; 10]; 10],
    pub position: [u8; 2],
}

impl Matrix {
    pub fn new() -> Self {
        Self {
            rows: [[0; 10]; 10],
            position: [0; 2],
        }
    }

    pub fn get(&self, row: usize, col: usize) -> Option<u8> {
        Some(*self.rows.get(row)?.get(col)?)
    }

    pub fn set(&mut self, row: usize, col: usize, value: u8) -> Option<()> {
        *self.rows.get_mut(row)?.get_mut(col)? = value;
        Some(())
    }
}

impl fmt::Display for Matrix {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for row in &self.rows {
            writeln!(f, "{:?}", row)?;
        }
        Ok(())
    }
}
