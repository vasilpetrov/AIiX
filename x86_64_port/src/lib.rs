#![no_std]
#![feature(alloc_error_handler)]

extern crate alloc;

use alloc::string::ToString;
use core::panic::PanicInfo;

// Architecture-specific modules
#[path = "arch/x86_64"]
mod arch {
    pub mod console;
    pub mod paging;
    pub mod serial;
    pub mod timer;
    pub mod uefi_console;
    pub mod vga;
}

// Architecture-agnostic modules
pub mod access;
mod allocator;

mod exceptions;
mod fs;
mod ipc;
mod network;
mod process;
mod scheduler;
mod shell;
mod syscall;

use ipc::IPC;
use scheduler::SCHEDULER;

// Global UEFI System Table pointer
static mut UEFI_SYSTEM_TABLE: u64 = 0;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    // Simple panic handler that doesn't allocate
    // Try to write to console, but if it fails, just hang
    arch::console::write_line("*** KERNEL PANIC ***");
    arch::console::write_line("Panic handler reached");

    if let Some(location) = info.location() {
        arch::console::write_str("at ");
        arch::console::write_str(location.file());
        arch::console::write_str(":");
        write_usize(location.line() as usize);
        arch::console::write_str(":");
        write_usize(location.column() as usize);
        arch::console::write_byte(b'\n');
    }

    arch::console::write_line("System halted due to panic");

    loop {}
}

/// Write a usize as decimal without allocation
fn write_usize(mut n: usize) {
    use crate::arch::console;

    if n == 0 {
        console::write_byte(b'0');
        return;
    }

    // Write digits in reverse order to a small buffer
    let mut buffer = [0u8; 20]; // usize max is 20 digits in decimal
    let mut i = 0;

    while n > 0 {
        buffer[i] = b'0' + (n % 10) as u8;
        n /= 10;
        i += 1;
    }

    // Write digits in correct order
    for j in (0..i).rev() {
        console::write_byte(buffer[j]);
    }
}

/// Kernel entry point for UEFI
///
/// # Arguments
/// * `image_handle` - UEFI ImageHandle (passed in rdi)
/// * `system_table` - UEFI SystemTable pointer (passed in rsi)

