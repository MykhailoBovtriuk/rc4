use rc4_proto::Action;

pub const SHIFT: u64 = 0x0002_0000;
pub const CTRL: u64 = 0x0004_0000;
pub const OPTION: u64 = 0x0008_0000;
pub const CMD: u64 = 0x0010_0000;
pub const FN: u64 = 0x0080_0000;
pub const MODIFIER_MASK: u64 = SHIFT | CTRL | OPTION | CMD | FN;

pub mod key {
    pub const S: u16 = 1;
    pub const F: u16 = 3;
    pub const Z: u16 = 6;
    pub const W: u16 = 13;
    pub const T: u16 = 17;
    pub const Q: u16 = 12;
    pub const N: u16 = 45;
    pub const M: u16 = 46;
    pub const TAB: u16 = 48;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chord {
    pub key: u16,
    pub flags: u64,
}

impl Chord {
    pub const fn new(key: u16, flags: u64) -> Self {
        Self { key, flags }
    }
}

pub const LOCK_SCREEN: Chord = Chord::new(key::Q, CTRL | CMD);

pub fn chord_for(action: &Action) -> Option<Chord> {
    let chord = match action {
        Action::WindowFullscreen => Chord::new(key::F, CTRL | CMD),
        Action::WindowMinimize => Chord::new(key::M, CMD),
        Action::WindowNew => Chord::new(key::N, CMD),
        Action::WindowClose | Action::BrowserTabClose => Chord::new(key::W, CMD),
        Action::EditUndo => Chord::new(key::Z, CMD),
        Action::EditRedo => Chord::new(key::Z, SHIFT | CMD),
        Action::EditFind => Chord::new(key::F, CMD),
        Action::EditSave => Chord::new(key::S, CMD),
        Action::BrowserTabNext => Chord::new(key::TAB, CTRL),
        Action::BrowserTabPrev => Chord::new(key::TAB, CTRL | SHIFT),
        Action::BrowserTabNew => Chord::new(key::T, CMD),
        _ => return None,
    };
    Some(chord)
}
