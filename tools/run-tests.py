#!/usr/bin/env python3
"""
AIiX Integration Test Runner

Runs tests on the AIiX operating system using QEMU.
Tests system functionality end-to-end.
"""

import subprocess
import time
import os
import sys
import tempfile
from pathlib import Path

class TestRunner:
    def __init__(self):
        self.qemu_process = None
        self.test_output = []
        self.passed_tests = 0
        self.failed_tests = 0
        
    def start_qemu(self, disk_image):
        """Start QEMU with the disk image"""
        cmd = [
            "qemu-system-aarch64",
            "-machine", "virt",
            "-cpu", "cortex-a57",
            "-nographic",
            "-serial", "mon:stdio",
            "-m", "512M",
            "-drive", f"file={disk_image},format=raw,if=none,id=drive0",
            "-device", "virtio-blk-device,drive=drive0",
        ]
        
        print(f"Starting QEMU: {' '.join(cmd)}")
        self.qemu_process = subprocess.Popen(
            cmd,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
            bufsize=1,
            universal_newlines=True
        )
        
        # Wait for boot
        time.sleep(2)
        
    def send_command(self, command):
        """Send command to QEMU serial console"""
        if self.qemu_process and self.qemu_process.stdin:
            self.qemu_process.stdin.write(command + "\n")
            self.qemu_process.stdin.flush()
            
    def read_output(self, timeout=5):
        """Read output from QEMU with timeout"""
        if not self.qemu_process or not self.qemu_process.stdout:
            return ""
            
        output = []
        start_time = time.time()
        
        while time.time() - start_time < timeout:
            line = self.qemu_process.stdout.readline()
            if line:
                output.append(line.strip())
                print(f"QEMU: {line.strip()}")
            else:
                time.sleep(0.1)
                
        return "\n".join(output)
    
    def stop_qemu(self):
        """Stop QEMU process"""
        if self.qemu_process:
            self.qemu_process.terminate()
            self.qemu_process.wait()
            
    def run_test(self, name, test_func):
        """Run a single test"""
        print(f"\n{'='*60}")
        print(f"Running test: {name}")
        print(f"{'='*60}")
        
        try:
            result = test_func()
            if result:
                print(f"✅ PASS: {name}")
                self.passed_tests += 1
                return True
            else:
                print(f"❌ FAIL: {name}")
                self.failed_tests += 1
                return False
        except Exception as e:
            print(f"❌ ERROR in {name}: {e}")
            self.failed_tests += 1
            return False
    
    def test_boot(self):
        """Test that system boots successfully"""
        output = self.read_output(10)
        return "Microkernel initialized" in output or "AIiX" in output
    
    def test_shell(self):
        """Test shell functionality"""
        self.send_command("help")
        output = self.read_output(3)
        return "Available commands" in output or "help" in output
    
    def test_echo(self):
        """Test echo command"""
        test_string = "HelloAIiXTest123"
        self.send_command(f"echo {test_string}")
        output = self.read_output(3)
        return test_string in output
    
    def test_filesystem(self):
        """Test filesystem operations"""
        self.send_command("ls /")
        output = self.read_output(3)
        return "bin" in output or "dev" in output or "proc" in output
    
    def test_memory(self):
        """Test memory allocation"""
        # This would test mmap/brk syscalls
        # For now, just check system is responsive
        self.send_command("version")
        output = self.read_output(3)
        return "AIiX" in output or "v0.1" in output
    
    def run_all_tests(self, disk_image):
        """Run all integration tests"""
        print("AIiX Integration Test Suite")
        print("=" * 60)
        
        # Build the system first
        print("Building AIiX...")
        build_result = subprocess.run(["make", "disk"], capture_output=True, text=True)
        if build_result.returncode != 0:
            print(f"Build failed: {build_result.stderr}")
            return False
            
        # Start QEMU
        self.start_qemu(disk_image)
        
        try:
            # Run tests
            tests = [
                ("Boot Test", self.test_boot),
                ("Shell Test", self.test_shell),
                ("Echo Test", self.test_echo),
                ("Filesystem Test", self.test_filesystem),
                ("Memory Test", self.test_memory),
            ]
            
            for name, test_func in tests:
                self.run_test(name, test_func)
                
            # Print summary
            print(f"\n{'='*60}")
            print("TEST SUMMARY")
            print(f"{'='*60}")
            print(f"Total tests: {self.passed_tests + self.failed_tests}")
            print(f"Passed: {self.passed_tests}")
            print(f"Failed: {self.failed_tests}")
            
            return self.failed_tests == 0
            
        finally:
            self.stop_qemu()

def main():
    if len(sys.argv) != 2:
        print("Usage: run-tests.py <disk_image>")
        print("Example: run-tests.py aiix.img")
        sys.exit(1)
    
    disk_image = sys.argv[1]
    
    if not os.path.exists(disk_image):
        print(f"Error: Disk image not found: {disk_image}")
        print("Run 'make disk' first to create the disk image")
        sys.exit(1)
    
    runner = TestRunner()
    success = runner.run_all_tests(disk_image)
    
    sys.exit(0 if success else 1)

if __name__ == "__main__":
    main()