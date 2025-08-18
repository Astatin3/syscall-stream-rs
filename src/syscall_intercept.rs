#[link(name = "syscall_intercept")]
unsafe extern "C" {
    static mut intercept_hook_point: Option<HookFn>;

    pub fn syscall_no_intercept(num: usize, ...) -> isize;
}

/// Set syscall intercept hook function.
///
/// # Safety
///
/// This function will change all syscall behavior!
pub unsafe fn set_hook_fn(f: HookFn) {
    unsafe {
        intercept_hook_point = Some(f);
    }
}

/// Clear syscall intercept hook function.
///
/// # Safety
///
/// This function will change all syscall behavior!
pub unsafe fn unset_hook_fn() {
    unsafe {
        intercept_hook_point = None;
    }
}

/// The type of hook function.
pub type HookFn = extern "C" fn(
    num: libc::c_long,
    a0: libc::c_ulong,
    a1: libc::c_ulong,
    a2: libc::c_ulong,
    a3: libc::c_ulong,
    a4: libc::c_ulong,
    a5: libc::c_ulong,
    result: &mut isize,
) -> InterceptResult;

/// The return value of hook function.
#[repr(i32)]
pub enum InterceptResult {
    /// The user takes over the system call. The return value should be set via `result`.
    Hook = 0,
    /// The specific system call was ignored by the user and the original syscall should be executed.
    Forward = 1,
}
