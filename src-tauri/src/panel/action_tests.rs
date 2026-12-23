use super::*;
use serde_json::{Map, Value, json};

#[test]
fn light_brightness_becomes_brightness_pct() {
    let c = new_card("light.desk", None, &[]).unwrap();
    let r = request(&c, "brightness", Some(&json!(40.4))).unwrap();
    assert_eq!((r.domain(), r.service()), ("light", "turn_on"));
    assert_eq!(r.data()["brightness_pct"], 40);
    for bad in [json!(0), json!(101), json!("50"), json!(null)] {
        assert!(request(&c, "brightness", Some(&bad)).is_err(), "{bad}");
    }
    assert!(request(&c, "brightness", None).is_err());
}

#[test]
fn cover_actions_map_to_cover_services() {
    let c = new_card("cover.blind", None, &[]).unwrap();
    for (action, service) in [
        ("open", "open_cover"),
        ("close", "close_cover"),
        ("stop", "stop_cover"),
    ] {
        let r = request(&c, action, None).unwrap();
        assert_eq!((r.domain(), r.service()), ("cover", service));
    }
    let r = request(&c, "position", Some(&json!(30))).unwrap();
    assert_eq!(r.data()["position"], 30);
    assert!(request(&c, "position", Some(&json!(101))).is_err());
    assert!(request(&c, "brightness", Some(&json!(5))).is_err());
}

#[test]
fn climate_temperature_snaps_to_half_degrees_and_mode_is_checked() {
    let c = new_card("climate.living", None, &[]).unwrap();
    let r = request(&c, "temperature", Some(&json!(21.3))).unwrap();
    assert_eq!((r.domain(), r.service()), ("climate", "set_temperature"));
    assert_eq!(r.data()["temperature"], 21.5);
    assert!(request(&c, "temperature", Some(&json!(150))).is_err());
    assert!(request(&c, "temperature", Some(&json!("hot"))).is_err());
    let r = request(&c, "mode", Some(&json!("heat"))).unwrap();
    assert_eq!(r.service(), "set_hvac_mode");
    assert_eq!(r.data()["hvac_mode"], "heat");
    assert!(request(&c, "mode", Some(&json!("; rm -rf /"))).is_err());
    assert!(request(&c, "mode", None).is_err());
}

fn custom(service: &str, data: Value) -> Card {
    let mut c = new_card("light.desk", Some(CardType::Custom), &[]).unwrap();
    c.service = service.into();
    c.data = data.as_object().cloned().unwrap_or_default();
    c
}

#[test]
fn custom_card_runs_its_saved_allowlisted_service() {
    let c = custom(
        "light.turn_on",
        json!({"brightness_pct": 50, "effect": "party"}),
    );
    c.check().unwrap();
    let r = request(&c, "run", Some(&json!("script.evil"))).unwrap();
    assert_eq!(
        (r.domain(), r.service(), r.entity_id()),
        ("light", "turn_on", "light.desk")
    );
    assert_eq!(r.data()["brightness_pct"], 50);
    assert!(request(&c, "toggle", None).is_err());
}

#[test]
fn custom_card_rejects_unknown_services_retargeting_and_odd_data() {
    for (service, data) in [
        ("shell_command.run", json!({})),
        ("homeassistant.restart", json!({})),
        ("light", json!({})),
        ("light.turn_on", json!({"entity_id": "all"})),
        ("light.turn_on", json!({"nested": {"a": 1}})),
        ("light.turn_on", json!({"list": [1]})),
        ("light.turn_on", json!({"Bad Key": 1})),
    ] {
        assert!(
            custom(service, data.clone()).check().is_err(),
            "{service} {data}"
        );
    }
    let too_many: Map<String, Value> = (0..9).map(|i| (format!("k{i}"), json!(i))).collect();
    assert!(
        custom("light.turn_on", Value::Object(too_many))
            .check()
            .is_err()
    );
    assert!(
        custom("light.turn_on", json!({"s": "x".repeat(201)}))
            .check()
            .is_err()
    );
}

#[test]
fn camera_images_come_from_the_camera_proxy_of_the_entity_only() {
    assert_eq!(
        camera_path("camera.front_door").as_deref(),
        Some("/api/camera_proxy/camera.front_door")
    );
    for bad in [
        "light.x",
        "camera",
        "camera.",
        "camera.a/../b",
        "camera.a?x=1",
        "http://evil/x",
    ] {
        assert_eq!(camera_path(bad), None, "{bad}");
    }
}

#[test]
fn camera_card_needs_a_sane_interval_and_has_no_actions() {
    let mut c = new_card("camera.door", None, &[]).unwrap();
    assert_eq!(c.interval, 10);
    assert!(request(&c, "toggle", None).is_err());
    for (secs, ok) in [(4, false), (5, true), (300, true), (301, false), (0, false)] {
        c.interval = secs;
        assert_eq!(c.check().is_ok(), ok, "{secs}");
    }
    c.interval = 10;
    for (degrees, ok) in [
        (0, true),
        (90, true),
        (270, true),
        (45, false),
        (360, false),
    ] {
        c.rotate = degrees;
        assert_eq!(c.check().is_ok(), ok, "{degrees}");
    }
}

#[test]
fn light_color_is_hue_and_saturation_only() {
    let c = new_card("light.desk", None, &[]).unwrap();
    let r = request(&c, "color", Some(&json!([210.04, 60]))).unwrap();
    assert_eq!((r.domain(), r.service()), ("light", "turn_on"));
    assert_eq!(r.data()["hs_color"], json!([210.0, 60.0]));
    for bad in [
        json!([361, 50]),
        json!([10, 101]),
        json!([-1, 5]),
        json!([10]),
        json!([1, 2, 3]),
        json!(["1", 2]),
        json!(180),
        json!(null),
    ] {
        assert!(request(&c, "color", Some(&bad)).is_err(), "{bad}");
    }
    assert!(request(&c, "color", None).is_err());
    let cover = new_card("cover.blind", None, &[]).unwrap();
    assert!(request(&cover, "color", Some(&json!([1, 2]))).is_err());
}

