//! Trello URLs as IDs: parsing, kind checks, and where paths take them.

use super::*;
use crate::error::ExitStatus;
use crate::inventory;

fn route(command: &str) -> &'static Route {
    inventory::embedded()
        .routes
        .iter()
        .find(|route| route.command == command)
        .unwrap()
}

#[test]
fn card_and_board_urls_become_short_links() {
    for (value, kind, expected) in [
        (
            "https://trello.com/c/AbCd1234/42-write-report",
            Kind::Card,
            "AbCd1234",
        ),
        ("https://trello.com/c/AbCd1234", Kind::Card, "AbCd1234"),
        (
            "http://www.trello.com/c/AbCd1234/?x=1#y",
            Kind::Card,
            "AbCd1234",
        ),
        ("HTTPS://TRELLO.COM/b/Zz9Yy8Xx/gtd", Kind::Board, "Zz9Yy8Xx"),
    ] {
        assert_eq!(id(value, Some(kind), "CARD").unwrap(), expected, "{value}");
    }
}

#[test]
fn other_values_are_left_alone() {
    for value in [
        "5f0c1a2b3c4d5e6f7a8b9c0d",
        "AbCd1234",
        "GTD",
        "https://example.com/c/AbCd1234",
        "trello.com/c/AbCd1234",
    ] {
        assert_eq!(id(value, Some(Kind::Card), "CARD").unwrap(), value);
        assert_eq!(id(value, None, "ID").unwrap(), value);
    }
}

#[test]
fn misplaced_or_unknown_trello_urls_are_usage_errors() {
    for (value, expected, message) in [
        (
            "https://trello.com/b/Zz9Yy8Xx/gtd",
            Some(Kind::Card),
            "CARD takes a card ID or URL, but https://trello.com/b/Zz9Yy8Xx/gtd is a board URL",
        ),
        (
            "https://trello.com/c/AbCd1234",
            None,
            "ID takes an ID, not a Trello URL",
        ),
        (
            "https://trello.com/w/team",
            Some(Kind::Board),
            "is not a Trello card or board URL",
        ),
        (
            "https://trello.com/c/",
            Some(Kind::Card),
            "is not a Trello card or board URL",
        ),
    ] {
        let label = if expected.is_some() { "CARD" } else { "ID" };
        let error = id(value, expected, label).unwrap_err();
        assert_eq!(error.status(), ExitStatus::Usage, "{value}");
        assert!(error.to_string().contains(message), "{error}");
    }
}

#[test]
fn path_kinds_follow_the_segment_before_the_id() {
    assert_eq!(path_kind(route("cards get"), "id"), Some(Kind::Card));
    assert_eq!(path_kind(route("boards get"), "id"), Some(Kind::Board));
    assert_eq!(path_kind(route("lists get"), "id"), None);
    assert_eq!(path_kind(route("cards update"), "nope"), None);
}
