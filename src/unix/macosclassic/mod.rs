//! Classic Mac OS (System 1 to Mac OS 9, 68k and PowerPC) over the clang-retro Mac SDK's
//! C library: picolibc, plus the SDK's Mac layer (`runtime/libc`: files over the File
//! Manager, BSD sockets over MacTCP or Open Transport, cooperative POSIX threads over the
//! Thread Manager, clocks, entropy, a console).
//!
//! `consts.rs` and `layout.rs` are written by
//! `toolchain-macos9/test-programs/rust-std/gen-libc-macosclassic.py` from that library's
//! headers (`clib/include`), with the SDK's clang for both CPUs. `layout.rs` checks, at
//! compile time, the size, alignment and signedness of C's own types (`c_char`, `c_int`...)
//! and of every typedef below, and the size, alignment, field offsets and field sizes of every
//! structure (and of the shared module's structures this target uses), so a type, structure
//! or constant here that disagrees with C does not compile. The script checks only that every
//! function this module declares is defined by the library's archives, not its prototype.
//!
//! `int`, `long` and pointers are 32 bits on both CPUs. On 68k anything of two bytes or more
//! is aligned to 2; on PowerPC 64-bit integers are aligned to 8, so `time_t`, `off_t` and the
//! structures that hold them have padding there that 68k does not.
//!
//! `errno` is per thread: `__mac_errno_location` gives the calling thread's (on PowerPC each
//! Multiprocessing Services task has its own, and there is no `errno` variable; on 68k, where
//! threads are cooperative, it is the one global variable `errno`, also declared here).
//! `strerror_r` is the XSI one, `__xpg_strerror_r`.

use crate::prelude::*;

mod consts;
pub use self::consts::*;
mod layout;

pub type blkcnt_t = i64;
pub type blksize_t = i32;
pub type clock_t = u64;
pub type clockid_t = c_ulong;
pub type dev_t = u64;
pub type fsblkcnt_t = u64;
pub type fsfilcnt_t = u64;
pub type id_t = u32;
pub type ino_t = u64;
pub type key_t = i32;
// picolibc without multibyte support: an int.
pub type locale_t = c_int;
pub type mode_t = u32;
pub type nfds_t = size_t;
pub type nlink_t = u64;
pub type off_t = i64;
pub type rlim_t = u64;
pub type sa_family_t = c_ushort;
pub type sigset_t = c_ulong;
pub type socklen_t = u32;
pub type speed_t = c_uint;
pub type suseconds_t = i32;
pub type tcflag_t = c_uint;
pub type time_t = i64;
pub type useconds_t = u32;
pub type wchar_t = c_int;
pub type pthread_t = *mut c_void;
pub type pthread_key_t = c_uint;

s2! {
    // C's is a union of byte, halfword and word arrays: aligned to 2 on 68k, 4 on PowerPC.
    #[exhaustive]
    #[cfg_attr(target_arch = "m68k", repr(align(2)))]
    #[cfg_attr(not(target_arch = "m68k"), repr(align(4)))]
    pub struct in6_addr {
        pub s6_addr: [u8; 16],
    }
}