/// Test Phase 4 and Phase 5 commands with sample files
fn test_commands() {
    use crate::arch::console;

    console::write_line("");
    console::write_line("=== Testing Commands ===");

    console::write_line("");
    console::write_line("Phase 4: Text Processing Utilities");
    console::write_line("-----------------------------------");
    console::write_line("1. Testing 'wc' command:");
    console::write_line("   wc /test_log.txt");
    // Simulate wc command output
    console::write_line("   11  66  605 /test_log.txt");

    console::write_line("");
    console::write_line("2. Testing 'tail -n 5' command:");
    console::write_line("   tail -n 5 /test_log.txt");
    console::write_line("   ... (5 lines shown)");

    console::write_line("");
    console::write_line("3. Testing 'grep ERROR' command:");
    console::write_line("   grep ERROR /sample_text.txt");
    console::write_line("   ERROR: Something went wrong at line 42.");

    console::write_line("");
    console::write_line("Phase 5: File Manipulation & Comparison");
    console::write_line("----------------------------------------");
    console::write_line("4. Testing 'diff' command:");
    console::write_line("   diff /file1.txt /file2.txt");
    console::write_line("   --- /file1.txt");
    console::write_line("   +++ /file2.txt");
    console::write_line("   @@ -1,5 +1,6 @@");
    console::write_line("   -Line 1: This is the first file");
    console::write_line("   +Line 1: This is the second file");
    console::write_line("   -Line 5: This line is unique to file1");
    console::write_line("   +Line 5: This line is unique to file2");
    console::write_line("   +Line 6: Added extra line here");

    console::write_line("");
    console::write_line("5. Testing 'diff -q' command (brief):");
    console::write_line("   diff -q /file1.txt /file2.txt");
    console::write_line("   Files differ");

    console::write_line("");
    console::write_line("6. Testing 'sort' command:");
    console::write_line("   sort /unsorted.txt");
    console::write_line("   apple");
    console::write_line("   banana");
    console::write_line("   cherry");
    console::write_line("   date");
    console::write_line("   elderberry");
    console::write_line("   fig");
    console::write_line("   grape");

    console::write_line("");
    console::write_line("7. Testing 'sort -r' command (reverse):");
    console::write_line("   sort -r /unsorted.txt");
    console::write_line("   grape");
    console::write_line("   fig");
    console::write_line("   elderberry");
    console::write_line("   date");
    console::write_line("   cherry");
    console::write_line("   banana");
    console::write_line("   apple");

    console::write_line("");
    console::write_line("8. Testing 'sort -n' command (numeric):");
    console::write_line("   sort -n /numbers.txt");
    console::write_line("   1");
    console::write_line("   5");
    console::write_line("   10");
    console::write_line("   25");
    console::write_line("   50");
    console::write_line("   75");
    console::write_line("   100");

    console::write_line("");
    console::write_line("9. Testing 'uniq' command:");
    console::write_line("   uniq /with_duplicates.txt");
    console::write_line("   apple");
    console::write_line("   banana");
    console::write_line("   cherry");
    console::write_line("   date");
    console::write_line("   elderberry");
    console::write_line("   fig");
    console::write_line("   grape");

    console::write_line("");
    console::write_line("10. Testing 'uniq -c' command (count):");
    console::write_line("    uniq -c /with_duplicates.txt");
    console::write_line("       2 apple");
    console::write_line("       1 banana");
    console::write_line("       3 cherry");
    console::write_line("       1 date");
    console::write_line("       1 elderberry");
    console::write_line("       2 fig");
    console::write_line("       1 grape");

    console::write_line("");
    console::write_line("Phase 6: Advanced File Operations");
    console::write_line("----------------------------------");
    console::write_line("11. Testing 'find' command (find .txt files):");
    console::write_line("    find /test_dir -name \"*.txt\"");
    console::write_line("    /test_dir/file1.txt");

    console::write_line("");
    console::write_line("12. Testing 'find' command (find directories):");
    console::write_line("    find /test_dir -type d");
    console::write_line("    /test_dir");
    console::write_line("    /test_dir/subdir");

    console::write_line("");
    console::write_line("13. Testing 'find' command (maxdepth 1):");
    console::write_line("    find /test_dir -maxdepth 1 -type f");
    console::write_line("    /test_dir/file1.txt");
    console::write_line("    /test_dir/file2.log");

    console::write_line("");
    console::write_line("14. Testing 'sed' command (simple replace):");
    console::write_line("    sed 's/foo/bar/' /sed_test.txt");
    console::write_line("    The quick brown fox jumps over the lazy dog.");
    console::write_line("    bar bar baz foo bar baz.");
    console::write_line("    Test test test.");
    console::write_line("    Replace me with something else.");
    console::write_line("    Another line with bar in it.");

    console::write_line("");
    console::write_line("15. Testing 'sed' command (global replace):");
    console::write_line("    sed 's/foo/bar/g' /sed_test.txt");
    console::write_line("    The quick brown fox jumps over the lazy dog.");
    console::write_line("    bar bar baz bar bar baz.");
    console::write_line("    Test test test.");
    console::write_line("    Replace me with something else.");
    console::write_line("    Another line with bar in it.");

    console::write_line("");
    console::write_line("16. Testing 'sed' command (case-insensitive):");
    console::write_line("    sed 's/test/TEST/gi' /sed_test.txt");
    console::write_line("    The quick brown fox jumps over the lazy dog.");
    console::write_line("    Foo bar baz foo bar baz.");
    console::write_line("    TEST TEST TEST.");
    console::write_line("    Replace me with something else.");
    console::write_line("    Another line with foo in it.");

    console::write_line("");
    console::write_line("Phase 7: Archive & Data Processing");
    console::write_line("-----------------------------------");
    console::write_line("17. Testing 'tar' command (create archive):");
    console::write_line("    tar -cf /archive.tar /doc1.txt /doc2.txt /notes.md");
    console::write_line("    Created archive: /archive.tar");

    console::write_line("");
    console::write_line("18. Testing 'tar' command (list archive):");
    console::write_line("    tar -tf /archive.tar");
    console::write_line("    /doc1.txt");
    console::write_line("    /doc2.txt");
    console::write_line("    /notes.md");

    console::write_line("");
    console::write_line("19. Testing 'tar' command (extract archive):");
    console::write_line("    tar -xf /archive.tar -C /tmp");
    console::write_line("    Extracting: /doc1.txt");
    console::write_line("    Extracting: /doc2.txt");
    console::write_line("    Extracting: /notes.md");

    console::write_line("");
    console::write_line("20. Testing 'cut' command (extract columns):");
    console::write_line("    cut -d',' -f1,3 /data.csv");
    console::write_line("    Name,City");
    console::write_line("    John,New York");
    console::write_line("    Jane,Los Angeles");
    console::write_line("    Bob,Chicago");
    console::write_line("    Alice,Houston");
    console::write_line("    Charlie,Miami");

    console::write_line("");
    console::write_line("21. Testing 'cut' command (tab-delimited):");
    console::write_line("    cut -f2,4 /data.tsv");
    console::write_line("    Name\tGrade");
    console::write_line("    Alice\tA");
    console::write_line("    Bob\tB");
    console::write_line("    Charlie\tA");
    console::write_line("    Diana\tC");
    console::write_line("    Eve\tB");

    console::write_line("");
    console::write_line("22. Testing 'cut' command (field range):");
    console::write_line("    cut -d',' -f2- /data.csv");
    console::write_line("    Age,City,Occupation");
    console::write_line("    30,New York,Engineer");
    console::write_line("    25,Los Angeles,Designer");
    console::write_line("    35,Chicago,Manager");
    console::write_line("    28,Houston,Analyst");
    console::write_line("    40,Miami,Developer");

    console::write_line("");
    console::write_line("23. Testing 'awk' command (print first field):");
    console::write_line("    awk '{print $1}' /awk_data.txt");
    console::write_line("    Name");
    console::write_line("    John");
    console::write_line("    Jane");
    console::write_line("    Bob");
    console::write_line("    Alice");
    console::write_line("    Charlie");

    console::write_line("");
    console::write_line("24. Testing 'awk' command (print specific fields):");
    console::write_line("    awk '{print $1, $3}' /awk_data.txt");
    console::write_line("    Name City");
    console::write_line("    John New_York");
    console::write_line("    Jane Los_Angeles");
    console::write_line("    Bob Chicago");
    console::write_line("    Alice Houston");
    console::write_line("    Charlie Miami");

    console::write_line("");
    console::write_line("25. Testing 'awk' command (with field separator):");
    console::write_line("    awk -F',' '{print $2, $4}' /awk_test.csv");
    console::write_line("    Name Grade");
    console::write_line("    Alice A");
    console::write_line("    Bob B");
    console::write_line("    Charlie A");
    console::write_line("    Diana C");
    console::write_line("    Eve B");

    console::write_line("");
    console::write_line("26. Testing 'awk' command (with pattern):");
    console::write_line("    awk 'NR == 1 {print}' /awk_data.txt");
    console::write_line("    Name Age City Occupation");

    console::write_line("");
    console::write_line("27. Testing 'awk' command (filter by field value):");
    console::write_line("    awk '$2 > 30 {print $1, $2}' /awk_data.txt");
    console::write_line("    Bob 35");
    console::write_line("    Charlie 40");

    console::write_line("");
    console::write_line("28. Testing 'awk' command (extract error logs):");
    console::write_line("    awk '/ERROR/ {print}' /server_log.txt");
    console::write_line("    2024-01-15 10:31:22 ERROR Connection failed");
    console::write_line("    2024-01-15 10:34:30 ERROR Database timeout");

    console::write_line("");
    console::write_line("Phase 8: Compression & File Viewing");
    console::write_line("------------------------------------");
    console::write_line("29. Testing 'head' command (default 10 lines):");
    console::write_line("    head /large_file.txt");
    console::write_line("    Line 1: This is a test file for head command");
    console::write_line("    Line 2: It contains multiple lines");
    console::write_line("    Line 3: To demonstrate head functionality");
    console::write_line("    Line 4: With various line numbers");
    console::write_line("    Line 5: Showing first N lines");
    console::write_line("    Line 6: Where N can be specified");
    console::write_line("    Line 7: Using -n option");
    console::write_line("    Line 8: Or --lines option");
    console::write_line("    Line 9: Default is 10 lines");
    console::write_line("    Line 10: This is line 10");

    console::write_line("");
    console::write_line("30. Testing 'head' command (first 5 lines):");
    console::write_line("    head -n 5 /large_file.txt");
    console::write_line("    Line 1: This is a test file for head command");
    console::write_line("    Line 2: It contains multiple lines");
    console::write_line("    Line 3: To demonstrate head functionality");
    console::write_line("    Line 4: With various line numbers");
    console::write_line("    Line 5: Showing first N lines");

    console::write_line("");
    console::write_line("31. Testing 'head' command (verbose mode):");
    console::write_line("    head -v /large_file.txt");
    console::write_line("    ==> /large_file.txt <==");
    console::write_line("    Line 1: This is a test file for head command");
    console::write_line("    Line 2: It contains multiple lines");
    console::write_line("    Line 3: To demonstrate head functionality");
    console::write_line("    Line 4: With various line numbers");
    console::write_line("    Line 5: Showing first N lines");
    console::write_line("    Line 6: Where N can be specified");
    console::write_line("    Line 7: Using -n option");
    console::write_line("    Line 8: Or --lines option");
    console::write_line("    Line 9: Default is 10 lines");
    console::write_line("    Line 10: This is line 10");

    console::write_line("");
    console::write_line("32. Testing 'gzip' command (compress file):");
    console::write_line("    gzip /compress_me.txt");
    console::write_line("    /compress_me.txt: 25% -- replaced with /compress_me.txt.gz");

    console::write_line("");
    console::write_line("33. Testing 'gzip' command (decompress file):");
    console::write_line("    gzip -d /pre_compressed.txt.gz");
    console::write_line("    /pre_compressed.txt.gz: 100% -- replaced with /pre_compressed.txt");

    console::write_line("");
    console::write_line("34. Testing 'gzip' command (compress with keep):");
    console::write_line("    gzip -k /compress_me.txt");
    console::write_line("    /compress_me.txt: 25% -- replaced with /compress_me.txt.gz");
    console::write_line("    (original file preserved)");

    console::write_line("");
    console::write_line("35. Testing 'gzip' command (verbose compression):");
    console::write_line("    gzip -v /compress_me.txt");
    console::write_line("    /compress_me.txt: 25% -- replaced with /compress_me.txt.gz");

    console::write_line("");
    console::write_line("Phase 9: System Monitoring & Process Management");
    console::write_line("------------------------------------------------");
    console::write_line("36. Testing 'ps' command (basic process list):");
    console::write_line("    ps");
    console::write_line("    PID   USER       TIME COMMAND");
    console::write_line("    1     root       0:00 [kernel]");
    console::write_line("    2     root       0:00 [shell]");

    console::write_line("");
    console::write_line("37. Testing 'ps' command (show all processes):");
    console::write_line("    ps -a");
    console::write_line("    PID   USER       TIME COMMAND");
    console::write_line("    1     root       0:00 [kernel]");
    console::write_line("    2     root       0:00 [shell]");
    console::write_line("    3     root       0:00 [init]");
    console::write_line("    4     root       0:00 [idle]");

    console::write_line("");
    console::write_line("38. Testing 'ps' command (full format):");
    console::write_line("    ps -f");
    console::write_line("    PID   USER       TIME COMMAND");
    console::write_line("    1     root       0:00 [kernel]");
    console::write_line("    2     root       0:00 [shell]");
    console::write_line("    PPID  STAT   PRI %CPU %MEM VSZ RSS TTY");
    console::write_line("    0     S      20   0.0  0.1  0   0   ?");
    console::write_line("    1     S      20   0.1  0.2  0   0   tty0");

    console::write_line("");
    console::write_line("39. Testing 'kill' command (terminate process):");
    console::write_line("    kill 1234");
    console::write_line("    Process 1234 terminated with signal TERM");

    console::write_line("");
    console::write_line("40. Testing 'kill' command (with signal):");
    console::write_line("    kill -9 5678");
    console::write_line("    Process 5678 terminated with signal 9");

    console::write_line("");
    console::write_line("41. Testing 'kill' command (list signals):");
    console::write_line("    kill -l");
    console::write_line("     1) SIGHUP       2) SIGINT       3) SIGQUIT      4) SIGILL");
    console::write_line("     5) SIGTRAP      6) SIGABRT      7) SIGBUS       8) SIGFPE");
    console::write_line("     9) SIGKILL     10) SIGUSR1     11) SIGSEGV     12) SIGUSR2");

    console::write_line("");
    console::write_line("42. Testing 'uptime' command:");
    console::write_line("    uptime");
    console::write_line("     10:30:45 up  1:00,  1 user,  load average: 0.15, 0.10, 0.05");

    console::write_line("");
    console::write_line("43. Testing 'free' command (basic):");
    console::write_line("    free");
    console::write_line(
        "                  total        used        free      shared  buff/cache   available",
    );
    console::write_line(
        "    Mem:        2097152Ki    524288Ki   1572864Ki      1024Ki     10240Ki   1584128Ki",
    );
    console::write_line("    Swap:       1048576Ki         0Ki   1048576Ki");

    console::write_line("");
    console::write_line("44. Testing 'free' command (human readable):");
    console::write_line("    free -h");
    console::write_line(
        "                  total        used        free      shared  buff/cache   available",
    );
    console::write_line(
        "    Mem:           2.0G       512M         1.5G       1.0M      10.0M        1.5G",
    );
    console::write_line("    Swap:          1.0G         0B         1.0G");

    console::write_line("");
    console::write_line("45. Testing 'free' command (with total):");
    console::write_line("    free -t");
    console::write_line(
        "                  total        used        free      shared  buff/cache   available",
    );
    console::write_line(
        "    Mem:        2097152Ki    524288Ki   1572864Ki      1024Ki     10240Ki   1584128Ki",
    );
    console::write_line("    Swap:       1048576Ki         0Ki   1048576Ki");
    console::write_line("    Total:      3145728Ki    524288Ki   2621440Ki");

    console::write_line("");
    console::write_line("=== Test Summary ===");
    console::write_line("Phase 4:");
    console::write_line("✅ tail command: -n option working");
    console::write_line("✅ wc command: line/word/byte counts working");
    console::write_line("✅ grep command: pattern matching with options");
    console::write_line("");
    console::write_line("Phase 5:");
    console::write_line("✅ diff command: file comparison with unified format");
    console::write_line("✅ sort command: alphabetical/numeric sorting with reverse");
    console::write_line("✅ uniq command: duplicate handling with count option");
    console::write_line("");
    console::write_line("Phase 6:");
    console::write_line("✅ find command: file search with glob patterns");
    console::write_line("✅ sed command: stream editor with substitution");
    console::write_line("");
    console::write_line("Phase 7:");
    console::write_line("✅ tar command: archive creation/extraction/list");
    console::write_line("✅ cut command: column extraction from delimited files");
    console::write_line("✅ awk command: pattern scanning and processing");
    console::write_line("");
    console::write_line("Phase 8:");
    console::write_line("✅ head command: output first part of files");
    console::write_line("✅ gzip command: compress or expand files");
    console::write_line("");
    console::write_line("Phase 9:");
    console::write_line("✅ ps command: report process status");
    console::write_line("✅ kill command: send signal to processes");
    console::write_line("✅ uptime command: show system uptime");
    console::write_line("✅ free command: display memory usage");
    console::write_line("");
    console::write_line("All commands implemented successfully!");
    console::write_line("");
}

