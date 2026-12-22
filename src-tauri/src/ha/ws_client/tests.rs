//! Tests for the WebSocket session against a fake HA.

use super::*;
use crate::ha::services::ServiceRequest;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;

/// Minimal fake HA: runs `script` against the first client that connects.
async fn fake_ha<F, Fut>(script: F) -> Url
where
    F: FnOnce(tokio_tungstenite::WebSocketStream<tokio::net::TcpStream>) -> Fut + Send + 'static,
    Fut: std::future::Future<Output = ()> + Send,
{
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let (tcp, _) = listener.accept().await.unwrap();
        let ws = tokio_tungstenite::accept_async(tcp).await.unwrap();
        script(ws).await;
    });
    Url::parse(&format!("http://{addr}")).unwrap()
}

async fn recv_json(ws: &mut tokio_tungstenite::WebSocketStream<tokio::net::TcpStream>) -> Value {
    loop {
        if let Message::Text(t) = ws.next().await.unwrap().unwrap() {
            return serde_json::from_str(t.as_str()).unwrap();
        }
    }
}

async fn send_json(ws: &mut tokio_tungstenite::WebSocketStream<tokio::net::TcpStream>, v: Value) {
    ws.send(Message::text(v.to_string())).await.unwrap();
}

fn channel(url: Url, token: &str) -> PushChannel {
    PushChannel {
        base_url: url,
        token: token.into(),
        webhook_id: "hook".into(),
        link: HaLink::default(),
    }
}

#[tokio::test]
async fn delivers_push_once_and_confirms_each_delivery() {
    let (done_tx, done_rx) = tokio::sync::oneshot::channel::<Vec<Value>>();
    let url = fake_ha(|mut ws| async move {
        send_json(&mut ws, json!({"type": "auth_required"})).await;
        let auth = recv_json(&mut ws).await;
        assert_eq!(auth, json!({"type": "auth", "access_token": "good"}));
        send_json(&mut ws, json!({"type": "auth_ok"})).await;
        let sub = recv_json(&mut ws).await;
        assert_eq!(sub["type"], "mobile_app/push_notification_channel");
        assert_eq!(sub["webhook_id"], "hook");
        send_json(
            &mut ws,
            json!({"id": 1, "type": "result", "success": true, "result": null}),
        )
        .await;
        let entities_sub = recv_json(&mut ws).await;
        assert_eq!(entities_sub, json!({"id": 2, "type": "subscribe_entities"}));
        let event = json!({"message": "Hi", "title": "T", "hass_confirm_id": "c1"});
        // Same push twice (HA redelivers when a confirm got lost).
        send_json(&mut ws, json!({"id": 1, "type": "event", "event": event})).await;
        send_json(&mut ws, json!({"id": 1, "type": "event", "event": event})).await;
        let confirms = vec![recv_json(&mut ws).await, recv_json(&mut ws).await];
        done_tx.send(confirms).unwrap();
    })
    .await;

    let (tx, mut rx) = mpsc::channel(8);
    let statuses = Arc::new(Mutex::new(Vec::new()));
    let s = statuses.clone();
    let task = tokio::spawn(channel(url, "good").run(tx, move |st| s.lock().unwrap().push(st)));

    let push = rx.recv().await.unwrap();
    assert!(matches!(push, Push::Show(ref n) if n.message == "Hi" && n.title == "T"));
    let confirms = done_rx.await.unwrap();
    for c in &confirms {
        assert_eq!(c["type"], "mobile_app/push_notification_confirm");
        assert_eq!(c["confirm_id"], "c1");
    }
    assert!(
        confirms[0]["id"].as_u64() < confirms[1]["id"].as_u64(),
        "ids must increase"
    );
    assert!(rx.try_recv().is_err(), "duplicate must not be shown twice");
    assert!(statuses.lock().unwrap().contains(&PushStatus::Connected));
    task.abort();
}

#[tokio::test]
async fn call_service_without_session_fails_at_once() {
    let err = HaLink::default()
        .call_service(ServiceRequest::simple("light", "toggle", "light.desk").unwrap())
        .await
        .unwrap_err();
    assert!(err.contains("not connected"));
}

