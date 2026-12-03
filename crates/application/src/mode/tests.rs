use std::time::Duration;

use blossom_domain::agent::{AgentAppearance, AgentIdentifier, AgentIdentity, Color};
use blossom_domain::priority::Priority;
use blossom_domain::request::{
    Description, OptionIdentifier, PermissionOption, PermissionOptionKind, PermissionRequest,
    Request, RequestIdentifier, RequestKind,
};
use blossom_domain::session::{
    Activity, Output, Progress, Session, SessionIdentifier, SessionStatus,
};
use blossom_domain::time::EpochMilliseconds;

use super::{
    IntroducedAgent, Introduction, LiveSession, Menu, Mode, Panel, PeekEntry, PeekGroup,
    SessionDetail, SessionRow, ShownRequest, ShownToast, ToastContent,
};
use crate::connection::{IncludedAdapter, Installation};
use crate::event::Event;
use crate::intent::Intent;
use crate::preferences::{PreferenceChange, Shortcut};
use crate::reducer::reduce;
use crate::signal::Signal;
use crate::state::{
    InboxSubject, IntroductionStep, NotchState, PanelForm, PeekSelection, PendingRequest,
    RequestSource, ToastIdentifier, ToastKind,
};

#[test]
fn nothing_running_is_idle() {
    assert_eq!(Mode::from(&NotchState::default()), Mode::Idle);
}

#[test]
fn the_session_working_longest_is_live_and_says_how_many_more_work() {
    let one = apply([started("first", "aurora")]);
    assert_eq!(Mode::from(&one), live("aurora"));

    let two = after(one, [started_at("second", "borealis", 5_000)]);
    assert_eq!(Mode::from(&two), live_beside("aurora", 1));

    let three = after(two, [started_at("third", "aurora", 10_000)]);
    assert_eq!(Mode::from(&three), live_beside("aurora", 2));

    let one_asks = after(
        three.clone(),
        [Event::RequestRaised(request("tests", "third"))],
    );
    assert!(matches!(Mode::from(&one_asks), Mode::Panel(_)));
    let put_off = after(one_asks, [intent(Intent::PutOffRequest)]);
    assert_eq!(Mode::from(&put_off), live_beside("aurora", 1));

    let first_done = after(
        three,
        [updated("first", SessionStatus::Completed), elapsed(1)],
    );
    let Mode::Live(longest_now) = Mode::from(&first_done) else {
        panic!("no session is live");
    };
    assert_eq!(longest_now.agent, agent("borealis"));
    assert_eq!(longest_now.since, EpochMilliseconds(5_000));
    assert_eq!(longest_now.others_working, 1);
}

#[test]
fn live_says_what_the_session_does_or_else_its_title() {
    let first = SessionIdentifier("first".to_owned());
    let titled = apply([
        started("first", "aurora"),
        Event::SessionTitled {
            session_identifier: first.clone(),
            title: "Refactor the reducer".to_owned(),
        },
    ]);
    let Mode::Live(by_title) = Mode::from(&titled) else {
        panic!("the session is not live");
    };
    assert_eq!(by_title.activity, Some("Refactor the reducer".to_owned()));
    assert_eq!(by_title.progress, None);

    let acting = after(
        titled,
        [Event::SessionActed {
            session_identifier: first.clone(),
            activity: Some(Activity {
                description: "Running the tests".to_owned(),
                progress: Progress::new(118, 240),
            }),
        }],
    );
    let Mode::Live(by_activity) = Mode::from(&acting) else {
        panic!("the session is not live");
    };
    assert_eq!(by_activity.activity, Some("Running the tests".to_owned()));
    assert_eq!(by_activity.progress, Progress::new(118, 240));

    let peeking = after(acting.clone(), [intent(Intent::RestPointer)]);
    let Mode::Panel(Panel::Peek(peek)) = Mode::from(&peeking) else {
        panic!("peek is not open");
    };
    assert_eq!(
        rows(&peek.listing.agent_groups()[0])[0].progress,
        Progress::new(118, 240)
    );

    let withdrawn = after(
        acting.clone(),
        [Event::SessionActed {
            session_identifier: first,
            activity: None,
        }],
    );
    let Mode::Live(by_title_again) = Mode::from(&withdrawn) else {
        panic!("the session is not live");
    };
    assert_eq!(
        by_title_again.activity,
        Some("Refactor the reducer".to_owned())
    );
    assert_eq!(by_title_again.progress, None);

    let still_working = after(acting.clone(), [updated("first", SessionStatus::Working)]);
    assert_eq!(
        still_working.sessions[0].activity,
        acting.sessions[0].activity
    );

    let done = after(acting, [updated("first", SessionStatus::Completed)]);
    assert_eq!(done.sessions[0].activity, None);
}

#[test]
fn a_session_that_asks_is_not_the_one_working() {
    let asking = apply([
        started("first", "aurora"),
        Event::RequestRaised(request("tests", "first")),
        intent(Intent::PutOffRequest),
    ]);
    assert_eq!(Mode::from(&asking), Mode::Idle);

    let beside_one_that_works = after(asking, [started("second", "borealis")]);
    assert_eq!(Mode::from(&beside_one_that_works), live("borealis"));
}

#[test]
fn a_session_that_finishes_fails_or_waits_raises_a_toast() {
    for (status, kind) in [
        (SessionStatus::Completed, ToastKind::Done),
        (SessionStatus::Failed, ToastKind::Failed),
        (SessionStatus::Waiting, ToastKind::NeedsYou),
    ] {
        let state = apply([started("first", "aurora"), updated("first", status)]);

        assert_eq!(Mode::from(&state), toast(1, "aurora", kind));
    }
}

#[test]
fn a_status_that_is_repeated_raises_no_second_toast() {
    let state = apply([
        started("first", "aurora"),
        updated("first", SessionStatus::Completed),
        updated("first", SessionStatus::Completed),
        elapsed(1),
    ]);

    assert_eq!(Mode::from(&state), Mode::Idle);
}

#[test]
fn toasts_are_shown_one_at_a_time_and_in_order() {
    let both = apply([
        started("first", "aurora"),
        started("second", "borealis"),
        updated("first", SessionStatus::Completed),
        updated("second", SessionStatus::Failed),
    ]);
    assert_eq!(Mode::from(&both), toast(1, "aurora", ToastKind::Done));

    let early = after(both.clone(), [elapsed(2)]);
    assert_eq!(early, both);

    let second = after(both, [elapsed(1)]);
    assert_eq!(Mode::from(&second), toast(2, "borealis", ToastKind::Failed));

    let none = after(second, [elapsed(2)]);
    assert_eq!(Mode::from(&none), Mode::Idle);
}

#[test]
fn each_kind_of_toast_is_held_for_its_own_time() {
    for (status, kind, seconds) in [
        (SessionStatus::Completed, ToastKind::Done, 2),
        (SessionStatus::Waiting, ToastKind::NeedsYou, 2),
        (SessionStatus::Failed, ToastKind::Failed, 2),
    ] {
        let state = apply([started("first", "aurora"), updated("first", status)]);

        let Mode::Toast(shown) = Mode::from(&state) else {
            panic!("no toast is shown");
        };
        assert_eq!(shown.kind, kind);
        assert_eq!(shown.hold, Duration::from_secs(seconds));
    }
}

#[test]
fn the_pointer_over_a_toast_holds_it_and_leaving_gives_it_its_whole_time_again() {
    let shown = apply([
        started("first", "aurora"),
        updated("first", SessionStatus::Failed),
    ]);
    assert_eq!(Mode::from(&shown), toast(1, "aurora", ToastKind::Failed));

    let pointed = after(shown, [pointer_over_the_toast(true)]);
    let Mode::Toast(held) = Mode::from(&pointed) else {
        panic!("no toast is shown");
    };
    assert!(held.is_held);

    let elapsed_under_the_pointer = after(pointed.clone(), [elapsed(1)]);
    assert_eq!(elapsed_under_the_pointer, pointed);

    let left = after(pointed, [pointer_over_the_toast(false)]);
    assert_eq!(Mode::from(&left), toast(1, "aurora", ToastKind::Failed));

    let gone = after(left, [elapsed(1)]);
    assert_eq!(Mode::from(&gone), Mode::Idle);
}

#[test]
fn the_pointer_holds_only_the_toast_it_is_over() {
    let nothing_shown = apply([pointer_over_the_toast(true)]);
    assert!(!nothing_shown.is_pointer_over_the_toast);

    let interrupted = apply([
        started("first", "aurora"),
        started("second", "aurora"),
        updated("first", SessionStatus::Failed),
        pointer_over_the_toast(true),
        Event::RequestRaised(request("tests", "second")),
    ]);
    assert!(!interrupted.is_pointer_over_the_toast);

    let back = after(interrupted, [intent(resolve("tests"))]);
    assert_eq!(Mode::from(&back), toast(1, "aurora", ToastKind::Failed));
}

#[test]
fn a_toast_that_follows_one_of_its_kind_takes_its_place_without_arriving_again() {
    let three = apply([
        started("first", "aurora"),
        started("second", "borealis"),
        started("third", "aurora"),
        updated("first", SessionStatus::Completed),
        updated("second", SessionStatus::Completed),
        updated("third", SessionStatus::Failed),
    ]);
    assert_eq!(Mode::from(&three), toast(1, "aurora", ToastKind::Done));

    let same_kind = after(three, [elapsed(1)]);
    assert_eq!(
        Mode::from(&same_kind),
        arrived_with(2, 1, "borealis", ToastKind::Done)
    );

    let other_kind = after(same_kind, [elapsed(2)]);
    assert_eq!(
        Mode::from(&other_kind),
        toast(3, "aurora", ToastKind::Failed)
    );
}

#[test]
fn a_toast_that_left_gives_way_to_live() {
    let state = apply([
        started("first", "aurora"),
        started("second", "borealis"),
        updated("first", SessionStatus::Completed),
        elapsed(1),
    ]);

    assert_eq!(Mode::from(&state), live("borealis"));
}