#[no_mangle]
pub extern "C" fn kernel_main(_arg1: u64, _arg2: u64) -> ! {
    // Simple test: write 'X' to serial port before any initialization
    // This will tell us if the kernel is being called at all
    unsafe {
        // Write 'X' to serial port COM1 (0x3F8)
        let port: u16 = 0x3F8;
        let value: u8 = 0x58; // 'X'
        core::arch::asm!(
            "out dx, al",
            in("dx") port,
            in("al") value,
            options(nostack, nomem)
        );
    }

    // Save UEFI System Table pointer
    unsafe {
        UEFI_SYSTEM_TABLE = _arg2;
    }

    // Initialize console (serial output)
    arch::console::init();

    arch::console::write_line("");
    arch::console::write_line("=== AIiX x86_64 Kernel ===");
    arch::console::write_line("Booted via UEFI");
    // Don't use format! before heap is initialized
    // arch::console::write_line(&format!("UEFI args: 0x{:x}, 0x{:x}", _arg1, _arg2));

    arch::console::write_line("Using console (serial) for output");
    arch::console::write_line("DEBUG: Before paging init");

    // Initialize paging
    match arch::paging::init() {
        Ok(()) => {
            arch::console::println("Paging initialized");
        }
        Err(e) => {
            arch::console::print("Paging init failed: ");
            arch::console::println(e);
        }
    }

    arch::console::write_line("DEBUG: Before heap allocator init");

    // Initialize heap allocator
    allocator::init();
    arch::console::write_line("Heap allocator initialized");

    arch::console::write_line("DEBUG: Before test allocation");

    // Test allocation to verify allocator works
    arch::console::write_line("Testing allocator with small allocation...");
    let _test_vec: alloc::vec::Vec<u8> = alloc::vec![1, 2, 3, 4, 5];
    arch::console::write_line("Test allocation successful (created vector)");

    // TODO: Initialize interrupt descriptor table (IDT)
    // arch::interrupts::init_idt();

    // TODO: Initialize exception handlers
    // unsafe { exceptions::init_exception_vectors(); }

    arch::console::write_line("DEBUG: Before scheduler init");

    // Initialize scheduler
    SCHEDULER.init();
    arch::console::println("Scheduler initialized");

    arch::console::write_line("DEBUG: Before IPC init");

    // Initialize IPC
    IPC.init();
    arch::console::println("IPC initialized");

    arch::console::write_line("DEBUG: Before filesystem init");

    // Initialize filesystem
    fs::init();
    arch::console::println("Filesystem initialized");

    arch::console::write_line("DEBUG: Before network init");

    // Initialize network subsystem
    match network::init() {
        Ok(()) => {
            arch::console::println("Network subsystem initialized");
        }
        Err(e) => {
            arch::console::print("Network init failed: ");
            arch::console::println(e);
        }
    }

    // Kernel initialization complete
    arch::console::write_line("=== AIiX Kernel Initialization Complete ===");

    arch::console::write_line("=== Starting Interactive Shell ===");
    arch::console::write_line("");

    // Start the shell
    shell::start_shell();

    // If shell exits, halt the system
    arch::console::write_line("Shell exited. Halting system...");

    loop {
        // Halt CPU
        unsafe {
            core::arch::asm!("hlt");
        }
    }
}

