use std::cell::RefCell;

thread_local! {
    static RESULT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

#[no_mangle]
pub extern "C" fn spede_alloc(len: usize) -> *mut u8 {
    let mut buffer = Vec::<u8>::with_capacity(len.max(1));
    let pointer = buffer.as_mut_ptr();
    std::mem::forget(buffer);
    pointer
}

#[no_mangle]
pub unsafe extern "C" fn spede_free(pointer: *mut u8, len: usize) {
    drop(Vec::from_raw_parts(pointer, 0, len.max(1)));
}

#[no_mangle]
pub unsafe extern "C" fn spede_run(
    source: *const u8,
    source_len: usize,
    input: *const u8,
    input_len: usize,
    max_steps: f64,
    seed: f64,
) -> usize {
    let text = |pointer: *const u8, len: usize| {
        String::from_utf8_lossy(std::slice::from_raw_parts(pointer, len)).into_owned()
    };
    let source = text(source, source_len);
    let input = text(input, input_len);
    let max_steps = (max_steps >= 1.0).then_some(max_steps as u64);
    let json = crate::run_json(&source, &input, max_steps, seed.to_bits()).into_bytes();
    RESULT.with(|result| {
        *result.borrow_mut() = json;
        result.borrow().len()
    })
}

#[no_mangle]
pub extern "C" fn spede_result() -> *const u8 {
    RESULT.with(|result| result.borrow().as_ptr())
}
