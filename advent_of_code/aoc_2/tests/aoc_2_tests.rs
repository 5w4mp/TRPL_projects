use aoc_2::Color;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

fn distance_for_program(program: &str) -> u64 {
    let parsed = Color::parser(program);
    Color::total_distance(&parsed)
}

#[test]
fn sample_obbvb_distance_is_16() {
    assert_eq!(distance_for_program("obbvb"), 16);
}

#[test]
fn sample_roygbv_distance_is_11() {
    assert_eq!(distance_for_program("roygbv"), 11);
}

#[test]
fn sample_vbgyor_distance_is_30() {
    assert_eq!(distance_for_program("vbgyor"), 30);
}

#[test]
fn sample_vvvvvv_distance_is_35() {
    assert_eq!(distance_for_program("vvvvvv"), 35);
}

#[test]
fn parser_ignores_newlines_and_unknown_chars() {
    let parsed = Color::parser("r o\ny\r\ng!b?v");
    assert_eq!(
        parsed,
        vec![
            Color::Red,
            Color::Orange,
            Color::Yellow,
            Color::Green,
            Color::Blue,
            Color::Violet,
        ]
    );
}

#[test]
fn empty_program_has_zero_distance() {
    assert_eq!(distance_for_program(""), 0);
    assert_eq!(distance_for_program("   \n\t  "), 0);
}

#[test]
fn distance_to_handles_forward_wrap_and_same_color() {
    // Forward in cycle: Red (0) -> Green (3) = 3
    assert_eq!(Color::Red.distance_to(Color::Green), 3);
    // Wrap around cycle: Blue (4) -> Orange (1) = (6 - 4) + 1 = 3
    assert_eq!(Color::Blue.distance_to(Color::Orange), 3);
    // Same color: Violet (5) -> Violet (5) = 6
    assert_eq!(Color::Violet.distance_to(Color::Violet), 6);
}