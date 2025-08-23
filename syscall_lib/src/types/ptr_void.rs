use std::fmt::Debug;

use bincode::{Decode, Encode};

use crate::AsPtr;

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
    fn as_ptr(&self) -> libc::c_ulong {
        self.0 as libc::c_ulong
    }
}
