use core::slice;
use std::any::{self, Any, TypeId};
use std::ffi::CStr;
use std::marker::PhantomData;
use std::ptr;
use std::task::Context;
use std::{fmt::Debug, mem::transmute};

use bincode::{BorrowDecode, Decode, Encode};

#[repr(u8)]
#[derive(Encode, Decode)]
pub enum Void {
    __variant1,
    __variant2,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Encode, Decode)]
pub struct AioContext;
#[repr(C)]
#[derive(Debug, Clone, Copy, Encode, Decode)]
pub struct Iocb;
#[repr(C)]
#[derive(Debug, Clone, Copy, Encode, Decode)]
pub struct IoEvent;
#[repr(C)]
#[derive(Debug, Clone, Copy, Encode, Decode)]
pub struct IoUringParams;
#[repr(C)]
#[derive(Debug, Clone, Copy, Encode, Decode)]
pub struct Mmsghdr;
#[repr(C)]
#[derive(Debug, Clone, Copy, Encode, Decode)]
pub struct GetcpuCache;
#[repr(C)]
#[derive(Debug, Clone, Copy, Encode, Decode)]
pub struct RobustListHead;
#[repr(C)]
#[derive(Debug, Clone, Copy, Encode, Decode)]
pub struct FutexWaitv;
#[repr(C)]
#[derive(Debug, Clone, Copy, Encode, Decode)]
pub struct KexecSegment;
#[repr(C)]
#[derive(Debug, Clone, Copy, Encode, Decode)]
pub struct CapUserHeaderT;
#[repr(C)]
#[derive(Debug, Clone, Copy, Encode, Decode)]
pub struct CapUserDataT;
#[repr(C)]
#[derive(Debug, Clone, Copy, Encode, Decode)]
pub struct Rlimit64;
#[repr(C)]
#[derive(Debug, Clone, Copy, Encode, Decode)]
pub struct FileHandle;
#[repr(C)]
#[derive(Debug, Clone, Copy, Encode, Decode)]
pub struct PerfEventAttr;
#[repr(C)]
#[derive(Debug, Clone, Copy, Encode, Decode)]
pub struct SchedAttr;
#[repr(C)]
#[derive(Debug, Clone, Copy, Encode, Decode)]
pub struct CloneArgs;
#[repr(C)]
#[derive(Debug, Clone, Copy, Encode, Decode)]
pub struct BpfAttr;
#[repr(C)]
#[derive(Debug, Clone, Copy, Encode, Decode)]
pub struct Statx;
#[repr(C)]
#[derive(Debug, Clone, Copy, Encode, Decode)]
pub struct Rseq;
#[repr(C)]
#[derive(Debug, Clone, Copy, Encode, Decode)]
pub struct OpenHow;
#[repr(C)]
#[derive(Debug, Clone, Copy, Encode, Decode)]
pub struct MountAttr;
#[repr(C)]
#[derive(Debug, Clone, Copy, Encode, Decode)]
pub struct LandlockRulesetAttr;
#[repr(C)]
#[derive(Debug, Clone, Copy, Encode, Decode)]
pub struct LandlockRule;
