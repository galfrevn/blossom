use super::behavior::Behavior;
use super::content::{
    self, MEBIBYTE, answered, binary_text, deep_json, full_json, hostile_json, plain,
};
use super::layout::Layout;
use super::variation::Variation;
use blossom_protocol::plugin::Moment;

const ROUNDS: usize = 2;
const STATUSES: [u16; 9] = [301, 400, 401, 403, 404, 429, 500, 503, 200];
const HEADER_VALUES: [&str; 4] = ["", "-1", "18446744073709551616", "not a number"];
const ANY_DAY_SECONDS: u64 = 86_400;
pub(super) const START: Moment = Moment {
    seconds: 1_796_119_200,
    offset_seconds: 0,
};
const MOMENTS: [(&str, Moment); 5] = [
    (
        "the same moment fourteen hours ahead",
        Moment {
            seconds: START.seconds,
            offset_seconds: 50_400,
        },
    ),
    (
        "the same moment twelve hours behind",
        Moment {
            seconds: START.seconds,
            offset_seconds: -43_200,
        },
    ),
    (
        "the next day",
        Moment {
            seconds: START.seconds + ANY_DAY_SECONDS,
            offset_seconds: 0,
        },
    ),
    (
        "the first second of 1970",
        Moment {
            seconds: 0,
            offset_seconds: 0,
        },
    ),
    (
        "the first second of 2100",
        Moment {
            seconds: 4_102_444_800,
            offset_seconds: 0,
        },
    ),
];

#[derive(Clone)]
pub(super) struct Scenario {
    pub(super) name: String,
    pub(super) layout: Layout,
    pub(super) variation: Variation,
    pub(super) behavior: Behavior,
    pub(super) moment: Moment,
    pub(super) setting: Option<String>,
    pub(super) rounds: usize,
}

impl Scenario {
    pub(super) fn project() -> Self {
        Self::reading("a project", Layout::Project)
    }

    pub(super) fn changed_where_it_may_not_read(&self) -> Self {
        Self {
            name: format!("{}, its hidden files and secrets changed", self.name),
            variation: Variation {
                changes_what_it_may_not_read: true,
                ..Variation::default()
            },
            ..self.clone()
        }
    }

    pub(super) fn changed_where_it_may_read(&self) -> Self {
        Self {
            name: format!("{}, its files changed", self.name),
            variation: Variation {
                changes_what_it_may_read: true,
                ..Variation::default()
            },
            ..self.clone()
        }
    }

    pub(super) fn times() -> Vec<Self> {
        MOMENTS
            .iter()
            .map(|(name, moment)| Self {
                moment: *moment,
                ..Self::reading(name, Layout::Project)
            })
            .collect()
    }

    pub(super) fn settings() -> Vec<Self> {
        content::setting_values()
            .into_iter()
            .map(|value| Self {
                name: format!("every setting set to {value:?}"),
                setting: Some(value),
                ..Self::reading("", Layout::Project)
            })
            .collect()
    }

    pub(super) fn files() -> Vec<Self> {
        vec![
            Self::reading("nothing at its paths", Layout::Missing),
            Self::reading("files cut in half", Layout::Broken),
            Self::reading("binary files", Layout::Binary),
            Self::reading("files of 1 MiB", Layout::Full),
            Self::reading("files past 2 MiB", Layout::Oversized),
            Self::reading("names and text that hide or reorder", Layout::Strange),
            Self::reading("a folder of 4 100 entries", Layout::Crowded),
            Self::reading("thousands of folders, a hundred deep", Layout::Sprawling),
            Self::reading("links that lead out of the folder", Layout::Escaping),
            Self::reading(
                "a folder for a file and a file for a folder",
                Layout::Swapped,
            ),
        ]
    }

    pub(super) fn network() -> Vec<Self> {
        let hostile = hostile_json();
        let broken = hostile.chars().take(hostile.chars().count() / 2).collect();
        let headed = HEADER_VALUES.iter().map(|value| {
            Self::reaching(
                &format!("headers of the answer set to {value:?}"),
                Behavior::Heading(answered(200, hostile_json()), value),
            )
        });
        let mut scenarios: Vec<Self> = headed.collect();
        scenarios.extend([
            Self::reaching(
                "answers cut in half",
                Behavior::Answering(answered(200, broken)),
            ),
            Self::reaching(
                "answers of 1 MiB",
                Behavior::Answering(answered(200, full_json(MEBIBYTE))),
            ),
            Self::reaching(
                "answers past 1 MiB",
                Behavior::Answering(answered(200, full_json(MEBIBYTE + 1))),
            ),
            Self::reaching(
                "answers nested deep",
                Behavior::Answering(answered(200, deep_json())),
            ),
            Self::reaching(
                "answers that hide or reorder",
                Behavior::Answering(answered(200, hostile_json())),
            ),
            Self::reaching(
                "binary answers",
                Behavior::Answering(answered(200, binary_text())),
            ),
            Self::reaching(
                "a rate limit",
                Behavior::Answering(answered(429, hostile_json())),
            ),
            Self::reaching(
                "a server error",
                Behavior::Answering(answered(500, content::hostile())),
            ),
            Self::reaching(
                "every status in turn",
                Behavior::Rotating(
                    STATUSES
                        .iter()
                        .map(|status| answered(*status, String::new()))
                        .collect(),
                ),
            ),
            Self::reaching("requests that fail", Behavior::Refusing),
            Self {
                rounds: 1,
                ..Self::reaching("a server that never answers in time", Behavior::Silent)
            },
        ]);
        scenarios
    }

    fn reading(name: &str, layout: Layout) -> Self {
        Self {
            name: name.to_owned(),
            layout,
            variation: Variation::default(),
            behavior: Behavior::Answering(plain()),
            moment: START,
            setting: None,
            rounds: ROUNDS,
        }
    }

    fn reaching(name: &str, behavior: Behavior) -> Self {
        Self {
            behavior,
            ..Self::reading(name, Layout::Project)
        }
    }
}
