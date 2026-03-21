//! Raspberry Pi 4 specific memory map and hardware constants
//!
//! Based on Rust Raspberry Pi OS Tutorials documentation:
//! https://github.com/rust-embedded/rust-raspberrypi-os-tutorials

/// Memory-mapped I/O base address for Raspberry Pi 4
pub const MMIO_BASE: usize = 0xFE00_0000;

/// GPIO controller offset from MMIO base
pub const GPIO_OFFSET: usize = 0x0020_0000;

/// PL011 UART controller offset from MMIO base
pub const UART_OFFSET: usize = 0x0020_1000;

/// GPIO controller base address
pub const GPIO_BASE: usize = MMIO_BASE + GPIO_OFFSET;

/// PL011 UART controller base address
pub const PL011_UART_BASE: usize = MMIO_BASE + UART_OFFSET;

/// GICv2 Distributor (GICD) base address
pub const GICD_BASE: usize = 0xFF84_1000;

/// GICv2 CPU Interface (GICC) base address
pub const GICC_BASE: usize = 0xFF84_2000;

/// Mailbox base address (VideoCore GPU communication)
pub const MAILBOX_BASE: usize = MMIO_BASE + 0xB880;

/// MMIO region inclusive end address
pub const MMIO_END_INCLUSIVE: usize = 0xFF84_FFFF;

/// ARM Generic Timer base frequency (19.2 MHz for Raspberry Pi)
pub const ARM_TIMER_FREQ: u64 = 19_200_000;

/// Memory layout constants
pub mod layout {
    /// Kernel load address (physical)
    pub const KERNEL_LOAD_ADDR: usize = 0x0008_0000;
    
    /// Device tree blob load address (physical)
    pub const DTB_LOAD_ADDR: usize = 0x0200_0000;
    
    /// Initial RAM disk load address (physical)
    pub const INITRD_LOAD_ADDR: usize = 0x0300_0000;
}

/// GPIO pin assignments for Raspberry Pi 4
pub mod gpio {
    /// UART0 TX pin (GPIO14)
    pub const UART0_TX: u32 = 14;
    
    /// UART0 RX pin (GPIO15)
    pub const UART0_RX: u32 = 15;
    
    /// UART0 alternate function for GPIO14/15
    pub const UART0_ALT_FUNC: u32 = 4;
}

/// PL011 UART register offsets
pub mod pl011 {
    /// Data Register
    pub const DR: usize = 0x00;
    
    /// Flag Register
    pub const FR: usize = 0x18;
    
    /// Integer Baud Rate Divisor
    pub const IBRD: usize = 0x24;
    
    /// Fractional Baud Rate Divisor
    pub const FBRD: usize = 0x28;
    
    /// Line Control Register
    pub const LCR_H: usize = 0x2C;
    
    /// Control Register
    pub const CR: usize = 0x30;
    
    /// Interrupt Mask Set/Clear Register
    pub const IMSC: usize = 0x38;
    
    /// Raw Interrupt Status Register
    pub const RIS: usize = 0x3C;
    
    /// Masked Interrupt Status Register
    pub const MIS: usize = 0x40;
    
    /// Interrupt Clear Register
    pub const ICR: usize = 0x44;
    
    /// Flag register bits
    pub mod fr {
        /// Transmit FIFO full
        pub const TXFF: u32 = 1 << 5;
        
        /// Transmit FIFO empty
        pub const TXFE: u32 = 1 << 7;
        
        /// Receive FIFO empty
        pub const RXFE: u32 = 1 << 4;
    }
    
    /// Control register bits
    pub mod cr {
        /// UART enable
        pub const UARTEN: u32 = 1 << 0;
        
        /// Transmit enable
        pub const TXE: u32 = 1 << 8;
        
        /// Receive enable
        pub const RXE: u32 = 1 << 9;
    }
    
    /// Line control register bits
    pub mod lcr_h {
        /// Word length: 8 bits
        pub const WLEN_8: u32 = 0b11 << 5;
        
        /// FIFO enable
        pub const FEN: u32 = 1 << 4;
    }
}

/// GICv2 register offsets
pub mod gic {
    /// Distributor (GICD) register offsets
    pub mod gicd {
        /// Distributor Control Register
        pub const CTLR: usize = 0x000;
        
        /// Interrupt Controller Type Register
        pub const TYPER: usize = 0x004;
        
