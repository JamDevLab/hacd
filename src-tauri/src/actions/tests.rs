use super::*;
use serde_json::json;
use std::time::{Duration, Instant};

fn all_on() -> EnabledCommands {
    EnabledCommands {
        lock: true,
        sleep: true,
        shutdown: true,
        restart: true,
        volume: true,
        mute: true,
        open_url: true,
        unmute: true,
        hibernate: true,
        logoff: true,
        monitor_off: true,
        media: true,
        resend_sensors: true,
        sound: true,
        keep_awake: true,
        audio_output: true,
        audio_input: true,
        app_volume: true,
        brightness: true,
    }
}

fn entry(id: &str) -> CustomAction {
    CustomAction {
        id: id.into(),
        program: "/usr/bin/true".into(),
        args: vec!["-x".into()],
    }
}

fn run(name: &str, data: Value) -> Result<Action, Rejection> {
    resolve(name, &data, &all_on(), &[entry("backup")])
}

#[test]
fn simple_commands_resolve_when_enabled() {
    assert_eq!(run("command_lock", json!({})), Ok(Action::Lock));
    assert_eq!(run("command_sleep", json!({})), Ok(Action::Sleep));
    assert_eq!(run("command_shutdown", json!({})), Ok(Action::Shutdown));
    assert_eq!(run("command_restart", json!({})), Ok(Action::Restart));
    assert_eq!(run("command_mute", json!({})), Ok(Action::Mute));
}

#[test]
fn new_commands_resolve_when_enabled() {
    let cases = [
        ("command_unmute", Action::Unmute),
        ("command_hibernate", Action::Hibernate),
        ("command_logoff", Action::Logoff),
        ("command_monitor_off", Action::MonitorOff),
        ("command_monitor_on", Action::MonitorOn),
        (
            "command_media_play_pause",
            Action::Media(MediaKey::PlayPause),
        ),
        ("command_media_next", Action::Media(MediaKey::Next)),
        ("command_media_previous", Action::Media(MediaKey::Previous)),
        ("command_media_stop", Action::Media(MediaKey::Stop)),
        ("command_resend_sensors", Action::ResendSensors),
        ("command_keep_awake", Action::KeepAwake),
        ("command_allow_sleep", Action::AllowSleep),
    ];
    for (name, action) in cases {
        assert_eq!(run(name, json!({})), Ok(action), "{name}");
    }
}

#[test]
fn everything_is_disabled_by_default() {
    let off = EnabledCommands::default();
    for name in [
        "command_lock",
        "command_sleep",
        "command_shutdown",
        "command_restart",
        "command_mute",
        "command_volume",
        "command_open_url",
        "command_unmute",
        "command_hibernate",
        "command_logoff",
        "command_monitor_off",
        "command_monitor_on",
        "command_media_play_pause",
        "command_media_next",
        "command_media_previous",
        "command_media_stop",
        "command_resend_sensors",
        "command_keep_awake",
        "command_allow_sleep",
        "command_audio_output",
        "command_audio_input",
        "command_app_volume",
        "command_brightness",
    ] {
        let data = json!({"level": 5, "url": "https://example.org", "name": "Speakers"});
        assert_eq!(
            resolve(name, &data, &off, &[]),
            Err(Rejection::Disabled),
            "{name}"
        );
    }
}

#[test]
fn only_the_enabled_command_runs() {
    let only_lock = EnabledCommands {
        lock: true,
        ..Default::default()
    };
    assert_eq!(
        resolve("command_lock", &json!({}), &only_lock, &[]),
        Ok(Action::Lock)
    );
    assert_eq!(
        resolve("command_shutdown", &json!({}), &only_lock, &[]),
        Err(Rejection::Disabled)
    );
}

#[test]
fn unknown_commands_are_rejected() {
    for name in [
        "command_format_disk",
        "command_",
        "lock",
        "clear_notification",
        "",
    ] {
        assert_eq!(run(name, json!({})), Err(Rejection::Unknown), "{name:?}");
    }
}

#[test]
fn volume_accepts_integers_from_0_to_100() {
    assert_eq!(
        run("command_volume", json!({"level": 0})),
        Ok(Action::SetVolume(0))
    );
    assert_eq!(
        run("command_volume", json!({"level": 100})),
        Ok(Action::SetVolume(100))
    );
}

#[test]
fn volume_rejects_bad_levels() {
    for level in [
        json!(101),
        json!(-1),
        json!(50.5),
        json!("50"),
        json!(null),
        json!(true),
    ] {
        assert!(
            matches!(
                run("command_volume", json!({ "level": level })),
                Err(Rejection::InvalidData(_))
            ),
            "{level}"
        );
    }
    assert!(matches!(
        run("command_volume", json!({})),
        Err(Rejection::InvalidData(_))
    ));
}

