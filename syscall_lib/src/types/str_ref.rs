use std::ffi::CStr;
use std::fmt::Debug;

use bincode::{Decode, Encode};

use crate::{AsPtr, types::MAX_STR_LEN};

fn trunc(str: &str) -> String {
    let mut out_str = str[0..MAX_STR_LEN.min(str.len())].to_string();

    if str.len() > MAX_STR_LEN {
        out_str += "...";
    }

    out_str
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
    fn as_ptr(&self) -> libc::c_ulong {
        self.0 as libc::c_ulong
    }
}
