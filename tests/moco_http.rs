//! The Moco HTTP adapter, against an in-process stub server. Fixtures follow
//! the examples in Moco's OpenAPI spec (https://docs.mocoapp.com/api/docs/v1.yaml).
//! Never against a real Moco account.

mod common;

use std::{iter, net::TcpListener, time::Duration};

use common::random_id;

use httpmock::{
    Method::{DELETE, GET, POST, PUT},
    MockServer,
};
use jiff::civil::date;
use serde::Serialize;
use tijdje::{
    app::{
        AppEvent,
        ports::{Moco, RequestId},
    },
    domain::{ActivityId, ActivityWrite, BookedActivity, Seconds, SyncRange},
    events::{EventQueue, Received},
    moco::{
        MOCO_PROJECT_ID, MOCO_TASK_ID,
        http::{HttpMoco, MocoClient},
    },
};

const API_KEY: &str = "6f95f9a0c40f4d6e8f9b17a123456789";
const USER_ID: u64 = 933_590_696;

/// A client for `server`, with a timeout long enough for a local server.
fn client(server: &MockServer) -> MocoClient {
    MocoClient::with_base_url(&server.base_url(), API_KEY, Duration::from_secs(2))
}

/// The body of `GET /session`, as in the OpenAPI example.
fn session_body() -> String {
    format!(r#"{{"id": {USER_ID}, "uuid": "7a60719d-912d-43e4-a1dc-7480effb4db0"}}"#)
}

/// Stubs `GET /session` for the API key.
fn stub_session(server: &MockServer) {
    server.mock(|when, then| {
        when.method(GET)
            .path("/session")
            .header("Authorization", format!("Token token={API_KEY}"));
        then.status(200)
            .header("Content-Type", "application/json")
            .body(session_body());
    });
}

/// An activity as in the OpenAPI example of `GET /activities`, with `id`,
/// `date` and `seconds` replaced.
fn activity_json(id: u64, date: &str, seconds: i64) -> String {
    format!(
        r#"{{
            "id": {id},
            "date": "{date}",
            "hours": 2.5,
            "description": "Workshop preparation",
            "billed": false,
            "billable": true,
            "invoice_id": null,
            "tag": "consulting",
            "remote_service": "jira",
            "remote_id": "PROJ-123",
            "remote_url": "https://jira.example.com/browse/PROJ-123",
            "project": {{"id": {MOCO_PROJECT_ID}, "name": "Website Support", "billable": true}},
            "task": {{"id": {MOCO_TASK_ID}, "name": "Project Management", "billable": true}},
            "customer": {{"id": 1233434, "name": "Beispiel AG"}},
            "user": {{"id": {USER_ID}, "firstname": "Michael", "lastname": "Mustermann"}},
            "hourly_rate": 150,
            "seconds": {seconds},
            "worked_seconds": 9000,
            "timer_started_at": null,
            "created_at": "2024-03-21T09:00:00Z",
            "updated_at": "2024-03-21T12:00:00Z"
        }}"#
    )
}

#[test]
fn booked_activities_are_the_users_activities_on_the_task_in_the_range() {
    // Given
    let server = MockServer::start();
    stub_session(&server);
    let activities = server.mock(|when, then| {
        when.method(GET)
            .path("/activities")
            .header("Authorization", format!("Token token={API_KEY}"))
            .query_param("from", "2026-11-09")
            .query_param("to", "2026-11-13")
            .query_param("user_id", USER_ID.to_string())
            .query_param("project_id", MOCO_PROJECT_ID.to_string())
            .query_param("task_id", MOCO_TASK_ID.to_string());
        then.status(200)
            .header("Content-Type", "application/json")
            .body(format!(
                "[{}, {}]",
                activity_json(7_770_001, "2026-11-09", 9000),
                activity_json(7_770_002, "2026-11-11", 1800)
            ));
    });
    let range = SyncRange {
        first: date(2026, 11, 9),
        last: date(2026, 11, 13),
    };

    // When
    let booked = client(&server).booked_activities(range);

    // Then
    activities.assert();
    assert_eq!(
        booked.unwrap(),
        vec![
            BookedActivity {
                id: ActivityId(7_770_001),
                date: date(2026, 11, 9),
                seconds: Seconds(9000),
            },
            BookedActivity {
                id: ActivityId(7_770_002),
                date: date(2026, 11, 11),
                seconds: Seconds(1800),
            },
        ]
    );
}

