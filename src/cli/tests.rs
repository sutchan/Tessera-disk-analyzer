use super::*;

#[test]
fn interrupted_scan_reports_130() {
    // A cancelled scan still exports partial reports, so the exit code is the
    // only signal a script gets that the figures are incomplete.
    assert_eq!(run::exit_code(false), 0);
    assert_eq!(run::exit_code(true), 130);
}

fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn no_arguments_opens_gui() {
    assert_eq!(
        parse(args(&[])),
        Ok(Command::Gui {
            path: None,
            shot: None,
            views: 1
        })
    );
}

#[test]
fn bare_path_opens_gui_there() {
    match parse(args(&["/tmp"])).unwrap() {
        Command::Gui { path, shot, .. } => {
            assert_eq!(path, Some(PathBuf::from("/tmp")));
            assert_eq!(shot, None);
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn shot_flag_is_parsed() {
    match parse(args(&["--shot", "preview.png", "/tmp"])).unwrap() {
        Command::Gui { path, shot, .. } => {
            assert_eq!(path, Some(PathBuf::from("/tmp")));
            assert_eq!(shot, Some(PathBuf::from("preview.png")));
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn views_flag_is_clamped() {
    match parse(args(&["--views", "4", "/tmp"])).unwrap() {
        Command::Gui { views, .. } => assert_eq!(views, 4),
        other => panic!("unexpected {other:?}"),
    }
    match parse(args(&["--views", "9", "/tmp"])).unwrap() {
        Command::Gui { views, .. } => assert_eq!(views, 4),
        other => panic!("unexpected {other:?}"),
    }
    assert!(parse(args(&["--views", "two"])).is_err());
}

#[test]
fn scan_parses_options() {
    let command = parse(args(&[
        "scan",
        "/var",
        "--json",
        "out.json",
        "--top",
        "50",
        "--min-size",
        "10mb",
    ]))
    .unwrap();
    match command {
        Command::Scan(request) => {
            assert_eq!(request.opts.root, PathBuf::from("/var"));
            assert_eq!(request.json, Some(PathBuf::from("out.json")));
            assert_eq!(request.top, 50);
            assert_eq!(request.min_size, 10 * 1024 * 1024);
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn scan_requires_a_path() {
    assert!(parse(args(&["scan"])).is_err());
}

#[test]
fn scan_rejects_unknown_options() {
    assert!(parse(args(&["scan", "/tmp", "--wat"]))
        .unwrap_err()
        .contains("unknown option"));
}

#[test]
fn missing_option_value_is_reported() {
    assert!(parse(args(&["scan", "/tmp", "--top"]))
        .unwrap_err()
        .contains("--top needs a value"));
}

#[test]
fn an_option_cannot_be_consumed_as_another_options_value() {
    assert!(parse(args(&["scan", "/tmp", "--json", "--csv"]))
        .unwrap_err()
        .contains("--json needs a value"));
    assert!(parse(args(&["--shot", "--views", "2"]))
        .unwrap_err()
        .contains("--shot needs a value"));
}

#[test]
fn cancelled_scan_still_exports_a_partial_tree() {
    // Mirrors the CLI interrupt path: flipping the flag then joining produces
    // a `cancelled` tree that the report writers can consume.
    let root = std::env::temp_dir().join(format!("tessera-cli-cancel-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&root);
    std::fs::write(root.join("payload.txt"), b"x".repeat(4096)).unwrap();

    let mut opts = tessera::scanner::ScanOptions::new(&root);
    opts.threads = Some(1);
    let scanner = tessera::scanner::Scanner::start(opts).unwrap();
    scanner.cancel();
    let result = scanner.join().expect("cancelled scan yields a result");
    assert!(result.tree.cancelled, "tree must be marked cancelled");

    let json = root.join("partial.json");
    tessera::export::write_json(
        &result.tree,
        &json,
        tessera::export::ExportOptions::default(),
    )
    .unwrap();
    let text = std::fs::read_to_string(&json).unwrap();
    assert!(text.contains("\"cancelled\": true"));
    let _ = std::fs::remove_dir_all(&root);
}
