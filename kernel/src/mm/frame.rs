use spin::Mutex;
use crate::mm::PhysicalAddress;

const PAGE_SIZE: usize = 4096;
const FRAME_COUNT: usize = 1024 * 1024;

static FRAME_ALLOCATOR: Mutex<FrameAllocator> = Mutex::new(FrameAllocator::new());

struct FrameAllocator {
    bitmap: [u64; FRAME_COUNT / 64],
    free_frames: usize,
}

impl FrameAllocator {
    const fn new() -> Self {
        Self {
            bitmap: [0; FRAME_COUNT / 64],
            free_frames: FRAME_COUNT,
        }
    }
    
    fn allocate(&mut self) -> Option<PhysicalAddress> {
        for (i, chunk) in self.bitmap.iter_mut().enumerate() {
            if *chunk != u64::MAX {
                let bit = chunk.trailing_ones() as usize;
                if bit < 64 {
                    *chunk |= 1 << bit;
                    self.free_frames -= 1;
                    return Some(PhysicalAddress::new((i * 64 + bit) * PAGE_SIZE));
                }
            }
        }
        None
    }
    
    fn free(&mut self, addr: PhysicalAddress) {
        let frame = addr.as_usize() / PAGE_SIZE;
        let chunk = frame / 64;
        let bit = frame % 64;
        
        if self.bitmap[chunk] & (1 << bit) != 0 {
            self.bitmap[chunk] &= !(1 << bit);
            self.free_frames += 1;
        }
    }
    
    fn free_count(&self) -> usize {
        self.free_frames
    }
}

pub fn init() {
    let mut allocator = FRAME_ALLOCATOR.lock();
    
    for i in 0..1024 {
        allocator.bitmap[i / 64] |= 1 << (i % 64);
    }
    
    allocator.free_frames = FRAME_COUNT - 1024;
    
    info!("Frame allocator initialized with {} free frames", allocator.free_frames);
}

pub fn allocate_frame() -> Option<PhysicalAddress> {
    FRAME_ALLOCATOR.lock().allocate()
}

pub fn free_frame(addr: PhysicalAddress) {
    FRAME_ALLOCATOR.lock().free(addr)
}

pub fn available_frames() -> usize {
    FRAME_ALLOCATOR.lock().free_count()
}