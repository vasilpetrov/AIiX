#![allow(dead_code)]

mod test {
    use core::mem::size_of;
    
    #[repr(C, packed)]
    struct BtrfsHeader {
        csum: [u8; 32],
        fsid: [u8; 16],
        bytenr: u64,
        flags: u64,
        chunk_tree_uid: [u8; 16],
        generation: u64,
        owner: u64,
        nritems: u32,
        level: u8,
    }
    
    #[test]
    fn test_size() {
        assert_eq!(size_of::<BtrfsHeader>(), 101);
    }
}

fn main() {
    println!("Test passed!");
}
