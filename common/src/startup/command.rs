//! Which program a startup command starts. Tested by the task manager, where it comes from.

/// The program of a startup command: what is quoted, or up to the first ".exe" that ends a word. None: no full path.
pub fn exe_from_command(cmd: &str) -> Option<String> {
    // Run values (REG_EXPAND_SZ) and task commands arrive with their %VARIABLES% unexpanded
    let c = expand_vars(cmd);
    let c = c.trim();
    let path = if let Some(rest) = c.strip_prefix('"') {
        rest.split('"').next()?.to_string()
    } else {
        let l = c.to_ascii_lowercase();
        let ends = || l.match_indices(".exe").map(|(i, _)| i + 4);
        // the .exe that ends a word: a folder can be called "my.exe.d"
        let end = ends().find(|&e| l[e..].chars().next().is_none_or(char::is_whitespace)).or_else(|| ends().next()).unwrap_or(c.len());
        c[..end].to_string()
    };
    (!path.is_empty() && path.contains('\\')).then_some(path)
}

/// `%NAME%` replaced by the environment variable; an unknown one is left as it is.
fn expand_vars(s: &str) -> String {
    let (mut out, mut rest) = (String::new(), s);
    while let Some((before, after)) = rest.split_once('%') {
        out.push_str(before);
        match after.split_once('%').and_then(|(name, tail)| Some((std::env::var(name).ok()?, tail))) {
            Some((value, tail)) => {
                out.push_str(&value);
                rest = tail;
            }
            None => {
                out.push('%');
                rest = after; // the next % may open a name of its own
            }
        }
    }
    out + rest
}