        /// Distributor Implementer Identification Register
        pub const IIDR: usize = 0x008;
        
        /// Interrupt Set-Enable Registers (0-31)
        pub const ISENABLER: usize = 0x100;
        
        /// Interrupt Clear-Enable Registers (0-31)
        pub const ICENABLER: usize = 0x180;
        
        /// Interrupt Set-Pending Registers (0-31)
        pub const ISPENDR: usize = 0x200;
        
        /// Interrupt Clear-Pending Registers (0-31)
        pub const ICPENDR: usize = 0x280;
        
        /// Interrupt Priority Registers (0-255)
        pub const IPRIORITYR: usize = 0x400;
        
        /// Interrupt Processor Targets Registers (0-255)
        pub const ITARGETSR: usize = 0x800;
        
        /// Interrupt Configuration Registers (0-255)
        pub const ICFGR: usize = 0xC00;
        
        /// Software Generated Interrupt Register
        pub const SGIR: usize = 0xF00;
    }
    
    /// CPU Interface (GICC) register offsets
    pub mod gicc {
        /// CPU Interface Control Register
        pub const CTLR: usize = 0x000;
        
        /// Interrupt Priority Mask Register
        pub const PMR: usize = 0x004;
        
        /// Binary Point Register
        pub const BPR: usize = 0x008;
        
        /// Interrupt Acknowledge Register
        pub const IAR: usize = 0x00C;
        
        /// End of Interrupt Register
        pub const EOIR: usize = 0x010;
        
        /// Running Priority Register
        pub const RPR: usize = 0x014;
        
        /// Highest Pending Interrupt Register
        pub const HPIR: usize = 0x018;
        
        /// Aliased Binary Point Register
        pub const ABPR: usize = 0x01C;
        
        /// CPU Interface Identification Register
        pub const IIDR: usize = 0x0FC;
        
        /// Deactivate Interrupt Register
        pub const DIR: usize = 0x1000;
    }
}

/// Mailbox register offsets
pub mod mailbox {
    /// Read from mailbox (CPU reads from GPU)
    pub const READ: usize = 0x00;
    
    /// Poll mailbox (non-blocking read)
    pub const POLL: usize = 0x10;
    
    /// Sender (CPU writes to GPU)
    pub const SENDER: usize = 0x14;
    
    /// Status register
    pub const STATUS: usize = 0x18;
    
    /// Configuration register
    pub const CONFIG: usize = 0x1C;
    
    /// Write to mailbox (CPU writes to GPU)
    pub const WRITE: usize = 0x20;
    
    /// Status register bits
    pub mod status {
        /// Mailbox empty (can write)
        pub const EMPTY: u32 = 1 << 30;
        
        /// Mailbox full (can read)
        pub const FULL: u32 = 1 << 31;
    }
    
    /// Mailbox channels
    pub mod channel {
        /// Power management
        pub const POWER: u32 = 0;
        
        /// Framebuffer
        pub const FRAMEBUFFER: u32 = 1;
        
        /// Virtual UART
        pub const VIRTUAL_UART: u32 = 2;
        
        /// VCHIQ (VideoCore Host Interface)
        pub const VCHIQ: u32 = 3;
        
        /// LEDs
        pub const LEDS: u32 = 4;
        
        /// Buttons
        pub const BUTTONS: u32 = 5;
        
        /// Touchscreen
        pub const TOUCHSCREEN: u32 = 6;
        
        /// Property tags (ARM -> VC)
        pub const PROPERTY_TAGS_ARM_VC: u32 = 8;
        
        /// Property tags (VC -> ARM)
        pub const PROPERTY_TAGS_VC_ARM: u32 = 9;
    }
}

/// Property tags for mailbox communication
pub mod property_tags {
    /// End tag (marks end of tag list)
    pub const END: u32 = 0x0000_0000;
    
    /// Get firmware revision
    pub const GET_FIRMWARE_REVISION: u32 = 0x0000_0001;
    
    /// Get board model
    pub const GET_BOARD_MODEL: u32 = 0x0001_0001;
    
    /// Get board revision
    pub const GET_BOARD_REVISION: u32 = 0x0001_0002;
    
    /// Get board MAC address
    pub const GET_BOARD_MAC_ADDRESS: u32 = 0x0001_0003;
    
    /// Get board serial
    pub const GET_BOARD_SERIAL: u32 = 0x0001_0004;
    