#[test]
fn a_toast_that_stopped_being_true_leaves_the_queue() {
    let working_again = apply([
        started("first", "aurora"),
        started("second", "aurora"),
        updated("first", SessionStatus::Completed),
        updated("first", SessionStatus::Working),
    ]);
    assert_eq!(Mode::from(&working_again), live_beside("aurora", 1));
    assert!(working_again.toasts.is_empty());

    let dismissed = apply([
        started("first", "aurora"),
        updated("first", SessionStatus::Failed),
        intent(Intent::DismissFinishedSessions),
    ]);
    assert_eq!(Mode::from(&dismissed), Mode::Idle);
    assert!(dismissed.toasts.is_empty());

    let failed_after_all = apply([
        started("first", "aurora"),
        updated("first", SessionStatus::Completed),
        updated("first", SessionStatus::Failed),
    ]);
    assert_eq!(
        Mode::from(&failed_after_all),
        toast(2, "aurora", ToastKind::Failed)
    );
    assert_eq!(failed_after_all.toasts.len(), 1);
}

#[test]
fn a_request_becomes_the_request_panel_at_once() {
    let state = apply([
        started("first", "aurora"),
        Event::RequestRaised(request("tests", "first")),
    ]);

    assert_eq!(
        Mode::from(&state),
        shown(pending("tests", "first", "aurora"), 1, 1, None)
    );
    assert!(state.toasts.is_empty());
}

#[test]
fn a_session_that_waits_and_asks_says_it_once() {
    let waiting_first = apply([
        started("first", "aurora"),
        updated("first", SessionStatus::Waiting),
        Event::RequestRaised(request("tests", "first")),
    ]);
    assert!(waiting_first.toasts.is_empty());

    let asking_first = apply([
        started("first", "aurora"),
        Event::RequestRaised(request("tests", "first")),
        updated("first", SessionStatus::Waiting),
    ]);
    assert!(asking_first.toasts.is_empty());

    let answered = after(asking_first, [intent(resolve("tests"))]);
    assert_eq!(Mode::from(&answered), Mode::Idle);
}

#[test]
fn the_toast_of_a_session_that_waits_leaves_like_the_others() {
    let state = apply([
        started("first", "aurora"),
        started("second", "aurora"),
        updated("first", SessionStatus::Waiting),
        intent(Intent::EngagePointer),
        elapsed(1),
    ]);

    assert_eq!(Mode::from(&state), live("aurora"));
}

#[test]
fn a_request_that_arrives_while_the_panel_is_open_leaves_the_shown_one() {
    let state = apply([
        started("first", "aurora"),
        started("second", "borealis"),
        Event::RequestRaised(request("tests", "first")),
        Event::RequestRaised(request("deploy", "second")),
    ]);

    assert_eq!(
        Mode::from(&state),
        shown(
            pending("tests", "first", "aurora"),
            1,
            2,
            Some(pending("deploy", "second", "borealis"))
        )
    );
}

#[test]
fn later_closes_the_panel_and_the_next_request_that_arrives_opens_the_inbox_on_it() {
    let put_off = apply([
        started("first", "aurora"),
        started("second", "borealis"),
        started("third", "borealis"),
        Event::RequestRaised(request("tests", "first")),
        intent(Intent::PutOffRequest),
    ]);
    assert_eq!(Mode::from(&put_off), live_beside("borealis", 1));
    assert_eq!(put_off.requests, [request("tests", "first")]);

    let arrived = after(
        put_off,
        [
            Event::RequestRaised(request("deploy", "second")),
            Event::RequestRaised(request("migrate", "second")),
        ],
    );
    assert_eq!(arrived.panel, Some(PanelForm::Inbox));
    assert!(arrived.has_panel_opened_by_itself);
    assert_eq!(
        arrived.inbox_selection,
        Some(InboxSubject::Request(RequestIdentifier(
            "deploy".to_owned()
        ))),
        "the selection stays on the request that opened it"
    );
}

#[test]
fn the_next_request_follows_the_shown_one_and_the_first_follows_the_last() {
    let first_shown = apply([
        started("first", "aurora"),
        started("second", "borealis"),
        Event::RequestRaised(request("tests", "first")),
        Event::RequestRaised(request("deploy", "second")),
    ]);

    let second_shown = after(
        first_shown,
        [intent(Intent::ShowNextRequest(RequestIdentifier(
            "tests".to_owned(),
        )))],
    );
    assert_eq!(
        Mode::from(&second_shown),
        opened_by_the_pointer(
            pending("deploy", "second", "borealis"),
            2,
            2,
            Some(pending("tests", "first", "aurora"))
        )
    );

    let first_again = after(
        second_shown,
        [intent(Intent::ShowNextRequest(RequestIdentifier(
            "deploy".to_owned(),
        )))],
    );
    assert_eq!(
        Mode::from(&first_again),
        opened_by_the_pointer(
            pending("tests", "first", "aurora"),
            1,
            2,
            Some(pending("deploy", "second", "borealis"))
        )
    );
}

#[test]
fn the_pointer_opens_again_the_request_it_showed_or_the_inbox_when_several_wait() {
    let put_off = apply([
        started("first", "aurora"),
        started("second", "borealis"),
        started("third", "borealis"),
        Event::RequestRaised(request("tests", "first")),
        Event::RequestRaised(request("deploy", "second")),
        intent(Intent::ShowNextRequest(RequestIdentifier(
            "tests".to_owned(),
        ))),
        intent(Intent::PutOffRequest),
    ]);
    assert_eq!(Mode::from(&put_off), live("borealis"));

    let listed = after(put_off.clone(), [intent(Intent::EngagePointer)]);
    assert_eq!(listed.panel, Some(PanelForm::Inbox));
    assert!(!listed.has_panel_opened_by_itself);

    let one_left = after(
        put_off,
        [
            Event::RequestWithdrawn(RequestIdentifier("tests".to_owned())),
            intent(Intent::EngagePointer),
        ],
    );
    assert_eq!(
        Mode::from(&one_left),
        opened_by_the_pointer(pending("deploy", "second", "borealis"), 1, 1, None)
    );
}

#[test]
fn the_first_pending_request_follows_the_one_answered() {
    let state = apply([
        started("first", "aurora"),
        started("second", "borealis"),
        Event::RequestRaised(request("tests", "first")),
        Event::RequestRaised(request("deploy", "second")),
        Event::RequestRaised(request("migrate", "second")),
        intent(Intent::ShowNextRequest(RequestIdentifier(
            "tests".to_owned(),
        ))),
        intent(resolve("deploy")),
    ]);

    assert_eq!(
        Mode::from(&state),
        opened_by_the_pointer(
            pending("tests", "first", "aurora"),
            1,
            2,
            Some(pending("migrate", "second", "borealis"))
        )
    );
}

#[test]
fn the_panel_closes_with_the_last_request() {
    let state = apply([
        started("first", "aurora"),
        started("second", "borealis"),
        Event::RequestRaised(request("tests", "first")),
        intent(resolve("tests")),
    ]);

    assert_eq!(Mode::from(&state), live_beside("aurora", 1));
    assert_eq!(state.panel, None);
}

#[test]
fn a_toast_waits_while_a_panel_is_open() {
    let answering = apply([
        started("first", "aurora"),
        started("second", "borealis"),
        started("third", "borealis"),
        Event::RequestRaised(request("tests", "first")),
        updated("second", SessionStatus::Completed),
    ]);
    assert_eq!(
        Mode::from(&answering),
        shown(pending("tests", "first", "aurora"), 1, 1, None)
    );

    let answered = after(answering.clone(), [intent(resolve("tests"))]);
    assert_eq!(Mode::from(&answered), toast(1, "borealis", ToastKind::Done));

    let reported_meanwhile = after(answering, [elapsed(1), intent(resolve("tests"))]);
    assert_eq!(Mode::from(&reported_meanwhile), live_beside("aurora", 1));
}

#[test]
fn a_panel_that_interrupts_a_toast_drops_it_only_when_it_says_done() {
    let done = apply([
        started("first", "aurora"),
        started("second", "borealis"),
        started("third", "borealis"),
        updated("second", SessionStatus::Completed),
        Event::RequestRaised(request("tests", "first")),
        intent(resolve("tests")),
    ]);
    assert_eq!(Mode::from(&done), live_beside("aurora", 1));

    let failed = apply([
        started("first", "aurora"),
        started("second", "borealis"),
        started("third", "borealis"),
        updated("second", SessionStatus::Failed),
        Event::RequestRaised(request("tests", "first")),
        intent(resolve("tests")),
    ]);
    assert_eq!(Mode::from(&failed), toast(1, "borealis", ToastKind::Failed));
}

#[test]
fn resting_on_the_ear_opens_peek_from_idle_and_from_live() {
    let live = apply([started("first", "aurora"), intent(Intent::RestPointer)]);
    assert!(matches!(Mode::from(&live), Mode::Panel(Panel::Peek(_))));

    let idle = apply([
        started("first", "aurora"),
        started("second", "aurora"),
        intent(Intent::RestPointer),
    ]);
    assert!(matches!(Mode::from(&idle), Mode::Panel(Panel::Peek(_))));
}

#[test]
fn resting_opens_nothing_without_an_ear_over_a_toast_or_with_a_request_pending() {
    let nothing = apply([intent(Intent::RestPointer)]);
    assert_eq!(Mode::from(&nothing), Mode::Idle);
    assert_eq!(nothing.panel, None);

    let over_a_toast = apply([
        started("first", "aurora"),
        updated("first", SessionStatus::Completed),
        intent(Intent::RestPointer),
    ]);
    assert_eq!(
        Mode::from(&over_a_toast),
        toast(1, "aurora", ToastKind::Done)
    );

    let put_off = apply([
        started("first", "aurora"),
        started("second", "borealis"),
        Event::RequestRaised(request("tests", "first")),
        intent(Intent::PutOffRequest),
        intent(Intent::RestPointer),
    ]);
    assert_eq!(Mode::from(&put_off), live("borealis"));
    assert_eq!(put_off.panel, None);
}

