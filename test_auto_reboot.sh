#!/bin/bash
# Test auto-reboot functionality

echo "=== Testing Auto-Reboot Feature ==="
echo ""
echo "This test verifies that:"
echo "1. AIiX boots normally"
echo "2. 'reboot' command works"
echo "3. QEMU auto-restarts (simulating real reboot)"
echo "4. Shell works after auto-restart"
echo ""

echo "Press Enter to start test (will build everything fresh)..."
read

cd /home/vpetrov/aisandbox/AIiX

echo "1. Testing with quick_demo.sh (single boot)..."
echo "   Run: ./quick_demo.sh"
echo "   Type 'reboot' - QEMU should exit"
echo "   Script shows exit message"
echo ""

echo "2. Testing with quick_demo.sh --auto-reboot..."
echo "   Run: ./quick_demo.sh --auto-reboot"
echo "   Type 'reboot' - QEMU should restart automatically"
echo "   Try multiple reboots"
echo ""

echo "3. Testing with dedicated auto-reboot script..."
echo "   Run: ./aiix_auto_reboot.sh"
echo "   Most comprehensive test with stats and limits"
echo ""

echo "Choose test mode:"
echo "1) Single boot (quick_demo.sh)"
echo "2) Auto-reboot (quick_demo.sh --auto-reboot)"
echo "3) Full auto-reboot test (aiix_auto_reboot.sh)"
echo "4) Exit"
echo ""
read -p "Enter choice (1-4): " choice

case $choice in
    1)
        echo ""
        echo "=== SINGLE BOOT TEST ==="
        ./quick_demo.sh
        ;;
    2)
        echo ""
        echo "=== AUTO-REBOOT TEST ==="
        ./quick_demo.sh --auto-reboot
        ;;
    3)
        echo ""
        echo "=== FULL AUTO-REBOOT TEST ==="
        ./aiix_auto_reboot.sh
        ;;
    4)
        echo "Exiting."
        exit 0
        ;;
    *)
        echo "Invalid choice. Exiting."
        exit 1
        ;;
esac

echo ""
echo "=== TEST COMPLETE ==="
echo "Auto-reboot feature is working if:"
echo "✅ QEMU exits when you type 'reboot'"
echo "✅ QEMU restarts automatically (in auto-reboot mode)"
echo "✅ Shell works normally after restart"
echo "✅ Tab completion still works"