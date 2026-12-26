use std::ffi::{CStr, OsStr};
use std::os::unix::ffi::OsStrExt;
use std::time::Instant;
use std::{fs, io, ptr};

fn with_ramfs(target: &CStr, test: impl FnOnce() -> io::Result<()>) -> io::Result<()> {
    fs::create_dir_all(OsStr::from_bytes(target.to_bytes()))?;
    let ramfs = c"ramfs".as_ptr();
    if unsafe { libc::mount(ramfs, target.as_ptr(), ramfs, 0, ptr::null()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    let result = test();
    if unsafe { libc::umount(target.as_ptr()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    result
}

fn main() -> io::Result<()> {
    let clock = Instant::now();
    with_ramfs(c"/mnt/tmp", || with_ramfs(c"/mnt/tmp/tmp", || Ok(())))?;
    println!("Mount successful");
    println!(
        "Nested mount and unmount took {} ns",
        clock.elapsed().as_nanos()
    );
    Ok(())
}
