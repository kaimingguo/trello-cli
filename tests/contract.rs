//! The 1.0 command-line contract (README.md, "Stability").
//!
//! `tests/contract/commands.txt` lists every command, alias, positional
//! argument, and flag with its value form. A rename or removal shows up as
//! a diff of that file, so it cannot happen by accident. After an intended
//! change, rewrite it with `TRELLO_UPDATE_FIXTURES=1 cargo test --test
//! contract` and review the diff.
#![cfg_attr(not(feature = "skills"), allow(dead_code, unused_imports))]

use std::fmt::Write as _;
use std::path::Path;

use clap::{Arg, ArgAction, Command, CommandFactory};
use trello_wrapper::{api, cli::Cli};

const GOLDEN: &str = "tests/contract/commands.txt";

// The golden file describes the default build, which includes `skill`.
#[cfg(feature = "skills")]
#[test]
fn the_command_surface_matches_the_contract() {
    let mut root = api::augment(Cli::command());
    root.build();
    let mut text = String::new();
    describe(&root, &mut Vec::new(), &mut text);

    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(GOLDEN);
    let update = std::env::var_os("TRELLO_UPDATE_FIXTURES").is_some_and(|value| value == "1");
    if update {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &text).unwrap();
        return;
    }
    let golden = std::fs::read_to_string(&path).unwrap_or_default();
    if golden.replace("\r\n", "\n") != text {
        let first = golden
            .lines()
            .zip(text.lines())
            .position(|(old, new)| old != new)
            .unwrap_or_else(|| golden.lines().count().min(text.lines().count()));
        panic!(
            "the command surface differs from {GOLDEN} at line {} \
             (TRELLO_UPDATE_FIXTURES=1 rewrites it):\n  golden: {:?}\n  actual: {:?}",
            first + 1,
            golden.lines().nth(first),
            text.lines().nth(first),
        );
    }
}

fn describe(command: &Command, path: &mut Vec<String>, out: &mut String) {
    if command.get_name() == "help" {
        return;
    }
    path.push(command.get_name().to_string());
    let _ = write!(out, "{}", path.join(" "));
    if command.is_hide_set() {
        out.push_str(" (hidden)");
    }
    let aliases: Vec<&str> = command.get_visible_aliases().collect();
    if !aliases.is_empty() {
        let _ = write!(out, " (alias: {})", aliases.join(", "));
    }
    out.push('\n');
    let is_root = path.len() == 1;
    for arg in command.get_positionals() {
        let _ = writeln!(out, "  {}", positional(arg));
    }
    let mut flags: Vec<&Arg> = command
        .get_arguments()
        .filter(|arg| !arg.is_positional())
        .filter(|arg| is_root || !arg.is_global_set())
        .filter(|arg| !matches!(arg.get_id().as_str(), "help" | "version"))
        .collect();
    flags.sort_by_key(|arg| arg.get_long().unwrap_or_default().to_string());
    for arg in flags {
        let _ = writeln!(out, "  {}", flag(arg));
    }
    let mut subcommands: Vec<&Command> = command.get_subcommands().collect();
    subcommands.sort_by_key(|sub| sub.get_name().to_string());
    for sub in subcommands {
        describe(sub, path, out);
    }
    path.pop();
}

fn positional(arg: &Arg) -> String {
    let name = value_names(arg);
    let many = matches!(arg.get_action(), ArgAction::Append);
    let shown = if many { format!("{name}...") } else { name };
    let shown = if arg.is_required_set() {
        format!("<{shown}>")
    } else {
        format!("[{shown}]")
    };
    format!("{shown}{}", values(arg))
}

fn flag(arg: &Arg) -> String {
    let mut text = String::new();
    if let Some(short) = arg.get_short() {
        let _ = write!(text, "-{short}, ");
    }
    let _ = write!(text, "--{}", arg.get_long().unwrap_or_default());
    match arg.get_action() {
        ArgAction::SetTrue | ArgAction::SetFalse | ArgAction::Count => {}
        action => {
            let _ = write!(text, " <{}>", value_names(arg));
            if matches!(action, ArgAction::Append) {
                text.push_str(" (repeatable)");
            }
        }
    }
    if arg.is_required_set() {
        text.push_str(" (required)");
    }
    if arg.is_hide_set() {
        text.push_str(" (hidden)");
    }
    if let Some(aliases) = arg.get_visible_aliases() {
        let _ = write!(text, " (alias: --{})", aliases.join(", --"));
    }
    text + &values(arg)
}

