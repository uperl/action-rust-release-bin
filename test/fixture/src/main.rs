use std::os::raw::c_int;

extern "C" {
    fn add_as_text(a: c_int, b: c_int) -> c_int;
}

fn main() {
    println!("2 + 3 = {}", unsafe { add_as_text(2, 3) });
}
