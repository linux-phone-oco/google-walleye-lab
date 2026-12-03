// SPDX-License-Identifier: MIT OR Apache-2.0
//! The guided touch test's words drawn on the framebuffer (item walleye-touch-guided-words-drawn-large).
//!
//! The author, 2026-12-01, after the rehearsal: the marks work, "the font was still super small". The glass is 1080x1920 at about
//! 440 ppi, so a 16x32 console glyph is 32/440 in = 1.8 mm tall. The asks are therefore drawn here, not typed on the console: a
//! built-in 5x7 bitmap font scaled 20 times, each capital 140 px = 8.1 mm tall, beside the mark that shows where to touch.
//!
//! Everything is a pure function of the screen and the framebuffer's geometry, and is measured on the host: the picture is rendered,
//! its ink is read back (glyph height, words inside the glass, no ink on the mark) in the tests. The picture is white on black, so
//! the pixel layout (which channel is which) need not be known: every bit of a pixel is 1 for ink. The phone's framebuffer says its
//! bits per pixel, its line length and its virtual size in `/sys/class/graphics/fb0` (drivers/video/fbdev/core/fbsysfs.c:
//! `show_bpp` "%d\n", `show_stride` "%d\n", `show_virtual_size` "%d,%d\n"); the frame is sent compressed as text lines, because the
//! phone's shell is a line shell, and written to `/dev/fb0` there.

use std::io::Write;

/// One font pixel is this many glass pixels: 7 rows of it are 140 px, 8.1 mm at 440 ppi (the proof asks for at least 8 mm).
pub const SCALE: usize = 20;
const GLYPH_ROWS: usize = 7;
const GLYPH_COLS: usize = 5;
/// A glyph's advance: its columns and one blank column.
const ADVANCE: usize = (GLYPH_COLS + 1) * SCALE;
/// The height of a glyph on the glass.
pub const GLYPH_HEIGHT: usize = GLYPH_ROWS * SCALE;
/// From the top of one line to the top of the next.
const LINE_PITCH: usize = GLYPH_HEIGHT + 3 * SCALE;
/// An empty line of the text (a blank line between two paragraphs).
const BLANK_PITCH: usize = LINE_PITCH / 2;
/// The corner mark's side: inside the corner a tap is judged in (a quarter of each side of the glass: 270x480).
const MARK_SIDE: usize = 240;

