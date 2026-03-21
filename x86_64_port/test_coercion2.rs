// Test to understand the coercion issue
trait FileSystemTrait {
    fn read_file(&mut self, path: &str) -> Option<()>;
}

struct MockFS;
impl FileSystemTrait for MockFS {
    fn read_file(&mut self, _path: &str) -> Option<()> {
        Some(())
    }
}

fn test() {
    use std::sync::Mutex;

    // Similar to our FS
    let fs: Mutex<Box<dyn FileSystemTrait + Send>> = Mutex::new(Box::new(MockFS));

    let mut guard = fs.lock().unwrap();

    // Try with intermediate cast
    let boxed: &mut Box<dyn FileSystemTrait> = &mut *guard as &mut Box<dyn FileSystemTrait>;
    let trait_obj: &mut dyn FileSystemTrait = &mut **boxed;

    println!("This might work");
}

fn main() {
    test();
}