#[test]
fn open_url_accepts_http_and_https_only() {
    assert_eq!(
        run(
            "command_open_url",
            json!({"url": "https://example.org/a b".replace(' ', "%20")})
        ),
        Ok(Action::OpenUrl("https://example.org/a%20b".into()))
    );
    assert!(
        run(
            "command_open_url",
            json!({"url": "http://192.168.1.2:8123/x"})
        )
        .is_ok()
    );
    for url in [
        "file:///etc/passwd",
        "javascript:alert(1)",
        "data:text/html,hi",
        "ms-settings:",
        "ftp://example.org",
        "https://",
        "not a url",
        "https://example.org/\nfile:///x",
        "",
    ] {
        assert!(
            matches!(
                run("command_open_url", json!({ "url": url })),
                Err(Rejection::InvalidData(_))
            ),
            "{url:?}"
        );
    }
    assert!(matches!(
        run("command_open_url", json!({})),
        Err(Rejection::InvalidData(_))
    ));
    assert!(matches!(
        run("command_open_url", json!({"url": 5})),
        Err(Rejection::InvalidData(_))
    ));
}

#[test]
fn open_url_rejects_oversized_input() {
    let url = format!("https://example.org/{}", "a".repeat(MAX_URL_LEN));
    assert!(matches!(
        run("command_open_url", json!({ "url": url })),
        Err(Rejection::InvalidData(_))
    ));
}

#[test]
fn run_uses_program_and_args_from_the_allowlist_only() {
    // Extra fields from HA are ignored: they cannot change what is started.
    let data = json!({"id": "backup", "program": "rm", "args": ["-rf", "/"]});
    assert_eq!(
        run("command_run", data),
        Ok(Action::Run {
            program: "/usr/bin/true".into(),
            args: vec!["-x".into()]
        })
    );
}

#[test]
fn run_rejects_unknown_or_missing_ids() {
    assert_eq!(
        run("command_run", json!({"id": "Backup"})),
        Err(Rejection::NotInAllowlist)
    );
    assert_eq!(
        run("command_run", json!({"id": "backup "})),
        Err(Rejection::NotInAllowlist)
    );
    assert_eq!(
        run("command_run", json!({"id": ""})),
        Err(Rejection::NotInAllowlist)
    );
    assert!(matches!(
        run("command_run", json!({})),
        Err(Rejection::InvalidData(_))
    ));
    assert!(matches!(
        run("command_run", json!({"id": 1})),
        Err(Rejection::InvalidData(_))
    ));
    assert_eq!(
        resolve("command_run", &json!({"id": "backup"}), &all_on(), &[]),
        Err(Rejection::NotInAllowlist)
    );
}

#[test]
fn only_shutdown_restart_and_logoff_are_destructive() {
    assert!(Action::Shutdown.is_destructive() && Action::Restart.is_destructive());
    assert!(Action::Logoff.is_destructive() && !Action::Hibernate.is_destructive());
    assert!(!Action::Sleep.is_destructive() && !Action::Lock.is_destructive());
}

#[test]
fn allowlist_validation_catches_bad_entries() {
    assert!(validate_allowlist(&[entry("a"), entry("b")]).is_ok());
    assert!(validate_allowlist(&[entry("a"), entry("a")]).is_err());
    assert!(validate_allowlist(&[entry(" ")]).is_err());
    let no_program = CustomAction {
        program: "".into(),
        ..entry("a")
    };
    assert!(validate_allowlist(&[no_program]).is_err());
    let long_arg = CustomAction {
        args: vec!["x".repeat(MAX_FIELD + 1)],
        ..entry("a")
    };
    assert!(validate_allowlist(&[long_arg]).is_err());
    let many: Vec<_> = (0..=MAX_ALLOWLIST).map(|i| entry(&i.to_string())).collect();
    assert!(validate_allowlist(&many).is_err());
}

#[test]
fn rate_limiter_blocks_the_same_key_within_five_seconds() {
    let mut r = RateLimiter::default();
    let t0 = Instant::now();
    assert!(r.allow("lock", t0));
    assert!(!r.allow("lock", t0 + Duration::from_secs(4)));
    assert!(r.allow("sleep", t0 + Duration::from_secs(4)));
    assert!(r.allow("lock", t0 + RATE_LIMIT));
}

#[test]
fn only_own_programs_are_limited_per_id() {
    let program = Action::Run {
        program: "p".into(),
        args: vec![],
    };
    let (a, b) = (json!({"id": "a"}), json!({"id": "b"}));
    assert_eq!(
        rate_key("command_lock", &Action::Lock, &a),
        rate_key("command_lock", &Action::Lock, &b)
    );
    assert_ne!(
        rate_key("command_run", &program, &a),
        rate_key("command_run", &program, &b)
    );
}

