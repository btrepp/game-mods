#![crate_type="cdylib"]
#[cfg(asks)] #[link(wasm_import_module = "env")] unsafe extern "C" { fn open_a_file() -> u32; }

#[unsafe(no_mangle)] pub extern "C" fn run() {
  #[cfg(asks)] unsafe { open_a_file(); }
  #[cfg(endless)] { let mut x = 1u32; loop { x = std::hint::black_box(x.wrapping_mul(3)); if x == 0 { return } } }
  #[cfg(greedy)] { let mut n = 0; loop { if Vec::<u8>::new().try_reserve_exact(1 << 28).is_err() { panic!() } let v = std::hint::black_box(vec![1u8; 1 << 28]); std::mem::forget(v); n += 1; if n > 99 { return } } }
}
