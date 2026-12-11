use chrono::{DateTime, Local, TimeDelta};

use crate::i18n::Locale;

pub fn last_seen(ms: u64, now: DateTime<Local>, t: &Locale) -> String {
    let Some(then) =
        DateTime::from_timestamp_millis(ms.cast_signed()).map(|d| d.with_timezone(&Local))
    else {
        return String::new();
    };
    if now - then < TimeDelta::minutes(2) {
        return t.t("now");
    }
    let time = then.format("%H:%M").to_string();
    let day = then.date_naive();
    if day == now.date_naive() {
        t.with("todayAt", "time", &time)
    } else if Some(day) == now.date_naive().pred_opt() {
        t.with("yesterdayAt", "time", &time)
    } else {
        then.format("%d.%m").to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::for_tag;
    use chrono::TimeZone;

    fn at(d: u32, h: u32, m: u32) -> DateTime<Local> {
        Local.with_ymd_and_hms(2026, 12, d, h, m, 0).unwrap()
    }

    fn ms(t: DateTime<Local>) -> u64 {
        t.timestamp_millis().cast_unsigned()
    }

    #[test]
    fn now_today_yesterday_and_older() {
        let now = at(11, 22, 0);
        let en = for_tag("en");
        assert_eq!(last_seen(ms(at(11, 21, 59)), now, en), "now");
        assert_eq!(last_seen(ms(at(11, 21, 14)), now, en), "today at 21:14");
        assert_eq!(
            last_seen(ms(at(10, 21, 14)), now, for_tag("uk")),
            "учора о 21:14"
        );
        assert_eq!(last_seen(ms(at(8, 9, 5)), now, en), "08.12");
    }
}
