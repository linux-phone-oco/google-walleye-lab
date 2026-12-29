//! Are the RAM ranges a board's device tree reserves the ones the phone's own running tree
//! reserves? `compare` judges two dtbs in both directions: a range of ours that the phone does
//! not reserve may be another processor's RAM, a range of the phone's that ours leaves free may
//! be handed out while another processor uses it. `supplies` holds the voltages a node of ours
//! asks for to the ones the phone's node asks for. `cut` makes the small piece of the phone's
//! tree a repository may hold, and checks it holds nothing private. No board's values are here:
//! they come in the files and arguments given.

pub mod cli;
pub mod compare;
pub mod cut;
pub mod data;
pub mod dtb;
pub mod supplies;
pub mod tags;

/// Exit code of a check that could not read its inputs.
pub const UNREAD: i32 = 2;

/// What a run's lines are said about.
pub struct Asked {
    pub name: String,
    pub label: String,
}

impl Asked {
    /// One line of the check: `WORD NAME LABEL: DETAIL`.
    pub fn say(&self, word: &str, detail: &str) {
        println!("{word} {} {}: {detail}", self.name, self.label);
    }
}
