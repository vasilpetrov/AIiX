# AIiX OS - Auto-Reboot Feature (Now Default!)

## 🎯 What's New

All demo scripts now have **auto-reboot enabled by default**! When you type `reboot` in the AIiX shell, QEMU will automatically restart, simulating a real system reboot.

## 📋 Updated Scripts

### 1. `quick_demo.sh` - **AUTO-REBOOT BY DEFAULT**
```bash
# Auto-reboot mode (DEFAULT)
./quick_demo.sh

# Single boot mode (legacy behavior)
./quick_demo.sh --single-boot
```

### 2. `demo_for_friends.sh` - **AUTO-REBOOT BY DEFAULT**
```bash
# Comprehensive demo with auto-reboot
./demo_for_friends.sh
```

### 3. `show_off.sh` - **AUTO-REBOOT BY DEFAULT**
```bash
# Impressive presentation with auto-reboot
./show_off.sh
```

### 4. `test_tab_completion.sh` - **AUTO-REBOOT BY DEFAULT**
```bash
# Test tab completion with auto-reboot
./test_tab_completion.sh
```

### 5. Dedicated Scripts
```bash
# Full auto-reboot with statistics
./aiix_auto_reboot.sh

# Interactive test menu
./test_auto_reboot.sh
```

## 🚀 How It Works

1. **You type `reboot`** in AIiX shell
2. **AIiX writes to isa-debug-exit port** (0x501)
3. **QEMU exits** with exit code 1
4. **Script detects exit** and restarts QEMU
5. **2-second delay** simulates BIOS POST
6. **QEMU restarts** - fresh boot of AIiX

## 🎮 Demo Flow

### With Auto-Reboot (Default):
```
Start script → AIiX boots → Type 'reboot' → 
QEMU exits → 2 sec delay → QEMU restarts → 
AIiX boots again → (repeat)
```

### Without Auto-Reboot (Legacy):
```
Start script → AIiX boots → Type 'reboot' → 
QEMU exits → Script ends → Run script again
```

## 🔧 Technical Details

- **isa-debug-exit device**: Clean QEMU exit mechanism
- **Exit code 1**: Expected when AIiX writes 0x00 to port 0x501
- **-no-reboot flag**: Makes QEMU exit on ACPI reset attempts
- **Safety limits**: Scripts limit to 3-5 reboots to prevent infinite loops

## 🎯 Why This Is Better

1. **More realistic**: Simulates actual hardware reboot
2. **More impressive**: Watch the system "restart itself"
3. **Better demo flow**: Continuous demonstration without manual restarts
4. **Tests stability**: Verifies system works across multiple boots
5. **Shows completeness**: Real OS feature, not just a simulation

## 📊 Statistics

Scripts now show:
- Boot count
- Reboot count  
- Exit codes
- Demo completion status

## 🐛 Bug Fixes Included

All scripts also include fixes for:
- Kernel panic on boot (heap allocator)
- Serial port initialization after reboot
- Tab completion memory allocation
- Hostname consistency (`aiix` not `aix`)

## 🏁 Getting Started

```bash
# Quick demo with auto-reboot
./quick_demo.sh

# See it restart when you type 'reboot'
# Press Ctrl+C to exit
```

The AIiX OS is now more impressive than ever with **true reboot simulation**! 🚀