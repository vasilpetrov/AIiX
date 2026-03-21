#!/usr/bin/env python3
import re

with open('src/shell/mod.rs', 'r') as f:
    content = f.read()

# We need to fix patterns where &mut *fs is passed to functions
# The issue is that &mut *fs is &mut Box<dyn FileSystemTrait>
# but functions expect &mut dyn FileSystemTrait

# First, let's find all function calls that take &mut *fs as parameter
# Pattern: function_name(&mut *fs,
lines = content.split('\n')
output_lines = []

i = 0
while i < len(lines):
    line = lines[i]
    
    # Check if this line has a pattern we need to fix
    if '&mut *fs as &mut dyn crate::fs::FileSystemTrait' in line:
        # This is already fixed with explicit coercion
        output_lines.append(line)
        i += 1
    elif '&mut *fs' in line and ('(' in line or ')' in line):
        # This might need fixing
        # Look for function call pattern
        if 'self.' in line and '(&mut *fs' in line:
            # Extract function name
            match = re.search(r'self\.(\w+)\(&mut \*fs', line)
            if match:
                func_name = match.group(1)
                # Replace with local variable pattern
                new_line = line.replace(f'self.{func_name}(&mut *fs', f'self.{func_name}(fs_trait')
                # Check if we need to add the variable declaration
                # Look back a few lines to see if we already declared fs_trait
                prev_lines = '\n'.join(output_lines[-5:]) if len(output_lines) >= 5 else '\n'.join(output_lines)
                if 'let fs_trait: &mut dyn crate::fs::FileSystemTrait = &mut *fs;' not in prev_lines:
                    # Insert declaration before this line
                    output_lines.append('                let fs_trait: &mut dyn crate::fs::FileSystemTrait = &mut *fs;')
                output_lines.append(new_line)
            else:
                output_lines.append(line)
        else:
            output_lines.append(line)
    else:
        output_lines.append(line)
    
    i += 1

content = '\n'.join(output_lines)

with open('src/shell/mod.rs', 'w') as f:
    f.write(content)

print("Fixed fs coercion patterns")