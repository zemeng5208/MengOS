//! 用量汇总：把 `usage.jsonl` 的原始记录按「Bot + 模型」聚合成一张表。

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::storage::UsageRecord;

/// 一行汇总。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsageRow {
    /// Bot ID
    pub bot_id: String,
    /// Bot 名字
    pub bot_name: String,
    /// 模型名
    pub model: String,
    /// 调用次数
    pub calls: u64,
    /// 失败次数
    pub failures: u64,
    /// 输入 token 合计
    pub prompt_tokens: u64,
    /// 输出 token 合计
    pub completion_tokens: u64,
    /// 平均耗时（毫秒）
    pub avg_latency_ms: u64,
}

/// 个人资料页使用的总体统计。保留缺失值与实际的零。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsageDetails {
    pub missing_usage_calls: u64,
    pub avg_latency_ms: Option<u64>,
    pub top_bot: Option<String>,
    pub top_model: Option<String>,
}

pub fn details(records: &[UsageRecord]) -> UsageDetails {
    let mut bots = BTreeMap::new();
    let mut models = BTreeMap::new();
    let mut latency = 0_u128;
    let mut missing = 0;
    for record in records {
        *bots.entry(record.bot_id.as_str()).or_default() += 1;
        *models.entry(record.model.as_str()).or_default() += 1;
        latency += u128::from(record.latency_ms);
        if record.outcome == "ok"
            && (record.prompt_tokens.is_none() || record.completion_tokens.is_none())
        {
            missing += 1;
        }
    }
    let top_bot = most_used(bots).and_then(|id| {
        records
            .iter()
            .rev()
            .find(|r| r.bot_id == id)
            .map(|r| r.bot_name.clone())
    });
    UsageDetails {
        missing_usage_calls: missing,
        avg_latency_ms: latency
            .checked_div(records.len() as u128)
            .map(|ms| ms as u64),
        top_bot,
        top_model: most_used(models).map(str::to_owned),
    }
}

fn most_used(counts: BTreeMap<&str, u64>) -> Option<&str> {
    counts
        .into_iter()
        .min_by_key(|(_, count)| std::cmp::Reverse(*count))
        .map(|(key, _)| key)
}

/// 把原始记录聚合成若干行（按 Bot ID、名字、模型排序）。
pub fn summarize(records: &[UsageRecord]) -> Vec<UsageRow> {
    let mut grouped: BTreeMap<(String, String, String), Tally> = BTreeMap::new();
    for record in records {
        let key = (
            record.bot_id.clone(),
            record.bot_name.clone(),
            record.model.clone(),
        );
        let tally = grouped.entry(key).or_default();
        tally.calls += 1;
        if record.outcome != "ok" {
            tally.failures += 1;
        }
        tally.prompt_tokens += u64::from(record.prompt_tokens.unwrap_or(0));
        tally.completion_tokens += u64::from(record.completion_tokens.unwrap_or(0));
        tally.latency_ms += record.latency_ms;
    }

    grouped
        .into_iter()
        .map(|((bot_id, bot_name, model), tally)| UsageRow {
            bot_id,
            bot_name,
            model,
            calls: tally.calls,
            failures: tally.failures,
            prompt_tokens: tally.prompt_tokens,
            completion_tokens: tally.completion_tokens,
            avg_latency_ms: tally.latency_ms.checked_div(tally.calls).unwrap_or(0),
        })
        .collect()
}

#[derive(Default)]
struct Tally {
    calls: u64,
    failures: u64,
    prompt_tokens: u64,
    completion_tokens: u64,
    latency_ms: u64,
}

