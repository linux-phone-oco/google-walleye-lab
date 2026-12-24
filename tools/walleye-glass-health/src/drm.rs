//! The DSI output in the DRM state a phone prints (debugfs `dri/N/state`): its CRTC, encoders, connector, whether it
//! is lit and the refresh rate of its mode. The text is one a phone printed: procedures/steps/fixtures/
//! drm-state-display-defconfig-run-20261130-195140.txt.

/// Where the DSI output's debugfs files are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pipe {
    /// `/sys/kernel/debug/dri/N`
    pub dri: String,
    /// `crtc-M`, the CRTC's name and its debugfs folder (drm_crtc.c:288, drm_debugfs.c:840)
    pub crtc: String,
    /// the connector's name, `DSI-1`, and its debugfs folder
    pub connector: String,
    /// every K of `encoder-K` the CRTC's `encoder_mask` has set
    pub encoders: Vec<u32>,
}

/// The lines of a block: those indented under its head, up to the next unindented one.
fn block<'a: 'l, 'l>(lines: &'l [&'a str]) -> impl Iterator<Item = &'a str> + 'l {
    lines
        .iter()
        .copied()
        .take_while(|l| l.starts_with([' ', '\t']))
        .map(str::trim_start)
}

/// The value of the first line `KEY=VALUE` of a state block.
fn block_value<'a>(lines: &[&'a str], key: &str) -> Option<&'a str> {
    block(lines)
        .find_map(|l| l.strip_prefix(key)?.strip_prefix('='))
        .map(str::trim)
}

/// The lines after the first line that `heads` accepts.
fn block_after<'a>(lines: &[&'a str], heads: impl Fn(&str) -> bool) -> Option<Vec<&'a str>> {
    let at = lines.iter().position(|l| heads(l))?;
    Some(lines[at + 1..].to_vec())
}

/// The CRTC block of `crtc` in one state text.
fn crtc_block<'a>(lines: &[&'a str], crtc: &str) -> Option<Vec<&'a str>> {
    block_after(lines, |l| {
        l.starts_with("crtc[") && l.ends_with(&format!("]: {crtc}"))
    })
}

/// The CRTC block of the pipe in states led by `== DRI/state`.
fn block_of<'a>(states: &'a str, pipe: &Pipe) -> Option<Vec<&'a str>> {
    let section = states
        .split("== ")
        .find(|s| s.lines().next().map(str::trim) == Some(&format!("{}/state", pipe.dri)))?;
    crtc_block(&section.lines().collect::<Vec<_>>(), &pipe.crtc)
}

/// The DSI output from the states, each led by a line `== DRI/state`: the first device whose `connector[N]: DSI-...`
/// names a CRTC, and that CRTC's encoders.
pub fn pipe_of(states: &str) -> Result<Pipe, String> {
    for section in states.split("== ").filter(|s| !s.trim().is_empty()) {
        let lines: Vec<&str> = section.lines().collect();
        let Some(dri) = lines.first().and_then(|p| p.trim().strip_suffix("/state")) else {
            continue;
        };
        let Some((at, connector)) = lines.iter().enumerate().find_map(|(at, l)| {
            let name = l.strip_prefix("connector[")?.split_once("]: ")?.1.trim();
            name.starts_with("DSI-").then_some((at, name))
        }) else {
            continue;
        };
        let Some(crtc) = block_value(&lines[at + 1..], "crtc").filter(|c| *c != "(null)") else {
            continue;
        };
        let mask = crtc_block(&lines, crtc)
            .and_then(|b| block_value(&b, "encoder_mask").map(str::to_string))
            .ok_or_else(|| format!("{dri}/state: no encoder_mask in the block of {crtc}"))?;
        let bits = u32::from_str_radix(&mask, 16)
            .map_err(|_| format!("{dri}/state: encoder_mask={mask} is not hex"))?;
        return Ok(Pipe {
            dri: dri.into(),
            crtc: crtc.into(),
            connector: connector.into(),
            encoders: (0..32).filter(|k| bits >> k & 1 == 1).collect(),
        });
    }
    Err("no DRM state lists a DSI connector with a CRTC (debugfs dri/*/state)".into())
}

/// Whether the pipe's CRTC is active; `None` when the text does not say.
pub fn crtc_active(states: &str, pipe: &Pipe) -> Option<bool> {
    match block_value(&block_of(states, pipe)?, "active")? {
        "1" => Some(true),
        "0" => Some(false),
        _ => None,
    }
}

/// The refresh rate of the CRTC's mode: the first number after the mode's name in `mode: "1080x1920": 60 138944 ...`.
pub fn refresh(states: &str, pipe: &Pipe) -> Option<u32> {
    let lines = block_of(states, pipe)?;
    let found = block(&lines).find_map(|l| {
        l.strip_prefix("mode: \"")?
            .split_once("\": ")?
            .1
            .split_whitespace()
            .next()?
            .parse()
            .ok()
    });
    found.filter(|hz| *hz > 0)
}
