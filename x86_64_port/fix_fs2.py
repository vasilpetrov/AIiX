#!/usr/bin/env python3
import re

with open('src/shell/mod.rs', 'r') as f:
    content = f.read()

# Fix patterns:
# 1. &mut *fs.method() -> (&mut *fs).method()
# 2. Make sure fs is declared as mutable when we lock it

# Pattern 1: Fix method calls
# Match &mut *fs.something(
pattern1 = r'&mut \*fs\.(\w+)\('
def fix_method_call(match):
    method = match.group(1)
    return f'(&mut *fs).{method}('

content = re.sub(pattern1, fix_method_call, content)

# Also fix without parentheses for properties
pattern2 = r'&mut \*fs\.(\w+)([^\(])'
def fix_property(match):
    prop = match.group(1)
    after = match.group(2)
    return f'(&mut *fs).{prop}{after}'

content = re.sub(pattern2, fix_property, content)

# Pattern 3: Fix let fs = FS.lock() to let mut fs = FS.lock()
# But only when followed by a method call on fs
lines = content.split('\n')
for i in range(len(lines)):
    if 'let fs = FS.lock()' in lines[i]:
        # Check if fs is used mutably in the next few lines
        check_lines = '\n'.join(lines[i:i+10])
        if 'fs.' in check_lines or '&mut *fs' in check_lines:
            lines[i] = lines[i].replace('let fs = FS.lock()', 'let mut fs = FS.lock()')

content = '\n'.join(lines)

with open('src/shell/mod.rs', 'w') as f:
    f.write(content)

print("Fixed fs patterns")