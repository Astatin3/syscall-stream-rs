use bincode::{Decode, Encode};
use core::fmt::Debug;
use std::mem::transmute;

use crate::{Buf, BufferLocation, Ptr};

// pub type c_uint = libc::c_long;
// pub type c_void = libc::c_long;
// pub type size_t = libc::c_long;
// pub type mode_t = libc::c_long;
// pub type c_char = libc::c_long;
// pub type c_int = libc::c_long;
// pub type off = libc::c_long;
// pub type off_t = libc::c_long;
// pub type stat = libc::c_long;
// pub type pid_t = libc::c_long;
// pub type gid_t = libc::c_long;
// pub type sigaction = libc::c_long;
// pub type sigset_t = libc::c_long;
// pub type iovec = libc::c_long;
// pub type c_long = libc::c_long;
// pub type c_ulong = libc::c_long;

/// Represents all possible x86_64 system calls and their arguments.
// #[derive(Debug, PartialEq, Eq, Encode, Decode, Clone, Copy)]
#[derive(Encode, Decode, Debug)]
pub enum Syscall {
    Read {
        fd: libc::c_int,
        buf: Buf<Ptr<libc::c_char>>,
        count: libc::size_t,
    },
    Write {
        fd: libc::c_int,
        buf: Buf<Ptr<libc::c_char>>,
        count: libc::size_t,
    },
    Unimplemented,
    /*
    Open {
        path: ConstPtr<libc::c_char>,
        flags: libc::c_int,
        mode: libc::mode_t,
    },
    Close {
        fd: libc::c_uint,
    },
    Stat {
        path: ConstPtr<libc::c_char>,
        statbuf: Ptr<libc::stat>,
    },
    Fstat {
        fd: libc::c_uint,
        statbuf: Ptr<libc::stat>,
    },
    Lstat {
        path: ConstPtr<libc::c_char>,
        statbuf: Ptr<libc::stat>,
    },
    Poll {
        fds: Ptr<libc::pollfd>,
        nfds: libc::c_uint,
        timeout: libc::c_int,
    },
    Lseek {
        fd: libc::c_uint,
        offset: libc::off_t,
        whence: libc::c_uint,
    },
    Mmap {
        addr: Ptr<libc::c_void>,
        len: libc::size_t,
        prot: libc::c_int,
        flags: libc::c_int,
        fd: libc::c_int,
        offset: libc::off_t,
    },
    Mprotect {
        addr: Ptr<libc::c_void>,
        len: libc::size_t,
        prot: libc::c_int,
    },
    Munmap {
        addr: Ptr<libc::c_void>,
        len: libc::size_t,
    },
    Brk {
        addr: Ptr<libc::c_void>,
    },
    RtSigaction {
        sig: libc::c_int,
        act: ConstPtr<libc::sigaction>,
        oldact: Ptr<libc::sigaction>,
        sigsetsize: libc::size_t,
    },
    RtSigprocmask {
        how: libc::c_int,
        set: Ptr<libc::sigset_t>,
        oldset: Ptr<libc::sigset_t>,
        sigsetsize: libc::size_t,
    },
    RtSigreturn,
    Ioctl {
        fd: libc::c_uint,
        cmd: libc::c_ulong,
        arg: libc::c_ulong,
    },
    Pread64 {
        fd: libc::c_uint,
        buf: Ptr<libc::c_void>,
        count: libc::size_t,
        pos: libc::loff_t,
    },
    Pwrite64 {
        fd: libc::c_uint,
        buf: ConstPtr<libc::c_void>,
        count: libc::size_t,
        pos: libc::loff_t,
    },
    Readv {
        fd: libc::c_ulong,
        vec: ConstPtr<libc::iovec>,
        vlen: libc::c_ulong,
    },
    Writev {
        fd: libc::c_ulong,
        vec: ConstPtr<libc::iovec>,
        vlen: libc::c_ulong,
    },
    Access {
        filename: ConstPtr<libc::c_char>,
        mode: libc::c_int,
    },
    Pipe {
        fildes: Ptr<libc::c_int>,
    },
    Select {
        n: libc::c_int,
        inp: Ptr<libc::fd_set>,
        outp: Ptr<libc::fd_set>,
        exp: Ptr<libc::fd_set>,
        tvp: Ptr<libc::timeval>,
    },
    SchedYield,
    Mremap {
        old_addr: Ptr<libc::c_void>,
        old_size: libc::size_t,
        new_size: libc::size_t,
        flags: libc::c_int,
        new_addr: Ptr<libc::c_void>,
    },
    Msync {
        start: Ptr<libc::c_void>,
        len: libc::size_t,
        flags: libc::c_int,
    },
    Mincore {
        start: Ptr<libc::c_void>,
        len: libc::size_t,
        vec: Ptr<libc::c_uchar>,
    },
    Madvise {
        start: Ptr<libc::c_void>,
        len: libc::size_t,
        behavior: libc::c_int,
    },
    Shmget {
        key: libc::key_t,
        size: libc::size_t,
        shmflg: libc::c_int,
    },
    Shmat {
        shmid: libc::c_int,
        shmaddr: ConstPtr<libc::c_void>,
        shmflg: libc::c_int,
    },
    Shmctl {
        shmid: libc::c_int,
        cmd: libc::c_int,
        buf: Ptr<libc::shmid_ds>,
    },
    Dup {
        fildes: libc::c_uint,
    },
    Dup2 {
        oldfd: libc::c_uint,
        newfd: libc::c_uint,
    },
    Pause,
    Nanosleep {
        rqtp: ConstPtr<libc::timespec>,
        rmtp: Ptr<libc::timespec>,
    },
    Getitimer {
        which: libc::c_int,
        value: Ptr<libc::itimerval>,
    },
    Alarm {
        seconds: libc::c_uint,
    },
    Setitimer {
        which: libc::c_int,
        value: ConstPtr<libc::itimerval>,
        ovalue: Ptr<libc::itimerval>,
    },
    Getpid,
    Sendfile {
        out_fd: libc::c_int,
        in_fd: libc::c_int,
        offset: Ptr<libc::off_t>,
        count: libc::size_t,
    },
    Socket {
        domain: libc::c_int,
        ty: libc::c_int,
        protocol: libc::c_int,
    },
    Connect {
        fd: libc::c_int,
        addr: ConstPtr<libc::sockaddr>,
        len: libc::socklen_t,
    },
    Accept {
        fd: libc::c_int,
        addr: Ptr<libc::sockaddr>,
        len: Ptr<libc::socklen_t>,
    },
    Sendto {
        fd: libc::c_int,
        buf: ConstPtr<libc::c_void>,
        len: libc::size_t,
        flags: libc::c_int,
        addr: ConstPtr<libc::sockaddr>,
        addr_len: libc::socklen_t,
    },
    Recvfrom {
        fd: libc::c_int,
        buf: Ptr<libc::c_void>,
        len: libc::size_t,
        flags: libc::c_int,
        addr: Ptr<libc::sockaddr>,
        addr_len: Ptr<libc::socklen_t>,
    },
    Sendmsg {
        fd: libc::c_int,
        msg: ConstPtr<libc::msghdr>,
        flags: libc::c_int,
    },
    Recvmsg {
        fd: libc::c_int,
        msg: Ptr<libc::msghdr>,
        flags: libc::c_int,
    },
    Shutdown {
        fd: libc::c_int,
        how: libc::c_int,
    },
    Bind {
        fd: libc::c_int,
        addr: ConstPtr<libc::sockaddr>,
        len: libc::socklen_t,
    },
    Listen {
        fd: libc::c_int,
        backlog: libc::c_int,
    },
    Getsockname {
        fd: libc::c_int,
        addr: Ptr<libc::sockaddr>,
        len: Ptr<libc::socklen_t>,
    },
    Getpeername {
        fd: libc::c_int,
        addr: Ptr<libc::sockaddr>,
        len: Ptr<libc::socklen_t>,
    },
    Socketpair {
        domain: libc::c_int,
        ty: libc::c_int,
        protocol: libc::c_int,
        fds: Ptr<libc::c_int>,
    },
    Setsockopt {
        fd: libc::c_int,
        level: libc::c_int,
        optname: libc::c_int,
        optval: ConstPtr<libc::c_void>,
        optlen: libc::socklen_t,
    },
    Getsockopt {
        fd: libc::c_int,
        level: libc::c_int,
        optname: libc::c_int,
        optval: Ptr<libc::c_void>,
        optlen: Ptr<libc::socklen_t>,
    },
    Clone {
        flags: libc::c_ulong,
        stack: Ptr<libc::c_void>,
        parent_tid: Ptr<libc::c_int>,
        child_tid: Ptr<libc::c_int>,
        tls: libc::c_ulong,
    },
    Fork,
    Vfork,
    Execve {
        filename: ConstPtr<libc::c_char>,
        argv: ConstPtr<ConstPtr<libc::c_char>>,
        envp: ConstPtr<ConstPtr<libc::c_char>>,
    },
    Exit {
        error_code: libc::c_int,
    },
    Wait4 {
        pid: libc::pid_t,
        stat_addr: Ptr<libc::c_int>,
        options: libc::c_int,
        ru: Ptr<libc::rusage>,
    },
    Kill {
        pid: libc::pid_t,
        sig: libc::c_int,
    },
    Uname {
        name: Ptr<libc::utsname>,
    },
    Semget {
        key: libc::key_t,
        nsems: libc::c_int,
        semflg: libc::c_int,
    },
    Semop {
        semid: libc::c_int,
        sops: Ptr<libc::sembuf>,
        nsops: libc::size_t,
    },
    Semctl {
        semid: libc::c_int,
        semnum: libc::c_int,
        cmd: libc::c_int,
        arg: libc::c_ulong,
    },
    Shmdt {
        shmaddr: ConstPtr<libc::c_void>,
    },
    Msgget {
        key: libc::key_t,
        msgflg: libc::c_int,
    },
    Msgsnd {
        msqid: libc::c_int,
        msgp: ConstPtr<libc::c_void>,
        msgsz: libc::size_t,
        msgflg: libc::c_int,
    },
    Msgrcv {
        msqid: libc::c_int,
        msgp: Ptr<libc::c_void>,
        msgsz: libc::size_t,
        msgtyp: libc::c_long,
        msgflg: libc::c_int,
    },
    Msgctl {
        msqid: libc::c_int,
        cmd: libc::c_int,
        buf: Ptr<libc::msqid_ds>,
    },
    Fcntl {
        fd: libc::c_uint,
        cmd: libc::c_uint,
        arg: libc::c_ulong,
    },
    Flock {
        fd: libc::c_uint,
        cmd: libc::c_uint,
    },
    Fsync {
        fd: libc::c_uint,
    },
    Fdatasync {
        fd: libc::c_uint,
    },
    Truncate {
        path: ConstPtr<libc::c_char>,
        length: libc::c_long,
    },
    Ftruncate {
        fd: libc::c_uint,
        length: libc::c_long,
    },
    Getdents {
        fd: libc::c_uint,
        dirent: Ptr<libc::c_void>,
        count: libc::c_uint,
    },
    Getcwd {
        buf: Ptr<libc::c_char>,
        size: libc::c_ulong,
    },
    Chdir {
        filename: ConstPtr<libc::c_char>,
    },
    Fchdir {
        fd: libc::c_uint,
    },
    Rename {
        oldname: ConstPtr<libc::c_char>,
        newname: ConstPtr<libc::c_char>,
    },
    Mkdir {
        pathname: ConstPtr<libc::c_char>,
        mode: libc::mode_t,
    },
    Rmdir {
        pathname: ConstPtr<libc::c_char>,
    },
    Creat {
        pathname: ConstPtr<libc::c_char>,
        mode: libc::mode_t,
    },
    Link {
        oldname: ConstPtr<libc::c_char>,
        newname: ConstPtr<libc::c_char>,
    },
    Unlink {
        pathname: ConstPtr<libc::c_char>,
    },
    Symlink {
        old: ConstPtr<libc::c_char>,
        new: ConstPtr<libc::c_char>,
    },
    Readlink {
        path: ConstPtr<libc::c_char>,
        buf: Ptr<libc::c_char>,
        bufsiz: libc::c_int,
    },
    Chmod {
        filename: ConstPtr<libc::c_char>,
        mode: libc::mode_t,
    },
    Fchmod {
        fd: libc::c_uint,
        mode: libc::mode_t,
    },
    Chown {
        filename: ConstPtr<libc::c_char>,
        user: libc::uid_t,
        group: libc::gid_t,
    },
    Fchown {
        fd: libc::c_uint,
        user: libc::uid_t,
        group: libc::gid_t,
    },
    Lchown {
        filename: ConstPtr<libc::c_char>,
        user: libc::uid_t,
        group: libc::gid_t,
    },
    Umask {
        mask: libc::c_int,
    },
    Gettimeofday {
        tv: Ptr<libc::timeval>,
        tz: Ptr<libc::timezone>,
    },
    Getrlimit {
        resource: libc::c_int,
        rlim: Ptr<libc::rlimit>,
    },
    Getrusage {
        who: libc::c_int,
        ru: Ptr<libc::rusage>,
    },
    Sysinfo {
        info: Ptr<libc::sysinfo>,
    },
    Times {
        tbuf: Ptr<libc::tms>,
    },
    Ptrace {
        request: libc::c_long,
        pid: libc::c_long,
        addr: libc::c_ulong,
        data: libc::c_ulong,
    },
    Getuid,
    Syslog {
        ty: libc::c_int,
        buf: Ptr<libc::c_char>,
        len: libc::c_int,
    },
    Getgid,
    Setuid {
        uid: libc::uid_t,
    },
    Setgid {
        gid: libc::gid_t,
    },
    Geteuid,
    Getegid,
    Setpgid {
        pid: libc::pid_t,
        pgid: libc::pid_t,
    },
    Getppid,
    Getpgrp,
    Setsid,
    Setreuid {
        ruid: libc::uid_t,
        euid: libc::uid_t,
    },
    Setregid {
        rgid: libc::gid_t,
        egid: libc::gid_t,
    },
    Getgroups {
        gidsetsize: libc::c_int,
        grouplist: Ptr<libc::gid_t>,
    },
    Setgroups {
        gidsetsize: libc::c_int,
        grouplist: ConstPtr<libc::gid_t>,
    },
    Setresuid {
        ruid: libc::uid_t,
        euid: libc::uid_t,
        suid: libc::uid_t,
    },
    Getresuid {
        ruid: Ptr<libc::uid_t>,
        euid: Ptr<libc::uid_t>,
        suid: Ptr<libc::uid_t>,
    },
    Setresgid {
        rgid: libc::gid_t,
        egid: libc::gid_t,
        sgid: libc::gid_t,
    },
    Getresgid {
        rgid: Ptr<libc::gid_t>,
        egid: Ptr<libc::gid_t>,
        sgid: Ptr<libc::gid_t>,
    },
    Getpgid {
        pid: libc::pid_t,
    },
    Setfsuid {
        uid: libc::uid_t,
    },
    Setfsgid {
        gid: libc::gid_t,
    },
    Getsid {
        pid: libc::pid_t,
    },
    Capget {
        header: Ptr<CapUserHeaderT>,
        dataptr: Ptr<CapUserDataT>,
    },
    Capset {
        header: Ptr<CapUserHeaderT>,
        data: ConstPtr<CapUserDataT>,
    },
    RtSigpending {
        set: Ptr<libc::sigset_t>,
        sigsetsize: libc::size_t,
    },
    RtSigtimedwait {
        uthese: ConstPtr<libc::sigset_t>,
        uinfo: Ptr<libc::siginfo_t>,
        uts: ConstPtr<libc::timespec>,
        sigsetsize: libc::size_t,
    },
    RtSigqueueinfo {
        pid: libc::pid_t,
        sig: libc::c_int,
        uinfo: Ptr<libc::siginfo_t>,
    },
    RtSigsuspend {
        unewset: Ptr<libc::sigset_t>,
        sigsetsize: libc::size_t,
    },
    Sigaltstack {
        uss: ConstPtr<libc::stack_t>,
        uoss: Ptr<libc::stack_t>,
    },
    Utime {
        filename: ConstPtr<libc::c_char>,
        times: Ptr<libc::utimbuf>,
    },
    Mknod {
        filename: ConstPtr<libc::c_char>,
        mode: libc::mode_t,
        dev: libc::c_uint,
    },
    Uselib {
        library: ConstPtr<libc::c_char>,
    },
    Personality {
        personality: libc::c_uint,
    },
    Ustat {
        dev: libc::c_uint,
        ubuf: Ptr<libc::stat>,
    },
    Statfs {
        path: ConstPtr<libc::c_char>,
        buf: Ptr<libc::statfs>,
    },
    Fstatfs {
        fd: libc::c_uint,
        buf: Ptr<libc::statfs>,
    },
    Sysfs {
        option: libc::c_int,
        arg1: libc::c_ulong,
        arg2: libc::c_ulong,
    },
    Getpriority {
        which: libc::c_int,
        who: libc::c_int,
    },
    Setpriority {
        which: libc::c_int,
        who: libc::c_int,
        niceval: libc::c_int,
    },
    SchedSetparam {
        pid: libc::pid_t,
        param: ConstPtr<libc::sched_param>,
    },
    SchedGetparam {
        pid: libc::pid_t,
        param: Ptr<libc::sched_param>,
    },
    SchedSetscheduler {
        pid: libc::pid_t,
        policy: libc::c_int,
        param: ConstPtr<libc::sched_param>,
    },
    SchedGetscheduler {
        pid: libc::pid_t,
    },
    SchedGetPriorityMax {
        policy: libc::c_int,
    },
    SchedGetPriorityMin {
        policy: libc::c_int,
    },
    SchedRrGetInterval {
        pid: libc::pid_t,
        interval: Ptr<libc::timespec>,
    },
    Mlock {
        start: libc::c_ulong,
        len: libc::size_t,
    },
    Munlock {
        start: libc::c_ulong,
        len: libc::size_t,
    },
    Mlockall {
        flags: libc::c_int,
    },
    Munlockall,
    Vhangup,
    PivotRoot {
        new_root: ConstPtr<libc::c_char>,
        put_old: ConstPtr<libc::c_char>,
    },
    Prctl {
        option: libc::c_int,
        arg2: libc::c_ulong,
        arg3: libc::c_ulong,
        arg4: libc::c_ulong,
        arg5: libc::c_ulong,
    },
    Adjtimex {
        txc_p: Ptr<libc::timex>,
    },
    Setrlimit {
        resource: libc::c_uint,
        rlim: ConstPtr<libc::rlimit>,
    },
    Chroot {
        filename: ConstPtr<libc::c_char>,
    },
    Sync,
    Acct {
        name: ConstPtr<libc::c_char>,
    },
    Settimeofday {
        tv: ConstPtr<libc::timeval>,
        tz: ConstPtr<libc::timezone>,
    },
    Mount {
        dev_name: ConstPtr<libc::c_char>,
        dir_name: ConstPtr<libc::c_char>,
        ty: ConstPtr<libc::c_char>,
        flags: libc::c_ulong,
        data: Ptr<libc::c_void>,
    },
    Umount2 {
        name: ConstPtr<libc::c_char>,
        flags: libc::c_int,
    },
    Swapon {
        specialfile: ConstPtr<libc::c_char>,
        swap_flags: libc::c_int,
    },
    Swapoff {
        specialfile: ConstPtr<libc::c_char>,
    },
    Reboot {
        magic1: libc::c_int,
        magic2: libc::c_int,
        cmd: libc::c_uint,
        arg: Ptr<libc::c_void>,
    },
    Sethostname {
        name: ConstPtr<libc::c_char>,
        len: libc::c_int,
    },
    Setdomainname {
        name: ConstPtr<libc::c_char>,
        len: libc::c_int,
    },
    Ioperm {
        from: libc::c_ulong,
        num: libc::c_ulong,
        on: libc::c_int,
    },
    InitModule {
        umod: Ptr<libc::c_void>,
        len: libc::c_ulong,
        uargs: ConstPtr<libc::c_char>,
    },
    DeleteModule {
        name_user: ConstPtr<libc::c_char>,
        flags: libc::c_uint,
    },
    Quotactl {
        cmd: libc::c_uint,
        special: ConstPtr<libc::c_char>,
        id: libc::c_int,
        addr: Ptr<libc::c_void>,
    },
    Gettid,
    Readahead {
        fd: libc::c_int,
        offset: libc::loff_t,
        count: libc::size_t,
    },
    Setxattr {
        path: ConstPtr<libc::c_char>,
        name: ConstPtr<libc::c_char>,
        value: ConstPtr<libc::c_void>,
        size: libc::size_t,
        flags: libc::c_int,
    },
    Lsetxattr {
        path: ConstPtr<libc::c_char>,
        name: ConstPtr<libc::c_char>,
        value: ConstPtr<libc::c_void>,
        size: libc::size_t,
        flags: libc::c_int,
    },
    Fsetxattr {
        fd: libc::c_int,
        name: ConstPtr<libc::c_char>,
        value: ConstPtr<libc::c_void>,
        size: libc::size_t,
        flags: libc::c_int,
    },
    Getxattr {
        path: ConstPtr<libc::c_char>,
        name: ConstPtr<libc::c_char>,
        value: Ptr<libc::c_void>,
        size: libc::size_t,
    },
    Lgetxattr {
        path: ConstPtr<libc::c_char>,
        name: ConstPtr<libc::c_char>,
        value: Ptr<libc::c_void>,
        size: libc::size_t,
    },
    Fgetxattr {
        fd: libc::c_int,
        name: ConstPtr<libc::c_char>,
        value: Ptr<libc::c_void>,
        size: libc::size_t,
    },
    Listxattr {
        path: ConstPtr<libc::c_char>,
        list: Ptr<libc::c_char>,
        size: libc::size_t,
    },
    Llistxattr {
        path: ConstPtr<libc::c_char>,
        list: Ptr<libc::c_char>,
        size: libc::size_t,
    },
    Flistxattr {
        fd: libc::c_int,
        list: Ptr<libc::c_char>,
        size: libc::size_t,
    },
    Removexattr {
        path: ConstPtr<libc::c_char>,
        name: ConstPtr<libc::c_char>,
    },
    Lremovexattr {
        path: ConstPtr<libc::c_char>,
        name: ConstPtr<libc::c_char>,
    },
    Fremovexattr {
        fd: libc::c_int,
        name: ConstPtr<libc::c_char>,
    },
    Tkill {
        pid: libc::pid_t,
        sig: libc::c_int,
    },
    Time {
        tloc: Ptr<libc::time_t>,
    },
    Futex {
        uaddr: Ptr<u32>,
        op: libc::c_int,
        val: u32,
        utime: ConstPtr<libc::timespec>,
        uaddr2: Ptr<u32>,
        val3: u32,
    },
    SchedSetaffinity {
        pid: libc::pid_t,
        len: libc::c_uint,
        user_mask_ptr: ConstPtr<libc::c_ulong>,
    },
    SchedGetaffinity {
        pid: libc::pid_t,
        len: libc::c_uint,
        user_mask_ptr: Ptr<libc::c_ulong>,
    },
    IoSetup {
        nr_reqs: libc::c_uint,
        ctx: Ptr<AioContext>,
    },
    IoDestroy {
        ctx: Ptr<AioContext>,
    },
    IoGetevents {
        ctx_id: Ptr<AioContext>,
        min_nr: libc::c_long,
        nr: libc::c_long,
        events: Ptr<IoEvent>,
        timeout: Ptr<libc::timespec>,
    },
    IoSubmit {
        ctx: Ptr<AioContext>,
        nr: libc::c_long,
        iocbpp: Ptr<Ptr<Iocb>>,
    },
    IoCancel {
        ctx_id: Ptr<AioContext>,
        iocb: Ptr<Iocb>,
        result: Ptr<IoEvent>,
    },
    EpollCreate {
        size: libc::c_int,
    },
    RemapFilePages {
        start: libc::c_ulong,
        size: libc::c_ulong,
        prot: libc::c_ulong,
        pgoff: libc::c_ulong,
        flags: libc::c_ulong,
    },
    Getdents64 {
        fd: libc::c_uint,
        dirent: Ptr<libc::c_void>,
        count: libc::c_uint,
    },
    SetTidAddress {
        tidptr: Ptr<libc::c_int>,
    },
    RestartSyscall,
    Semtimedop {
        semid: libc::c_int,
        sops: Ptr<libc::sembuf>,
        nsops: libc::c_uint,
        timeout: ConstPtr<libc::timespec>,
    },
    Fadvise64 {
        fd: libc::c_int,
        offset: libc::loff_t,
        len: libc::size_t,
        advice: libc::c_int,
    },
    TimerCreate {
        which_clock: libc::clockid_t,
        timer_event_spec: Ptr<libc::sigevent>,
        created_timer_id: Ptr<libc::timer_t>,
    },
    TimerSettime {
        timer_id: libc::timer_t,
        flags: libc::c_int,
        new_setting: ConstPtr<libc::itimerspec>,
        old_setting: Ptr<libc::itimerspec>,
    },
    TimerGettime {
        timer_id: libc::timer_t,
        setting: Ptr<libc::itimerspec>,
    },
    TimerGetoverrun {
        timer_id: libc::timer_t,
    },
    TimerDelete {
        timer_id: libc::timer_t,
    },
    ClockSettime {
        which_clock: libc::clockid_t,
        tp: ConstPtr<libc::timespec>,
    },
    ClockGettime {
        which_clock: libc::clockid_t,
        tp: Ptr<libc::timespec>,
    },
    ClockGetres {
        which_clock: libc::clockid_t,
        tp: Ptr<libc::timespec>,
    },
    ClockNanosleep {
        which_clock: libc::clockid_t,
        flags: libc::c_int,
        rqtp: ConstPtr<libc::timespec>,
        rmtp: Ptr<libc::timespec>,
    },
    ExitGroup {
        error_code: libc::c_int,
    },
    EpollWait {
        epfd: libc::c_int,
        events: Ptr<libc::epoll_event>,
        maxevents: libc::c_int,
        timeout: libc::c_int,
    },
    EpollCtl {
        epfd: libc::c_int,
        op: libc::c_int,
        fd: libc::c_int,
        event: Ptr<libc::epoll_event>,
    },
    Tgkill {
        tgid: libc::pid_t,
        pid: libc::pid_t,
        sig: libc::c_int,
    },
    Utimes {
        filename: ConstPtr<libc::c_char>,
        utimes: ConstPtr<libc::timeval>,
    },
    Mbind {
        start: libc::c_ulong,
        len: libc::c_ulong,
        mode: libc::c_ulong,
        nmask: ConstPtr<libc::c_ulong>,
        maxnode: libc::c_ulong,
        flags: libc::c_uint,
    },
    SetMempolicy {
        mode: libc::c_int,
        nmask: ConstPtr<libc::c_ulong>,
        maxnode: libc::c_ulong,
    },
    GetMempolicy {
        policy: Ptr<libc::c_int>,
        nmask: Ptr<libc::c_ulong>,
        maxnode: libc::c_ulong,
        addr: libc::c_ulong,
        flags: libc::c_ulong,
    },
    MqOpen {
        name: ConstPtr<libc::c_char>,
        oflag: libc::c_int,
        mode: libc::mode_t,
        attr: Ptr<libc::mq_attr>,
    },
    MqUnlink {
        name: ConstPtr<libc::c_char>,
    },
    MqTimedsend {
        mqdes: libc::mqd_t,
        msg_ptr: ConstPtr<libc::c_char>,
        msg_len: libc::size_t,
        msg_prio: libc::c_uint,
        abs_timeout: ConstPtr<libc::timespec>,
    },
    MqTimedreceive {
        mqdes: libc::mqd_t,
        msg_ptr: Ptr<libc::c_char>,
        msg_len: libc::size_t,
        msg_prio: Ptr<libc::c_uint>,
        abs_timeout: ConstPtr<libc::timespec>,
    },
    MqNotify {
        mqdes: libc::mqd_t,
        notification: ConstPtr<libc::sigevent>,
    },
    MqGetsetattr {
        mqdes: libc::mqd_t,
        mqstat: ConstPtr<libc::mq_attr>,
        omqstat: Ptr<libc::mq_attr>,
    },
    KexecLoad {
        entry: libc::c_ulong,
        nr_segments: libc::c_ulong,
        segments: Ptr<KexecSegment>,
        flags: libc::c_ulong,
    },
    Waitid {
        which: libc::c_int,
        pid: libc::pid_t,
        infop: Ptr<libc::siginfo_t>,
        options: libc::c_int,
        ru: Ptr<libc::rusage>,
    },
    AddKey {
        _type: ConstPtr<libc::c_char>,
        _description: ConstPtr<libc::c_char>,
        _payload: ConstPtr<libc::c_void>,
        plen: libc::size_t,
        destringid: libc::key_t,
    },
    RequestKey {
        _type: ConstPtr<libc::c_char>,
        _description: ConstPtr<libc::c_char>,
        _callout_info: ConstPtr<libc::c_char>,
        destringid: libc::key_t,
    },
    Keyctl {
        cmd: libc::c_int,
        arg2: libc::c_ulong,
        arg3: libc::c_ulong,
        arg4: libc::c_ulong,
        arg5: libc::c_ulong,
    },
    IoprioSet {
        which: libc::c_int,
        who: libc::c_int,
        ioprio: libc::c_int,
    },
    IoprioGet {
        which: libc::c_int,
        who: libc::c_int,
    },
    InotifyInit,
    InotifyAddWatch {
        fd: libc::c_int,
        path: ConstPtr<libc::c_char>,
        mask: u32,
    },
    InotifyRmWatch {
        fd: libc::c_int,
        wd: libc::c_int,
    },
    MigratePages {
        pid: libc::pid_t,
        maxnode: libc::c_ulong,
        from: ConstPtr<libc::c_ulong>,
        to: ConstPtr<libc::c_ulong>,
    },
    Openat {
        dfd: libc::c_int,
        filename: ConstPtr<libc::c_char>,
        flags: libc::c_int,
        mode: libc::mode_t,
    },
    Mkdirat {
        dfd: libc::c_int,
        pathname: ConstPtr<libc::c_char>,
        mode: libc::mode_t,
    },
    Mknodat {
        dfd: libc::c_int,
        filename: ConstPtr<libc::c_char>,
        mode: libc::mode_t,
        dev: libc::c_uint,
    },
    Fchownat {
        dfd: libc::c_int,
        filename: ConstPtr<libc::c_char>,
        user: libc::uid_t,
        group: libc::gid_t,
        flag: libc::c_int,
    },
    Futimesat {
        dfd: libc::c_int,
        filename: ConstPtr<libc::c_char>,
        utimes: ConstPtr<libc::timeval>,
    },
    Newfstatat {
        dfd: libc::c_int,
        filename: ConstPtr<libc::c_char>,
        statbuf: Ptr<libc::stat>,
        flag: libc::c_int,
    },
    Unlinkat {
        dfd: libc::c_int,
        pathname: ConstPtr<libc::c_char>,
        flag: libc::c_int,
    },
    Renameat {
        olddfd: libc::c_int,
        oldname: ConstPtr<libc::c_char>,
        newdfd: libc::c_int,
        newname: ConstPtr<libc::c_char>,
    },
    Linkat {
        olddfd: libc::c_int,
        oldname: ConstPtr<libc::c_char>,
        newdfd: libc::c_int,
        newname: ConstPtr<libc::c_char>,
        flags: libc::c_int,
    },
    Symlinkat {
        oldname: ConstPtr<libc::c_char>,
        newdfd: libc::c_int,
        newname: ConstPtr<libc::c_char>,
    },
    Readlinkat {
        dfd: libc::c_int,
        path: ConstPtr<libc::c_char>,
        buf: Ptr<libc::c_char>,
        bufsiz: libc::c_int,
    },
    Fchmodat {
        dfd: libc::c_int,
        filename: ConstPtr<libc::c_char>,
        mode: libc::mode_t,
    },
    Faccessat {
        dfd: libc::c_int,
        filename: ConstPtr<libc::c_char>,
        mode: libc::c_int,
    },
    Pselect6 {
        n: libc::c_int,
        inp: Ptr<libc::fd_set>,
        outp: Ptr<libc::fd_set>,
        exp: Ptr<libc::fd_set>,
        tsp: Ptr<libc::timespec>,
        sig: Ptr<libc::c_void>,
    },
    Ppoll {
        fds: Ptr<libc::pollfd>,
        nfds: libc::c_uint,
        tsp: ConstPtr<libc::timespec>,
        sset: ConstPtr<libc::sigset_t>,
        sigsetsize: libc::size_t,
    },
    Unshare {
        unshare_flags: libc::c_ulong,
    },
    SetRobustList {
        head: Ptr<RobustListHead>,
        len: libc::size_t,
    },
    GetRobustList {
        pid: libc::c_int,
        head_ptr: Ptr<Ptr<RobustListHead>>,
        len_ptr: Ptr<libc::size_t>,
    },
    Splice {
        fd_in: libc::c_int,
        off_in: Ptr<libc::loff_t>,
        fd_out: libc::c_int,
        off_out: Ptr<libc::loff_t>,
        len: libc::size_t,
        flags: libc::c_uint,
    },
    Tee {
        fdin: libc::c_int,
        fdout: libc::c_int,
        len: libc::size_t,
        flags: libc::c_uint,
    },
    SyncFileRange {
        fd: libc::c_int,
        offset: libc::loff_t,
        nbytes: libc::loff_t,
        flags: libc::c_uint,
    },
    Vmsplice {
        fd: libc::c_int,
        iov: ConstPtr<libc::iovec>,
        nr_segs: libc::c_ulong,
        flags: libc::c_uint,
    },
    MovePages {
        pid: libc::pid_t,
        nr_pages: libc::c_ulong,
        pages: Ptr<ConstPtr<libc::c_void>>,
        nodes: ConstPtr<libc::c_int>,
        status: Ptr<libc::c_int>,
        flags: libc::c_int,
    },
    Utimensat {
        dfd: libc::c_int,
        filename: ConstPtr<libc::c_char>,
        utimes: ConstPtr<libc::timespec>,
        flags: libc::c_int,
    },
    EpollPwait {
        epfd: libc::c_int,
        events: Ptr<libc::epoll_event>,
        maxevents: libc::c_int,
        timeout: libc::c_int,
        sigmask: ConstPtr<libc::sigset_t>,
        sigsetsize: libc::size_t,
    },
    Signalfd {
        ufd: libc::c_int,
        user_mask: Ptr<libc::sigset_t>,
        sizemask: libc::size_t,
    },
    TimerfdCreate {
        clockid: libc::c_int,
        flags: libc::c_int,
    },
    Eventfd {
        count: libc::c_uint,
    },
    Fallocate {
        fd: libc::c_int,
        mode: libc::c_int,
        offset: libc::loff_t,
        len: libc::loff_t,
    },
    TimerfdSettime {
        ufd: libc::c_int,
        flags: libc::c_int,
        utmr: ConstPtr<libc::itimerspec>,
        otmr: Ptr<libc::itimerspec>,
    },
    TimerfdGettime {
        ufd: libc::c_int,
        otmr: Ptr<libc::itimerspec>,
    },
    Accept4 {
        fd: libc::c_int,
        addr: Ptr<libc::sockaddr>,
        len: Ptr<libc::socklen_t>,
        flags: libc::c_int,
    },
    Signalfd4 {
        ufd: libc::c_int,
        user_mask: Ptr<libc::sigset_t>,
        sizemask: libc::size_t,
        flags: libc::c_int,
    },
    Eventfd2 {
        count: libc::c_uint,
        flags: libc::c_int,
    },
    EpollCreate1 {
        flags: libc::c_int,
    },
    Dup3 {
        oldfd: libc::c_uint,
        newfd: libc::c_uint,
        flags: libc::c_int,
    },
    Pipe2 {
        fildes: Ptr<libc::c_int>,
        flags: libc::c_int,
    },
    InotifyInit1 {
        flags: libc::c_int,
    },
    Preadv {
        fd: libc::c_ulong,
        vec: ConstPtr<libc::iovec>,
        vlen: libc::c_ulong,
        pos_l: libc::c_ulong,
        pos_h: libc::c_ulong,
    },
    Pwritev {
        fd: libc::c_ulong,
        vec: ConstPtr<libc::iovec>,
        vlen: libc::c_ulong,
        pos_l: libc::c_ulong,
        pos_h: libc::c_ulong,
    },
    RtTgsigqueueinfo {
        tgid: libc::pid_t,
        pid: libc::pid_t,
        sig: libc::c_int,
        uinfo: Ptr<libc::siginfo_t>,
    },
    PerfEventOpen {
        attr_uptr: Ptr<PerfEventAttr>,
        pid: libc::pid_t,
        cpu: libc::c_int,
        group_fd: libc::c_int,
        flags: libc::c_ulong,
    },
    Recvmmsg {
        fd: libc::c_int,
        msg: Ptr<Mmsghdr>,
        vlen: libc::c_uint,
        flags: libc::c_uint,
        timeout: Ptr<libc::timespec>,
    },
    FanotifyInit {
        flags: libc::c_uint,
        event_f_flags: libc::c_uint,
    },
    FanotifyMark {
        fanotify_fd: libc::c_int,
        flags: libc::c_uint,
        mask: u64,
        fd: libc::c_int,
        pathname: ConstPtr<libc::c_char>,
    },
    Prlimit64 {
        pid: libc::pid_t,
        resource: libc::c_uint,
        new_rlim: ConstPtr<Rlimit64>,
        old_rlim: Ptr<Rlimit64>,
    },
    NameToHandleAt {
        dfd: libc::c_int,
        name: ConstPtr<libc::c_char>,
        handle: Ptr<FileHandle>,
        mnt_id: Ptr<libc::c_int>,
        flag: libc::c_int,
    },
    OpenByHandleAt {
        mountdirfd: libc::c_int,
        handle: Ptr<FileHandle>,
        flags: libc::c_int,
    },
    ClockAdjtime {
        which_clock: libc::clockid_t,
        tx: Ptr<libc::timex>,
    },
    Syncfs {
        fd: libc::c_int,
    },
    Sendmmsg {
        fd: libc::c_int,
        msg: Ptr<Mmsghdr>,
        vlen: libc::c_uint,
        flags: libc::c_uint,
    },
    Setns {
        fd: libc::c_int,
        nstype: libc::c_int,
    },
    Getcpu {
        cpu: Ptr<libc::c_uint>,
        node: Ptr<libc::c_uint>,
        cache: Ptr<GetcpuCache>,
    },
    ProcessVmReadv {
        pid: libc::pid_t,
        lvec: ConstPtr<libc::iovec>,
        liovcnt: libc::c_ulong,
        rvec: ConstPtr<libc::iovec>,
        riovcnt: libc::c_ulong,
        flags: libc::c_ulong,
    },
    ProcessVmWritev {
        pid: libc::pid_t,
        lvec: ConstPtr<libc::iovec>,
        liovcnt: libc::c_ulong,
        rvec: ConstPtr<libc::iovec>,
        riovcnt: libc::c_ulong,
        flags: libc::c_ulong,
    },
    Kcmp {
        pid1: libc::pid_t,
        pid2: libc::pid_t,
        ty: libc::c_int,
        idx1: libc::c_ulong,
        idx2: libc::c_ulong,
    },
    FinitModule {
        fd: libc::c_int,
        uargs: ConstPtr<libc::c_char>,
        flags: libc::c_int,
    },
    SchedSetattr {
        pid: libc::pid_t,
        attr: Ptr<SchedAttr>,
        flags: libc::c_uint,
    },
    SchedGetattr {
        pid: libc::pid_t,
        attr: Ptr<SchedAttr>,
        size: libc::c_uint,
        flags: libc::c_uint,
    },
    Renameat2 {
        olddfd: libc::c_int,
        oldname: ConstPtr<libc::c_char>,
        newdfd: libc::c_int,
        newname: ConstPtr<libc::c_char>,
        flags: libc::c_uint,
    },
    Seccomp {
        op: libc::c_uint,
        flags: libc::c_uint,
        uargs: Ptr<libc::c_void>,
    },
    Getrandom {
        buf: Ptr<libc::c_char>,
        count: libc::size_t,
        flags: libc::c_uint,
    },
    MemfdCreate {
        uname_ptr: ConstPtr<libc::c_char>,
        flags: libc::c_uint,
    },
    KexecFileLoad {
        kernel_fd: libc::c_int,
        initrd_fd: libc::c_int,
        cmdline_len: libc::c_ulong,
        cmdline_ptr: ConstPtr<libc::c_char>,
        flags: libc::c_ulong,
    },
    Bpf {
        cmd: libc::c_int,
        attr: Ptr<BpfAttr>,
        size: libc::c_uint,
    },
    Execveat {
        dfd: libc::c_int,
        filename: ConstPtr<libc::c_char>,
        argv: ConstPtr<ConstPtr<libc::c_char>>,
        envp: ConstPtr<ConstPtr<libc::c_char>>,
        flags: libc::c_int,
    },
    Userfaultfd {
        flags: libc::c_int,
    },
    Membarrier {
        cmd: libc::c_int,
        flags: libc::c_uint,
    },
    Mlock2 {
        start: libc::c_ulong,
        len: libc::size_t,
        flags: libc::c_int,
    },
    CopyFileRange {
        fd_in: libc::c_int,
        off_in: Ptr<libc::loff_t>,
        fd_out: libc::c_int,
        off_out: Ptr<libc::loff_t>,
        len: libc::size_t,
        flags: libc::c_uint,
    },
    Preadv2 {
        fd: libc::c_ulong,
        vec: ConstPtr<libc::iovec>,
        vlen: libc::c_ulong,
        pos_l: libc::c_ulong,
        pos_h: libc::c_ulong,
        flags: libc::c_int,
    },
    Pwritev2 {
        fd: libc::c_ulong,
        vec: ConstPtr<libc::iovec>,
        vlen: libc::c_ulong,
        pos_l: libc::c_ulong,
        pos_h: libc::c_ulong,
        flags: libc::c_int,
    },
    PkeyMprotect {
        start: libc::c_ulong,
        len: libc::size_t,
        prot: libc::c_ulong,
        pkey: libc::c_int,
    },
    PkeyAlloc {
        flags: libc::c_ulong,
        init_val: libc::c_ulong,
    },
    PkeyFree {
        pkey: libc::c_int,
    },
    Statx {
        dfd: libc::c_int,
        path: ConstPtr<libc::c_char>,
        flags: libc::c_uint,
        mask: libc::c_uint,
        buffer: Ptr<Statx>,
    },
    Rseq {
        rseq: Ptr<Rseq>,
        rseq_len: u32,
        flags: libc::c_int,
        sig: u32,
    },
    PidfdSendSignal {
        pidfd: libc::c_int,
        sig: libc::c_int,
        info: Ptr<libc::siginfo_t>,
        flags: libc::c_uint,
    },
    IoUringSetup {
        entries: u32,
        p: Ptr<IoUringParams>,
    },
    IoUringEnter {
        fd: libc::c_uint,
        to_submit: u32,
        min_complete: u32,
        flags: u32,
        argp: ConstPtr<libc::c_void>,
        argsz: libc::size_t,
    },
    IoUringRegister {
        fd: libc::c_uint,
        op: libc::c_uint,
        arg: Ptr<libc::c_void>,
        nr_args: libc::c_uint,
    },
    OpenTree {
        dfd: libc::c_int,
        path: ConstPtr<libc::c_char>,
        flags: libc::c_uint,
    },
    MoveMount {
        from_dfd: libc::c_int,
        from_path: ConstPtr<libc::c_char>,
        to_dfd: libc::c_int,
        to_path: ConstPtr<libc::c_char>,
        ms_flags: libc::c_uint,
    },
    Fsopen {
        fs_name: ConstPtr<libc::c_char>,
        flags: libc::c_uint,
    },
    Fsconfig {
        fs_fd: libc::c_int,
        cmd: libc::c_uint,
        key: ConstPtr<libc::c_char>,
        value: ConstPtr<libc::c_void>,
        aux: libc::c_int,
    },
    Fsmount {
        fs_fd: libc::c_int,
        flags: libc::c_uint,
        ms_flags: libc::c_uint,
    },
    Fspick {
        dfd: libc::c_int,
        path: ConstPtr<libc::c_char>,
        flags: libc::c_uint,
    },
    PidfdOpen {
        pid: libc::pid_t,
        flags: libc::c_uint,
    },
    Clone3 {
        uargs: Ptr<CloneArgs>,
        size: libc::size_t,
    },
    CloseRange {
        fd: libc::c_uint,
        max_fd: libc::c_uint,
        flags: libc::c_uint,
    },
    Openat2 {
        dfd: libc::c_int,
        filename: ConstPtr<libc::c_char>,
        how: Ptr<OpenHow>,
        size: libc::size_t,
    },
    PidfdGetfd {
        pidfd: libc::c_int,
        fd: libc::c_int,
        flags: libc::c_uint,
    },
    Faccessat2 {
        dfd: libc::c_int,
        filename: ConstPtr<libc::c_char>,
        mode: libc::c_int,
        flags: libc::c_int,
    },
    ProcessMadvise {
        pidfd: libc::c_int,
        vec: ConstPtr<libc::iovec>,
        vlen: libc::size_t,
        behavior: libc::c_int,
        flags: libc::c_uint,
    },
    EpollPwait2 {
        epfd: libc::c_int,
        events: Ptr<libc::epoll_event>,
        maxevents: libc::c_int,
        timeout: ConstPtr<libc::timespec>,
        sigmask: ConstPtr<libc::sigset_t>,
        sigsetsize: libc::size_t,
    },
    MountSetattr {
        dfd: libc::c_int,
        path: ConstPtr<libc::c_char>,
        flags: libc::c_uint,
        uattr: Ptr<MountAttr>,
        usize: libc::size_t,
    },
    QuotactlFd {
        fd: libc::c_uint,
        cmd: libc::c_uint,
        id: libc::c_int,
        addr: Ptr<libc::c_void>,
    },
    LandlockCreateRuleset {
        attr: ConstPtr<LandlockRulesetAttr>,
        size: libc::size_t,
        flags: u32,
    },
    LandlockAddRule {
        ruleset_fd: libc::c_int,
        rule_type: libc::c_int,
        rule_attr: ConstPtr<LandlockRule>,
        flags: u32,
    },
    LandlockRestrictSelf {
        ruleset_fd: libc::c_int,
        flags: u32,
    },
    MemfdSecret {
        flags: libc::c_uint,
    },
    ProcessMrelease {
        pidfd: libc::c_int,
        flags: libc::c_uint,
    },
    FutexWaitv {
        waiters: Ptr<FutexWaitv>,
        nr_futexes: libc::c_uint,
        flags: libc::c_uint,
        timeout: Ptr<libc::timespec>,
        clockid: libc::clockid_t,
    },
    SetMempolicyHomeNode {
        start: libc::c_ulong,
        len: libc::c_ulong,
        home_node: libc::c_ulong,
        flags: libc::c_ulong,
    },*/
}

impl Syscall {
    pub fn encode(&self) -> Vec<u8> {
        bincode::encode_to_vec(self, crate::CONFIG).unwrap()
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if let Ok((decoded, _)) = bincode::decode_from_slice(&bytes[..], crate::CONFIG) {
            Some(decoded)
        } else {
            None
        }
    }
}

// impl Debug for Syscall {
//     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//         unsafe {
//             match self {
//                 Self::Read { fd, buf, count } => Ok(()), //f.write_str(&String::from_utf8_lossy(
//                 //     &crate::kern_buffers::read(
//                 //         *fd,
//                 //         buf.get_location() as *mut libc::c_char,
//                 //         *count,
//                 //     )
//                 //     .unwrap(),
//                 // )),
//                 Self::Write { fd, buf, count } => {
//                     // let a = unsafe {
//                     //      transmute::<libc::c_char, *const String>(buf.get_location())
//                     // };

//                     get_buffer_from_kernel();

//                     let data = crate::kern_buffers::printstrn(buf.get_location(), *count, false);

//                     f.write_str(format!("Write: {}", data).as_str())?;

//                     // f.write_str(a);

//                     Ok(())
//                 }
//                 Self::Unimplemented => write!(f, "Unimplemented"),
//             }
//         }
//     }
// }