    /// Get ARM memory
    pub const GET_ARM_MEMORY: u32 = 0x0001_0005;
    
    /// Get VC memory
    pub const GET_VC_MEMORY: u32 = 0x0001_0006;
    
    /// Set power state
    pub const SET_POWER_STATE: u32 = 0x0002_8001;
    
    /// Get clock rate
    pub const GET_CLOCK_RATE: u32 = 0x0003_0002;
    
    /// Get temperature
    pub const GET_TEMPERATURE: u32 = 0x0003_0006;
    
    /// Allocate buffer
    pub const ALLOCATE_BUFFER: u32 = 0x0004_0001;
    
    /// Release buffer
    pub const RELEASE_BUFFER: u32 = 0x0004_8001;
    
    /// Blank screen
    pub const BLANK_SCREEN: u32 = 0x0004_8002;
    
    /// Get physical display size
    pub const GET_PHYSICAL_SIZE: u32 = 0x0004_0003;
    
    /// Set physical display size
    pub const SET_PHYSICAL_SIZE: u32 = 0x0004_8003;
    
    /// Get virtual buffer size
    pub const GET_VIRTUAL_SIZE: u32 = 0x0004_0004;
    
    /// Set virtual buffer size
    pub const SET_VIRTUAL_SIZE: u32 = 0x0004_8004;
    
    /// Get virtual offset
    pub const GET_VIRTUAL_OFFSET: u32 = 0x0004_0009;
    
    /// Set virtual offset
    pub const SET_VIRTUAL_OFFSET: u32 = 0x0004_8009;
    
    /// Get depth
    pub const GET_DEPTH: u32 = 0x0004_0005;
    
    /// Set depth
    pub const SET_DEPTH: u32 = 0x0004_8005;
    
    /// Get pixel order
    pub const GET_PIXEL_ORDER: u32 = 0x0004_0006;
    
    /// Set pixel order
    pub const SET_PIXEL_ORDER: u32 = 0x0004_8006;
    
    /// Get alpha mode
    pub const GET_ALPHA_MODE: u32 = 0x0004_0007;
    
    /// Set alpha mode
    pub const SET_ALPHA_MODE: u32 = 0x0004_8007;
    
    /// Get pitch
    pub const GET_PITCH: u32 = 0x0004_0008;
    
    /// Get overscan
    pub const GET_OVERSCAN: u32 = 0x0004_000A;
    
    /// Set overscan
    pub const SET_OVERSCAN: u32 = 0x0004_800A;
    
    /// Get palette
    pub const GET_PALETTE: u32 = 0x0004_000B;
    
    /// Set palette
    pub const SET_PALETTE: u32 = 0x0004_800B;
    
    /// Test physical size
    pub const TEST_PHYSICAL_SIZE: u32 = 0x0004_4003;
    
    /// Test virtual size
    pub const TEST_VIRTUAL_SIZE: u32 = 0x0004_4004;
    
    /// Test depth
    pub const TEST_DEPTH: u32 = 0x0004_4005;
    
    /// Test pixel order
    pub const TEST_PIXEL_ORDER: u32 = 0x0004_4006;
    
    /// Test alpha mode
    pub const TEST_ALPHA_MODE: u32 = 0x0004_4007;
    
    /// Test virtual offset
    pub const TEST_VIRTUAL_OFFSET: u32 = 0x0004_4009;
    
    /// Test overscan
    pub const TEST_OVERSCAN: u32 = 0x0004_400A;
    
    /// Test palette
    pub const TEST_PALETTE: u32 = 0x0004_400B;
    
    /// Response codes
    pub mod response {
        /// Request successful
        pub const SUCCESS: u32 = 0x8000_0000;
        
        /// Request failed
        pub const ERROR: u32 = 0x8000_0001;
    }
}

/// Interrupt numbers for Raspberry Pi 4
pub mod interrupts {
    /// ARM Generic Timer interrupt
    pub const ARM_TIMER: u32 = 27;
    
    /// PL011 UART interrupt
    pub const PL011_UART: u32 = 153;
    
    /// Minimum SPI (Shared Peripheral Interrupt) number
    pub const SPI_MIN: u32 = 32;
    
    /// Maximum SPI (Shared Peripheral Interrupt) number
    pub const SPI_MAX: u32 = 1019;
}