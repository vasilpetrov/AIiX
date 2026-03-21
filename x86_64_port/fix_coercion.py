#!/usr/bin/env python3
import re

with open('src/shell/mod.rs', 'r') as f:
    content = f.read()

# Find patterns where &mut *fs is passed to functions expecting &mut dyn FileSystemTrait
# We need to add "as &mut dyn crate::fs::FileSystemTrait"

# Pattern: function_name(&mut *fs,
pattern = r'(\w+)\(&mut \*fs,'
def fix_coercion(match):
    func = match.group(1)
    return f'{func}(&mut *fs as &mut dyn crate::fs::FileSystemTrait,'

content = re.sub(pattern, fix_coercion, content)

# Also fix &mut *fs) at end
pattern2 = r'&mut \*fs\)'
content = re.sub(pattern2, '&mut *fs as &mut dyn crate::fs::FileSystemTrait)', content)

with open('src/shell/mod.rs', 'w') as f:
    f.write(content)

print("Fixed coercion patterns")