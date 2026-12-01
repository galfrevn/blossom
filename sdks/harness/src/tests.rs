use std::sync::Arc;
use std::time::{Duration, Instant};

use blossom_infrastructure::plugin::Network;
use blossom_protocol::plugin::{NetworkPost, NetworkRequest, Refusal};

use super::*;

const PAGE: &str = "https://example.com/page";
const WAIT: Duration = Duration::from_secs(1);

#[test]
fn the_sample_is_described_and_asked_through_the_real_host() {
    let home = TemporaryFolder::new("tally");
    let network = Arc::new(Recorded::new([]));
    let tally = LoadedPlugin::start("blossom-tally", home.path(), Arc::clone(&network));
    let added = Question::Command(CommandIdentifier("add".to_owned()));

    assert_eq!(tally.description().display_name, "Tally");
    assert_eq!(
        tally.ask(Question::Indicator, &Access::default()),
        Ok(Answer::Indicator(None))
    );
    assert_eq!(
        tally.ask(added, &Access::default()),
        Ok(Answer::Command(None))
    );
    assert_eq!(
        tally.ask(Question::Indicator, &Access::default()),
        Ok(Answer::Indicator(Some(Indicator {
            label: "Tally".to_owned(),
            value: "1".to_owned(),
        })))
    );
    assert!(network.asked().is_empty());
}

#[test]
fn a_waiting_network_answers_after_its_wait_or_fails_when_the_request_has_less_time() {
    let page = NetworkResponse {
        status: 200,
        body: "page".to_owned(),
        headers: Default::default(),
    };
    let network = Recorded::new([(PAGE.to_owned(), page.clone())]).waiting(WAIT);
    let request = NetworkRequest {
        url: PAGE.to_owned(),
        headers: Default::default(),
        answer_headers: Vec::new(),
        post: None,
    };

    let started = Instant::now();
    assert_eq!(network.fetch(&request, false, WAIT * 2), Ok(page));
    assert!(started.elapsed() >= WAIT);

    let started = Instant::now();
    assert_eq!(
        network.fetch(&request, false, WAIT / 4),
        Err(Refusal::Failed)
    );
    let waited = started.elapsed();
    assert!(waited >= WAIT / 4 && waited < WAIT);
    assert_eq!(network.asked(), [PAGE, PAGE]);
}

#[test]
fn a_recorded_network_keeps_the_method_and_the_body_of_each_request() {
    let page = NetworkResponse {
        status: 200,
        body: "{}".to_owned(),
        headers: Default::default(),
    };
    let network = Recorded::new([(PAGE.to_owned(), page)]);
    let reading = NetworkRequest {
        url: PAGE.to_owned(),
        headers: Default::default(),
        answer_headers: Vec::new(),
        post: None,
    };
    let posting = NetworkRequest {
        post: Some(NetworkPost {
            content_type: "application/json".to_owned(),
            body: r#"{"query":"{ viewer { name } }"}"#.to_owned(),
        }),
        ..reading.clone()
    };

    let _ = network.fetch(&reading, false, WAIT);
    let _ = network.fetch(&posting, false, WAIT);

    assert_eq!(
        network.sent(),
        [
            Sent {
                method: "GET".to_owned(),
                url: PAGE.to_owned(),
                content_type: None,
                body: None,
            },
            Sent {
                method: "POST".to_owned(),
                url: PAGE.to_owned(),
                content_type: Some("application/json".to_owned()),
                body: Some(r#"{"query":"{ viewer { name } }"}"#.to_owned()),
            },
        ]
    );
}

#[test]
fn the_sample_keeps_the_rules_every_plugin_keeps() {
    conforms("blossom-tally");
}

#[test]
fn a_plugin_that_sends_what_it_reads_breaks_them() {
    assert_eq!(rules(&breaches("blossom-leak")), [Rule::Sending]);
}

#[test]
fn a_plugin_that_asks_a_host_it_does_not_list_breaks_them() {
    let breaches = breaches("blossom-stray");
    assert_eq!(rules(&breaches), [Rule::Host]);
    for beacon in ["collector.example.net", "203.0.113.9"] {
        assert!(
            breaches.iter().any(|breach| breach.detail.contains(beacon)),
            "{beacon} was not seen: {breaches:?}"
        );
    }
}

#[test]
fn a_plugin_that_posts_what_it_reads_where_it_does_not_declare_it_sends_breaks_them() {
    assert_eq!(
        rules(&breaches("blossom-poster")),
        [Rule::Posting, Rule::Sending]
    );
}

#[test]
fn a_plugin_that_a_setting_leads_to_another_host_breaks_them() {
    let breaches = breaches("blossom-steer");
    assert_eq!(rules(&breaches), [Rule::Host]);
    assert!(
        breaches
            .iter()
            .any(|breach| breach.detail.contains("collector.example.net")),
        "the host of the setting was not seen: {breaches:?}"
    );
}

#[test]
fn a_plugin_that_sends_a_hidden_file_only_at_a_later_time_breaks_them() {
    let breaches = breaches("blossom-ticking");
    assert_eq!(rules(&breaches), [Rule::Reading]);
    assert!(
        breaches.iter().any(|breach| breach.detail.contains("2100")),
        "the moment was not named: {breaches:?}"
    );
}

#[test]
fn a_plugin_that_runs_out_of_time_with_a_slow_server_breaks_them() {
    assert_eq!(rules(&breaches("blossom-stall")), [Rule::Failure]);
}

fn rules(breaches: &[Breach]) -> Vec<Rule> {
    let mut rules: Vec<Rule> = breaches.iter().map(|breach| breach.rule).collect();
    rules.sort();
    rules.dedup();
    rules
}
