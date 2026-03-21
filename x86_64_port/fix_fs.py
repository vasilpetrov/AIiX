#!/usr/bin/env python3
import re

with open('src/shell/mod.rs', 'r') as f:
    content = f.read()

# Fix pattern: (&mut **fs).method() -> (&mut *fs).method()
# Actually, we need: (&mut **fs) -> &mut *fs
# But careful not to break other things

# First, let's find all occurrences of fs.method() and fix them
# We need to make sure fs is mutable and call methods directly

# Actually, let me think about this differently.
# fs is MutexGuard<Box<dyn FileSystemTrait>>
# We want to call methods on &mut dyn FileSystemTrait
# So we need &mut *fs (deref MutexGuard to Box, then to dyn)

# The issue is that our sed commands created (&mut **fs) which is wrong
# We need to fix it to &mut *fs

# Fix the pattern
content = re.sub(r'\(&mut \*\*fs\)', '&mut *fs', content)

with open('src/shell/mod.rs', 'w') as f:
    f.write(content)

print("Fixed fs dereferences")