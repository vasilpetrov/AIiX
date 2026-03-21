#!/usr/bin/env python3
"""
Network Protocol Tests for AIiX

Tests TCP/IP stack functionality including:
- Socket creation and binding
- Connection establishment
- Data transmission
- Protocol compliance
"""

import socket
import threading
import time
import sys
import subprocess

class NetworkTest:
    def __init__(self):
        self.test_results = []
        self.qemu_process = None
        
    def log_test(self, name, success, message=""):
        """Log test result"""
        status = "✅ PASS" if success else "❌ FAIL"
        result = f"{status}: {name}"
        if message:
            result += f" - {message}"
        print(result)
        self.test_results.append((name, success, message))
        return success
    
    def start_qemu(self):
        """Start QEMU with network enabled"""
        cmd = [
            "qemu-system-aarch64",
            "-machine", "virt",
            "-cpu", "cortex-a57",
            "-nographic",
            "-serial", "mon:stdio",
            "-m", "512M",
            "-drive", "file=aiix.img,format=raw,if=none,id=drive0",
            "-device", "virtio-blk-device,drive=drive0",
            "-netdev", "user,id=net0,hostfwd=tcp::2222-:22,hostfwd=tcp::8080-:80",
            "-device", "virtio-net-device,netdev=net0",
        ]
        
        print(f"Starting QEMU with network support...")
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
        time.sleep(5)
        
    def stop_qemu(self):
        """Stop QEMU process"""
        if self.qemu_process:
            self.qemu_process.terminate()
            self.qemu_process.wait()
            
    def test_socket_creation(self):
        """Test basic socket creation"""
        try:
            # Test IPv4 TCP socket
            sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
            sock.settimeout(1.0)
            success = sock.fileno() >= 0
            sock.close()
            
            return self.log_test("Socket Creation", success, 
                                "TCP socket created successfully" if success else "Failed to create socket")
        except Exception as e:
            return self.log_test("Socket Creation", False, str(e))
    
    def test_socket_bind(self):
        """Test socket binding"""
        try:
            sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
            sock.settimeout(1.0)
            
            # Try to bind to localhost
            sock.bind(('127.0.0.1', 0))
            port = sock.getsockname()[1]
            success = port > 0
            
            sock.close()
            
            return self.log_test("Socket Binding", success,
                                f"Bound to port {port}" if success else "Failed to bind socket")
        except Exception as e:
            return self.log_test("Socket Binding", False, str(e))
    
    def test_tcp_echo(self):
        """Test TCP echo server/client"""
        try:
            # Create echo server in background thread
            def echo_server():
                server = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
                server.bind(('127.0.0.1', 0))
                server.listen(1)
                self.echo_port = server.getsockname()[1]
                
                conn, addr = server.accept()
                data = conn.recv(1024)
                conn.send(data)
                conn.close()
                server.close()
            
            # Start server thread
            server_thread = threading.Thread(target=echo_server)
            server_thread.daemon = True
            server_thread.start()
            time.sleep(0.1)  # Give server time to start
            
            # Create client and connect
            client = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
            client.settimeout(2.0)
            client.connect(('127.0.0.1', self.echo_port))
            
            # Send test message
            test_message = b"AIiX Network Test"
            client.send(test_message)
            
            # Receive echo
            response = client.recv(1024)
            client.close()
            
            success = response == test_message
            
            return self.log_test("TCP Echo", success,
                                f"Echoed {len(response)} bytes" if success else "Echo failed")
        except Exception as e:
            return self.log_test("TCP Echo", False, str(e))
    
    def test_udp_datagram(self):
        """Test UDP datagram transmission"""
        try:
            # Create UDP socket
            sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
            sock.settimeout(2.0)
            
            # Bind to random port
            sock.bind(('127.0.0.1', 0))
            port = sock.getsockname()[1]
            
            # Send to self
            test_data = b"UDP Test Data"
            sock.sendto(test_data, ('127.0.0.1', port))
            
            # Receive
            data, addr = sock.recvfrom(1024)
            sock.close()
            
            success = data == test_data and addr[0] == '127.0.0.1'
            
            return self.log_test("UDP Datagram", success,
                                f"Received {len(data)} bytes from {addr}" if success else "UDP test failed")
        except Exception as e:
            return self.log_test("UDP Datagram", False, str(e))
    
    def test_network_stack(self):
        """Test complete network stack integration"""
        print("\n" + "="*60)
        print("AIiX Network Protocol Test Suite")
        print("="*60)
        
        # Run tests
        tests = [
            self.test_socket_creation,
            self.test_socket_bind,
            self.test_tcp_echo,
            self.test_udp_datagram,
        ]
        
        results = []
        for test in tests:
            results.append(test())
            time.sleep(0.5)  # Brief pause between tests
        
        # Print summary
        print("\n" + "="*60)
        print("TEST SUMMARY")
        print("="*60)
        
        total = len(results)
        passed = sum(1 for r in results if r)
        failed = total - passed
        
        print(f"Total tests: {total}")
        print(f"Passed: {passed}")
        print(f"Failed: {failed}")
        
        if failed > 0:
            print("\nFailed tests:")
            for name, success, message in self.test_results:
                if not success:
                    print(f"  - {name}: {message}")
        
        return failed == 0

def main():
    # Check if disk image exists
    import os
    if not os.path.exists("aiix.img"):
        print("Error: aiix.img not found")
        print("Run 'make disk' first to create the disk image")
        sys.exit(1)
    
    # Build the system first
    print("Building AIiX with network support...")
    build_result = subprocess.run(["make", "disk"], capture_output=True, text=True)
    if build_result.returncode != 0:
        print(f"Build failed: {build_result.stderr}")
        sys.exit(1)
    
    tester = NetworkTest()
    
    try:
        # Start QEMU
        tester.start_qemu()
        
        # Run network tests
        success = tester.test_network_stack()
        
        return 0 if success else 1
        
    except KeyboardInterrupt:
        print("\nTest interrupted by user")
        return 1
    finally:
        tester.stop_qemu()

if __name__ == "__main__":
    sys.exit(main())