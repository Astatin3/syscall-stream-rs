mod ptr;
pub use ptr::Ptr;

mod ptr_void;
pub use ptr_void::PtrVoid;

mod buf;
pub use buf::Buf;

mod str_ref;
pub use str_ref::StrRef;

mod x86_64;
pub use x86_64::*;

const MAX_STR_LEN: usize = 30;

pub trait AsPtr {
    fn as_ptr(&self) -> libc::c_ulong;
}
