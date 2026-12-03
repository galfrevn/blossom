use super::{
    AvailableAdapter, ConnectionIntent, ConnectionReport, ConnectionTask, Hooks, HooksFault,
    IncludedAdapter, Installation, RepositoriesFault, RepositoryListing, connection_tasks,
};
use crate::adapter::{AdapterOrigin, AdapterStatus, AdapterSummary};
use crate::configuration::AdapterSource;
use crate::event::Event;
use crate::intent::Intent;
use crate::mode::{Mode, Panel};
use crate::package::{PackageIdentifier, PackageTrust};
use crate::reducer::reduce;
use crate::state::{IntroductionStep, NotchState, PanelForm};

#[test]
fn an_agent_found_on_the_mac_is_marked_until_the_user_unmarks_it() {
    let state = after(
        introducing(IntroductionStep::Agents),
        [
            found(IncludedAdapter::Claude),
            found(IncludedAdapter::Codex),
            missing(IncludedAdapter::Gemini),
        ],
    );
    assert_eq!(
        state.connections.marked(),
        [IncludedAdapter::Claude, IncludedAdapter::Codex]
    );

    let state = after(state, [mark(IncludedAdapter::Codex, false)]);
    assert_eq!(state.connections.marked(), [IncludedAdapter::Claude]);

    let state = after(state, [mark(IncludedAdapter::Gemini, true)]);
    assert_eq!(state.connections.marked(), [IncludedAdapter::Claude]);
}

#[test]
fn marking_does_nothing_outside_the_step_of_the_agents() {
    let state = after(
        introducing(IntroductionStep::Welcome),
        [
            found(IncludedAdapter::Claude),
            mark(IncludedAdapter::Claude, false),
        ],
    );

    assert_eq!(state.connections.marked(), [IncludedAdapter::Claude]);
}

#[test]
fn continuing_from_the_agents_connects_what_is_marked_and_nothing_else() {
    let state = after(
        introducing(IntroductionStep::Agents),
        [
            found(IncludedAdapter::Claude),
            found(IncludedAdapter::OpenCode),
            found(IncludedAdapter::Codex),
            mark(IncludedAdapter::Codex, false),
            missing(IncludedAdapter::Gemini),
        ],
    );

    let (state, tasks) = with_tasks(state, Event::IntentReceived(Intent::ContinueIntroduction));

    assert_eq!(state.introduction, Some(IntroductionStep::Keyboard));
    assert_eq!(
        tasks,
        [
            connect(IncludedAdapter::Claude),
            connect(IncludedAdapter::OpenCode)
        ]
    );
    assert!(state.adapters.is_empty());
}

#[test]
fn an_agent_is_configured_only_once_its_hooks_are_in_place() {
    let (state, _) = with_tasks(
        NotchState::default(),
        intent(ConnectionIntent::Connect(IncludedAdapter::Claude)),
    );
    assert!(state.adapters.is_empty());

    let state = after(state, [connected(IncludedAdapter::Claude)]);

    assert_eq!(state.adapters.len(), 1);
    assert_eq!(
        state.adapters[0].source,
        AdapterSource::Package {
            identifier: PackageIdentifier("claude".to_owned()),
            arguments: Vec::new(),
        }
    );
    assert_eq!(state.adapters[0].status, AdapterStatus::Starting);
    assert_eq!(
        state.connections.of(IncludedAdapter::Claude).hooks,
        Hooks::Complete
    );
    assert!(!state.connections.is_working(IncludedAdapter::Claude));
}

#[test]
fn connecting_again_keeps_one_adapter_and_turns_it_back_on() {
    let state = connected_claude();
    let identifier = state.adapters[0].identifier.clone();
    let state = after(
        state,
        [Event::IntentReceived(Intent::SwitchAdapter {
            adapter_identifier: identifier.clone(),
            is_on: false,
        })],
    );

    let state = after(
        state,
        [
            intent(ConnectionIntent::Connect(IncludedAdapter::Claude)),
            connected(IncludedAdapter::Claude),
        ],
    );

    assert_eq!(state.adapters.len(), 1);
    assert_eq!(state.adapters[0].identifier, identifier);
    assert_eq!(state.adapters[0].status, AdapterStatus::Starting);
}

#[test]
fn other_repositories_take_the_place_of_the_watched_ones_under_a_new_identifier() {
    let watched = |state: NotchState, repository: &str| {
        after(
            state,
            [
                intent(ConnectionIntent::ListRepositories),
                Event::ConnectionReported(ConnectionReport::Listed(Ok(vec![
                    repository.to_owned(),
                ]))),
                intent(ConnectionIntent::Watch(vec![repository.to_owned()])),
                connected(IncludedAdapter::Actions),
            ],
        )
    };
    let first = watched(NotchState::default(), "you/app");
    let second = watched(first.clone(), "you/site");

    assert_eq!(second.adapters.len(), 1);
    assert_ne!(second.adapters[0].identifier, first.adapters[0].identifier);
    assert_eq!(
        second.adapters[0].source,
        AdapterSource::Package {
            identifier: PackageIdentifier("actions".to_owned()),
            arguments: vec!["you/site".to_owned()],
        }
    );
}

