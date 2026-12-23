use std::cell::RefCell;

thread_local! {
    static RESULT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

unsafe fn text(pointer: *const u8, len: usize) -> String {
    String::from_utf8_lossy(std::slice::from_raw_parts(pointer, len)).into_owned()
}

fn keep(reply: String) -> usize {
    RESULT.with(|result| {
        *result.borrow_mut() = reply.into_bytes();
        result.borrow().len()
    })
}

#[no_mangle]
pub extern "C" fn kotisivu_alloc(len: usize) -> *mut u8 {
    let mut buffer = Vec::<u8>::with_capacity(len.max(1));
    let pointer = buffer.as_mut_ptr();
    std::mem::forget(buffer);
    pointer
}

#[no_mangle]
pub unsafe extern "C" fn kotisivu_free(pointer: *mut u8, len: usize) {
    drop(Vec::from_raw_parts(pointer, 0, len.max(1)));
}

#[no_mangle]
pub unsafe extern "C" fn kotisivu_sivu(route: *const u8, route_len: usize) -> usize {
    keep(crate::page_json(&text(route, route_len)))
}

#[no_mangle]
pub unsafe extern "C" fn kotisivu_aja(
    source: *const u8,
    source_len: usize,
    input: *const u8,
    input_len: usize,
    max_steps: f64,
    seed: f64,
) -> usize {
    let source = text(source, source_len);
    let input = text(input, input_len);
    let max_steps = (max_steps >= 1.0).then_some(max_steps as u64);
    keep(spedescript::run_json(
        &source,
        &input,
        max_steps,
        seed.to_bits(),
    ))
}

#[no_mangle]
pub extern "C" fn kotisivu_tulos() -> *const u8 {
    RESULT.with(|result| result.borrow().as_ptr())
}
