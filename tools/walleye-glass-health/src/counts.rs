//! An encoder's status line (debugfs `encoder-K/status`) as counts. The format is the kernel's own print
//! (dpu_encoder.c:2504-2511), and a phone printed it in runs 52 and 53.

/// The whole number a text starts with (after spaces).
fn whole(text: &str) -> Option<i64> {
    let t = text.trim_start();
    let end = t
        .char_indices()
        .find(|&(i, c)| !(c.is_ascii_digit() || (i == 0 && c == '-')))
        .map_or(t.len(), |(i, _)| i);
    t[..end].parse().ok()
}

fn after<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.split_once(key).map(|(_, rest)| rest)
}

/// The encoders' counts at one moment of the phone's uptime.
#[derive(Debug, Clone, PartialEq)]
pub struct Counts {
    /// seconds, the first number of /proc/uptime
    pub uptime: f64,
    /// the vsync count: in command mode it rises in the tearing-effect read-pointer interrupt (dpu_encoder_phys_cmd.c:114-122)
    pub vsync: i64,
    pub underrun: i64,
    /// `frame_done_cnt` is the count of frame-done timeouts (dpu_encoder.c:2509)
    pub frame_done_timeouts: i64,
    pub mode: String,
}

/// The counts from a text whose first line is /proc/uptime's and whose others are status lines: one status line per
/// physical encoder, their vsync and underrun counts added (only the master counts vsync), the timeout count the largest
/// (it is the encoder's own, printed on every line). `None` when no line is one.
pub fn read_counts(printed: &str) -> Option<Counts> {
    let mut lines = printed.lines();
    let uptime: f64 = lines.next()?.split_whitespace().next()?.parse().ok()?;
    let rows: Vec<(i64, i64, i64, &str)> = lines
        .filter_map(|l| {
            Some((
                whole(after(l, "vsync:")?)?,
                whole(after(l, "underrun:")?)?,
                whole(after(l, "frame_done_cnt:")?)?,
                after(l, "mode:")?.trim(),
            ))
        })
        .collect();
    let first = rows.first()?;
    Some(Counts {
        uptime,
        vsync: rows.iter().map(|r| r.0).sum(),
        underrun: rows.iter().map(|r| r.1).sum(),
        frame_done_timeouts: rows.iter().map(|r| r.2).max()?,
        mode: first.3.into(),
    })
}
