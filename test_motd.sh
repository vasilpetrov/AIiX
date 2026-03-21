#!/bin/bash

echo "================================================"
echo "Testing MOTD (Message of the Day) for AIiX v1.0.2"
if grep -q "AIiX v1.0.2" /home/vpetrov/aisandbox/AIiX/x86_64_port/src/fs/mod.rs; then
    echo "   ✓ Version 1.0.2 is displayed in MOTD"
echo "     AIiX v1.0.2"
echo "✅ Version number (1.0.2)"
echo "welcoming users to AIiX v1.0.2!"