#[test]
fn repairing_keeps_the_entry_the_user_wrote_for_an_agent() {
    let edited = AdapterSource::Package {
        identifier: PackageIdentifier("claude".to_owned()),
        arguments: vec!["--verbose".to_owned()],
    };
    let mut state = connected_claude();
    state.adapters[0].source = edited.clone();
    let identifier = state.adapters[0].identifier.clone();

    let state = after(
        state,
        [
            intent(ConnectionIntent::Connect(IncludedAdapter::Claude)),
            connected(IncludedAdapter::Claude),
        ],
    );

    assert_eq!(state.adapters[0].identifier, identifier);
    assert_eq!(state.adapters[0].source, edited);
}

#[test]
fn a_file_left_alone_says_why_and_configures_nothing() {
    let state = after(
        NotchState::default(),
        [
            intent(ConnectionIntent::Connect(IncludedAdapter::Gemini)),
            Event::ConnectionReported(ConnectionReport::NotConnected {
                adapter: IncludedAdapter::Gemini,
                hooks: Hooks::LeftAlone(HooksFault::NotJson),
            }),
        ],
    );

    assert!(state.adapters.is_empty());
    assert_eq!(
        state.connections.of(IncludedAdapter::Gemini).hooks,
        Hooks::LeftAlone(HooksFault::NotJson)
    );
    assert_eq!(AvailableAdapter::all(&state).len(), 1);
}

#[test]
fn a_report_nobody_asked_for_configures_nothing() {
    let state = after(NotchState::default(), [connected(IncludedAdapter::Claude)]);

    assert!(state.adapters.is_empty());
}

#[test]
fn disconnecting_removes_the_adapter_at_once_and_then_its_hooks() {
    let (state, tasks) = with_tasks(
        connected_claude(),
        intent(ConnectionIntent::Disconnect(IncludedAdapter::Claude)),
    );

    assert!(state.adapters.is_empty());
    assert_eq!(
        tasks,
        [ConnectionTask::Disconnect {
            adapter: IncludedAdapter::Claude,
            trust: PackageTrust::default(),
        }]
    );

    let state = after(
        state,
        [Event::ConnectionReported(ConnectionReport::Disconnected {
            adapter: IncludedAdapter::Claude,
            hooks: Hooks::Absent,
        })],
    );
    assert_eq!(
        state.connections.of(IncludedAdapter::Claude).hooks,
        Hooks::Absent
    );
    assert!(!state.connections.is_working(IncludedAdapter::Claude));
}

#[test]
fn an_inspection_waits_while_the_agent_is_being_connected() {
    let state = after(
        NotchState::default(),
        [
            intent(ConnectionIntent::Connect(IncludedAdapter::Codex)),
            Event::ConnectionReported(ConnectionReport::Inspected {
                adapter: IncludedAdapter::Codex,
                installation: Installation::Found,
                hooks: Hooks::Absent,
            }),
        ],
    );

    assert_eq!(
        state.connections.of(IncludedAdapter::Codex).hooks,
        Hooks::Unknown
    );
}

#[test]
fn an_own_adapter_shows_its_command_and_an_included_one_its_agent() {
    let state = after(
        connected_claude(),
        [Event::IntentReceived(Intent::AddAdapter {
            command_line: "~/harness/adapter.py".to_owned(),
        })],
    );

    let summaries = AdapterSummary::all(&state);

    assert_eq!(summaries[0].name, "Claude Code");
    assert_eq!(
        summaries[0]
            .agent
            .as_ref()
            .map(|agent| agent.display_name.as_str()),
        Some("Claude Code")
    );
    assert_eq!(summaries[1].origin, AdapterOrigin::Own);
    assert_eq!(summaries[1].command_line, "~/harness/adapter.py");
}

#[test]
fn an_included_adapter_is_disconnected_and_never_removed() {
    let state = connected_claude();
    let identifier = state.adapters[0].identifier.clone();
    let state = after(
        state,
        [
            Event::IntentReceived(Intent::SwitchAdapter {
                adapter_identifier: identifier.clone(),
                is_on: false,
            }),
            Event::IntentReceived(Intent::RemoveAdapter(identifier)),
        ],
    );

    assert_eq!(state.adapters.len(), 1);
    let summary = &AdapterSummary::all(&state)[0];
    assert!(!summary.can_be_removed);
    assert!(summary.can_be_disconnected);
}

