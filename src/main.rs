use jsort::{Direction, JSortExt, Partition, Pivot};
use std::time::Instant;
mod core;
use core::generate::TestData;
use rand::random_range;
use std::slice::Iter;

use crate::core::generate::TestDataLength;

// Set to true for testing output without running any sorting algorithms
const TEST_OUTPUT: bool = false;

const ROUNDS: usize = 20;

#[derive(Clone, Copy, Debug)]
enum AlgorithmType {
    Bubble,
    Bucket,
    Counting,
    Cycle,
    Heap,
    Insertion,
    IntroSort,
    Merge,
    Merge3Way,
    Pigeonhole,
    QuickNaiveFirst,
    QuickNaiveLast,
    QuickNaiveMiddle,
    QuickNaiveRandom,
    QuickLomutoFirst,
    QuickLomutoLast,
    QuickLomutoMiddle,
    QuickLomutoRandom,
    QuickHoaresFirst,
    QuickHoaresLast,
    QuickHoaresMiddle,
    QuickHoaresRandom,
    Radix,
    SelectionStable,
    SelectionUnstable,
    TimSort,
}
impl AlgorithmType {
    fn as_iterator() -> Iter<'static, AlgorithmType> {
        static ALGORITHM_TYPES: [AlgorithmType; 26] = [
            AlgorithmType::Bubble,
            AlgorithmType::Bucket,
            AlgorithmType::Counting,
            AlgorithmType::Cycle,
            AlgorithmType::Heap,
            AlgorithmType::Insertion,
            AlgorithmType::IntroSort,
            AlgorithmType::Merge,
            AlgorithmType::Merge3Way,
            AlgorithmType::Pigeonhole,
            AlgorithmType::QuickNaiveFirst,
            AlgorithmType::QuickNaiveLast,
            AlgorithmType::QuickNaiveMiddle,
            AlgorithmType::QuickNaiveRandom,
            AlgorithmType::QuickLomutoFirst,
            AlgorithmType::QuickLomutoLast,
            AlgorithmType::QuickLomutoMiddle,
            AlgorithmType::QuickLomutoRandom,
            AlgorithmType::QuickHoaresFirst,
            AlgorithmType::QuickHoaresLast,
            AlgorithmType::QuickHoaresMiddle,
            AlgorithmType::QuickHoaresRandom,
            AlgorithmType::Radix,
            AlgorithmType::SelectionStable,
            AlgorithmType::SelectionUnstable,
            AlgorithmType::TimSort,
        ];
        ALGORITHM_TYPES.iter()
    }

    fn as_str(self) -> &'static str {
        match self {
            AlgorithmType::Bubble => "Bubble",
            AlgorithmType::Bucket => "Bucket",
            AlgorithmType::Counting => "Counting",
            AlgorithmType::Cycle => "Cycle",
            AlgorithmType::Heap => "Heap",
            AlgorithmType::Insertion => "Insertion",
            AlgorithmType::IntroSort => "IntroSort",
            AlgorithmType::Merge => "Merge",
            AlgorithmType::Merge3Way => "Merge 3 Way",
            AlgorithmType::Pigeonhole => "Pigeonhole",
            AlgorithmType::QuickNaiveFirst => "Quick (Naive - First)",
            AlgorithmType::QuickNaiveLast => "Quick (Naive - Last",
            AlgorithmType::QuickNaiveMiddle => "Quick (Naive - Middle)",
            AlgorithmType::QuickNaiveRandom => "Quick (Naive - Random",
            AlgorithmType::QuickLomutoFirst => "Quick (Lomuto - First)",
            AlgorithmType::QuickLomutoLast => "Quick (Lomuto - Last)",
            AlgorithmType::QuickLomutoMiddle => "Quick (Lomuto - Middle)",
            AlgorithmType::QuickLomutoRandom => "Quick (Lomuto - Random)",
            AlgorithmType::QuickHoaresFirst => "Quick (Hoares - First)",
            AlgorithmType::QuickHoaresLast => "Quick (Hoares - Last)",
            AlgorithmType::QuickHoaresMiddle => "Quick (Hoares - Middle)",
            AlgorithmType::QuickHoaresRandom => "Quick (Hoares - Random)",
            AlgorithmType::Radix => "Radix",
            AlgorithmType::SelectionStable => "Selection (Stable)",
            AlgorithmType::SelectionUnstable => "Selection (Unstable)",
            AlgorithmType::TimSort => "TimSort",
        }
    }
}