#[test]
fn climate_on_and_off_use_turn_services() {
    let c = new_card("climate.living", None, &[]).unwrap();
    for (action, service) in [("on", "turn_on"), ("off", "turn_off")] {
        let r = request(&c, action, None).unwrap();
        assert_eq!((r.domain(), r.service()), ("climate", service));
    }
    let light = new_card("light.desk", None, &[]).unwrap();
    assert!(request(&light, "on", None).is_err());
}

#[test]
fn climate_fan_swing_and_preset_take_one_checked_name() {
    let c = new_card("climate.ac", None, &[]).unwrap();
    for (action, service, key) in [
        ("fan_mode", "set_fan_mode", "fan_mode"),
        ("swing_mode", "set_swing_mode", "swing_mode"),
        ("preset_mode", "set_preset_mode", "preset_mode"),
    ] {
        let r = request(&c, action, Some(&json!("Quiet night"))).unwrap();
        assert_eq!((r.domain(), r.service()), ("climate", service));
        assert_eq!(r.data()[key], json!("Quiet night"));
        for bad in [
            json!(""),
            json!("  "),
            json!("a\nb"),
            json!("x".repeat(41)),
            json!(3),
            json!(null),
        ] {
            assert!(request(&c, action, Some(&bad)).is_err(), "{bad}");
        }
    }
    let light = new_card("light.desk", None, &[]).unwrap();
    assert!(request(&light, "fan_mode", Some(&json!("auto"))).is_err());
}

#[test]
fn detail_flag_is_stored_only_when_set() {
    let mut c = new_card("climate.ac", None, &[]).unwrap();
    assert!(!serde_json::to_string(&c).unwrap().contains("detail"));
    c.detail = true;
    assert!(
        serde_json::to_string(&c)
            .unwrap()
            .contains("\"detail\":true")
    );
}

#[test]
fn climate_range_needs_two_ordered_temperatures() {
    let c = new_card("climate.ac", None, &[]).unwrap();
    let r = request(&c, "range", Some(&json!([20.2, 24]))).unwrap();
    assert_eq!(r.service(), "set_temperature");
    assert_eq!(r.data()["target_temp_low"], json!(20.0));
    assert_eq!(r.data()["target_temp_high"], json!(24.0));
    for bad in [
        json!([24, 20]),
        json!([20]),
        json!([20, 120]),
        json!("20"),
        json!(null),
    ] {
        assert!(request(&c, "range", Some(&bad)).is_err(), "{bad}");
    }
}

#[test]
fn cover_presets_are_limited() {
    let mut c = new_card("cover.blinds", None, &[]).unwrap();
    c.presets = vec![10, 40, 100];
    assert!(c.check().is_ok());
    c.presets = vec![101];
    assert!(c.check().is_err());
    c.presets = vec![1; 7];
    assert!(c.check().is_err());
}

#[test]
fn card_colour_and_icon_are_checked() {
    let mut c = new_card("light.desk", None, &[]).unwrap();
    c.color = "teal".into();
    c.icon = "lamp".into();
    assert!(c.check().is_ok());
    c.color = "url(javascript:x)".into();
    assert!(c.check().is_err());
    c.color = String::new();
    c.icon = "Bad Icon!".into();
    assert!(c.check().is_err());
}

#[test]
fn new_card_types_call_their_own_domain_only() {
    for (entity, action, value, domain, service) in [
        ("lock.door", "unlock", None, "lock", "unlock"),
        ("vacuum.rob", "home", None, "vacuum", "return_to_base"),
        (
            "humidifier.air",
            "humidity",
            Some(json!(55)),
            "humidifier",
            "set_humidity",
        ),
        (
            "alarm_control_panel.house",
            "arm_night",
            None,
            "alarm_control_panel",
            "alarm_arm_night",
        ),
        ("media_player.tv", "on", None, "media_player", "turn_on"),
        (
            "media_player.tv",
            "mute",
            Some(json!(1)),
            "media_player",
            "volume_mute",
        ),
        (
            "media_player.tv",
            "seek",
            Some(json!(90)),
            "media_player",
            "media_seek",
        ),
        (
            "media_player.tv",
            "volume",
            Some(json!(30)),
            "media_player",
            "volume_set",
        ),
    ] {
        let c = new_card(entity, None, &[]).unwrap_or_else(|e| panic!("{entity}: {e}"));
        let r = request(&c, action, value.as_ref()).unwrap();
        assert_eq!((r.domain(), r.service()), (domain, service));
    }
    let tv = new_card("media_player.tv", None, &[]).unwrap();
    assert_eq!(
        request(&tv, "volume", Some(&json!(30))).unwrap().data()["volume_level"],
        json!(0.3)
    );
    assert!(request(&tv, "volume", Some(&json!(101))).is_err());
    let lock = new_card("lock.door", None, &[]).unwrap();
    assert!(request(&lock, "arm_home", None).is_err());
}

#[test]
fn sensor_cards_default_to_a_day_of_history() {
    let c = new_card("sensor.temp", None, &[]).unwrap();
    assert_eq!((c.kind, c.hours), (CardType::Sensor, 24));
    let mut bad = c.clone();
    bad.hours = 500;
    assert!(bad.check().is_err());
    assert!(request(&c, "toggle", None).is_err());
}
