//! The `solve` subcommand: run each matching day, then optionally check and
//! submit its answers.

pub mod args;
pub(crate) mod submission;

use crate::domain::address::{Day, Filter, PARTS_PER_DAY};
use crate::domain::solution::aoc_verdict::AocVerdict;
use crate::domain::solution::totals::Totals;
use crate::domain::solution::{
    Solved, year_2015, year_2016, year_2017, year_2018, year_2019, year_2020, year_2021, year_2022,
    year_2023, year_2024, year_2025, year_2026,
};
use crate::inbound::input;
use crate::inbound::solve::args::SolveArgs;
use crate::outbound::client::aoc_client::LazyAocClient;
use crate::outbound::client::solve;
use crate::outbound::client::solve::Validation;
use crate::outbound::client::solver_client::SolverClient;

/// A day's solver, once its concrete type is known.
type Solver = fn(Validation<'_>, &str, &Day) -> anyhow::Result<Solved>;

/// The solver for a day, or `None` when nobody has written one.
///
/// Returns a pointer rather than calling, so a run skips unwritten days before
/// downloading and `--submit` counts first. One line per day, and the only
/// list of what has been solved.
fn solver_for(year: i32, day: i32) -> Option<Solver> {
    Some(match (year, day) {
        (2015, 1) => solve::run_day::<year_2015::day_01::Puzzle>,
        (2015, 2) => solve::run_day::<year_2015::day_02::Puzzle>,
        (2015, 3) => solve::run_day::<year_2015::day_03::Puzzle>,
        (2015, 4) => solve::run_day::<year_2015::day_04::Puzzle>,
        (2015, 5) => solve::run_day::<year_2015::day_05::Puzzle>,
        (2016, 1) => solve::run_day::<year_2016::day_01::Puzzle>,
        (2016, 2) => solve::run_day::<year_2016::day_02::Puzzle>,
        (2016, 3) => solve::run_day::<year_2016::day_03::Puzzle>,
        (2016, 4) => solve::run_day::<year_2016::day_04::Puzzle>,
        (2016, 5) => solve::run_day::<year_2016::day_05::Puzzle>,
        (2017, 1) => solve::run_day::<year_2017::day_01::Puzzle>,
        (2017, 2) => solve::run_day::<year_2017::day_02::Puzzle>,
        (2017, 3) => solve::run_day::<year_2017::day_03::Puzzle>,
        (2017, 4) => solve::run_day::<year_2017::day_04::Puzzle>,
        (2017, 5) => solve::run_day::<year_2017::day_05::Puzzle>,
        (2018, 1) => solve::run_day::<year_2018::day_01::Puzzle>,
        (2018, 2) => solve::run_day::<year_2018::day_02::Puzzle>,
        (2018, 3) => solve::run_day::<year_2018::day_03::Puzzle>,
        (2018, 4) => solve::run_day::<year_2018::day_04::Puzzle>,
        (2019, 1) => solve::run_day::<year_2019::day_01::Puzzle>,
        (2019, 3) => solve::run_day::<year_2019::day_03::Puzzle>,
        (2020, 1) => solve::run_day::<year_2020::day_01::Puzzle>,
        (2020, 2) => solve::run_day::<year_2020::day_02::Puzzle>,
        (2020, 3) => solve::run_day::<year_2020::day_03::Puzzle>,
        (2020, 4) => solve::run_day::<year_2020::day_04::Puzzle>,
        (2020, 5) => solve::run_day::<year_2020::day_05::Puzzle>,
        (2021, 1) => solve::run_day::<year_2021::day_01::Puzzle>,
        (2021, 2) => solve::run_day::<year_2021::day_02::Puzzle>,
        (2021, 3) => solve::run_day::<year_2021::day_03::Puzzle>,
        (2021, 4) => solve::run_day::<year_2021::day_04::Puzzle>,
        (2021, 5) => solve::run_day::<year_2021::day_05::Puzzle>,
        (2022, 1) => solve::run_day::<year_2022::day_01::Puzzle>,
        (2022, 2) => solve::run_day::<year_2022::day_02::Puzzle>,
        (2022, 3) => solve::run_day::<year_2022::day_03::Puzzle>,
        (2022, 4) => solve::run_day::<year_2022::day_04::Puzzle>,
        (2022, 5) => solve::run_day::<year_2022::day_05::Puzzle>,
        (2022, 6) => solve::run_day::<year_2022::day_06::Puzzle>,
        (2023, 1) => solve::run_day::<year_2023::day_01::Puzzle>,
        (2023, 2) => solve::run_day::<year_2023::day_02::Puzzle>,
        (2023, 3) => solve::run_day::<year_2023::day_03::Puzzle>,
        (2023, 4) => solve::run_day::<year_2023::day_04::Puzzle>,
        (2023, 5) => solve::run_day::<year_2023::day_05::Puzzle>,
        (2024, 1) => solve::run_day::<year_2024::day_01::Puzzle>,
        (2024, 2) => solve::run_day::<year_2024::day_02::Puzzle>,
        (2024, 3) => solve::run_day::<year_2024::day_03::Puzzle>,
        (2024, 4) => solve::run_day::<year_2024::day_04::Puzzle>,
        (2024, 5) => solve::run_day::<year_2024::day_05::Puzzle>,
        (2024, 6) => solve::run_day::<year_2024::day_06::Puzzle>,
        (2025, 1) => solve::run_day::<year_2025::day_01::Puzzle>,
        (2025, 2) => solve::run_day::<year_2025::day_02::Puzzle>,
        (2026, 1) => solve::run_day::<year_2026::day_01::Puzzle>,
        _ => return None,
    })
}

/// How many parts a run over these filters would touch.
fn part_count(filter: Filter) -> usize {
    Day::matching(filter)
        .filter(|day| solver_for(day.year(), day.value()).is_some())
        .count()
        .saturating_mul(PARTS_PER_DAY)
}

#[expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "a CLI: the report and skipped days are its output"
)]
pub(crate) fn run(args: &SolveArgs) -> anyhow::Result<()> {
    let solver = SolverClient::from_env()?;
    // Submitting gates on a solver verdict, so it validates too.
    let validation = if args.validate || args.submit {
        Validation::Against(&solver)
    } else {
        Validation::Off
    };
    let filter = Filter::new(args.year, args.day)?;

    let count = part_count(filter);
    if args.submitting_everything() && !args.yes && count > 0 && !submission::confirm(count)? {
        eprintln!("Nothing submitted.");
        return Ok(());
    }

    // Built up front when submitting, so a bad cookie fails before any solving.
    let mut aoc = LazyAocClient::default();
    if args.submit {
        aoc.connected()?;
    }

    let mut totals = Totals::default();
    for day in Day::matching(filter) {
        // Asked before fetching, so unsolvable days download nothing.
        let Some(solver_fn) = solver_for(day.year(), day.value()) else {
            if args.day.is_some() {
                eprintln!("{day} has no solution yet");
            }
            continue;
        };

        let entry = input::ensure_entry(&mut aoc, &day)?;
        match solver_fn(validation, entry.input.data(), &day) {
            Ok(mut solved) => {
                // Before printing, so each part reports both checkers on one
                // line. Gated on the flag, not on the client existing.
                if args.submit {
                    let client = aoc.connected()?;
                    solved = submission::submit_day(
                        |part, value| client.submit_answer(&day, part, value),
                        solved,
                    )?;
                }

                // A new star on part one unlocks part two's text, so fetch it.
                if matches!(solved.part_one.aoc_verdict(), Some(AocVerdict::Correct)) {
                    input::ensure_entry(&mut aoc, &day)?;
                }

                println!(
                    "{day} in {:?} ({:?} parsing)",
                    solved.total_elapsed(),
                    solved.parsed_in
                );
                println!("  part one: {}", solved.part_one);
                println!("  part two: {}", solved.part_two);

                totals.add(&day, &solved);
            }
            Err(e) => eprintln!("{day} failed: {e:?}"),
        }
    }
    // Below two days the summary would only restate the lines above it.
    if totals.days() > 1 {
        println!();
        print!("{totals}");
    }
    Ok(())
}
