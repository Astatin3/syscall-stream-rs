use std::mem::transmute;

use crate::*;

impl Syscall {
    /// Constructs a `Syscall` enum variant from a syscall number and an array of 6 arguments.
    ///
    /// The `args` array corresponds to the values in the registers `rdi`, `rsi`,
    /// `rdx`, `r10`, `r8`, and `r9` at the time of the syscall.
    ///
    /// Returns an `Err` if the syscall number is unknown.
    pub fn from_syscall(
        num: libc::c_long,
        args: [libc::c_ulong; 6],
    ) -> Result<Syscall, &'static str> {
        let s = match num {
            libc::SYS_read => Syscall::Read {
                fd: args[0] as libc::c_uint,
                buf: Buf::<libc::c_char>::new(args[1]),
                len: args[2] as libc::size_t,
            },
            libc::SYS_write => Syscall::Write {
                fd: args[0] as libc::c_uint,
                buf: Buf::<libc::c_char>::new(args[1]),
                len: args[2] as libc::size_t,
            },

            libc::SYS_open => Syscall::Open {
                path: StrRef::new(args[0]),
                flags: args[1] as libc::c_int,
                mode: args[2] as libc::c_int,
            },
            libc::SYS_close => Syscall::Close {
                fd: args[0] as libc::c_uint,
            },
            libc::SYS_stat => Syscall::Stat {
                path: StrRef::new(args[0]),
                statbuf: Ptr::new(args[1]),
            },
            // libc::SYS_fstat => Syscall::Fstat {
            //     fd: args[0] as libc::c_uint,
            //     statbuf: Ptr::new(args[1]),
            // },
            //     libc::SYS_lstat => Syscall::Lstat {
            //         path: args[0] as ConstPtr<libc::c_char>,
            //         statbuf: args[1] as Ptr<libc::stat>,
            //     },
            //     libc::SYS_poll => Syscall::Poll {
            //         fds: args[0] as Ptr<libc::pollfd>,
            //         nfds: args[1] as libc::c_uint,
            //         timeout: args[2] as libc::c_int,
            //     },
            //     libc::SYS_lseek => Syscall::Lseek {
            //         fd: args[0] as libc::c_uint,
            //         offset: args[1] as libc::off_t,
            //         whence: args[2] as libc::c_uint,
            //     },
            libc::SYS_mmap => Syscall::Mmap {
                addr: PtrVoid(args[0]),
                len: args[1] as libc::size_t,
                prot: args[2] as libc::c_int,
                flags: args[3] as libc::c_int,
                fd: args[4] as libc::c_int,
                offset: args[5] as libc::off_t,
            },
            //     libc::SYS_mprotect => Syscall::Mprotect {
            //         addr: args[0] as Ptr<libc::c_void>,
            //         len: args[1] as libc::size_t,
            //         prot: args[2] as libc::c_int,
            //     },
            //     libc::SYS_munmap => Syscall::Munmap {
            //         addr: args[0] as Ptr<libc::c_void>,
            //         len: args[1] as libc::size_t,
            //     },
            //     libc::SYS_brk => Syscall::Brk {
            //         addr: args[0] as Ptr<libc::c_void>,
            //     },
            //     libc::SYS_rt_sigaction => Syscall::RtSigaction {
            //         sig: args[0] as libc::c_int,
            //         act: args[1] as ConstPtr<libc::sigaction>,
            //         oldact: args[2] as Ptr<libc::sigaction>,
            //         sigsetsize: args[3] as libc::size_t,
            //     },
            //     libc::SYS_rt_sigprocmask => Syscall::RtSigprocmask {
            //         how: args[0] as libc::c_int,
            //         set: args[1] as Ptr<libc::sigset_t>,
            //         oldset: args[2] as Ptr<libc::sigset_t>,
            //         sigsetsize: args[3] as libc::size_t,
            //     },
            //     15 => Syscall::RtSigreturn, // SYS_rt_sigreturn is often not in libc crates
            //     libc::SYS_ioctl => Syscall::Ioctl {
            //         fd: args[0] as libc::c_uint,
            //         cmd: args[1] as libc::c_ulong,
            //         arg: args[2] as libc::c_ulong,
            //     },
            //     libc::SYS_pread64 => Syscall::Pread64 {
            //         fd: args[0] as libc::c_uint,
            //         buf: args[1] as Ptr<libc::c_void>,
            //         count: args[2] as libc::size_t,
            //         pos: args[3] as libc::loff_t,
            //     },
            //     libc::SYS_pwrite64 => Syscall::Pwrite64 {
            //         fd: args[0] as libc::c_uint,
            //         buf: args[1] as ConstPtr<libc::c_void>,
            //         count: args[2] as libc::size_t,
            //         pos: args[3] as libc::loff_t,
            //     },
            //     libc::SYS_readv => Syscall::Readv {
            //         fd: args[0] as libc::c_ulong,
            //         vec: args[1] as ConstPtr<libc::iovec>,
            //         vlen: args[2] as libc::c_ulong,
            //     },
            //     libc::SYS_writev => Syscall::Writev {
            //         fd: args[0] as libc::c_ulong,
            //         vec: args[1] as ConstPtr<libc::iovec>,
            //         vlen: args[2] as libc::c_ulong,
            //     },
            //     libc::SYS_access => Syscall::Access {
            //         filename: args[0] as ConstPtr<libc::c_char>,
            //         mode: args[1] as libc::c_int,
            //     },
            //     libc::SYS_pipe => Syscall::Pipe {
            //         fildes: args[0] as Ptr<libc::c_int>,
            //     },
            //     libc::SYS_select => Syscall::Select {
            //         n: args[0] as libc::c_int,
            //         inp: args[1] as Ptr<libc::fd_set>,
            //         outp: args[2] as Ptr<libc::fd_set>,
            //         exp: args[3] as Ptr<libc::fd_set>,
            //         tvp: args[4] as Ptr<libc::timeval>,
            //     },
            //     libc::SYS_sched_yield => Syscall::SchedYield,
            //     libc::SYS_mremap => Syscall::Mremap {
            //         old_addr: args[0] as Ptr<libc::c_void>,
            //         old_size: args[1] as libc::size_t,
            //         new_size: args[2] as libc::size_t,
            //         flags: args[3] as libc::c_int,
            //         new_addr: args[4] as Ptr<libc::c_void>,
            //     },
            //     libc::SYS_msync => Syscall::Msync {
            //         start: args[0] as Ptr<libc::c_void>,
            //         len: args[1] as libc::size_t,
            //         flags: args[2] as libc::c_int,
            //     },
            //     libc::SYS_mincore => Syscall::Mincore {
            //         start: args[0] as Ptr<libc::c_void>,
            //         len: args[1] as libc::size_t,
            //         vec: args[2] as Ptr<libc::c_uchar>,
            //     },
            //     libc::SYS_madvise => Syscall::Madvise {
            //         start: args[0] as Ptr<libc::c_void>,
            //         len: args[1] as libc::size_t,
            //         behavior: args[2] as libc::c_int,
            //     },
            //     libc::SYS_shmget => Syscall::Shmget {
            //         key: args[0] as libc::key_t,
            //         size: args[1] as libc::size_t,
            //         shmflg: args[2] as libc::c_int,
            //     },
            //     libc::SYS_shmat => Syscall::Shmat {
            //         shmid: args[0] as libc::c_int,
            //         shmaddr: args[1] as ConstPtr<libc::c_void>,
            //         shmflg: args[2] as libc::c_int,
            //     },
            //     libc::SYS_shmctl => Syscall::Shmctl {
            //         shmid: args[0] as libc::c_int,
            //         cmd: args[1] as libc::c_int,
            //         buf: args[2] as Ptr<libc::shmid_ds>,
            //     },
            //     libc::SYS_dup => Syscall::Dup {
            //         fildes: args[0] as libc::c_uint,
            //     },
            //     libc::SYS_dup2 => Syscall::Dup2 {
            //         oldfd: args[0] as libc::c_uint,
            //         newfd: args[1] as libc::c_uint,
            //     },
            //     libc::SYS_pause => Syscall::Pause,
            //     libc::SYS_nanosleep => Syscall::Nanosleep {
            //         rqtp: args[0] as ConstPtr<libc::timespec>,
            //         rmtp: args[1] as Ptr<libc::timespec>,
            //     },
            //     libc::SYS_getitimer => Syscall::Getitimer {
            //         which: args[0] as libc::c_int,
            //         value: args[1] as Ptr<libc::itimerval>,
            //     },
            //     libc::SYS_alarm => Syscall::Alarm {
            //         seconds: args[0] as libc::c_uint,
            //     },
            //     libc::SYS_setitimer => Syscall::Setitimer {
            //         which: args[0] as libc::c_int,
            //         value: args[1] as ConstPtr<libc::itimerval>,
            //         ovalue: args[2] as Ptr<libc::itimerval>,
            //     },
            //     libc::SYS_getpid => Syscall::Getpid,
            //     libc::SYS_sendfile => Syscall::Sendfile {
            //         out_fd: args[0] as libc::c_int,
            //         in_fd: args[1] as libc::c_int,
            //         offset: args[2] as Ptr<libc::off_t>,
            //         count: args[3] as libc::size_t,
            //     },
            //     libc::SYS_socket => Syscall::Socket {
            //         domain: args[0] as libc::c_int,
            //         ty: args[1] as libc::c_int,
            //         protocol: args[2] as libc::c_int,
            //     },
            //     libc::SYS_connect => Syscall::Connect {
            //         fd: args[0] as libc::c_int,
            //         addr: args[1] as ConstPtr<libc::sockaddr>,
            //         len: args[2] as libc::socklen_t,
            //     },
            //     libc::SYS_accept => Syscall::Accept {
            //         fd: args[0] as libc::c_int,
            //         addr: args[1] as Ptr<libc::sockaddr>,
            //         len: args[2] as Ptr<libc::socklen_t>,
            //     },
            //     libc::SYS_sendto => Syscall::Sendto {
            //         fd: args[0] as libc::c_int,
            //         buf: args[1] as ConstPtr<libc::c_void>,
            //         len: args[2] as libc::size_t,
            //         flags: args[3] as libc::c_int,
            //         addr: args[4] as ConstPtr<libc::sockaddr>,
            //         addr_len: args[5] as libc::socklen_t,
            //     },
            //     libc::SYS_recvfrom => Syscall::Recvfrom {
            //         fd: args[0] as libc::c_int,
            //         buf: args[1] as Ptr<libc::c_void>,
            //         len: args[2] as libc::size_t,
            //         flags: args[3] as libc::c_int,
            //         addr: args[4] as Ptr<libc::sockaddr>,
            //         addr_len: args[5] as Ptr<libc::socklen_t>,
            //     },
            //     libc::SYS_sendmsg => Syscall::Sendmsg {
            //         fd: args[0] as libc::c_int,
            //         msg: args[1] as ConstPtr<libc::msghdr>,
            //         flags: args[2] as libc::c_int,
            //     },
            //     libc::SYS_recvmsg => Syscall::Recvmsg {
            //         fd: args[0] as libc::c_int,
            //         msg: args[1] as Ptr<libc::msghdr>,
            //         flags: args[2] as libc::c_int,
            //     },
            //     libc::SYS_shutdown => Syscall::Shutdown {
            //         fd: args[0] as libc::c_int,
            //         how: args[1] as libc::c_int,
            //     },
            //     libc::SYS_bind => Syscall::Bind {
            //         fd: args[0] as libc::c_int,
            //         addr: args[1] as ConstPtr<libc::sockaddr>,
            //         len: args[2] as libc::socklen_t,
            //     },
            //     libc::SYS_listen => Syscall::Listen {
            //         fd: args[0] as libc::c_int,
            //         backlog: args[1] as libc::c_int,
            //     },
            //     libc::SYS_getsockname => Syscall::Getsockname {
            //         fd: args[0] as libc::c_int,
            //         addr: args[1] as Ptr<libc::sockaddr>,
            //         len: args[2] as Ptr<libc::socklen_t>,
            //     },
            //     libc::SYS_getpeername => Syscall::Getpeername {
            //         fd: args[0] as libc::c_int,
            //         addr: args[1] as Ptr<libc::sockaddr>,
            //         len: args[2] as Ptr<libc::socklen_t>,
            //     },
            //     libc::SYS_socketpair => Syscall::Socketpair {
            //         domain: args[0] as libc::c_int,
            //         ty: args[1] as libc::c_int,
            //         protocol: args[2] as libc::c_int,
            //         fds: args[3] as Ptr<libc::c_int>,
            //     },
            //     libc::SYS_setsockopt => Syscall::Setsockopt {
            //         fd: args[0] as libc::c_int,
            //         level: args[1] as libc::c_int,
            //         optname: args[2] as libc::c_int,
            //         optval: args[3] as ConstPtr<libc::c_void>,
            //         optlen: args[4] as libc::socklen_t,
            //     },
            //     libc::SYS_getsockopt => Syscall::Getsockopt {
            //         fd: args[0] as libc::c_int,
            //         level: args[1] as libc::c_int,
            //         optname: args[2] as libc::c_int,
            //         optval: args[3] as Ptr<libc::c_void>,
            //         optlen: args[4] as Ptr<libc::socklen_t>,
            //     },
            //     libc::SYS_clone => Syscall::Clone {
            //         flags: args[0] as libc::c_ulong,
            //         stack: args[1] as Ptr<libc::c_void>,
            //         parent_tid: args[2] as Ptr<libc::c_int>,
            //         child_tid: args[3] as Ptr<libc::c_int>,
            //         tls: args[4] as libc::c_ulong,
            //     },
            //     libc::SYS_fork => Syscall::Fork,
            //     libc::SYS_vfork => Syscall::Vfork,
            //     libc::SYS_execve => Syscall::Execve {
            //         filename: args[0] as ConstPtr<libc::c_char>,
            //         argv: args[1] as ConstPtr<ConstPtr<libc::c_char>>,
            //         envp: args[2] as ConstPtr<ConstPtr<libc::c_char>>,
            //     },
            //     libc::SYS_exit => Syscall::Exit {
            //         error_code: args[0] as libc::c_int,
            //     },
            //     libc::SYS_wait4 => Syscall::Wait4 {
            //         pid: args[0] as libc::pid_t,
            //         stat_addr: args[1] as Ptr<libc::c_int>,
            //         options: args[2] as libc::c_int,
            //         ru: args[3] as Ptr<libc::rusage>,
            //     },
            //     libc::SYS_kill => Syscall::Kill {
            //         pid: args[0] as libc::pid_t,
            //         sig: args[1] as libc::c_int,
            //     },
            //     libc::SYS_uname => Syscall::Uname {
            //         name: args[0] as Ptr<libc::utsname>,
            //     },
            //     libc::SYS_semget => Syscall::Semget {
            //         key: args[0] as libc::key_t,
            //         nsems: args[1] as libc::c_int,
            //         semflg: args[2] as libc::c_int,
            //     },
            //     libc::SYS_semop => Syscall::Semop {
            //         semid: args[0] as libc::c_int,
            //         sops: args[1] as Ptr<libc::sembuf>,
            //         nsops: args[2] as libc::size_t,
            //     },
            //     libc::SYS_semctl => Syscall::Semctl {
            //         semid: args[0] as libc::c_int,
            //         semnum: args[1] as libc::c_int,
            //         cmd: args[2] as libc::c_int,
            //         arg: args[3] as libc::c_ulong,
            //     },
            //     libc::SYS_shmdt => Syscall::Shmdt {
            //         shmaddr: args[0] as ConstPtr<libc::c_void>,
            //     },
            //     libc::SYS_msgget => Syscall::Msgget {
            //         key: args[0] as libc::key_t,
            //         msgflg: args[1] as libc::c_int,
            //     },
            //     libc::SYS_msgsnd => Syscall::Msgsnd {
            //         msqid: args[0] as libc::c_int,
            //         msgp: args[1] as ConstPtr<libc::c_void>,
            //         msgsz: args[2] as libc::size_t,
            //         msgflg: args[3] as libc::c_int,
            //     },
            //     libc::SYS_msgrcv => Syscall::Msgrcv {
            //         msqid: args[0] as libc::c_int,
            //         msgp: args[1] as Ptr<libc::c_void>,
            //         msgsz: args[2] as libc::size_t,
            //         msgtyp: args[3] as libc::c_long,
            //         msgflg: args[4] as libc::c_int,
            //     },
            //     libc::SYS_msgctl => Syscall::Msgctl {
            //         msqid: args[0] as libc::c_int,
            //         cmd: args[1] as libc::c_int,
            //         buf: args[2] as Ptr<libc::msqid_ds>,
            //     },
            //     libc::SYS_fcntl => Syscall::Fcntl {
            //         fd: args[0] as libc::c_uint,
            //         cmd: args[1] as libc::c_uint,
            //         arg: args[2] as libc::c_ulong,
            //     },
            //     libc::SYS_flock => Syscall::Flock {
            //         fd: args[0] as libc::c_uint,
            //         cmd: args[1] as libc::c_uint,
            //     },
            //     libc::SYS_fsync => Syscall::Fsync {
            //         fd: args[0] as libc::c_uint,
            //     },
            //     libc::SYS_fdatasync => Syscall::Fdatasync {
            //         fd: args[0] as libc::c_uint,
            //     },
            //     libc::SYS_truncate => Syscall::Truncate {
            //         path: args[0] as ConstPtr<libc::c_char>,
            //         length: args[1] as libc::c_long,
            //     },
            //     libc::SYS_ftruncate => Syscall::Ftruncate {
            //         fd: args[0] as libc::c_uint,
            //         length: args[1] as libc::c_long,
            //     },
            //     libc::SYS_getdents => Syscall::Getdents {
            //         fd: args[0] as libc::c_uint,
            //         dirent: args[1] as Ptr<libc::c_void>,
            //         count: args[2] as libc::c_uint,
            //     },
            //     libc::SYS_getcwd => Syscall::Getcwd {
            //         buf: args[0] as Ptr<libc::c_char>,
            //         size: args[1] as libc::c_ulong,
            //     },
            //     libc::SYS_chdir => Syscall::Chdir {
            //         filename: args[0] as ConstPtr<libc::c_char>,
            //     },
            //     libc::SYS_fchdir => Syscall::Fchdir {
            //         fd: args[0] as libc::c_uint,
            //     },
            //     libc::SYS_rename => Syscall::Rename {
            //         oldname: args[0] as ConstPtr<libc::c_char>,
            //         newname: args[1] as ConstPtr<libc::c_char>,
            //     },
            //     libc::SYS_mkdir => Syscall::Mkdir {
            //         pathname: args[0] as ConstPtr<libc::c_char>,
            //         mode: args[1] as libc::mode_t,
            //     },
            //     libc::SYS_rmdir => Syscall::Rmdir {
            //         pathname: args[0] as ConstPtr<libc::c_char>,
            //     },
            //     libc::SYS_creat => Syscall::Creat {
            //         pathname: args[0] as ConstPtr<libc::c_char>,
            //         mode: args[1] as libc::mode_t,
            //     },
            //     libc::SYS_link => Syscall::Link {
            //         oldname: args[0] as ConstPtr<libc::c_char>,
            //         newname: args[1] as ConstPtr<libc::c_char>,
            //     },
            //     libc::SYS_unlink => Syscall::Unlink {
            //         pathname: args[0] as ConstPtr<libc::c_char>,
            //     },
            //     libc::SYS_symlink => Syscall::Symlink {
            //         old: args[0] as ConstPtr<libc::c_char>,
            //         new: args[1] as ConstPtr<libc::c_char>,
            //     },
            //     libc::SYS_readlink => Syscall::Readlink {
            //         path: args[0] as ConstPtr<libc::c_char>,
            //         buf: args[1] as Ptr<libc::c_char>,
            //         bufsiz: args[2] as libc::c_int,
            //     },
            //     libc::SYS_chmod => Syscall::Chmod {
            //         filename: args[0] as ConstPtr<libc::c_char>,
            //         mode: args[1] as libc::mode_t,
            //     },
            //     libc::SYS_fchmod => Syscall::Fchmod {
            //         fd: args[0] as libc::c_uint,
            //         mode: args[1] as libc::mode_t,
            //     },
            //     libc::SYS_chown => Syscall::Chown {
            //         filename: args[0] as ConstPtr<libc::c_char>,
            //         user: args[1] as libc::uid_t,
            //         group: args[2] as libc::gid_t,
            //     },
            //     libc::SYS_fchown => Syscall::Fchown {
            //         fd: args[0] as libc::c_uint,
            //         user: args[1] as libc::uid_t,
            //         group: args[2] as libc::gid_t,
            //     },
            //     libc::SYS_lchown => Syscall::Lchown {
            //         filename: args[0] as ConstPtr<libc::c_char>,
            //         user: args[1] as libc::uid_t,
            //         group: args[2] as libc::gid_t,
            //     },
            //     libc::SYS_umask => Syscall::Umask {
            //         mask: args[0] as libc::c_int,
            //     },
            //     libc::SYS_gettimeofday => Syscall::Gettimeofday {
            //         tv: args[0] as Ptr<libc::timeval>,
            //         tz: args[1] as Ptr<libc::timezone>,
            //     },
            //     libc::SYS_getrlimit => Syscall::Getrlimit {
            //         resource: args[0] as libc::c_int,
            //         rlim: args[1] as Ptr<libc::rlimit>,
            //     },
            //     libc::SYS_getrusage => Syscall::Getrusage {
            //         who: args[0] as libc::c_int,
            //         ru: args[1] as Ptr<libc::rusage>,
            //     },
            //     libc::SYS_sysinfo => Syscall::Sysinfo {
            //         info: args[0] as Ptr<libc::sysinfo>,
            //     },
            //     libc::SYS_times => Syscall::Times {
            //         tbuf: args[0] as Ptr<libc::tms>,
            //     },
            //     libc::SYS_ptrace => Syscall::Ptrace {
            //         request: args[0] as libc::c_long,
            //         pid: args[1] as libc::c_long,
            //         addr: args[2] as libc::c_ulong,
            //         data: args[3] as libc::c_ulong,
            //     },
            //     libc::SYS_getuid => Syscall::Getuid,
            //     libc::SYS_syslog => Syscall::Syslog {
            //         ty: args[0] as libc::c_int,
            //         buf: args[1] as Ptr<libc::c_char>,
            //         len: args[2] as libc::c_int,
            //     },
            //     libc::SYS_getgid => Syscall::Getgid,
            //     libc::SYS_setuid => Syscall::Setuid {
            //         uid: args[0] as libc::uid_t,
            //     },
            //     libc::SYS_setgid => Syscall::Setgid {
            //         gid: args[0] as libc::gid_t,
            //     },
            //     libc::SYS_geteuid => Syscall::Geteuid,
            //     libc::SYS_getegid => Syscall::Getegid,
            //     libc::SYS_setpgid => Syscall::Setpgid {
            //         pid: args[0] as libc::pid_t,
            //         pgid: args[1] as libc::pid_t,
            //     },
            //     libc::SYS_getppid => Syscall::Getppid,
            //     libc::SYS_getpgrp => Syscall::Getpgrp,
            //     libc::SYS_setsid => Syscall::Setsid,
            //     libc::SYS_setreuid => Syscall::Setreuid {
            //         ruid: args[0] as libc::uid_t,
            //         euid: args[1] as libc::uid_t,
            //     },
            //     libc::SYS_setregid => Syscall::Setregid {
            //         rgid: args[0] as libc::gid_t,
            //         egid: args[1] as libc::gid_t,
            //     },
            //     libc::SYS_getgroups => Syscall::Getgroups {
            //         gidsetsize: args[0] as libc::c_int,
            //         grouplist: args[1] as Ptr<libc::gid_t>,
            //     },
            //     libc::SYS_setgroups => Syscall::Setgroups {
            //         gidsetsize: args[0] as libc::c_int,
            //         grouplist: args[1] as ConstPtr<libc::gid_t>,
            //     },
            //     libc::SYS_setresuid => Syscall::Setresuid {
            //         ruid: args[0] as libc::uid_t,
            //         euid: args[1] as libc::uid_t,
            //         suid: args[2] as libc::uid_t,
            //     },
            //     libc::SYS_getresuid => Syscall::Getresuid {
            //         ruid: args[0] as Ptr<libc::uid_t>,
            //         euid: args[1] as Ptr<libc::uid_t>,
            //         suid: args[2] as Ptr<libc::uid_t>,
            //     },
            //     libc::SYS_setresgid => Syscall::Setresgid {
            //         rgid: args[0] as libc::gid_t,
            //         egid: args[1] as libc::gid_t,
            //         sgid: args[2] as libc::gid_t,
            //     },
            //     libc::SYS_getresgid => Syscall::Getresgid {
            //         rgid: args[0] as Ptr<libc::gid_t>,
            //         egid: args[1] as Ptr<libc::gid_t>,
            //         sgid: args[2] as Ptr<libc::gid_t>,
            //     },
            //     libc::SYS_getpgid => Syscall::Getpgid {
            //         pid: args[0] as libc::pid_t,
            //     },
            //     libc::SYS_setfsuid => Syscall::Setfsuid {
            //         uid: args[0] as libc::uid_t,
            //     },
            //     libc::SYS_setfsgid => Syscall::Setfsgid {
            //         gid: args[0] as libc::gid_t,
            //     },
            //     libc::SYS_getsid => Syscall::Getsid {
            //         pid: args[0] as libc::pid_t,
            //     },
            //     libc::SYS_capget => Syscall::Capget {
            //         header: args[0] as Ptr<CapUserHeaderT>,
            //         dataptr: args[1] as Ptr<CapUserDataT>,
            //     },
            //     libc::SYS_capset => Syscall::Capset {
            //         header: args[0] as Ptr<CapUserHeaderT>,
            //         data: args[1] as ConstPtr<CapUserDataT>,
            //     },
            //     libc::SYS_rt_sigpending => Syscall::RtSigpending {
            //         set: args[0] as Ptr<libc::sigset_t>,
            //         sigsetsize: args[1] as libc::size_t,
            //     },
            //     libc::SYS_rt_sigtimedwait => Syscall::RtSigtimedwait {
            //         uthese: args[0] as ConstPtr<libc::sigset_t>,
            //         uinfo: args[1] as Ptr<libc::siginfo_t>,
            //         uts: args[2] as ConstPtr<libc::timespec>,
            //         sigsetsize: args[3] as libc::size_t,
            //     },
            //     libc::SYS_rt_sigqueueinfo => Syscall::RtSigqueueinfo {
            //         pid: args[0] as libc::pid_t,
            //         sig: args[1] as libc::c_int,
            //         uinfo: args[2] as Ptr<libc::siginfo_t>,
            //     },
            //     libc::SYS_rt_sigsuspend => Syscall::RtSigsuspend {
            //         unewset: args[0] as Ptr<libc::sigset_t>,
            //         sigsetsize: args[1] as libc::size_t,
            //     },
            //     libc::SYS_sigaltstack => Syscall::Sigaltstack {
            //         uss: args[0] as ConstPtr<libc::stack_t>,
            //         uoss: args[1] as Ptr<libc::stack_t>,
            //     },
            //     libc::SYS_utime => Syscall::Utime {
            //         filename: args[0] as ConstPtr<libc::c_char>,
            //         times: args[1] as Ptr<libc::utimbuf>,
            //     },
            //     libc::SYS_mknod => Syscall::Mknod {
            //         filename: args[0] as ConstPtr<libc::c_char>,
            //         mode: args[1] as libc::mode_t,
            //         dev: args[2] as libc::c_uint,
            //     },
            //     libc::SYS_uselib => Syscall::Uselib {
            //         library: args[0] as ConstPtr<libc::c_char>,
            //     },
            //     libc::SYS_personality => Syscall::Personality {
            //         personality: args[0] as libc::c_uint,
            //     },
            //     libc::SYS_ustat => Syscall::Ustat {
            //         dev: args[0] as libc::c_uint,
            //         ubuf: args[1] as Ptr<libc::stat>,
            //     },
            //     libc::SYS_statfs => Syscall::Statfs {
            //         path: args[0] as ConstPtr<libc::c_char>,
            //         buf: args[1] as Ptr<libc::statfs>,
            //     },
            //     libc::SYS_fstatfs => Syscall::Fstatfs {
            //         fd: args[0] as libc::c_uint,
            //         buf: args[1] as Ptr<libc::statfs>,
            //     },
            //     libc::SYS_sysfs => Syscall::Sysfs {
            //         option: args[0] as libc::c_int,
            //         arg1: args[1] as libc::c_ulong,
            //         arg2: args[2] as libc::c_ulong,
            //     },
            //     libc::SYS_getpriority => Syscall::Getpriority {
            //         which: args[0] as libc::c_int,
            //         who: args[1] as libc::c_int,
            //     },
            //     libc::SYS_setpriority => Syscall::Setpriority {
            //         which: args[0] as libc::c_int,
            //         who: args[1] as libc::c_int,
            //         niceval: args[2] as libc::c_int,
            //     },
            //     libc::SYS_sched_setparam => Syscall::SchedSetparam {
            //         pid: args[0] as libc::pid_t,
            //         param: args[1] as ConstPtr<libc::sched_param>,
            //     },
            //     libc::SYS_sched_getparam => Syscall::SchedGetparam {
            //         pid: args[0] as libc::pid_t,
            //         param: args[1] as Ptr<libc::sched_param>,
            //     },
            //     libc::SYS_sched_setscheduler => Syscall::SchedSetscheduler {
            //         pid: args[0] as libc::pid_t,
            //         policy: args[1] as libc::c_int,
            //         param: args[2] as ConstPtr<libc::sched_param>,
            //     },
            //     libc::SYS_sched_getscheduler => Syscall::SchedGetscheduler {
            //         pid: args[0] as libc::pid_t,
            //     },
            //     libc::SYS_sched_get_priority_max => Syscall::SchedGetPriorityMax {
            //         policy: args[0] as libc::c_int,
            //     },
            //     libc::SYS_sched_get_priority_min => Syscall::SchedGetPriorityMin {
            //         policy: args[0] as libc::c_int,
            //     },
            //     libc::SYS_sched_rr_get_interval => Syscall::SchedRrGetInterval {
            //         pid: args[0] as libc::pid_t,
            //         interval: args[1] as Ptr<libc::timespec>,
            //     },
            //     libc::SYS_mlock => Syscall::Mlock {
            //         start: args[0] as libc::c_ulong,
            //         len: args[1] as libc::size_t,
            //     },
            //     libc::SYS_munlock => Syscall::Munlock {
            //         start: args[0] as libc::c_ulong,
            //         len: args[1] as libc::size_t,
            //     },
            //     libc::SYS_mlockall => Syscall::Mlockall {
            //         flags: args[0] as libc::c_int,
            //     },
            //     libc::SYS_munlockall => Syscall::Munlockall,
            //     libc::SYS_vhangup => Syscall::Vhangup,
            //     libc::SYS_pivot_root => Syscall::PivotRoot {
            //         new_root: args[0] as ConstPtr<libc::c_char>,
            //         put_old: args[1] as ConstPtr<libc::c_char>,
            //     },
            //     libc::SYS_prctl => Syscall::Prctl {
            //         option: args[0] as libc::c_int,
            //         arg2: args[1] as libc::c_ulong,
            //         arg3: args[2] as libc::c_ulong,
            //         arg4: args[3] as libc::c_ulong,
            //         arg5: args[4] as libc::c_ulong,
            //     },
            //     libc::SYS_adjtimex => Syscall::Adjtimex {
            //         txc_p: args[0] as Ptr<libc::timex>,
            //     },
            //     libc::SYS_setrlimit => Syscall::Setrlimit {
            //         resource: args[0] as libc::c_uint,
            //         rlim: args[1] as ConstPtr<libc::rlimit>,
            //     },
            //     libc::SYS_chroot => Syscall::Chroot {
            //         filename: args[0] as ConstPtr<libc::c_char>,
            //     },
            //     libc::SYS_sync => Syscall::Sync,
            //     libc::SYS_acct => Syscall::Acct {
            //         name: args[0] as ConstPtr<libc::c_char>,
            //     },
            //     libc::SYS_settimeofday => Syscall::Settimeofday {
            //         tv: args[0] as ConstPtr<libc::timeval>,
            //         tz: args[1] as ConstPtr<libc::timezone>,
            //     },
            //     libc::SYS_mount => Syscall::Mount {
            //         dev_name: args[0] as ConstPtr<libc::c_char>,
            //         dir_name: args[1] as ConstPtr<libc::c_char>,
            //         ty: args[2] as ConstPtr<libc::c_char>,
            //         flags: args[3] as libc::c_ulong,
            //         data: args[4] as Ptr<libc::c_void>,
            //     },
            //     166 => Syscall::Umount2 {
            //         name: args[0] as ConstPtr<libc::c_char>,
            //         flags: args[1] as libc::c_int,
            //     }, // SYS_umount2
            //     libc::SYS_swapon => Syscall::Swapon {
            //         specialfile: args[0] as ConstPtr<libc::c_char>,
            //         swap_flags: args[1] as libc::c_int,
            //     },
            //     libc::SYS_swapoff => Syscall::Swapoff {
            //         specialfile: args[0] as ConstPtr<libc::c_char>,
            //     },
            //     libc::SYS_reboot => Syscall::Reboot {
            //         magic1: args[0] as libc::c_int,
            //         magic2: args[1] as libc::c_int,
            //         cmd: args[2] as libc::c_uint,
            //         arg: args[3] as Ptr<libc::c_void>,
            //     },
            //     libc::SYS_sethostname => Syscall::Sethostname {
            //         name: args[0] as ConstPtr<libc::c_char>,
            //         len: args[1] as libc::c_int,
            //     },
            //     libc::SYS_setdomainname => Syscall::Setdomainname {
            //         name: args[0] as ConstPtr<libc::c_char>,
            //         len: args[1] as libc::c_int,
            //     },
            //     libc::SYS_ioperm => Syscall::Ioperm {
            //         from: args[0] as libc::c_ulong,
            //         num: args[1] as libc::c_ulong,
            //         on: args[2] as libc::c_int,
            //     },
            //     libc::SYS_init_module => Syscall::InitModule {
            //         umod: args[0] as Ptr<libc::c_void>,
            //         len: args[1] as libc::c_ulong,
            //         uargs: args[2] as ConstPtr<libc::c_char>,
            //     },
            //     libc::SYS_delete_module => Syscall::DeleteModule {
            //         name_user: args[0] as ConstPtr<libc::c_char>,
            //         flags: args[1] as libc::c_uint,
            //     },
            //     libc::SYS_quotactl => Syscall::Quotactl {
            //         cmd: args[0] as libc::c_uint,
            //         special: args[1] as ConstPtr<libc::c_char>,
            //         id: args[2] as libc::c_int,
            //         addr: args[3] as Ptr<libc::c_void>,
            //     },
            //     libc::SYS_gettid => Syscall::Gettid,
            //     libc::SYS_readahead => Syscall::Readahead {
            //         fd: args[0] as libc::c_int,
            //         offset: args[1] as libc::loff_t,
            //         count: args[2] as libc::size_t,
            //     },
            //     libc::SYS_setxattr => Syscall::Setxattr {
            //         path: args[0] as ConstPtr<libc::c_char>,
            //         name: args[1] as ConstPtr<libc::c_char>,
            //         value: args[2] as ConstPtr<libc::c_void>,
            //         size: args[3] as libc::size_t,
            //         flags: args[4] as libc::c_int,
            //     },
            //     libc::SYS_lsetxattr => Syscall::Lsetxattr {
            //         path: args[0] as ConstPtr<libc::c_char>,
            //         name: args[1] as ConstPtr<libc::c_char>,
            //         value: args[2] as ConstPtr<libc::c_void>,
            //         size: args[3] as libc::size_t,
            //         flags: args[4] as libc::c_int,
            //     },
            //     libc::SYS_fsetxattr => Syscall::Fsetxattr {
            //         fd: args[0] as libc::c_int,
            //         name: args[1] as ConstPtr<libc::c_char>,
            //         value: args[2] as ConstPtr<libc::c_void>,
            //         size: args[3] as libc::size_t,
            //         flags: args[4] as libc::c_int,
            //     },
            //     libc::SYS_getxattr => Syscall::Getxattr {
            //         path: args[0] as ConstPtr<libc::c_char>,
            //         name: args[1] as ConstPtr<libc::c_char>,
            //         value: args[2] as Ptr<libc::c_void>,
            //         size: args[3] as libc::size_t,
            //     },
            //     libc::SYS_lgetxattr => Syscall::Lgetxattr {
            //         path: args[0] as ConstPtr<libc::c_char>,
            //         name: args[1] as ConstPtr<libc::c_char>,
            //         value: args[2] as Ptr<libc::c_void>,
            //         size: args[3] as libc::size_t,
            //     },
            //     libc::SYS_fgetxattr => Syscall::Fgetxattr {
            //         fd: args[0] as libc::c_int,
            //         name: args[1] as ConstPtr<libc::c_char>,
            //         value: args[2] as Ptr<libc::c_void>,
            //         size: args[3] as libc::size_t,
            //     },
            //     libc::SYS_listxattr => Syscall::Listxattr {
            //         path: args[0] as ConstPtr<libc::c_char>,
            //         list: args[1] as Ptr<libc::c_char>,
            //         size: args[2] as libc::size_t,
            //     },
            //     libc::SYS_llistxattr => Syscall::Llistxattr {
            //         path: args[0] as ConstPtr<libc::c_char>,
            //         list: args[1] as Ptr<libc::c_char>,
            //         size: args[2] as libc::size_t,
            //     },
            //     libc::SYS_flistxattr => Syscall::Flistxattr {
            //         fd: args[0] as libc::c_int,
            //         list: args[1] as Ptr<libc::c_char>,
            //         size: args[2] as libc::size_t,
            //     },
            //     libc::SYS_removexattr => Syscall::Removexattr {
            //         path: args[0] as ConstPtr<libc::c_char>,
            //         name: args[1] as ConstPtr<libc::c_char>,
            //     },
            //     libc::SYS_lremovexattr => Syscall::Lremovexattr {
            //         path: args[0] as ConstPtr<libc::c_char>,
            //         name: args[1] as ConstPtr<libc::c_char>,
            //     },
            //     libc::SYS_fremovexattr => Syscall::Fremovexattr {
            //         fd: args[0] as libc::c_int,
            //         name: args[1] as ConstPtr<libc::c_char>,
            //     },
            //     libc::SYS_tkill => Syscall::Tkill {
            //         pid: args[0] as libc::pid_t,
            //         sig: args[1] as libc::c_int,
            //     },
            //     libc::SYS_time => Syscall::Time {
            //         tloc: args[0] as Ptr<libc::time_t>,
            //     },
            //     libc::SYS_futex => Syscall::Futex {
            //         uaddr: args[0] as Ptr<u32>,
            //         op: args[1] as libc::c_int,
            //         val: args[2] as u32,
            //         utime: args[3] as ConstPtr<libc::timespec>,
            //         uaddr2: args[4] as Ptr<u32>,
            //         val3: args[5] as u32,
            //     },
            //     libc::SYS_sched_setaffinity => Syscall::SchedSetaffinity {
            //         pid: args[0] as libc::pid_t,
            //         len: args[1] as libc::c_uint,
            //         user_mask_ptr: args[2] as ConstPtr<libc::c_ulong>,
            //     },
            //     libc::SYS_sched_getaffinity => Syscall::SchedGetaffinity {
            //         pid: args[0] as libc::pid_t,
            //         len: args[1] as libc::c_uint,
            //         user_mask_ptr: args[2] as Ptr<libc::c_ulong>,
            //     },
            //     libc::SYS_io_setup => Syscall::IoSetup {
            //         nr_reqs: args[0] as libc::c_uint,
            //         ctx: args[1] as Ptr<AioContext>,
            //     },
            //     libc::SYS_io_destroy => Syscall::IoDestroy {
            //         ctx: args[0] as Ptr<AioContext>,
            //     },
            //     libc::SYS_io_getevents => Syscall::IoGetevents {
            //         ctx_id: args[0] as Ptr<AioContext>,
            //         min_nr: args[1] as libc::c_long,
            //         nr: args[2] as libc::c_long,
            //         events: args[3] as Ptr<IoEvent>,
            //         timeout: args[4] as Ptr<libc::timespec>,
            //     },
            //     libc::SYS_io_submit => Syscall::IoSubmit {
            //         ctx: args[0] as Ptr<AioContext>,
            //         nr: args[1] as libc::c_long,
            //         iocbpp: args[2] as Ptr<Ptr<Iocb>>,
            //     },
            //     libc::SYS_io_cancel => Syscall::IoCancel {
            //         ctx_id: args[0] as Ptr<AioContext>,
            //         iocb: args[1] as Ptr<Iocb>,
            //         result: args[2] as Ptr<IoEvent>,
            //     },
            //     libc::SYS_epoll_create => Syscall::EpollCreate {
            //         size: args[0] as libc::c_int,
            //     },
            //     libc::SYS_remap_file_pages => Syscall::RemapFilePages {
            //         start: args[0] as libc::c_ulong,
            //         size: args[1] as libc::c_ulong,
            //         prot: args[2] as libc::c_ulong,
            //         pgoff: args[3] as libc::c_ulong,
            //         flags: args[4] as libc::c_ulong,
            //     },
            //     libc::SYS_getdents64 => Syscall::Getdents64 {
            //         fd: args[0] as libc::c_uint,
            //         dirent: args[1] as Ptr<libc::c_void>,
            //         count: args[2] as libc::c_uint,
            //     },
            //     libc::SYS_set_tid_address => Syscall::SetTidAddress {
            //         tidptr: args[0] as Ptr<libc::c_int>,
            //     },
            //     libc::SYS_restart_syscall => Syscall::RestartSyscall,
            //     libc::SYS_semtimedop => Syscall::Semtimedop {
            //         semid: args[0] as libc::c_int,
            //         sops: args[1] as Ptr<libc::sembuf>,
            //         nsops: args[2] as libc::c_uint,
            //         timeout: args[3] as ConstPtr<libc::timespec>,
            //     },
            //     libc::SYS_fadvise64 => Syscall::Fadvise64 {
            //         fd: args[0] as libc::c_int,
            //         offset: args[1] as libc::loff_t,
            //         len: args[2] as libc::size_t,
            //         advice: args[3] as libc::c_int,
            //     },
            //     libc::SYS_timer_create => Syscall::TimerCreate {
            //         which_clock: args[0] as libc::clockid_t,
            //         timer_event_spec: args[1] as Ptr<libc::sigevent>,
            //         created_timer_id: args[2] as Ptr<libc::timer_t>,
            //     },
            //     libc::SYS_timer_settime => Syscall::TimerSettime {
            //         timer_id: args[0] as libc::timer_t,
            //         flags: args[1] as libc::c_int,
            //         new_setting: args[2] as ConstPtr<libc::itimerspec>,
            //         old_setting: args[3] as Ptr<libc::itimerspec>,
            //     },
            //     libc::SYS_timer_gettime => Syscall::TimerGettime {
            //         timer_id: args[0] as libc::timer_t,
            //         setting: args[1] as Ptr<libc::itimerspec>,
            //     },
            //     libc::SYS_timer_getoverrun => Syscall::TimerGetoverrun {
            //         timer_id: args[0] as libc::timer_t,
            //     },
            //     libc::SYS_timer_delete => Syscall::TimerDelete {
            //         timer_id: args[0] as libc::timer_t,
            //     },
            //     libc::SYS_clock_settime => Syscall::ClockSettime {
            //         which_clock: args[0] as libc::clockid_t,
            //         tp: args[1] as ConstPtr<libc::timespec>,
            //     },
            //     libc::SYS_clock_gettime => Syscall::ClockGettime {
            //         which_clock: args[0] as libc::clockid_t,
            //         tp: args[1] as Ptr<libc::timespec>,
            //     },
            //     libc::SYS_clock_getres => Syscall::ClockGetres {
            //         which_clock: args[0] as libc::clockid_t,
            //         tp: args[1] as Ptr<libc::timespec>,
            //     },
            //     libc::SYS_clock_nanosleep => Syscall::ClockNanosleep {
            //         which_clock: args[0] as libc::clockid_t,
            //         flags: args[1] as libc::c_int,
            //         rqtp: args[2] as ConstPtr<libc::timespec>,
            //         rmtp: args[3] as Ptr<libc::timespec>,
            //     },
            //     libc::SYS_exit_group => Syscall::ExitGroup {
            //         error_code: args[0] as libc::c_int,
            //     },
            //     libc::SYS_epoll_wait => Syscall::EpollWait {
            //         epfd: args[0] as libc::c_int,
            //         events: args[1] as Ptr<libc::epoll_event>,
            //         maxevents: args[2] as libc::c_int,
            //         timeout: args[3] as libc::c_int,
            //     },
            //     libc::SYS_epoll_ctl => Syscall::EpollCtl {
            //         epfd: args[0] as libc::c_int,
            //         op: args[1] as libc::c_int,
            //         fd: args[2] as libc::c_int,
            //         event: args[3] as Ptr<libc::epoll_event>,
            //     },
            //     libc::SYS_tgkill => Syscall::Tgkill {
            //         tgid: args[0] as libc::pid_t,
            //         pid: args[1] as libc::pid_t,
            //         sig: args[2] as libc::c_int,
            //     },
            //     libc::SYS_utimes => Syscall::Utimes {
            //         filename: args[0] as ConstPtr<libc::c_char>,
            //         utimes: args[1] as ConstPtr<libc::timeval>,
            //     },
            //     libc::SYS_mbind => Syscall::Mbind {
            //         start: args[0] as libc::c_ulong,
            //         len: args[1] as libc::c_ulong,
            //         mode: args[2] as libc::c_ulong,
            //         nmask: args[3] as ConstPtr<libc::c_ulong>,
            //         maxnode: args[4] as libc::c_ulong,
            //         flags: args[5] as libc::c_uint,
            //     },
            //     libc::SYS_set_mempolicy => Syscall::SetMempolicy {
            //         mode: args[0] as libc::c_int,
            //         nmask: args[1] as ConstPtr<libc::c_ulong>,
            //         maxnode: args[2] as libc::c_ulong,
            //     },
            //     libc::SYS_get_mempolicy => Syscall::GetMempolicy {
            //         policy: args[0] as Ptr<libc::c_int>,
            //         nmask: args[1] as Ptr<libc::c_ulong>,
            //         maxnode: args[2] as libc::c_ulong,
            //         addr: args[3] as libc::c_ulong,
            //         flags: args[4] as libc::c_ulong,
            //     },
            //     libc::SYS_mq_open => Syscall::MqOpen {
            //         name: args[0] as ConstPtr<libc::c_char>,
            //         oflag: args[1] as libc::c_int,
            //         mode: args[2] as libc::mode_t,
            //         attr: args[3] as Ptr<libc::mq_attr>,
            //     },
            //     libc::SYS_mq_unlink => Syscall::MqUnlink {
            //         name: args[0] as ConstPtr<libc::c_char>,
            //     },
            //     libc::SYS_mq_timedsend => Syscall::MqTimedsend {
            //         mqdes: args[0] as libc::mqd_t,
            //         msg_ptr: args[1] as ConstPtr<libc::c_char>,
            //         msg_len: args[2] as libc::size_t,
            //         msg_prio: args[3] as libc::c_uint,
            //         abs_timeout: args[4] as ConstPtr<libc::timespec>,
            //     },
            //     libc::SYS_mq_timedreceive => Syscall::MqTimedreceive {
            //         mqdes: args[0] as libc::mqd_t,
            //         msg_ptr: args[1] as Ptr<libc::c_char>,
            //         msg_len: args[2] as libc::size_t,
            //         msg_prio: args[3] as Ptr<libc::c_uint>,
            //         abs_timeout: args[4] as ConstPtr<libc::timespec>,
            //     },
            //     libc::SYS_mq_notify => Syscall::MqNotify {
            //         mqdes: args[0] as libc::mqd_t,
            //         notification: args[1] as ConstPtr<libc::sigevent>,
            //     },
            //     libc::SYS_mq_getsetattr => Syscall::MqGetsetattr {
            //         mqdes: args[0] as libc::mqd_t,
            //         mqstat: args[1] as ConstPtr<libc::mq_attr>,
            //         omqstat: args[2] as Ptr<libc::mq_attr>,
            //     },
            //     libc::SYS_kexec_load => Syscall::KexecLoad {
            //         entry: args[0] as libc::c_ulong,
            //         nr_segments: args[1] as libc::c_ulong,
            //         segments: args[2] as Ptr<KexecSegment>,
            //         flags: args[3] as libc::c_ulong,
            //     },
            //     libc::SYS_waitid => Syscall::Waitid {
            //         which: args[0] as libc::c_int,
            //         pid: args[1] as libc::pid_t,
            //         infop: args[2] as Ptr<libc::siginfo_t>,
            //         options: args[3] as libc::c_int,
            //         ru: args[4] as Ptr<libc::rusage>,
            //     },
            //     libc::SYS_add_key => Syscall::AddKey {
            //         _type: args[0] as ConstPtr<libc::c_char>,
            //         _description: args[1] as ConstPtr<libc::c_char>,
            //         _payload: args[2] as ConstPtr<libc::c_void>,
            //         plen: args[3] as libc::size_t,
            //         destringid: args[4] as libc::key_t,
            //     },
            //     libc::SYS_request_key => Syscall::RequestKey {
            //         _type: args[0] as ConstPtr<libc::c_char>,
            //         _description: args[1] as ConstPtr<libc::c_char>,
            //         _callout_info: args[2] as ConstPtr<libc::c_char>,
            //         destringid: args[3] as libc::key_t,
            //     },
            //     libc::SYS_keyctl => Syscall::Keyctl {
            //         cmd: args[0] as libc::c_int,
            //         arg2: args[1] as libc::c_ulong,
            //         arg3: args[2] as libc::c_ulong,
            //         arg4: args[3] as libc::c_ulong,
            //         arg5: args[4] as libc::c_ulong,
            //     },
            //     libc::SYS_ioprio_set => Syscall::IoprioSet {
            //         which: args[0] as libc::c_int,
            //         who: args[1] as libc::c_int,
            //         ioprio: args[2] as libc::c_int,
            //     },
            //     libc::SYS_ioprio_get => Syscall::IoprioGet {
            //         which: args[0] as libc::c_int,
            //         who: args[1] as libc::c_int,
            //     },
            //     libc::SYS_inotify_init => Syscall::InotifyInit,
            //     libc::SYS_inotify_add_watch => Syscall::InotifyAddWatch {
            //         fd: args[0] as libc::c_int,
            //         path: args[1] as ConstPtr<libc::c_char>,
            //         mask: args[2] as u32,
            //     },
            //     libc::SYS_inotify_rm_watch => Syscall::InotifyRmWatch {
            //         fd: args[0] as libc::c_int,
            //         wd: args[1] as libc::c_int,
            //     },
            //     libc::SYS_migrate_pages => Syscall::MigratePages {
            //         pid: args[0] as libc::pid_t,
            //         maxnode: args[1] as libc::c_ulong,
            //         from: args[2] as ConstPtr<libc::c_ulong>,
            //         to: args[3] as ConstPtr<libc::c_ulong>,
            //     },
            libc::SYS_openat => Syscall::Openat {
                dfd: args[0] as libc::c_int,
                filename: StrRef::new(args[1]),
                flags: args[2] as libc::c_int,
                mode: args[3] as libc::mode_t,
            },
            //     libc::SYS_mkdirat => Syscall::Mkdirat {
            //         dfd: args[0] as libc::c_int,
            //         pathname: args[1] as ConstPtr<libc::c_char>,
            //         mode: args[2] as libc::mode_t,
            //     },
            //     libc::SYS_mknodat => Syscall::Mknodat {
            //         dfd: args[0] as libc::c_int,
            //         filename: args[1] as ConstPtr<libc::c_char>,
            //         mode: args[2] as libc::mode_t,
            //         dev: args[3] as libc::c_uint,
            //     },
            //     libc::SYS_fchownat => Syscall::Fchownat {
            //         dfd: args[0] as libc::c_int,
            //         filename: args[1] as ConstPtr<libc::c_char>,
            //         user: args[2] as libc::uid_t,
            //         group: args[3] as libc::gid_t,
            //         flag: args[4] as libc::c_int,
            //     },
            //     libc::SYS_futimesat => Syscall::Futimesat {
            //         dfd: args[0] as libc::c_int,
            //         filename: args[1] as ConstPtr<libc::c_char>,
            //         utimes: args[2] as ConstPtr<libc::timeval>,
            //     },
            //     libc::SYS_newfstatat => Syscall::Newfstatat {
            //         dfd: args[0] as libc::c_int,
            //         filename: args[1] as ConstPtr<libc::c_char>,
            //         statbuf: args[2] as Ptr<libc::stat>,
            //         flag: args[3] as libc::c_int,
            //     },
            //     libc::SYS_unlinkat => Syscall::Unlinkat {
            //         dfd: args[0] as libc::c_int,
            //         pathname: args[1] as ConstPtr<libc::c_char>,
            //         flag: args[2] as libc::c_int,
            //     },
            //     libc::SYS_renameat => Syscall::Renameat {
            //         olddfd: args[0] as libc::c_int,
            //         oldname: args[1] as ConstPtr<libc::c_char>,
            //         newdfd: args[2] as libc::c_int,
            //         newname: args[3] as ConstPtr<libc::c_char>,
            //     },
            //     libc::SYS_linkat => Syscall::Linkat {
            //         olddfd: args[0] as libc::c_int,
            //         oldname: args[1] as ConstPtr<libc::c_char>,
            //         newdfd: args[2] as libc::c_int,
            //         newname: args[3] as ConstPtr<libc::c_char>,
            //         flags: args[4] as libc::c_int,
            //     },
            //     libc::SYS_symlinkat => Syscall::Symlinkat {
            //         oldname: args[0] as ConstPtr<libc::c_char>,
            //         newdfd: args[1] as libc::c_int,
            //         newname: args[2] as ConstPtr<libc::c_char>,
            //     },
            //     libc::SYS_readlinkat => Syscall::Readlinkat {
            //         dfd: args[0] as libc::c_int,
            //         path: args[1] as ConstPtr<libc::c_char>,
            //         buf: args[2] as Ptr<libc::c_char>,
            //         bufsiz: args[3] as libc::c_int,
            //     },
            //     libc::SYS_fchmodat => Syscall::Fchmodat {
            //         dfd: args[0] as libc::c_int,
            //         filename: args[1] as ConstPtr<libc::c_char>,
            //         mode: args[2] as libc::mode_t,
            //     },
            //     libc::SYS_faccessat => Syscall::Faccessat {
            //         dfd: args[0] as libc::c_int,
            //         filename: args[1] as ConstPtr<libc::c_char>,
            //         mode: args[2] as libc::c_int,
            //     },
            //     libc::SYS_pselect6 => Syscall::Pselect6 {
            //         n: args[0] as libc::c_int,
            //         inp: args[1] as Ptr<libc::fd_set>,
            //         outp: args[2] as Ptr<libc::fd_set>,
            //         exp: args[3] as Ptr<libc::fd_set>,
            //         tsp: args[4] as Ptr<libc::timespec>,
            //         sig: args[5] as Ptr<libc::c_void>,
            //     },
            //     libc::SYS_ppoll => Syscall::Ppoll {
            //         fds: args[0] as Ptr<libc::pollfd>,
            //         nfds: args[1] as libc::c_uint,
            //         tsp: args[2] as ConstPtr<libc::timespec>,
            //         sset: args[3] as ConstPtr<libc::sigset_t>,
            //         sigsetsize: args[4] as libc::size_t,
            //     },
            //     libc::SYS_unshare => Syscall::Unshare {
            //         unshare_flags: args[0] as libc::c_ulong,
            //     },
            //     libc::SYS_set_robust_list => Syscall::SetRobustList {
            //         head: args[0] as Ptr<RobustListHead>,
            //         len: args[1] as libc::size_t,
            //     },
            //     libc::SYS_get_robust_list => Syscall::GetRobustList {
            //         pid: args[0] as libc::c_int,
            //         head_ptr: args[1] as Ptr<Ptr<RobustListHead>>,
            //         len_ptr: args[2] as Ptr<libc::size_t>,
            //     },
            //     libc::SYS_splice => Syscall::Splice {
            //         fd_in: args[0] as libc::c_int,
            //         off_in: args[1] as Ptr<libc::loff_t>,
            //         fd_out: args[2] as libc::c_int,
            //         off_out: args[3] as Ptr<libc::loff_t>,
            //         len: args[4] as libc::size_t,
            //         flags: args[5] as libc::c_uint,
            //     },
            //     libc::SYS_tee => Syscall::Tee {
            //         fdin: args[0] as libc::c_int,
            //         fdout: args[1] as libc::c_int,
            //         len: args[2] as libc::size_t,
            //         flags: args[3] as libc::c_uint,
            //     },
            //     libc::SYS_sync_file_range => Syscall::SyncFileRange {
            //         fd: args[0] as libc::c_int,
            //         offset: args[1] as libc::loff_t,
            //         nbytes: args[2] as libc::loff_t,
            //         flags: args[3] as libc::c_uint,
            //     },
            //     libc::SYS_vmsplice => Syscall::Vmsplice {
            //         fd: args[0] as libc::c_int,
            //         iov: args[1] as ConstPtr<libc::iovec>,
            //         nr_segs: args[2] as libc::c_ulong,
            //         flags: args[3] as libc::c_uint,
            //     },
            //     libc::SYS_move_pages => Syscall::MovePages {
            //         pid: args[0] as libc::pid_t,
            //         nr_pages: args[1] as libc::c_ulong,
            //         pages: args[2] as Ptr<ConstPtr<libc::c_void>>,
            //         nodes: args[3] as ConstPtr<libc::c_int>,
            //         status: args[4] as Ptr<libc::c_int>,
            //         flags: args[5] as libc::c_int,
            //     },
            //     libc::SYS_utimensat => Syscall::Utimensat {
            //         dfd: args[0] as libc::c_int,
            //         filename: args[1] as ConstPtr<libc::c_char>,
            //         utimes: args[2] as ConstPtr<libc::timespec>,
            //         flags: args[3] as libc::c_int,
            //     },
            //     libc::SYS_epoll_pwait => Syscall::EpollPwait {
            //         epfd: args[0] as libc::c_int,
            //         events: args[1] as Ptr<libc::epoll_event>,
            //         maxevents: args[2] as libc::c_int,
            //         timeout: args[3] as libc::c_int,
            //         sigmask: args[4] as ConstPtr<libc::sigset_t>,
            //         sigsetsize: args[5] as libc::size_t,
            //     },
            //     libc::SYS_signalfd => Syscall::Signalfd {
            //         ufd: args[0] as libc::c_int,
            //         user_mask: args[1] as Ptr<libc::sigset_t>,
            //         sizemask: args[2] as libc::size_t,
            //     },
            //     libc::SYS_timerfd_create => Syscall::TimerfdCreate {
            //         clockid: args[0] as libc::c_int,
            //         flags: args[1] as libc::c_int,
            //     },
            //     libc::SYS_eventfd => Syscall::Eventfd {
            //         count: args[0] as libc::c_uint,
            //     },
            //     libc::SYS_fallocate => Syscall::Fallocate {
            //         fd: args[0] as libc::c_int,
            //         mode: args[1] as libc::c_int,
            //         offset: args[2] as libc::loff_t,
            //         len: args[3] as libc::loff_t,
            //     },
            //     libc::SYS_timerfd_settime => Syscall::TimerfdSettime {
            //         ufd: args[0] as libc::c_int,
            //         flags: args[1] as libc::c_int,
            //         utmr: args[2] as ConstPtr<libc::itimerspec>,
            //         otmr: args[3] as Ptr<libc::itimerspec>,
            //     },
            //     libc::SYS_timerfd_gettime => Syscall::TimerfdGettime {
            //         ufd: args[0] as libc::c_int,
            //         otmr: args[1] as Ptr<libc::itimerspec>,
            //     },
            //     libc::SYS_accept4 => Syscall::Accept4 {
            //         fd: args[0] as libc::c_int,
            //         addr: args[1] as Ptr<libc::sockaddr>,
            //         len: args[2] as Ptr<libc::socklen_t>,
            //         flags: args[3] as libc::c_int,
            //     },
            //     libc::SYS_signalfd4 => Syscall::Signalfd4 {
            //         ufd: args[0] as libc::c_int,
            //         user_mask: args[1] as Ptr<libc::sigset_t>,
            //         sizemask: args[2] as libc::size_t,
            //         flags: args[3] as libc::c_int,
            //     },
            //     libc::SYS_eventfd2 => Syscall::Eventfd2 {
            //         count: args[0] as libc::c_uint,
            //         flags: args[1] as libc::c_int,
            //     },
            //     libc::SYS_epoll_create1 => Syscall::EpollCreate1 {
            //         flags: args[0] as libc::c_int,
            //     },
            //     libc::SYS_dup3 => Syscall::Dup3 {
            //         oldfd: args[0] as libc::c_uint,
            //         newfd: args[1] as libc::c_uint,
            //         flags: args[2] as libc::c_int,
            //     },
            //     libc::SYS_pipe2 => Syscall::Pipe2 {
            //         fildes: args[0] as Ptr<libc::c_int>,
            //         flags: args[1] as libc::c_int,
            //     },
            //     libc::SYS_inotify_init1 => Syscall::InotifyInit1 {
            //         flags: args[0] as libc::c_int,
            //     },
            //     libc::SYS_preadv => Syscall::Preadv {
            //         fd: args[0] as libc::c_ulong,
            //         vec: args[1] as ConstPtr<libc::iovec>,
            //         vlen: args[2] as libc::c_ulong,
            //         pos_l: args[3] as libc::c_ulong,
            //         pos_h: args[4] as libc::c_ulong,
            //     },
            //     libc::SYS_pwritev => Syscall::Pwritev {
            //         fd: args[0] as libc::c_ulong,
            //         vec: args[1] as ConstPtr<libc::iovec>,
            //         vlen: args[2] as libc::c_ulong,
            //         pos_l: args[3] as libc::c_ulong,
            //         pos_h: args[4] as libc::c_ulong,
            //     },
            //     libc::SYS_rt_tgsigqueueinfo => Syscall::RtTgsigqueueinfo {
            //         tgid: args[0] as libc::pid_t,
            //         pid: args[1] as libc::pid_t,
            //         sig: args[2] as libc::c_int,
            //         uinfo: args[3] as Ptr<libc::siginfo_t>,
            //     },
            //     libc::SYS_perf_event_open => Syscall::PerfEventOpen {
            //         attr_uptr: args[0] as Ptr<PerfEventAttr>,
            //         pid: args[1] as libc::pid_t,
            //         cpu: args[2] as libc::c_int,
            //         group_fd: args[3] as libc::c_int,
            //         flags: args[4] as libc::c_ulong,
            //     },
            //     libc::SYS_recvmmsg => Syscall::Recvmmsg {
            //         fd: args[0] as libc::c_int,
            //         msg: args[1] as Ptr<Mmsghdr>,
            //         vlen: args[2] as libc::c_uint,
            //         flags: args[3] as libc::c_uint,
            //         timeout: args[4] as Ptr<libc::timespec>,
            //     },
            //     libc::SYS_fanotify_init => Syscall::FanotifyInit {
            //         flags: args[0] as libc::c_uint,
            //         event_f_flags: args[1] as libc::c_uint,
            //     },
            //     libc::SYS_fanotify_mark => Syscall::FanotifyMark {
            //         fanotify_fd: args[0] as libc::c_int,
            //         flags: args[1] as libc::c_uint,
            //         mask: args[2] as u64,
            //         fd: args[3] as libc::c_int,
            //         pathname: args[4] as ConstPtr<libc::c_char>,
            //     },
            //     libc::SYS_prlimit64 => Syscall::Prlimit64 {
            //         pid: args[0] as libc::pid_t,
            //         resource: args[1] as libc::c_uint,
            //         new_rlim: args[2] as ConstPtr<Rlimit64>,
            //         old_rlim: args[3] as Ptr<Rlimit64>,
            //     },
            //     libc::SYS_name_to_handle_at => Syscall::NameToHandleAt {
            //         dfd: args[0] as libc::c_int,
            //         name: args[1] as ConstPtr<libc::c_char>,
            //         handle: args[2] as Ptr<FileHandle>,
            //         mnt_id: args[3] as Ptr<libc::c_int>,
            //         flag: args[4] as libc::c_int,
            //     },
            //     libc::SYS_open_by_handle_at => Syscall::OpenByHandleAt {
            //         mountdirfd: args[0] as libc::c_int,
            //         handle: args[1] as Ptr<FileHandle>,
            //         flags: args[2] as libc::c_int,
            //     },
            //     libc::SYS_clock_adjtime => Syscall::ClockAdjtime {
            //         which_clock: args[0] as libc::clockid_t,
            //         tx: args[1] as Ptr<libc::timex>,
            //     },
            //     libc::SYS_syncfs => Syscall::Syncfs {
            //         fd: args[0] as libc::c_int,
            //     },
            //     libc::SYS_sendmmsg => Syscall::Sendmmsg {
            //         fd: args[0] as libc::c_int,
            //         msg: args[1] as Ptr<Mmsghdr>,
            //         vlen: args[2] as libc::c_uint,
            //         flags: args[3] as libc::c_uint,
            //     },
            //     libc::SYS_setns => Syscall::Setns {
            //         fd: args[0] as libc::c_int,
            //         nstype: args[1] as libc::c_int,
            //     },
            //     libc::SYS_getcpu => Syscall::Getcpu {
            //         cpu: args[0] as Ptr<libc::c_uint>,
            //         node: args[1] as Ptr<libc::c_uint>,
            //         cache: args[2] as Ptr<GetcpuCache>,
            //     },
            //     libc::SYS_process_vm_readv => Syscall::ProcessVmReadv {
            //         pid: args[0] as libc::pid_t,
            //         lvec: args[1] as ConstPtr<libc::iovec>,
            //         liovcnt: args[2] as libc::c_ulong,
            //         rvec: args[3] as ConstPtr<libc::iovec>,
            //         riovcnt: args[4] as libc::c_ulong,
            //         flags: args[5] as libc::c_ulong,
            //     },
            //     libc::SYS_process_vm_writev => Syscall::ProcessVmWritev {
            //         pid: args[0] as libc::pid_t,
            //         lvec: args[1] as ConstPtr<libc::iovec>,
            //         liovcnt: args[2] as libc::c_ulong,
            //         rvec: args[3] as ConstPtr<libc::iovec>,
            //         riovcnt: args[4] as libc::c_ulong,
            //         flags: args[5] as libc::c_ulong,
            //     },
            //     libc::SYS_kcmp => Syscall::Kcmp {
            //         pid1: args[0] as libc::pid_t,
            //         pid2: args[1] as libc::pid_t,
            //         ty: args[2] as libc::c_int,
            //         idx1: args[3] as libc::c_ulong,
            //         idx2: args[4] as libc::c_ulong,
            //     },
            //     libc::SYS_finit_module => Syscall::FinitModule {
            //         fd: args[0] as libc::c_int,
            //         uargs: args[1] as ConstPtr<libc::c_char>,
            //         flags: args[2] as libc::c_int,
            //     },
            //     libc::SYS_sched_setattr => Syscall::SchedSetattr {
            //         pid: args[0] as libc::pid_t,
            //         attr: args[1] as Ptr<SchedAttr>,
            //         flags: args[2] as libc::c_uint,
            //     },
            //     libc::SYS_sched_getattr => Syscall::SchedGetattr {
            //         pid: args[0] as libc::pid_t,
            //         attr: args[1] as Ptr<SchedAttr>,
            //         size: args[2] as libc::c_uint,
            //         flags: args[3] as libc::c_uint,
            //     },
            //     libc::SYS_renameat2 => Syscall::Renameat2 {
            //         olddfd: args[0] as libc::c_int,
            //         oldname: args[1] as ConstPtr<libc::c_char>,
            //         newdfd: args[2] as libc::c_int,
            //         newname: args[3] as ConstPtr<libc::c_char>,
            //         flags: args[4] as libc::c_uint,
            //     },
            //     libc::SYS_seccomp => Syscall::Seccomp {
            //         op: args[0] as libc::c_uint,
            //         flags: args[1] as libc::c_uint,
            //         uargs: args[2] as Ptr<libc::c_void>,
            //     },
            //     libc::SYS_getrandom => Syscall::Getrandom {
            //         buf: args[0] as Ptr<libc::c_char>,
            //         count: args[1] as libc::size_t,
            //         flags: args[2] as libc::c_uint,
            //     },
            //     libc::SYS_memfd_create => Syscall::MemfdCreate {
            //         uname_ptr: args[0] as ConstPtr<libc::c_char>,
            //         flags: args[1] as libc::c_uint,
            //     },
            //     libc::SYS_kexec_file_load => Syscall::KexecFileLoad {
            //         kernel_fd: args[0] as libc::c_int,
            //         initrd_fd: args[1] as libc::c_int,
            //         cmdline_len: args[2] as libc::c_ulong,
            //         cmdline_ptr: args[3] as ConstPtr<libc::c_char>,
            //         flags: args[4] as libc::c_ulong,
            //     },
            //     libc::SYS_bpf => Syscall::Bpf {
            //         cmd: args[0] as libc::c_int,
            //         attr: args[1] as Ptr<BpfAttr>,
            //         size: args[2] as libc::c_uint,
            //     },
            //     libc::SYS_execveat => Syscall::Execveat {
            //         dfd: args[0] as libc::c_int,
            //         filename: args[1] as ConstPtr<libc::c_char>,
            //         argv: args[2] as ConstPtr<ConstPtr<libc::c_char>>,
            //         envp: args[3] as ConstPtr<ConstPtr<libc::c_char>>,
            //         flags: args[4] as libc::c_int,
            //     },
            //     libc::SYS_userfaultfd => Syscall::Userfaultfd {
            //         flags: args[0] as libc::c_int,
            //     },
            //     libc::SYS_membarrier => Syscall::Membarrier {
            //         cmd: args[0] as libc::c_int,
            //         flags: args[1] as libc::c_uint,
            //     },
            //     libc::SYS_mlock2 => Syscall::Mlock2 {
            //         start: args[0] as libc::c_ulong,
            //         len: args[1] as libc::size_t,
            //         flags: args[2] as libc::c_int,
            //     },
            //     libc::SYS_copy_file_range => Syscall::CopyFileRange {
            //         fd_in: args[0] as libc::c_int,
            //         off_in: args[1] as Ptr<libc::loff_t>,
            //         fd_out: args[2] as libc::c_int,
            //         off_out: args[3] as Ptr<libc::loff_t>,
            //         len: args[4] as libc::size_t,
            //         flags: args[5] as libc::c_uint,
            //     },
            //     libc::SYS_preadv2 => Syscall::Preadv2 {
            //         fd: args[0] as libc::c_ulong,
            //         vec: args[1] as ConstPtr<libc::iovec>,
            //         vlen: args[2] as libc::c_ulong,
            //         pos_l: args[3] as libc::c_ulong,
            //         pos_h: args[4] as libc::c_ulong,
            //         flags: args[5] as libc::c_int,
            //     },
            //     libc::SYS_pwritev2 => Syscall::Pwritev2 {
            //         fd: args[0] as libc::c_ulong,
            //         vec: args[1] as ConstPtr<libc::iovec>,
            //         vlen: args[2] as libc::c_ulong,
            //         pos_l: args[3] as libc::c_ulong,
            //         pos_h: args[4] as libc::c_ulong,
            //         flags: args[5] as libc::c_int,
            //     },
            //     libc::SYS_pkey_mprotect => Syscall::PkeyMprotect {
            //         start: args[0] as libc::c_ulong,
            //         len: args[1] as libc::size_t,
            //         prot: args[2] as libc::c_ulong,
            //         pkey: args[3] as libc::c_int,
            //     },
            //     libc::SYS_pkey_alloc => Syscall::PkeyAlloc {
            //         flags: args[0] as libc::c_ulong,
            //         init_val: args[1] as libc::c_ulong,
            //     },
            //     libc::SYS_pkey_free => Syscall::PkeyFree {
            //         pkey: args[0] as libc::c_int,
            //     },
            //     libc::SYS_statx => Syscall::Statx {
            //         dfd: args[0] as libc::c_int,
            //         path: args[1] as ConstPtr<libc::c_char>,
            //         flags: args[2] as libc::c_uint,
            //         mask: args[3] as libc::c_uint,
            //         buffer: args[4] as Ptr<Statx>,
            //     },
            //     libc::SYS_rseq => Syscall::Rseq {
            //         rseq: args[0] as Ptr<Rseq>,
            //         rseq_len: args[1] as u32,
            //         flags: args[2] as libc::c_int,
            //         sig: args[3] as u32,
            //     },
            //     libc::SYS_pidfd_send_signal => Syscall::PidfdSendSignal {
            //         pidfd: args[0] as libc::c_int,
            //         sig: args[1] as libc::c_int,
            //         info: args[2] as Ptr<libc::siginfo_t>,
            //         flags: args[3] as libc::c_uint,
            //     },
            //     libc::SYS_io_uring_setup => Syscall::IoUringSetup {
            //         entries: args[0] as u32,
            //         p: args[1] as Ptr<IoUringParams>,
            //     },
            //     libc::SYS_io_uring_enter => Syscall::IoUringEnter {
            //         fd: args[0] as libc::c_uint,
            //         to_submit: args[1] as u32,
            //         min_complete: args[2] as u32,
            //         flags: args[3] as u32,
            //         argp: args[4] as ConstPtr<libc::c_void>,
            //         argsz: args[5] as libc::size_t,
            //     },
            //     libc::SYS_io_uring_register => Syscall::IoUringRegister {
            //         fd: args[0] as libc::c_uint,
            //         op: args[1] as libc::c_uint,
            //         arg: args[2] as Ptr<libc::c_void>,
            //         nr_args: args[3] as libc::c_uint,
            //     },
            //     libc::SYS_open_tree => Syscall::OpenTree {
            //         dfd: args[0] as libc::c_int,
            //         path: args[1] as ConstPtr<libc::c_char>,
            //         flags: args[2] as libc::c_uint,
            //     },
            //     libc::SYS_move_mount => Syscall::MoveMount {
            //         from_dfd: args[0] as libc::c_int,
            //         from_path: args[1] as ConstPtr<libc::c_char>,
            //         to_dfd: args[2] as libc::c_int,
            //         to_path: args[3] as ConstPtr<libc::c_char>,
            //         ms_flags: args[4] as libc::c_uint,
            //     },
            //     libc::SYS_fsopen => Syscall::Fsopen {
            //         fs_name: args[0] as ConstPtr<libc::c_char>,
            //         flags: args[1] as libc::c_uint,
            //     },
            //     libc::SYS_fsconfig => Syscall::Fsconfig {
            //         fs_fd: args[0] as libc::c_int,
            //         cmd: args[1] as libc::c_uint,
            //         key: args[2] as ConstPtr<libc::c_char>,
            //         value: args[3] as ConstPtr<libc::c_void>,
            //         aux: args[4] as libc::c_int,
            //     },
            //     libc::SYS_fsmount => Syscall::Fsmount {
            //         fs_fd: args[0] as libc::c_int,
            //         flags: args[1] as libc::c_uint,
            //         ms_flags: args[2] as libc::c_uint,
            //     },
            //     libc::SYS_fspick => Syscall::Fspick {
            //         dfd: args[0] as libc::c_int,
            //         path: args[1] as ConstPtr<libc::c_char>,
            //         flags: args[2] as libc::c_uint,
            //     },
            //     libc::SYS_pidfd_open => Syscall::PidfdOpen {
            //         pid: args[0] as libc::pid_t,
            //         flags: args[1] as libc::c_uint,
            //     },
            //     libc::SYS_clone3 => Syscall::Clone3 {
            //         uargs: args[0] as Ptr<CloneArgs>,
            //         size: args[1] as libc::size_t,
            //     },
            //     libc::SYS_close_range => Syscall::CloseRange {
            //         fd: args[0] as libc::c_uint,
            //         max_fd: args[1] as libc::c_uint,
            //         flags: args[2] as libc::c_uint,
            //     },
            //     libc::SYS_openat2 => Syscall::Openat2 {
            //         dfd: args[0] as libc::c_int,
            //         filename: args[1] as ConstPtr<libc::c_char>,
            //         how: args[2] as Ptr<OpenHow>,
            //         size: args[3] as libc::size_t,
            //     },
            //     libc::SYS_pidfd_getfd => Syscall::PidfdGetfd {
            //         pidfd: args[0] as libc::c_int,
            //         fd: args[1] as libc::c_int,
            //         flags: args[2] as libc::c_uint,
            //     },
            //     libc::SYS_faccessat2 => Syscall::Faccessat2 {
            //         dfd: args[0] as libc::c_int,
            //         filename: args[1] as ConstPtr<libc::c_char>,
            //         mode: args[2] as libc::c_int,
            //         flags: args[3] as libc::c_int,
            //     },
            //     libc::SYS_process_madvise => Syscall::ProcessMadvise {
            //         pidfd: args[0] as libc::c_int,
            //         vec: args[1] as ConstPtr<libc::iovec>,
            //         vlen: args[2] as libc::size_t,
            //         behavior: args[3] as libc::c_int,
            //         flags: args[4] as libc::c_uint,
            //     },
            //     libc::SYS_epoll_pwait2 => Syscall::EpollPwait2 {
            //         epfd: args[0] as libc::c_int,
            //         events: args[1] as Ptr<libc::epoll_event>,
            //         maxevents: args[2] as libc::c_int,
            //         timeout: args[3] as ConstPtr<libc::timespec>,
            //         sigmask: args[4] as ConstPtr<libc::sigset_t>,
            //         sigsetsize: args[5] as libc::size_t,
            //     },
            //     libc::SYS_mount_setattr => Syscall::MountSetattr {
            //         dfd: args[0] as libc::c_int,
            //         path: args[1] as ConstPtr<libc::c_char>,
            //         flags: args[2] as libc::c_uint,
            //         uattr: args[3] as Ptr<MountAttr>,
            //         usize: args[4] as libc::size_t,
            //     },
            //     libc::SYS_quotactl_fd => Syscall::QuotactlFd {
            //         fd: args[0] as libc::c_uint,
            //         cmd: args[1] as libc::c_uint,
            //         id: args[2] as libc::c_int,
            //         addr: args[3] as Ptr<libc::c_void>,
            //     },
            //     libc::SYS_landlock_create_ruleset => Syscall::LandlockCreateRuleset {
            //         attr: args[0] as ConstPtr<LandlockRulesetAttr>,
            //         size: args[1] as libc::size_t,
            //         flags: args[2] as u32,
            //     },
            //     libc::SYS_landlock_add_rule => Syscall::LandlockAddRule {
            //         ruleset_fd: args[0] as libc::c_int,
            //         rule_type: args[1] as libc::c_int,
            //         rule_attr: args[2] as ConstPtr<LandlockRule>,
            //         flags: args[3] as u32,
            //     },
            //     libc::SYS_landlock_restrict_self => Syscall::LandlockRestrictSelf {
            //         ruleset_fd: args[0] as libc::c_int,
            //         flags: args[1] as u32,
            //     },
            //     libc::SYS_memfd_secret => Syscall::MemfdSecret {
            //         flags: args[0] as libc::c_uint,
            //     },
            //     libc::SYS_process_mrelease => Syscall::ProcessMrelease {
            //         pidfd: args[0] as libc::c_int,
            //         flags: args[1] as libc::c_uint,
            //     },
            //     libc::SYS_futex_waitv => Syscall::FutexWaitv {
            //         waiters: args[0] as Ptr<FutexWaitv>,
            //         nr_futexes: args[1] as libc::c_uint,
            //         flags: args[2] as libc::c_uint,
            //         timeout: args[3] as Ptr<libc::timespec>,
            //         clockid: args[4] as libc::clockid_t,
            //     },
            //     libc::SYS_set_mempolicy_home_node => Syscall::SetMempolicyHomeNode {
            //         start: args[0] as libc::c_ulong,
            //         len: args[1] as libc::c_ulong,
            //         home_node: args[2] as libc::c_ulong,
            //         flags: args[3] as libc::c_ulong,
            //     },
            //     // Add other syscalls here...
            //     _ => return Err("Unknown or unimplemented syscall number."),
            _ => Syscall::Unimplemented(num),
        };

        Ok(s)
    }
}