s! {
    pub struct stat {
        pub st_dev: dev_t,
        pub st_ino: ino_t,
        pub st_mode: mode_t,
        pub st_nlink: nlink_t,
        pub st_uid: crate::uid_t,
        pub st_gid: crate::gid_t,
        pub st_rdev: dev_t,
        pub st_size: off_t,
        pub st_blksize: blksize_t,
        pub st_blocks: blkcnt_t,
        // struct timespec st_atim, st_mtim, st_ctim in C: the same bytes as two fields each
        // (on PowerPC the 4 bytes of tail padding of each timespec come from the alignment
        // of the next time_t, and of the structure).
        pub st_atime: time_t,
        pub st_atime_nsec: c_long,
        pub st_mtime: time_t,
        pub st_mtime_nsec: c_long,
        pub st_ctime: time_t,
        pub st_ctime_nsec: c_long,
    }

    pub struct dirent {
        pub d_ino: ino_t,
        pub d_type: u8,
        pub d_name: [c_char; 256],
    }

    pub struct sockaddr {
        pub sa_family: sa_family_t,
        pub sa_data: [c_char; 14],
    }

    pub struct sockaddr_storage {
        pub ss_family: sa_family_t,
        __ss_pad: Padding<[c_char; 126]>,
    }

    pub struct in_addr {
        pub s_addr: crate::in_addr_t,
    }

    pub struct sockaddr_in {
        pub sin_family: sa_family_t,
        pub sin_port: crate::in_port_t,
        pub sin_addr: in_addr,
        pub sin_zero: [u8; 8],
    }

    pub struct sockaddr_in6 {
        pub sin6_family: sa_family_t,
        pub sin6_port: crate::in_port_t,
        pub sin6_flowinfo: u32,
        pub sin6_addr: in6_addr,
        pub sin6_scope_id: u32,
    }

    pub struct sockaddr_un {
        pub sun_family: sa_family_t,
        pub sun_path: [c_char; 108],
    }

    // Not in the C library's headers (it has no multicast). The type is for std's
    // declarations; the options that take it fail (see IP_ADD_MEMBERSHIP below).
    pub struct ip_mreq {
        pub imr_multiaddr: in_addr,
        pub imr_interface: in_addr,
    }

    pub struct msghdr {
        pub msg_name: *mut c_void,
        pub msg_namelen: socklen_t,
        pub msg_iov: *mut crate::iovec,
        pub msg_iovlen: c_int,
        pub msg_control: *mut c_void,
        pub msg_controllen: socklen_t,
        pub msg_flags: c_int,
    }

    pub struct addrinfo {
        pub ai_flags: c_int,
        pub ai_family: c_int,
        pub ai_socktype: c_int,
        pub ai_protocol: c_int,
        pub ai_addrlen: socklen_t,
        pub ai_addr: *mut sockaddr,
        pub ai_canonname: *mut c_char,
        pub ai_next: *mut addrinfo,
    }

    pub struct sigaction {
        // C: union { void (*sa_handler)(int); void (*sa_sigaction)(int, siginfo_t *, void *); }
        pub sa_sigaction: crate::sighandler_t,
        pub sa_mask: sigset_t,
        pub sa_flags: c_int,
    }

    pub struct siginfo_t {
        pub si_signo: c_int,
        pub si_code: c_int,
        pub si_errno: c_int,
        pub si_pid: crate::pid_t,
        pub si_uid: crate::uid_t,
        pub si_addr: *mut c_void,
        pub si_status: c_int,
        pub si_band: c_long,
        pub si_value: crate::sigval,
    }

    pub struct stack_t {
        pub ss_sp: *mut c_void,
        pub ss_flags: c_int,
        pub ss_size: size_t,
    }

    pub struct termios {
        pub c_iflag: tcflag_t,
        pub c_oflag: tcflag_t,
        pub c_cflag: tcflag_t,
        pub c_lflag: tcflag_t,
        pub c_cc: [crate::cc_t; NCCS],
        pub c_ispeed: speed_t,
        pub c_ospeed: speed_t,
    }

    pub struct winsize {
        pub ws_row: c_ushort,
        pub ws_col: c_ushort,
    }

    pub struct tm {
        pub tm_sec: c_int,
        pub tm_min: c_int,
        pub tm_hour: c_int,
        pub tm_mday: c_int,
        pub tm_mon: c_int,
        pub tm_year: c_int,
        pub tm_wday: c_int,
        pub tm_yday: c_int,
        pub tm_isdst: c_int,
    }

    pub struct timezone {
        pub tz_minuteswest: c_int,
        pub tz_dsttime: c_int,
    }

    pub struct utsname {
        pub sysname: [c_char; 32],
        pub nodename: [c_char; 32],
        pub release: [c_char; 32],
        pub version: [c_char; 32],
        pub machine: [c_char; 32],
    }

    pub struct fd_set {
        fds_bits: [c_ulong; FD_SETSIZE / 32],
    }

    pub struct Dl_info {
        pub dli_fname: *const c_char,
        pub dli_fbase: *mut c_void,
        pub dli_sname: *const c_char,
        pub dli_saddr: *mut c_void,
    }

    pub struct passwd {
        pub pw_name: *mut c_char,
        pub pw_uid: crate::uid_t,
        pub pw_gid: crate::gid_t,
        pub pw_dir: *mut c_char,
        pub pw_shell: *mut c_char,
    }

    pub struct group {
        pub gr_name: *mut c_char,
        pub gr_gid: crate::gid_t,
        pub gr_mem: *mut *mut c_char,
    }

    pub struct rusage {
        pub ru_utime: crate::timeval,
        pub ru_stime: crate::timeval,
    }

    pub struct statvfs {
        pub f_bsize: c_ulong,
        pub f_frsize: c_ulong,
        pub f_blocks: fsblkcnt_t,
        pub f_bfree: fsblkcnt_t,
        pub f_bavail: fsblkcnt_t,
        pub f_files: fsfilcnt_t,
        pub f_ffree: fsfilcnt_t,
        pub f_favail: fsfilcnt_t,
        pub f_fsid: c_ulong,
        pub f_flag: c_ulong,
        pub f_namemax: c_ulong,
    }

    // picolibc's: `long` offsets and a `short` pid, not off_t and pid_t.
    pub struct flock {
        pub l_type: c_short,
        pub l_whence: c_short,
        pub l_start: c_long,
        pub l_len: c_long,
        pub l_pid: c_short,
        l_xxx: Padding<c_short>,
    }

    pub struct lconv {
        pub decimal_point: *mut c_char,
        pub thousands_sep: *mut c_char,
        pub grouping: *mut c_char,
        pub int_curr_symbol: *mut c_char,
        pub currency_symbol: *mut c_char,
        pub mon_decimal_point: *mut c_char,
        pub mon_thousands_sep: *mut c_char,
        pub mon_grouping: *mut c_char,
        pub positive_sign: *mut c_char,
        pub negative_sign: *mut c_char,
        pub int_frac_digits: c_char,
        pub frac_digits: c_char,
        pub p_cs_precedes: c_char,
        pub p_sep_by_space: c_char,
        pub n_cs_precedes: c_char,
        pub n_sep_by_space: c_char,
        pub p_sign_posn: c_char,
        pub n_sign_posn: c_char,
        pub int_n_cs_precedes: c_char,
        pub int_n_sep_by_space: c_char,
        pub int_n_sign_posn: c_char,
        pub int_p_cs_precedes: c_char,
        pub int_p_sep_by_space: c_char,
        pub int_p_sign_posn: c_char,
    }

    pub struct sched_param {
        pub sched_priority: c_int,
    }

    // The Mac layer's (runtime/libc/include/pthread.h).
    pub struct pthread_attr_t {
        __detach: c_int,
        __stacksize: size_t,
    }

    pub struct pthread_mutex_t {
        __type: c_int,
        __count: c_uint,
        __owner: pthread_t,
    }

    pub struct pthread_mutexattr_t {
        __type: c_int,
    }

    pub struct pthread_cond_t {
        __seq: c_ulong,
    }

    pub struct pthread_condattr_t {
        __reserved: c_int,
    }

    pub struct pthread_once_t {
        __done: c_int,
    }

    // The C library has no read-write locks or semaphores: these types exist only so that
    // the shared declarations compile, and the functions that take them do not link.
    pub struct pthread_rwlock_t {
        __unused: Padding<c_int>,
    }

    pub struct pthread_rwlockattr_t {
        __unused: Padding<c_int>,
    }

    pub struct sem_t {
        __unused: Padding<c_int>,
    }
}

