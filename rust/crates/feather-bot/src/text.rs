//! 时间格式化与界面上反复用到的那几句中文。
//!
//! 任务书不允许引入 `chrono`，所以时间全部用 `std::time::SystemTime` 自己算：
//! 存的是 **Unix 秒**，显示时再换算成年月日时分秒。

use std::sync::OnceLock;

/// 现在的 Unix 秒。
pub fn now_epoch() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0)
}

/// 存进 JSON 的时间格式：`2026-11-28T12:34:05Z`（UTC）。
pub fn format_utc_iso(epoch: u64) -> String {
    let (year, month, day, hour, minute, second) = split(epoch);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

/// 界面上显示的时间格式：`11-28 20:34`（本地时间）。
pub fn format_local(epoch: u64, offset_minutes: i32) -> String {
    let shifted = (epoch as i64 + i64::from(offset_minutes) * 60).max(0) as u64;
    let (_, month, day, hour, minute, _) = split(shifted);
    format!("{month:02}-{day:02} {hour:02}:{minute:02}")
}

/// 本地时区相对 UTC 的分钟数（东八区是 480）。
///
/// 没有 `chrono` 可用，就用一次 `date +%z` 拿系统时区偏移，结果缓存起来；
/// 取不到时按 UTC（0）处理，绝不猜。
pub fn local_offset_minutes() -> i32 {
    static OFFSET: OnceLock<i32> = OnceLock::new();
    *OFFSET.get_or_init(|| {
        let output = std::process::Command::new("date").arg("+%z").output();
        match output {
            Ok(output) if output.status.success() => {
                let text = String::from_utf8_lossy(&output.stdout);
                parse_offset(&text).unwrap_or(0)
            }
            _ => 0,
        }
    })
}

/// 把 `+0800` / `-0530` 这样的时区偏移解析成分钟数。
pub fn parse_offset(text: &str) -> Option<i32> {
    let text = text.trim();
    let (sign, rest) = match text.as_bytes().first()? {
        b'+' => (1, &text[1..]),
        b'-' => (-1, &text[1..]),
        _ => (1, text),
    };
    if rest.len() != 4 || !rest.chars().all(|character| character.is_ascii_digit()) {
        return None;
    }
    let hours: i32 = rest[..2].parse().ok()?;
    let minutes: i32 = rest[2..].parse().ok()?;
    if hours > 23 || minutes > 59 {
        return None;
    }
    Some(sign * (hours * 60 + minutes))
}

/// token 数的显示文字：供应商没返回就说没返回，**不估算**。
pub fn format_tokens(prompt_tokens: Option<u32>, completion_tokens: Option<u32>) -> String {
    match (prompt_tokens, completion_tokens) {
        (Some(prompt), Some(completion)) => format!("tokens: 输入 {prompt} / 输出 {completion}"),
        _ => "tokens: 供应商未返回".to_string(),
    }
}

/// 连不上 botd 时的提示（任务书指定原文）。
pub const DAEMON_NOT_RUNNING: &str =
    "feather-botd 未运行，请执行：systemctl --user start feather-botd";

/// 网关未启用时的提示。
pub const GATEWAY_DISABLED: &str = "模型网关未启用";

/// 没有历史记录时的提示。
pub const NO_HISTORY: &str = "暂无对话记录";

fn split(epoch: u64) -> (i64, u32, u32, u64, u64, u64) {
    let days = (epoch / 86_400) as i64;
    let rest = epoch % 86_400;
    let (year, month, day) = civil_from_days(days);
    (year, month, day, rest / 3600, (rest % 3600) / 60, rest % 60)
}

/// 把「从 1970-01-01 起的天数」换算成公历年月日（Howard Hinnant 的算法）。
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let day_of_era = (z - era * 146_097) as u64;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era as i64 + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = (day_of_year - (153 * month_prime + 2) / 5 + 1) as u32;
    let month_number = if month_prime < 10 {
        month_prime + 3
    } else {
        month_prime - 9
    };
    let month = month_number as u32;
    (if month <= 2 { year + 1 } else { year }, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utc_iso_matches_known_timestamps() {
        assert_eq!(format_utc_iso(0), "1970-01-01T00:00:00Z");
        // 2026-11-28T12:34:05Z
        assert_eq!(format_utc_iso(1_795_869_245), "2026-11-28T12:34:05Z");
        // 闰日：2024-02-29T00:00:00Z
        assert_eq!(format_utc_iso(1_709_164_800), "2024-02-29T00:00:00Z");
    }

    #[test]
    fn local_format_applies_offset() {
        assert_eq!(format_local(0, 480), "01-01 08:00");
        assert_eq!(format_local(0, 0), "01-01 00:00");
        assert_eq!(format_local(1_795_869_245, 480), "11-28 20:34");
    }

    #[test]
    fn offset_parsing_handles_signs_and_bad_input() {
        assert_eq!(parse_offset("+0800"), Some(480));
        assert_eq!(parse_offset("-0530"), Some(-330));
        assert_eq!(parse_offset("+0000"), Some(0));
        assert_eq!(parse_offset("+0800\n"), Some(480));
        assert_eq!(parse_offset("0800"), Some(480));
        assert_eq!(parse_offset("+08"), None);
        assert_eq!(parse_offset("+0a00"), None);
        assert_eq!(parse_offset(""), None);
    }

    #[test]
    fn tokens_text_never_invents_numbers() {
        assert_eq!(format_tokens(Some(7), Some(3)), "tokens: 输入 7 / 输出 3");
        assert_eq!(format_tokens(None, None), "tokens: 供应商未返回");
        assert_eq!(format_tokens(Some(7), None), "tokens: 供应商未返回");
    }
}
