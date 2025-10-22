#![no_std]
#![no_main]

use core::panic::PanicInfo;
mod page_table;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

static HELLO: &[u8] = b"Hello World!";

// Provide a minimal memcpy implementation so the linker can resolve calls from libcore
#[export_name = "memcpy"]
pub extern "C" fn memcpy(dest: *mut u8, src: *const u8, n: usize) -> *mut u8 {
    // Safety: copying raw pointers; used only in early boot environment
    unsafe {
        let mut i = 0usize;
        while i < n {
            *dest.add(i) = *src.add(i);
            i += 1;
        }
    }
    dest
}

// Rust endpoint
// umm... 
#[export_name = "_start"]
pub extern "C" fn _start() -> ! {
    let vga_buffer = 0xb8000 as *mut u8;
    for (i, &byte) in HELLO.iter().enumerate() {
        unsafe {
            *vga_buffer.add(i * 2) = byte;
            *vga_buffer.add(i * 2 + 1) = 0x0f; // White foreground
        }
    }
    // call a compile-time-only helper to ensure page_table.rs builds and typechecks
    {
        use page_table::{Frame, Page, OnExisting, map_page_checked};
        // create dummy mapper/allocator that do nothing; these are only here to compile the module
        struct Dummy;
        impl page_table::Mapper for Dummy {
            fn translate_page(&self, _page: Page) -> Option<Frame> { None }
            unsafe fn map_to(&mut self, _page: Page, _frame: Frame) -> Result<page_table::Flush, page_table::MapError> { Ok(page_table::Flush(core::marker::PhantomData)) }
            unsafe fn unmap(&mut self, _page: Page) -> Result<page_table::Flush, page_table::MapError> { Ok(page_table::Flush(core::marker::PhantomData)) }
        }
        impl page_table::FrameAllocator for Dummy { fn allocate_frame(&mut self) -> Option<Frame> { None } }
        let mut mapper = Dummy;
        let mut allocator = Dummy;
        let _ = map_page_checked(&mut mapper, &mut allocator, Page(page_table::VirtAddr(0)), Frame(page_table::PhysAddr(0)), OnExisting::SkipIfSame);
    }
    loop {}
}