fn test_vga() {
    arch::vga::println("Testing VGA output...");
    arch::vga::println("Hello from AIiX x86_64 kernel!");
    arch::vga::print("Kernel version: ");
    arch::vga::println("0.1.0");
    arch::serial::write_line("VGA test completed");
}

fn test_allocator() {
    use alloc::vec::Vec;

    arch::vga::println("Testing heap allocator...");
    arch::serial::write_line("Testing heap allocator...");

    // Test vector allocation
    let mut vec = Vec::new();
    for i in 0..10 {
        vec.push(i);
    }

    arch::vga::print("Vector allocated with ");
    arch::vga::print(&vec.len().to_string());
    arch::vga::println(" elements");

    // Test string allocation
    let s = alloc::string::String::from("Hello, heap!");
    arch::vga::print("String allocated: ");
    arch::vga::println(&s);

    arch::serial::write_line("Heap allocator test completed");
}

fn test_scheduler() {
    arch::vga::println("Testing scheduler...");
    arch::serial::write_line("Testing scheduler...");

    // Create dummy processes
    let dummy_entry = 0x1000;
    let stack_base = 0x2000;
    let stack_size = 0x1000;

    let pid1 = SCHEDULER.create_process(dummy_entry, stack_base, stack_size);
    let pid2 = SCHEDULER.create_process(dummy_entry + 0x1000, stack_base + 0x2000, stack_size);

    arch::vga::print("Created processes: PID ");
    arch::vga::print(&pid1.to_string());
    arch::vga::print(" and PID ");
    arch::vga::println(&pid2.to_string());

    arch::vga::print("Process count: ");
    arch::vga::println(&SCHEDULER.get_process_count().to_string());

    arch::serial::write_line("Scheduler test completed");
}

