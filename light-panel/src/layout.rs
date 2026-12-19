//! Grid placement like the web panel's CSS grid (row flow): cards keep their order and
//! never fill earlier holes, so gaps look the same in both panels.

/// (column, row, width, height) in cells, one per input size.
pub fn place(columns: usize, sizes: &[(usize, usize)]) -> Vec<(usize, usize, usize, usize)> {
    let mut taken: Vec<Vec<bool>> = Vec::new();
    let (mut row, mut col) = (0, 0);
    let mut out = Vec::new();
    for &(w, h) in sizes {
        let (w, h) = (w.clamp(1, columns), h.max(1));
        loop {
            if col + w > columns {
                (row, col) = (row + 1, 0);
            }
            taken.resize(taken.len().max(row + h), vec![false; columns]);
            if (row..row + h).all(|r| taken[r][col..col + w].iter().all(|t| !t)) {
                break;
            }
            col += 1;
        }
        for line in &mut taken[row..row + h] {
            line[col..col + w].fill(true);
        }
        out.push((col, row, w, h));
        col += w;
    }
    out
}

pub fn rows(placed: &[(usize, usize, usize, usize)]) -> usize {
    placed.iter().map(|(_, r, _, h)| r + h).max().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wide_card_that_does_not_fit_leaves_a_gap() {
        let p = place(3, &[(1, 1), (1, 1), (2, 1), (1, 1)]);
        assert_eq!(p[2], (0, 1, 2, 1));
        assert_eq!(p[3], (2, 1, 1, 1));
    }

    #[test]
    fn tall_card_blocks_the_cells_below_it() {
        let p = place(2, &[(1, 2), (1, 1), (1, 1)]);
        assert_eq!(p[1], (1, 0, 1, 1));
        assert_eq!(p[2], (1, 1, 1, 1));
        assert_eq!(rows(&p), 2);
    }

    #[test]
    fn width_is_clamped_to_the_columns() {
        assert_eq!(place(2, &[(3, 1)])[0], (0, 0, 2, 1));
    }
}
