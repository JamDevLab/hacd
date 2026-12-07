//! Runs against the local docker test HA (dev/ha). Ignored by default:
//! HA_TEST_URL=http://127.0.0.1:8123 HA_TEST_TOKEN=... cargo test -- --ignored

use ha_companion_lib::ha::client::HaClient;
use ha_companion_lib::ha::registration::RegistrationRequest;
use ha_companion_lib::ha::webhook::{
    not_registered_ids, register_sensor_body, update_sensor_states_body,
};
use ha_companion_lib::os::{SysinfoSystem, SystemInfo};
use ha_companion_lib::sensors::system_sensors;

fn env() -> Option<(String, String)> {
    let url = std::env::var("HA_TEST_URL").ok()?;
    let token = std::env::var("HA_TEST_TOKEN").ok()?;
    assert!(
        url.starts_with("http://127.0.0.1") || url.starts_with("http://localhost"),
        "integration tests only run against a local test HA"
    );
    Some((url, token))
}

#[tokio::test]
#[ignore]
async fn registers_device_and_sensors_in_test_ha() {
    let Some((url, token)) = env() else {
        eprintln!("HA_TEST_URL / HA_TEST_TOKEN not set, skipping");
        return;
    };
    let client = HaClient::new(&url).unwrap();
    let req = RegistrationRequest::new(
        "integration-test-device",
        "Integration Test PC",
        "Linux",
        "test",
    );
    let reg = client.register(&token, &req).await.unwrap();

    let sensors = system_sensors(&SysinfoSystem::new().unwrap().read());
    for s in &sensors {
        let resp = client
            .webhook(&reg.webhook_id, &register_sensor_body(s))
            .await
            .unwrap();
        assert_eq!(resp["success"], true, "register_sensor {}", s.unique_id);
    }
    let resp = client
        .webhook(&reg.webhook_id, &update_sensor_states_body(&sensors))
        .await
        .unwrap();
    assert!(not_registered_ids(&resp).is_empty(), "{resp}");
    for s in &sensors {
        assert_eq!(resp[s.unique_id]["success"], true, "{resp}");
    }

    // HA must really expose the entity, a 200 alone proves nothing.
    let state: serde_json::Value = reqwest::Client::new()
        .get(format!(
            "{url}/api/states/sensor.integration_test_pc_cpu_usage"
        ))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(state["attributes"]["unit_of_measurement"], "%", "{state}");
}

#[tokio::test]
#[ignore]
async fn push_notification_arrives_over_websocket_and_action_is_accepted() {
    use ha_companion_lib::ha::push::Push;
    use ha_companion_lib::ha::webhook::notification_action_body;
    use ha_companion_lib::ha::ws_client::{PushChannel, PushStatus};
    use std::time::Duration;

    let Some((url, token)) = env() else {
        eprintln!("HA_TEST_URL / HA_TEST_TOKEN not set, skipping");
        return;
    };
    let client = HaClient::new(&url).unwrap();
    let req = RegistrationRequest::new(
        "integration-push-device",
        "Integration Push PC",
        "Linux",
        "test",
    );
    let reg = client.register(&token, &req).await.unwrap();

    let (tx, mut rx) = tokio::sync::mpsc::channel(4);
    let (conn_tx, mut conn_rx) = tokio::sync::mpsc::unbounded_channel();
    let channel = PushChannel {
        base_url: client.base_url().clone(),
        token: token.clone(),
        webhook_id: reg.webhook_id.clone(),
        link: Default::default(),
    };
    let task = tokio::spawn(channel.run(tx, move |s| {
        let _ = conn_tx.send(s);
    }));
    // Wait until HA accepted the push channel.
    loop {
        match tokio::time::timeout(Duration::from_secs(10), conn_rx.recv())
            .await
            .unwrap()
        {
            Some(PushStatus::Connected) => break,
            Some(PushStatus::Stopped(m)) => panic!("push channel stopped: {m}"),
            _ => {}
        }
    }

    let resp = reqwest::Client::new()
        .post(format!(
            "{url}/api/services/notify/mobile_app_integration_push_pc"
        ))
        .bearer_auth(&token)
        .json(&serde_json::json!({
            "title": "Doorbell",
            "message": "Someone is at the door",
            "data": {"tag": "door", "image": "/local/door.png",
                     "actions": [{"action": "OPEN_DOOR", "title": "Open"}]}
        }))
        .send()
        .await
        .unwrap();
    assert!(resp.status().is_success(), "notify call: {}", resp.status());

    let push = tokio::time::timeout(Duration::from_secs(10), rx.recv())
        .await
        .expect("push within 10 s")
        .unwrap();
    let Push::Show(n) = push else {
        panic!("expected notification, got {push:?}")
    };
    assert_eq!(n.title, "Doorbell");
    assert_eq!(n.tag.as_deref(), Some("door"));
    assert_eq!(n.image.as_deref(), Some("/local/door.png"));
    assert_eq!(n.actions[0].action, "OPEN_DOOR");

    let resp = client
        .webhook(
            &reg.webhook_id,
            &notification_action_body("OPEN_DOOR", Some("door"), "integration-push-device"),
        )
        .await
        .unwrap();
    assert!(resp.is_object(), "{resp}");
    task.abort();
}

