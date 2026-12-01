use std::{
    io::Write,
    process::{Command, Stdio},
};

const BINARY: &str = env!("CARGO_BIN_EXE_router-failover-lab");

fn script(commands: &str) -> String {
    let mut child = Command::new(BINARY)
        .args(["--plain", "--delay-ms", "0"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("start lab");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(commands.as_bytes())
        .unwrap();

    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(!text.contains('\x1b'));
    text
}

fn path_lines(output: &str) -> Vec<&str> {
    output
        .lines()
        .filter(|line| line.starts_with("Path "))
        .collect()
}

#[test]
fn interactive_commands_show_cost_changes_isolation_and_reset() {
    let output = script(
        "path r8\ndown R2 R1\npath R8\ndown R1 R3\npath R8\n         down R7 R8\npath R8\ncost R8 R7 4\nup R8 R7\npath R8\n         source r8\npath R1\nreset\npath R8\nquit\n",
    );
    assert_eq!(
        path_lines(&output),
        [
            "Path R1 -> R8 | next R2 | cost 8 | R1>R2>R5>R7>R8",
            "Path R1 -> R8 | next R3 | cost 8 | R1>R3>R5>R7>R8",
            "Path R1 -> R8 | next R4 | cost 11 | R1>R4>R6>R5>R7>R8",
            "Path R1 -> R8 | UNREACHABLE",
            "Path R1 -> R8 | next R4 | cost 12 | R1>R4>R6>R5>R7>R8",
            "Path R8 -> R1 | next R7 | cost 12 | R8>R7>R5>R6>R4>R1",
            "Path R1 -> R8 | next R2 | cost 8 | R1>R2>R5>R7>R8",
        ]
    );
    assert!(output.lines().any(|line| {
        let fields: Vec<_> = line.split('|').map(str::trim).collect();
        fields.len() == 3
            && fields[0] == "R8 *"
            && fields[1].ends_with("R1>R2>R5>R7>R8")
            && fields[2].ends_with("R1>R3>R5>R7>R8")
    }));
    assert!(output.contains("BEFORE (R8)"));
    assert!(output.contains("R7-R8 DOWN 4"));
    assert!(output.contains("R7-R8 UP (cost 4)"));
    assert!(output.contains("RECENT EVENTS"));
}

#[test]
fn invalid_input_keeps_session_usable() {
    let output = script(
        "cost R1 R2 0\ncost R1 R2 -2\ncost R1 R2 4294967296\n         down R2 R2\ndown R1 R8\nup R1 R2\nsource R9\npath R8\n",
    );
    assert_eq!(output.matches("Cost must be an integer").count(), 3);
    assert!(output.contains("two different routers"));
    assert!(output.contains("no link R1-R8"));
    assert!(output.contains("R1-R2 is already UP"));
    assert!(output.contains("Unknown router"));
    assert_eq!(
        path_lines(&output),
        ["Path R1 -> R8 | next R2 | cost 8 | R1>R2>R5>R7>R8"]
    );
}

#[test]
fn demo_shows_every_step_and_returns_to_baseline() {
    let output = Command::new(BINARY)
        .args(["--demo", "--plain", "--delay-ms", "0"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(
        path_lines(&text),
        [
            "Path R1 -> R8 | next R2 | cost 8 | R1>R2>R5>R7>R8",
            "Path R1 -> R8 | next R3 | cost 8 | R1>R3>R5>R7>R8",
            "Path R1 -> R8 | next R4 | cost 11 | R1>R4>R6>R5>R7>R8",
            "Path R1 -> R8 | UNREACHABLE",
            "Path R1 -> R8 | UNREACHABLE",
            "Path R1 -> R8 | next R4 | cost 12 | R1>R4>R6>R5>R7>R8",
            "Path R1 -> R8 | next R3 | cost 9 | R1>R3>R5>R7>R8",
            "Path R1 -> R8 | next R2 | cost 9 | R1>R2>R5>R7>R8",
            "Path R1 -> R8 | next R2 | cost 8 | R1>R2>R5>R7>R8",
        ]
    );
    assert!(text.contains("DEMO 9/9"));
    assert!(!text.contains('\x1b'));
}

#[test]
fn interactive_demo_preserves_the_working_topology_and_source() {
    let output = script("source R8\ndown R7 R8\ndemo\npath R1\nquit\n");
    assert!(output.contains("DEMO 9/9"));
    assert!(output.contains("Demo complete. Interactive session resumed."));
    assert_eq!(
        path_lines(&output).last(),
        Some(&"Path R8 -> R1 | UNREACHABLE")
    );
}
