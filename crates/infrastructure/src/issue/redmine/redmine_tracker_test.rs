//! The reader of Redmine against a server that answers as it does.

use std::sync::{Arc, Mutex};

use application::issue::ports::{IssueTracker, TrackerAccess};
use application::shared::ports::PortError;
use domain::{IssuePerson, IssueSearch, IssueStateChoice, TrackerAddress};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use super::RedmineTracker;

type Answer = fn(&str) -> (u16, &'static str);
type Asked = Arc<Mutex<Vec<String>>>;

/// Answers each page with what `answer` gives for its path.
async fn redmine(answer: Answer) -> (TrackerAccess, Asked) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let address = format!("http://{}", listener.local_addr().expect("address"));
    let asked = Asked::default();
    let seen = Arc::clone(&asked);
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let mut request = vec![0; 8192];
            let read = stream.read(&mut request).await.expect("read");
            let request = String::from_utf8_lossy(&request[..read]).into_owned();
            let path = request.split(' ').nth(1).unwrap_or_default().to_owned();
            let (status, body) = answer(&path);
            seen.lock().expect("lock").push(request);
            let length = body.len();
            let more = if status == 302 { "location: http://127.0.0.1:1/x\r\n" } else { "" };
            let head = format!(
                "HTTP/1.1 {status} X\r\n{more}content-length: {length}\r\nconnection: close\r\n\r\n"
            );
            stream.write_all(format!("{head}{body}").as_bytes()).await.expect("write");
        }
    });
    let address = TrackerAddress::new(&address).expect("address");
    (TrackerAccess { address, key: "the-key".to_owned() }, asked)
}

fn code(error: &PortError) -> &str {
    error.message().0
}

const ISSUE: &str = r#"{"issue":{"id":4190,"subject":" Last page is cut ","project":{"id":3,"name":"P"},
    "tracker":{"id":1,"name":"Defeito"},"status":{"id":1,"name":"Nova","is_closed":false},
    "priority":{"id":2,"name":"Alta"},"author":{"id":5,"name":"Ana"},"assigned_to":{"id":6,"name":"Rui"},
    "fixed_version":{"id":9,"name":"2.4"},"description":"<p>It is <b>cut</b></p>","due_date":"2027-01-09",
    "created_on":"2026-12-25T10:00:00Z","custom_fields":[{"id":1,"value":"x"}],
    "attachments":[{"id":1,"filename":"a.pdf","filesize":184}],
    "journals":[{"id":1,"user":{"id":6,"name":"Rui"},"notes":"","details":[{}]},
        {"id":2,"user":{"id":6,"name":"Rui"},"notes":"Also here","created_on":"2026-12-26T10:00:00Z"},
        {"id":3,"user":{"id":6,"name":"Rui"},"notes":"secret","private_notes":true}]}}"#;

#[tokio::test]
async fn an_issue_brings_what_people_wrote_but_not_what_is_private() {
    let (access, asked) = redmine(|_| (200, ISSUE)).await;
    let issue = RedmineTracker::new().expect("reader").read(&access, 4190).await.expect("issue");
    assert_eq!(issue.summary.title, "Last page is cut");
    assert_eq!((issue.description.as_str(), issue.summary.state.closed), ("It is cut", false));
    assert_eq!((issue.version.as_deref(), issue.attachments.len()), (Some("2.4"), 1));
    let comments: Vec<_> = issue.comments.iter().map(|own| own.text.as_str()).collect();
    assert_eq!(comments, ["Also here"]);
    let asked = asked.lock().expect("lock").join("");
    assert!(asked.contains("GET /issues/4190.json?include=journals%2Cattachments "), "{asked}");
    assert!(asked.contains("x-redmine-api-key: the-key"), "{asked}");
}

#[tokio::test]
async fn a_list_is_narrowed_by_the_server() {
    let (access, asked) = redmine(|_| {
        (200, r#"{"issues":[{"id":1,"subject":"a","tracker":{"id":1,"name":"T"},"status":{"id":5,"name":"Fechada"},"closed_on":"2026-12-26T10:00:00Z"}],"total_count":120}"#)
    })
    .await;
    let reader = RedmineTracker::new().expect("reader");
    let search = IssueSearch {
        text: "last | page".to_owned(),
        state: IssueStateChoice::Any,
        person: Some(IssuePerson::Nobody),
        kind: Some(2),
        version: Some(9),
        page: 1,
    };
    let page = reader.search(&access, 3, &search).await.expect("page");
    assert_eq!((page.total, page.issues[0].state.closed), (120, true));
    let by_number = IssueSearch { text: "#4190".to_owned(), ..IssueSearch::default() };
    reader.search(&access, 3, &by_number).await.expect("page");
    let asked = asked.lock().expect("lock").clone();
    for part in [
        "status_id=*",
        "assigned_to_id=%21*",
        "subject=%7Elast+++page",
        "tracker_id=2",
        "fixed_version_id=9",
        "project_id=3",
        "offset=50",
    ] {
        assert!(asked[0].contains(part), "{part} in {}", asked[0]);
    }
    assert!(asked[1].contains("issue_id=4190&status_id=*"), "{}", asked[1]);
}

#[tokio::test]
async fn what_a_person_may_not_see_leaves_only_its_own_part_empty() {
    let (access, _) = redmine(|path| match path.split('?').next().unwrap_or_default() {
        "/projects/3.json" => (200, r#"{"project":{"id":3,"trackers":[{"id":1,"name":"Bug"}]}}"#),
        "/projects/3/versions.json" => (
            200,
            r#"{"versions":[{"id":1,"name":"1","status":"closed"},{"id":2,"name":"2","status":"open"}]}"#,
        ),
        "/issue_statuses.json" => (200, r#"{"issue_statuses":[{"id":1,"name":"New"}]}"#),
        _ => (403, ""),
    })
    .await;
    let own = RedmineTracker::new().expect("reader").filters(&access, 3).await.expect("filters");
    assert_eq!((own.kinds.len(), own.states.len(), own.people.len()), (1, 1, 0));
    assert_eq!(own.versions[0].name, "2");
}

#[tokio::test]
async fn each_refusal_has_its_own_reason_and_no_redirect_gets_the_key() {
    let reader = RedmineTracker::new().expect("reader");
    let cases: [(Answer, &str); 5] = [
        (|_| (401, ""), "issue.key_refused"),
        (|_| (403, ""), "issue.forbidden"),
        (|_| (302, ""), "issue.moved"),
        (|_| (500, ""), "issue.unexpected_answer"),
        (|_| (200, "<html>sign in</html>"), "issue.unexpected_answer"),
    ];
    for (answer, wanted) in cases {
        let (access, asked) = redmine(answer).await;
        let error = reader.account(&access).await.expect_err("refused");
        assert_eq!(code(&error), wanted);
        assert_eq!(asked.lock().expect("lock").len(), 1);
    }
    let address = TrackerAddress::new("http://127.0.0.1:1").expect("address");
    let nobody = TrackerAccess { address, key: "k".to_owned() };
    let error = reader.account(&nobody).await.expect_err("nobody there");
    assert_eq!(code(&error), "issue.unreachable");
}
