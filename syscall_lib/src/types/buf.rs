use core::slice;
use std::any::type_name;
use std::{fmt::Debug, marker::PhantomData};

use bincode::{Decode, Encode};

use crate::AsPtr;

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
        f.write_str(format!("Buf<{}>", type_name::<T>()).as_str())
        // f.debug_tuple("Buf").field(self.read().len()).finish()
    }
}

impl<T: Debug> AsPtr for Buf<T> {
    fn as_ptr(&self) -> libc::c_ulong {
        self.0 as libc::c_ulong
    }
}
