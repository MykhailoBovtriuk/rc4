use jiff::{SignedDuration, Timestamp, ZonedDateTime};

use crate::i18n::Locale;

pub fn last_seen(ms: u64, now: &ZonedDateTime, t: &Locale) -> String {
    let Ok(then) = Timestamp::from_millisecond(ms.cast_signed())
        .map(|at| at.to_zoned_datetime(now.time_zone().clone()))
    else {
        return String::new();
    };
    if now.duration_since(&then) < SignedDuration::from_mins(2) {
        return t.t("now");
    }
    let time = then.strftime("%H:%M").to_string();
    let day = then.date();
    if day == now.date() {
        t.with("todayAt", "time", &time)
    } else if now.date().yesterday().is_ok_and(|d| d == day) {
        t.with("yesterdayAt", "time", &time)
    } else {
        then.strftime("%d.%m").to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::for_tag;
    use jiff::civil::date;
    use jiff::tz::TimeZone;

    fn at(d: i8, h: i8, m: i8) -> ZonedDateTime {
        date(2026, 12, d)
            .at(h, m, 0, 0)
            .to_zoned_datetime(TimeZone::system())
            .unwrap()
    }

    fn ms(t: &ZonedDateTime) -> u64 {
        t.timestamp().as_millisecond().cast_unsigned()
    }

    #[test]
    fn now_today_yesterday_and_older() {
        let now = at(11, 22, 0);
        let en = for_tag("en");
        assert_eq!(last_seen(ms(&at(11, 21, 59)), &now, en), "now");
        assert_eq!(last_seen(ms(&at(11, 21, 14)), &now, en), "today at 21:14");
        assert_eq!(
            last_seen(ms(&at(10, 21, 14)), &now, for_tag("uk")),
            "учора о 21:14"
        );
        assert_eq!(last_seen(ms(&at(8, 9, 5)), &now, en), "08.12");
    }
}
