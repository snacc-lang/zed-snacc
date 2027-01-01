use zed_extension_api::{Command, Result, Worktree, settings::LspSettings};

const MISSING: &str = "snacc is not on your PATH. Get it at https://snacc.bar/manual/docs/start, \
    or write where it is into the setting lsp.snacc.binary.path, then restart the language server.";

/// `snacc lsp`, with what the settings say in front of what is found.
pub fn command(server: &str, worktree: &Worktree) -> Result<Command> {
    let binary = LspSettings::for_worktree(server, worktree)?.binary;
    let (path, args, extra) = match binary {
        Some(set) => (set.path, set.arguments, set.env),
        None => (None, None, None),
    };
    let mut env = worktree.shell_env();
    let path = match path {
        Some(written) => expand(written, &env)?,
        None => worktree.which("snacc").ok_or(MISSING)?,
    };
    env.extend(extra.into_iter().flatten());
    Ok(Command {
        command: path,
        args: args.unwrap_or_else(|| vec!["lsp".into()]),
        env,
    })
}

/// Zed starts the path as written, so `~/` is filled in here.
fn expand(path: String, env: &[(String, String)]) -> Result<String> {
    let Some(rest) = path.strip_prefix("~/") else {
        return Ok(path);
    };
    let (_, home) = env
        .iter()
        .find(|(name, _)| name == "HOME")
        .ok_or_else(|| format!("{path} starts with ~/, and HOME is not set"))?;
    Ok(format!("{home}/{rest}"))
}

#[cfg(test)]
mod tests {
    use super::expand;

    #[test]
    fn home_is_filled_in() {
        let env = [("HOME".to_string(), "/home/a".to_string())];
        assert_eq!(
            expand("~/bin/snacc".into(), &env).unwrap(),
            "/home/a/bin/snacc"
        );
        assert_eq!(expand("/opt/snacc".into(), &[]).unwrap(), "/opt/snacc");
        assert!(expand("~/snacc".into(), &[]).is_err());
    }
}