#[test]
fn peek_lists_the_sessions_under_their_agents_in_the_order_they_came() {
    let state = apply([
        started("first", "borealis"),
        started("second", "aurora"),
        started("third", "borealis"),
        Event::SessionTitled {
            session_identifier: SessionIdentifier("second".to_owned()),
            title: "Refactor the reducer".to_owned(),
        },
        Event::SessionUpdated {
            session_identifier: SessionIdentifier("third".to_owned()),
            status: SessionStatus::Failed,
            reason: Some("the build broke".to_owned()),
            at: EpochMilliseconds(40),
        },
        elapsed(1),
        intent(Intent::RestPointer),
        Event::RequestRaised(request("tests", "first")),
    ]);

    let Mode::Panel(Panel::Peek(peek)) = Mode::from(&state) else {
        panic!("peek is not open");
    };

    assert_eq!(
        peek.listing.agent_groups(),
        [
            PeekGroup {
                agent: agent("aurora"),
                session_count: 1,
                entries: vec![PeekEntry::Session(row(
                    "second",
                    Some("Refactor the reducer"),
                    Priority::Routine
                ))],
                limits: Vec::new(),
            },
            PeekGroup {
                agent: agent("borealis"),
                session_count: 2,
                entries: vec![
                    PeekEntry::Session(SessionRow {
                        reason: Some("run the tests".to_owned()),
                        ..row("first", None, Priority::NeedsYou)
                    }),
                    PeekEntry::Session(SessionRow {
                        reason: Some("the build broke".to_owned()),
                        since: EpochMilliseconds(40),
                        ..row("third", None, Priority::Failed)
                    }),
                ],
                limits: Vec::new(),
            },
        ]
    );
}

#[test]
fn a_row_says_why_only_when_its_session_needs_you_or_failed() {
    let state = apply([
        started("first", "aurora"),
        started("second", "aurora"),
        Event::SessionUpdated {
            session_identifier: SessionIdentifier("first".to_owned()),
            status: SessionStatus::Completed,
            reason: Some("all green".to_owned()),
            at: EpochMilliseconds(0),
        },
        elapsed(1),
        intent(Intent::RestPointer),
    ]);

    let Mode::Panel(Panel::Peek(peek)) = Mode::from(&state) else {
        panic!("peek is not open");
    };

    assert_eq!(
        rows(&peek.listing.agent_groups()[0]),
        [
            row("first", None, Priority::Done),
            row("second", None, Priority::Routine)
        ]
    );
}

#[test]
fn a_toast_of_done_says_how_long_its_session_worked_and_no_other_does() {
    let worked = |events: Vec<Event>| match Mode::from(&apply(events)) {
        Mode::Toast(ShownToast {
            content: ToastContent::Session { worked, .. },
            ..
        }) => worked,
        mode => panic!("no toast is shown: {mode:?}"),
    };

    assert_eq!(
        worked(vec![
            started("first", "aurora"),
            updated_at("first", SessionStatus::Completed, 720_400),
        ]),
        Some(Duration::from_millis(720_400))
    );
    assert_eq!(
        worked(vec![
            started("first", "aurora"),
            updated_at("first", SessionStatus::Failed, 720_400),
        ]),
        None
    );
    assert_eq!(
        worked(vec![
            started("first", "aurora"),
            updated_at("first", SessionStatus::Waiting, 60_000),
            elapsed(1),
            updated_at("first", SessionStatus::Working, 700_000),
            updated_at("first", SessionStatus::Completed, 720_400),
        ]),
        Some(Duration::from_millis(720_400))
    );
    assert_eq!(
        worked(vec![
            started("first", "aurora"),
            updated_at("first", SessionStatus::Completed, 100_000),
            elapsed(1),
            updated_at("first", SessionStatus::Working, 700_000),
            updated_at("first", SessionStatus::Completed, 712_000),
        ]),
        Some(Duration::from_secs(12))
    );
    assert_eq!(
        worked(vec![
            started("first", "aurora"),
            updated_at("first", SessionStatus::Completed, 400),
        ]),
        None
    );
}

#[test]
fn a_toast_says_the_reason_of_its_session_or_its_title() {
    let titled = apply([
        started("first", "aurora"),
        Event::SessionTitled {
            session_identifier: SessionIdentifier("first".to_owned()),
            title: "Refactor the reducer".to_owned(),
        },
        updated("first", SessionStatus::Completed),
    ]);
    assert_eq!(line(&titled), Some("Refactor the reducer".to_owned()));

    let explained = after(
        titled,
        [Event::SessionUpdated {
            session_identifier: SessionIdentifier("first".to_owned()),
            status: SessionStatus::Failed,
            reason: Some("the build broke".to_owned()),
            at: EpochMilliseconds(0),
        }],
    );
    assert_eq!(line(&explained), Some("the build broke".to_owned()));
}

#[test]
fn return_opens_the_selected_row_and_nothing_without_a_selection() {
    let peeking = apply([
        started("first", "aurora"),
        started("second", "aurora"),
        intent(Intent::RestPointer),
    ]);

    let unchanged = after(peeking.clone(), [intent(Intent::ChooseSelectedRow)]);
    assert_eq!(unchanged, peeking);

    let opened = after(
        peeking,
        [
            intent(Intent::SelectNextRow),
            intent(Intent::ChooseSelectedRow),
        ],
    );
    assert_eq!(
        Mode::from(&opened),
        detail_of(SessionIdentifier("first".to_owned()))
    );
}

#[test]
fn the_keys_move_the_selection_through_the_rows_and_stop_at_the_ends() {
    let peeking = apply([
        started("first", "borealis"),
        started("second", "aurora"),
        started("third", "borealis"),
        intent(Intent::RestPointer),
    ]);
    assert_eq!(peeking.peek_selection, None);

    let down = |state| after(state, [intent(Intent::SelectNextRow)]);
    let up = |state| after(state, [intent(Intent::SelectPreviousRow)]);
    let selected = |state: &NotchState| match state.peek_selection.clone() {
        Some(PeekSelection::Session(session)) => Some(session.0),
        _ => None,
    };

    let top = down(peeking.clone());
    assert_eq!(selected(&top), Some("second".to_owned()));
    assert_eq!(selected(&up(top.clone())), Some("second".to_owned()));

    let bottom = down(down(down(top)));
    assert_eq!(selected(&bottom), Some("third".to_owned()));
    assert_eq!(selected(&up(bottom.clone())), Some("first".to_owned()));

    assert_eq!(selected(&up(peeking)), Some("third".to_owned()));

    let closed = after(bottom, [intent(Intent::MovePointerAway)]);
    assert_eq!(closed.peek_selection, None);
}

#[test]
fn the_selection_leaves_with_its_session_and_does_nothing_while_peek_is_closed() {
    let selected = apply([
        started("first", "aurora"),
        started("second", "aurora"),
        intent(Intent::RestPointer),
        intent(Intent::SelectNextRow),
        Event::SessionClosed(SessionIdentifier("first".to_owned())),
    ]);
    assert_eq!(selected.peek_selection, None);

    let working = apply([started("first", "aurora")]);
    let unchanged = after(working.clone(), [intent(Intent::SelectNextRow)]);
    assert_eq!(unchanged, working);
}

#[test]
fn a_status_keeps_its_moment_until_it_changes() {
    let state = apply([
        started("first", "aurora"),
        Event::SessionUpdated {
            session_identifier: SessionIdentifier("first".to_owned()),
            status: SessionStatus::Working,
            reason: None,
            at: EpochMilliseconds(30),
        },
        Event::SessionUpdated {
            session_identifier: SessionIdentifier("first".to_owned()),
            status: SessionStatus::Waiting,
            reason: Some("your review".to_owned()),
            at: EpochMilliseconds(50),
        },
        Event::SessionUpdated {
            session_identifier: SessionIdentifier("first".to_owned()),
            status: SessionStatus::Waiting,
            reason: None,
            at: EpochMilliseconds(70),
        },
    ]);

    assert_eq!(state.sessions[0].since, EpochMilliseconds(50));
    assert_eq!(state.sessions[0].reason, None);
}

#[test]
fn peek_closes_when_the_pointer_moves_away_and_when_the_ear_leaves() {
    let peeking = apply([started("first", "aurora"), intent(Intent::RestPointer)]);

    let engaged_again = after(peeking.clone(), [intent(Intent::EngagePointer)]);
    assert_eq!(engaged_again, peeking);

    let left = after(peeking.clone(), [intent(Intent::MovePointerAway)]);
    assert_eq!(Mode::from(&left), live("aurora"));

    let closed = after(
        peeking,
        [Event::SessionClosed(SessionIdentifier("first".to_owned()))],
    );
    assert_eq!(Mode::from(&closed), Mode::Idle);
    assert_eq!(closed.panel, None);
}

#[test]
fn a_swipe_opens_peek_as_the_user_asked_and_the_other_way_closes_it() {
    let swiped = apply([started("first", "aurora"), intent(Intent::OpenPeek)]);
    let Mode::Panel(Panel::Peek(opened)) = Mode::from(&swiped) else {
        panic!("peek is not open");
    };
    assert!(!opened.has_opened_by_itself);

    let closed = after(swiped.clone(), [intent(Intent::ClosePeek)]);
    assert_eq!(Mode::from(&closed), live("aurora"));
    assert_eq!(closed.panel, None);

    let opened_again = after(closed, [intent(Intent::OpenPeek)]);
    assert!(matches!(
        Mode::from(&opened_again),
        Mode::Panel(Panel::Peek(_))
    ));
}

