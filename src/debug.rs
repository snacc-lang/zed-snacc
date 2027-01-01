//! Turns a task that runs or tests a program into the same under gdb, which Zed has built in.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use zed_extension_api::{
    BuildTaskDefinition, BuildTaskDefinitionTemplatePayload, BuildTaskTemplate, DebugRequest,
    DebugScenario, LaunchRequest, Os, Result, TaskTemplate, current_platform, serde_json,
};

const OUT: &str = "--out";

/// What a task means for the debugger: what to build, and what the program gets.
#[derive(Debug, PartialEq)]
struct Plan<'a> {
    path: &'a str,
    tests: bool,
    args: Vec<&'a str>,
}

/// Reads only the shapes it knows, so that an option never gets lost on the way.
fn plan(args: &[String]) -> Option<Plan<'_>> {
    let [command, path, rest @ ..] = args else {
        return None;
    };
    if path.starts_with('-') {
        return None;
    }
    let rest: Vec<&str> = rest.iter().map(String::as_str).collect();
    let (tests, args) = match (command.as_str(), rest.as_slice()) {
        ("run", _) => (false, rest),
        ("test", []) => (true, vec![]),
        // The test binary takes a part of a name; an exact one needs the file too, which a task has not.
        ("test", ["--only", name] | ["--only", name, "--exact"]) => (true, vec![*name]),
        _ => return None,
    };
    Some(Plan { path, tests, args })
}

pub fn scenario(
    locator: String,
    task: TaskTemplate,
    label: String,
    adapter: String,
) -> Option<DebugScenario> {
    // `snacc build --debug` is for Linux only, and so is what follows for gdb.
    if task.command != "snacc" || adapter != "GDB" || current_platform().0 != Os::Linux {
        return None;
    }
    let plan = plan(&task.args)?;

    let mut hasher = DefaultHasher::new();
    (&label, &task.cwd, plan.path).hash(&mut hasher);
    let out = std::env::current_dir()
        .ok()?
        .join(format!("debug-{:016x}", hasher.finish()));

    let mut args = vec!["build".to_string()];
    if plan.tests {
        args.push("--tests".into());
    }
    args.extend(["--debug", "--set", "debug.variables=1", OUT].map(String::from));
    args.push(out.to_str()?.into());
    args.push(plan.path.into());

    // Zed lays this over the configuration that it makes of `launch`, and fills in its variables.
    let mut config = serde_json::Map::new();
    if !plan.args.is_empty() {
        config.insert("args".into(), plan.args.into());
    }
    if plan.tests {
        // Each test runs in a process of its own.
        let gdb = ["-i=dap", "-iex", "set follow-fork-mode child"];
        config.insert("gdb_args".into(), gdb.as_slice().into());
    }

    Some(DebugScenario {
        adapter,
        label,
        build: Some(BuildTaskDefinition::Template(
            BuildTaskDefinitionTemplatePayload {
                template: BuildTaskTemplate {
                    label: "snacc build for the debugger".into(),
                    command: task.command,
                    args,
                    env: task.env,
                    cwd: task.cwd,
                },
                locator_name: Some(locator),
            },
        )),
        config: serde_json::Value::Object(config).to_string(),
        tcp_connection: None,
    })
}

pub fn launch(build: TaskTemplate) -> Result<DebugRequest> {
    let program = build
        .args
        .iter()
        .skip_while(|arg| *arg != OUT)
        .nth(1)
        .ok_or_else(|| format!("the build has no {OUT}: {:?}", build.args))?;
    Ok(DebugRequest::Launch(LaunchRequest {
        program: program.clone(),
        cwd: build.cwd,
        args: vec![],
        envs: build.env,
    }))
}

#[cfg(test)]
mod tests {
    use super::{Plan, plan};

    fn read(args: &[&str]) -> Option<(bool, Vec<String>)> {
        let args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
        plan(&args).map(|Plan { tests, args, .. }| {
            (tests, args.iter().map(|arg| arg.to_string()).collect())
        })
    }

    #[test]
    fn tasks_are_read() {
        assert_eq!(read(&["run", "a.sn", "x"]), Some((false, vec!["x".into()])));
        assert_eq!(
            read(&["test", "a.sn", "--only", "it holds", "--exact"]),
            Some((true, vec!["it holds".into()]))
        );
    }

    #[test]
    fn what_is_not_understood_is_left_alone() {
        assert_eq!(read(&["build", "a.sn"]), None);
        assert_eq!(read(&["run", "--set", "inline=0", "a.sn"]), None);
        assert_eq!(read(&["test", "a.sn", "--coverage"]), None);
    }
}