/// The 5x7 capitals and digits, each as seven rows of five columns (`#` is ink): the plain dot-matrix shapes.
const FONT: [(char, [&str; GLYPH_ROWS]); 37] = [
    (
        ' ',
        [
            ".....", ".....", ".....", ".....", ".....", ".....", ".....",
        ],
    ),
    (
        '0',
        [
            ".###.", "#...#", "#..##", "#.#.#", "##..#", "#...#", ".###.",
        ],
    ),
    (
        '1',
        [
            "..#..", ".##..", "..#..", "..#..", "..#..", "..#..", ".###.",
        ],
    ),
    (
        '2',
        [
            ".###.", "#...#", "....#", "...#.", "..#..", ".#...", "#####",
        ],
    ),
    (
        '3',
        [
            "#####", "...#.", "..#..", "...#.", "....#", "#...#", ".###.",
        ],
    ),
    (
        '4',
        [
            "...#.", "..##.", ".#.#.", "#..#.", "#####", "...#.", "...#.",
        ],
    ),
    (
        '5',
        [
            "#####", "#....", "####.", "....#", "....#", "#...#", ".###.",
        ],
    ),
    (
        '6',
        [
            "..##.", ".#...", "#....", "####.", "#...#", "#...#", ".###.",
        ],
    ),
    (
        '7',
        [
            "#####", "....#", "...#.", "..#..", ".#...", ".#...", ".#...",
        ],
    ),
    (
        '8',
        [
            ".###.", "#...#", "#...#", ".###.", "#...#", "#...#", ".###.",
        ],
    ),
    (
        '9',
        [
            ".###.", "#...#", "#...#", ".####", "....#", "...#.", ".##..",
        ],
    ),
    (
        'A',
        [
            ".###.", "#...#", "#...#", "#####", "#...#", "#...#", "#...#",
        ],
    ),
    (
        'B',
        [
            "####.", "#...#", "#...#", "####.", "#...#", "#...#", "####.",
        ],
    ),
    (
        'C',
        [
            ".###.", "#...#", "#....", "#....", "#....", "#...#", ".###.",
        ],
    ),
    (
        'D',
        [
            "####.", "#...#", "#...#", "#...#", "#...#", "#...#", "####.",
        ],
    ),
    (
        'E',
        [
            "#####", "#....", "#....", "####.", "#....", "#....", "#####",
        ],
    ),
    (
        'F',
        [
            "#####", "#....", "#....", "####.", "#....", "#....", "#....",
        ],
    ),
    (
        'G',
        [
            ".###.", "#...#", "#....", "#.###", "#...#", "#...#", ".####",
        ],
    ),
    (
        'H',
        [
            "#...#", "#...#", "#...#", "#####", "#...#", "#...#", "#...#",
        ],
    ),
    (
        'I',
        [
            ".###.", "..#..", "..#..", "..#..", "..#..", "..#..", ".###.",
        ],
    ),
    (
        'J',
        [
            "..###", "...#.", "...#.", "...#.", "...#.", "#..#.", ".##..",
        ],
    ),
    (
        'K',
        [
            "#...#", "#..#.", "#.#..", "##...", "#.#..", "#..#.", "#...#",
        ],
    ),
    (
        'L',
        [
            "#....", "#....", "#....", "#....", "#....", "#....", "#####",
        ],
    ),
    (
        'M',
        [
            "#...#", "##.##", "#.#.#", "#.#.#", "#...#", "#...#", "#...#",
        ],
    ),
    (
        'N',
        [
            "#...#", "#...#", "##..#", "#.#.#", "#..##", "#...#", "#...#",
        ],
    ),
    (
        'O',
        [
            ".###.", "#...#", "#...#", "#...#", "#...#", "#...#", ".###.",
        ],
    ),
    (
        'P',
        [
            "####.", "#...#", "#...#", "####.", "#....", "#....", "#....",
        ],
    ),
    (
        'Q',
        [
            ".###.", "#...#", "#...#", "#...#", "#.#.#", "#..#.", ".##.#",
        ],
    ),
    (
        'R',
        [
            "####.", "#...#", "#...#", "####.", "#.#..", "#..#.", "#...#",
        ],
    ),
    (
        'S',
        [
            ".####", "#....", "#....", ".###.", "....#", "....#", "####.",
        ],
    ),
    (
        'T',
        [
            "#####", "..#..", "..#..", "..#..", "..#..", "..#..", "..#..",
        ],
    ),
    (
        'U',
        [
            "#...#", "#...#", "#...#", "#...#", "#...#", "#...#", ".###.",
        ],
    ),
    (
        'V',
        [
            "#...#", "#...#", "#...#", "#...#", "#...#", ".#.#.", "..#..",
        ],
    ),
    (
        'W',
        [
            "#...#", "#...#", "#...#", "#.#.#", "#.#.#", "##.##", "#...#",
        ],
    ),
    (
        'X',
        [
            "#...#", "#...#", ".#.#.", "..#..", ".#.#.", "#...#", "#...#",
        ],
    ),
    (
        'Y',
        [
            "#...#", "#...#", ".#.#.", "..#..", "..#..", "..#..", "..#..",
        ],
    ),
    (
        'Z',
        [
            "#####", "....#", "...#.", "..#..", ".#...", "#....", "#####",
        ],
    ),
];