#[test]
fn a_swipe_opens_peek_only_where_resting_would_and_closes_only_peek() {
    let nothing = apply([intent(Intent::OpenPeek)]);
    assert_eq!(nothing.panel, None);

    let asked = apply([
        started("first", "aurora"),
        Event::RequestRaised(request("tests", "first")),
        intent(Intent::PutOffRequest),
        intent(Intent::OpenPeek),
    ]);
    assert_eq!(asked.panel, None);

    let answering = apply([
        started("first", "aurora"),
        Event::RequestRaised(request("tests", "first")),
    ]);
    assert_eq!(
        after(answering.clone(), [intent(Intent::ClosePeek)]),
        answering
    );

    let in_detail = apply([
        started("first", "aurora"),
        intent(Intent::OpenPeek),
        intent(Intent::OpenSession(SessionIdentifier("first".to_owned()))),
    ]);
    assert_eq!(
        after(in_detail.clone(), [intent(Intent::ClosePeek)]),
        in_detail
    );
}

#[test]
fn a_request_waiting_under_a_swiped_peek_opens_when_it_closes() {
    let waiting = apply([
        started("first", "aurora"),
        intent(Intent::OpenPeek),
        Event::RequestRaised(request("tests", "first")),
    ]);
    assert!(matches!(Mode::from(&waiting), Mode::Panel(Panel::Peek(_))));

    let closed = after(waiting, [intent(Intent::ClosePeek)]);
    let Mode::Panel(Panel::Request(shown)) = Mode::from(&closed) else {
        panic!("the request is not shown");
    };
    assert!(shown.has_opened_by_itself);
}

#[test]
fn a_request_that_arrives_under_peek_opens_its_panel_when_peek_closes() {
    let asked = apply([
        started("first", "aurora"),
        intent(Intent::RestPointer),
        Event::RequestRaised(request("tests", "first")),
    ]);
    assert!(matches!(Mode::from(&asked), Mode::Panel(Panel::Peek(_))));

    let left = after(asked, [intent(Intent::MovePointerAway)]);
    assert_eq!(
        Mode::from(&left),
        shown(pending("tests", "first", "aurora"), 1, 1, None)
    );
}

#[test]
fn opening_a_session_row_shows_its_detail() {
    let peeking = apply([
        started("first", "aurora"),
        started("second", "borealis"),
        intent(Intent::RestPointer),
    ]);
    let second = SessionIdentifier("second".to_owned());

    let unknown = after(
        peeking.clone(),
        [intent(Intent::OpenSession(SessionIdentifier(
            "unknown".to_owned(),
        )))],
    );
    assert_eq!(unknown, peeking);

    let detailed = after(peeking, [intent(Intent::OpenSession(second.clone()))]);
    assert_eq!(Mode::from(&detailed), detail_of(second.clone()));

    let gone = after(detailed.clone(), [Event::SessionClosed(second)]);
    assert!(matches!(Mode::from(&gone), Mode::Panel(Panel::Peek(_))));

    let left = after(detailed, [intent(Intent::MovePointerAway)]);
    assert_eq!(Mode::from(&left), live_beside("aurora", 1));
}

#[test]
fn back_returns_to_peek_and_dismiss_removes_only_a_finished_session() {
    let first = SessionIdentifier("first".to_owned());
    let detailed = apply([
        started("first", "aurora"),
        started("second", "borealis"),
        intent(Intent::RestPointer),
        intent(Intent::OpenSession(first.clone())),
    ]);

    let back = after(detailed.clone(), [intent(Intent::ShowSessions)]);
    assert!(matches!(Mode::from(&back), Mode::Panel(Panel::Peek(_))));
    assert_eq!(
        back.peek_selection,
        Some(PeekSelection::Session(first.clone()))
    );

    let still_working = after(
        detailed.clone(),
        [intent(Intent::DismissSession(first.clone()))],
    );
    assert_eq!(still_working, detailed);

    let finished = after(detailed, [updated("first", SessionStatus::Failed)]);
    let Mode::Panel(Panel::Detail(detail)) = Mode::from(&finished) else {
        panic!("detail is not open");
    };
    assert!(detail.can_be_dismissed);
    assert_eq!(detail.row.priority, Priority::Failed);

    let dismissed = after(finished, [intent(Intent::DismissSession(first))]);
    assert!(matches!(
        Mode::from(&dismissed),
        Mode::Panel(Panel::Peek(_))
    ));
    assert_eq!(dismissed.sessions.len(), 1);
    assert!(dismissed.toasts.is_empty());
}

#[test]
fn a_session_is_dismissed_only_from_its_own_detail_and_never_while_it_asks() {
    let first = SessionIdentifier("first".to_owned());
    let finished = apply([
        started("first", "aurora"),
        started("second", "borealis"),
        updated("first", SessionStatus::Completed),
        elapsed(1),
        intent(Intent::RestPointer),
    ]);

    let from_peek = after(
        finished.clone(),
        [intent(Intent::DismissSession(first.clone()))],
    );
    assert_eq!(from_peek, finished);

    let asking = after(
        finished,
        [
            intent(Intent::OpenSession(first.clone())),
            Event::RequestRaised(request("tests", "first")),
        ],
    );
    let Mode::Panel(Panel::Detail(detail)) = Mode::from(&asking) else {
        panic!("detail is not open");
    };
    assert!(!detail.can_be_dismissed);

    let unchanged = after(asking.clone(), [intent(Intent::DismissSession(first))]);
    assert_eq!(unchanged, asking);
}

#[test]
fn a_dismissed_session_comes_back_when_it_works_again() {
    let first = SessionIdentifier("first".to_owned());
    let dismissed = apply([
        started("first", "aurora"),
        started("second", "borealis"),
        updated("first", SessionStatus::Completed),
        elapsed(1),
        intent(Intent::RestPointer),
        intent(Intent::OpenSession(first.clone())),
        intent(Intent::DismissSession(first.clone())),
    ]);
    assert_eq!(dismissed.sessions.len(), 1);

    let completed_again = after(
        dismissed.clone(),
        [updated("first", SessionStatus::Completed)],
    );
    assert_eq!(completed_again.sessions.len(), 1);

    let working = after(
        dismissed.clone(),
        [updated("first", SessionStatus::Working)],
    );
    assert_eq!(working.sessions.len(), 2);
    assert!(working.dismissed_sessions.is_empty());
    assert_eq!(
        working.session(&first).map(|session| session.status),
        Some(SessionStatus::Working)
    );

    let closed = after(dismissed, [Event::SessionClosed(first.clone())]);
    assert!(closed.dismissed_sessions.is_empty());

    let all_dismissed = apply([
        started("first", "aurora"),
        updated("first", SessionStatus::Failed),
        intent(Intent::DismissFinishedSessions),
        updated("first", SessionStatus::Working),
    ]);
    assert_eq!(all_dismissed.sessions.len(), 1);
}

#[test]
fn only_the_hundred_sessions_dismissed_last_are_remembered() {
    let dismissed = apply((0..=100).flat_map(|number| {
        let session_identifier = format!("session{number}");
        [
            started(&session_identifier, "aurora"),
            updated(&session_identifier, SessionStatus::Completed),
            intent(Intent::DismissFinishedSessions),
        ]
    }));
    assert_eq!(dismissed.dismissed_sessions.len(), 100);

    let oldest = after(
        dismissed.clone(),
        [
            updated("session0", SessionStatus::Working),
            Event::RequestRaised(request("tests", "session0")),
        ],
    );
    assert!(oldest.sessions.is_empty());
    assert!(oldest.requests.is_empty());

    let next = after(dismissed, [updated("session1", SessionStatus::Working)]);
    assert_eq!(next.sessions.len(), 1);
}

#[test]
fn back_does_nothing_outside_detail() {
    let peeking = apply([started("first", "aurora"), intent(Intent::RestPointer)]);

    let unchanged = after(peeking.clone(), [intent(Intent::ShowSessions)]);

    assert_eq!(unchanged, peeking);
}

#[test]
fn back_returns_to_peek_from_detail_and_does_nothing_in_any_other_mode() {
    for (situation, state) in panels_that_take_keys() {
        let back = reduce(state.clone(), intent(Intent::ShowSessions));

        if situation == "detail" {
            assert!(matches!(Mode::from(&back), Mode::Panel(Panel::Peek(_))));
            assert_eq!(
                back.peek_selection,
                Some(PeekSelection::Session(SessionIdentifier(
                    "first".to_owned()
                )))
            );
        } else {
            assert_eq!(back, state, "{situation}");
        }
    }
}

#[test]
fn esc_does_in_every_panel_that_takes_keys_what_closing_it_does_and_detail_goes_back() {
    let closing = [
        Intent::MovePointerAway,
        Intent::ShowSessions,
        Intent::MovePointerAway,
        Intent::PutOffRequest,
        Intent::CloseMenu,
        Intent::CloseMenu,
        Intent::CloseCommandBar,
        Intent::CloseIntroduction,
        Intent::PutOffRequest,
    ];

    for ((situation, state), same_as) in panels_that_take_keys().into_iter().zip(closing) {
        let stepped_back = reduce(state.clone(), intent(Intent::StepBack));

        assert_ne!(stepped_back, state, "{situation}");
        assert_eq!(stepped_back, reduce(state, intent(same_as)), "{situation}");
    }
}

#[test]
fn esc_leaves_the_notch_where_the_user_came_from_or_at_rest() {
    let outcomes: Vec<_> = panels_that_take_keys()
        .into_iter()
        .map(|(situation, state)| {
            let stepped_back = reduce(state, intent(Intent::StepBack));
            (situation, Mode::from(&stepped_back), stepped_back)
        })
        .collect();

    let [
        (_, peek_closed, _),
        (_, back_in_peek, from_detail),
        (_, waiting, _),
        (_, put_off, with_two_pending),
        (_, menu_closed, _),
        (_, menu_over_the_request_closed, over_the_request),
        (_, bar_closed, _),
        (_, introduction_closed, _),
        (_, introduction_again, _),
    ] = <[_; 9]>::try_from(outcomes).expect("one outcome per panel");

    assert_eq!(peek_closed, live_beside("aurora", 1));
    assert!(matches!(back_in_peek, Mode::Panel(Panel::Peek(_))));
    assert_eq!(
        from_detail.peek_selection,
        Some(PeekSelection::Session(SessionIdentifier(
            "first".to_owned()
        )))
    );
    assert_eq!(
        waiting,
        shown(pending("tests", "first", "aurora"), 1, 1, None)
    );
    assert_eq!(put_off, Mode::Idle);
    assert_eq!(with_two_pending.requests.len(), 2);
    assert_eq!(menu_closed, live_beside("aurora", 1));
    assert!(matches!(
        menu_over_the_request_closed,
        Mode::Panel(Panel::Request(_))
    ));
    assert!(over_the_request.has_panel_opened_by_itself);
    assert_eq!(bar_closed, live_beside("aurora", 1));
    assert_eq!(introduction_closed, Mode::Idle);
    assert_eq!(
        introduction_again,
        introduction(IntroductionStep::Welcome, 1)
    );
}

