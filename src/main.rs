#![no_std]
#![no_main]

use core::panic::PanicInfo;
mod page_table;
mod vga_buffer;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}


// Provide minimal memory intrinsics so the linker can resolve calls from libcore
#[export_name = "memcpy"]
pub extern "C" fn memcpy(dest: *mut u8, src: *const u8, n: usize) -> *mut u8 {
    unsafe {
        let mut i = 0usize;
        while i < n {
            *dest.add(i) = *src.add(i);
            i += 1;
        }
    }
    dest
}

#[export_name = "memcmp"]
pub extern "C" fn memcmp(s1: *const u8, s2: *const u8, n: usize) -> i32 {
    unsafe {
        let mut i = 0usize;
        while i < n {
            let a = *s1.add(i);
            let b = *s2.add(i);
            if a != b {
                return a as i32 - b as i32;
            }
            i += 1;
        }
    }
    0
}

#[export_name = "memset"]
pub extern "C" fn memset(dest: *mut u8, c: i32, n: usize) -> *mut u8 {
    unsafe {
        let mut i = 0usize;
        let val = c as u8;
        while i < n {
            *dest.add(i) = val;
            i += 1;
        }
    }
    dest
}

// Rust endpoint
// umm... 
#[export_name = "_start"]
pub extern "C" fn _start() -> ! {
    vga_buffer::print_something();
    loop {}
}