use std::marker::PhantomData;
use std::{fmt::Debug, mem::transmute};

use bincode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct Ptr<T>(libc::c_ulong, PhantomData<T>);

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

            // *(ptr as *mut u64) = 1;
            // println!("{}", *ptr);

            // let ptr = std::mem::transmute::<libc::c_ulong, *const libc::c_char>(self.0);
            // let value = core::ptr::read::<libc::c_char>(ptr);

            f.write_str(format!("0x{:X} -> {:?}", self.0, *ptr).as_str())
        }
        // Ok(())
    }
}

impl BufferLocation for Ptr<libc::c_char> {
    fn get_location(&self) -> libc::c_char {
        unsafe { core::ptr::read::<libc::c_char>(self.0 as *const libc::c_char) }
    }
}

pub trait BufferLocation {
    fn get_location(&self) -> libc::c_char;
}

#[derive(Encode, Decode, Debug)]
pub struct Buf<T: BufferLocation>(pub T);

// impl<T: BufferLocation> Buf<T> {
//     pub fn
// }

// impl<T: Debug + BufferLocation> Debug for Buf<T> {
//     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//         unsafe {
//             // let addr = self.0.get_location();
//             // let data =
//             //     &crate::kern_buffers::create_and_use_kernel_buffer(addr as *const libc::c_char)
//             //         .unwrap();

//             // f.write_str(data)?
//             // "F"
//         };

//         Ok(())
//     }
// }

impl<T: BufferLocation> BufferLocation for Buf<T> {
    fn get_location(&self) -> libc::c_char {
        self.0.get_location()
    }
}
