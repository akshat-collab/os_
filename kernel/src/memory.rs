//! Advanced Memory Management System
//! Provides virtual memory, paging, heap allocation, and memory protection

use bootloader::bootinfo::{MemoryMap, MemoryRegionType};
use linked_list_allocator::LockedHeap;
use x86_64::{
    structures::paging::{
        mapper::MapToError, FrameAllocator, Mapper, Page, PageTable, PageTableFlags,
        PhysFrame, Size4KiB, UnusedPhysFrame,
    },
    PhysAddr, VirtAddr,
};
use spin::{Mutex, RwLock};
use alloc::{collections::BTreeMap, vec::Vec};
use core::sync::atomic::{AtomicUsize, Ordering};

/// Global heap allocator
#[global_allocator]
static ALLOCATOR: LockedHeap = LockedHeap::empty();

/// Heap start and size constants
pub const HEAP_START: usize = 0x_4444_4444_0000;
pub const HEAP_SIZE: usize = 100 * 1024; // 100 KiB

/// Memory statistics
pub static MEMORY_STATS: Mutex<MemoryStats> = Mutex::new(MemoryStats::new());

/// Memory allocation statistics
#[derive(Debug, Clone, Copy)]
pub struct MemoryStats {
    pub total_memory: usize,
    pub used_memory: usize,
    pub free_memory: usize,
    pub heap_allocations: usize,
    pub heap_deallocations: usize,
    pub page_faults: usize,
}

impl MemoryStats {
    pub const fn new() -> Self {
        Self {
            total_memory: 0,
            used_memory: 0,
            free_memory: 0,
            heap_allocations: 0,
            heap_deallocations: 0,
            page_faults: 0,
        }
    }

    pub fn update_allocation(&mut self, size: usize) {
        self.heap_allocations += 1;
        self.used_memory += size;
        if self.free_memory >= size {
            self.free_memory -= size;
        }
    }

    pub fn update_deallocation(&mut self, size: usize) {
        self.heap_deallocations += 1;
        if self.used_memory >= size {
            self.used_memory -= size;
        }
        self.free_memory += size;
    }
}

/// Virtual Memory Manager
pub struct VirtualMemoryManager {
    page_table: PageTable,
    frame_allocator: BootInfoFrameAllocator,
    allocated_pages: BTreeMap<VirtAddr, (usize, PageTableFlags)>,
}

/// Frame allocator using bootloader's memory map
pub struct BootInfoFrameAllocator {
    memory_map: &'static MemoryMap,
    next: usize,
}

impl BootInfoFrameAllocator {
    pub unsafe fn init(memory_map: &'static MemoryMap) -> Self {
        BootInfoFrameAllocator {
            memory_map,
            next: 0,
        }
    }

    fn usable_frames(&self) -> impl Iterator<Item = PhysFrame> {
        let regions = self.memory_map.iter();
        let usable_regions = regions
            .filter(|r| r.region_type == MemoryRegionType::Usable);

        let addr_ranges = usable_regions
            .map(|r| r.range.start_addr()..r.range.end_addr());

        let frame_addresses = addr_ranges.flat_map(|r| r.step_by(4096));

        frame_addresses.map(|addr| PhysFrame::containing_address(PhysAddr::new(addr)))
    }
}

unsafe impl FrameAllocator<Size4KiB> for BootInfoFrameAllocator {
    fn allocate_frame(&mut self) -> Option<UnusedPhysFrame> {
        let frame = self.usable_frames().nth(self.next);
        self.next += 1;
        frame.map(|f| unsafe { UnusedPhysFrame::new(f) })
    }
}

/// Memory Protection System
pub struct MemoryProtection {
    protected_regions: RwLock<Vec<ProtectedRegion>>,
    guard_pages: RwLock<Vec<Page>>,
}

#[derive(Debug, Clone)]
pub struct ProtectedRegion {
    pub start: VirtAddr,
    pub end: VirtAddr,
    pub permissions: PageTableFlags,
    pub name: &'static str,
}

