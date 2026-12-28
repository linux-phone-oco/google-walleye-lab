//! walleye-slot-mark: the one program that marks the Pixel 2's slot a successful after the first write
//! (research walleye-bootimage/2026-12-28-first-write-plan, S8 and S9).

pub mod cli;
pub mod judge;
pub mod mark;
pub mod phone;
pub mod reads;
pub mod report;
pub mod tables;
pub mod walleye;
