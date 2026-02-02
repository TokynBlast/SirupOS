#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![reexport_test_harness_main = "test_main"]
#![test_runner(crate::test_runner)]
use core::panic::PanicInfo;

mod vga_buffer;

// This is here, to quickly change OS name if/when needed,
const OS_NAME: &str = "Sirup";

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
  println!("=(^.^)= meow\nLoading {}", OS_NAME);

  #[cfg(test)]
  test_main();

  loop {}
}

/// Runs on panic
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
  loop {}
}

#[cfg(test)]
pub fn test_runner(tests: &[&dyn Fn()]) {
  println!("Running {} tests", tests.len());
  vga_buffer::WRITER.lock().clear();
  println!("Running {} tests.", tests.len());
  vga_buffer::WRITER.lock().clear();
  println!("Running {} tests..", tests.len());
  vga_buffer::WRITER.lock().clear();
  println!("Running {} tests...", tests.len());
  for test in tests {
    test();
  }
}

#[test_case]
fn trivial_assertion() {
    print!("trivial assertion... ");
    assert_eq!(1, 1);
    println!("[ok]");
}