// <pthread.h>: the initializers are the Mac layer's macros, {PTHREAD_MUTEX_NORMAL, 0, 0},
// {0} and {0}.
pub const PTHREAD_MUTEX_INITIALIZER: pthread_mutex_t = pthread_mutex_t {
    __type: PTHREAD_MUTEX_NORMAL,
    __count: 0,
    __owner: core::ptr::null_mut(),
};
pub const PTHREAD_COND_INITIALIZER: pthread_cond_t = pthread_cond_t { __seq: 0 };
pub const PTHREAD_ONCE_INIT: pthread_once_t = pthread_once_t { __done: 0 };
// Not in the headers: the smallest size pthread_attr_setstacksize accepts (thread.c).
pub const PTHREAD_STACK_MIN: size_t = 4096;
pub const RTLD_DEFAULT: *mut c_void = core::ptr::null_mut();

// Socket options the C library does not have (no multicast, no IPv6 sockets), so not in
// its headers: Linux's numbers, so that std's declarations compile. The Mac layer's
// setsockopt and getsockopt fail with ENOPROTOOPT for any IPPROTO_IP option other than
// IP_TOS and IP_TTL, and for every IPPROTO_IPV6 option; the check below keeps it so.
pub const IP_MULTICAST_IF: c_int = 32;
pub const IP_MULTICAST_TTL: c_int = 33;
pub const IP_MULTICAST_LOOP: c_int = 34;
pub const IP_ADD_MEMBERSHIP: c_int = 35;
pub const IP_DROP_MEMBERSHIP: c_int = 36;
pub const IPV6_UNICAST_HOPS: c_int = 16;
pub const IPV6_MULTICAST_IF: c_int = 17;
pub const IPV6_MULTICAST_HOPS: c_int = 18;
pub const IPV6_MULTICAST_LOOP: c_int = 19;
pub const IPV6_ADD_MEMBERSHIP: c_int = 20;
pub const IPV6_DROP_MEMBERSHIP: c_int = 21;
const _: () = {
    let made_up = [
        IP_MULTICAST_IF,
        IP_MULTICAST_TTL,
        IP_MULTICAST_LOOP,
        IP_ADD_MEMBERSHIP,
        IP_DROP_MEMBERSHIP,
    ];
    let mut i = 0;
    while i < made_up.len() {
        core::assert!(made_up[i] != IP_TOS && made_up[i] != IP_TTL);
        i += 1;
    }
};

