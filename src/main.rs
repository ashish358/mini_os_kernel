#![no_std]
#![no_main]

use core::panic::PanicInfo;

// VGA Text Buffer constants
const VGA_BUFFER: *mut u8 = 0xb8000 as *mut u8;

/// Print text directly to VGA memory (physical address 0xb8000)
fn print_hello() {
    let text = b"Hello from Rust Kernel!";
    
    // Each character in VGA takes 2 bytes: [ASCII, COLOR]
    // 0x0f = White text (0xf) on black background (0x0)
    for (i, &byte) in text.iter().enumerate() {
        unsafe {
            // Write ASCII character
            *VGA_BUFFER.offset((i * 2) as isize) = byte;
            // Write color byte (white on black = 0x0f)
            *VGA_BUFFER.offset((i * 2 + 1) as isize) = 0x0f;
        }
    }
}

/// Kernel entry point - CPU jumps here first
#[no_mangle]
pub extern "C" fn _start() -> ! {
    print_hello();
    loop {}
}

/// Panic handler - called when kernel panics
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