#[test]
fn media_and_volume_skip_the_rate_limit() {
    assert!(!Action::Media(MediaKey::PlayPause).is_rate_limited());
    assert!(!Action::SetVolume(30).is_rate_limited());
    assert!(Action::Lock.is_rate_limited());
    assert!(Action::Shutdown.is_rate_limited());
}

#[test]
fn trimmed_strips_id_and_program_whitespace() {
    let list = trimmed(vec![CustomAction {
        id: " backup ".into(),
        program: "\tbackup.sh ".into(),
        args: vec![" x".into()],
    }]);
    assert_eq!(list[0].id, "backup");
    assert_eq!(list[0].program, "backup.sh");
    assert_eq!(list[0].args, [" x"]);
}

#[test]
fn play_sound_needs_the_flag_and_a_clean_url() {
    let url = json!({"url": "/api/tts_proxy/abc.wav"});
    assert_eq!(
        run("command_play_sound", url.clone()),
        Ok(Action::PlaySound("/api/tts_proxy/abc.wav".into()))
    );
    assert_eq!(run("command_stop_sound", json!({})), Ok(Action::StopSound));
    assert!(run("command_play_sound", json!({})).is_err());
    assert!(run("command_play_sound", json!({"url": "a b"})).is_err());
    let off = EnabledCommands::default();
    assert_eq!(
        resolve("command_play_sound", &url, &off, &[]),
        Err(Rejection::Disabled)
    );
}

#[test]
fn tts_needs_the_flag_a_text_and_clean_names() {
    assert_eq!(
        run("command_tts", json!({"text": " Hallo Welt "})),
        Ok(Action::Speak {
            text: "Hallo Welt".into(),
            engine: None,
            language: None
        })
    );
    assert_eq!(
        run(
            "command_tts",
            json!({"text": "Hi", "engine": "tts.piper", "language": "de-DE"})
        ),
        Ok(Action::Speak {
            text: "Hi".into(),
            engine: Some("tts.piper".into()),
            language: Some("de-DE".into())
        })
    );
    for bad in [
        json!({}),
        json!({"text": "  "}),
        json!({"text": "Hi", "engine": "a/b"}),
        json!({"text": "Hi", "language": 5}),
    ] {
        assert!(run("command_tts", bad).is_err());
    }
    let off = EnabledCommands::default();
    assert_eq!(
        resolve("command_tts", &json!({"text": "Hi"}), &off, &[]),
        Err(Rejection::Disabled)
    );
}

#[test]
fn messages_list_only_what_is_enabled() {
    assert!(EnabledCommands::default().messages().is_empty());
    let on = EnabledCommands {
        media: true,
        lock: true,
        ..Default::default()
    };
    assert_eq!(on.messages().len(), 5);
    assert!(on.messages().contains(&"command_lock"));
    assert!(!on.messages().contains(&"command_sleep"));
    // Every listed message is one resolve() knows.
    for m in all_on().messages() {
        let r = resolve(
            m,
            &json!({"level": 1, "url": "https://a.b", "name": "x", "text": "x"}),
            &all_on(),
            &[],
        );
        assert!(r.is_ok(), "{m}");
    }
}

#[test]
fn audio_output_needs_a_plain_name() {
    assert_eq!(
        run("command_audio_output", json!({"name": " Headphones "})),
        Ok(Action::AudioOutput("Headphones".into()))
    );
    for data in [
        json!({}),
        json!({"name": ""}),
        json!({"name": 5}),
        json!({"name": "a\nb"}),
        json!({"name": "x".repeat(129)}),
    ] {
        assert!(matches!(
            run("command_audio_output", data),
            Err(Rejection::InvalidData(_))
        ));
    }
}

#[test]
fn app_volume_needs_a_name_and_a_level() {
    assert_eq!(
        run(
            "command_app_volume",
            json!({"name": "Spotify", "level": 30})
        ),
        Ok(Action::AppVolume {
            name: "Spotify".into(),
            level: 30
        })
    );
    for data in [
        json!({"name": "Spotify"}),
        json!({"level": 30}),
        json!({"name": "Spotify", "level": 101}),
        json!({"name": "Spotify", "level": "30"}),
    ] {
        assert!(matches!(
            run("command_app_volume", data),
            Err(Rejection::InvalidData(_))
        ));
    }
}

#[test]
fn audio_input_takes_a_device_name() {
    assert_eq!(
        run("command_audio_input", json!({"name": "Headset"})),
        Ok(Action::AudioInput("Headset".into()))
    );
}

#[test]
fn brightness_needs_a_level() {
    let ok = run("command_brightness", json!({"level": 40}));
    assert_eq!(ok, Ok(Action::Brightness(40)));
    for bad in [json!({}), json!({"level": 101}), json!({"level": "40"})] {
        assert!(matches!(
            run("command_brightness", bad),
            Err(Rejection::InvalidData(_))
        ));
    }
}
