#![no_std]
#![feature(lang_items)]

use core::panic::PanicInfo;

#[lang = "eh_personality"]
extern "C" fn eh_personality() {}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[no_mangle]
pub extern "C" fn memset(dest: *mut u8, c: i32, n: usize) -> *mut u8 {
    let mut i = 0;
    while i < n {
        unsafe {
            *dest.add(i) = c as u8;
        }
        i += 1;
    }
    dest
}

#[no_mangle]
pub extern "C" fn memcpy(dest: *mut u8, src: *const u8, n: usize) -> *mut u8 {
    let mut i = 0;
    while i < n {
        unsafe {
            *dest.add(i) = *src.add(i);
        }
        i += 1;
    }
    dest
}

#[no_mangle]
pub extern "C" fn memmove(dest: *mut u8, src: *const u8, n: usize) -> *mut u8 {
    if dest < src as *mut u8 {
        memcpy(dest, src, n)
    } else {
        let mut i = n;
        while i > 0 {
            i -= 1;
            unsafe {
                *dest.add(i) = *src.add(i);
            }
        }
        dest
    }
}

#[no_mangle]
pub extern "C" fn memcmp(s1: *const u8, s2: *const u8, n: usize) -> i32 {
    let mut i = 0;
    while i < n {
        unsafe {
            let a = *s1.add(i);
            let b = *s2.add(i);
            if a != b {
                return a as i32 - b as i32;
            }
        }
        i += 1;
    }
    0
}

#[no_mangle]
pub extern "C" fn strlen(s: *const u8) -> usize {
    let mut len = 0;
    unsafe {
        while *s.add(len) != 0 {
            len += 1;
        }
    }
    len
}

#[no_mangle]
pub extern "C" fn strcpy(dest: *mut u8, src: *const u8) -> *mut u8 {
    let mut i = 0;
    unsafe {
        while *src.add(i) != 0 {
            *dest.add(i) = *src.add(i);
            i += 1;
        }
        *dest.add(i) = 0;
    }
    dest
}

#[no_mangle]
pub extern "C" fn strncpy(dest: *mut u8, src: *const u8, n: usize) -> *mut u8 {
    let mut i = 0;
    unsafe {
        while i < n && *src.add(i) != 0 {
            *dest.add(i) = *src.add(i);
            i += 1;
        }
        while i < n {
            *dest.add(i) = 0;
            i += 1;
        }
    }
    dest
}

#[no_mangle]
pub extern "C" fn strcmp(s1: *const u8, s2: *const u8) -> i32 {
    let mut i = 0;
    unsafe {
        loop {
            let a = *s1.add(i);
            let b = *s2.add(i);
            if a != b || a == 0 {
                return a as i32 - b as i32;
            }
            i += 1;
        }
    }
}

#[no_mangle]
pub extern "C" fn strncmp(s1: *const u8, s2: *const u8, n: usize) -> i32 {
    let mut i = 0;
    unsafe {
        while i < n {
            let a = *s1.add(i);
            let b = *s2.add(i);
            if a != b || a == 0 {
                return a as i32 - b as i32;
            }
            i += 1;
        }
    }
    0
}

#[no_mangle]
pub extern "C" fn strcat(dest: *mut u8, src: *const u8) -> *mut u8 {
    let dest_len = strlen(dest);
    strcpy(unsafe { dest.add(dest_len) }, src);
    dest
}

#[no_mangle]
pub extern "C" fn strncat(dest: *mut u8, src: *const u8, n: usize) -> *mut u8 {
    let dest_len = strlen(dest);
    let mut i = 0;
    unsafe {
        while i < n && *src.add(i) != 0 {
            *dest.add(dest_len + i) = *src.add(i);
            i += 1;
        }
        *dest.add(dest_len + i) = 0;
    }
    dest
}

#[no_mangle]
pub extern "C" fn strchr(s: *const u8, c: i32) -> *const u8 {
    let mut i = 0;
    unsafe {
        loop {
            let ch = *s.add(i);
            if ch == c as u8 {
                return s.add(i);
            }
            if ch == 0 {
                break;
            }
            i += 1;
        }
    }
    core::ptr::null()
}

#[no_mangle]
pub extern "C" fn strrchr(s: *const u8, c: i32) -> *const u8 {
    let len = strlen(s);
    let mut i = len;
    unsafe {
        while i > 0 {
            i -= 1;
            if *s.add(i) == c as u8 {
                return s.add(i);
            }
        }
    }
    core::ptr::null()
}