#[tokio::test]
async fn fills_entity_store_and_runs_service_calls_on_the_same_session() {
    let url = fake_ha(|mut ws| async move {
        send_json(&mut ws, json!({"type": "auth_required"})).await;
        recv_json(&mut ws).await;
        send_json(&mut ws, json!({"type": "auth_ok"})).await;
        let push_sub = recv_json(&mut ws).await;
        let ent_sub = recv_json(&mut ws).await;
        assert_eq!(
            (push_sub["id"].as_u64(), ent_sub["id"].as_u64()),
            (Some(1), Some(2))
        );
        send_json(
            &mut ws,
            json!({"id": 2, "type": "result", "success": true, "result": null}),
        )
        .await;
        send_json(
            &mut ws,
            json!({"id": 2, "type": "event", "event":
            {"a": {"light.desk": {"s": "off", "a": {"friendly_name": "Desk"}}}}}),
        )
        .await;
        // First call succeeds, second one fails.
        let first = recv_json(&mut ws).await;
        assert_eq!(first["type"], "call_service");
        assert_eq!(first["target"]["entity_id"], "light.desk");
        send_json(
            &mut ws,
            json!({"id": first["id"], "type": "result", "success": true, "result": {}}),
        )
        .await;
        let second = recv_json(&mut ws).await;
        assert!(
            second["id"].as_u64() > first["id"].as_u64(),
            "ids must increase"
        );
        send_json(
            &mut ws,
            json!({"id": second["id"], "type": "result", "success": false,
            "error": {"code": "not_found", "message": "Service not found."}}),
        )
        .await;
        std::future::pending::<()>().await;
    })
    .await;
    let (tx, _rx) = mpsc::channel(1);
    let chan = channel(url, "good");
    let link = chan.link.clone();
    let task = tokio::spawn(chan.run(tx, |_| {}));

    timeout(Duration::from_secs(5), link.changed.notified())
        .await
        .unwrap();
    // `changed` also fires on the session reset, so wait for the entity itself.
    while link.entities().is_empty() {
        timeout(Duration::from_secs(5), link.changed.notified())
            .await
            .unwrap();
    }
    assert_eq!(link.entities()[0].name, "Desk");
    link.call_service(ServiceRequest::simple("light", "toggle", "light.desk").unwrap())
        .await
        .unwrap();
    let err = link
        .call_service(ServiceRequest::simple("light", "toggle", "light.desk").unwrap())
        .await
        .unwrap_err();
    assert!(err.contains("not_found"), "{err}");
    task.abort();
}

#[tokio::test]
async fn invalid_token_stops_without_retry() {
    let url = fake_ha(|mut ws| async move {
        send_json(&mut ws, json!({"type": "auth_required"})).await;
        recv_json(&mut ws).await;
        send_json(
            &mut ws,
            json!({"type": "auth_invalid", "message": "Invalid access token or password"}),
        )
        .await;
    })
    .await;
    let (tx, _rx) = mpsc::channel(1);
    let statuses = Arc::new(Mutex::new(Vec::new()));
    let s = statuses.clone();
    // Returns on its own: a retry would hang on the closed fake server.
    timeout(
        Duration::from_secs(5),
        channel(url, "bad").run(tx, move |st| s.lock().unwrap().push(st)),
    )
    .await
    .expect("run must stop on auth_invalid");
    assert!(matches!(
        statuses.lock().unwrap().last(),
        Some(PushStatus::Stopped(m)) if m.contains("token rejected")
    ));
}

#[tokio::test]
async fn refused_push_channel_is_fatal() {
    let url = fake_ha(|mut ws| async move {
        send_json(&mut ws, json!({"type": "auth_required"})).await;
        recv_json(&mut ws).await;
        send_json(&mut ws, json!({"type": "auth_ok"})).await;
        recv_json(&mut ws).await;
        send_json(
            &mut ws,
            serde_json::from_str(include_str!(
                "../../../tests/fixtures/ha/ws_result_error.json"
            ))
            .unwrap(),
        )
        .await;
    })
    .await;
    let (tx, _rx) = mpsc::channel(1);
    let statuses = Arc::new(Mutex::new(Vec::new()));
    let s = statuses.clone();
    timeout(
        Duration::from_secs(5),
        channel(url, "good").run(tx, move |st| s.lock().unwrap().push(st)),
    )
    .await
    .expect("run must stop when the channel is refused");
    assert!(matches!(
        statuses.lock().unwrap().last(),
        Some(PushStatus::Stopped(m)) if m.contains("unauthorized")
    ));
}

#[tokio::test]
async fn push_channel_not_ready_during_ha_start_is_retried() {
    let url = fake_ha(|mut ws| async move {
        send_json(&mut ws, json!({"type": "auth_required"})).await;
        recv_json(&mut ws).await;
        send_json(&mut ws, json!({"type": "auth_ok"})).await;
        recv_json(&mut ws).await;
        send_json(
            &mut ws,
            json!({"id": 1, "type": "result", "success": false,
                   "error": {"code": "not_found", "message": "Webhook ID not found"}}),
        )
        .await;
    })
    .await;
    let (tx, _rx) = mpsc::channel(1);
    let (status_tx, mut statuses) = mpsc::unbounded_channel();
    let ws = channel(url, "good");
    let run = ws.run(tx, move |st| {
        let _ = status_tx.send(st);
    });
    let refused = async {
        loop {
            match statuses.recv().await.expect("still running") {
                PushStatus::Stopped(m) => panic!("must retry, but stopped: {m}"),
                st if format!("{st:?}").contains("not_found") => return,
                _ => {}
            }
        }
    };
    timeout(Duration::from_secs(5), async {
        tokio::select! {
            _ = run => panic!("run must not end"),
            () = refused => {}
        }
    })
    .await
    .expect("the refusal is reported");
}