#[derive(Debug)]
struct AlgorithmDetails {
    algorithm_type: AlgorithmType,
    direction: Direction,
    pivot: Option<Pivot>,         // Only for Quick
    partition: Option<Partition>, // Only for Quick
}
impl AlgorithmDetails {
    fn init(algorithm_type: AlgorithmType) -> Self {
        Self {
            direction: Direction::Ascending,
            pivot: match algorithm_type {
                AlgorithmType::QuickHoaresFirst
                | AlgorithmType::QuickLomutoFirst
                | AlgorithmType::QuickNaiveFirst => Some(Pivot::First),
                AlgorithmType::QuickHoaresLast
                | AlgorithmType::QuickLomutoLast
                | AlgorithmType::QuickNaiveLast => Some(Pivot::Last),
                AlgorithmType::QuickHoaresMiddle
                | AlgorithmType::QuickLomutoMiddle
                | AlgorithmType::QuickNaiveMiddle => Some(Pivot::Middle),
                AlgorithmType::QuickHoaresRandom
                | AlgorithmType::QuickLomutoRandom
                | AlgorithmType::QuickNaiveRandom => Some(Pivot::Random),
                _ => None,
            },
            partition: match algorithm_type {
                AlgorithmType::QuickHoaresFirst
                | AlgorithmType::QuickHoaresLast
                | AlgorithmType::QuickHoaresMiddle
                | AlgorithmType::QuickHoaresRandom => Some(Partition::Hoares),
                AlgorithmType::QuickLomutoFirst
                | AlgorithmType::QuickLomutoLast
                | AlgorithmType::QuickLomutoMiddle
                | AlgorithmType::QuickLomutoRandom => Some(Partition::Lomuto),
                AlgorithmType::QuickNaiveFirst
                | AlgorithmType::QuickNaiveLast
                | AlgorithmType::QuickNaiveMiddle
                | AlgorithmType::QuickNaiveRandom => Some(Partition::Naive),
                _ => None,
            },
            algorithm_type,
        }
    }
}

#[derive(Debug)]
struct Algorithm {
    details: AlgorithmDetails,
    ten_average: u128,
    one_hundred_average: u128,
    one_thousand_average: u128,
    ten_thousand_average: u128,
    one_hundred_thousand_average: u128,
}
impl Algorithm {
    fn init(details: AlgorithmDetails) -> Self {
        Self {
            details,
            ten_average: 0,
            one_hundred_average: 0,
            one_thousand_average: 0,
            ten_thousand_average: 0,
            one_hundred_thousand_average: 0,
        }
    }
}

