# Remaining days

The days rusty-aoc solved that rustmas doesn't have yet, timed on 2026-11-28 by running the old pre-restructure code (`7072bb5~1`, `src/years/y20XX/mods/dayNN.rs`) on its own inputs, one release run per part. About 8 ms of each time is process startup.

Hand-written, whole year: 2019 from day 2 (the Intcode days build one machine), 2025 from day 3.

## Fast: fine to port as written (under 50 ms a part)

- Day 5: 2017, 2020, 2021, 2022
- Day 6: 2018, 2020, 2021, 2022
- Day 7: 2015, 2016, 2017, 2018, 2020, 2021, 2022, 2023
- Day 8: 2018, 2020, 2021, 2022, 2024
- Day 9: 2022, 2023
- Days 10 and 11: 2024

Borderline, still fine: 2023 d6 part two 154 ms (brute force over race times; a quadratic formula is instant), 2023 d8 part two 339 ms.

## Part two never written

Part one is fast; `part_two` is an empty function: 2016 d6, 2017 d6, 2017 d8.

## Slow: worth redoing by hand

| Day | Time | Likely cause |
|---|---|---|
| 2016 d8 part one | 7.7 s | a 50x6 screen, so something is badly off |
| 2018 d5 part two | 7.3 s | rebuilding the polymer for each of 26 letters; part one is 316 ms |
| 2024 d7 part two | 5.4 s | operator brute force |
| 2015 d6 | 2.7 s, 2.2 s | 1000x1000 lights |
| 2024 d9 part one | 1.0 s | disk compaction |
| 2024 d12 part one | 414 ms | also has no part two |

## Where this stands

Scotty switched to writing days by hand on 2026-11-28, starting with fast days: talk through his existing approach, then rewrite it himself and make it more efficient. AI writes no solution code for these; hints and review only.