fn value_names(arg: &Arg) -> String {
    match arg.get_value_names() {
        Some(names) => names
            .iter()
            .map(|name| name.as_str())
            .collect::<Vec<_>>()
            .join(" "),
        None => arg.get_id().as_str().to_uppercase(),
    }
}

/// Enumerated values the parser enforces, such as output formats.
fn values(arg: &Arg) -> String {
    let values: Vec<String> = arg
        .get_possible_values()
        .iter()
        .filter(|value| !value.is_hide_set())
        .map(|value| value.get_name().to_string())
        .collect();
    if values.is_empty() || values == ["true", "false"] {
        String::new()
    } else {
        format!(" [{}]", values.join(", "))
    }
}

/// The CLI's own results keep these exact fields and values (README.md,
/// "Stability"). Adding a field is allowed: add it here and to the README.
mod results {
    use serde::Serialize;
    use serde_json::{Value, json};
    use trello_wrapper::commands::auth::{
        LoginResult, LogoutResult, SaveStatus, SignInMethod, State, StatusResult,
    };
    use trello_wrapper::commands::profile::{ProfileListEntry, ProfileResult, ProfileStatus};
    use trello_wrapper::credentials::Source;
    use trello_wrapper::plan::{ActionPlan, HttpPlan, Pagination, PlanBody, PlanKind, PlanParam};

    fn value(result: impl Serialize) -> Value {
        serde_json::to_value(result).unwrap()
    }

    fn each<T: Serialize>(items: impl IntoIterator<Item = T>) -> Vec<Value> {
        items.into_iter().map(value).collect()
    }

    #[test]
    fn auth_results() {
        assert_eq!(
            value(LoginResult {
                profile: "default".into(),
                method: SignInMethod::Browser,
                status: SaveStatus::Saved,
                member_id: "m1".into(),
            }),
            json!({"profile": "default", "method": "browser", "status": "saved", "member_id": "m1"})
        );
        assert_eq!(
            each([SignInMethod::Browser, SignInMethod::Token]),
            [json!("browser"), json!("token")]
        );
        assert_eq!(
            value(StatusResult {
                profile: "default".into(),
                key_source: Source::Env,
                token_source: Source::Profile,
                state: State::Verified,
            }),
            json!({"profile": "default", "key_source": "env", "token_source": "profile", "state": "verified"})
        );
        assert_eq!(
            each([Source::Env, Source::Profile, Source::Missing]),
            [json!("env"), json!("profile"), json!("missing")]
        );
        assert_eq!(
            each([State::Missing, State::Present, State::Verified]),
            [json!("missing"), json!("present"), json!("verified")]
        );
        assert_eq!(
            value(LogoutResult {
                profile: "default".into(),
                removed: true,
                revoked: false,
            }),
            json!({"profile": "default", "removed": true, "revoked": false})
        );
    }

    #[test]
    fn profile_results() {
        assert_eq!(
            value(ProfileResult {
                profile: "work".into(),
                status: ProfileStatus::Saved,
            }),
            json!({"profile": "work", "status": "saved"})
        );
        assert_eq!(
            each([
                ProfileStatus::Saved,
                ProfileStatus::Deleted,
                ProfileStatus::Unchanged
            ]),
            [json!("saved"), json!("deleted"), json!("unchanged")]
        );
        assert_eq!(
            value(ProfileListEntry {
                profile: "work".into(),
                api_key_configured: true,
                output: None,
            }),
            json!({"profile": "work", "api_key_configured": true, "output": null})
        );
    }

