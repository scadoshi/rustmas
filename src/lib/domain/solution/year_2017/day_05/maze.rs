//! The jump loop both parts share.

use anyhow::{Context, anyhow};

/// The number of jumps it takes to leave `nums`, starting at index 0.
///
/// Each jump moves by the offset under the current position, then adds
/// `incrementer(offset)` to that offset. Works on a copy, so `nums` is unchanged.
///
/// # Errors
///
/// An offset that overflows `i32` or doesn't fit `isize`, or a step count past
/// `u32::MAX`.
pub(super) fn escape(nums: &[i32], incrementer: impl Fn(i32) -> i32) -> anyhow::Result<u32> {
    let mut nums = nums.to_owned();
    let len = nums.len();
    let mut position: usize = 0;
    let mut steps: u32 = 1;
    loop {
        let jump = nums
            .get_mut(position)
            .ok_or_else(|| anyhow!("position out of bounds"))?;
        let Some(next) = position
            .checked_add_signed(isize::try_from(*jump).context("jump doesn't fit isize")?)
            .filter(|&next| next < len)
        else {
            break;
        };
        *jump = jump
            .checked_add(incrementer(*jump))
            .ok_or_else(|| anyhow!("jump increment overflowed"))?;
        position = next;
        steps = steps
            .checked_add(1)
            .ok_or_else(|| anyhow!("steps increment overflowed"))?;
    }
    Ok(steps)
}
