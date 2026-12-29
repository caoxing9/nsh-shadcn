use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

fn rust_files(directory: &Path) -> Vec<PathBuf> {
    fs::read_dir(directory)
        .expect("a source directory")
        .map(|entry| entry.expect("an entry").path())
        .flat_map(|path| {
            if path.is_dir() {
                rust_files(&path)
            } else {
                vec![path]
            }
        })
        .collect()
}

fn components_in(source: &str) -> Vec<String> {
    source
        .lines()
        .skip_while(|line| *line != "#[component]")
        .scan(false, |pending, line| {
            *pending |= line == "#[component]";
            let name = line
                .strip_prefix("pub fn ")
                .filter(|_| *pending)
                .and_then(|rest| rest.split(['(', '<']).next());
            *pending &= name.is_none();
            Some(name.map(str::to_owned))
        })
        .flatten()
        .collect()
}

#[test]
fn a_web_app_links_each_component_on_its_own() {
    let components: BTreeSet<String> =
        rust_files(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ui"))
            .iter()
            .flat_map(|path| components_in(&fs::read_to_string(path).expect("a source file")))
            .collect();
    let (_, parts) = crate::__nsh_native_module_split().expect("`native` is split into parts");
    let linked: BTreeSet<String> = parts
        .iter()
        .map(|(name, _)| (*name).to_owned())
        .filter(|name| name != "__set")
        .collect();
    assert!(components.len() > 200);
    assert_eq!(components, linked);
}
