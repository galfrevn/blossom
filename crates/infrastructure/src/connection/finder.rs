use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

const FOLDERS_OF_THE_USER: [&str; 3] = [".local/bin", ".bun/bin", ".npm-global/bin"];
const FOLDERS_OF_THE_MACHINE: [&str; 2] = ["/opt/homebrew/bin", "/usr/local/bin"];
const APPLICATIONS_OF_THE_USER: &str = "Applications";
const APPLICATIONS_OF_THE_MACHINE: &str = "/Applications";
const EXTENSION_OF_AN_APPLICATION: &str = ".app";
const ANYONE_RUNS: u32 = 0o111;

pub(super) struct Finder {
    home: PathBuf,
    searched: Vec<PathBuf>,
    applications: [PathBuf; 2],
}

impl Finder {
    pub(super) fn new(home: &Path, from_the_shell: Vec<PathBuf>) -> Self {
        let mut searched = from_the_shell;
        let known = FOLDERS_OF_THE_USER
            .iter()
            .map(|folder| home.join(folder))
            .chain(FOLDERS_OF_THE_MACHINE.iter().map(PathBuf::from));
        for folder in known {
            if !searched.contains(&folder) {
                searched.push(folder);
            }
        }
        Self {
            home: home.to_path_buf(),
            searched,
            applications: [
                home.join(APPLICATIONS_OF_THE_USER),
                PathBuf::from(APPLICATIONS_OF_THE_MACHINE),
            ],
        }
    }

    pub(super) fn find(&self, program: &str, folders: &[&str]) -> Option<PathBuf> {
        if program.is_empty() || program.contains('/') {
            return None;
        }
        if program.ends_with(EXTENSION_OF_AN_APPLICATION) {
            return self
                .applications
                .iter()
                .map(|folder| folder.join(program))
                .find(|candidate| is_an_application(candidate));
        }
        folders
            .iter()
            .map(|folder| self.home.join(folder))
            .chain(self.searched.iter().cloned())
            .map(|folder| folder.join(program))
            .find(|candidate| is_a_program(candidate))
    }
}

fn is_an_application(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|metadata| metadata.is_dir())
}

fn is_a_program(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|metadata| {
        metadata.is_file() && metadata.permissions().mode() & ANYONE_RUNS != 0
    })
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;
    use crate::temporary::TemporaryFolder;

    #[test]
    fn a_program_is_found_in_the_folders_of_the_shell_and_in_the_usual_ones() {
        let home = TemporaryFolder::new("finder-home");
        let tools = home.0.join("tools");
        fs::create_dir_all(&tools).unwrap();
        program(&tools.join("codex"));
        program(&home.0.join(".local/bin/claude"));
        program(&home.0.join(".opencode/bin/opencode"));
        fs::create_dir_all(home.0.join(".local/bin/gemini")).unwrap();

        let finder = Finder::new(&home.0, vec![tools.clone()]);

        assert_eq!(finder.find("codex", &[]), Some(tools.join("codex")));
        assert_eq!(
            finder.find("claude", &[]),
            Some(home.0.join(".local/bin/claude"))
        );
        assert_eq!(
            finder.find("opencode", &[".opencode/bin"]),
            Some(home.0.join(".opencode/bin/opencode"))
        );
        assert_eq!(finder.find("gemini", &[]), None);
        assert_eq!(finder.find("../tools/codex", &[".local"]), None);
    }

    #[test]
    fn a_file_that_cannot_run_is_not_a_program() {
        let home = TemporaryFolder::new("finder-plain");
        let folder = home.0.join(".local/bin");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("cursor-agent"), "").unwrap();

        let finder = Finder::new(&home.0, Vec::new());

        assert_eq!(finder.find("cursor-agent", &[]), None);
    }

    #[test]
    fn an_application_is_a_bundle_in_the_applications_of_the_user_or_of_the_machine() {
        let home = TemporaryFolder::new("finder-applications");
        let tools = home.0.join("tools");
        fs::create_dir_all(home.0.join("Applications/Probe.app/Contents")).unwrap();
        fs::create_dir_all(tools.join("Elsewhere.app")).unwrap();
        fs::create_dir_all(home.0.join("Applications")).unwrap();
        fs::write(home.0.join("Applications/Plain.app"), "").unwrap();

        let finder = Finder::new(&home.0, vec![tools]);

        assert_eq!(
            finder.find("Probe.app", &[]),
            Some(home.0.join("Applications/Probe.app"))
        );
        assert_eq!(finder.find("Elsewhere.app", &[]), None);
        assert_eq!(finder.find("Plain.app", &[]), None);
        assert_eq!(finder.find("../Applications/Probe.app", &[]), None);
        assert_eq!(finder.find("Blossom Probe That Is Nowhere.app", &[]), None);
    }

    fn program(path: &Path) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "#!/bin/sh\n").unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }
}