#[test]
fn only_detail_and_peek_after_back_keep_the_keys_where_the_panel_they_came_from_was() {
    for (situation, state) in panels_that_take_keys() {
        assert_eq!(
            Mode::from(&state).keeps_the_keys_where_the_panel_was(),
            situation == "detail",
            "{situation}"
        );
        let back = reduce(state, intent(Intent::ShowSessions));
        assert_eq!(
            Mode::from(&back).keeps_the_keys_where_the_panel_was(),
            situation == "detail",
            "{situation}"
        );
    }
}

#[test]
fn a_request_never_keeps_the_keys_where_a_detail_was() {
    let first = SessionIdentifier("first".to_owned());
    let detailed = apply([
        started("first", "aurora"),
        intent(Intent::RestPointer),
        intent(Intent::OpenSession(first.clone())),
    ]);
    let asked = after(detailed, [Event::RequestRaised(request("tests", "first"))]);
    assert!(Mode::from(&asked).keeps_the_keys_where_the_panel_was());

    for opening in [
        intent(Intent::MovePointerAway),
        intent(Intent::StepBack),
        intent(Intent::ShowSessions),
    ] {
        let opened = after(asked.clone(), [opening.clone()]);
        let reached = if opened.panel == Some(PanelForm::Peek) {
            after(opened, [intent(Intent::OpenSession(first.clone()))])
        } else {
            opened
        };
        assert!(
            matches!(Mode::from(&reached), Mode::Panel(Panel::Request(_))),
            "{opening:?}"
        );
        assert!(
            !Mode::from(&reached).keeps_the_keys_where_the_panel_was(),
            "{opening:?}"
        );
    }
    let from_the_bar = after(
        asked,
        [
            intent(Intent::ToggleCommandBar),
            intent(Intent::RunCommand(crate::command::Command::ShowRequest(
                RequestIdentifier("tests".to_owned()),
            ))),
        ],
    );
    assert!(matches!(
        Mode::from(&from_the_bar),
        Mode::Panel(Panel::Request(_))
    ));
    assert!(!Mode::from(&from_the_bar).keeps_the_keys_where_the_panel_was());
}

#[test]
fn esc_changes_nothing_while_no_panel_is_open() {
    for state in [
        apply([started("first", "aurora")]),
        apply([
            started("first", "aurora"),
            Event::RequestRaised(request("tests", "first")),
            intent(Intent::PutOffRequest),
        ]),
    ] {
        assert_eq!(reduce(state.clone(), intent(Intent::StepBack)), state);
    }
}

#[test]
fn a_session_row_opens_nothing_while_peek_is_closed() {
    let working = apply([started("first", "aurora")]);

    let unchanged = after(
        working.clone(),
        [intent(Intent::OpenSession(SessionIdentifier(
            "first".to_owned(),
        )))],
    );

    assert_eq!(unchanged, working);
}

#[test]
fn opening_the_row_of_a_session_that_asks_shows_its_request() {
    let state = apply([
        started("first", "aurora"),
        started("second", "borealis"),
        intent(Intent::RestPointer),
        Event::RequestRaised(request("tests", "first")),
        Event::RequestRaised(request("deploy", "second")),
        intent(Intent::OpenSession(SessionIdentifier("second".to_owned()))),
    ]);

    assert_eq!(
        Mode::from(&state),
        opened_by_the_pointer(
            pending("deploy", "second", "borealis"),
            2,
            2,
            Some(pending("tests", "first", "aurora"))
        )
    );
}

#[test]
fn the_menu_opens_on_the_ear_and_counts_the_finished_sessions() {
    let nothing = apply([intent(Intent::OpenMenu)]);
    assert_eq!(nothing.panel, None);

    let over_a_toast = apply([
        started("first", "aurora"),
        updated("first", SessionStatus::Completed),
        intent(Intent::OpenMenu),
    ]);
    assert_eq!(over_a_toast.panel, None);

    let open = apply([
        started("first", "aurora"),
        started("second", "borealis"),
        started("third", "borealis"),
        updated("first", SessionStatus::Completed),
        updated("second", SessionStatus::Failed),
        elapsed(1),
        elapsed(2),
        intent(Intent::RestPointer),
        intent(Intent::OpenMenu),
    ]);
    assert_eq!(
        Mode::from(&open),
        Mode::Panel(Panel::Menu(Menu {
            dismissible_count: 2,
            hides_until_needed: false,
        }))
    );

    let dismissed = after(open.clone(), [intent(Intent::DismissFinishedSessions)]);
    assert_eq!(
        Mode::from(&dismissed),
        Mode::Panel(Panel::Menu(Menu {
            dismissible_count: 0,
            hides_until_needed: false,
        }))
    );

    let closed = after(open.clone(), [intent(Intent::CloseMenu)]);
    assert_eq!(Mode::from(&closed), live("borealis"));

    let left = after(open, [intent(Intent::MovePointerAway)]);
    assert_eq!(Mode::from(&left), live("borealis"));
}

#[test]
fn a_dismissed_session_comes_back_with_its_title_when_it_waits_and_anew_when_it_starts() {
    let first = SessionIdentifier("first".to_owned());
    let dismissed = apply([
        started("first", "aurora"),
        updated("first", SessionStatus::Completed),
        elapsed(1),
        intent(Intent::DismissFinishedSessions),
        Event::SessionTitled {
            session_identifier: first.clone(),
            title: "Refactor the reducer".to_owned(),
        },
        updated("first", SessionStatus::Failed),
    ]);
    assert!(dismissed.sessions.is_empty());
    assert_eq!(Mode::from(&dismissed), Mode::Idle);
    assert!(dismissed.toasts.is_empty());

    let waiting = after(
        dismissed.clone(),
        [updated("first", SessionStatus::Waiting)],
    );
    assert!(waiting.dismissed_sessions.is_empty());
    assert_eq!(
        waiting
            .session(&first)
            .and_then(|session| session.title.clone()),
        Some("Refactor the reducer".to_owned())
    );
    assert!(matches!(Mode::from(&waiting), Mode::Toast(_)));

    let started_again = after(dismissed, [started("first", "aurora")]);
    assert!(started_again.dismissed_sessions.is_empty());
    assert_eq!(started_again.sessions.len(), 1);
    assert_eq!(
        started_again.session(&first).map(|session| session.status),
        Some(SessionStatus::Working)
    );
}

#[test]
fn a_dismissed_session_comes_back_when_it_asks_with_the_last_status_it_reported() {
    let first = SessionIdentifier("first".to_owned());
    let dismissed = apply([
        started("first", "aurora"),
        updated("first", SessionStatus::Failed),
        intent(Intent::DismissFinishedSessions),
        updated("first", SessionStatus::Completed),
    ]);
    assert!(dismissed.sessions.is_empty());
    assert_eq!(dismissed.dismissed_sessions.len(), 1);
    assert!(dismissed.toasts.is_empty());

    let asked = after(dismissed, [Event::RequestRaised(request("tests", "first"))]);
    assert!(asked.dismissed_sessions.is_empty());
    assert_eq!(asked.requests.len(), 1);
    assert_eq!(
        asked.session(&first).map(|session| session.status),
        Some(SessionStatus::Completed)
    );
    assert!(matches!(Mode::from(&asked), Mode::Panel(Panel::Request(_))));

    let withdrawn = after(
        asked,
        [Event::RequestWithdrawn(RequestIdentifier(
            "tests".to_owned(),
        ))],
    );
    assert!(withdrawn.session(&first).is_some());
    assert!(withdrawn.requests.is_empty());
}

#[test]
fn a_session_dismissed_from_detail_comes_back_under_peek_and_its_request_waits() {
    let first = SessionIdentifier("first".to_owned());
    let dismissed = apply([
        started("first", "aurora"),
        started("second", "aurora"),
        updated("first", SessionStatus::Completed),
        elapsed(1),
        intent(Intent::RestPointer),
        intent(Intent::OpenSession(first.clone())),
        intent(Intent::DismissSession(first.clone())),
    ]);
    assert_eq!(dismissed.dismissed_sessions.len(), 1);
    assert!(matches!(
        Mode::from(&dismissed),
        Mode::Panel(Panel::Peek(_))
    ));

    let asked = after(dismissed, [Event::RequestRaised(request("tests", "first"))]);
    assert!(asked.session(&first).is_some());
    assert!(matches!(Mode::from(&asked), Mode::Panel(Panel::Peek(_))));

    let away = after(asked, [intent(Intent::MovePointerAway)]);
    assert!(matches!(Mode::from(&away), Mode::Panel(Panel::Request(_))));
}

#[test]
fn the_menu_neither_counts_nor_dismisses_a_finished_session_that_still_asks() {
    let open = apply([
        started("first", "aurora"),
        started("second", "aurora"),
        started("third", "borealis"),
        Event::RequestRaised(request("tests", "first")),
        intent(Intent::PutOffRequest),
        updated("first", SessionStatus::Failed),
        updated("second", SessionStatus::Completed),
        elapsed(1),
        elapsed(2),
        intent(Intent::OpenMenu),
    ]);
    assert_eq!(
        Mode::from(&open),
        Mode::Panel(Panel::Menu(Menu {
            dismissible_count: 1,
            hides_until_needed: false,
        }))
    );

    let dismissed = after(open, [intent(Intent::DismissFinishedSessions)]);
    assert_eq!(dismissed.sessions.len(), 2);
    assert_eq!(dismissed.requests.len(), 1);
    assert!(
        dismissed
            .session(&SessionIdentifier("first".to_owned()))
            .is_some()
    );
}