fn main() {
    let mut algorithms: Vec<Algorithm> = Vec::new();
    for algorithm_type in AlgorithmType::as_iterator() {
        algorithms.push(Algorithm::init(AlgorithmDetails::init(*algorithm_type)));
    }

    for round in 1..=ROUNDS {
        println!("\nRound: {round}");

        let data = core::generate::generate();

        for algorithm in &mut algorithms {
            println!("\n{}:", algorithm.details.algorithm_type.as_str());

            for length in TestData::as_length_iterator() {
                let mut test_data = match length {
                    TestDataLength::Ten => data.ten.clone(),
                    TestDataLength::OneHundred => data.one_hundred.clone(),
                    TestDataLength::OneThousand => data.one_thousand.clone(),
                    TestDataLength::TenThousand => data.ten_thousand.clone(),
                    TestDataLength::OneHundredThousand => data.one_hundred_thousand.clone(),
                };

                let direction = algorithm.details.direction;

                let start = Instant::now();

                if !TEST_OUTPUT {
                    match algorithm.details.algorithm_type {
                        AlgorithmType::Bubble => test_data.jsort().bubble().sort(direction),
                        AlgorithmType::Bucket => test_data
                            .jsort()
                            .bucket()
                            .sort_by(|item| item.age as usize, direction),
                        AlgorithmType::Counting => test_data
                            .jsort()
                            .counting()
                            .sort_by(|item| item.age as usize, direction),
                        AlgorithmType::Cycle => test_data.jsort().cycle().sort(direction),
                        AlgorithmType::Heap => test_data.jsort().heap().sort(direction),
                        AlgorithmType::Insertion => test_data.jsort().insertion().sort(direction),
                        AlgorithmType::IntroSort => test_data.jsort().introsort().sort(direction),
                        AlgorithmType::Merge => test_data.jsort().merge().sort(direction),
                        AlgorithmType::Merge3Way => test_data.jsort().merge_3_way().sort(direction),
                        AlgorithmType::Pigeonhole => test_data
                            .jsort()
                            .pigeonhole()
                            .sort_by(|item| item.age as usize, direction),
                        AlgorithmType::QuickNaiveFirst => test_data.jsort().quick().sort(
                            direction,
                            algorithm.details.pivot.unwrap(),
                            algorithm.details.partition.unwrap(),
                        ),
                        AlgorithmType::QuickNaiveLast => test_data.jsort().quick().sort(
                            direction,
                            algorithm.details.pivot.unwrap(),
                            algorithm.details.partition.unwrap(),
                        ),
                        AlgorithmType::QuickNaiveMiddle => test_data.jsort().quick().sort(
                            direction,
                            algorithm.details.pivot.unwrap(),
                            algorithm.details.partition.unwrap(),
                        ),
                        AlgorithmType::QuickNaiveRandom => test_data.jsort().quick().sort(
                            direction,
                            algorithm.details.pivot.unwrap(),
                            algorithm.details.partition.unwrap(),
                        ),
                        AlgorithmType::QuickLomutoFirst => test_data.jsort().quick().sort(
                            direction,
                            algorithm.details.pivot.unwrap(),
                            algorithm.details.partition.unwrap(),
                        ),
                        AlgorithmType::QuickLomutoLast => test_data.jsort().quick().sort(
                            direction,
                            algorithm.details.pivot.unwrap(),
                            algorithm.details.partition.unwrap(),
                        ),
                        AlgorithmType::QuickLomutoMiddle => test_data.jsort().quick().sort(
                            direction,
                            algorithm.details.pivot.unwrap(),
                            algorithm.details.partition.unwrap(),
                        ),
                        AlgorithmType::QuickLomutoRandom => test_data.jsort().quick().sort(
                            direction,
                            algorithm.details.pivot.unwrap(),
                            algorithm.details.partition.unwrap(),
                        ),
                        AlgorithmType::QuickHoaresFirst => test_data.jsort().quick().sort(
                            direction,
                            algorithm.details.pivot.unwrap(),
                            algorithm.details.partition.unwrap(),
                        ),
                        AlgorithmType::QuickHoaresLast => test_data.jsort().quick().sort(
                            direction,
                            algorithm.details.pivot.unwrap(),
                            algorithm.details.partition.unwrap(),
                        ),
                        AlgorithmType::QuickHoaresMiddle => test_data.jsort().quick().sort(
                            direction,
                            algorithm.details.pivot.unwrap(),
                            algorithm.details.partition.unwrap(),
                        ),
                        AlgorithmType::QuickHoaresRandom => test_data.jsort().quick().sort(
                            direction,
                            algorithm.details.pivot.unwrap(),
                            algorithm.details.partition.unwrap(),
                        ),
                        AlgorithmType::Radix => test_data
                            .jsort()
                            .radix()
                            .sort_by(|item| item.age as usize, direction),
                        AlgorithmType::SelectionStable => {
                            test_data.jsort().selection().stable(direction)
                        }
                        AlgorithmType::SelectionUnstable => {
                            test_data.jsort().selection().unstable(direction)
                        }
                        AlgorithmType::TimSort => test_data.jsort().timsort().sort(direction),
                    }
                }

                let end = if TEST_OUTPUT {
                    random_range(500_000..=2_000_000_000)
                } else {
                    start.elapsed().as_nanos()
                };
                println!("    {}: {}", length.as_str(), format_time(end));

                match length {
                    TestDataLength::Ten => algorithm.ten_average += end,
                    TestDataLength::OneHundred => algorithm.one_hundred_average += end,
                    TestDataLength::OneThousand => algorithm.one_thousand_average += end,
                    TestDataLength::TenThousand => algorithm.ten_thousand_average += end,
                    TestDataLength::OneHundredThousand => {
                        algorithm.one_hundred_thousand_average += end
                    }
                }
            }
        }
    }

    println!("\nFinal Results (Averaged): \n");
    print_averages_md_table(algorithms);
}

