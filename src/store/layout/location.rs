//! Source checkout builds edit the files in the checkout; distributed executables use a
//! manually placed file.
use std::path::{Path, PathBuf};

/// `project` when `executable` was built in it.
fn built_in(executable: &Path, project: &Path) -> Option<PathBuf> {
    executable
        .starts_with(project.join("target"))
        .then(|| project.to_owned())
}

/// The source checkout the running exe was built in, if any.
pub(super) fn checkout() -> Option<PathBuf> {
    let project = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let project = project.canonicalize().unwrap_or(project);
    let executable = std::env::current_exe().ok()?;
    let executable = executable.canonicalize().unwrap_or(executable);
    built_in(&executable, &project)
}

pub(crate) fn path(local: &Path) -> PathBuf {
    match checkout() {
        Some(project) => project.join("config/layout.toml"),
        None => local.join("layout.toml"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_and_release_in_the_checkout_use_source_independent_of_working_directory() {
        let project = Path::new("X:/project");
        for profile in ["debug", "release"] {
            assert_eq!(
                built_in(&project.join(format!("target/{profile}/app.exe")), project),
                Some(project.to_owned())
            );
        }
        assert_eq!(
            built_in(Path::new("X:/distribution/app.exe"), project),
            None
        );
        assert_eq!(
            built_in(Path::new("X:/project/target-other/app.exe"), project),
            None
        );
    }
}
