//! The ocean floor as a grid of counts: how many vent lines cover each cell.

use anyhow::{anyhow, bail};

use crate::domain::solution::common::grid::Grid;
use crate::domain::solution::common::grid::rectangle::Rectangle;
use crate::domain::solution::year_2021::day_05::cell_range::CellRange;

/// A grid of zeros just big enough to hold every cell of every range.
///
/// # Errors
///
/// `ranges` is empty, or a size overflows `usize`.
pub(super) fn empty(ranges: &[CellRange]) -> anyhow::Result<Rectangle<u8>> {
    let Some((max_column, max_row)) = columns_and_rows_of(ranges) else {
        bail!("ranges is empty")
    };
    let columns = max_column
        .checked_add(1)
        .ok_or_else(|| anyhow!("column count overflowed"))?;
    let rows = max_row
        .checked_add(1)
        .ok_or_else(|| anyhow!("row count overflowed"))?;
    Ok(Rectangle::new(vec![vec![0_u8; columns]; rows])?)
}

/// The largest column and row any range reaches, `None` if there are no ranges.
fn columns_and_rows_of(ranges: &[CellRange]) -> Option<(usize, usize)> {
    ranges.iter().fold(None::<(usize, usize)>, |acc, range| {
        acc.map_or_else(
            || {
                Some((
                    range.start().column().max(range.end().column()),
                    range.start().row().max(range.end().row()),
                ))
            },
            |(column, row)| {
                Some((
                    column.max(range.start().column().max(range.end().column())),
                    row.max(range.start().row().max(range.end().row())),
                ))
            },
        )
    })
}

/// Adds one to every cell each range covers.
///
/// # Errors
///
/// A range steps off the `usize` grid or covers a cell outside `grid`.
pub(super) fn mark<'a>(
    grid: &mut Rectangle<u8>,
    ranges: impl Iterator<Item = &'a CellRange>,
) -> anyhow::Result<()> {
    for result in ranges.flat_map(CellRange::cells) {
        let cell = result?;
        let count = grid
            .at_mut(&cell)
            .ok_or_else(|| anyhow!("cell not in grid"))?;
        *count = count.saturating_add(1);
    }
    Ok(())
}

/// How many cells two or more ranges cover.
pub(super) fn overlaps(grid: &Rectangle<u8>) -> usize {
    grid.iter_rows().flatten().filter(|&&n| n > 1).count()
}
