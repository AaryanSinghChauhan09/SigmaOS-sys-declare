//! sigma-declare — SigmaOS declarative system spec CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_sys_declare::{SystemSpec, ComponentSpec, diff, apply, validate_spec}`.
//! Current spec persists as JSON under `$XDG_STATE_HOME/sigmaos/sys-declare.json`.

use sigmaos_sys_declare::{apply, diff, validate_spec, Change, ComponentSpec, SystemSpec};
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::exit;

fn state_path() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".local/state");
            p
        });
    base.join("sigmaos/sys-declare.json")
}

fn load() -> SystemSpec {
    if let Ok(text) = fs::read_to_string(state_path()) {
        if let Ok(s) = serde_json::from_str::<SystemSpec>(&text) {
            return s;
        }
    }
    SystemSpec::new()
}

fn save(s: &SystemSpec) -> Result<(), String> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(s).map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn load_spec_file(path: &str) -> Result<SystemSpec, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    serde_json::from_str::<SystemSpec>(&text).map_err(|e| format!("invalid spec JSON: {e}"))
}

fn describe(c: &Change) -> String {
    match c {
        Change::Install(s) => format!("install {} {}", s.name, s.version),
        Change::Remove(n) => format!("remove {n}"),
        Change::Update { name, desired } => format!("update {name} -> {}", desired.version),
        Change::SetEnabled { name, enabled } => format!("set {name} enabled={enabled}"),
    }
}

fn usage() -> ! {
    eprintln!("usage: sigma-declare <command> [args]");
    eprintln!("commands:");
    eprintln!("  add <name> <version> [enabled] [key=value...]");
    eprintln!("  remove <name>");
    eprintln!("  list");
    eprintln!("  get <name>");
    eprintln!("  validate <name>");
    eprintln!("  diff <desired-spec.json>      show changes needed to reach desired state");
    eprintln!("  apply <desired-spec.json>     apply the diff to current state");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut spec = load();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "add" => {
                if args.len() < 3 {
                    return Err(
                        "usage: sigma-declare add <name> <version> [enabled] [key=value...]".into(),
                    );
                }
                let mut params = BTreeMap::new();
                let mut enabled = true;
                for a in &args[3..] {
                    if a == "enabled" || a == "disabled" {
                        enabled = a == "enabled";
                    } else if let Some((k, v)) = a.split_once('=') {
                        params.insert(k.to_string(), v.to_string());
                    } else {
                        return Err(format!(
                            "invalid arg '{a}' (want enabled|disabled|key=value)"
                        ));
                    }
                }
                let cs = ComponentSpec {
                    name: args[1].clone(),
                    version: args[2].clone(),
                    enabled,
                    params,
                };
                validate_spec(&cs).map_err(|e| e.to_string())?;
                spec.add(cs);
                save(&spec)?;
                println!("added component '{}'", args[1]);
            }
            "remove" => {
                if args.len() != 2 {
                    return Err("usage: sigma-declare remove <name>".into());
                }
                // rebuild without the component
                let mut next = SystemSpec::new();
                let names: Vec<String> = spec
                    .component_names()
                    .iter()
                    .map(|s| s.to_string())
                    .collect();
                for n in names {
                    if n != args[1] {
                        if let Some(c) = spec.get(&n) {
                            next.add(c.clone());
                        }
                    }
                }
                spec = next;
                save(&spec)?;
                println!("removed component '{}'", args[1]);
            }
            "list" => {
                for n in spec.component_names() {
                    let c = spec.get(n).unwrap();
                    println!(
                        "{} {} {}",
                        if c.enabled { "*" } else { " " },
                        c.name,
                        c.version
                    );
                }
            }
            "get" => {
                if args.len() != 2 {
                    return Err("usage: sigma-declare get <name>".into());
                }
                match spec.get(&args[1]) {
                    Some(c) => {
                        println!("name: {}", c.name);
                        println!("version: {}", c.version);
                        println!("enabled: {}", c.enabled);
                        for (k, v) in &c.params {
                            println!("  {k} = {v}");
                        }
                    }
                    None => return Err(format!("component '{}' not found", args[1])),
                }
            }
            "validate" => {
                if args.len() != 2 {
                    return Err("usage: sigma-declare validate <name>".into());
                }
                match spec.get(&args[1]) {
                    Some(c) => {
                        validate_spec(c).map_err(|e| e.to_string())?;
                        println!("valid");
                    }
                    None => return Err(format!("component '{}' not found", args[1])),
                }
            }
            "diff" => {
                if args.len() != 2 {
                    return Err("usage: sigma-declare diff <desired-spec.json>".into());
                }
                let desired = load_spec_file(&args[1])?;
                let plan = diff(&spec, &desired);
                if plan.is_empty() {
                    println!("no changes");
                } else {
                    for c in &plan.changes {
                        println!("{}", describe(c));
                    }
                }
            }
            "apply" => {
                if args.len() != 2 {
                    return Err("usage: sigma-declare apply <desired-spec.json>".into());
                }
                let desired = load_spec_file(&args[1])?;
                let plan = diff(&spec, &desired);
                spec = apply(&spec, &plan);
                save(&spec)?;
                println!("applied {} change(s)", plan.len());
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigma-declare: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