    #[test]
    fn dry_run_plans() {
        assert_eq!(
            value(HttpPlan {
                dry_run: true,
                kind: PlanKind::Http,
                command: "cards create".into(),
                steps: vec!["step".into()],
                method: "POST".into(),
                path: "/1/cards".into(),
                params: vec![PlanParam {
                    name: "idList".into(),
                    value: "L1".into(),
                }],
                body: Some(PlanBody {
                    mode: "json".into(),
                    media_type: Some("application/json".into()),
                    files: vec!["-".into()],
                }),
                auth_required: true,
                pagination: Pagination::All,
                download: None,
            }),
            json!({
                "dry_run": true, "kind": "http", "command": "cards create",
                "steps": ["step"], "method": "POST", "path": "/1/cards",
                "params": [{"name": "idList", "value": "L1"}],
                "body": {"mode": "json", "media_type": "application/json", "files": ["-"]},
                "auth_required": true, "pagination": "all", "download": null
            })
        );
        assert_eq!(
            each([Pagination::Single, Pagination::All]),
            [json!("single"), json!("all")]
        );
        assert_eq!(
            each([
                PlanKind::Http,
                PlanKind::Auth,
                PlanKind::Profile,
                PlanKind::Skill
            ]),
            [
                json!("http"),
                json!("auth"),
                json!("profile"),
                json!("skill")
            ]
        );
        assert_eq!(
            value(ActionPlan {
                dry_run: true,
                kind: PlanKind::Profile,
                command: "profile list".into(),
                steps: Vec::new(),
                profile: None,
                action: "list".into(),
            }),
            json!({
                "dry_run": true, "kind": "profile", "command": "profile list",
                "steps": [], "profile": null, "action": "list"
            })
        );
    }

    #[cfg(feature = "skills")]
    #[test]
    fn skill_results() {
        use trello_wrapper::skill::{InstallStatus, Installed, PlanStatus, SkillPlan};

        assert_eq!(
            value(Installed {
                agent: "codex".into(),
                destination: "/home/a/.agents/skills/trello/SKILL.md".into(),
                status: InstallStatus::Installed,
            }),
            json!({
                "agent": "codex",
                "destination": "/home/a/.agents/skills/trello/SKILL.md",
                "status": "installed"
            })
        );
        assert_eq!(
            each([InstallStatus::Installed, InstallStatus::Unchanged]),
            [json!("installed"), json!("unchanged")]
        );
        assert_eq!(
            value(SkillPlan {
                dry_run: true,
                kind: PlanKind::Skill,
                command: "skill install".into(),
                steps: Vec::new(),
                agent: "codex".into(),
                destination: "D".into(),
                status: PlanStatus::Reuse,
            }),
            json!({
                "dry_run": true, "kind": "skill", "command": "skill install",
                "steps": [], "agent": "codex", "destination": "D", "status": "reuse"
            })
        );
        assert_eq!(
            each([PlanStatus::Create, PlanStatus::Reuse, PlanStatus::Conflict]),
            [json!("create"), json!("reuse"), json!("conflict")]
        );
    }
}

/// The config file's keys (README.md, "Stability"). A file written by 1.0
/// loads in every 1.x release, and keys from a newer release survive a save.
#[test]
fn the_config_format_round_trips() {
    use trello_wrapper::config::{Config, ConfigStore};
    use trello_wrapper::output::OutputFormat;

    let text = "future = 1\n\n[profiles.work]\napi_key = \"k\"\noutput = \"yaml\"\ntoken_stored = true\nfuture_key = \"kept\"\n";
    let dir = tempfile::tempdir().unwrap();
    let store = ConfigStore::new(dir.path().join("config.toml"));
    std::fs::write(store.path(), text).unwrap();

    let config: Config = store.load().unwrap();
    let work = &config.profiles["work"];
    assert_eq!(work.api_key.as_deref(), Some("k"));
    assert_eq!(work.output, Some(OutputFormat::Yaml));
    assert!(work.token_stored);

    store.save(&config).unwrap();
    let saved: toml::Table =
        toml::from_str(&std::fs::read_to_string(store.path()).unwrap()).unwrap();
    let original: toml::Table = toml::from_str(text).unwrap();
    assert_eq!(saved, original);
}