impl MemoryProtection {
    pub fn new() -> Self {
        Self {
            protected_regions: RwLock::new(Vec::new()),
            guard_pages: RwLock::new(Vec::new()),
        }
    }

    pub fn protect_region(
        &self,
        start: VirtAddr,
        size: usize,
        permissions: PageTableFlags,
        name: &'static str,
    ) {
        let end = start + size;
        let region = ProtectedRegion {
            start,
            end,
            permissions,
            name,
        };
        self.protected_regions.write().push(region);
    }

    pub fn add_guard_page(&self, page: Page) {
        self.guard_pages.write().push(page);
    }

    pub fn check_access(&self, addr: VirtAddr, requested_flags: PageTableFlags) -> bool {
        let regions = self.protected_regions.read();
        for region in regions.iter() {
            if addr >= region.start && addr < region.end {
                return region.permissions.contains(requested_flags);
            }
        }
        true // Allow access if not in protected region
    }
}

/// NUMA (Non-Uniform Memory Access) support
pub struct NumaManager {
    nodes: Vec<NumaNode>,
    current_node: AtomicUsize,
}

#[derive(Debug)]
pub struct NumaNode {
    pub id: usize,
    pub memory_start: PhysAddr,
    pub memory_size: usize,
    pub cpu_mask: u64,
}

impl NumaManager {
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            current_node: AtomicUsize::new(0),
        }
    }

    pub fn add_node(&mut self, node: NumaNode) {
        self.nodes.push(node);
    }

    pub fn get_preferred_node(&self) -> Option<&NumaNode> {
        let current = self.current_node.load(Ordering::Relaxed);
        self.nodes.get(current)
    }

    pub fn set_current_node(&self, node_id: usize) {
        if node_id < self.nodes.len() {
            self.current_node.store(node_id, Ordering::Relaxed);
        }
    }
}

/// Initialize heap allocator
pub fn init_heap(
    mapper: &mut impl Mapper<Size4KiB>,
    frame_allocator: &mut impl FrameAllocator<Size4KiB>,
) -> Result<(), MapToError<Size4KiB>> {
    let page_range = {
        let heap_start = VirtAddr::new(HEAP_START as u64);
        let heap_end = heap_start + HEAP_SIZE - 1u64;
        let heap_start_page = Page::containing_address(heap_start);
        let heap_end_page = Page::containing_address(heap_end);
        Page::range_inclusive(heap_start_page, heap_end_page)
    };

    for page in page_range {
        let frame = frame_allocator
            .allocate_frame()
            .ok_or(MapToError::FrameAllocationFailed)?;
        let flags = PageTableFlags::PRESENT | PageTableFlags::WRITABLE;
        unsafe {
            mapper.map_to(page, frame, flags, frame_allocator)?.flush();
        }
    }

    unsafe {
        ALLOCATOR.lock().init(HEAP_START, HEAP_SIZE);
    }

    Ok(())
}

/// Initialize memory management system
pub fn init_memory(boot_info: &'static bootloader::BootInfo) {
    use x86_64::structures::paging::PageTable;

    let phys_mem_offset = VirtAddr::new(boot_info.physical_memory_offset);
    let mut mapper = unsafe { init_mapper(phys_mem_offset) };
    let mut frame_allocator = unsafe { BootInfoFrameAllocator::init(&boot_info.memory_map) };

    init_heap(&mut mapper, &mut frame_allocator)
        .expect("heap initialization failed");

    // Initialize memory statistics
    let mut stats = MEMORY_STATS.lock();
    stats.total_memory = calculate_total_memory(&boot_info.memory_map);
    stats.free_memory = stats.total_memory;

    log::info!("Memory management initialized");
    log::info!("Total memory: {} MB", stats.total_memory / (1024 * 1024));
}

/// Initialize page table mapper
unsafe fn init_mapper(physical_memory_offset: VirtAddr) -> impl Mapper<Size4KiB> {
    use x86_64::structures::paging::PageTable;

    let level_4_table = active_level_4_table(physical_memory_offset);
    x86_64::structures::paging::MappedPageTable::new(level_4_table, physical_memory_offset)
}

