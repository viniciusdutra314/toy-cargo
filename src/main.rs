#![no_std]
#![no_main]
use core::ffi::*;

#[panic_handler]
fn panic_handler(_panic_info: &core::panic::PanicInfo) ->!{
    unsafe{
        abort();
    };
}

#[link(name = "c")]
unsafe extern "C" {
    fn puts(s: * const c_char )->c_int;
    fn abort()->!;
}

#[unsafe(no_mangle)]
fn main() -> c_int{
    unsafe {
        puts(c"Hello from C!".as_ptr());
    }    
    return 0;
}