#[no_mangle]
pub extern "C" fn strstr(haystack: *const u8, needle: *const u8) -> *const u8 {
    let haystack_len = strlen(haystack);
    let needle_len = strlen(needle);
    
    if needle_len == 0 {
        return haystack;
    }
    
    if needle_len > haystack_len {
        return core::ptr::null();
    }
    
    let mut i = 0;
    unsafe {
        while i <= haystack_len - needle_len {
            if memcmp(haystack.add(i), needle, needle_len) == 0 {
                return haystack.add(i);
            }
            i += 1;
        }
    }
    
    core::ptr::null()
}

#[no_mangle]
pub extern "C" fn atoi(s: *const u8) -> i32 {
    let mut result = 0;
    let mut sign = 1;
    let mut i = 0;
    
    unsafe {
        while *s.add(i) == b' ' {
            i += 1;
        }
        
        if *s.add(i) == b'-' {
            sign = -1;
            i += 1;
        } else if *s.add(i) == b'+' {
            i += 1;
        }
        
        while *s.add(i) >= b'0' && *s.add(i) <= b'9' {
            result = result * 10 + (*s.add(i) - b'0') as i32;
            i += 1;
        }
    }
    
    result * sign
}

#[no_mangle]
pub extern "C" fn itoa(value: i32, str: *mut u8, base: i32) -> *mut u8 {
    if base < 2 || base > 36 {
        unsafe {
            *str = 0;
        }
        return str;
    }
    
    let mut n = if value < 0 { -value } else { value };
    let mut i = 0;
    let mut buffer = [0u8; 32];
    
    loop {
        let digit = (n % base) as u8;
        buffer[i] = if digit < 10 {
            b'0' + digit
        } else {
            b'a' + digit - 10
        };
        i += 1;
        n /= base;
        
        if n == 0 {
            break;
        }
    }
    
    if value < 0 && base == 10 {
        buffer[i] = b'-';
        i += 1;
    }
    
    let mut j = 0;
    while j < i {
        unsafe {
            *str.add(j) = buffer[i - j - 1];
        }
        j += 1;
    }
    
    unsafe {
        *str.add(i) = 0;
    }
    
    str
}

#[no_mangle]
pub extern "C" fn abs(n: i32) -> i32 {
    if n < 0 { -n } else { n }
}

#[no_mangle]
pub extern "C" fn labs(n: i64) -> i64 {
    if n < 0 { -n } else { n }
}

#[no_mangle]
pub extern "C" fn rand() -> i32 {
    static mut SEED: u32 = 1;
    unsafe {
        SEED = SEED.wrapping_mul(1103515245).wrapping_add(12345);
        (SEED >> 16) as i32 & 0x7FFF
    }
}

#[no_mangle]
pub extern "C" fn srand(seed: u32) {
    unsafe {
        SEED = seed;
    }
}

#[no_mangle]
pub extern "C" fn qsort(base: *mut u8, nmemb: usize, size: usize, compar: extern "C" fn(*const u8, *const u8) -> i32) {
    if nmemb <= 1 {
        return;
    }
    
    unsafe {
        let pivot = base.add((nmemb / 2) * size);
        let mut i = 0;
        let mut j = nmemb - 1;
        
        loop {
            while compar(base.add(i * size), pivot) < 0 {
                i += 1;
            }
            while compar(base.add(j * size), pivot) > 0 {
                j -= 1;
            }
            
            if i >= j {
                break;
            }
            
            for k in 0..size {
                let tmp = *base.add(i * size + k);
                *base.add(i * size + k) = *base.add(j * size + k);
                *base.add(j * size + k) = tmp;
            }
            
            if pivot == base.add(i * size) {
                pivot = base.add(j * size);
            } else if pivot == base.add(j * size) {
                pivot = base.add(i * size);
            }
            
            i += 1;
            j -= 1;
        }
        
        qsort(base, i, size, compar);
        qsort(base.add(i * size), nmemb - i, size, compar);
    }
}

#[no_mangle]
pub extern "C" fn bsearch(key: *const u8, base: *const u8, nmemb: usize, size: usize, compar: extern "C" fn(*const u8, *const u8) -> i32) -> *const u8 {
    let mut low = 0;
    let mut high = nmemb;
    
    while low < high {
        let mid = (low + high) / 2;
        let elem = unsafe { base.add(mid * size) };
        let cmp = compar(key, elem);
        
        if cmp < 0 {
            high = mid;
        } else if cmp > 0 {
            low = mid + 1;
        } else {
            return elem;
        }
    }
    
    core::ptr::null()
}