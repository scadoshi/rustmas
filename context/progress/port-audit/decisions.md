# Port audit decisions

Each ported day checked against its rusty-aoc original, 2026-11-27. The per-year files hold the comparison; this is what was decided.

- 2015 d2: keep (his rewrite)
- 2016 d3: keep
- 2017 d1: keep
- 2017 d4: keep
- 2018 d1: keep
- 2018 d3: keep
- 2019 d1: keep, switched to .filter inside successors
- 2020 d1: keep slice version
- 2020 d3: keep
- 2021 d1: keep
- 2022 d2: reverted to his search over Play::ALL (e798564)
- 2022 d4: keep (own Assignment type, not common RangeExt: inclusive vs half-open)
- 2024 d2: keep, is_safe on array_windows in i64 with an #[expect] for the subtraction
- 2024 d4: keep
- 2024 d6: keep
- 2015 d4: keep
- 2015 d5: keep the rewrite (his call: cleaner than the Niceometer), moved to array_windows
- 2016 d4: keep the split parsing; letter counts back to one HashMap pass; decryption back to his modular formula with an #[expect]
- 2016 d5: keep (byte/nibble reading; revisit the explanation when rereading)
- 2017 d2: reverted to his shape: min/max with abs_diff, ordered-pair search with checked_rem; checksum helper and zero handling dropped
- 2017 d3: keep (from_fn spiral, HashMap neighbors)
- 2018 d2: part one back to a one-pass HashMap count; part two keeps the delete-a-position hashing trick (he owns it now)
- 2018 d4: keep
- 2019 d3: keep, part two reads as map and min like part one
- 2020 d4: keep
- 2021 d3: keep
- 2021 d4: keep
- 2022 d3: reverted to his find/contains string search (bitset measured at ~17µs faster end to end, not worth it); maybe redo the bitset by hand later, see 2d88591
- 2023 d2: keep
- 2023 d3: keep, part two reads as filter_map and sum
- 2023 d4: keep (count copies, don't simulate)
- 2024 d3: keep the strip_prefix scanner (no regex dependency, his call); part two is a for loop with an enabled flag
- 2024 d5: keep Rules/order comparator and is_ordered; reordered back to sort_by(order), accepting a panic on non-total rules (his call); Unrelated/Cycle errors dropped

## Finishing the port

Order: lowest day number first across every year. 2019 is left alone past what is already here (days 1 and 3). Scotty does the rest of the year by hand, in order, since the Intcode days (2, 5, 7, 9 and on) build one machine together.

- 2025 d2: ported
- 2025 d3 onward: by hand. No AI-written solution code; hints and review only.