fn format_time(value: u128) -> String {
    let ns_in_s = 1_000_000_000;
    let ns_in_ms = 1_000_000;
    if value >= ns_in_s {
        format!("{:.2}s", value as f64 / ns_in_s as f64)
    } else if value >= 10_000 {
        format!("{:.2}ms", value as f64 / ns_in_ms as f64)
    } else {
        format!("{value}ns")
    }
}

fn print_averages_md_table(algorithms: Vec<Algorithm>) {
    let mut algorithm_width = 0;
    for algorithm in &algorithms {
        let size = algorithm.details.algorithm_type.as_str().chars().count();
        if size > algorithm_width {
            algorithm_width = size;
        }
    }
    algorithm_width += 4;
    let size_width = 14;
    println!(
        "|{}|{}|{}|{}|{}|{}|",
        get_content_with_width(algorithm_width, "Algorithm".into()),
        get_content_with_width(size_width, "10".into()),
        get_content_with_width(size_width, "100".into()),
        get_content_with_width(size_width, "1,000".into()),
        get_content_with_width(size_width, "10,000".into()),
        get_content_with_width(size_width, "100,000".into()),
    );
    println!(
        "|{}|{}|{}|{}|{}|{}|",
        "-".repeat(algorithm_width),
        "-".repeat(size_width),
        "-".repeat(size_width),
        "-".repeat(size_width),
        "-".repeat(size_width),
        "-".repeat(size_width),
    );

    for algorithm in algorithms {
        let total_rounds = ROUNDS as u128;
        println!(
            "|{}|{}|{}|{}|{}|{}|",
            get_content_with_width(
                algorithm_width,
                algorithm.details.algorithm_type.as_str().into()
            ),
            get_content_with_width(
                size_width,
                format_time(algorithm.ten_average / total_rounds)
            ),
            get_content_with_width(
                size_width,
                format_time(algorithm.one_hundred_average / total_rounds)
            ),
            get_content_with_width(
                size_width,
                format_time(algorithm.one_thousand_average / total_rounds)
            ),
            get_content_with_width(
                size_width,
                format_time(algorithm.ten_thousand_average / total_rounds)
            ),
            get_content_with_width(
                size_width,
                format_time(algorithm.one_hundred_thousand_average / total_rounds)
            ),
        );
    }
}

fn get_content_with_width(width: usize, content: String) -> String {
    let content_length = content.chars().count();
    let left = (width - content_length) / 2;
    let right = if left + left + content_length != width {
        left + (width - (left + left + content_length))
    } else {
        left
    };
    format!("{}{}{}", " ".repeat(left), content, " ".repeat(right))
}