// <sys/wait.h>: picolibc's macros (sys/_wait.h).
f! {
    pub const safe fn WIFSTOPPED(status: c_int) -> bool {
        (status & 0xff) == 0x7f
    }

    pub const safe fn WSTOPSIG(status: c_int) -> c_int {
        (status >> 8) & 0xff
    }

    pub const safe fn WIFSIGNALED(status: c_int) -> bool {
        (status & 0x7f) > 0 && (status & 0x7f) < 0x7f
    }

    pub const safe fn WTERMSIG(status: c_int) -> c_int {
        status & 0x7f
    }

    pub const safe fn WIFEXITED(status: c_int) -> bool {
        (status & 0x7f) == 0
    }

    pub const safe fn WEXITSTATUS(status: c_int) -> c_int {
        (status >> 8) & 0xff
    }

    pub const safe fn WCOREDUMP(status: c_int) -> bool {
        (status & 0x80) != 0
    }

    pub const safe fn WIFCONTINUED(_status: c_int) -> bool {
        false
    }
}

// <sys/select.h>: __fd_mask is unsigned long, NFDBITS 32.
f! {
    pub unsafe fn FD_CLR(fd: c_int, set: *mut fd_set) -> () {
        (*set).fds_bits[fd as usize / 32] &= !(1 << (fd as usize % 32));
    }

    pub unsafe fn FD_ISSET(fd: c_int, set: *const fd_set) -> bool {
        (*set).fds_bits[fd as usize / 32] & (1 << (fd as usize % 32)) != 0
    }

    pub unsafe fn FD_SET(fd: c_int, set: *mut fd_set) -> () {
        (*set).fds_bits[fd as usize / 32] |= 1 << (fd as usize % 32);
    }

    pub unsafe fn FD_ZERO(set: *mut fd_set) -> () {
        (*set).fds_bits = [0; FD_SETSIZE / 32];
    }
}

// <macfile.h>: the Finder's information of a file (FInfo, 16 bytes).
extern "C" {
    pub fn mac_get_finder_info(path: *const c_char, info: *mut c_void) -> c_int;
    pub fn mac_set_finder_info(path: *const c_char, info: *const c_void) -> c_int;
}

// <spawn.h>: programs start programs on PowerPC only. Both types are pointers in C.
#[cfg(target_arch = "powerpc")]
pub type posix_spawn_file_actions_t = *mut c_void;
#[cfg(target_arch = "powerpc")]
pub type posix_spawnattr_t = *mut c_void;

