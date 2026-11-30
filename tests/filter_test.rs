use ntop::config::Config;
use ntop::process::{FrameworkKind, ProcessInfo, Runtime};
use ntop::tui::app::App;

#[test]
fn test_matches_filter_empty_matches_all() {
    let p = ProcessInfo::new(1, "anything");
    assert!(App::matches_filter(&p, ""));
}

#[test]
fn test_matches_filter_name_case_insensitive() {
    let p = ProcessInfo::new(1, "Node");
    assert!(App::matches_filter(&p, "node"));
    assert!(App::matches_filter(&p, "NODE"));
    assert!(App::matches_filter(&p, "NoDe"));
}

#[test]
fn test_matches_filter_command_case_insensitive() {
    let mut p = ProcessInfo::new(1, "node");
    p.command = "node /Path/To/Next-Server".to_string();
    assert!(App::matches_filter(&p, "next-server"));
    assert!(App::matches_filter(&p, "NEXT-SERVER"));
    assert!(App::matches_filter(&p, "path"));
    assert!(App::matches_filter(&p, "PATH"));
    assert!(!App::matches_filter(&p, "express"));
}

#[test]
fn test_matches_filter_framework_case_insensitive() {
    let mut p = ProcessInfo::new(1, "node");
    p.framework = FrameworkKind::NextJs;
    assert!(App::matches_filter(&p, "next.js"));
    assert!(App::matches_filter(&p, "NEXT.JS"));
    assert!(App::matches_filter(&p, "Next.JS"));
}

#[test]
fn test_matches_filter_pid_substring() {
    let p = ProcessInfo::new(12345, "node");
    assert!(App::matches_filter(&p, "1234"));
    assert!(App::matches_filter(&p, "12345"));
    assert!(!App::matches_filter(&p, "99999"));
}

#[test]
fn test_matches_filter_ports_substring() {
    let mut p = ProcessInfo::new(1, "node");
    p.ports = vec![3000, 8080];
    assert!(App::matches_filter(&p, "3000"));
    assert!(App::matches_filter(&p, "8080"));
    assert!(App::matches_filter(&p, "300"));
    assert!(!App::matches_filter(&p, "9999"));
}

#[test]
fn test_matches_filter_no_match() {
    let mut p = ProcessInfo::new(1, "node");
    p.command = "node server.js".to_string();
    p.framework = FrameworkKind::Generic;
    assert!(!App::matches_filter(&p, "next"));
    assert!(!App::matches_filter(&p, "nuxt"));
    assert!(!App::matches_filter(&p, "9999"));
}

fn server(pid: u32, name: &str, runtime: Option<Runtime>) -> ProcessInfo {
    let mut p = ProcessInfo::new(pid, name);
    p.runtime = runtime;
    p
}

#[test]
fn test_matches_filter_runtime() {
    let mut p = ProcessInfo::new(1, "uvicorn");
    p.runtime = Some(Runtime::Python);
    assert!(App::matches_filter(&p, "python"));
    assert!(App::matches_filter(&p, "PYTHON"));
    assert!(!App::matches_filter(&p, "java"));
}

#[test]
fn test_node_only_toggle_hides_other_runtimes() {
    let mut app = App::new(Config::default());
    app.update_processes(vec![
        server(1, "node", Some(Runtime::Node)),
        server(2, "uvicorn", Some(Runtime::Python)),
        server(3, "java", Some(Runtime::Java)),
        server(4, "launchd", None), // tree-context parent
        server(5, "deno", Some(Runtime::Deno)),
    ]);

    // Default: all rows visible.
    assert_eq!(app.flat_list.len(), 5);

    // Node-only: strictly Node servers + tree parents remain;
    // Python/Java/Deno hidden (Deno is a separate runtime).
    app.toggle_node_only();
    assert!(app.node_only);
    let pids: Vec<u32> = app.flat_list.iter().map(|(p, _)| p.pid).collect();
    assert!(pids.contains(&1)); // node
    assert!(pids.contains(&4)); // tree parent
    assert!(!pids.contains(&2)); // python hidden
    assert!(!pids.contains(&3)); // java hidden
    assert!(!pids.contains(&5)); // deno hidden (separate runtime)

    // Toggling off restores everything.
    app.toggle_node_only();
    assert!(!app.node_only);
    assert_eq!(app.flat_list.len(), 5);
}

fn flat_pids(app: &App) -> Vec<u32> {
    app.flat_list.iter().map(|(p, _)| p.pid).collect()
}

#[test]
fn test_reverse_sort_reorders_immediately() {
    let mut app = App::new(Config::default());
    app.update_processes(vec![
        server(30, "c", Some(Runtime::Node)),
        server(10, "a", Some(Runtime::Node)),
        server(20, "b", Some(Runtime::Node)),
    ]);
    assert_eq!(flat_pids(&app), vec![10, 20, 30]);

    // No rescan in between: the view must reflect the new direction now.
    app.reverse_sort();
    assert!(!app.sort_ascending);
    assert_eq!(flat_pids(&app), vec![30, 20, 10]);

    app.reverse_sort();
    assert_eq!(flat_pids(&app), vec![10, 20, 30]);
}

#[test]
fn test_toggle_sort_reorders_immediately() {
    let mut app = App::new(Config::default());
    // PID order and name order disagree.
    app.update_processes(vec![
        server(1, "zeta", Some(Runtime::Node)),
        server(2, "alpha", Some(Runtime::Node)),
        server(3, "mid", Some(Runtime::Node)),
    ]);
    assert_eq!(flat_pids(&app), vec![1, 2, 3]);

    // Pid -> Name, ascending, applied without a rescan.
    app.toggle_sort();
    assert!(app.sort_ascending);
    assert_eq!(flat_pids(&app), vec![2, 3, 1]);

    // Then reverse the new column.
    app.reverse_sort();
    assert_eq!(flat_pids(&app), vec![1, 3, 2]);
}