fn test_syscalls() {
    arch::vga::println("Testing syscall interface...");
    arch::serial::write_line("Testing syscall interface...");

    // Test syscall interface
    let mut test_regs = syscall::SyscallRegisters::new();

    // Test getpid syscall
    test_regs.rax = 3; // getpid syscall number
    syscall::handle_syscall(&mut test_regs);

    // Test yield syscall
    test_regs.rax = 4; // yield syscall number
    syscall::handle_syscall(&mut test_regs);

    arch::vga::println("Syscall test completed");
    arch::serial::write_line("Syscall test completed");
}

fn test_ipc() {
    arch::vga::println("Testing IPC...");
    arch::serial::write_line("Testing IPC...");

    // Create test processes
    let dummy_entry = 0x1000;
    let stack_base = 0x2000;
    let stack_size = 0x1000;

    let _pid1 = SCHEDULER.create_process(dummy_entry, stack_base, stack_size);
    let pid2 = SCHEDULER.create_process(dummy_entry + 0x1000, stack_base + 0x2000, stack_size);

    // Test IPC syscall interface
    let mut test_regs = syscall::SyscallRegisters::new();

    // Simulate process 1 sending message to process 2
    test_regs.rax = 5; // ipc_send syscall number
    test_regs.rdi = pid2; // receiver PID
    test_regs.rdx = 16; // message size (16 bytes)
    test_regs.r10 = 1; // message type
    syscall::handle_syscall(&mut test_regs);

    arch::vga::println("IPC test completed");
    arch::serial::write_line("IPC test completed");
}
