mod create_syscall;
mod kern_buffers;
mod proxy_list;
mod syscall;
mod syscall_exec;
mod syscall_num;
mod types;

const CONFIG: bincode::config::Configuration = bincode::config::standard();

use std::{
    collections::HashMap,
    fmt::Debug,
    marker::PhantomData,
    sync::{Arc, Mutex},
};

use bincode::{Decode, Encode};
pub use syscall::Syscall;
pub use syscall_exec::execute_syscall;
pub use syscall_num::Sysno;
pub use types::*;

// Type aliases for pointers to improve readability.
// pub type Ptr<_> = libc::c_long;
// pub type ConstPtr<_> = libc::c_long;
// pub type Ptr<T> = T;
// pub type ConstPtr<T> = T;

// Placeholder structs for kernel-specific types not present in libc.
// These are defined as opaque types for correct type checking in the enum.
// #[repr(C)]
// #[derive(Debug, Clone, Copy)]
// pub struct AioContext;
// #[repr(C)]
// #[derive(Debug, Clone, Copy)]
// pub struct Iocb;
// #[repr(C)]
// #[derive(Debug, Clone, Copy)]
// pub struct IoEvent;
// #[repr(C)]
// #[derive(Debug, Clone, Copy)]
// pub struct IoUringParams;
// #[repr(C)]
// #[derive(Debug, Clone, Copy)]
// pub struct Mmsghdr;
// #[repr(C)]
// #[derive(Debug, Clone, Copy)]
// pub struct GetcpuCache;
// #[repr(C)]
// #[derive(Debug, Clone, Copy)]
// pub struct RobustListHead;
// #[repr(C)]
// #[derive(Debug, Clone, Copy)]
// pub struct FutexWaitv;
// #[repr(C)]
// #[derive(Debug, Clone, Copy)]
// pub struct KexecSegment;
// #[repr(C)]
// #[derive(Debug, Clone, Copy)]
// pub struct CapUserHeaderT;
// #[repr(C)]
// #[derive(Debug, Clone, Copy)]
// pub struct CapUserDataT;
// #[repr(C)]
// #[derive(Debug, Clone, Copy)]
// pub struct Rlimit64;
// #[repr(C)]
// #[derive(Debug, Clone, Copy)]
// pub struct FileHandle;
// #[repr(C)]
// #[derive(Debug, Clone, Copy)]
// pub struct PerfEventAttr;
// #[repr(C)]
// #[derive(Debug, Clone, Copy)]
// pub struct SchedAttr;
// #[repr(C)]
// #[derive(Debug, Clone, Copy)]
// pub struct CloneArgs;
// #[repr(C)]
// #[derive(Debug, Clone, Copy)]
// pub struct BpfAttr;
// #[repr(C)]
// #[derive(Debug, Clone, Copy)]
// pub struct Statx;
// #[repr(C)]
// #[derive(Debug, Clone, Copy)]
// pub struct Rseq;
// #[repr(C)]
// #[derive(Debug, Clone, Copy)]
// pub struct OpenHow;
// #[repr(C)]
// #[derive(Debug, Clone, Copy)]
// pub struct MountAttr;
// #[repr(C)]
// #[derive(Debug, Clone, Copy)]
// pub struct LandlockRulesetAttr;
// #[repr(C)]
// #[derive(Debug, Clone, Copy)]
// pub struct LandlockRule;

#[derive(Debug, PartialEq, Eq, Encode, Decode)]
pub enum Message {
    RequestMemory(isize),         // Request a memory object at a specific address
    UpdateMemory(isize, Vec<u8>), // Update a memory object
    Syscall(isize, [isize; 6]),   // Execute a syscall with arguments
    SyscallReturn(isize, Option<(isize, Vec<u8>)>), // Syscall return value and optional new memory
}

pub type ProgramMemory = Arc<Mutex<HashMap<isize, Vec<u8>>>>;

impl Message {
    pub fn encode(&self) -> Vec<u8> {
        bincode::encode_to_vec(self, CONFIG).unwrap()
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if let Ok((decoded, _)) = bincode::decode_from_slice(&bytes[..], CONFIG) {
            Some(decoded)
        } else {
            None
        }
    }
}
