//! Oxyplore was called rustyfiles until 1.4. What the old name left behind and is taken over at start: the environment variables
//! test copies and scripts set (`RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_MULTI_INSTANCE`...) and the settings folder.

use std::path::Path;

const OLD_PREFIX: &str = "RUSTYFILES_";
const NEW_PREFIX: &str = "OXYPLORE_";

/// Every `RUSTYFILES_X` the process was started with also becomes `OXYPLORE_X`, unless that one is set. Called first thing in
/// `main`, before any thread runs (changing the environment is only sound then); the processes started later (DirectLook, the
/// dock) inherit both names.
pub fn adopt_old_environment() {
    for (new, value) in renamed(std::env::vars_os().filter_map(|(k, v)| Some((k.into_string().ok()?, v)))) {
        if std::env::var_os(&new).is_none() {
            // SAFETY: called at the start of main, while this is the only thread
            unsafe { std::env::set_var(new, value) };
        }
    }
}

/// The new name of each old variable.
fn renamed<V>(vars: impl Iterator<Item = (String, V)>) -> Vec<(String, V)> {
    vars.filter_map(|(k, v)| Some((format!("{NEW_PREFIX}{}", k.strip_prefix(OLD_PREFIX)?), v))).collect()
}

/// rustyfiles' settings (`%APPDATA%\rustyfiles`) copied to Oxyplore's folder the first time Oxyplore starts without one. Copied,
/// not moved: an installed rustyfiles goes on working until the user removes it. A test copy (`OXYPLORE_CONFIG_DIR`) and the
/// portable copy (its own `data` folder, whose name did not change) are left alone.
pub fn copy_old_settings() {
    if std::env::var_os("OXYPLORE_CONFIG_DIR").is_some() || rf_win::portable::data_dir().is_some() {
        return;
    }
    if let Some(base) = dirs::config_dir()
        && copy_settings(&base.join("rustyfiles"), &base.join("oxyplore"))
    {
        log::warn!("the settings of rustyfiles were copied to {}", base.join("oxyplore").display());
    }
}

/// Copies `old` to `new` when `new` does not exist yet. The copy is made beside and renamed at the end, so one cut short is never
/// taken for the settings (two processes starting together: the second one's rename fails and its copy goes).
fn copy_settings(old: &Path, new: &Path) -> bool {
    if new.exists() || !old.is_dir() {
        return false;
    }
    let part = new.with_extension(format!("copying-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&part);
    let done = copy_tree(old, &part).and_then(|()| std::fs::rename(&part, new));
    if done.is_err() {
        let _ = std::fs::remove_dir_all(&part);
    }
    done.is_ok()
}

fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from)? {
        let e = e?;
        let kind = e.file_type()?;
        if kind.is_dir() {
            copy_tree(&e.path(), &to.join(e.file_name()))?;
        } else if kind.is_file() {
            std::fs::copy(e.path(), to.join(e.file_name()))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_old_variables_get_the_new_name_and_the_others_are_left_out() {
        let vars = [("RUSTYFILES_CONFIG_DIR", 1), ("RUSTYFILES_MULTI_INSTANCE", 2), ("PATH", 3), ("XRUSTYFILES_A", 4)];
        let got = renamed(vars.into_iter().map(|(k, v)| (k.to_string(), v)));
        assert_eq!(got, [("OXYPLORE_CONFIG_DIR".to_string(), 1), ("OXYPLORE_MULTI_INSTANCE".to_string(), 2)]);
    }

    #[test]
    fn the_settings_are_copied_once_and_whole() {
        let root = std::env::temp_dir().join(format!("oxy-legacy-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (old, new) = (root.join("rustyfiles"), root.join("oxyplore"));
        std::fs::create_dir_all(old.join("layouts")).unwrap();
        std::fs::write(old.join("settings.toml"), "theme = \"dark\"\n").unwrap();
        std::fs::write(old.join("layouts").join("a.json"), "{}").unwrap();
        assert!(copy_settings(&old, &new));
        assert_eq!(std::fs::read_to_string(new.join("settings.toml")).unwrap(), "theme = \"dark\"\n");
        assert!(new.join("layouts").join("a.json").is_file());
        assert!(old.join("settings.toml").is_file(), "the old folder stays for an installed rustyfiles");
        // a second start: Oxyplore's own settings are never replaced
        std::fs::write(new.join("settings.toml"), "theme = \"light\"\n").unwrap();
        assert!(!copy_settings(&old, &new));
        assert_eq!(std::fs::read_to_string(new.join("settings.toml")).unwrap(), "theme = \"light\"\n");
        // nothing to copy from
        assert!(!copy_settings(&root.join("none"), &root.join("other")));
        assert!(!root.join("other").exists());
        let _ = std::fs::remove_dir_all(&root);
    }
}
