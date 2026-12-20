#![allow(clippy::unwrap_used)]

use rc4_platform_windows::brightness_scale::{from_percent, to_percent};
use rc4_platform_windows::chords::{self, ALT, CTRL, Chord, SHIFT, WIN, vk};
use rc4_platform_windows::desktops::{desktop_state, steps_to};
use rc4_platform_windows::icon::bgra_to_png;
use rc4_platform_windows::kind::{app_id_from_path, app_kind};
use rc4_proto::{Action, AppKind, DesktopState};

#[test]
fn app_id_is_the_lower_case_exe_name() {
    assert_eq!(
        app_id_from_path(r"C:\Program Files\Google\Chrome\Application\Chrome.exe"),
        "chrome.exe"
    );
    assert_eq!(app_id_from_path("notepad.exe"), "notepad.exe");
}

#[test]
fn kinds_follow_the_exe_name() {
    assert_eq!(app_kind("spotify.exe"), AppKind::Player);
    assert_eq!(app_kind("msedge.exe"), AppKind::Browser);
    assert_eq!(app_kind("notepad.exe"), AppKind::Generic);
}

#[test]
fn chords_use_windows_shortcuts() {
    assert_eq!(
        chords::chord_for(&Action::EditRedo),
        Some(Chord::new(vk::Y, CTRL))
    );
    assert_eq!(
        chords::chord_for(&Action::WindowClose),
        Some(Chord::new(vk::F4, ALT))
    );
    assert_eq!(
        chords::chord_for(&Action::BrowserTabPrev),
        Some(Chord::new(vk::TAB, CTRL | SHIFT))
    );
    assert_eq!(
        chords::chord_for(&Action::DesktopNext),
        Some(Chord::new(vk::RIGHT, CTRL | WIN))
    );
    assert_eq!(chords::chord_for(&Action::MediaNext), None);
}

#[test]
fn modifiers_are_pressed_ctrl_shift_alt_win() {
    let chord = Chord::new(vk::TAB, WIN | SHIFT | CTRL);
    assert_eq!(
        chord.modifier_keys(),
        vec![vk::CONTROL, vk::SHIFT, vk::LWIN]
    );
}

fn guid(n: u8) -> [u8; 16] {
    [n; 16]
}

#[test]
fn desktop_state_counts_guids_and_finds_the_current_one() {
    let ids = [guid(1), guid(2), guid(3)].concat();
    let state = desktop_state(&ids, Some(&guid(2)));
    assert_eq!(
        state,
        DesktopState {
            current: Some(2),
            total: Some(3)
        }
    );
}

#[test]
fn unreadable_desktop_values_give_unknown_state() {
    let unknown = DesktopState {
        current: None,
        total: None,
    };
    assert_eq!(desktop_state(&[], None), unknown);
    assert_eq!(desktop_state(&[1, 2, 3], None), unknown);
    let ids = [guid(1), guid(2)].concat();
    assert_eq!(
        desktop_state(&ids, Some(&guid(9))),
        DesktopState {
            current: None,
            total: Some(2)
        }
    );
}

#[test]
fn steps_to_a_desktop_go_forward_or_back() {
    let state = DesktopState {
        current: Some(3),
        total: Some(4),
    };
    assert_eq!(steps_to(&state, 1), Some(-2));
    assert_eq!(steps_to(&state, 4), Some(1));
    assert_eq!(steps_to(&state, 5), None);
    assert_eq!(
        steps_to(
            &DesktopState {
                current: None,
                total: Some(4)
            },
            1
        ),
        None
    );
}

#[test]
fn bgra_pixels_become_an_rgba_png() {
    let png = bgra_to_png(1, 1, &[10, 20, 30, 255]).unwrap();
    let decoder = png::Decoder::new(std::io::Cursor::new(png));
    let mut reader = decoder.read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    reader.next_frame(&mut buf).unwrap();
    assert_eq!(&buf[..4], &[30, 20, 10, 255]);
}

#[test]
fn icons_without_alpha_become_opaque() {
    let png = bgra_to_png(1, 1, &[10, 20, 30, 0]).unwrap();
    let mut reader = png::Decoder::new(std::io::Cursor::new(png))
        .read_info()
        .unwrap();
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    reader.next_frame(&mut buf).unwrap();
    assert_eq!(buf[3], 255);
}

#[test]
fn wrong_pixel_count_is_rejected() {
    assert!(bgra_to_png(2, 2, &[0; 4]).is_none());
}

#[test]
fn brightness_percent_round_trips() {
    assert_eq!(to_percent(0.0), 0);
    assert_eq!(to_percent(0.555), 56);
    assert_eq!(to_percent(1.0), 100);
    assert_eq!(to_percent(-0.2), 0);
    assert_eq!(to_percent(1.7), 100);
    assert!((from_percent(56) - 0.56).abs() < f64::EPSILON);
    assert!((from_percent(250) - 1.0).abs() < f64::EPSILON);
}
