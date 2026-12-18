use crate::i18n::Locale;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhoneView {
    pub name: String,
    pub connected: bool,
    pub last_seen: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayView {
    pub paused: bool,
    pub phones: Vec<PhoneView>,
    /// The newer version, if there is one.
    pub update: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuEntry {
    Status(String),
    Update(String),
    Accept { checked: bool },
    Header(String),
    Phone(String),
    PairPhone,
    Settings,
    Quit,
    Separator,
}

pub fn status_line(view: &TrayView, t: &Locale) -> String {
    if view.paused {
        return t.t("menuPaused");
    }
    let names: Vec<&str> = view
        .phones
        .iter()
        .filter(|p| p.connected)
        .map(|p| p.name.as_str())
        .collect();
    if names.is_empty() {
        t.t("menuWaiting")
    } else {
        t.with("menuConnected", "name", &names.join(", "))
    }
}

pub fn menu_model(view: &TrayView, t: &Locale) -> Vec<MenuEntry> {
    let mut items = vec![MenuEntry::Status(status_line(view, t))];
    if let Some(version) = &view.update {
        items.push(MenuEntry::Update(t.with("menuUpdate", "version", version)));
    }
    items.extend([
        MenuEntry::Separator,
        MenuEntry::Accept {
            checked: !view.paused,
        },
        MenuEntry::Separator,
    ]);
    if !view.phones.is_empty() {
        items.push(MenuEntry::Header(t.t("menuPhones")));
        for p in &view.phones {
            let when = if p.connected {
                t.t("now")
            } else {
                p.last_seen.clone()
            };
            items.push(MenuEntry::Phone(format!("{} — {when}", p.name)));
        }
        items.push(MenuEntry::Separator);
    }
    items.extend([
        MenuEntry::PairPhone,
        MenuEntry::Settings,
        MenuEntry::Separator,
        MenuEntry::Quit,
    ]);
    items
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::for_tag;

    fn phone(name: &str, connected: bool) -> PhoneView {
        PhoneView {
            name: name.into(),
            connected,
            last_seen: "yesterday at 21:14".into(),
        }
    }

    #[test]
    fn menu_lists_items_in_design_order() {
        let view = TrayView {
            paused: false,
            phones: vec![phone("iPhone", true), phone("Pixel 8", false)],
            update: None,
        };
        assert_eq!(
            menu_model(&view, for_tag("en")),
            vec![
                MenuEntry::Status("Connected: iPhone".into()),
                MenuEntry::Separator,
                MenuEntry::Accept { checked: true },
                MenuEntry::Separator,
                MenuEntry::Header("Phones".into()),
                MenuEntry::Phone("iPhone — now".into()),
                MenuEntry::Phone("Pixel 8 — yesterday at 21:14".into()),
                MenuEntry::Separator,
                MenuEntry::PairPhone,
                MenuEntry::Settings,
                MenuEntry::Separator,
                MenuEntry::Quit,
            ]
        );
    }

    #[test]
    fn status_reads_connected_name_or_waiting_or_paused() {
        let t = for_tag("uk");
        let mut view = TrayView {
            paused: false,
            phones: vec![phone("Pixel 8", false)],
            update: None,
        };
        assert_eq!(status_line(&view, t), "Чекаю на телефон");
        view.phones[0].connected = true;
        assert_eq!(status_line(&view, t), "Підключено: Pixel 8");
        view.paused = true;
        assert_eq!(status_line(&view, t), "На паузі");
    }

    #[test]
    fn no_phones_section_without_phones() {
        let view = TrayView {
            paused: true,
            phones: vec![],
            update: None,
        };
        let items = menu_model(&view, for_tag("en"));
        assert!(!items.iter().any(|i| matches!(i, MenuEntry::Header(_))));
        assert_eq!(items[2], MenuEntry::Accept { checked: false });
    }

    #[test]
    fn a_newer_version_sits_right_under_the_status() {
        let view = TrayView {
            paused: false,
            phones: vec![],
            update: Some("0.2.0".into()),
        };
        let items = menu_model(&view, for_tag("uk"));
        assert_eq!(items[1], MenuEntry::Update("Завантажити 0.2.0…".into()));
    }
}