#[test]
fn only_listed_repositories_are_watched() {
    let (state, tasks) = with_tasks(
        NotchState::default(),
        intent(ConnectionIntent::ListRepositories),
    );
    assert_eq!(
        tasks,
        [ConnectionTask::ListRepositories(PackageTrust::default())]
    );

    let state = after(
        state,
        [Event::ConnectionReported(ConnectionReport::Listed(Ok(
            vec![
                "you/app".to_owned(),
                "you/.github".to_owned(),
                "--repo=x/y".to_owned(),
                "you/a b".to_owned(),
                "you".to_owned(),
            ],
        )))],
    );
    assert_eq!(
        state.connections.repositories,
        RepositoryListing::Listed(vec!["you/app".to_owned(), "you/.github".to_owned()])
    );

    let (state, tasks) = with_tasks(
        state,
        intent(ConnectionIntent::Watch(vec![
            "you/app".to_owned(),
            "other/secret".to_owned(),
        ])),
    );
    assert_eq!(
        tasks,
        [ConnectionTask::Connect {
            adapter: IncludedAdapter::Actions,
            arguments: vec!["you/app".to_owned()],
            trust: PackageTrust::default(),
        }]
    );
    assert_eq!(state.connections.repositories, RepositoryListing::Closed);
}

#[test]
fn a_listing_that_fails_says_why() {
    let state = after(
        NotchState::default(),
        [
            intent(ConnectionIntent::ListRepositories),
            Event::ConnectionReported(ConnectionReport::Listed(Err(RepositoriesFault::SignedOut))),
        ],
    );

    assert_eq!(
        state.connections.repositories,
        RepositoryListing::Failed(RepositoriesFault::SignedOut)
    );
}

#[test]
fn the_shortcut_pressed_on_the_last_step_ends_the_introduction_and_opens_the_bar() {
    let state = after(
        introducing(IntroductionStep::Keyboard),
        [Event::IntentReceived(Intent::ToggleCommandBar)],
    );

    assert_eq!(state.introduction, None);
    assert!(matches!(state.panel, Some(PanelForm::Command(_))));
}

#[test]
fn the_shortcut_pressed_earlier_leaves_the_introduction_where_it_was() {
    let state = after(
        introducing(IntroductionStep::Welcome),
        [
            Event::IntentReceived(Intent::ToggleCommandBar),
            Event::IntentReceived(Intent::ToggleCommandBar),
        ],
    );

    assert!(matches!(
        Mode::from(&state),
        Mode::Panel(Panel::Introduction(introduction))
            if introduction.step == IntroductionStep::Welcome
    ));
}

#[test]
fn the_strip_of_the_agents_step_stacks_what_is_marked() {
    let state = after(
        introducing(IntroductionStep::Agents),
        [
            found(IncludedAdapter::Codex),
            found(IncludedAdapter::Claude),
        ],
    );

    let Mode::Panel(Panel::Introduction(introduction)) = Mode::from(&state) else {
        panic!("the introduction is not shown");
    };

    let chosen: Vec<&str> = introduction
        .chosen
        .iter()
        .map(|agent| agent.display_name.as_str())
        .collect();
    assert_eq!(chosen, ["Claude Code", "Codex"]);
    assert_eq!(introduction.agents.len(), 22);
}

fn connected_claude() -> NotchState {
    after(
        NotchState::default(),
        [
            intent(ConnectionIntent::Connect(IncludedAdapter::Claude)),
            connected(IncludedAdapter::Claude),
        ],
    )
}

fn introducing(step: IntroductionStep) -> NotchState {
    NotchState {
        introduction: Some(step),
        ..NotchState::default()
    }
}

fn after(state: NotchState, events: impl IntoIterator<Item = Event>) -> NotchState {
    events.into_iter().fold(state, reduce)
}

fn with_tasks(state: NotchState, event: Event) -> (NotchState, Vec<ConnectionTask>) {
    let next = reduce(state.clone(), event.clone());
    let tasks = connection_tasks(&state, &event, &next);
    (next, tasks)
}

fn intent(intent: ConnectionIntent) -> Event {
    Event::IntentReceived(Intent::ManageConnection(intent))
}

fn mark(adapter: IncludedAdapter, is_marked: bool) -> Event {
    intent(ConnectionIntent::Mark { adapter, is_marked })
}

fn found(adapter: IncludedAdapter) -> Event {
    inspected(adapter, Installation::Found)
}

fn missing(adapter: IncludedAdapter) -> Event {
    inspected(adapter, Installation::Missing)
}

fn inspected(adapter: IncludedAdapter, installation: Installation) -> Event {
    Event::ConnectionReported(ConnectionReport::Inspected {
        adapter,
        installation,
        hooks: Hooks::Absent,
    })
}

fn connected(adapter: IncludedAdapter) -> Event {
    Event::ConnectionReported(ConnectionReport::Connected {
        adapter,
        hooks: Hooks::Complete,
    })
}

fn connect(adapter: IncludedAdapter) -> ConnectionTask {
    ConnectionTask::Connect {
        adapter,
        arguments: Vec::new(),
        trust: PackageTrust::default(),
    }
}