#[test]
fn the_menu_opens_over_a_request_that_was_put_off_and_leaves_it_put_off() {
    let put_off = apply([
        started("first", "aurora"),
        started("second", "borealis"),
        started("third", "borealis"),
        Event::RequestRaised(request("tests", "first")),
        intent(Intent::PutOffRequest),
        intent(Intent::OpenMenu),
    ]);
    assert!(matches!(Mode::from(&put_off), Mode::Panel(Panel::Menu(_))));

    let closed = after(put_off, [intent(Intent::CloseMenu)]);
    assert_eq!(Mode::from(&closed), live_beside("borealis", 1));
    assert_eq!(closed.requests.len(), 1);
}

#[test]
fn the_menu_opens_over_a_request_and_gives_it_back_and_does_not_open_over_a_detail() {
    let answering = apply([
        started("first", "aurora"),
        started("second", "aurora"),
        Event::RequestRaised(request("tests", "first")),
        Event::RequestRaised(request("deploy", "second")),
        intent(Intent::ShowNextRequest(RequestIdentifier(
            "tests".to_owned(),
        ))),
    ]);
    let over_the_request = after(answering.clone(), [intent(Intent::OpenMenu)]);
    assert!(matches!(
        Mode::from(&over_the_request),
        Mode::Panel(Panel::Menu(_))
    ));
    assert!(!over_the_request.has_panel_opened_by_itself);

    assert!(!answering.has_panel_opened_by_itself);
    let closed = after(over_the_request, [intent(Intent::CloseMenu)]);
    assert_eq!(closed.shown_request, answering.shown_request);
    assert_eq!(closed.panel, Some(PanelForm::Request));
    assert!(closed.has_panel_opened_by_itself);
    assert!(closed.waiting_requests.is_empty());

    let detailed = apply([
        started("first", "aurora"),
        intent(Intent::RestPointer),
        intent(Intent::OpenSession(SessionIdentifier("first".to_owned()))),
    ]);
    assert_eq!(
        after(detailed.clone(), [intent(Intent::OpenMenu)]),
        detailed
    );
}

#[test]
fn a_request_that_takes_the_place_of_another_by_itself_opened_by_itself() {
    let answering = apply([
        started("first", "aurora"),
        started("second", "aurora"),
        started("third", "aurora"),
        Event::RequestRaised(request("tests", "first")),
        Event::RequestRaised(request("deploy", "second")),
        Event::RequestRaised(request("release", "third")),
    ]);
    assert!(answering.has_panel_opened_by_itself);
    let opened = after(
        answering,
        [intent(Intent::ShowNextRequest(RequestIdentifier(
            "tests".to_owned(),
        )))],
    );
    assert_eq!(
        opened.shown_request,
        Some(RequestIdentifier("deploy".to_owned()))
    );
    assert!(!opened.has_panel_opened_by_itself);

    let withdrawn = after(
        opened.clone(),
        [Event::RequestWithdrawn(RequestIdentifier(
            "deploy".to_owned(),
        ))],
    );
    assert_ne!(withdrawn.shown_request, opened.shown_request);
    assert_eq!(withdrawn.panel, Some(PanelForm::Request));
    assert!(withdrawn.has_panel_opened_by_itself);

    let seen_late = after(
        withdrawn.clone(),
        [intent(Intent::ShowNextRequest(RequestIdentifier(
            "deploy".to_owned(),
        )))],
    );
    assert_eq!(seen_late, withdrawn);

    let closed = after(
        opened.clone(),
        [Event::SessionClosed(SessionIdentifier("second".to_owned()))],
    );
    assert_ne!(closed.shown_request, opened.shown_request);
    assert_eq!(closed.panel, Some(PanelForm::Request));
    assert!(closed.has_panel_opened_by_itself);

    let answered = after(
        withdrawn,
        [intent(Intent::ResolveRequest {
            request_identifier: RequestIdentifier("tests".to_owned()),
            option_identifier: OptionIdentifier("allow".to_owned()),
        })],
    );
    assert_eq!(answered.panel, Some(PanelForm::Request));
    assert!(!answered.has_panel_opened_by_itself);
}

#[test]
fn the_menu_over_a_request_keeps_the_requests_behind_it() {
    let over_the_request = apply([
        started("first", "aurora"),
        started("second", "aurora"),
        Event::RequestRaised(request("tests", "first")),
        Event::RequestRaised(request("deploy", "second")),
        intent(Intent::OpenMenu),
        Event::RequestWithdrawn(RequestIdentifier("tests".to_owned())),
    ]);
    assert!(matches!(
        Mode::from(&over_the_request),
        Mode::Panel(Panel::Menu(_))
    ));

    let closed = after(over_the_request, [intent(Intent::CloseMenu)]);
    assert_eq!(
        closed.shown_request,
        Some(RequestIdentifier("deploy".to_owned()))
    );
    assert_eq!(closed.panel, Some(PanelForm::Request));
    assert!(closed.has_panel_opened_by_itself);
}

#[test]
fn the_next_request_that_waited_opens_when_the_first_one_left() {
    let waiting = apply([
        started("first", "aurora"),
        started("second", "aurora"),
        intent(Intent::RestPointer),
        Event::RequestRaised(request("tests", "first")),
        Event::RequestRaised(request("deploy", "second")),
        Event::RequestWithdrawn(RequestIdentifier("tests".to_owned())),
        intent(Intent::MovePointerAway),
    ]);
    let Mode::Panel(Panel::Request(shown)) = Mode::from(&waiting) else {
        panic!("the request that still waits is not shown");
    };
    assert_eq!(
        shown.request.identifier,
        RequestIdentifier("deploy".to_owned())
    );
    assert!(shown.has_opened_by_itself);

    let over_a_request = apply([
        started("first", "aurora"),
        started("second", "aurora"),
        intent(Intent::RestPointer),
        intent(Intent::OpenSession(SessionIdentifier("first".to_owned()))),
        intent(Intent::ShowSessions),
        Event::RequestRaised(request("tests", "first")),
        intent(Intent::OpenSession(SessionIdentifier("first".to_owned()))),
    ]);
    let Mode::Panel(Panel::Request(asked)) = Mode::from(&over_a_request) else {
        panic!("the request of the row is not shown");
    };
    assert!(!asked.has_opened_by_itself);

    let back_from_the_menu = after(
        over_a_request,
        [
            intent(Intent::OpenMenu),
            Event::RequestRaised(request("deploy", "second")),
            Event::RequestWithdrawn(RequestIdentifier("tests".to_owned())),
            intent(Intent::CloseMenu),
        ],
    );
    let Mode::Panel(Panel::Request(returned)) = Mode::from(&back_from_the_menu) else {
        panic!("the request that arrived under the menu is not shown");
    };
    assert_eq!(
        returned.request.identifier,
        RequestIdentifier("deploy".to_owned())
    );
    assert!(returned.has_opened_by_itself);
}

#[test]
fn a_request_that_waited_under_the_menu_opens_and_one_that_left_does_not() {
    let put_off = apply([
        started("first", "aurora"),
        started("second", "aurora"),
        started("third", "borealis"),
        Event::RequestRaised(request("tests", "first")),
        intent(Intent::PutOffRequest),
        intent(Intent::OpenMenu),
        Event::RequestRaised(request("deploy", "second")),
    ]);
    assert_eq!(
        put_off.waiting_requests,
        [RequestIdentifier("deploy".to_owned())]
    );

    let arrived = after(put_off.clone(), [intent(Intent::CloseMenu)]);
    let Mode::Panel(Panel::Inbox(inbox)) = Mode::from(&arrived) else {
        panic!("two requests that wait are not listed");
    };
    assert!(inbox.has_opened_by_itself);
    assert_eq!(
        arrived.inbox_selection,
        Some(InboxSubject::Request(RequestIdentifier(
            "deploy".to_owned()
        )))
    );

    let withdrawn = after(
        put_off,
        [
            Event::RequestWithdrawn(RequestIdentifier("deploy".to_owned())),
            intent(Intent::CloseMenu),
        ],
    );
    assert_eq!(Mode::from(&withdrawn), live_beside("aurora", 1));
    assert_eq!(withdrawn.requests.len(), 1);
}

#[test]
fn only_a_panel_nobody_asked_for_says_it_opened_by_itself() {
    let rested = apply([started("first", "aurora"), intent(Intent::RestPointer)]);
    let Mode::Panel(Panel::Peek(by_rest)) = Mode::from(&rested) else {
        panic!("peek is not open");
    };
    assert!(by_rest.has_opened_by_itself);

    let back = after(
        rested.clone(),
        [
            intent(Intent::OpenSession(SessionIdentifier("first".to_owned()))),
            intent(Intent::ShowSessions),
        ],
    );
    let Mode::Panel(Panel::Peek(by_back)) = Mode::from(&back) else {
        panic!("peek is not open");
    };
    assert!(!by_back.has_opened_by_itself);

    let menu = after(rested, [intent(Intent::OpenMenu)]);
    assert!(!menu.has_panel_opened_by_itself);
}

#[test]
fn the_menu_keeps_a_request_waiting_and_closes_when_the_notch_hides() {
    let asked = apply([
        started("first", "aurora"),
        intent(Intent::OpenMenu),
        Event::RequestRaised(request("tests", "first")),
    ]);
    assert!(matches!(Mode::from(&asked), Mode::Panel(Panel::Menu(_))));

    let closed = after(asked, [intent(Intent::CloseMenu)]);
    assert_eq!(
        Mode::from(&closed),
        shown(pending("tests", "first", "aurora"), 1, 1, None)
    );

    let hidden = apply([
        started("first", "aurora"),
        intent(Intent::OpenMenu),
        hiding_until_needed(),
    ]);
    assert_eq!(Mode::from(&hidden), Mode::Hidden);
    assert_eq!(hidden.panel, None);

    let unchanged = after(hidden.clone(), [intent(Intent::CloseMenu)]);
    assert_eq!(unchanged, hidden);
}

