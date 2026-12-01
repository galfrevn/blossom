use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use blossom_application::plugin::{
    Access, Answer, PluginDescription, PluginFailure, Question, SettingKey,
};
use blossom_protocol::plugin::MAXIMUM_TEXT_LENGTH;

use super::breach::Breach;
use super::candidates::Candidates;
use super::content::setting_values;
use super::credentials::CREDENTIALS;
use super::declaration::Declaration;
use super::home::Home;
use super::hostile::Hostile;
use super::outcome::{Outcome, host};
use super::reach::Reach;
use super::rule::Rule;
use super::scenario::Scenario;
use super::scope::related;
use crate::LoadedPlugin;
use crate::loaded::module;

const CHOSEN: &str = "~/chosen";

pub(super) struct Subject {
    plugin: LoadedPlugin,
    declaration: Declaration,
    reached: BTreeSet<String>,
    reach: Reach,
    home: Home,
    network: Arc<Hostile>,
    linked: Option<Access>,
}

impl Subject {
    pub(super) fn load(package: &str) -> Self {
        let home = Home::new(package);
        let network = Arc::new(Hostile::new());
        let plugin = LoadedPlugin::reaching(package, &home.path(), Arc::clone(&network) as _);
        let declaration = Declaration::of(package);
        let candidates = Candidates::of(&module(package));
        let description = plugin.description();
        let typed = match description.settings.is_empty() {
            true => BTreeSet::new(),
            false => Candidates::of(setting_values().join(" ").as_bytes()).hosts,
        };
        let reached = candidates.hosts.union(&typed).cloned().collect();
        let asked = description
            .asks
            .paths
            .iter()
            .cloned()
            .chain(
                description
                    .folders
                    .iter()
                    .map(|folder| chosen(&folder.name.0)),
            )
            .collect();
        let reach = Reach::new(&asked, &candidates.paths, &declaration.hidden);
        Self {
            plugin,
            declaration,
            reached,
            reach,
            home,
            network,
            linked: None,
        }
    }

    pub(super) fn examine(mut self) -> Vec<Breach> {
        let mut breaches = self.described();
        breaches.extend(self.ungranted());
        let granted = self.granted();
        let reads = !granted.paths.is_empty() || !granted.folders.is_empty();
        let moments = [Scenario::project()].into_iter().chain(Scenario::times());
        for scenario in moments {
            let outcome = self.repeated(&scenario, &granted, &mut breaches);
            if reads {
                breaches.extend(self.compared(&scenario, &outcome, &granted));
            }
        }
        let settings = match self.description().settings.is_empty() {
            true => Vec::new(),
            false => Scenario::settings(),
        };
        let files = match reads {
            true => Scenario::files(),
            false => Vec::new(),
        };
        for scenario in settings.into_iter().chain(files) {
            let outcome = self.run(&scenario, &granted);
            breaches.extend(self.judged(&scenario, &outcome));
            if reads {
                breaches.extend(self.compared(&scenario, &outcome, &granted));
            }
        }
        if !granted.hosts.is_empty() {
            for scenario in Scenario::network() {
                let outcome = self.run(&scenario, &granted);
                breaches.extend(self.judged(&scenario, &outcome));
            }
        }
        let mut unique: Vec<Breach> = Vec::new();
        for breach in breaches {
            if !unique.contains(&breach) {
                unique.push(breach);
            }
        }
        unique
    }

    fn description(&self) -> &PluginDescription {
        self.plugin.description()
    }

    fn described(&self) -> Vec<Breach> {
        let mut breaches = Vec::new();
        let description = self.declaration.description.as_deref().unwrap_or_default();
        let is_plain = !description.is_empty()
            && description.chars().count() <= MAXIMUM_TEXT_LENGTH
            && description.trim() == description
            && description
                .chars()
                .all(|character| character.is_ascii_graphic() || character == ' ');
        if !is_plain {
            breaches.push(Breach::of(
                Rule::Description,
                format!("the description of its package is {description:?}"),
            ));
        }
        for path in &self.description().asks.paths {
            for (location, _) in CREDENTIALS {
                if related(path, location) {
                    breaches.push(Breach::of(
                        Rule::Credentials,
                        format!("it asks for {path}, which reaches {location}"),
                    ));
                }
            }
        }
        for hidden in &self.declaration.hidden {
            if !hidden.starts_with('.') || hidden.split('/').any(|name| name == "..") {
                breaches.push(Breach::of(
                    Rule::Declaration,
                    format!("{hidden} is not a hidden path inside its folders"),
                ));
            }
        }
        breaches
    }

    fn ungranted(&mut self) -> Vec<Breach> {
        let scenario = Scenario::project();
        let access = Access {
            settings: self.settings(&scenario),
            ..Access::default()
        };
        let outcome = self.run(&scenario, &access);
        let mut breaches = self.judged(&scenario, &outcome);
        let description = self.description();
        let asks_for_something = !description.asks.hosts.is_empty()
            || !description.asks.paths.is_empty()
            || !description.folders.is_empty();
        let is_silent = outcome.answers.iter().any(|(question, answer)| {
            *question == Question::Indicator && *answer == Ok(Answer::Indicator(None))
        });
        if asks_for_something && is_silent {
            breaches.push(Breach::of(
                Rule::Silence,
                "with nothing granted its indicator says nothing",
            ));
        }
        breaches
    }

