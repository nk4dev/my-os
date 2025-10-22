//! Minimal page table helper to safely map pages with a pre-check to avoid PageAlreadyMapped panics.
//
// This is a conservative, self-contained helper that doesn't depend on external crates
// and provides a `map_page_checked` function that callers can use to avoid double-mapping.

use core::marker::PhantomData;

// Minimal stand-ins for addressing types. In a real kernel you'd use x86_64::structures::paging types.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct VirtAddr(pub usize);

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct PhysAddr(pub usize);

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Page(pub VirtAddr);

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Frame(pub PhysAddr);

// Placeholder mapper and allocator traits. Replace with your project's concrete types.
pub trait Mapper {
    /// Return Some(frame) if the page is mapped, else None
    fn translate_page(&self, page: Page) -> Option<Frame>;

    /// Map page -> frame. Unsafe because it's low-level.
    unsafe fn map_to(&mut self, page: Page, frame: Frame) -> Result<Flush, MapError>;

    /// Unmap page. Unsafe.
    unsafe fn unmap(&mut self, page: Page) -> Result<Flush, MapError>;
}

pub trait FrameAllocator {
    fn allocate_frame(&mut self) -> Option<Frame>;
}

#[derive(Debug)]
pub struct MapError;

pub struct Flush(pub PhantomData<u8>);
impl Flush {
    pub fn flush(self) {}
}

/// Map behavior when an existing mapping is found.
pub enum OnExisting {
    SkipIfSame,   // if same frame -> skip, if different -> Err
    Replace,      // unmap then map
}

/// Safe helper: map a page to a physical frame, avoiding PageAlreadyMapped by checking first.
/// - mapper: your page table mapper
/// - allocator: frame allocator (only used if you need to allocate frames)
/// - page/frame: addresses
/// - on_existing: behavior when a mapping already exists
pub fn map_page_checked<M: Mapper, A: FrameAllocator>(
    mapper: &mut M,
    _allocator: &mut A,
    page: Page,
    frame: Frame,
    on_existing: OnExisting,
) -> Result<(), MapError> {
    if let Some(existing) = mapper.translate_page(page) {
        if existing == frame {
            // already mapped to the desired frame
            return Ok(());
        }
        match on_existing {
            OnExisting::SkipIfSame => return Err(MapError),
            OnExisting::Replace => {
                // unmap then map
                unsafe { mapper.unmap(page)? }.flush();
                unsafe { mapper.map_to(page, frame)? }.flush();
                return Ok(());
            }
        }
    }

    // Not mapped yet: map directly
    unsafe { mapper.map_to(page, frame)? }.flush();
    Ok(())
}