#[test]
fn booked_activities_follow_the_pages_until_no_next_page_remains() {
    // Given
    let server = MockServer::start();
    stub_session(&server);
    let page_url = |page: u32| {
        format!(
            "{}/activities?from=2026-11-02&to=2026-11-30&user_id={USER_ID}&project_id={MOCO_PROJECT_ID}&task_id={MOCO_TASK_ID}&page={page}",
            server.base_url()
        )
    };
    let first = server.mock(|when, then| {
        when.method(GET)
            .path("/activities")
            .query_param_missing("page");
        then.status(200)
            .header("Content-Type", "application/json")
            .header(
                "Link",
                format!(
                    r#"<{}>; rel="next", <{}>; rel="last""#,
                    page_url(2),
                    page_url(3)
                ),
            )
            .body(format!("[{}]", activity_json(1, "2026-11-02", 60)));
    });
    let second = server.mock(|when, then| {
        when.method(GET)
            .path("/activities")
            .header("Authorization", format!("Token token={API_KEY}"))
            .query_param("page", "2");
        then.status(200)
            .header("Content-Type", "application/json")
            .header(
                "Link",
                format!(
                    r#"<{}>; rel="prev", <{}>; rel="next""#,
                    page_url(1),
                    page_url(3)
                ),
            )
            .body(format!("[{}]", activity_json(2, "2026-11-16", 120)));
    });
    let third = server.mock(|when, then| {
        when.method(GET)
            .path("/activities")
            .query_param("page", "3");
        then.status(200)
            .header("Content-Type", "application/json")
            .header("Link", format!(r#"<{}>; rel="prev""#, page_url(2)))
            .body(format!("[{}]", activity_json(3, "2026-11-30", 180)));
    });
    let range = SyncRange {
        first: date(2026, 11, 2),
        last: date(2026, 11, 30),
    };

    // When
    let booked = client(&server).booked_activities(range).unwrap();

    // Then
    first.assert();
    second.assert();
    third.assert();
    assert_eq!(
        booked
            .iter()
            .map(|activity| activity.id.0)
            .collect::<Vec<_>>(),
        [1, 2, 3]
    );
}

#[test]
fn a_next_page_on_another_host_is_not_fetched_and_fails() {
    // Given
    let server = MockServer::start();
    let elsewhere = MockServer::start();
    stub_session(&server);
    server.mock(|when, then| {
        when.method(GET).path("/activities");
        then.status(200)
            .header("Content-Type", "application/json")
            .header(
                "Link",
                format!(
                    r#"<{}/activities?page=2>; rel="next""#,
                    elsewhere.base_url()
                ),
            )
            .body(format!("[{}]", activity_json(1, "2026-11-02", 60)));
    });
    let stolen = elsewhere.mock(|when, then| {
        when.any_request();
        then.status(200).body("[]");
    });
    let day = date(2026, 11, 2);

    // When
    let result = client(&server).booked_activities(SyncRange {
        first: day,
        last: day,
    });

    // Then
    stolen.assert_calls(0);
    assert!(result.is_err(), "{result:?}");
}

#[test]
fn a_fetch_through_the_port_posts_its_result_to_the_event_queue() {
    // Given
    let id = random_id();
    let server = MockServer::start();
    stub_session(&server);
    server.mock(|when, then| {
        when.method(GET).path("/activities");
        then.status(200)
            .header("Content-Type", "application/json")
            .body(format!("[{}]", activity_json(id, "2026-11-11", 600)));
    });
    let mut queue = EventQueue::new();
    let mut moco = HttpMoco::new(client(&server), queue.sender());
    let request = RequestId::default().next();
    let day = date(2026, 11, 11);

    // When
    moco.fetch_booked_activities(
        request,
        SyncRange {
            first: day,
            last: day,
        },
    );

    // Then
    let event = iter::repeat_with(|| queue.next(Duration::from_millis(100)).unwrap())
        .take(50)
        .find_map(|received| match received {
            Received::Event(event) => Some(event),
            Received::Tick => None,
        });
    assert_eq!(
        event,
        Some(AppEvent::BookedActivities {
            request,
            activities: Ok(vec![BookedActivity {
                id: ActivityId(id),
                date: day,
                seconds: Seconds(600),
            }]),
        })
    );
}

/// Returns the error message of fetching a day's booked activities from
/// `server`, which answers every request with `status`.
fn message_for_status(status: u16) -> String {
    let server = MockServer::start();
    server.mock(|when, then| {
        when.any_request();
        then.status(status)
            .header("Content-Type", "application/json")
            .body(r#"{"message": "Unauthorized"}"#);
    });
    let day = date(2026, 11, 11);
    client(&server)
        .booked_activities(SyncRange {
            first: day,
            last: day,
        })
        .unwrap_err()
        .0
}

#[test]
fn a_rejected_api_key_says_to_check_it() {
    for status in [401, 403] {
        // When
        let message = message_for_status(status);

        // Then
        assert_eq!(
            message, "Moco rejected the API key in moco.api_key",
            "status {status}"
        );
    }
}

#[test]
fn the_rate_limit_says_to_try_again_later() {
    // When
    let message = message_for_status(429);

    // Then
    assert_eq!(message, "Too many requests to Moco: try again in a minute");
}

#[test]
fn another_status_is_named() {
    // When
    let message = message_for_status(500);

    // Then
    assert_eq!(message, "Moco answered with HTTP status 500");
}

#[test]
fn a_slow_answer_times_out() {
    // Given
    let server = MockServer::start();
    server.mock(|when, then| {
        when.any_request();
        then.status(200)
            .delay(Duration::from_millis(500))
            .body(session_body());
    });
    let client = MocoClient::with_base_url(&server.base_url(), API_KEY, Duration::from_millis(50));
    let day = date(2026, 11, 11);

    // When
    let error = client
        .booked_activities(SyncRange {
            first: day,
            last: day,
        })
        .unwrap_err();

    // Then
    assert_eq!(error.0, "Moco did not answer in time");
}

#[test]
fn an_unreachable_server_says_so() {
    // Given
    // Nothing listens on the port once the listener is gone.
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let base_url = format!("http://127.0.0.1:{port}");
    let client = MocoClient::with_base_url(&base_url, API_KEY, Duration::from_secs(2));
    let day = date(2026, 11, 11);

    // When
    let error = client
        .booked_activities(SyncRange {
            first: day,
            last: day,
        })
        .unwrap_err();

    // Then
    assert!(error.0.starts_with("Could not reach Moco: "), "{}", error.0);
}

#[test]
fn an_unexpected_answer_says_so() {
    // Given
    let server = MockServer::start();
    server.mock(|when, then| {
        when.any_request();
        then.status(200).body("<html>Maintenance</html>");
    });
    let day = date(2026, 11, 11);

    // When
    let error = client(&server)
        .booked_activities(SyncRange {
            first: day,
            last: day,
        })
        .unwrap_err();

    // Then
    assert!(
        error.0.starts_with("Moco sent an unexpected answer: "),
        "{}",
        error.0
    );
}

/// The exact body Tijdje sends to `POST /activities`.
#[derive(Serialize)]
struct CreateBody {
    date: &'static str,
    project_id: u64,
    task_id: u64,
    seconds: i64,
}

#[test]
fn a_create_posts_the_date_project_task_and_seconds_without_a_description() {
    // Given
    let server = MockServer::start();
    let create = server.mock(|when, then| {
        when.method(POST)
            .path("/activities")
            .header("Authorization", format!("Token token={API_KEY}"))
            .header("Content-Type", "application/json")
            .json_body_obj(&CreateBody {
                date: "2026-11-11",
                project_id: MOCO_PROJECT_ID,
                task_id: MOCO_TASK_ID,
                seconds: 27_000,
            });
        then.status(200)
            .header("Content-Type", "application/json")
            .body(activity_json(7_770_003, "2026-11-11", 27_000));
    });

    // When
    let result = client(&server).write_day(&[ActivityWrite::Create {
        date: date(2026, 11, 11),
        seconds: Seconds(27_000),
    }]);

    // Then
    create.assert();
    assert_eq!(result, Ok(()));
}

/// The exact body Tijdje sends to `PUT /activities/{id}`.
#[derive(Serialize)]
struct UpdateBody {
    seconds: i64,
}

#[test]
fn an_update_puts_only_the_seconds_and_the_deletes_follow_in_order() {
    // Given
    let server = MockServer::start();
    let update = server.mock(|when, then| {
        when.method(PUT)
            .path("/activities/7770001")
            .header("Authorization", format!("Token token={API_KEY}"))
            .header("Content-Type", "application/json")
            .json_body_obj(&UpdateBody { seconds: 27_000 });
        then.status(200)
            .header("Content-Type", "application/json")
            .body(activity_json(7_770_001, "2026-11-11", 27_000));
    });
    let delete = server.mock(|when, then| {
        when.method(DELETE)
            .path("/activities/7770002")
            .header("Authorization", format!("Token token={API_KEY}"));
        then.status(204);
    });

    // When
    let result = client(&server).write_day(&[
        ActivityWrite::Update {
            id: ActivityId(7_770_001),
            seconds: Seconds(27_000),
        },
        ActivityWrite::Delete {
            id: ActivityId(7_770_002),
        },
    ]);

    // Then
    update.assert();
    delete.assert();
    assert_eq!(result, Ok(()));
}

#[test]
fn a_day_stops_at_its_first_failed_write_and_reports_it() {
    // Given
    let server = MockServer::start();
    let failing = server.mock(|when, then| {
        when.method(DELETE).path("/activities/1");
        then.status(500);
    });
    let skipped = server.mock(|when, then| {
        when.method(DELETE).path("/activities/2");
        then.status(204);
    });

    // When
    let result = client(&server).write_day(&[
        ActivityWrite::Delete { id: ActivityId(1) },
        ActivityWrite::Delete { id: ActivityId(2) },
    ]);

    // Then
    failing.assert();
    skipped.assert_calls(0);
    assert_eq!(result.unwrap_err().0, "Moco answered with HTTP status 500");
}

/// Returns the error message of a day's write to `server`, which answers
/// with `status` and the JSON `body`.
fn write_message(status: u16, body: &str) -> String {
    let server = MockServer::start();
    server.mock(|when, then| {
        when.any_request();
        then.status(status)
            .header("Content-Type", "application/json")
            .body(body);
    });
    client(&server)
        .write_day(&[ActivityWrite::Update {
            id: ActivityId(7_770_001),
            seconds: Seconds(3600),
        }])
        .unwrap_err()
        .0
}

#[test]
fn a_refused_write_gives_moco_s_errors_from_an_array() {
    // When
    let message = write_message(422, r#"{"errors": ["Name can't be blank"]}"#);

    // Then
    assert_eq!(message, "Name can't be blank");
}

#[test]
fn a_refused_write_gives_moco_s_errors_by_field() {
    // When
    let message = write_message(
        422,
        r#"{"errors": {"date": ["is locked", "is billed"], "seconds": "is invalid"}}"#,
    );

    // Then
    assert_eq!(message, "date: is locked, is billed; seconds: is invalid");
}

#[test]
fn a_refused_write_gives_moco_s_errors_by_field_without_a_wrapper() {
    // When
    let message = write_message(
        422,
        r#"{"date":["bitte ausfüllen","ist nicht gültig"],"assignment_id":["ist nicht gültig"]}"#,
    );

    // Then
    assert_eq!(
        message,
        "assignment_id: ist nicht gültig; date: bitte ausfüllen, ist nicht gültig"
    );
}

#[test]
fn a_refused_write_gives_moco_s_message() {
    // When
    let message = write_message(422, r#"{"message": "Invalid payload"}"#);

    // Then
    assert_eq!(message, "Invalid payload");
}

#[test]
fn a_refused_write_in_an_unknown_shape_shows_moco_s_answer() {
    // Given
    let body = r#"{"errors": {"base": [{"error": "task is locked"}]}}"#;

    // When
    let message = write_message(422, body);

    // Then
    assert_eq!(message, format!("Moco's answer: {body}"));
}

#[test]
fn a_refused_write_with_an_unparseable_body_shows_moco_s_answer() {
    // When
    let message = write_message(422, "<html>Unprocessable</html>");

    // Then
    assert_eq!(message, "Moco's answer: <html>Unprocessable</html>");
}

#[test]
fn a_long_unknown_refusal_is_shortened() {
    // Given
    let body = format!(r#"{{"detail": {{"text": "{}"}}}}"#, "x".repeat(1000));

    // When
    let message = write_message(422, &body);

    // Then
    assert!(
        message.starts_with(r#"Moco's answer: {"detail": {"text": "xxx"#),
        "{message}"
    );
    assert!(message.ends_with('…'), "{message}");
    assert!(message.chars().count() < 400, "{message}");
}

#[test]
fn a_write_with_a_rejected_api_key_says_to_check_it() {
    // When
    let message = write_message(401, r#"{"message": "Unauthorized"}"#);

    // Then
    assert_eq!(message, "Moco rejected the API key in moco.api_key");
}

#[test]
fn a_write_at_the_rate_limit_says_to_try_again_later() {
    // When
    let message = write_message(429, r#"{"message": "Too Many Requests"}"#);

    // Then
    assert_eq!(message, "Too many requests to Moco: try again in a minute");
}

#[test]
fn a_slow_write_times_out() {
    // Given
    let server = MockServer::start();
    server.mock(|when, then| {
        when.any_request();
        then.status(204).delay(Duration::from_millis(500));
    });
    let client = MocoClient::with_base_url(&server.base_url(), API_KEY, Duration::from_millis(50));

    // When
    let error = client
        .write_day(&[ActivityWrite::Delete {
            id: ActivityId(7_770_001),
        }])
        .unwrap_err();

    // Then
    assert_eq!(error.0, "Moco did not answer in time");
}

#[test]
fn a_day_written_through_the_port_posts_its_result_to_the_event_queue() {
    // Given
    let server = MockServer::start();
    let delete = server.mock(|when, then| {
        when.method(DELETE).path("/activities/42");
        then.status(204);
    });
    let mut queue = EventQueue::new();
    let mut moco = HttpMoco::new(client(&server), queue.sender());
    let request = RequestId::default().next();

    // When
    moco.write_day(request, vec![ActivityWrite::Delete { id: ActivityId(42) }]);

    // Then
    let event = iter::repeat_with(|| queue.next(Duration::from_millis(100)).unwrap())
        .take(50)
        .find_map(|received| match received {
            Received::Event(event) => Some(event),
            Received::Tick => None,
        });
    delete.assert();
    assert_eq!(
        event,
        Some(AppEvent::DayWritten {
            request,
            result: Ok(()),
        })
    );
}