/// What the framebuffer says about itself, as the three sysfs files print it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Geometry {
    pub bits_per_pixel: usize,
    /// bytes from the start of one line to the next
    pub stride: usize,
    /// the framebuffer's own size in pixels (its virtual size)
    pub width: usize,
    pub height: usize,
}

/// The command that prints the three values: bits per pixel, line length, virtual size `W,H`, one per line.
pub const GEOMETRY_COMMAND: &str = "cat /sys/class/graphics/fb0/bits_per_pixel /sys/class/graphics/fb0/stride /sys/class/graphics/fb0/virtual_size";

/// The geometry from what `GEOMETRY_COMMAND` printed.
pub fn read_geometry(printed: &str) -> Result<Geometry, String> {
    let lines: Vec<&str> = printed
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let [bpp, stride, size] = lines[..] else {
        return Err(format!(
            "the framebuffer's geometry is three lines (bits per pixel, line length, virtual size), not: {printed:?}"
        ));
    };
    let number = |what: &str, s: &str| {
        s.parse::<usize>()
            .map_err(|_| format!("the framebuffer's {what} is a number, not {s:?}"))
    };
    let (w, h) = size
        .split_once(',')
        .ok_or_else(|| format!("the framebuffer's virtual size is W,H, not {size:?}"))?;
    let g = Geometry {
        bits_per_pixel: number("bits per pixel", bpp)?,
        stride: number("line length", stride)?,
        width: number("virtual width", w)?,
        height: number("virtual height", h)?,
    };
    if g.bits_per_pixel != 32 && g.bits_per_pixel != 16 {
        return Err(format!(
            "the framebuffer has {} bits per pixel: only 32 and 16 are drawn",
            g.bits_per_pixel
        ));
    }
    if g.stride < g.width * g.bits_per_pixel / 8 {
        return Err(format!(
            "the framebuffer's line length {} is shorter than its {} pixels of {} bits",
            g.stride, g.width, g.bits_per_pixel
        ));
    }
    Ok(g)
}

/// Where the author is asked to touch, drawn beside the words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    None,
    /// a filled block in a corner of the glass
    Corner {
        bottom: bool,
        right: bool,
    },
    /// a block at the left edge, a line, and a block at the right edge
    Swipe,
}

/// One screen: its words (lines, a blank line between paragraphs) and its mark.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Screen {
    pub text: String,
    pub mark: Mark,
}

/// A rectangle of the glass: x and y from the top left, half open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
}

impl Rect {
    pub fn overlaps(&self, o: &Rect) -> bool {
        self.x < o.x + o.w && o.x < self.x + self.w && self.y < o.y + o.h && o.y < self.y + self.h
    }
    fn within(&self, w: usize, h: usize) -> bool {
        self.x + self.w <= w && self.y + self.h <= h
    }
}

/// The picture: its size and which pixels are ink.
pub struct Canvas {
    pub w: usize,
    pub h: usize,
    ink: Vec<bool>,
}

impl std::fmt::Debug for Canvas {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Canvas {}x{}", self.w, self.h)
    }
}

impl Canvas {
    fn new(w: usize, h: usize) -> Canvas {
        Canvas {
            w,
            h,
            ink: vec![false; w * h],
        }
    }
    fn fill(&mut self, r: &Rect) {
        for y in r.y..r.y + r.h {
            self.ink[y * self.w + r.x..y * self.w + r.x + r.w].fill(true);
        }
    }
    pub fn ink_at(&self, x: usize, y: usize) -> bool {
        self.ink[y * self.w + x]
    }
}

/// What was drawn, for the checks: the boxes the words fill and the rectangles of the mark.
#[derive(Debug, PartialEq)]
pub struct Layout {
    pub words: Vec<Rect>,
    pub mark: Vec<Rect>,
}

fn glyph(c: char) -> Result<&'static [&'static str; GLYPH_ROWS], String> {
    FONT.iter()
        .find(|(k, _)| *k == c)
        .map(|(_, g)| g)
        .ok_or_else(|| format!("the glass has no glyph for {c:?}"))
}

