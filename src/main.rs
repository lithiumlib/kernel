#![no_std]
#![no_main]
#![feature(panic_info_message)]
#![feature(allocator_api)] // new
#![feature(lazy_cell)]

extern crate alloc;
extern crate riscv_rt;
extern crate sbi;

use alloc::vec::Vec;
use riscv_rt::entry;
mod console;
mod linear_allocator;
mod heap;
mod panic_handler;

#[entry]
fn main() -> ! {
    unsafe {
        heap::init_kernel_heap();
    }
    println!("[lithiumos kernel] heap initialized");
    let input = console::readline();
    println!("you typed: {}", input);
    console::shutdown()
}