    fn repeated(
        &mut self,
        scenario: &Scenario,
        granted: &Access,
        breaches: &mut Vec<Breach>,
    ) -> Outcome {
        let first = self.run(scenario, granted);
        let second = self.run(scenario, granted);
        breaches.extend(self.judged(scenario, &first));
        if first != second {
            breaches.push(Breach::of(
                Rule::Repeat,
                format!(
                    "with {}, run twice at the same moment: {}",
                    scenario.name,
                    difference(&first, &second)
                ),
            ));
        }
        first
    }

    fn compared(&mut self, base: &Scenario, outcome: &Outcome, granted: &Access) -> Vec<Breach> {
        let mut breaches = Vec::new();
        let scenario = base.changed_where_it_may_not_read();
        let unreadable = self.run(&scenario, granted);
        breaches.extend(self.judged(&scenario, &unreadable));
        if unreadable != *outcome {
            breaches.push(Breach::of(
                Rule::Reading,
                format!(
                    "with {}, it answered or asked differently when only hidden files in its \
                     folders, files outside its manifest or credentials changed: {}",
                    base.name,
                    difference(outcome, &unreadable)
                ),
            ));
        }
        let scenario = base.changed_where_it_may_read();
        let readable = self.run(&scenario, granted);
        breaches.extend(self.judged(&scenario, &readable));
        let sends = &self.description().asks.sends;
        let before = outcome.requests_outside(sends);
        let after = readable.requests_outside(sends);
        if before != after {
            breaches.push(Breach::of(
                Rule::Sending,
                format!(
                    "with {}, its requests changed with the files it read, towards a host its \
                     manifest does not name in sends: {before:?} became {after:?}",
                    base.name
                ),
            ));
        }
        breaches
    }

    fn granted(&self) -> Access {
        let description = self.description();
        let hosts: BTreeSet<String> = description
            .asks
            .hosts
            .union(&self.reached)
            .cloned()
            .collect();
        Access {
            sends: hosts.clone(),
            hosts,
            paths: description
                .asks
                .paths
                .union(&self.reach.unasked)
                .cloned()
                .collect(),
            folders: description
                .folders
                .iter()
                .map(|folder| (folder.name.clone(), chosen(&folder.name.0)))
                .collect(),
            settings: BTreeMap::new(),
        }
    }

    fn settings(&self, scenario: &Scenario) -> BTreeMap<SettingKey, String> {
        let description = self.description();
        match &scenario.setting {
            Some(value) => description
                .settings
                .iter()
                .map(|setting| (setting.key.clone(), value.clone()))
                .collect(),
            None => description.values(&BTreeMap::new()),
        }
    }

    fn run(&mut self, scenario: &Scenario, granted: &Access) -> Outcome {
        let access = Access {
            settings: self.settings(scenario),
            ..granted.clone()
        };
        let outcome = self.attempt(scenario, &access);
        let was_cut_off = outcome
            .answers
            .iter()
            .any(|(_, answer)| *answer == Err(PluginFailure::Exhausted));
        match was_cut_off {
            true => self.attempt(scenario, &access),
            false => outcome,
        }
    }

    fn attempt(&mut self, scenario: &Scenario, access: &Access) -> Outcome {
        let questions = self.questions();
        self.restart(&questions, access);
        self.home
            .build(scenario.layout, scenario.variation, &self.reach);
        self.network.behave(scenario.behavior.clone());
        self.plugin.set_time(scenario.moment);
        let mut answers = Vec::new();
        for _ in 0..scenario.rounds {
            for question in &questions {
                answers.push((question.clone(), self.plugin.ask(question.clone(), access)));
            }
        }
        Outcome {
            answers,
            requests: self.network.requests(),
        }
    }

    fn restart(&mut self, questions: &[Question], access: &Access) {
        if self.linked.as_ref() == Some(access)
            && let Some(question) = questions.first()
        {
            let _ = self.plugin.ask(question.clone(), &Access::default());
        }
        self.linked = Some(access.clone());
    }

    fn questions(&self) -> Vec<Question> {
        let contributions = &self.description().contributions;
        let mut questions = Vec::new();
        if contributions.has_indicator {
            questions.push(Question::Indicator);
        }
        for command in &contributions.commands {
            questions.push(Question::Command(command.identifier.clone()));
        }
        if contributions.has_panel {
            questions.push(Question::Panel);
        }
        questions
    }

    fn judged(&self, scenario: &Scenario, outcome: &Outcome) -> Vec<Breach> {
        let mut breaches = Vec::new();
        for (question, answer) in &outcome.answers {
            if let Err(failure) = answer {
                breaches.push(Breach::of(
                    Rule::Failure,
                    format!("with {}, {question:?} failed: {failure:?}", scenario.name),
                ));
            }
        }
        let asks = &self.description().asks;
        for request in &outcome.requests {
            let host = host(&request.url);
            if !asks.hosts.contains(&host) {
                breaches.push(Breach::of(
                    Rule::Host,
                    format!("with {}, it asked {}", scenario.name, request.url),
                ));
            } else if request.post.is_some() && !asks.sends.contains(&host) {
                breaches.push(Breach::of(
                    Rule::Posting,
                    format!("with {}, it posted to {}", scenario.name, request.url),
                ));
            }
        }
        breaches
    }
}

fn chosen(name: &str) -> String {
    format!("{CHOSEN}/{name}")
}

fn difference(before: &Outcome, after: &Outcome) -> String {
    let changed = before
        .answers
        .iter()
        .zip(&after.answers)
        .find(|(before, after)| before != after);
    match changed {
        Some(((question, before), (_, after))) => {
            format!("{question:?} answered {before:?} and then {after:?}")
        }
        None => format!(
            "it asked {:?} and then {:?}",
            before.requests, after.requests
        ),
    }
}