#[test]
fn hiding_until_needed_draws_nothing_until_a_session_needs_you_or_fails() {
    let hidden = apply([
        hiding_until_needed(),
        started("first", "aurora"),
        started("second", "borealis"),
        intent(Intent::RestPointer),
    ]);
    assert_eq!(Mode::from(&hidden), Mode::Hidden);
    assert_eq!(hidden.panel, None);

    let completed = after(hidden, [updated("first", SessionStatus::Completed)]);
    assert_eq!(Mode::from(&completed), Mode::Hidden);
    assert!(completed.toasts.is_empty());

    let failed = after(
        completed.clone(),
        [updated("second", SessionStatus::Failed)],
    );
    assert_eq!(Mode::from(&failed), toast(2, "borealis", ToastKind::Failed));
    assert_eq!(Mode::from(&after(failed, [elapsed(2)])), Mode::Idle);

    let waiting = after(
        completed.clone(),
        [updated("second", SessionStatus::Waiting)],
    );
    assert_eq!(
        Mode::from(&waiting),
        toast(2, "borealis", ToastKind::NeedsYou)
    );

    let asked = after(
        completed,
        [Event::RequestRaised(request("tests", "second"))],
    );
    assert!(matches!(Mode::from(&asked), Mode::Panel(Panel::Inbox(_))));
}

#[test]
fn turning_hiding_on_closes_peek_and_detail_and_drops_the_toasts_that_wait() {
    let peeking = apply([
        started("first", "aurora"),
        intent(Intent::RestPointer),
        hiding_until_needed(),
    ]);
    assert_eq!(Mode::from(&peeking), Mode::Hidden);
    assert_eq!(peeking.panel, None);

    let detailed = apply([
        started("first", "aurora"),
        intent(Intent::RestPointer),
        intent(Intent::OpenSession(SessionIdentifier("first".to_owned()))),
        hiding_until_needed(),
    ]);
    assert_eq!(Mode::from(&detailed), Mode::Hidden);
    assert_eq!(detailed.panel, None);

    let finished = apply([
        started("first", "aurora"),
        updated("first", SessionStatus::Completed),
        hiding_until_needed(),
    ]);
    assert_eq!(Mode::from(&finished), Mode::Hidden);
    assert!(finished.toasts.is_empty());
}

#[test]
fn a_full_screen_application_in_front_hides_the_notch_while_the_preference_is_on() {
    let in_front = Event::SignalReceived(Signal::FullScreenChanged { is_in_front: true });
    let behind = Event::SignalReceived(Signal::FullScreenChanged { is_in_front: false });

    let hidden = apply([started("first", "aurora"), in_front.clone()]);
    assert_eq!(Mode::from(&hidden), Mode::Hidden);

    let failed = after(hidden.clone(), [updated("first", SessionStatus::Failed)]);
    assert_eq!(Mode::from(&failed), toast(1, "aurora", ToastKind::Failed));

    let restored = after(hidden, [behind]);
    assert_eq!(Mode::from(&restored), live("aurora"));

    let shown_in_full_screen = apply([
        intent(Intent::ChangePreference(
            PreferenceChange::HidesInFullScreen(false),
        )),
        started("first", "aurora"),
        in_front,
    ]);
    assert_eq!(Mode::from(&shown_in_full_screen), live("aurora"));
}

#[test]
fn an_application_that_fills_the_screen_hides_the_notch_only_while_it_is_counted() {
    let filling = Event::SignalReceived(Signal::ScreenFillingChanged { is_in_front: true });
    let counting = intent(Intent::ChangePreference(
        PreferenceChange::CountsAppsThatFillTheScreen(true),
    ));

    let not_counted = apply([started("first", "aurora"), filling.clone()]);
    assert_eq!(Mode::from(&not_counted), live("aurora"));

    let hidden = after(not_counted, [counting.clone()]);
    assert_eq!(Mode::from(&hidden), Mode::Hidden);

    let failed = after(hidden.clone(), [updated("first", SessionStatus::Failed)]);
    assert_eq!(Mode::from(&failed), toast(1, "aurora", ToastKind::Failed));

    let restored = after(
        hidden,
        [Event::SignalReceived(Signal::ScreenFillingChanged {
            is_in_front: false,
        })],
    );
    assert_eq!(Mode::from(&restored), live("aurora"));

    let shown_while_full_screen_is_not_hidden = apply([
        intent(Intent::ChangePreference(
            PreferenceChange::HidesInFullScreen(false),
        )),
        counting,
        started("first", "aurora"),
        filling,
    ]);
    assert_eq!(
        Mode::from(&shown_while_full_screen_is_not_hidden),
        live("aurora")
    );
}

#[test]
fn a_new_notch_introduces_itself_one_step_at_a_time_and_only_once() {
    let welcome = introducing();
    assert_eq!(
        Mode::from(&welcome),
        introduction(IntroductionStep::Welcome, 1)
    );

    let agents = reduce(welcome, intent(Intent::ContinueIntroduction));
    assert_eq!(
        Mode::from(&agents),
        introduction(IntroductionStep::Agents, 2)
    );

    let keyboard = reduce(agents, intent(Intent::ContinueIntroduction));
    assert_eq!(
        Mode::from(&keyboard),
        introduction(IntroductionStep::Keyboard, 3)
    );

    let ended = reduce(keyboard, intent(Intent::ContinueIntroduction));
    assert_eq!(ended.introduction, None);
    assert_eq!(Mode::from(&ended), Mode::Idle);

    let still_ended = reduce(ended, intent(Intent::ContinueIntroduction));
    assert_eq!(still_ended.introduction, None);
}

#[test]
fn the_introduction_closes_at_any_step_and_does_not_come_back() {
    for step in IntroductionStep::ALL {
        let shown = NotchState {
            introduction: Some(step),
            ..NotchState::default()
        };

        let closed = reduce(shown, intent(Intent::CloseIntroduction));

        assert_eq!(closed.introduction, None);
        assert_eq!(Mode::from(&closed), Mode::Idle);
        assert_eq!(
            Mode::from(&after(closed, [started("first", "aurora")])),
            Mode::Idle
        );
    }
}

#[test]
fn the_introduction_lists_the_included_agents_and_teaches_the_shortcut_the_user_has() {
    let shortcut = Shortcut {
        key: "K".to_owned(),
        holds_command: true,
        holds_control: false,
        holds_option: false,
        holds_shift: false,
    };
    let changed = reduce(
        introducing(),
        intent(Intent::ChangePreference(PreferenceChange::CommandShortcut(
            shortcut.clone(),
        ))),
    );

    let Mode::Panel(Panel::Introduction(shown)) = Mode::from(&changed) else {
        panic!("the introduction is not shown");
    };
    let names: Vec<&str> = shown
        .agents
        .iter()
        .map(|agent| agent.identity.display_name.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "Claude Code",
            "Codex",
            "Gemini CLI",
            "Cursor",
            "OpenCode",
            "Copilot CLI",
            "Antigravity CLI",
            "Grok Build",
            "Kiro CLI",
            "Kimi Code",
            "Mistral Vibe",
            "Qoder CLI",
            "Qwen Code",
            "ZCode",
            "Devin CLI",
            "CodeBuddy Code",
            "Droid",
            "Codewhale",
            "Hermes Agent",
            "Trae",
            "QoderWork",
            "QwenWork"
        ]
    );
    assert!(shown.agents.iter().all(|agent| !agent.is_marked));
    assert_eq!(shown.shortcut, shortcut);
}

#[test]
fn a_request_is_shown_over_the_introduction_which_waits_at_its_step() {
    let asked = after(
        introducing(),
        [
            intent(Intent::ContinueIntroduction),
            started("first", "aurora"),
            Event::RequestRaised(request("tests", "first")),
        ],
    );
    assert_eq!(
        Mode::from(&asked),
        shown(pending("tests", "first", "aurora"), 1, 1, None)
    );

    let untouched = after(
        asked.clone(),
        [
            intent(Intent::ContinueIntroduction),
            intent(Intent::CloseIntroduction),
        ],
    );
    assert_eq!(untouched.introduction, Some(IntroductionStep::Agents));

    let answered = reduce(asked, intent(resolve("tests")));
    assert_eq!(
        Mode::from(&answered),
        introduction(IntroductionStep::Agents, 2)
    );
}

#[test]
fn a_request_put_off_over_the_introduction_waits_on_the_ear_until_it_ends() {
    let put_off = after(
        introducing(),
        [
            intent(Intent::ContinueIntroduction),
            started("first", "aurora"),
            Event::RequestRaised(request("tests", "first")),
            intent(Intent::PutOffRequest),
        ],
    );
    assert_eq!(
        Mode::from(&put_off),
        introduction(IntroductionStep::Agents, 2)
    );

    let engaged = reduce(put_off, intent(Intent::EngagePointer));
    assert_eq!(
        Mode::from(&engaged),
        introduction(IntroductionStep::Agents, 2)
    );

    let continued = reduce(engaged, intent(Intent::ContinueIntroduction));
    assert_eq!(continued.introduction, Some(IntroductionStep::Keyboard));

    let reopened = after(
        continued,
        [
            intent(Intent::CloseIntroduction),
            intent(Intent::EngagePointer),
        ],
    );
    assert!(matches!(
        Mode::from(&reopened),
        Mode::Panel(Panel::Request(shown)) if !shown.has_opened_by_itself
    ));
}