#[tokio::test]
#[ignore]
async fn entity_subscription_delivers_sun_sun() {
    use ha_companion_lib::ha::ws_client::{PushChannel, PushStatus};
    use std::time::Duration;

    let Some((url, token)) = env() else {
        eprintln!("HA_TEST_URL / HA_TEST_TOKEN not set, skipping");
        return;
    };
    let client = HaClient::new(&url).unwrap();
    let req = RegistrationRequest::new(
        "integration-entities-device",
        "Integration Entities PC",
        "Linux",
        "test",
    );
    let reg = client.register(&token, &req).await.unwrap();

    let link = ha_companion_lib::ha::link::HaLink::default();
    let (tx, _rx) = tokio::sync::mpsc::channel(4);
    let (conn_tx, mut conn_rx) = tokio::sync::mpsc::unbounded_channel();
    let channel = PushChannel {
        base_url: client.base_url().clone(),
        token,
        webhook_id: reg.webhook_id,
        link: link.clone(),
    };
    let task = tokio::spawn(channel.run(tx, move |s| {
        let _ = conn_tx.send(s);
    }));
    loop {
        match tokio::time::timeout(Duration::from_secs(10), conn_rx.recv())
            .await
            .unwrap()
        {
            Some(PushStatus::Connected) => break,
            Some(PushStatus::Stopped(m)) => panic!("push channel stopped: {m}"),
            _ => {}
        }
    }
    // The initial `a` event follows the subscription result.
    tokio::time::timeout(Duration::from_secs(10), async {
        while !link.entities().iter().any(|e| e.entity_id == "sun.sun") {
            link.changed.notified().await;
        }
    })
    .await
    .expect("sun.sun within 10 s");
    task.abort();
}

#[tokio::test]
#[ignore]
async fn update_registration_changes_device_info() {
    let Some((url, token)) = env() else {
        eprintln!("HA_TEST_URL / HA_TEST_TOKEN not set, skipping");
        return;
    };
    let client = HaClient::new(&url).unwrap();
    let req = RegistrationRequest::new(
        "integration-test-device",
        "Integration Test PC",
        "Linux",
        "test",
    );
    let reg = client.register(&token, &req).await.unwrap();
    let updated = req.hardware("Test Vendor".into(), "Test Model".into());
    let resp = client
        .webhook(&reg.webhook_id, &updated.update_body())
        .await
        .unwrap();
    assert_eq!(resp["manufacturer"], "Test Vendor");
    assert_eq!(resp["model"], "Test Model");
    assert_eq!(resp["app_data"]["push_websocket_channel"], true);
}