/// The words of a paragraph, broken into lines of at most `max` letters at the spaces.
fn wrap(paragraph: &str, max: usize) -> Result<Vec<String>, String> {
    let mut lines: Vec<String> = Vec::new();
    for word in paragraph.split_whitespace() {
        if word.chars().count() > max {
            return Err(format!(
                "the word {word:?} is longer than the {max} letters a line of the glass holds"
            ));
        }
        match lines.last_mut() {
            Some(l) if l.chars().count() + 1 + word.chars().count() <= max => {
                l.push(' ');
                l.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    Ok(lines)
}

/// The mark's rectangles on a glass `w` x `h`.
fn mark_rects(mark: Mark, w: usize, h: usize) -> Vec<Rect> {
    match mark {
        Mark::None => vec![],
        Mark::Corner { bottom, right } => vec![Rect {
            x: if right { w - MARK_SIDE } else { 0 },
            y: if bottom { h - MARK_SIDE } else { 0 },
            w: MARK_SIDE,
            h: MARK_SIDE,
        }],
        Mark::Swipe => {
            let y = h * 3 / 4;
            vec![
                Rect {
                    x: 0,
                    y,
                    w: MARK_SIDE / 2,
                    h: MARK_SIDE / 2,
                },
                Rect {
                    x: MARK_SIDE / 2,
                    y: y + MARK_SIDE / 4 - SCALE,
                    w: w - MARK_SIDE,
                    h: 2 * SCALE,
                },
                Rect {
                    x: w - MARK_SIDE / 2,
                    y,
                    w: MARK_SIDE / 2,
                    h: MARK_SIDE / 2,
                },
            ]
        }
    }
}

/// Draw the screen on a glass of `w` x `h` pixels: the words centred in the middle, the mark in its place.
pub fn draw(screen: &Screen, w: usize, h: usize) -> Result<(Canvas, Layout), String> {
    let max_letters = (w + SCALE) / ADVANCE;
    // the lines to draw, each with the height it takes
    let mut lines: Vec<(Option<String>, usize)> = Vec::new();
    for paragraph in screen.text.split('\n') {
        if paragraph.trim().is_empty() {
            lines.push((None, BLANK_PITCH));
        } else {
            for l in wrap(paragraph, max_letters)? {
                lines.push((Some(l), LINE_PITCH));
            }
        }
    }
    let block: usize = lines.iter().map(|(_, p)| p).sum::<usize>() - (LINE_PITCH - GLYPH_HEIGHT);
    let mut canvas = Canvas::new(w, h);
    let mut layout = Layout {
        words: Vec::new(),
        mark: mark_rects(screen.mark, w, h),
    };
    let mut y = h.saturating_sub(block) / 2;
    for (line, pitch) in lines {
        if let Some(line) = line {
            let letters = line.chars().count();
            let width = letters * ADVANCE - SCALE;
            let x0 = w.saturating_sub(width) / 2;
            for (i, c) in line.chars().enumerate() {
                for (row, bits) in glyph(c)?.iter().enumerate() {
                    for (col, b) in bits.bytes().enumerate() {
                        if b == b'#' {
                            canvas.fill(&Rect {
                                x: x0 + i * ADVANCE + col * SCALE,
                                y: y + row * SCALE,
                                w: SCALE,
                                h: SCALE,
                            });
                        }
                    }
                }
            }
            layout.words.push(Rect {
                x: x0,
                y,
                w: width,
                h: GLYPH_HEIGHT,
            });
        }
        y += pitch;
    }
    for r in &layout.words {
        if !r.within(w, h) {
            return Err(format!(
                "the words do not fit the {w}x{h} glass: {:?}",
                screen.text
            ));
        }
    }
    for r in &layout.mark {
        canvas.fill(r);
    }
    if let Some(m) = layout
        .mark
        .iter()
        .find(|m| layout.words.iter().any(|t| t.overlaps(m)))
    {
        return Err(format!("the words {:?} reach the mark {m:?}", screen.text));
    }
    Ok((canvas, layout))
}

/// The framebuffer's bytes: white ink (every bit set) on black, `stride` bytes a line, the picture at the top left.
pub fn frame(canvas: &Canvas, g: &Geometry) -> Result<Vec<u8>, String> {
    if canvas.w != g.width || canvas.h > g.height {
        return Err(format!(
            "the {}x{} picture is not the {}x{} framebuffer (width must equal, height must fit)",
            canvas.w, canvas.h, g.width, g.height
        ));
    }
    let bytes = g.bits_per_pixel / 8;
    let mut out = vec![0u8; g.stride * g.height];
    for y in 0..canvas.h {
        for x in 0..canvas.w {
            if canvas.ink_at(x, y) {
                let at = y * g.stride + x * bytes;
                out[at..at + bytes].fill(0xff);
            }
        }
    }
    Ok(out)
}

/// The base64 characters of a line sent to the phone. The phone shell's line editor keeps 1023 bytes (busybox CONFIG_FEATURE_EDITING_MAX_LEN=1024 in the lab's build config; a 1000-character body made ash say "unterminated quoted string" in the review), and `Shell::run` adds about 65 around the command.
const CHUNK: usize = 800;
/// Where the phone keeps the picture while it arrives (its root's tmpfs).
pub(crate) const STAGE: &str = "/tmp/glass.b64";
/// What the decoding command prints when the framebuffer took the frame (a failed draw prints GLASS-FAILED).
pub const GLASS_OK: &str = "GLASS-OK";

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() / 3 * 4 + 4);
    for c in bytes.chunks(3) {
        let n = (u32::from(c[0]) << 16)
            | (u32::from(*c.get(1).unwrap_or(&0)) << 8)
            | u32::from(*c.get(2).unwrap_or(&0));
        for i in 0..4 {
            if i <= c.len() {
                s.push(B64[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                s.push('=');
            }
        }
    }
    s
}

/// The gzip of the frame (a picture of two colours is a few tens of kilobytes).
pub fn packed(frame: &[u8]) -> Result<Vec<u8>, String> {
    let mut z = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
    z.write_all(frame).map_err(|e| e.to_string())?;
    z.finish().map_err(|e| e.to_string())
}

/// The shell commands that put the packed frame on the glass, in order: empty the staging file, append each line, decode into the
/// framebuffer (`base64 -d` and `gunzip` are busybox's), remove the staging file. Only base64 characters are put in the quotes.
pub fn commands(packed: &[u8]) -> Vec<String> {
    let text = base64(packed);
    let mut out = vec![format!(": > {STAGE}")];
    for chunk in text.as_bytes().chunks(CHUNK) {
        out.push(format!(
            "echo '{}' >> {STAGE}",
            String::from_utf8_lossy(chunk)
        ));
    }
    out.push(format!(
        "base64 -d {STAGE} | gunzip -c > /dev/fb0 && echo {GLASS_OK} || echo GLASS-FAILED; rm -f {STAGE}"
    ));
    out
}

/// The command that keeps the console's own cursor and text from drawing over the picture: the cursor off, the text cleared.
pub const CONSOLE_QUIET_COMMAND: &str = "printf '\\033[?25l\\033[2J\\033[H' > /dev/tty1";

#[cfg(test)]
mod tests {
    use super::*;

    const W: usize = 1080;
    const H: usize = 1920;

    fn screen(text: &str, mark: Mark) -> Screen {
        Screen {
            text: text.into(),
            mark,
        }
    }

    /// The rows and columns where a rectangle holds ink.
    fn ink_rows(c: &Canvas, r: &Rect) -> Vec<usize> {
        (r.y..r.y + r.h)
            .filter(|&y| (r.x..r.x + r.w).any(|x| c.ink_at(x, y)))
            .collect()
    }

    fn ink_outside(c: &Canvas, boxes: &[Rect]) -> usize {
        let mut n = 0;
        for y in 0..c.h {
            for x in 0..c.w {
                if c.ink_at(x, y)
                    && !boxes
                        .iter()
                        .any(|b| x >= b.x && x < b.x + b.w && y >= b.y && y < b.y + b.h)
                {
                    n += 1;
                }
            }
        }
        n
    }

    /// 8 mm on the glass: its width over its pixels is the panel's density (research walleye-android-touch-capture reads the
    /// 1080x1920 panel; the 440 ppi is the author's measure of the glass, the item's note), 8 mm = 8/25.4 in.
    fn px_for_mm(mm: f64) -> usize {
        (mm / 25.4 * 440.0).ceil() as usize
    }

    #[test]
    fn every_glyph_is_five_by_seven_and_fills_its_top_and_bottom_row() {
        for (c, rows) in FONT.iter().filter(|(c, _)| *c != ' ') {
            for r in rows {
                assert_eq!(r.len(), GLYPH_COLS, "{c}: {r}");
                assert!(r.bytes().all(|b| b == b'#' || b == b'.'), "{c}: {r}");
            }
            assert!(
                rows[0].contains('#') && rows[GLYPH_ROWS - 1].contains('#'),
                "{c}"
            );
        }
        let mut names: Vec<char> = FONT.iter().map(|(c, _)| *c).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), FONT.len(), "a glyph is defined twice");
    }

    #[test]
    fn a_letter_drawn_is_the_font_shape_scaled() {
        let (c, l) = draw(&screen("L", Mark::None), W, H).unwrap();
        let b = l.words[0];
        // L: the left column all the way down, the bottom row all the way across
        assert!(c.ink_at(b.x + 1, b.y + 1) && c.ink_at(b.x + 1, b.y + GLYPH_HEIGHT - 1));
        assert!(c.ink_at(b.x + 5 * SCALE - 1, b.y + GLYPH_HEIGHT - 1));
        assert!(!c.ink_at(b.x + 5 * SCALE - 1, b.y + 1));
        assert!(!c.ink_at(b.x + 2 * SCALE + 1, b.y + 3 * SCALE));
    }

    /// Every screen the test can show, as the test shows them.
    fn every_screen() -> Vec<Screen> {
        use crate::touch_guided::*;
        let mut v = vec![start_screen(), not_started_screen()];
        for (i, ask) in ASKS.into_iter().enumerate() {
            v.push(ask_screen(i + 1, 5, ask));
            for why in [
                "no touch within 25 s",
                "the touch landed outside the asked corner: from (1,1) to (1,1) on a 1080x1920 glass",
                "the finger moved, a tap was asked: x",
                "the swipe did not start at the left edge",
                "the swipe went right to left",
                "the finger drifted up or down",
                "the swipe did not reach the right edge",
                "the reader ended before a touch came",
            ] {
                v.push(result_screen(i + 1, 5, &Err(why.into())));
            }
            v.push(result_screen(i + 1, 5, &Ok(())));
        }
        let pass: Vec<Step> = ASKS
            .iter()
            .map(|&ask| Step {
                ask,
                verdict: Ok(()),
            })
            .collect();
        v.push(final_screen(&pass));
        v.push(final_screen(&[Step {
            ask: Ask::TopLeft,
            verdict: Err("x".into()),
        }]));
        v
    }

    #[test]
    fn every_screen_has_words_at_least_eight_millimetres_tall_in_bounds_and_clear_of_its_mark() {
        let need = px_for_mm(8.0);
        assert!(
            GLYPH_HEIGHT >= need,
            "{GLYPH_HEIGHT} px is under 8 mm ({need} px)"
        );

        for s in every_screen() {
            let (c, l) = draw(&s, W, H).unwrap_or_else(|e| panic!("{s:?}: {e}"));
            assert!(!l.words.is_empty(), "{s:?}");
            for b in &l.words {
                assert!(b.within(W, H), "{s:?}: {b:?}");
                // measured on the picture: every letter row of the box is ink, its top to its bottom is the glyph's height
                let rows = ink_rows(&c, b);
                assert_eq!(rows.first(), Some(&b.y), "{s:?}");
                assert_eq!(rows.last(), Some(&(b.y + GLYPH_HEIGHT - 1)), "{s:?}");
                assert!(rows.len() >= need, "{s:?}: {} ink rows", rows.len());
                for m in &l.mark {
                    assert!(!b.overlaps(m), "{s:?}: words {b:?} on mark {m:?}");
                }
            }
            // no ink anywhere but in the words' boxes and the mark
            let boxes: Vec<Rect> = l.words.iter().chain(&l.mark).copied().collect();
            assert_eq!(ink_outside(&c, &boxes), 0, "{s:?}");
            // a few words: at most three lines of words after the step line, and every box is a line of letters
            assert!(l.words.len() <= 6, "{s:?}: {} lines", l.words.len());
        }
    }

    #[test]
    fn a_corner_mark_is_inside_its_corner_and_a_swipe_runs_the_width() {
        for (bottom, right) in [(false, false), (false, true), (true, false), (true, true)] {
            let (c, l) = draw(&screen("TAP", Mark::Corner { bottom, right }), W, H).unwrap();
            let m = l.mark[0];
            assert_eq!((m.x == 0, m.x + m.w == W), (!right, right));
            assert_eq!((m.y == 0, m.y + m.h == H), (!bottom, bottom));
            // the corner pixel itself is ink, and the mark lies within the quarter a tap is judged in
            assert!(c.ink_at(
                if right { W - 1 } else { 0 },
                if bottom { H - 1 } else { 0 }
            ));
            assert!(m.w <= W / 4 && m.h <= H / 4);
        }
        let (c, l) = draw(&screen("SWIPE", Mark::Swipe), W, H).unwrap();
        let (first, last) = (l.mark[0], l.mark[2]);
        assert_eq!(first.x, 0);
        assert_eq!(last.x + last.w, W);
        let y = l.mark[1].y + SCALE;
        assert!(
            (0..W).all(|x| c.ink_at(x, y)),
            "the swipe's line is unbroken across the glass"
        );
    }

    #[test]
    fn a_word_longer_than_a_line_or_a_letter_not_in_the_font_is_refused() {
        assert!(draw(&screen("ABCDEFGHIJ", Mark::None), W, H)
            .unwrap_err()
            .contains("longer than"));
        assert!(draw(&screen("a", Mark::None), W, H)
            .unwrap_err()
            .contains("no glyph"));
        assert!(draw(
            &screen(
                "TAP",
                Mark::Corner {
                    bottom: false,
                    right: false
                }
            ),
            300,
            300
        )
        .is_err());
    }

    #[test]
    fn words_wrap_at_spaces_into_lines_of_nine() {
        assert_eq!(
            wrap("TAP BOTTOM RIGHT", 9).unwrap(),
            ["TAP", "BOTTOM", "RIGHT"]
        );
        assert_eq!(
            wrap("SWIPE LEFT TO RIGHT", 9).unwrap(),
            ["SWIPE", "LEFT TO", "RIGHT"]
        );
        assert_eq!(wrap("TO START", 9).unwrap(), ["TO START"]);
        assert_eq!((W + SCALE) / ADVANCE, 9);
    }

    #[test]
    fn the_geometry_is_read_from_the_three_sysfs_lines() {
        assert_eq!(
            read_geometry("32\n4320\n1080,1920\n").unwrap(),
            Geometry {
                bits_per_pixel: 32,
                stride: 4320,
                width: 1080,
                height: 1920
            }
        );
        for bad in [
            "",
            "32\n4320\n",
            "32\n4320\n1080x1920\n",
            "24\n3240\n1080,1920\n",
            "32\n100\n1080,1920\n",
            "x\n1\n1,1\n",
        ] {
            assert!(read_geometry(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn the_frame_is_white_ink_on_black_in_the_framebuffers_own_lines() {
        let g = Geometry {
            bits_per_pixel: 32,
            stride: 4352,
            width: 1080,
            height: 1920,
        };
        let (c, _) = draw(
            &screen(
                "TAP",
                Mark::Corner {
                    bottom: true,
                    right: true,
                },
            ),
            W,
            H,
        )
        .unwrap();
        let f = frame(&c, &g).unwrap();
        assert_eq!(f.len(), 4352 * 1920);
        let at = |x: usize, y: usize| &f[y * 4352 + x * 4..y * 4352 + x * 4 + 4];
        assert_eq!(at(W - 1, H - 1), [0xff; 4]);
        assert_eq!(at(0, 0), [0; 4]);
        assert!(
            f[1080 * 4..4352].iter().all(|&b| b == 0),
            "the padding of a line stays black"
        );
        let g16 = Geometry {
            bits_per_pixel: 16,
            stride: 2160,
            width: 1080,
            height: 1920,
        };
        assert_eq!(frame(&c, &g16).unwrap().len(), 2160 * 1920);
        let small = Geometry { height: 100, ..g };
        assert!(frame(&c, &small).is_err());
    }

    #[test]
    fn base64_matches_the_rfc_4648_vectors() {
        for (plain, coded) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64(plain.as_bytes()), coded);
        }
    }

    #[test]
    fn a_screen_is_a_few_dozen_short_lines_that_decode_back_to_its_frame() {
        use std::io::Read;
        let s = screen(
            "2 OF 5\n\nTAP BOTTOM RIGHT",
            Mark::Corner {
                bottom: true,
                right: true,
            },
        );
        let (c, _) = draw(&s, W, H).unwrap();
        let g = Geometry {
            bits_per_pixel: 32,
            stride: 4320,
            width: 1080,
            height: 1920,
        };
        let f = frame(&c, &g).unwrap();
        let z = packed(&f).unwrap();
        assert!(z.len() < 120_000, "{} bytes packed", z.len());
        let cmds = commands(&z);
        assert!(cmds.len() < 400, "{} commands", cmds.len());
        assert_eq!(cmds[0], ": > /tmp/glass.b64");
        assert!(cmds
            .last()
            .unwrap()
            .starts_with("base64 -d /tmp/glass.b64 | gunzip -c > /dev/fb0"));
        // every line the shell takes is short and quotes only base64
        let mut text = String::new();
        for cmd in &cmds[1..cmds.len() - 1] {
            assert!(
                cmd.len() + 65 <= 1000,
                "{} bytes with the shell's wrapper",
                cmd.len()
            );
            let body = cmd
                .strip_prefix("echo '")
                .unwrap()
                .strip_suffix("' >> /tmp/glass.b64")
                .unwrap();
            assert!(body
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'=')));
            text += body;
        }
        // decode what the phone would receive (the reverse of `base64`, written here for the test)
        let mut bytes = Vec::new();
        let (mut acc, mut bits) = (0u32, 0);
        for b in text.bytes().take_while(|&b| b != b'=') {
            acc = acc << 6 | B64.iter().position(|&k| k == b).unwrap() as u32;
            bits += 6;
            if bits >= 8 {
                bits -= 8;
                bytes.push((acc >> bits & 0xff) as u8);
            }
        }
        let mut back = Vec::new();
        flate2::read::GzDecoder::new(&bytes[..])
            .read_to_end(&mut back)
            .unwrap();
        assert!(back == f, "the framebuffer would not hold the frame");
    }
}
