#!/usr/bin/env python3
"""
Generate simple bitmap fonts for AIiX graphics system
"""

import struct

def generate_8x8_font():
    """Generate 8x8 bitmap font (ASCII 0-127)"""
    font_data = bytearray()
    
    # Simple 8x8 font - each character is 8 bytes (1 byte per row)
    for ascii_code in range(128):
        char_data = bytearray(8)
        
        if ascii_code == 0:  # NULL
            pass
        elif 32 <= ascii_code < 127:  # Printable ASCII
            # Create simple pattern based on ASCII code
            pattern = ascii_code
            for row in range(8):
                # Create a simple pattern that shows the character code
                char_data[row] = (pattern << (row % 3)) & 0xFF
        elif ascii_code == 127:  # DEL
            # Full block
            for row in range(8):
                char_data[row] = 0xFF
        else:
            # Control characters - simple pattern
            for row in range(8):
                char_data[row] = 0xAA if (row % 2 == 0) else 0x55
        
        font_data.extend(char_data)
    
    return font_data

def generate_8x16_font():
    """Generate 8x16 bitmap font (ASCII 0-127)"""
    font_data = bytearray()
    
    # Simple 8x16 font - each character is 16 bytes (1 byte per row)
    for ascii_code in range(128):
        char_data = bytearray(16)
        
        if ascii_code == 0:  # NULL
            pass
        elif 32 <= ascii_code < 127:  # Printable ASCII
            # Create more detailed pattern for larger font
            pattern = ascii_code
            for row in range(16):
                # Vary the pattern more for taller font
                if row < 8:
                    char_data[row] = (pattern << (row % 4)) & 0xFF
                else:
                    char_data[row] = ((pattern >> (row % 4)) | 0x80) & 0xFF
        elif ascii_code == 127:  # DEL
            # Full block
            for row in range(16):
                char_data[row] = 0xFF
        else:
            # Control characters - checkerboard pattern
            for row in range(16):
                char_data[row] = 0xAA if (row % 2 == 0) else 0x55
        
        font_data.extend(char_data)
    
    return font_data

def main():
    print("Generating bitmap fonts for AIiX...")
    
    # Generate 8x8 font
    font_8x8 = generate_8x8_font()
    with open("kernel/src/gfx/font8x8.bin", "wb") as f:
        f.write(font_8x8)
    print(f"Generated 8x8 font: {len(font_8x8)} bytes")
    
    # Generate 8x16 font
    font_8x16 = generate_8x16_font()
    with open("kernel/src/gfx/font8x16.bin", "wb") as f:
        f.write(font_8x16)
    print(f"Generated 8x16 font: {len(font_8x16)} bytes")
    
    print("Font generation complete!")
    
    # Test the fonts
    print("\nSample characters (8x8):")
    for i, char_code in enumerate([65, 66, 67, 97, 98, 99]):  # A, B, C, a, b, c
        offset = char_code * 8
        char_bytes = font_8x8[offset:offset + 8]
        print(f"  '{chr(char_code)}' (0x{char_code:02x}): {[f'0x{b:02x}' for b in char_bytes]}")
    
    print("\nSample characters (8x16):")
    for i, char_code in enumerate([65, 66, 67, 97, 98, 99]):  # A, B, C, a, b, c
        offset = char_code * 16
        char_bytes = font_8x16[offset:offset + 16]
        print(f"  '{chr(char_code)}' (0x{char_code:02x}): {[f'0x{b:02x}' for b in char_bytes[:8]]}...")

if __name__ == "__main__":
    main()