/// 把汇总渲染成给人看的文本表格。
pub fn format_summary(rows: &[UsageRow]) -> String {
    if rows.is_empty() {
        return "还没有调用记录。".to_string();
    }
    let mut lines = Vec::with_capacity(rows.len() + 1);
    lines.push(format!(
        "{:<12} {:<20} {:>6} {:>6} {:>12} {:>12} {:>10}",
        "Bot", "模型", "调用", "失败", "输入 tokens", "输出 tokens", "平均耗时"
    ));
    for row in rows {
        lines.push(format!(
            "{:<12} {:<20} {:>6} {:>6} {:>12} {:>12} {:>8} ms",
            row.bot_name,
            row.model,
            row.calls,
            row.failures,
            row.prompt_tokens,
            row.completion_tokens,
            row.avg_latency_ms
        ));
    }
    let total_calls: u64 = rows.iter().map(|row| row.calls).sum();
    let total_failures: u64 = rows.iter().map(|row| row.failures).sum();
    let total_prompt: u64 = rows.iter().map(|row| row.prompt_tokens).sum();
    let total_completion: u64 = rows.iter().map(|row| row.completion_tokens).sum();
    lines.push(format!(
        "合计：{total_calls} 次调用（失败 {total_failures} 次），输入 {total_prompt} tokens，输出 {total_completion} tokens"
    ));
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(
        bot_id: &str,
        model: &str,
        prompt: Option<u32>,
        completion: Option<u32>,
        latency: u64,
        outcome: &str,
    ) -> UsageRecord {
        UsageRecord {
            at: 1_795_869_245,
            bot_id: bot_id.to_string(),
            bot_name: if bot_id == "b1" {
                "助手"
            } else {
                "翻译官"
            }
            .to_string(),
            conversation_id: format!("private-{bot_id}"),
            provider: "deepseek".to_string(),
            model: model.to_string(),
            prompt_tokens: prompt,
            completion_tokens: completion,
            latency_ms: latency,
            outcome: outcome.to_string(),
        }
    }

    #[test]
    fn overall_latency_and_favorites_use_individual_calls() {
        let mut records = vec![
            record("b1", "a", Some(0), Some(0), 1, "ok"),
            record("b1", "a", None, Some(2), 2, "ok"),
            record("b2", "b", Some(7), Some(3), 10, "ok"),
            record("b2", "b", None, None, 10, "timeout"),
            record("b1", "b", None, None, 2, "ok"),
        ];
        records[4].bot_name = "改名后的助手".into();
        assert_eq!(
            details(&records),
            UsageDetails {
                missing_usage_calls: 2,
                avg_latency_ms: Some(5),
                top_bot: Some("改名后的助手".into()),
                top_model: Some("b".into())
            }
        );
    }

    #[test]
    fn empty_history_has_no_average_or_favorite() {
        assert_eq!(
            details(&[]),
            UsageDetails {
                missing_usage_calls: 0,
                avg_latency_ms: None,
                top_bot: None,
                top_model: None
            }
        );
    }

    #[test]
    fn summarize_groups_by_bot_and_model() {
        let records = vec![
            record("b1", "deepseek-chat", Some(10), Some(4), 1000, "ok"),
            record("b1", "deepseek-chat", Some(20), Some(6), 2000, "ok"),
            record("b1", "deepseek-chat", None, None, 500, "timeout"),
            record("b2", "qwen-plus", Some(5), Some(2), 800, "ok"),
        ];
        let rows = summarize(&records);
        assert_eq!(rows.len(), 2);

        let first = &rows[0];
        assert_eq!(first.bot_id, "b1");
        assert_eq!(first.calls, 3);
        assert_eq!(first.failures, 1);
        assert_eq!(first.prompt_tokens, 30);
        assert_eq!(first.completion_tokens, 10);
        assert_eq!(first.avg_latency_ms, 1166, "(1000+2000+500)/3");

        let second = &rows[1];
        assert_eq!(second.bot_id, "b2");
        assert_eq!(second.calls, 1);
        assert_eq!(second.failures, 0);
    }

    #[test]
    fn missing_tokens_count_as_zero_but_are_not_invented() {
        let rows = summarize(&[record("b1", "m", None, None, 100, "ok")]);
        assert_eq!(rows[0].prompt_tokens, 0);
        assert_eq!(rows[0].completion_tokens, 0);
    }

    #[test]
    fn empty_summary_says_so_and_table_has_a_total_line() {
        assert_eq!(format_summary(&[]), "还没有调用记录。");
        let text = format_summary(&summarize(&[record(
            "b1",
            "deepseek-chat",
            Some(7),
            Some(3),
            1200,
            "ok",
        )]));
        assert!(text.contains("助手"));
        assert!(text.contains("deepseek-chat"));
        assert!(text.contains("合计：1 次调用"));
        assert!(text.contains("输入 7 tokens"));
    }
}
