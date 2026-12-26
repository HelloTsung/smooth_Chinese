//! English is the source language; the key is the English text itself.
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

static POLISH: AtomicBool = AtomicBool::new(false);

pub fn set_polish(on: bool) {
    POLISH.store(on, Ordering::Relaxed);
}
pub fn polish() -> bool {
    POLISH.load(Ordering::Relaxed)
}

fn table() -> &'static HashMap<&'static str, &'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    T.get_or_init(|| include_str!("zh.txt").lines().filter_map(|l| l.split_once(" = ")).collect())
}

pub fn tr(en: &'static str) -> &'static str {
    table().get(en).copied().unwrap_or(en)
}
pub fn known(en: &str) -> bool {
    table().contains_key(en)
}

/// `n` of something, with Chinese measure words looked up by the English singular form.
pub fn plural(n: u64, one: &str, many: &str, _pl: [&str; 3]) -> String {
    let word = table().get(one).copied().unwrap_or(if n == 1 { one } else { many });
    format!("{n} {word}")
}

const MONTHS: [&str; 12] = ["1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月"];
const DAYS: [&str; 7] = ["星期一", "星期二", "星期三", "星期四", "星期五", "星期六", "星期日"];
const SHORT_DAYS: [&str; 7] = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"];

pub fn weekday(w: usize) -> &'static str {
    DAYS[w % 7]
}
pub fn weekday_short(w: usize) -> &'static str {
    SHORT_DAYS[w % 7]
}
pub fn month(m: u8) -> &'static str {
    let i = (m.max(1) as usize - 1) % 12;
    MONTHS[i]
}
/// Names of days are written small, but not at the beginning of a line.
pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
/// `12月24日 星期四`.
pub fn long_date(d: crate::date::Date) -> String {
    let i = (d.m.max(1) as usize - 1) % 12;
    format!("{}{}日 {}", MONTHS[i], d.d, weekday(d.weekday()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plurals_and_dates() {
        let p = ["plik", "pliki", "plików"];
        let f = |n| plural(n, "file", "files", p);
        assert_eq!((f(1), f(2)), ("1 个文件".into(), "2 个文件".into()));
        assert_eq!((0..7).map(weekday).collect::<String>(), "星期一星期二星期三星期四星期五星期六星期日");
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "12月24日 星期四");
        assert_eq!(tr("Shut down"), "关机");
    }
}