#[cfg(target_arch = "powerpc")]
extern "C" {
    pub fn posix_spawn(
        pid: *mut crate::pid_t,
        path: *const c_char,
        file_actions: *const posix_spawn_file_actions_t,
        attrp: *const posix_spawnattr_t,
        argv: *const *mut c_char,
        envp: *const *mut c_char,
    ) -> c_int;
    pub fn posix_spawnp(
        pid: *mut crate::pid_t,
        file: *const c_char,
        file_actions: *const posix_spawn_file_actions_t,
        attrp: *const posix_spawnattr_t,
        argv: *const *mut c_char,
        envp: *const *mut c_char,
    ) -> c_int;
    pub fn posix_spawn_file_actions_init(actions: *mut posix_spawn_file_actions_t) -> c_int;
    pub fn posix_spawn_file_actions_destroy(actions: *mut posix_spawn_file_actions_t) -> c_int;
    pub fn posix_spawn_file_actions_addopen(
        actions: *mut posix_spawn_file_actions_t,
        fd: c_int,
        path: *const c_char,
        oflag: c_int,
        mode: crate::mode_t,
    ) -> c_int;
    pub fn posix_spawn_file_actions_addclose(
        actions: *mut posix_spawn_file_actions_t,
        fd: c_int,
    ) -> c_int;
    pub fn posix_spawn_file_actions_adddup2(
        actions: *mut posix_spawn_file_actions_t,
        fd: c_int,
        newfd: c_int,
    ) -> c_int;
    pub fn posix_spawn_file_actions_addchdir_np(
        actions: *mut posix_spawn_file_actions_t,
        path: *const c_char,
    ) -> c_int;
}

// Every function and static here is defined by the C library's archives (libc.a, libmacos.a,
// libmacrt.a) on both CPUs; gen-libc-macosclassic.py checks it.
extern "C" {
    // The calling thread's errno (C: errno is `(*__mac_errno_location())`).
    pub fn __mac_errno_location() -> *mut c_int;
    // 68k only: PowerPC's C library has no errno variable, one per MP task instead.
    #[cfg(target_arch = "m68k")]
    pub static mut errno: c_int;
    pub static mut environ: *mut *mut c_char;
    pub static mut h_errno: c_int;

    // C: int ioctl(int, unsigned long, void *). Variadic here as on every other target;
    // the 68k and PowerPC calling conventions pass the third argument the same way.
    pub fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
    pub fn gettimeofday(tp: *mut crate::timeval, tz: *mut c_void) -> c_int;
    pub fn clock_gettime(clk_id: clockid_t, tp: *mut crate::timespec) -> c_int;
    pub fn clock_getres(clk_id: clockid_t, tp: *mut crate::timespec) -> c_int;
    pub fn futimens(fd: c_int, times: *const crate::timespec) -> c_int;
    pub fn getentropy(buf: *mut c_void, buflen: size_t) -> c_int;
    pub fn arc4random() -> u32;
    pub fn arc4random_buf(buf: *mut c_void, n: size_t);
    #[link_name = "__xpg_strerror_r"]
    pub fn strerror_r(errnum: c_int, buf: *mut c_char, buflen: size_t) -> c_int;
    pub fn memalign(align: size_t, size: size_t) -> *mut c_void;
    pub fn malloc_usable_size(ptr: *mut c_void) -> size_t;
    pub fn pipe2(fds: *mut c_int, flags: c_int) -> c_int;
    pub fn accept4(
        fd: c_int,
        addr: *mut sockaddr,
        len: *mut socklen_t,
        flg: c_int,
    ) -> c_int;

    pub fn bind(socket: c_int, address: *const sockaddr, address_len: socklen_t) -> c_int;
    pub fn recvfrom(
        socket: c_int,
        buf: *mut c_void,
        len: size_t,
        flags: c_int,
        addr: *mut sockaddr,
        addrlen: *mut socklen_t,
    ) -> ssize_t;
    pub fn readv(fd: c_int, iov: *const crate::iovec, iovcnt: c_int) -> ssize_t;
    pub fn writev(fd: c_int, iov: *const crate::iovec, iovcnt: c_int) -> ssize_t;
    pub fn recvmsg(fd: c_int, msg: *mut msghdr, flags: c_int) -> ssize_t;
    pub fn sendmsg(fd: c_int, msg: *const msghdr, flags: c_int) -> ssize_t;
    pub fn gethostbyname(name: *const c_char) -> *mut crate::hostent;
    pub fn inet_ntoa(addr: in_addr) -> *mut c_char;
    pub fn inet_aton(cp: *const c_char, addr: *mut in_addr) -> c_int;
    pub fn uname(buf: *mut utsname) -> c_int;

    pub fn pthread_create(
        native: *mut pthread_t,
        attr: *const pthread_attr_t,
        f: extern "C" fn(*mut c_void) -> *mut c_void,
        value: *mut c_void,
    ) -> c_int;
}
