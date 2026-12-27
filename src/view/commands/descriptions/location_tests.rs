//! Which executables read an editable `command-palette.toml` instead of the bundled one.
use super::tests::{Work, activity, both};
use super::*;

#[test]
fn external_location_exists_only_for_executables_under_the_project_target() {
    let project = Path::new("X:/source/editor");
    for executable in [
        "X:/source/editor/target/debug/editor.exe",
        "X:/source/editor/target/release/editor.exe",
        "X:/source/editor/target/debug/deps/editor-test.exe",
    ] {
        assert_eq!(
            source_path(Path::new(executable), project),
            Some(project.join("config/command-palette.toml"))
        );
    }
    for executable in [
        "X:/portable/editor.exe",
        "X:/source/editor/editor.exe",
        "X:/source/editor/target-other/editor.exe",
    ] {
        assert_eq!(source_path(Path::new(executable), project), None);
    }
}

#[test]
fn a_definition_file_beside_a_portable_executable_is_not_read() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("project");
    let portable = dir.path().join("portable");
    std::fs::create_dir_all(&portable).unwrap();
    let executable = portable.join("editor.exe");
    let neighbor = portable.join("command-palette.toml");
    let reads = activity()[Work::Read as usize];
    let named = format!(
        "[[command]]\nids = [\"file.open\"]\nname = {}\n",
        both("隣")
    );
    for text in ["broken", &named] {
        std::fs::write(&neighbor, text).unwrap();
        let mut catalog = Catalog::default();
        let mut error = None;
        catalog.load(source_path(&executable, &project), &mut error);
        assert!(error.is_none(), "{error:?}");
        assert_eq!(catalog.entries, bundled());
    }
    assert_eq!(activity()[Work::Read as usize], reads);
}
