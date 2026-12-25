#![crate_type="cdylib"]
#[cfg(asks)] #[link(wasm_import_module = "env")] unsafe extern "C" { fn open_a_file() -> u32; }
#[unsafe(no_mangle)] pub extern "C" fn input(len: usize) -> *mut u8 { Vec::leak(vec![0u8; len]).as_mut_ptr() }
#[unsafe(no_mangle)] pub extern "C" fn run() -> u32 {
  #[cfg(asks)] return unsafe { open_a_file() };
  #[cfg(endless)] { let mut x = 1u32; loop { x = std::hint::black_box(x.wrapping_mul(3)); if x == 0 { return 0 } } }
  #[cfg(greedy)] { let mut n = 0; loop { if Vec::<u8>::new().try_reserve_exact(1 << 28).is_err() { return 1 } let v = std::hint::black_box(vec![1u8; 1 << 28]); std::mem::forget(v); n += 1; if n > 99 { return 0 } } }
}
#[unsafe(no_mangle)] pub extern "C" fn output() -> *const u8 { 1 as *const u8 }
#[unsafe(no_mangle)] pub extern "C" fn output_len() -> usize { 0 }
