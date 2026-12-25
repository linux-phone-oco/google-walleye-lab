// The deadlock of diag-router and the modem, on the host (GO 9's patch, diag-router-held-write.patch): watch.c as the router runs
// it, with one datagram socket both read and written, against a "modem" that reads nothing until the router has read all it sends.
// A unix datagram socket stands for qrtr: it too holds a sender until the receiver reads, in a wait a signal ends. It does not
// show qrtr's own flow control; that side is read from af_qrtr.c.
//
// Run: gcc -c -O2 -Wall watch.c mbuf.c; rustc held-write-test.rs -C link-arg=watch.o -C link-arg=mbuf.o; timeout 60 ./held-write-test
// Passes (status 0) when both sides got everything in order; a router that waits in its write is killed by timeout (status 124).
use std::ffi::{c_int, c_void};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::net::UnixDatagram;
use std::sync::atomic::{AtomicU32, Ordering};
use std::{mem::ManuallyDrop, thread, time::Duration};

const PACKETS: u32 = 600;
const SIZE: usize = 1024;

#[repr(C)]
struct ListHead {
    prev: *mut ListHead,
    next: *mut ListHead,
}

#[repr(C)]
struct Mbuf {
    node: ListHead,
    size: usize,
    offset: usize,
    flow: *mut c_void,
}

extern "C" {
    fn mbuf_alloc(size: usize) -> *mut Mbuf;
    fn watch_add_writeq(fd: c_int, queue: *mut ListHead) -> c_int;
    fn watch_add_readfd(
        fd: c_int,
        cb: extern "C" fn(c_int, *mut c_void) -> c_int,
        data: *mut c_void,
        flow: *mut c_void,
    ) -> c_int;
    fn watch_run();
}

static ROUTER_READ: AtomicU32 = AtomicU32::new(0);

fn packet(n: u32) -> [u8; SIZE] {
    let mut p = [0; SIZE];
    p[..4].copy_from_slice(&n.to_le_bytes());
    p
}

fn number(p: &[u8]) -> u32 {
    u32::from_le_bytes([p[0], p[1], p[2], p[3]])
}

extern "C" fn router_reads(fd: c_int, _: *mut c_void) -> c_int {
    let socket = ManuallyDrop::new(unsafe { UnixDatagram::from_raw_fd(fd) });
    let mut p = [0; SIZE];
    let got = socket.recv(&mut p).expect("router: recv");
    let want = ROUTER_READ.fetch_add(1, Ordering::SeqCst);
    assert_eq!((got, number(&p)), (SIZE, want), "router: out of order");
    0
}

/// queue_push() of diag.c: append to the tail
fn push(queue: *mut ListHead, payload: &[u8]) {
    unsafe {
        let m = mbuf_alloc(payload.len());
        std::ptr::copy_nonoverlapping(payload.as_ptr(), m.add(1).cast::<u8>(), payload.len());
        let item = std::ptr::addr_of_mut!((*m).node);
        let prev = (*queue).prev;
        (*item).next = queue;
        (*item).prev = prev;
        (*prev).next = item;
        (*queue).prev = item;
    }
}

fn modem(socket: UnixDatagram) {
    for n in 0..PACKETS {
        socket.send(&packet(n)).expect("modem: send");
    }
    let mut p = [0; SIZE];
    for want in 0..PACKETS {
        let got = socket.recv(&mut p).expect("modem: recv");
        assert_eq!((got, number(&p)), (SIZE, want), "modem: out of order");
    }
    while ROUTER_READ.load(Ordering::SeqCst) < PACKETS {
        thread::sleep(Duration::from_millis(10));
    }
    println!("passed: {PACKETS} packets each way, in order");
    std::process::exit(0);
}

fn main() {
    let (router, peer) = UnixDatagram::pair().expect("socketpair");
    thread::spawn(move || {
        if std::panic::catch_unwind(|| modem(peer)).is_err() {
            std::process::exit(1);
        }
    });
    let queue = Box::leak(Box::new(ListHead {
        prev: std::ptr::null_mut(),
        next: std::ptr::null_mut(),
    })) as *mut ListHead;
    unsafe {
        (*queue).prev = queue;
        (*queue).next = queue;
    }
    for n in 0..PACKETS {
        push(queue, &packet(n));
    }
    let null = std::ptr::null_mut();
    unsafe {
        watch_add_writeq(router.as_raw_fd(), queue);
        watch_add_readfd(router.as_raw_fd(), router_reads, null, null);
        watch_run();
    }
    std::process::exit(2);
}
