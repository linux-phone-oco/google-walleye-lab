//! The RAM a flattened device tree names: `/memory` and what `/reserved-memory` and
//! `/memreserve/` take out of it.

use fdt::node::FdtNode;
use fdt::Fdt;

/// `[start, start + size)`, the node that says it, and how the node says it is held.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Range {
    pub start: u64,
    pub size: u64,
    pub node: String,
    /// The kernel does not map it.
    pub no_map: bool,
    /// Ordinary memory for movable pages until a driver claims it.
    pub reusable: bool,
    /// Which pair of the node's `reg` this is, from 0.
    pub entry: usize,
}

impl Range {
    pub fn end(&self) -> u64 {
        self.start + self.size
    }

    pub fn contains(&self, other: &Range) -> bool {
        self.start <= other.start && other.end() <= self.end()
    }

    pub fn overlaps(&self, other: &Range) -> bool {
        self.start < other.end() && other.start < self.end()
    }
}

#[derive(Debug, Default)]
pub struct Ram {
    /// The banks of `/memory` (in a board's own tree usually empty: the bootloader fills them).
    pub banks: Vec<Range>,
    /// Every reserved range with an address.
    pub reserved: Vec<Range>,
    /// Reservations without an address (the kernel places them at boot): not compared.
    pub unplaced: Vec<String>,
    /// Why the kernel would not take the reservations as written.
    pub faults: Vec<String>,
}

pub fn read(dtb: &[u8]) -> Result<Ram, String> {
    let tree = Fdt::new(dtb).map_err(|e| format!("not a device tree blob: {e:?}"))?;
    let root = tree.find_node("/").ok_or("no root node")?;
    let root_cells = cells_of(root)?;
    let mut ram = Ram::default();
    for node in root.children().filter(|n| is_memory(n)) {
        ram.banks.extend(ranges_of(node, root_cells)?);
    }
    if let Some(reservations) = root.children().find(|n| n.name == "reserved-memory") {
        let cells = cells_of(reservations)?;
        // drivers/of/of_reserved_mem.c, __reserved_mem_check_root
        if cells != root_cells || reservations.property("ranges").is_none() {
            ram.faults.push(
                "/reserved-memory lacks `ranges` or has other cells than the root: the kernel ignores every reservation"
                    .into(),
            );
        }
        for node in reservations.children().filter(|n| is_available(n)) {
            let ranges = ranges_of(node, cells)?;
            if ranges.is_empty() {
                ram.unplaced.push(node.name.to_string());
            }
            ram.reserved.extend(ranges);
        }
    }
    for entry in tree.memory_reservations() {
        ram.reserved.push(Range {
            start: entry.address() as u64,
            size: entry.size() as u64,
            node: "/memreserve/".into(),
            ..Range::default()
        });
    }
    Ok(ram)
}

fn is_memory(node: &FdtNode) -> bool {
    node.property("device_type")
        .and_then(|p| p.as_str())
        .is_some_and(|s| s == "memory")
}

pub(crate) fn is_available(node: &FdtNode) -> bool {
    match node.property("status").and_then(|p| p.as_str()) {
        None | Some("okay" | "ok") => true,
        Some(_) => false,
    }
}

/// `(#address-cells, #size-cells)` a node's children use.
fn cells_of(node: FdtNode) -> Result<(usize, usize), String> {
    let cell = |name: &str| {
        node.property(name)
            .and_then(|p| p.as_usize())
            .ok_or_else(|| format!("{}: no {name}", node.name))
    };
    let (address, size) = (cell("#address-cells")?, cell("#size-cells")?);
    if !(1..=2).contains(&address) || !(1..=2).contains(&size) {
        return Err(format!(
            "{}: cells {address}/{size} are not read (1 or 2 each)",
            node.name
        ));
    }
    Ok((address, size))
}

fn ranges_of(node: FdtNode, (address, size): (usize, usize)) -> Result<Vec<Range>, String> {
    let Some(reg) = node.property("reg") else {
        return Ok(Vec::new());
    };
    let words = 4 * (address + size);
    if reg.value.len() % words != 0 {
        return Err(format!(
            "{}: reg of {} bytes is not ranges of {address}+{size} cells",
            node.name,
            reg.value.len()
        ));
    }
    let number = |bytes: &[u8]| bytes.iter().fold(0u64, |n, b| (n << 8) | u64::from(*b));
    let no_map = node.property("no-map").is_some();
    let reusable = node.property("reusable").is_some();
    Ok(reg
        .value
        .chunks(words)
        .enumerate()
        .map(|(entry, one)| Range {
            start: number(&one[..4 * address]),
            size: number(&one[4 * address..]),
            node: node.name.to_string(),
            no_map,
            reusable,
            entry,
        })
        // a bank of size zero is a placeholder the bootloader fills
        .filter(|r| r.size != 0)
        .collect())
}
