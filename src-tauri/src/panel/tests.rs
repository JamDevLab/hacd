use super::*;
use serde_json::json;

fn layout(cards: Value, columns: u8) -> PanelLayout {
    serde_json::from_value(json!({"columns": columns, "cards": cards})).unwrap()
}

fn card(id: &str, kind: &str, entity: &str) -> Value {
    json!({"id": id, "type": kind, "entity": entity})
}

#[test]
fn migrates_favorites_to_entity_cards() {
    let l = PanelLayout::from_favorites(&["light.desk".into(), "scene.movie".into()]);
    assert_eq!(l.columns, 3);
    assert_eq!(l.cards.len(), 2);
    assert_eq!(l.cards[1].id, "c2");
    assert!(
        l.cards
            .iter()
            .all(|c| c.kind == CardType::Entity && c.w == 1)
    );
    assert_eq!(l.favorites(), ["light.desk", "scene.movie"]);
}

#[test]
fn favorites_are_the_toggleable_entities_once_each() {
    let l = layout(
        json!([
            card("a", "light", "light.desk"),
            card("b", "person", "person.me"),
            card("c", "entity", "light.desk"),
            card("d", "camera", "camera.door"),
        ]),
        3,
    );
    assert_eq!(l.favorites(), ["light.desk"]);
}

#[test]
fn unknown_card_type_is_ignored_on_load() {
    let l = layout(
        json!([
            card("a", "hologram", "light.x"),
            card("b", "entity", "light.y")
        ]),
        3,
    );
    assert_eq!(l.cards.len(), 1);
    assert_eq!(l.cards[0].id, "b");
}

#[test]
fn validated_checks_columns_count_ids_and_spans() {
    assert!(layout(json!([]), 1).validated().is_err());
    assert!(layout(json!([]), 7).validated().is_err());
    assert!(layout(json!([]), 2).validated().is_ok());
    let many: Vec<_> = (0..25)
        .map(|i| card(&format!("c{i}"), "entity", "light.x"))
        .collect();
    assert!(
        layout(json!(many), 3)
            .validated()
            .unwrap_err()
            .contains("At most 24")
    );
    let dup = json!([
        card("a", "entity", "light.x"),
        card("a", "entity", "light.y")
    ]);
    assert!(layout(dup, 3).validated().unwrap_err().contains("twice"));
    for bad in [
        json!({"id": "a", "type": "entity", "entity": "light.x", "w": 4}),
        json!({"id": "a", "type": "entity", "entity": "light.x", "h": 0}),
        json!({"id": "A b", "type": "entity", "entity": "light.x"}),
        json!({"id": "a", "type": "entity", "entity": "Light X"}),
    ] {
        assert!(layout(json!([bad]), 3).validated().is_err());
    }
}

#[test]
fn card_type_must_fit_the_domain() {
    for (kind, entity, ok) in [
        ("light", "light.x", true),
        ("light", "switch.x", false),
        ("button", "script.x", true),
        ("switch", "fan.x", true),
        ("person", "person.me", true),
        ("climate", "light.x", false),
        ("entity", "sun.sun", false),
        ("entity", "climate.x", true),
    ] {
        let l = layout(json!([card("a", kind, entity)]), 3);
        assert_eq!(l.cards[0].check().is_ok(), ok, "{kind} {entity}");
    }
}

#[test]
fn spans_are_clamped_to_the_columns() {
    let c = json!({"id": "a", "type": "entity", "entity": "light.x", "w": 3});
    let l = layout(json!([c]), 2).validated().unwrap();
    assert_eq!(l.cards[0].w, 2);
}

#[test]
fn sanitized_drops_broken_cards_and_fixes_columns() {
    let l = layout(
        json!([
            card("a", "entity", "light.x"),
            card("b", "light", "switch.x"),
            card("a", "entity", "light.y")
        ]),
        9,
    )
    .sanitized();
    assert_eq!(l.columns, 3);
    assert_eq!(l.cards.len(), 1);
}

#[test]
fn new_card_derives_type_size_and_id() {
    let taken = vec!["c1".to_string(), "c3".to_string()];
    let c = new_card("light.desk", None, &taken).unwrap();
    assert_eq!(
        (c.id.as_str(), c.kind, c.w, c.h),
        ("c2", CardType::Light, 2, 1)
    );
    let c = new_card("camera.door", None, &[]).unwrap();
    assert_eq!((c.kind, c.interval), (CardType::Camera, 10));
    assert_eq!(
        new_card("scene.x", None, &[]).unwrap().kind,
        CardType::Button
    );
    assert_eq!(
        new_card("switch.x", None, &[]).unwrap().kind,
        CardType::Switch
    );
    assert!(new_card("sun.sun", None, &[]).is_err());
    assert!(new_card("nonsense", None, &[]).is_err());
}

#[test]
fn toggle_action_uses_the_fixed_service() {
    let c = new_card("light.desk", None, &[]).unwrap();
    let r = request(&c, "toggle", None).unwrap();
    assert_eq!((r.domain(), r.service()), ("light", "toggle"));
    let c = new_card("scene.x", None, &[]).unwrap();
    assert_eq!(request(&c, "toggle", None).unwrap().service(), "turn_on");
    let p = new_card("person.me", None, &[]).unwrap();
    assert!(request(&p, "toggle", None).is_err());
    assert!(request(&c, "rm -rf", None).is_err());
}

#[test]
fn assist_card_has_no_entity_but_a_label_and_a_tap() {
    assert!(new_card("light.desk", Some(CardType::Assist), &[]).is_err());
    let mut c = new_card("", Some(CardType::Assist), &[]).unwrap();
    assert!(request(&c, "toggle", None).is_err(), "never a service call");
    c.label = "Frag".into();
    let l = PanelLayout {
        cards: vec![c],
        ..Default::default()
    };
    let card = &light::state(&l, &[], true).cards[0];
    assert_eq!((card.title.as_str(), card.state.as_str()), ("Frag", ""));
    assert_eq!(card.tap, Some("open"));
}

#[test]
fn spacer_has_no_entity_and_other_cards_need_one() {
    assert!(new_card("", Some(CardType::Spacer), &[]).is_ok());
    assert!(new_card("light.desk", Some(CardType::Spacer), &[]).is_err());
    assert!(new_card("", Some(CardType::Light), &[]).is_err());
    let l = layout(
        json!([card("c1", "spacer", ""), card("c2", "light", "light.a")]),
        3,
    );
    assert_eq!(l.validated().unwrap().cards.len(), 2);
}

#[test]
fn command_card_shows_its_id_and_never_calls_a_service() {
    assert!(new_card("light.desk", Some(CardType::Command), &[]).is_err());
    let mut c = new_card("", Some(CardType::Command), &[]).unwrap();
    c.command = "backup".into();
    assert!(request(&c, "run", None).is_err());
    let l = PanelLayout {
        cards: vec![c],
        ..Default::default()
    };
    let card = &light::state(&l, &[], true).cards[0];
    assert_eq!((card.title.as_str(), card.state.as_str()), ("backup", ""));
    assert_eq!(card.tap, Some("run"));
}