/// Get active level 4 page table
unsafe fn active_level_4_table(physical_memory_offset: VirtAddr) -> &'static mut PageTable {
    use x86_64::registers::control::Cr3;

    let (level_4_table_frame, _) = Cr3::read();
    let phys = level_4_table_frame.start_address();
    let virt = physical_memory_offset + phys.as_u64();
    let page_table_ptr: *mut PageTable = virt.as_mut_ptr();
    &mut *page_table_ptr
}

/// Calculate total memory from memory map
fn calculate_total_memory(memory_map: &MemoryMap) -> usize {
    memory_map
        .iter()
        .filter(|region| region.region_type == MemoryRegionType::Usable)
        .map(|region| region.range.end_addr() - region.range.start_addr())
        .sum::<u64>() as usize
}

/// Memory defragmentation
pub fn defragment_memory() {
    // Placeholder for memory defragmentation algorithm
    log::info!("Memory defragmentation started");
    // Implementation would involve:
    // 1. Identifying fragmented regions
    // 2. Moving allocations to consolidate free space
    // 3. Updating page tables
    log::info!("Memory defragmentation completed");
}

/// Get current memory usage
pub fn get_memory_usage() -> MemoryStats {
    *MEMORY_STATS.lock()
}

/// Memory test function
pub fn test_memory_allocation() {
    use alloc::{vec, vec::Vec};
    
    log::info!("Testing memory allocation...");
    
    // Test basic allocation
    let mut vec = Vec::new();
    for i in 0..1000 {
        vec.push(i);
    }
    
    // Test large allocation
    let large_vec = vec![0u8; 50 * 1024]; // 50KB
    
    log::info!("Memory allocation test passed");
}

use x86_64::{
    structures::paging::{PageTable, OffsetPageTable, Page, PhysFrame, Mapper, Size4KiB, FrameAllocator},
    VirtAddr, PhysAddr,
};
use bootloader::bootinfo::{MemoryMap, MemoryRegionType};

/// Initialize a new OffsetPageTable.
pub unsafe fn init(physical_memory_offset: VirtAddr) -> OffsetPageTable<'static> {
    let level_4_table = active_level_4_table(physical_memory_offset);
    OffsetPageTable::new(level_4_table, physical_memory_offset)
}

unsafe fn active_level_4_table(physical_memory_offset: VirtAddr)
    -> &'static mut PageTable
{
    use x86_64::registers::control::Cr3;

    let (level_4_table_frame, _) = Cr3::read();

    let phys = level_4_table_frame.start_address();
    let virt = physical_memory_offset + phys.as_u64();
    let page_table_ptr: *mut PageTable = virt.as_mut_ptr();

    &mut *page_table_ptr
}

pub struct BootInfoFrameAllocator {
    memory_map: &'static MemoryMap,
    next: usize,
}

impl BootInfoFrameAllocator {
    pub unsafe fn init(memory_map: &'static MemoryMap) -> Self {
        BootInfoFrameAllocator {
            memory_map,
            next: 0,
        }
    }

    fn usable_frames(&self) -> impl Iterator<Item = PhysFrame> {
        let regions = self.memory_map.iter();
        let usable_regions = regions
            .filter(|r| r.region_type == MemoryRegionType::Usable);
        let addr_ranges = usable_regions
            .map(|r| r.range.start_addr()..r.range.end_addr());
        let frame_addresses = addr_ranges.flat_map(|r| r.step_by(4096));
        frame_addresses.map(|addr| PhysFrame::containing_address(PhysAddr::new(addr)))
    }
}

unsafe impl FrameAllocator<Size4KiB> for BootInfoFrameAllocator {
    fn allocate_frame(&mut self) -> Option<PhysFrame> {
        let frame = self.usable_frames().nth(self.next);
        self.next += 1;
        frame
    }
}
