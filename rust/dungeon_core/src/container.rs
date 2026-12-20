//! Grid inventories (chests, bags). Items take up a rectangle of cells, like
//! the original's Diablo-style containers.

use crate::entity::ItemId;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct ContainerId(pub u32);

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Container {
    pub width: u32,
    pub height: u32,
    cells: Vec<Option<ItemId>>,
}

impl Container {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            cells: vec![None; (width * height) as usize],
        }
    }

    fn index(&self, x: u32, y: u32) -> usize {
        (y * self.width + x) as usize
    }

    pub fn get(&self, x: u32, y: u32) -> Option<ItemId> {
        if x < self.width && y < self.height {
            self.cells[self.index(x, y)]
        } else {
            None
        }
    }

    /// Whether a `w`x`h` item fits with its top-left corner at `(x, y)`.
    pub fn fits_at(&self, x: u32, y: u32, w: u32, h: u32) -> bool {
        if x + w > self.width || y + h > self.height {
            return false;
        }
        (x..x + w).all(|cx| (y..y + h).all(|cy| self.cells[self.index(cx, cy)].is_none()))
    }

    /// Like `fits_at`, but cells taken by `ignore` count as free. Used to
    /// preview moving an item within its own container.
    pub fn fits_at_ignoring(&self, x: u32, y: u32, w: u32, h: u32, ignore: ItemId) -> bool {
        if x + w > self.width || y + h > self.height {
            return false;
        }
        (x..x + w).all(|cx| {
            (y..y + h).all(|cy| self.cells[self.index(cx, cy)].is_none_or(|i| i == ignore))
        })
    }

    pub fn place_at(&mut self, item: ItemId, x: u32, y: u32, w: u32, h: u32) -> bool {
        if !self.fits_at(x, y, w, h) {
            return false;
        }
        for cx in x..x + w {
            for cy in y..y + h {
                let i = self.index(cx, cy);
                self.cells[i] = Some(item);
            }
        }
        true
    }

    /// First free spot scanning column by column, as the original did.
    /// Returns the top-left corner used.
    pub fn place_first_fit(&mut self, item: ItemId, w: u32, h: u32) -> Option<(u32, u32)> {
        for x in 0..self.width {
            for y in 0..self.height {
                if self.place_at(item, x, y, w, h) {
                    return Some((x, y));
                }
            }
        }
        None
    }

    /// Removes every cell taken by `item`. Returns false if it was not here.
    pub fn remove(&mut self, item: ItemId) -> bool {
        let mut found = false;
        for cell in &mut self.cells {
            if *cell == Some(item) {
                *cell = None;
                found = true;
            }
        }
        found
    }

    pub fn contains(&self, item: ItemId) -> bool {
        self.cells.contains(&Some(item))
    }

    /// Each stored item once, with the top-left cell it starts at.
    pub fn items(&self) -> Vec<(ItemId, u32, u32)> {
        let mut out: Vec<(ItemId, u32, u32)> = Vec::new();
        for y in 0..self.height {
            for x in 0..self.width {
                if let Some(id) = self.cells[self.index(x, y)] {
                    if !out.iter().any(|(seen, _, _)| *seen == id) {
                        out.push((id, x, y));
                    }
                }
            }
        }
        out
    }

    /// Gives every item in it another number, as when the container
    /// is carried from one world into another. What has no new number
    /// is left out.
    pub(crate) fn renumber(&mut self, to: &dyn Fn(ItemId) -> Option<ItemId>) {
        for cell in self.cells.iter_mut() {
            *cell = cell.and_then(to);
        }
    }

    /// Takes everything out.
    pub(crate) fn clear(&mut self) {
        for cell in self.cells.iter_mut() {
            *cell = None;
        }
    }

    pub fn is_empty(&self) -> bool {
        self.cells.iter().all(Option::is_none)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_fit_packs_column_major() {
        let mut c = Container::new(3, 3);
        assert_eq!(c.place_first_fit(ItemId(1), 1, 3), Some((0, 0)));
        assert_eq!(c.place_first_fit(ItemId(2), 2, 2), Some((1, 0)));
        assert_eq!(c.place_first_fit(ItemId(3), 2, 1), Some((1, 2)));
        assert_eq!(c.place_first_fit(ItemId(4), 1, 1), None);
    }

    #[test]
    fn remove_frees_all_cells() {
        let mut c = Container::new(2, 3);
        c.place_first_fit(ItemId(7), 2, 3).unwrap();
        assert!(!c.fits_at(0, 0, 1, 1));
        assert!(c.remove(ItemId(7)));
        assert!(c.is_empty());
        assert!(!c.remove(ItemId(7)));
    }

    #[test]
    fn items_lists_each_once_with_origin() {
        let mut c = Container::new(4, 4);
        c.place_at(ItemId(1), 1, 1, 2, 3);
        c.place_at(ItemId(2), 0, 0, 1, 1);
        assert_eq!(c.items(), vec![(ItemId(2), 0, 0), (ItemId(1), 1, 1)]);
    }
}
