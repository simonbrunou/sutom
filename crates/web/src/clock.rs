use js_sys::Date;
use sutom_game::day_index;

const DAYS: [&str; 7] = [
    "dimanche", "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi",
];
const MONTHS: [&str; 12] = [
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre",
];

pub struct Clock {
    pub day: i32,
    pub label: String,
    pub share_date: String,
    pub countdown: String,
}

impl Clock {
    pub fn now() -> Self {
        let now = Date::new_0();
        let year = now.get_full_year();
        let month = now.get_month() as i32;
        let date = now.get_date() as i32;
        let midnight = Date::new_with_year_month_day(year, month, date);
        let epoch = Date::new_with_year_month_day(2024, 0, 1);
        let tomorrow = Date::new_with_year_month_day(year, month, date + 1);
        let seconds = ((tomorrow.get_time() - now.get_time()) / 1000.0) as u32;
        let weekday = DAYS[now.get_day() as usize];
        let month = MONTHS[month as usize];
        Self {
            day: day_index(midnight.get_time() as i64, epoch.get_time() as i64),
            label: format!("{weekday} {date} {month}"),
            share_date: format!("{date} {month} {year}"),
            countdown: format!(
                "{:02}:{:02}:{:02}",
                seconds / 3600,
                seconds / 60 % 60,
                seconds % 60
            ),
        }
    }
}