#[test]
fn the_introduction_waits_while_the_notch_hides_and_opens_no_peek_or_menu() {
    let hidden = reduce(introducing(), hiding_until_needed());
    assert_eq!(Mode::from(&hidden), Mode::Hidden);

    let untouched = reduce(hidden.clone(), intent(Intent::ContinueIntroduction));
    assert_eq!(untouched.introduction, Some(IntroductionStep::Welcome));

    let shown_again = reduce(
        hidden,
        intent(Intent::ChangePreference(
            PreferenceChange::HidesUntilNeeded(false),
        )),
    );
    assert_eq!(
        Mode::from(&shown_again),
        introduction(IntroductionStep::Welcome, 1)
    );

    let with_an_ear = after(
        shown_again,
        [
            started("first", "aurora"),
            intent(Intent::RestPointer),
            intent(Intent::OpenMenu),
        ],
    );
    assert_eq!(with_an_ear.panel, None);
    assert_eq!(
        Mode::from(&with_an_ear),
        introduction(IntroductionStep::Welcome, 1)
    );
}

fn panels_that_take_keys() -> Vec<(&'static str, NotchState)> {
    let peeking = apply([
        started("first", "aurora"),
        started("second", "borealis"),
        intent(Intent::RestPointer),
    ]);
    let answering = apply([
        started("first", "aurora"),
        started("second", "borealis"),
        Event::RequestRaised(request("tests", "first")),
        Event::RequestRaised(request("deploy", "second")),
    ]);
    vec![
        ("peek", peeking.clone()),
        (
            "detail",
            after(
                peeking.clone(),
                [intent(Intent::OpenSession(SessionIdentifier(
                    "first".to_owned(),
                )))],
            ),
        ),
        (
            "peek over a request that waits",
            apply([
                started("first", "aurora"),
                intent(Intent::RestPointer),
                Event::RequestRaised(request("tests", "first")),
            ]),
        ),
        ("a request with another pending", answering.clone()),
        (
            "the menu over peek",
            after(peeking, [intent(Intent::OpenMenu)]),
        ),
        (
            "the menu over a request",
            after(answering, [intent(Intent::OpenMenu)]),
        ),
        (
            "the command bar with a query",
            apply([
                started("first", "aurora"),
                started("second", "borealis"),
                intent(Intent::ToggleCommandBar),
                intent(Intent::SearchCommands("aur".to_owned())),
            ]),
        ),
        ("the introduction", introducing()),
        (
            "a request over the introduction",
            after(
                introducing(),
                [
                    started("first", "aurora"),
                    Event::RequestRaised(request("tests", "first")),
                ],
            ),
        ),
    ]
}

fn introducing() -> NotchState {
    NotchState {
        introduction: Some(IntroductionStep::Welcome),
        ..apply([])
    }
}

fn introduction(step: IntroductionStep, position: usize) -> Mode {
    Mode::Panel(Panel::Introduction(Introduction {
        step,
        position,
        count: 3,
        agents: IncludedAdapter::AGENTS
            .into_iter()
            .map(|adapter| IntroducedAgent {
                adapter,
                identity: adapter.identity(),
                installation: Installation::Looking,
                is_marked: false,
            })
            .collect(),
        chosen: Vec::new(),
        shortcut: Shortcut::default(),
    }))
}

fn apply(events: impl IntoIterator<Item = Event>) -> NotchState {
    after(
        NotchState::default(),
        [
            Event::AgentAnnounced(agent("aurora")),
            Event::AgentAnnounced(agent("borealis")),
        ]
        .into_iter()
        .chain(events),
    )
}

fn after(state: NotchState, events: impl IntoIterator<Item = Event>) -> NotchState {
    events.into_iter().fold(state, reduce)
}

fn started(identifier: &str, agent_identifier: &str) -> Event {
    started_at(identifier, agent_identifier, 0)
}

fn started_at(identifier: &str, agent_identifier: &str, since: u64) -> Event {
    Event::SessionStarted(Session {
        identifier: SessionIdentifier(identifier.to_owned()),
        agent_identifier: AgentIdentifier(agent_identifier.to_owned()),
        status: SessionStatus::Working,
        title: None,
        branch: None,
        project: None,
        reason: None,
        since: EpochMilliseconds(since),
        turn_began: EpochMilliseconds(since),
        activity: None,
        stages: Vec::new(),
        web_address: None,
        terminal: None,
        context: Vec::new(),
        given_title: None,
        running_subagents: 0,
        steps: Vec::new(),
        output: Output::default(),
    })
}

fn updated(session_identifier: &str, status: SessionStatus) -> Event {
    updated_at(session_identifier, status, 0)
}

fn updated_at(session_identifier: &str, status: SessionStatus, at: u64) -> Event {
    Event::SessionUpdated {
        session_identifier: SessionIdentifier(session_identifier.to_owned()),
        status,
        reason: None,
        at: EpochMilliseconds(at),
    }
}

fn elapsed(toast_identifier: u64) -> Event {
    Event::SignalReceived(Signal::ToastElapsed(ToastIdentifier(toast_identifier)))
}

fn pointer_over_the_toast(is_over: bool) -> Event {
    Event::SignalReceived(Signal::PointerOverToastChanged { is_over })
}

fn intent(intent: Intent) -> Event {
    Event::IntentReceived(intent)
}

fn hiding_until_needed() -> Event {
    intent(Intent::ChangePreference(
        PreferenceChange::HidesUntilNeeded(true),
    ))
}

fn resolve(request_identifier: &str) -> Intent {
    Intent::ResolveRequest {
        request_identifier: RequestIdentifier(request_identifier.to_owned()),
        option_identifier: allow_option().identifier,
    }
}

fn live(agent_identifier: &str) -> Mode {
    live_beside(agent_identifier, 0)
}

fn live_beside(agent_identifier: &str, others_working: usize) -> Mode {
    Mode::Live(LiveSession {
        agent: agent(agent_identifier),
        activity: None,
        progress: None,
        since: EpochMilliseconds(0),
        stage: None,
        others_working,
    })
}

fn toast(identifier: u64, agent_identifier: &str, kind: ToastKind) -> Mode {
    arrived_with(identifier, identifier, agent_identifier, kind)
}

fn arrived_with(identifier: u64, arrival: u64, agent_identifier: &str, kind: ToastKind) -> Mode {
    Mode::Toast(ShownToast {
        identifier: ToastIdentifier(identifier),
        arrival: ToastIdentifier(arrival),
        kind,
        hold: kind.hold(),
        is_held: false,
        content: ToastContent::Session {
            agent: agent(agent_identifier),
            line: None,
            stage: None,
            is_run: false,
            worked: None,
        },
        reply: None,
    })
}

fn line(state: &NotchState) -> Option<String> {
    match Mode::from(state) {
        Mode::Toast(ShownToast {
            content: ToastContent::Session { line, .. },
            ..
        }) => line,
        mode => panic!("no toast is shown: {mode:?}"),
    }
}

fn shown(
    request: PendingRequest,
    position: usize,
    count: usize,
    next: Option<PendingRequest>,
) -> Mode {
    shown_by(true, request, position, count, next)
}

fn opened_by_the_pointer(
    request: PendingRequest,
    position: usize,
    count: usize,
    next: Option<PendingRequest>,
) -> Mode {
    shown_by(false, request, position, count, next)
}

fn shown_by(
    has_opened_by_itself: bool,
    request: PendingRequest,
    position: usize,
    count: usize,
    next: Option<PendingRequest>,
) -> Mode {
    Mode::Panel(Panel::Request(Box::new(ShownRequest {
        request,
        position,
        count,
        next,
        has_opened_by_itself,
        returns_to_the_inbox: false,
    })))
}

fn detail_of(session_identifier: SessionIdentifier) -> Mode {
    Mode::Panel(Panel::Detail(Box::new(SessionDetail {
        agent: agent(if session_identifier.0 == "second" {
            "borealis"
        } else {
            "aurora"
        }),
        row: row(&session_identifier.0, None, Priority::Routine),
        can_be_dismissed: false,
        web_address: None,
        can_jump_to_terminal: false,
        context: Vec::new(),
        steps: Vec::new(),
        output: Vec::new(),
        limits: Vec::new(),
        can_reply: false,
    })))
}

fn rows(group: &PeekGroup) -> Vec<SessionRow> {
    group
        .entries
        .iter()
        .flat_map(|entry| match entry {
            PeekEntry::Session(row) => vec![row.clone()],
            PeekEntry::Project(project) => project.rows.clone(),
        })
        .collect()
}

fn row(identifier: &str, title: Option<&str>, priority: Priority) -> SessionRow {
    SessionRow {
        identifier: SessionIdentifier(identifier.to_owned()),
        title: title.map(str::to_owned),
        branch: None,
        priority,
        reason: None,
        since: EpochMilliseconds(0),
        progress: None,
        subagents: None,
        stages: Vec::new(),
        stage: None,
        is_selected: false,
    }
}

fn pending(identifier: &str, session_identifier: &str, agent_identifier: &str) -> PendingRequest {
    PendingRequest {
        identifier: RequestIdentifier(identifier.to_owned()),
        session_identifier: SessionIdentifier(session_identifier.to_owned()),
        agent: agent(agent_identifier),
        source: RequestSource {
            adapter_name: None,
            position: None,
            is_lookalike: true,
        },
        kind: RequestKind::Permission(PermissionRequest {
            description: Description::read("run the tests"),
            options: vec![allow_option()],
            content: None,
        }),
    }
}

fn agent(identifier: &str) -> AgentIdentity {
    let color = Color {
        red: 0,
        green: 0,
        blue: 0,
    };
    AgentIdentity {
        identifier: AgentIdentifier(identifier.to_owned()),
        display_name: identifier.to_owned(),
        appearance: AgentAppearance {
            background: color,
            foreground: color,
        },
        logo: None,
    }
}

fn request(identifier: &str, session_identifier: &str) -> Request {
    Request {
        identifier: RequestIdentifier(identifier.to_owned()),
        asked_at: EpochMilliseconds(0),
        session_identifier: SessionIdentifier(session_identifier.to_owned()),
        kind: RequestKind::Permission(PermissionRequest {
            description: Description::read("run the tests"),
            options: vec![allow_option()],
            content: None,
        }),
    }
}

fn allow_option() -> PermissionOption {
    PermissionOption {
        identifier: OptionIdentifier("allow".to_owned()),
        name: "Allow".to_owned(),
        kind: PermissionOptionKind::AllowOnce,
        takes_note: false,
    }
}
