use matrixr::color::MatrixColor;
use matrixr::config::{BoldMode, StartupAction, parse_args, usage_text};

fn parse_config(args: &[&str]) -> matrixr::config::Config {
    match parse_args(args.iter().map(|arg| arg.to_string())).expect("arguments should parse") {
        StartupAction::Run(config) => config,
        other => panic!("expected run action, got {other:?}"),
    }
}

#[test]
fn parses_compound_flags_and_values() {
    let config = parse_config(&["matrixr", "-DbaL", "-u", "2", "-C", "red"]);
    assert!(config.deep);
    assert!(config.asynchronous);
    assert!(config.lock);
    assert_eq!(config.bold, BoldMode::Random);
    assert_eq!(config.update_delay, 2);
    assert_eq!(config.color, MatrixColor::Red);
}

#[test]
fn n_disables_bold_after_other_bold_flags() {
    let config = parse_config(&["matrixr", "-bBn"]);
    assert_eq!(config.bold, BoldMode::None);
}

#[test]
fn short_and_long_help_options_return_print_usage_action() {
    for option in ["-h", "--help"] {
        let action = parse_args(["matrixr", option]).expect("help should parse");
        assert!(matches!(action, StartupAction::PrintUsage));
    }
}

#[test]
fn invalid_color_returns_error() {
    let result = parse_args(["matrixr", "-C", "orange"]);
    assert!(result.is_err());
}

#[test]
fn usage_distinguishes_animation_speed_from_render_fps() {
    let usage = usage_text("matrixr");

    assert!(usage.contains("Animation speed"));
    assert!(usage.contains("-D / D: Deep mode"));
    assert!(usage.contains("d / f: Decrease / increase render FPS (1 - 120, default 60)"));
    assert!(usage.contains("hold for continuous adjustment"));
    assert!(usage.contains("Changed runtime values appear in the top-right corner"));
}
