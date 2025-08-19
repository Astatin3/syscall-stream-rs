use core::slice;
use std::any::{self, Any, TypeId};
use std::ffi::CStr;
use std::marker::PhantomData;
use std::{fmt::Debug, mem::transmute};

use bincode::{Decode, Encode};

const MAX_STR_LEN: usize = 30;

pub trait AsPtr {
    fn as_ptr(&self) -> usize;
}

#[derive(Encode, Decode)]
pub struct Ptr<T>(pub libc::c_ulong, PhantomData<T>);

impl<T> Ptr<T>
where
    T: Debug,
{
    pub fn new(location: libc::c_ulong) -> Self {
        Self(location, PhantomData) // ooo
    }
}

impl<T: Debug> Debug for Ptr<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        unsafe {
            let ptr = transmute::<libc::c_ulong, *const T>(self.0);

            f.write_str(format!("0x{:X} -> {:?}", self.0, *ptr).as_str())
        }
    }
}

impl<T: Debug> AsPtr for Ptr<T> {
    fn as_ptr(&self) -> usize {
        self.0 as usize
    }
}

#[derive(Encode, Decode)]
pub struct PtrVoid(pub libc::c_ulong);

impl PtrVoid {
    pub fn new(location: libc::c_ulong) -> Self {
        Self(location) // ooo
    }
}

impl Debug for PtrVoid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(format!("0x{:X} -> void", self.0).as_str())
    }
}

impl AsPtr for PtrVoid {
    fn as_ptr(&self) -> usize {
        self.0 as usize
    }
}

fn trunc(str: &str) -> String {
    let mut out_str = str[0..MAX_STR_LEN.min(str.len())].to_string();

    if str.len() > MAX_STR_LEN {
        out_str += "...";
    }

    out_str
}

#[derive(Encode, Decode)]
pub struct Buf<T>(pub libc::c_ulong, PhantomData<T>);

impl<T: Debug> Buf<T> {
    pub fn new(ptr: libc::c_ulong) -> Self {
        Self(ptr, PhantomData)
    }
    pub fn read(&self, len: usize) -> &[T] {
        // Convert the address to a raw pointer
        let ptr = self.0 as *const T;

        // Create a slice from the raw pointer and length
        let slice = unsafe { slice::from_raw_parts::<T>(ptr, len) };

        // Copy the data into a Vec to return owned data
        slice
    }
}

impl<T: Debug> Debug for Buf<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(format!("Buf<{}>", any::type_name::<T>()).as_str())
        // f.debug_tuple("Buf").field(self.read().len()).finish()
    }
}

impl<T: Debug> AsPtr for Buf<T> {
    fn as_ptr(&self) -> usize {
        self.0 as usize
    }
}

#[derive(Encode, Decode)]
pub struct StrRef(pub libc::c_ulong);

impl StrRef {
    pub fn new(ptr: libc::c_ulong) -> Self {
        Self(ptr)
    }
    pub fn read(&self) -> String {
        let ptr = self.0 as *const libc::c_char;

        let c_str = unsafe { CStr::from_ptr(ptr) };

        c_str.to_string_lossy().to_string()
    }
}

impl Debug for StrRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(format!("\"{}\"", trunc(self.read().as_str())).as_str())
        // f.debug_tuple("Buf").field(self.read().len()).finish()
    }
}

impl AsPtr for StrRef {
    fn as_ptr(&self) -> usize {
        self.0 as usize
    }
}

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
