//! The steps of `walleye-debian-root`, each a module: the declaration ([`facts`]), its inputs by sha256
//! ([`inputs`]), the ramdisk of the generated hand-over init ([`ramdisk`]), the device layer's packages
//! ([`layer`]), the root and boot image by osfact ([`pack`]), the checks on the host ([`proof`]), the folder named
//! by content ([`keep`]), the install plan and the hour's plan made from it ([`plan`]) and the hour's own check ([`hour`]).

pub mod facts;
pub mod hour;
pub mod inputs;
pub mod keep;
pub mod layer;
pub mod lease;
pub mod pack;
pub mod plan;
pub mod proof;
pub mod ramdisk;
pub mod run;
pub mod sum;
pub mod work;
