#!/usr/bin/env python3
import re

with open('src/shell/mod.rs', 'r') as f:
    content = f.read()

# Fix patterns where we're using (&mut *fs as ...).method()
# Replace with fs.method()

# Pattern 1: (&mut *fs as &mut dyn crate::fs::FileSystemTrait).method(
pattern1 = r'\(&mut \*fs as &mut dyn crate::fs::FileSystemTrait\)\.(\w+)\('
def fix_direct_call(match):
    method = match.group(1)
    return f'fs.{method}('

content = re.sub(pattern1, fix_direct_call, content)

# Pattern 2: (&mut *fs as &mut dyn crate::fs::FileSystemTrait).method(
# with possible whitespace
pattern2 = r'\(\s*&mut\s*\*fs\s+as\s+&mut\s+dyn\s+crate::fs::FileSystemTrait\s*\)\.(\w+)\('
content = re.sub(pattern2, fix_direct_call, content)

with open('src/shell/mod.rs', 'w') as f:
    f.write(content)

print("Fixed direct method calls")