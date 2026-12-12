use rc4_proto::Action;

pub const CTRL: u8 = 1;
pub const SHIFT: u8 = 2;
pub const ALT: u8 = 4;
pub const WIN: u8 = 8;

/// Windows virtual-key codes.
pub mod vk {
    pub const TAB: u16 = 0x09;
    pub const LEFT: u16 = 0x25;
    pub const RIGHT: u16 = 0x27;
    pub const D: u16 = 0x44;
    pub const F: u16 = 0x46;
    pub const N: u16 = 0x4E;
    pub const S: u16 = 0x53;
    pub const T: u16 = 0x54;
    pub const W: u16 = 0x57;
    pub const Y: u16 = 0x59;
    pub const Z: u16 = 0x5A;
    pub const F4: u16 = 0x73;
    pub const F11: u16 = 0x7A;
    pub const CONTROL: u16 = 0x11;
    pub const SHIFT: u16 = 0x10;
    pub const MENU: u16 = 0x12;
    pub const LWIN: u16 = 0x5B;
    pub const MEDIA_NEXT: u16 = 0xB0;
    pub const MEDIA_PREV: u16 = 0xB1;
    pub const MEDIA_PLAY_PAUSE: u16 = 0xB3;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chord {
    pub key: u16,
    pub mods: u8,
}

impl Chord {
    pub const fn new(key: u16, mods: u8) -> Self {
        Self { key, mods }
    }

    /// Modifier keys to press before `key`, in press order.
    pub fn modifier_keys(self) -> Vec<u16> {
        [
            (CTRL, vk::CONTROL),
            (SHIFT, vk::SHIFT),
            (ALT, vk::MENU),
            (WIN, vk::LWIN),
        ]
        .into_iter()
        .filter(|(bit, _)| self.mods & bit != 0)
        .map(|(_, key)| key)
        .collect()
    }
}

pub const DESKTOP_NEXT: Chord = Chord::new(vk::RIGHT, CTRL | WIN);
pub const DESKTOP_PREV: Chord = Chord::new(vk::LEFT, CTRL | WIN);
pub const TASK_VIEW: Chord = Chord::new(vk::TAB, WIN);
pub const SHOW_DESKTOP: Chord = Chord::new(vk::D, WIN);

pub fn chord_for(action: &Action) -> Option<Chord> {
    let chord = match action {
        Action::WindowFullscreen => Chord::new(vk::F11, 0),
        Action::WindowNew => Chord::new(vk::N, CTRL),
        Action::WindowClose => Chord::new(vk::F4, ALT),
        Action::EditUndo => Chord::new(vk::Z, CTRL),
        Action::EditRedo => Chord::new(vk::Y, CTRL),
        Action::EditFind => Chord::new(vk::F, CTRL),
        Action::EditSave => Chord::new(vk::S, CTRL),
        Action::BrowserTabNext => Chord::new(vk::TAB, CTRL),
        Action::BrowserTabPrev => Chord::new(vk::TAB, CTRL | SHIFT),
        Action::BrowserTabNew => Chord::new(vk::T, CTRL),
        Action::BrowserTabClose => Chord::new(vk::W, CTRL),
        Action::DesktopNext => DESKTOP_NEXT,
        Action::DesktopPrev => DESKTOP_PREV,
        Action::DesktopOverview => TASK_VIEW,
        Action::DesktopShowDesktop => SHOW_DESKTOP,
        _ => return None,
    };
    Some(chord)
}
